// SPDX-License-Identifier: MIT
#include "capture_abi.h"
#include <cstring>
#include <iostream>
#include <stdexcept>
#include <vector>

#if defined(__GNUC__)
#define NOINLINE __attribute__((noinline))
#else
#define NOINLINE __declspec(noinline)
#endif
static std::vector<Event562> pending;
static std::size_t pending_index=0;
static unsigned send_calls=0,destroy_calls=0;
NOINLINE int WINAPI FixtureSend(void*,std::uint8_t,Packet562* packet) {
    ++send_calls;
    if(!packet) return -1;
    if(packet->flags & 0x80000000U) { SetLastError(0x5597); return -7; }
    delete[] static_cast<std::uint8_t*>(packet->data);
    packet->data=nullptr; SetLastError(0x5591); return 0;
}
static void WINAPI FixtureDestroy(Packet562* packet) {
    ++destroy_calls;
    delete[] static_cast<std::uint8_t*>(packet->data);
    packet->data=nullptr;
    SetLastError(0x559f);
}
NOINLINE int WINAPI FixtureCheck(void*,Event562* event) {
    if(!event) return -1;
    if(pending_index>=pending.size()) { event->type=0; return 0; }
    *event=pending[pending_index++]; SetLastError(0x5592); return 1;
}
NOINLINE int WINAPI FixtureService(void* host,Event562* event,std::uint32_t) {
    const int result=FixtureCheck(host,event); SetLastError(0x5593); return result;
}
static void require(bool condition,const char* message) { if(!condition) throw std::runtime_error(message); }
static Packet562 make_packet(const std::vector<std::uint8_t>& bytes,std::uint32_t flags) {
    Packet562 packet{}; packet.flags=flags; packet.length=bytes.size();
    if(!bytes.empty()) { packet.data=new std::uint8_t[bytes.size()]; std::memcpy(packet.data,bytes.data(),bytes.size()); }
    return packet;
}
template<class F> static DWORD control(F call,bool external) {
    if(!external) return call();
    struct Page { void* address; DWORD old; };
    std::vector<Page> pages;
    void* targets[]={reinterpret_cast<void*>(FixtureSend),reinterpret_cast<void*>(FixtureService),reinterpret_cast<void*>(FixtureCheck)};
    auto restore=[&] {
        bool good=true;
        for(auto it=pages.rbegin();it!=pages.rend();++it) {
            DWORD ignored=0; good=VirtualProtectEx(GetCurrentProcess(),it->address,4096,it->old,&ignored)&&good;
        }
        return good;
    };
    for(auto target:targets) {
        auto page=reinterpret_cast<void*>(reinterpret_cast<std::uintptr_t>(target)&~std::uintptr_t(4095));
        bool seen=false; for(auto entry:pages) if(entry.address==page) seen=true;
        if(seen) continue;
        DWORD old=0;
        if(!VirtualProtectEx(GetCurrentProcess(),page,4096,PAGE_EXECUTE_READWRITE,&old)) { restore(); throw std::runtime_error("Fixture protection transition failed"); }
        pages.push_back({page,old});
    }
    DWORD result;
    try { result=call(); } catch(...) { restore(); throw; }
    require(restore(),"Fixture protection restoration failed");
    for(auto entry:pages) {
        MEMORY_BASIC_INFORMATION info{};
        require(VirtualQuery(entry.address,&info,sizeof(info))==sizeof(info)&&info.Protect==entry.old,"Fixture protection was not restored");
    }
    return result;
}
template<class F> static auto paced(F call) {
    return [call](auto... args) {
        const int result=call(args...); const DWORD error=GetLastError();
        // The production capture queue is intentionally lossy under contention.
        // Let its writer drain between fixture calls so byte audits are stable.
        Sleep(5); SetLastError(error); return result;
    };
}
int main(int argc,char** argv) {
    try {
        const bool external=argc>1 && std::strcmp(argv[1],"--external-protection")==0;
        auto library=LoadLibraryW(L"gt562_logger.dll"); require(library!=nullptr,"DLL could not be loaded");
        auto start=reinterpret_cast<DWORD(WINAPI*)(FixtureConfig562*)>(GetProcAddress(library,"Gt562StartFixture"));
        auto stop=reinterpret_cast<DWORD(WINAPI*)(void*)>(GetProcAddress(library,"Gt562Stop"));
        auto path=reinterpret_cast<DWORD(WINAPI*)(wchar_t*)>(GetProcAddress(library,"Gt562FixturePath"));
        auto patch_test=reinterpret_cast<DWORD(WINAPI*)(void)>(GetProcAddress(library,"Gt562FixturePatchTest"));
        require(start && stop && path && patch_test,"Missing DLL export");
        require(patch_test()==0,"Patch engine fingerprint/apply/restore test failed");
        FixtureConfig562 config{FixtureMagic562,FixtureSend,FixtureService,FixtureCheck,FixtureDestroy};
        const DWORD start_result=control([&]{return start(&config);},external);
        if(start_result!=0) throw std::runtime_error("Hooks did not start: "+std::to_string(start_result));
        std::uint8_t peer[0x40]{}; const std::uint32_t connect_id=123;
        std::memcpy(peer+0x1c,&connect_id,4); peer[0x24]=127; peer[0x27]=1;
        const std::uint16_t port=17091; std::memcpy(peer+0x28,&port,2);
        volatile Send562 send_target=FixtureSend; volatile Service562 service_target=FixtureService; volatile Check562 check_target=FixtureCheck;
        auto send=paced(send_target); auto service=paced(service_target); auto check=paced(check_target);
        std::vector<std::uint8_t> tx{3,0,0,0,'a','c','t','i','o','n','|','t','e','s','t','\n',0};
        auto accepted=make_packet(tx,1);
        require(send(peer,2,&accepted)==0 && GetLastError()==0x5591,"Send result/last-error changed");
        require(accepted.data==nullptr,"Original send was not called");
        auto rejected=make_packet(tx,0x80000000U);
        require(send(peer,3,&rejected)==-7 && GetLastError()==0x5597,"Rejected send changed");
        delete[] static_cast<std::uint8_t*>(rejected.data);
        auto empty=make_packet({},0); require(send(peer,0,&empty)==0,"Empty send changed");
        // Calls go through installed native hooks, not a standalone predicate.
        std::vector<std::uint8_t> report(61,0); report[0]=4; report[4]=0x19; report[24]=10;
        const auto calls_before=send_calls;
        auto blocked=make_packet(report,1);
        SetLastError(0x559a);
        require(send(peer,0,&blocked)==0 && GetLastError()==0x559a,"Suppressed send status/last-error changed");
        require(blocked.data==nullptr && destroy_calls==1,"Suppressed unreferenced packet not consumed");
        report[24]=8; // Suppress every reason, not just reason10.
        auto other_reason=make_packet(report,1);
        require(send(peer,1,&other_reason)==0 && other_reason.data==nullptr,"Other integrity reason escaped");
        auto shared=make_packet(report,1); shared.reference_count=2;
        require(send(peer,0,&shared)==0 && shared.data && shared.reference_count==2,"Shared packet ownership changed");
        delete[] static_cast<std::uint8_t*>(shared.data);
        auto short_report=make_packet({4,0,0,0,0x19},1);
        require(send(peer,0,&short_report)==0 && short_report.data==nullptr,"Identifiable short report escaped");
        require(send_calls==calls_before && destroy_calls==3,"Suppressed packets reached original sender or were double-freed");
        auto truncated=make_packet({4,0,0,0},1);
        require(send(peer,0,&truncated)==0 && !truncated.data,"Truncated unrelated packet filtered");
        auto other_subtype=make_packet({4,0,0,0,0x18},1);
        require(send(peer,0,&other_subtype)==0 && !other_subtype.data,"Other game subtype filtered");
        auto other_type=make_packet({3,0,0,0,0x19},1);
        require(send(peer,0,&other_type)==0 && !other_type.data,"Other application type filtered");
        require(send_calls==calls_before+3,"Ordinary traffic did not reach sender");
        std::vector<std::uint8_t> rx(300000,0x5a); rx[0]=4; rx[1]=rx[2]=rx[3]=0; rx[4]=0x19;
        auto incoming=make_packet(rx,1);
        Event562 connected{}; connected.type=1; connected.peer=peer;
        Event562 received{}; received.type=3; received.peer=peer; received.channel=1; received.packet=&incoming;
        Event562 disconnected{}; disconnected.type=2; disconnected.peer=peer; disconnected.data=7;
        pending={connected,received,disconnected}; Event562 event{};
        require(check(peer,&event)==1 && event.type==1 && GetLastError()==0x5592,"Check-event changed");
        require(service(peer,&event,0)==1 && event.type==3 && GetLastError()==0x5593,"Nested receive changed");
        delete[] static_cast<std::uint8_t*>(incoming.data); incoming.data=nullptr;
        require(check(peer,&event)==1 && event.type==2,"Disconnect changed");
        require(service(peer,&event,0)==0,"Empty service changed");
        Sleep(200); require(control([&]{return stop(nullptr);},external)==0,"Stop failed");
        auto console=CreateFileW(L"CONOUT$",GENERIC_READ,FILE_SHARE_READ|FILE_SHARE_WRITE,nullptr,OPEN_EXISTING,0,nullptr);
        require(console!=INVALID_HANDLE_VALUE,"Logger console missing");
        CONSOLE_SCREEN_BUFFER_INFO screen{};
        require(GetConsoleScreenBufferInfo(console,&screen)!=0,"Console buffer unavailable");
        std::string visible(static_cast<std::size_t>(screen.dwSize.X)*(screen.dwCursorPosition.Y+1),' ');
        DWORD visible_size=0;
        require(ReadConsoleOutputCharacterA(console,visible.data(),static_cast<DWORD>(visible.size()),{0,0},&visible_size)!=0,"Console output unreadable");
        CloseHandle(console); visible.resize(visible_size);
        require(visible.find("SUPPRESSED_APP_INTEGRITY_FAIL")!=std::string::npos,"Console missing suppression marker");
        require(visible.find("rx channel=1 bytes=300000")!=std::string::npos,"Console missing received packet");
        require(visible.find("action|test")!=std::string::npos && visible.find("[logger stopped]")!=std::string::npos,"Console missing text or stop status");
        auto after=make_packet(report,1); require(send(peer,0,&after)==0 && send_calls==calls_before+4,"Original send was not restored");
        wchar_t output[1024]{}; require(path(output)==0,"Capture path missing");
        std::wcout<<L"FIXTURE_CAPTURE="<<output<<L"\n";
        std::cout<<"Fixture passed: copied before free, accepted/rejected/empty sends, nested receive, events, last-error and stop.\n";
        std::cout<<"Integrity filter passed: all reasons, short prefix, shared ownership, receive passthrough and restored sender.\n";
        std::cout<<"Patch engine passed: fingerprint rejection, byte apply/readback and restoration.\n";
        if(external) std::cout<<"External protection ownership and restoration passed.\n";
        // DLL and trampolines remain resident until exit, matching production.
        return 0;
    } catch(const std::exception& error) { std::cerr<<error.what()<<'\n'; return 1; }
}
