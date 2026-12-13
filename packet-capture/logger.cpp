// SPDX-License-Identifier: MIT
#include "capture_abi.h"
#include "MinHook.h"
#include <shlobj.h>
#include <atomic>
#include <algorithm>
#include <chrono>
#include <condition_variable>
#include <cstring>
#include <deque>
#include <filesystem>
#include <fstream>
#include <iomanip>
#include <map>
#include <mutex>
#include <sstream>
#include <thread>
#include <vector>

namespace {
constexpr std::uint64_t MaxPacket=64ULL*1024*1024, MaxQueue=128ULL*1024*1024;
struct Record {
    const char* kind="packet";
    const char* direction="rx";
    const char* site="service";
    std::uint64_t sequence=0,qpc=0,peer=0,host=0,length=0;
    std::uint32_t flags=0,event_type=0,event_data=0,connect_id=0;
    int result=0;
    unsigned channel=0,port=0;
    std::uint8_t ip[4]{};
    bool peer_valid=false,packet_valid=false,suppressed=false;
    const char* error="";
    std::vector<std::uint8_t> payload;
};
struct State {
    std::mutex control,queue_lock;
    std::condition_variable ready;
    std::deque<Record> queue;
    std::thread writer;
    std::atomic<bool> enabled{false},finish{false};
    std::atomic<unsigned> active{0};
    std::atomic<std::uint64_t> dropped{0},invalid{0},written{0},write_errors{0};
    std::atomic<std::uint64_t> suppressed_integrity{0};
    std::uint64_t queue_bytes=0,sequence=0;
    std::filesystem::path directory;
    std::ofstream metadata,bytes;
    HANDLE console=INVALID_HANDLE_VALUE;
    void* targets[3]{};
    Send559 send=nullptr;
    Service559 service=nullptr;
    Check559 check=nullptr;
    Destroy559 destroy=nullptr;
    bool ever_started=false;
};
// Remains allocated until process exit. The DLL is not unloaded after stop.
State* state=nullptr;
thread_local unsigned receive_depth=0;
std::uint64_t clock_now() { LARGE_INTEGER t; QueryPerformanceCounter(&t); return t.QuadPart; }
bool read_self(const void* source,void* destination,std::size_t size) {
    SIZE_T got=0;
    return size==0 || (source && ReadProcessMemory(GetCurrentProcess(),source,destination,size,&got) && got==size);
}
template<class T> T get(const std::uint8_t* bytes,unsigned offset) { T x{}; std::memcpy(&x,bytes+offset,sizeof(x)); return x; }
void peer_info(Record& r,void* peer) {
    r.peer=reinterpret_cast<std::uintptr_t>(peer);
    std::uint8_t fields[0x40]{};
    if(read_self(peer,fields,sizeof(fields))) {
        r.peer_valid=true; r.connect_id=get<std::uint32_t>(fields,0x1c);
        std::memcpy(r.ip,fields+0x24,4); r.port=get<std::uint16_t>(fields,0x28);
    }
}
void packet_info(Record& r,Packet559* packet) {
    Packet559 snapshot{};
    if(!read_self(packet,&snapshot,sizeof(snapshot))) { r.error="packet_header_unreadable"; state->invalid++; return; }
    r.flags=snapshot.flags; r.length=snapshot.length;
    if(r.length>MaxPacket) { r.error="packet_over_capture_limit"; state->invalid++; return; }
    r.payload.resize(static_cast<std::size_t>(r.length));
    if(!read_self(snapshot.data,r.payload.data(),r.payload.size())) {
        r.payload.clear(); r.error="packet_payload_unreadable"; state->invalid++; return;
    }
    r.packet_valid=true;
}
void enqueue(Record&& r) noexcept {
    try {
        if(!state->enabled.load(std::memory_order_acquire)) return;
        std::unique_lock<std::mutex> lock(state->queue_lock,std::try_to_lock);
        auto size=r.payload.size()+sizeof(Record);
        if(!lock.owns_lock() || size>MaxQueue-state->queue_bytes || state->queue.size()>=100000) { state->dropped++; return; }
        r.sequence=++state->sequence; state->queue_bytes+=size;
        state->queue.emplace_back(std::move(r));
        lock.unlock(); state->ready.notify_one();
    } catch(...) { state->dropped++; }
}
struct Active { Active(){state->active++;} ~Active(){state->active--;} };
bool initialize_console() {
    // An inherited/pseudoconsole can exist without a visible console HWND.
    const bool created=!GetConsoleWindow() && AllocConsole();
    SetConsoleTitleW(L"Growtopia 5.59 packet logger");
    // Closing a console normally terminates its attached process (the game).
    if(created) if(auto window=GetConsoleWindow())
        if(auto menu=GetSystemMenu(window,FALSE)) DeleteMenu(menu,SC_CLOSE,MF_BYCOMMAND);
    state->console=CreateFileW(L"CONOUT$",GENERIC_READ|GENERIC_WRITE,
        FILE_SHARE_READ|FILE_SHARE_WRITE,nullptr,OPEN_EXISTING,0,nullptr);
    if(state->console==INVALID_HANDLE_VALUE) return false;
    DWORD mode=0;
    if(GetConsoleMode(state->console,&mode))
        SetConsoleMode(state->console,(mode|ENABLE_PROCESSED_OUTPUT)&~ENABLE_VIRTUAL_TERMINAL_PROCESSING);
    return true;
}
void console_write(const std::string& text) noexcept {
    DWORD written=0;
    if(state->console!=INVALID_HANDLE_VALUE)
        WriteFile(state->console,text.data(),static_cast<DWORD>(text.size()),&written,nullptr);
}
void console_record(const Record& r) {
    std::ostringstream out;
    out<<'#'<<r.sequence<<' '<<r.direction<<" channel="<<r.channel<<" bytes="<<r.length;
    if(r.suppressed) out<<" SUPPRESSED_APP_INTEGRITY_FAIL";
    if(std::strcmp(r.kind,"event")==0) out<<" event="<<r.event_type;
    else if(r.payload.size()>=4) {
        const auto type=get<std::uint32_t>(r.payload.data(),0);
        out<<" type="<<type;
        if(type==4 && r.payload.size()>4) out<<" subtype="<<unsigned(r.payload[4]);
        out<<" result="<<r.result<<"\r\n  ";
        // Bounded preview; exact complete packet bytes remain in packets.bin.
        const auto end=std::min<std::size_t>(r.payload.size(),4+512);
        if(type==2 || type==3) {
            for(std::size_t i=4;i<end;i++) {
                const auto c=r.payload[i];
                if(c=='\n') out<<"\r\n  ";
                else if(c>=32 && c<127) out<<char(c);
                else if(c!=0 && c!='\r') out<<"\\x"<<std::hex<<std::setw(2)<<std::setfill('0')<<unsigned(c)<<std::dec;
            }
        } else {
            out<<std::hex<<std::setfill('0');
            for(std::size_t i=4;i<end;i++) out<<std::setw(2)<<unsigned(r.payload[i])<<' ';
        }
        if(r.payload.size()>end) out<<"... [preview truncated; full payload in packets.bin]";
    }
    if(!r.packet_valid && std::strcmp(r.kind,"packet")==0) out<<" capture_error="<<r.error;
    out<<"\r\n"; console_write(out.str());
}
bool is_integrity_report(Packet559* packet,Packet559& snapshot) {
    // Classification must not depend on capture allocation/queue/disk success.
    std::uint8_t prefix[5]{};
    return read_self(packet,&snapshot,sizeof(snapshot)) && snapshot.length>=sizeof(prefix)
        && read_self(snapshot.data,prefix,sizeof(prefix))
        && get<std::uint32_t>(prefix,0)==4 && prefix[4]==0x19;
}
int WINAPI send_hook(void* peer,std::uint8_t channel,Packet559* packet) {
    const DWORD entry_error=GetLastError(); Active active;
    Packet559 snapshot{};
    const bool suppress=is_integrity_report(packet,snapshot);
    Record r; bool captured=false;
    if(state->enabled.load()) try {
        r.direction="tx"; r.site="peer_send"; r.qpc=clock_now(); r.channel=channel;
        peer_info(r,peer); packet_info(r,packet); captured=true;
    } catch(...) { state->dropped++; }
    if(suppress) {
        state->suppressed_integrity++;
        // Emulate successful consumption without queuing an ENet command.
        // Shared packets still belong to their existing queued references.
        if(snapshot.reference_count==0) state->destroy(packet);
        if(captured) { r.result=0; r.suppressed=true; enqueue(std::move(r)); }
        SetLastError(entry_error); return 0;
    }
    SetLastError(entry_error);
    const int result=state->send(peer,channel,packet);
    const DWORD result_error=GetLastError();
    if(captured) { r.result=result; enqueue(std::move(r)); }
    SetLastError(result_error); return result;
}
void received(void* host,Event559* event,int result,const char* site) noexcept {
    if(result!=1 || !state->enabled.load()) return;
    try {
        Event559 snapshot{};
        if(!read_self(event,&snapshot,sizeof(snapshot))) { state->invalid++; return; }
        if(snapshot.type<1 || snapshot.type>3) { state->invalid++; return; }
        Record r; r.kind=snapshot.type==3?"packet":"event"; r.site=site;
        r.qpc=clock_now(); r.host=reinterpret_cast<std::uintptr_t>(host);
        r.channel=snapshot.channel; r.result=result; r.event_type=snapshot.type;
        r.event_data=snapshot.data; peer_info(r,snapshot.peer);
        if(snapshot.type==3) packet_info(r,snapshot.packet);
        enqueue(std::move(r));
    } catch(...) { state->dropped++; }
}
int WINAPI service_hook(void* host,Event559* event,std::uint32_t timeout) {
    Active active; const bool outer=receive_depth++==0;
    const int result=state->service(host,event,timeout); const DWORD result_error=GetLastError();
    if(outer) received(host,event,result,"host_service");
    --receive_depth; SetLastError(result_error); return result;
}
int WINAPI check_hook(void* host,Event559* event) {
    Active active; const bool outer=receive_depth++==0;
    const int result=state->check(host,event); const DWORD result_error=GetLastError();
    if(outer) received(host,event,result,"host_check_events");
    --receive_depth; SetLastError(result_error); return result;
}
void counters(const char* kind) {
    state->metadata<<"{\"kind\":\""<<kind<<"\",\"qpc\":"<<clock_now()
      <<",\"written\":"<<state->written.load()<<",\"dropped\":"<<state->dropped.load()
      <<",\"invalid\":"<<state->invalid.load()<<",\"write_errors\":"<<state->write_errors.load()
      <<",\"suppressed_integrity\":"<<state->suppressed_integrity.load()<<"}\n";
    state->metadata.flush(); state->bytes.flush();
}
void writer_main() noexcept {
    try {
        std::uint64_t offset=0,next_connection=0;
        std::map<std::pair<std::uint64_t,std::uint32_t>,std::uint64_t> connections;
        auto next_stats=std::chrono::steady_clock::now()+std::chrono::seconds(1);
        while(true) {
            Record r; bool have=false;
            {
                std::unique_lock<std::mutex> lock(state->queue_lock);
                state->ready.wait_for(lock,std::chrono::milliseconds(100),[]{return state->finish.load()||!state->queue.empty();});
                if(!state->queue.empty()) {
                    r=std::move(state->queue.front()); state->queue.pop_front();
                    state->queue_bytes-=r.payload.size()+sizeof(Record); have=true;
                } else if(state->finish.load()) break;
            }
            if(have) {
                auto key=std::make_pair(r.peer,r.connect_id);
                auto it=connections.find(key);
                if(it==connections.end()) connections[key]=++next_connection;
                const auto connection=connections[key];
                if(!r.payload.empty()) state->bytes.write(reinterpret_cast<const char*>(r.payload.data()),r.payload.size());
                auto& out=state->metadata;
                out<<"{\"kind\":\""<<r.kind<<"\",\"direction\":\""<<r.direction<<"\",\"site\":\""<<r.site
                  <<"\",\"sequence\":"<<r.sequence<<",\"qpc\":"<<r.qpc<<",\"connection_id\":"<<connection
                  <<",\"peer\":"<<r.peer<<",\"host\":"<<r.host<<",\"peer_valid\":"<<(r.peer_valid?"true":"false")
                  <<",\"connect_id\":"<<r.connect_id<<",\"ipv4\":\""<<unsigned(r.ip[0])<<'.'<<unsigned(r.ip[1])<<'.'<<unsigned(r.ip[2])<<'.'<<unsigned(r.ip[3])
                  <<"\",\"port\":"<<r.port<<",\"channel\":"<<r.channel<<",\"packet_flags\":"<<r.flags
                  <<",\"event_type\":"<<r.event_type<<",\"event_data\":"<<r.event_data<<",\"result\":"<<r.result
                  <<",\"declared_length\":"<<r.length<<",\"captured_length\":"<<r.payload.size()<<",\"blob_offset\":"<<offset
                  <<",\"packet_valid\":"<<(r.packet_valid?"true":"false")<<",\"suppressed\":"<<(r.suppressed?"true":"false")
                  <<",\"capture_error\":\""<<r.error<<"\",\"application_type\":";
                if(r.payload.size()>=4) { std::uint32_t type; std::memcpy(&type,r.payload.data(),4); out<<type; } else out<<"null";
                out<<"}\n"; offset+=r.payload.size(); state->written++;
                console_record(r);
                if(r.event_type==2) connections.erase(key);
                if(!out || !state->bytes) { state->write_errors++; state->enabled=false; }
            }
            if(std::chrono::steady_clock::now()>=next_stats) {
                counters("stats"); next_stats=std::chrono::steady_clock::now()+std::chrono::seconds(1);
            }
        }
        counters("stop"); state->metadata.close(); state->bytes.close();
        console_write("[logger stopped]\r\n");
    } catch(...) { state->write_errors++; state->enabled=false; }
}
bool initialize_files(bool fixture) {
    PWSTR local=nullptr;
    if(FAILED(SHGetKnownFolderPath(FOLDERID_LocalAppData,0,nullptr,&local))) return false;
    std::filesystem::path root(local); CoTaskMemFree(local);
    SYSTEMTIME now; GetSystemTime(&now);
    wchar_t folder[100]; swprintf(folder,100,L"%04u%02u%02uT%02u%02u%02u%03uZ-pid%lu%ls",
      now.wYear,now.wMonth,now.wDay,now.wHour,now.wMinute,now.wSecond,now.wMilliseconds,GetCurrentProcessId(),fixture?L"-fixture":L"");
    state->directory=root/L"GrowtopiaRewrite"/L"analysis"/L"5.59-packets"/folder;
    if(std::filesystem::exists(state->directory)) return false;
    std::filesystem::create_directories(state->directory);
    state->metadata.open(state->directory/L"events.jsonl",std::ios::binary);
    state->bytes.open(state->directory/L"packets.bin",std::ios::binary);
    LARGE_INTEGER frequency; QueryPerformanceFrequency(&frequency);
    state->metadata<<"{\"kind\":\"session\",\"format\":1,\"pid\":"<<GetCurrentProcessId()
      <<",\"module_base\":"<<reinterpret_cast<std::uintptr_t>(GetModuleHandleW(nullptr))
      <<",\"qpc_frequency\":"<<frequency.QuadPart<<",\"fixture\":"<<(fixture?"true":"false")
      <<",\"max_packet_bytes\":"<<MaxPacket<<",\"max_queue_bytes\":"<<MaxQueue
      <<",\"suppress_app_integrity_fail\":true"
      <<",\"profile_executable_sha256\":"<<(fixture?"null":"\"04b009110c620db5e935744ddb7b94834bd0683f1a2630d8f6fee71817771321\"")<<"}\n";
    state->metadata.flush(); return state->metadata && state->bytes;
}
void hook_failure(const char* operation,MH_STATUS status,DWORD windows_error) {
    // Separate file: the packet writer may already own events.jsonl.
    std::ofstream diagnostic(state->directory/L"hook-error.json",std::ios::binary);
    diagnostic<<"{\"operation\":\""<<operation<<"\",\"minhook_status\":"<<static_cast<int>(status)
      <<",\"minhook_name\":\""<<MH_StatusToString(status)<<"\",\"windows_last_error\":"<<windows_error<<"}\n";
}
DWORD start(void* send,void* service,void* check,Destroy559 destroy,bool fixture) {
    if(!state) state=new State;
    std::lock_guard<std::mutex> lock(state->control);
    if(state->ever_started) return 10;
    state->targets[0]=send; state->targets[1]=service; state->targets[2]=check;
    state->destroy=destroy;
    if(!initialize_console()) return 25;
    if(!initialize_files(fixture)) return 11;
    console_write("[packet logger started; TX/RX previews, integrity reports suppressed]\r\nCapture: "+state->directory.string()+"\r\n");
    if(MH_Initialize()!=MH_OK) return 12;
    LPVOID originals[3]{};
    void* detours[3]={reinterpret_cast<void*>(send_hook),reinterpret_cast<void*>(service_hook),reinterpret_cast<void*>(check_hook)};
    for(unsigned i=0;i<3;i++) {
        if(MH_CreateHook(state->targets[i],detours[i],&originals[i])!=MH_OK) { MH_Uninitialize(); return 13+i; }
    }
    state->send=reinterpret_cast<Send559>(originals[0]);
    state->service=reinterpret_cast<Service559>(originals[1]);
    state->check=reinterpret_cast<Check559>(originals[2]);
    state->ever_started=true;
    state->writer=std::thread(writer_main);
    for(auto target:state->targets) if(MH_QueueEnableHook(target)!=MH_OK) {
        state->finish=true; state->ready.notify_one(); state->writer.join(); MH_Uninitialize(); return 16;
    }
    state->enabled=true;
    const auto apply_status=MH_ApplyQueued();
    const DWORD apply_error=GetLastError();
    if(apply_status!=MH_OK) {
        hook_failure("MH_ApplyQueued(enable)",apply_status,apply_error);
        state->enabled=false; state->finish=true; state->ready.notify_one(); state->writer.join(); MH_Uninitialize(); return 17;
    }
    return 0;
}
bool match(void* target,const char* hex) {
    std::uint8_t actual[32]; if(!read_self(target,actual,sizeof(actual))) return false;
    for(unsigned i=0;i<32;i++) { unsigned value=0; std::istringstream in(std::string(hex+i*2,2)); in>>std::hex>>value; if(actual[i]!=value) return false; }
    return true;
}
}

