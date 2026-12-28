// SPDX-License-Identifier: MIT
#include "capture_abi.h"
#include "MinHook.h"
#include <shlobj.h>
#include <tlhelp32.h>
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
#include <string>
#include <thread>
#include <vector>

namespace {
constexpr std::uint64_t MaxPacket=64ULL*1024*1024, MaxQueue=128ULL*1024*1024;
using IsDebuggerPresentFn=BOOL (WINAPI*)();
using CheckRemoteDebuggerPresentFn=BOOL (WINAPI*)(HANDLE,PBOOL);
using NtQueryInformationProcessFn=LONG (NTAPI*)(HANDLE,ULONG,PVOID,ULONG,PULONG);
using NtSetInformationThreadFn=LONG (NTAPI*)(HANDLE,ULONG,PVOID,ULONG);
using NtQuerySystemInformationFn=LONG (NTAPI*)(ULONG,PVOID,ULONG,PULONG);
constexpr std::size_t MaxAntiTargets=7;
const char* const anti_debug_passes[]={
    "peb_being_debugged_cleared",
    "peb_nt_global_flag_cleared",
    "is_debugger_present_hook",
    "check_remote_debugger_present_hook",
    "nt_query_information_process_hook",
    "nt_set_information_thread_hook",
    "nt_query_system_information_hook",
    "dbg_ui_remote_breakin_restored",
};
constexpr std::size_t anti_debug_pass_count=sizeof(anti_debug_passes)/sizeof(anti_debug_passes[0]);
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
    std::atomic<std::uint64_t> suppressed_integrity{0},patched_sites{0},restored_sites{0};
    bool patches_active=false;
    std::uint64_t queue_bytes=0,sequence=0;
    std::filesystem::path directory;
    std::ofstream metadata,bytes;
    HANDLE console=INVALID_HANDLE_VALUE;
    void* targets[3]{};
    Send562 send=nullptr;
    Service562 service=nullptr;
    Check562 check=nullptr;
    Destroy562 destroy=nullptr;
    bool ever_started=false;
    void* anti_targets[MaxAntiTargets]{};
    void* anti_originals[MaxAntiTargets]{};
    std::size_t anti_target_count=0;
    bool anti_hooks_created=false;
    std::atomic<bool> anti_debug_stop{false};
    std::thread anti_debug_watcher;
    bool peb_original_valid=false;
    std::uint8_t original_being_debugged=0;
    std::uint32_t original_nt_global_flag=0;
    void* peb_address=nullptr;
    bool skip_integrity_patches=false;
    bool skip_anti_debug=false;
    bool skip_packet_hooks=false;
    bool dbg_remote_breakin_saved=false;
    std::uint8_t dbg_remote_breakin_saved_bytes[5]{};
    void* dbg_remote_breakin_address=nullptr;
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
const char* failed_anti_debug_name=nullptr;
bool locate_peb() {
    if(state->peb_address) return true;
    HMODULE ntdll=GetModuleHandleW(L"ntdll.dll");
    auto query=ntdll?reinterpret_cast<NtQueryInformationProcessFn>(GetProcAddress(ntdll,"NtQueryInformationProcess")):nullptr;
    if(!query) return false;
    struct ProcessBasicInformation {
        void* reserved1;
        void* peb_base_address;
        void* reserved2[2];
        void* unique_process_id;
        void* reserved3;
    } information{};
    ULONG returned=0;
    const LONG status=query(GetCurrentProcess(),0,&information,sizeof(information),&returned);
    if(status!=0 || !information.peb_base_address) return false;
    state->peb_address=information.peb_base_address;
    return true;
}
std::uint8_t* current_peb() {
    if(!state->peb_address) return nullptr;
    return reinterpret_cast<std::uint8_t*>(state->peb_address);
}
bool sync_peb_flags(bool save_original) {
    auto* peb=current_peb();
    if(!peb) {
        failed_anti_debug_name="peb_pointer";
        return false;
    }
    auto* being=reinterpret_cast<volatile std::uint8_t*>(peb+2);
    auto* global=reinterpret_cast<volatile std::uint32_t*>(peb+0xbc);
    if(save_original && !state->peb_original_valid) {
        state->original_being_debugged=*being;
        state->original_nt_global_flag=*global;
        state->peb_original_valid=true;
    }
    // PEB.BeingDebugged is set when a debugger attaches. Clear the mirror
    // ourselves so direct GS:[0x60] reads cannot observe the debugger.
    if(*being!=0) *being=0;
    const std::uint32_t debug_heap_flags=0x10u|0x20u|0x40u;
    if((*global & debug_heap_flags)!=0) *global=static_cast<std::uint32_t>(*global & ~debug_heap_flags);
    return true;
}
void restore_peb_flags() {
    if(!state->peb_original_valid) return;
    auto* peb=current_peb();
    if(!peb) return;
    *reinterpret_cast<volatile std::uint8_t*>(peb+2)=state->original_being_debugged;
    *reinterpret_cast<volatile std::uint32_t*>(peb+0xbc)=state->original_nt_global_flag;
    state->peb_original_valid=false;
}
BOOL WINAPI detour_is_debugger_present() { return FALSE; }
BOOL WINAPI detour_check_remote_debugger_present(HANDLE,PBOOL present) {
    if(present) *present=FALSE;
    return TRUE;
}
LONG NTAPI detour_nt_query_information_process(HANDLE process,ULONG info_class,PVOID info,ULONG length,PULONG return_length) {
    if(info) {
        if(info_class==0x07 && length>=sizeof(HANDLE)) {
            *reinterpret_cast<HANDLE*>(info)=nullptr;
            if(return_length) *return_length=sizeof(HANDLE);
            sync_peb_flags(false);
            return 0;
        }
        if(info_class==0x1e && length>=sizeof(HANDLE)) {
            *reinterpret_cast<HANDLE*>(info)=nullptr;
            if(return_length) *return_length=sizeof(HANDLE);
            return static_cast<LONG>(0xC0000353u); // STATUS_PORT_NOT_SET
        }
        if(info_class==0x1f && length>=sizeof(ULONG)) {
            *reinterpret_cast<ULONG*>(info)=1; // NoDebugInherit set: not debugged
            if(return_length) *return_length=sizeof(ULONG);
            return 0;
        }
    }
    auto original=reinterpret_cast<NtQueryInformationProcessFn>(state->anti_originals[2]);
    return original?original(process,info_class,info,length,return_length):static_cast<LONG>(0xC0000002u);
}
LONG NTAPI detour_nt_set_information_thread(HANDLE thread,ULONG info_class,PVOID info,ULONG length) {
    if(info_class==0x11) return 0; // ThreadHideFromDebugger: pretend success, do not hide
    auto original=reinterpret_cast<NtSetInformationThreadFn>(state->anti_originals[3]);
    return original?original(thread,info_class,info,length):static_cast<LONG>(0xC0000002u);
}
LONG NTAPI detour_nt_query_system_information(ULONG info_class,PVOID info,ULONG length,PULONG return_length) {
    if(info_class==0x23 && info && length>=2) { // SystemKernelDebuggerInformation
        auto* bytes=reinterpret_cast<std::uint8_t*>(info);
        bytes[0]=0; // KernelDebuggerEnabled
        bytes[1]=1; // KernelDebuggerNotPresent
        if(return_length) *return_length=2;
        return 0;
    }
    auto original=reinterpret_cast<NtQuerySystemInformationFn>(state->anti_originals[4]);
    return original?original(info_class,info,length,return_length):static_cast<LONG>(0xC0000002u);
}
bool add_anti_hook(void* target,void* detour) {
    if(!target) return false;
    for(std::size_t i=0;i<state->anti_target_count;i++) if(state->anti_targets[i]==target) return true;
    if(state->anti_target_count>=MaxAntiTargets) return false;
    const auto index=state->anti_target_count;
    if(MH_CreateHook(target,detour,&state->anti_originals[index])!=MH_OK) return false;
    state->anti_targets[index]=target;
    state->anti_target_count++;
    return true;
}
void remove_anti_hooks() {
    for(std::size_t i=0;i<state->anti_target_count;i++) {
        if(state->anti_targets[i]) MH_RemoveHook(state->anti_targets[i]);
        state->anti_targets[i]=nullptr;
        state->anti_originals[i]=nullptr;
    }
    state->anti_target_count=0;
    state->anti_hooks_created=false;
}
bool install_anti_debug_hooks() {
    failed_anti_debug_name=nullptr;
    HMODULE kernel32=GetModuleHandleW(L"kernel32.dll");
    HMODULE kernelbase=GetModuleHandleW(L"kernelbase.dll");
    HMODULE ntdll=GetModuleHandleW(L"ntdll.dll");
    if(!kernel32 || !ntdll) { failed_anti_debug_name="module_lookup"; return false; }
    auto hook=[&](void* target,void* detour,const char* name)->bool {
        if(!add_anti_hook(target,detour)) { failed_anti_debug_name=name; return false; }
        return true;
    };
    auto* is_debugger=GetProcAddress(kernel32,"IsDebuggerPresent");
    if(!hook(reinterpret_cast<void*>(is_debugger),reinterpret_cast<void*>(detour_is_debugger_present),"is_debugger_present")) return false;
    auto* check_remote=GetProcAddress(kernel32,"CheckRemoteDebuggerPresent");
    if(!hook(reinterpret_cast<void*>(check_remote),reinterpret_cast<void*>(detour_check_remote_debugger_present),"check_remote_debugger_present")) return false;
    auto* nt_query_process=GetProcAddress(ntdll,"NtQueryInformationProcess");
    if(!hook(reinterpret_cast<void*>(nt_query_process),reinterpret_cast<void*>(detour_nt_query_information_process),"nt_query_information_process")) return false;
    auto* nt_set_thread=GetProcAddress(ntdll,"NtSetInformationThread");
    if(!hook(reinterpret_cast<void*>(nt_set_thread),reinterpret_cast<void*>(detour_nt_set_information_thread),"nt_set_information_thread")) return false;
    auto* nt_query_system=GetProcAddress(ntdll,"NtQuerySystemInformation");
    if(!hook(reinterpret_cast<void*>(nt_query_system),reinterpret_cast<void*>(detour_nt_query_system_information),"nt_query_system_information")) return false;
    if(kernelbase) {
        auto* kb_is=GetProcAddress(kernelbase,"IsDebuggerPresent");
        if(kb_is && reinterpret_cast<void*>(kb_is)!=reinterpret_cast<void*>(is_debugger)) {
            if(!hook(reinterpret_cast<void*>(kb_is),reinterpret_cast<void*>(detour_is_debugger_present),"is_debugger_present_kernelbase")) return false;
        }
        auto* kb_check=GetProcAddress(kernelbase,"CheckRemoteDebuggerPresent");
        if(kb_check && reinterpret_cast<void*>(kb_check)!=reinterpret_cast<void*>(check_remote)) {
            if(!hook(reinterpret_cast<void*>(kb_check),reinterpret_cast<void*>(detour_check_remote_debugger_present),"check_remote_debugger_present_kernelbase")) return false;
        }
    }
    state->anti_hooks_created=true;
    return true;
}
void anti_debug_failure(const char* operation) {
    std::ofstream diagnostic(state->directory/L"anti-debug-error.json",std::ios::binary);
    diagnostic<<"{\"operation\":\""<<operation<<"\",\"target\":\""
      <<(failed_anti_debug_name?failed_anti_debug_name:"unknown")<<"\"}\n";
}
void anti_debug_watcher_main() {
    while(!state->anti_debug_stop.load(std::memory_order_acquire)) {
        sync_peb_flags(false);
        Sleep(5);
    }
}
bool read_disk_ntdll_bytes(std::uintptr_t rva,void* destination,std::size_t size) {
    wchar_t directory[MAX_PATH]{};
    if(!GetSystemDirectoryW(directory,MAX_PATH)) return false;
    std::wstring path(directory); path+=L"\\ntdll.dll";
    HANDLE file=CreateFileW(path.c_str(),GENERIC_READ,FILE_SHARE_READ|FILE_SHARE_WRITE,nullptr,OPEN_EXISTING,0,nullptr);
    if(file==INVALID_HANDLE_VALUE) return false;
    HANDLE mapping=CreateFileMappingW(file,nullptr,PAGE_READONLY,0,0,nullptr);
    if(!mapping) { CloseHandle(file); return false; }
    const std::uint8_t* view=static_cast<const std::uint8_t*>(MapViewOfFile(mapping,FILE_MAP_READ,0,0,0));
    bool okay=false;
    if(view) {
        auto* dos=reinterpret_cast<const IMAGE_DOS_HEADER*>(view);
        if(dos->e_magic==IMAGE_DOS_SIGNATURE) {
            auto* nt=reinterpret_cast<const IMAGE_NT_HEADERS64*>(view+dos->e_lfanew);
            if(nt->Signature==IMAGE_NT_SIGNATURE && nt->OptionalHeader.Magic==IMAGE_NT_OPTIONAL_HDR64_MAGIC) {
                auto* section=reinterpret_cast<const IMAGE_SECTION_HEADER*>(
                    reinterpret_cast<const std::uint8_t*>(&nt->OptionalHeader)+nt->FileHeader.SizeOfOptionalHeader);
                for(WORD i=0;i<nt->FileHeader.NumberOfSections;i++,section++) {
                    if(rva<section->VirtualAddress) continue;
                    const auto delta=rva-section->VirtualAddress;
                    if(delta+size<=section->SizeOfRawData) {
                        std::memcpy(destination,view+section->PointerToRawData+delta,size);
                        okay=true;
                    }
                    break;
                }
            }
        }
        UnmapViewOfFile(view);
    }
    CloseHandle(mapping); CloseHandle(file);
    return okay;
}
bool write_executable_bytes(void* target,const std::uint8_t* bytes,std::size_t size) {
    auto* address=reinterpret_cast<std::uint8_t*>(target);
    MEMORY_BASIC_INFORMATION memory{};
    const bool externalWritable=VirtualQuery(address,&memory,sizeof(memory))==sizeof(memory)
        && memory.State==MEM_COMMIT && memory.Protect==PAGE_EXECUTE_READWRITE
        && reinterpret_cast<std::uintptr_t>(address)>=reinterpret_cast<std::uintptr_t>(memory.BaseAddress)
        && reinterpret_cast<std::uintptr_t>(address)+size
            <=reinterpret_cast<std::uintptr_t>(memory.BaseAddress)+memory.RegionSize;
    DWORD old=0; bool changed=false;
    if(!externalWritable) {
        if(!VirtualProtect(address,size,PAGE_EXECUTE_READWRITE,&old)) return false;
        changed=true;
    }
    std::memcpy(address,bytes,size);
    FlushInstructionCache(GetCurrentProcess(),address,size);
    if(changed) {
        DWORD ignored=0;
        if(!VirtualProtect(address,size,old,&ignored)) return false;
    }
    std::uint8_t actual[5]{};
    return size!=5 || (read_self(address,actual,sizeof(actual)) && std::memcmp(actual,bytes,size)==0);
}
bool restore_anti_attach_entry() {
    HMODULE ntdll=GetModuleHandleW(L"ntdll.dll");
    if(!ntdll) { failed_anti_debug_name="dbg_remote_breakin_module"; return false; }
    auto* raw_entry=GetProcAddress(ntdll,"DbgUiRemoteBreakin");
    if(!raw_entry) { failed_anti_debug_name="dbg_remote_breakin_export"; return false; }
    void* entry=reinterpret_cast<void*>(raw_entry);
    const auto rva=reinterpret_cast<std::uintptr_t>(entry)-reinterpret_cast<std::uintptr_t>(ntdll);
    std::uint8_t disk[32]{}, live[32]{};
    if(!read_disk_ntdll_bytes(rva,disk,sizeof(disk)) || !read_self(entry,live,sizeof(live))) {
        failed_anti_debug_name="dbg_remote_breakin_read"; return false;
    }
    if(std::memcmp(live,disk,sizeof(live))==0) return true;
    if(std::memcmp(live+5,disk+5,sizeof(live)-5)!=0) {
        failed_anti_debug_name="dbg_remote_breakin_unexpected"; return false;
    }
    std::memcpy(state->dbg_remote_breakin_saved_bytes,live,5);
    state->dbg_remote_breakin_address=reinterpret_cast<void*>(entry);
    state->dbg_remote_breakin_saved=true;
    if(!write_executable_bytes(reinterpret_cast<void*>(entry),disk,5)) {
        state->dbg_remote_breakin_saved=false; state->dbg_remote_breakin_address=nullptr;
        failed_anti_debug_name="dbg_remote_breakin_write"; return false;
    }
    return true;
}
bool restore_saved_anti_attach_entry() {
    if(!state->dbg_remote_breakin_saved || !state->dbg_remote_breakin_address) return true;
    if(!write_executable_bytes(state->dbg_remote_breakin_address,state->dbg_remote_breakin_saved_bytes,5)) {
        failed_anti_debug_name="dbg_remote_breakin_restore"; return false;
    }
    state->dbg_remote_breakin_saved=false;
    state->dbg_remote_breakin_address=nullptr;
    return true;
}
bool stop_anti_debug_runtime();
bool start_anti_debug_runtime() {
    failed_anti_debug_name=nullptr;
    if(!locate_peb()) { failed_anti_debug_name="peb_locate"; anti_debug_failure("apply"); return false; }
    if(!sync_peb_flags(true)) { failed_anti_debug_name="peb_flags"; anti_debug_failure("apply"); return false; }
    if(!install_anti_debug_hooks()) { anti_debug_failure("apply"); restore_peb_flags(); return false; }
    if(!restore_anti_attach_entry()) { anti_debug_failure("apply"); stop_anti_debug_runtime(); return false; }
    state->anti_debug_stop=false;
    try { state->anti_debug_watcher=std::thread(anti_debug_watcher_main); }
    catch(...) {
        failed_anti_debug_name="watcher_thread";
        anti_debug_failure("apply");
        stop_anti_debug_runtime();
        return false;
    }
    return true;
}
bool stop_anti_debug_runtime() {
    state->anti_debug_stop.store(true,std::memory_order_release);
    if(state->anti_debug_watcher.joinable()) state->anti_debug_watcher.join();
    const bool anti_attach_restored=restore_saved_anti_attach_entry();
    restore_peb_flags();
    if(state->anti_hooks_created) remove_anti_hooks();
    if(!anti_attach_restored) anti_debug_failure("restore");
    return anti_attach_restored;
}
void peer_info(Record& r,void* peer) {
    r.peer=reinterpret_cast<std::uintptr_t>(peer);
    std::uint8_t fields[0x40]{};
    if(read_self(peer,fields,sizeof(fields))) {
        r.peer_valid=true; r.connect_id=get<std::uint32_t>(fields,0x1c);
        std::memcpy(r.ip,fields+0x24,4); r.port=get<std::uint16_t>(fields,0x28);
    }
}
void packet_info(Record& r,Packet562* packet) {
    Packet562 snapshot{};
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
    SetConsoleTitleW(L"Growtopia 5.63 packet logger");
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
bool is_integrity_report(Packet562* packet,Packet562& snapshot) {
    // Classification must not depend on capture allocation/queue/disk success.
    std::uint8_t prefix[5]{};
    return read_self(packet,&snapshot,sizeof(snapshot)) && snapshot.length>=sizeof(prefix)
        && read_self(snapshot.data,prefix,sizeof(prefix))
        && get<std::uint32_t>(prefix,0)==4 && prefix[4]==0x19;
}
int WINAPI send_hook(void* peer,std::uint8_t channel,Packet562* packet) {
    const DWORD entry_error=GetLastError(); Active active;
    Packet562 snapshot{};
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
void received(void* host,Event562* event,int result,const char* site) noexcept {
    if(result!=1 || !state->enabled.load()) return;
    try {
        Event562 snapshot{};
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
int WINAPI service_hook(void* host,Event562* event,std::uint32_t timeout) {
    Active active; const bool outer=receive_depth++==0;
    const int result=state->service(host,event,timeout); const DWORD result_error=GetLastError();
    if(outer) received(host,event,result,"host_service");
    --receive_depth; SetLastError(result_error); return result;
}
int WINAPI check_hook(void* host,Event562* event) {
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
struct RuntimePatch {
    const char* name;
    std::uintptr_t rva;
    const char* context_hex;
    std::size_t write_offset;
    const char* original_hex;
    const char* patched_hex;
};
// Exact 5.63 runtime-analysis bytes. Each context is verified before any write.
const RuntimePatch runtime_patches[]={
    // GameLogicComponent::OnUpdate: skip error-49 MessageBox/OnExitApp branch.
    {"error_49_mutex_bypass",0x5629c4,
     "4c8d0565ab080133d2b90100000051e84b84e3014885c00f8485000000",23,
     "0f8485000000","eb0490909090"},
    // GameLogicComponent::OnUpdate: always take the WorldRenderer::OnUpdate path.
    {"code_modified_guard_bypass",0x5627a5,
     "833d4c235b01007572488b8328010000",7,
     "7572","9090"},
    // NetAvatar::DataUpdate: skip the Cheat Engine window report (reason 8).
    {"cheat_engine_tool_scan_bypass",0x5059d2,
     "4885db745483be9002000000754bc786",3,
     "7454","eb54"},
    // NetAvatar::DataUpdate: skip the VEH debugger-DLL report (reason 13).
    {"veh_debugger_tool_scan_bypass",0x505d8c,
     "83be9002000000754bc786900200000d",0,
     "83be","eb52"},
    // AudioCallback process scanner: always return false (no reason-8 report).
    {"process_scanner_bypass",0x9fc130,
     "48895c2408488974241048897c241855",0,
     "48895c","31c0c3"},
};
constexpr std::size_t runtime_patch_count=sizeof(runtime_patches)/sizeof(runtime_patches[0]);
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
      <<",\"suppress_app_integrity_fail\":true,\"local_integrity_patches\":[";
    if(!fixture && !state->skip_integrity_patches) for(std::size_t i=0;i<runtime_patch_count;i++) {
        if(i) state->metadata<<',';
        state->metadata<<'"'<<runtime_patches[i].name<<'"';
    }
    state->metadata<<"]"
      <<",\"anti_debug_bypasses\":[";
    if(!fixture && !state->skip_anti_debug) for(std::size_t i=0;i<anti_debug_pass_count;i++) {
        if(i) state->metadata<<',';
        state->metadata<<'"'<<anti_debug_passes[i]<<'"';
    }
    state->metadata<<"]"
      <<",\"profile_executable_sha256\":"<<(fixture?"null":"\"a1cfae9542e76f3da536eaddd664a693f937c673b6129c74fd46bd75032d66b2\"")<<"}\n";
    state->metadata.flush(); return state->metadata && state->bytes;
}
void hook_failure(const char* operation,MH_STATUS status,DWORD windows_error) {
    // Separate file: the packet writer may already own events.jsonl.
    std::ofstream diagnostic(state->directory/L"hook-error.json",std::ios::binary);
    diagnostic<<"{\"operation\":\""<<operation<<"\",\"minhook_status\":"<<static_cast<int>(status)
      <<",\"minhook_name\":\""<<MH_StatusToString(status)<<"\",\"windows_last_error\":"<<windows_error<<"}\n";
}
const char* failed_patch_name=nullptr;
const char* failed_patch_stage=nullptr;
DWORD failed_patch_error=0;
bool decode_hex(const char* hex,std::vector<std::uint8_t>& out) {
    if(!hex) return false;
    const auto length=std::strlen(hex);
    if(length%2) return false;
    auto nibble=[](char c)->int {
        if(c>='0'&&c<='9') return c-'0';
        if(c>='a'&&c<='f') return c-'a'+10;
        if(c>='A'&&c<='F') return c-'A'+10;
        return -1;
    };
    out.resize(length/2);
    for(std::size_t i=0;i<out.size();i++) {
        const int high=nibble(hex[i*2]),low=nibble(hex[i*2+1]);
        if(high<0 || low<0) return false;
        out[i]=static_cast<std::uint8_t>((high<<4)|low);
    }
    return true;
}
bool decode_patch(const RuntimePatch& spec,std::vector<std::uint8_t>& context,
                  std::vector<std::uint8_t>& original,std::vector<std::uint8_t>& patched) {
    if(!decode_hex(spec.context_hex,context) || !decode_hex(spec.original_hex,original)
       || !decode_hex(spec.patched_hex,patched)) return false;
    if(original.empty() || original.size()!=patched.size() || spec.write_offset>context.size()
       || original.size()>context.size()-spec.write_offset) return false;
    return std::memcmp(context.data()+spec.write_offset,original.data(),original.size())==0;
}
bool patch_context_matches(const RuntimePatch& spec,std::uintptr_t address) {
    std::vector<std::uint8_t> context,original,patched;
    if(!decode_patch(spec,context,original,patched)) return false;
    std::vector<std::uint8_t> actual(context.size());
    return read_self(reinterpret_cast<void*>(address),actual.data(),actual.size()) && actual==context;
}
struct ThreadFreeze {
    std::vector<HANDLE> threads;
    bool frozen=false;
    bool freeze() {
        const DWORD process_id=GetCurrentProcessId(),self=GetCurrentThreadId();
        HANDLE snapshot=CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD,0);
        if(snapshot==INVALID_HANDLE_VALUE) return false;
        THREADENTRY32 entry{}; entry.dwSize=sizeof(entry);
        bool okay=true;
        if(Thread32First(snapshot,&entry)) {
            do {
                if(entry.th32OwnerProcessID!=process_id || entry.th32ThreadID==self) continue;
                HANDLE thread=OpenThread(THREAD_SUSPEND_RESUME|SYNCHRONIZE,FALSE,entry.th32ThreadID);
                if(!thread) {
                    // The thread may exit between snapshot enumeration and OpenThread.
                    if(GetLastError()!=ERROR_INVALID_PARAMETER) { okay=false; break; }
                    continue;
                }
                threads.push_back(thread);
            } while(Thread32Next(snapshot,&entry));
        } else okay=false;
        CloseHandle(snapshot);
        if(!okay) {
            for(auto thread:threads) if(thread) CloseHandle(thread);
            threads.clear(); return false;
        }
        for(std::size_t i=0;i<threads.size();++i) {
            HANDLE thread=threads[i];
            if(SuspendThread(thread)==static_cast<DWORD>(-1)) {
                if(WaitForSingleObject(thread,0)==WAIT_OBJECT_0) {
                    CloseHandle(thread); threads[i]=nullptr; continue;
                }
                for(std::size_t j=0;j<i;j++) if(threads[j]) ResumeThread(threads[j]);
                for(auto active:threads) if(active) CloseHandle(active);
                threads.clear(); return false;
            }
        }
        frozen=true; return true;
    }
    void unfreeze() {
        if(frozen) for(auto thread:threads) if(thread) ResumeThread(thread);
        for(auto thread:threads) if(thread) CloseHandle(thread);
        threads.clear(); frozen=false;
    }
    ~ThreadFreeze() { unfreeze(); }
};
bool transform_patch(std::uintptr_t address,const RuntimePatch& spec,bool restore) {
    failed_patch_stage=nullptr; failed_patch_error=0;
    std::vector<std::uint8_t> context,original,patched;
    if(!decode_patch(spec,context,original,patched)) { failed_patch_stage="decode"; return false; }
    std::vector<std::uint8_t> patched_context=context;
    std::memcpy(patched_context.data()+spec.write_offset,patched.data(),patched.size());
    const auto& expected=restore?patched_context:context;
    const auto& destination=restore?context:patched_context;
    const auto& replacement=restore?original:patched;
    std::vector<std::uint8_t> actual(context.size());
    // Allocate before freezing other threads; nothing below may take the heap lock.
    ThreadFreeze freeze;
    if(!freeze.freeze()) { failed_patch_stage="freeze"; failed_patch_error=GetLastError(); return false; }
    if(!read_self(reinterpret_cast<void*>(address),actual.data(),actual.size()) || actual!=expected) {
        failed_patch_stage="context"; failed_patch_error=GetLastError(); return false;
    }
    auto* target=reinterpret_cast<std::uint8_t*>(address+spec.write_offset);
    MEMORY_BASIC_INFORMATION memory{};
    const bool externalWritable=VirtualQuery(target,&memory,sizeof(memory))==sizeof(memory)
        && memory.State==MEM_COMMIT && memory.Protect==PAGE_EXECUTE_READWRITE
        && reinterpret_cast<std::uintptr_t>(target)>=reinterpret_cast<std::uintptr_t>(memory.BaseAddress)
        && reinterpret_cast<std::uintptr_t>(target)+replacement.size()
            <=reinterpret_cast<std::uintptr_t>(memory.BaseAddress)+memory.RegionSize;
    DWORD old=0; bool protectionChanged=false;
    if(!externalWritable) {
        if(!VirtualProtect(target,replacement.size(),PAGE_EXECUTE_READWRITE,&old)) {
            failed_patch_stage="protect"; failed_patch_error=GetLastError(); return false;
        }
        protectionChanged=true;
    }
    std::memcpy(target,replacement.data(),replacement.size());
    FlushInstructionCache(GetCurrentProcess(),target,replacement.size());
    if(protectionChanged) {
        DWORD ignored=0;
        const bool protection_restored=VirtualProtect(target,replacement.size(),old,&ignored)!=0;
        if(!protection_restored) { failed_patch_stage="restore_protection"; failed_patch_error=GetLastError(); return false; }
    }
    if(!read_self(reinterpret_cast<void*>(address),actual.data(),actual.size()) || actual!=destination) {
        failed_patch_stage="verify"; failed_patch_error=GetLastError(); return false;
    }
    return true;
}
bool apply_runtime_patches(std::uintptr_t base) {
    failed_patch_name=nullptr; failed_patch_stage=nullptr; failed_patch_error=0;
    for(const auto& spec:runtime_patches) {
        if(!patch_context_matches(spec,base+spec.rva)) {
            failed_patch_name=spec.name; failed_patch_stage="precheck"; failed_patch_error=GetLastError(); return false;
        }
    }
    std::size_t applied=0;
    for(const auto& spec:runtime_patches) {
        if(!transform_patch(base+spec.rva,spec,false)) {
            failed_patch_name=spec.name;
            const char* apply_stage=failed_patch_stage;
            const DWORD apply_error=failed_patch_error;
            bool rollback_ok=true;
            if(transform_patch(base+spec.rva,spec,true)) state->restored_sites++;
            else rollback_ok=false;
            for(std::size_t i=applied;i>0;--i) {
                if(transform_patch(base+runtime_patches[i-1].rva,runtime_patches[i-1],true)) state->restored_sites++;
                else rollback_ok=false;
            }
            failed_patch_stage=apply_stage; failed_patch_error=apply_error;
            if(rollback_ok) { state->patches_active=false; state->patched_sites=0; }
            return false;
        }
        applied++;
        state->patched_sites++;
        state->patches_active=true;
    }
    return true;
}
bool restore_runtime_patches(std::uintptr_t base) {
    bool okay=true;
    for(std::size_t i=runtime_patch_count;i>0;--i) {
        const auto& spec=runtime_patches[i-1];
        if(transform_patch(base+spec.rva,spec,true)) state->restored_sites++;
        else { okay=false; failed_patch_name=spec.name; }
    }
    if(okay) state->patches_active=false;
    return okay;
}
void patch_failure(const char* operation) {
    std::ofstream diagnostic(state->directory/L"patch-error.json",std::ios::binary);
    diagnostic<<"{\"operation\":\""<<operation<<"\",\"patch\":\""
      <<(failed_patch_name?failed_patch_name:"unknown")<<"\",\"stage\":\""
      <<(failed_patch_stage?failed_patch_stage:"unknown")<<"\",\"windows_last_error\":"
      <<failed_patch_error<<"}\n";
}
DWORD start(void* send,void* service,void* check,Destroy562 destroy,bool fixture) {
    if(!state) state=new State;
    std::lock_guard<std::mutex> lock(state->control);
    if(state->ever_started) return 10;
    {
        wchar_t flag[8]{};
        state->skip_integrity_patches=GetEnvironmentVariableW(L"GT562_DISABLE_INTEGRITY_PATCHES",flag,8)>0 && flag[0]==L'1';
        flag[0]=0;
        state->skip_anti_debug=GetEnvironmentVariableW(L"GT562_DISABLE_ANTI_DEBUG",flag,8)>0 && flag[0]==L'1';
        flag[0]=0;
        state->skip_packet_hooks=GetEnvironmentVariableW(L"GT562_DISABLE_PACKET_HOOKS",flag,8)>0 && flag[0]==L'1';
    }
    state->targets[0]=send; state->targets[1]=service; state->targets[2]=check;
    state->destroy=destroy;
    if(!initialize_console()) return 25;
    if(!initialize_files(fixture)) return 11;
    console_write("[packet logger started; TX/RX previews, integrity reports suppressed]\r\nCapture: "+state->directory.string()+"\r\n");
    if(MH_Initialize()!=MH_OK) return 12;
    if(!state->skip_packet_hooks) {
        LPVOID originals[3]{};
        void* detours[3]={reinterpret_cast<void*>(send_hook),reinterpret_cast<void*>(service_hook),reinterpret_cast<void*>(check_hook)};
        for(unsigned i=0;i<3;i++) {
            if(MH_CreateHook(state->targets[i],detours[i],&originals[i])!=MH_OK) { MH_Uninitialize(); return 13+i; }
        }
        state->send=reinterpret_cast<Send562>(originals[0]);
        state->service=reinterpret_cast<Service562>(originals[1]);
        state->check=reinterpret_cast<Check562>(originals[2]);
    }
    const std::uintptr_t module_base=reinterpret_cast<std::uintptr_t>(GetModuleHandleW(nullptr));
    if(!fixture && !state->skip_integrity_patches && !apply_runtime_patches(module_base)) {
        patch_failure("apply");
        MH_Uninitialize(); return 26;
    }
    if(!fixture && !state->skip_anti_debug && !start_anti_debug_runtime()) {
        if(state->patches_active) restore_runtime_patches(module_base);
        MH_Uninitialize(); return 27;
    }
    try { state->writer=std::thread(writer_main); }
    catch(...) {
        stop_anti_debug_runtime();
        if(state->patches_active) restore_runtime_patches(module_base);
        MH_Uninitialize(); return 18;
    }
    state->ever_started=true;
    bool queue_failed=false;
    if(!state->skip_packet_hooks) {
        for(auto target:state->targets) if(MH_QueueEnableHook(target)!=MH_OK) { queue_failed=true; break; }
    }
    if(!queue_failed && !fixture) {
        for(std::size_t i=0;i<state->anti_target_count;i++) {
            if(MH_QueueEnableHook(state->anti_targets[i])!=MH_OK) { queue_failed=true; break; }
        }
    }
    if(queue_failed) {
        state->finish=true; state->ready.notify_one(); state->writer.join();
        stop_anti_debug_runtime();
        if(state->patches_active) restore_runtime_patches(module_base);
        MH_Uninitialize(); return 16;
    }
    state->enabled=true;
    const auto apply_status=MH_ApplyQueued();
    const DWORD apply_error=GetLastError();
    if(apply_status!=MH_OK) {
        hook_failure("MH_ApplyQueued(enable)",apply_status,apply_error);
        state->enabled=false; state->finish=true; state->ready.notify_one(); state->writer.join();
        stop_anti_debug_runtime();
        if(state->patches_active) restore_runtime_patches(module_base);
        MH_Uninitialize(); return 17;
    }
    return 0;
}
bool match(void* target,const char* hex) {
    std::uint8_t actual[32]; if(!read_self(target,actual,sizeof(actual))) return false;
    for(unsigned i=0;i<32;i++) { unsigned value=0; std::istringstream in(std::string(hex+i*2,2)); in>>std::hex>>value; if(actual[i]!=value) return false; }
    return true;
}
}

extern "C" __declspec(dllexport) DWORD WINAPI Gt562Start(void*) {
    auto base=reinterpret_cast<std::uintptr_t>(GetModuleHandleW(nullptr));
    IMAGE_DOS_HEADER dos{}; if(!read_self(reinterpret_cast<void*>(base),&dos,sizeof(dos)) || dos.e_magic!=IMAGE_DOS_SIGNATURE) return 20;
    IMAGE_NT_HEADERS64 nt{}; if(!read_self(reinterpret_cast<void*>(base+dos.e_lfanew),&nt,sizeof(nt)) || nt.FileHeader.Machine!=IMAGE_FILE_MACHINE_AMD64 || nt.OptionalHeader.SizeOfImage!=59916288) return 21;
    void* send=reinterpret_cast<void*>(base+0xd44cd0),*service=reinterpret_cast<void*>(base+0xd452c0),*check=reinterpret_cast<void*>(base+0xd45270);
    if(!match(send,"48895c241055565741544155415641574883ec6083793805498bd8440fb6e248") ||
       !match(service,"48895c240848896c2418488974242057415641574883ec30458bf0488bfa488b") ||
       !match(check,"4885d27506b8ffffffffc333c089024889420848894218e9640a0000cccccccc") ||
       !match(reinterpret_cast<void*>(base+0xd43b10),"4885c97434534883ec20488b4120488bd94885c07402ffd0f6430804750e488b")) return 22;
    try { return start(send,service,check,reinterpret_cast<Destroy562>(base+0xd43b10),false); } catch(...) { return 23; }
}
extern "C" __declspec(dllexport) DWORD WINAPI Gt562StartFixture(FixtureConfig562* config) {
    wchar_t path[MAX_PATH]; GetModuleFileNameW(nullptr,path,MAX_PATH);
    if(std::filesystem::path(path).filename()!=L"gt562_capture_fixture.exe" || !config || config->magic!=FixtureMagic562 || !config->destroy) return 24;
    try { return start(reinterpret_cast<void*>(config->send),reinterpret_cast<void*>(config->service),reinterpret_cast<void*>(config->check),config->destroy,true); } catch(...) { return 23; }
}
extern "C" __declspec(dllexport) DWORD WINAPI Gt562Stop(void*) {
    if(!state) return 30;
    std::lock_guard<std::mutex> lock(state->control);
    state->enabled=false;
    bool disable_failed=false;
    if(!state->skip_packet_hooks) {
        for(auto target:state->targets) if(MH_QueueDisableHook(target)!=MH_OK) disable_failed=true;
    }
    if(state->anti_hooks_created) {
        for(std::size_t i=0;i<state->anti_target_count;i++) {
            if(MH_QueueDisableHook(state->anti_targets[i])!=MH_OK) disable_failed=true;
        }
    }
    if(disable_failed) return 31;
    if(MH_ApplyQueued()!=MH_OK) return 32;
    for(unsigned i=0;state->active.load()!=0 && i<5000;i++) Sleep(1);
    if(state->active.load()!=0) return 33; // Keep trampolines resident.
    const bool anti_debug_restored=stop_anti_debug_runtime();
    bool patches_restored=true;
    if(state->patches_active) {
        patches_restored=restore_runtime_patches(reinterpret_cast<std::uintptr_t>(GetModuleHandleW(nullptr)));
        if(!patches_restored) patch_failure("restore");
    }
    state->finish=true; state->ready.notify_one();
    if(state->writer.joinable()) state->writer.join();
    // Retain trampolines and DLL until process exit; do not race late entries.
    if(!patches_restored) return 35;
    if(!anti_debug_restored) return 36;
    return state->write_errors.load()?34:0;
}
extern "C" __declspec(dllexport) DWORD WINAPI Gt562FixturePatchTest(void) {
    void* page=VirtualAlloc(nullptr,4096,MEM_COMMIT|MEM_RESERVE,PAGE_EXECUTE_READWRITE);
    if(!page) return 40;
    try {
        const std::uint8_t initial[8]={0x90,0x90,0x90,0x90,0x90,0x90,0x90,0x90};
        std::memcpy(page,initial,sizeof(initial));
        DWORD ignored=0;
        if(!VirtualProtect(page,sizeof(initial),PAGE_EXECUTE_READ,&ignored)) { VirtualFree(page,0,MEM_RELEASE); return 41; }
        FlushInstructionCache(GetCurrentProcess(),page,sizeof(initial));
        auto protection_is_read=[&] {
            MEMORY_BASIC_INFORMATION info{};
            return VirtualQuery(page,&info,sizeof(info))==sizeof(info) && info.Protect==PAGE_EXECUTE_READ;
        };
        const RuntimePatch bad{"self_test_bad",0,"9190909090909090",2,"9090","c3c3"};
        if(transform_patch(reinterpret_cast<std::uintptr_t>(page),bad,false)) { VirtualFree(page,0,MEM_RELEASE); return 42; }
        const RuntimePatch good{"self_test",0,"9090909090909090",2,"9090","c3c3"};
        if(!transform_patch(reinterpret_cast<std::uintptr_t>(page),good,false) || !protection_is_read()) { VirtualFree(page,0,MEM_RELEASE); return 43; }
        std::uint8_t after[8]{};
        if(!read_self(page,after,sizeof(after)) || after[2]!=0xc3 || after[3]!=0xc3) { VirtualFree(page,0,MEM_RELEASE); return 44; }
        if(transform_patch(reinterpret_cast<std::uintptr_t>(page),good,false)) { VirtualFree(page,0,MEM_RELEASE); return 45; }
        if(!transform_patch(reinterpret_cast<std::uintptr_t>(page),good,true) || !protection_is_read()) { VirtualFree(page,0,MEM_RELEASE); return 46; }
        if(!read_self(page,after,sizeof(after)) || std::memcmp(after,initial,sizeof(initial))!=0) { VirtualFree(page,0,MEM_RELEASE); return 47; }
    } catch(...) { VirtualFree(page,0,MEM_RELEASE); return 48; }
    VirtualFree(page,0,MEM_RELEASE);
    return 0;
}
extern "C" __declspec(dllexport) DWORD WINAPI Gt562FixturePath(wchar_t* destination) {
    if(!state || !destination) return 1;
    auto path=state->directory.wstring(); if(path.size()>=1024) return 2;
    std::memcpy(destination,path.c_str(),(path.size()+1)*sizeof(wchar_t)); return 0;
}
BOOL WINAPI DllMain(HINSTANCE module,DWORD reason,LPVOID) {
    if(reason==DLL_PROCESS_ATTACH) DisableThreadLibraryCalls(module);
    return TRUE;
}