extern "C" __declspec(dllexport) DWORD WINAPI Gt559Start(void*) {
    auto base=reinterpret_cast<std::uintptr_t>(GetModuleHandleW(nullptr));
    IMAGE_DOS_HEADER dos{}; if(!read_self(reinterpret_cast<void*>(base),&dos,sizeof(dos)) || dos.e_magic!=IMAGE_DOS_SIGNATURE) return 20;
    IMAGE_NT_HEADERS64 nt{}; if(!read_self(reinterpret_cast<void*>(base+dos.e_lfanew),&nt,sizeof(nt)) || nt.FileHeader.Machine!=IMAGE_FILE_MACHINE_AMD64 || nt.OptionalHeader.SizeOfImage!=72552448) return 21;
    void* send=reinterpret_cast<void*>(base+0x12fc720),*service=reinterpret_cast<void*>(base+0x12fcd10),*check=reinterpret_cast<void*>(base+0x12fccc0);
    if(!match(send,"48895c241055565741544155415641574883ec6083793805498bd8440fb6e248") ||
       !match(service,"48895c240848896c2418488974242057415641574883ec30458bf0488bfa488b") ||
       !match(check,"4885d27506b8ffffffffc333c089024889420848894218e9640a0000cccccccc") ||
       !match(reinterpret_cast<void*>(base+0x12fb560),"4885c97434534883ec20488b4120488bd94885c07402ffd0f6430804750e488b")) return 22;
    try { return start(send,service,check,reinterpret_cast<Destroy559>(base+0x12fb560),false); } catch(...) { return 23; }
}
extern "C" __declspec(dllexport) DWORD WINAPI Gt559StartFixture(FixtureConfig559* config) {
    wchar_t path[MAX_PATH]; GetModuleFileNameW(nullptr,path,MAX_PATH);
    if(std::filesystem::path(path).filename()!=L"gt559_capture_fixture.exe" || !config || config->magic!=FixtureMagic559 || !config->destroy) return 24;
    try { return start(reinterpret_cast<void*>(config->send),reinterpret_cast<void*>(config->service),reinterpret_cast<void*>(config->check),config->destroy,true); } catch(...) { return 23; }
}
extern "C" __declspec(dllexport) DWORD WINAPI Gt559Stop(void*) {
    if(!state) return 30;
    std::lock_guard<std::mutex> lock(state->control);
    state->enabled=false;
    for(auto target:state->targets) if(MH_QueueDisableHook(target)!=MH_OK) return 31;
    if(MH_ApplyQueued()!=MH_OK) return 32;
    for(unsigned i=0;state->active.load()!=0 && i<5000;i++) Sleep(1);
    if(state->active.load()!=0) return 33; // Keep trampolines resident.
    state->finish=true; state->ready.notify_one();
    if(state->writer.joinable()) state->writer.join();
    // Retain trampolines and DLL until process exit; do not race late entries.
    return state->write_errors.load()?34:0;
}
extern "C" __declspec(dllexport) DWORD WINAPI Gt559FixturePath(wchar_t* destination) {
    if(!state || !destination) return 1;
    auto path=state->directory.wstring(); if(path.size()>=1024) return 2;
    std::memcpy(destination,path.c_str(),(path.size()+1)*sizeof(wchar_t)); return 0;
}
BOOL WINAPI DllMain(HINSTANCE module,DWORD reason,LPVOID) {
    if(reason==DLL_PROCESS_ATTACH) DisableThreadLibraryCalls(module);
    return TRUE;
}
