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
static std::vector<Event559> pending;
static std::size_t pending_index=0;
NOINLINE int WINAPI FixtureSend(void*,std::uint8_t,Packet559* packet) {
    if(!packet) return -1;
    if(packet->flags & 0x80000000U) { SetLastError(0x5597); return -7; }
    delete[] static_cast<std::uint8_t*>(packet->data);
    packet->data=nullptr; SetLastError(0x5591); return 0;
}
NOINLINE int WINAPI FixtureCheck(void*,Event559* event) {
    if(!event) return -1;
    if(pending_index>=pending.size()) { event->type=0; return 0; }
    *event=pending[pending_index++]; SetLastError(0x5592); return 1;
}
NOINLINE int WINAPI FixtureService(void* host,Event559* event,std::uint32_t) {
    const int result=FixtureCheck(host,event); SetLastError(0x5593); return result;
}
static void require(bool condition,const char* message) { if(!condition) throw std::runtime_error(message); }
static Packet559 make_packet(const std::vector<std::uint8_t>& bytes,std::uint32_t flags) {
    Packet559 packet{}; packet.flags=flags; packet.length=bytes.size();
    if(!bytes.empty()) { packet.data=new std::uint8_t[bytes.size()]; std::memcpy(packet.data,bytes.data(),bytes.size()); }
    return packet;
}
int main() {
    try {
        auto library=LoadLibraryW(L"gt559_logger.dll"); require(library!=nullptr,"DLL could not be loaded");
        auto start=reinterpret_cast<DWORD(WINAPI*)(FixtureConfig559*)>(GetProcAddress(library,"Gt559StartFixture"));
        auto stop=reinterpret_cast<DWORD(WINAPI*)(void*)>(GetProcAddress(library,"Gt559Stop"));
        auto path=reinterpret_cast<DWORD(WINAPI*)(wchar_t*)>(GetProcAddress(library,"Gt559FixturePath"));
        require(start && stop && path,"Missing DLL export");
        FixtureConfig559 config{FixtureMagic559,FixtureSend,FixtureService,FixtureCheck};
        require(start(&config)==0,"Hooks did not start");
        std::uint8_t peer[0x40]{}; const std::uint32_t connect_id=123;
        std::memcpy(peer+0x1c,&connect_id,4); peer[0x24]=127; peer[0x27]=1;
        const std::uint16_t port=17091; std::memcpy(peer+0x28,&port,2);
        volatile Send559 send=FixtureSend; volatile Service559 service=FixtureService; volatile Check559 check=FixtureCheck;
        std::vector<std::uint8_t> tx{3,0,0,0,'a','c','t','i','o','n','|','t','e','s','t','\n',0};
        auto accepted=make_packet(tx,1);
        require(send(peer,2,&accepted)==0 && GetLastError()==0x5591,"Send result/last-error changed");
        require(accepted.data==nullptr,"Original send was not called");
        auto rejected=make_packet(tx,0x80000000U);
        require(send(peer,3,&rejected)==-7 && GetLastError()==0x5597,"Rejected send changed");
        delete[] static_cast<std::uint8_t*>(rejected.data);
        auto empty=make_packet({},0); require(send(peer,0,&empty)==0,"Empty send changed");
        std::vector<std::uint8_t> rx(300000,0x5a); rx[0]=4; rx[1]=rx[2]=rx[3]=0;
        auto incoming=make_packet(rx,1);
        Event559 connected{}; connected.type=1; connected.peer=peer;
        Event559 received{}; received.type=3; received.peer=peer; received.channel=1; received.packet=&incoming;
        Event559 disconnected{}; disconnected.type=2; disconnected.peer=peer; disconnected.data=7;
        pending={connected,received,disconnected}; Event559 event{};
        require(check(peer,&event)==1 && event.type==1 && GetLastError()==0x5592,"Check-event changed");
        require(service(peer,&event,0)==1 && event.type==3 && GetLastError()==0x5593,"Nested receive changed");
        delete[] static_cast<std::uint8_t*>(incoming.data); incoming.data=nullptr;
        require(check(peer,&event)==1 && event.type==2,"Disconnect changed");
        require(service(peer,&event,0)==0,"Empty service changed");
        Sleep(200); require(stop(nullptr)==0,"Stop failed");
        auto after=make_packet(tx,1); require(send(peer,0,&after)==0,"Original send was not restored");
        wchar_t output[1024]{}; require(path(output)==0,"Capture path missing");
        std::wcout<<L"FIXTURE_CAPTURE="<<output<<L"\n";
        std::cout<<"Fixture passed: copied before free, accepted/rejected/empty sends, nested receive, events, last-error and stop.\n";
        // DLL and trampolines remain resident until exit, matching production.
        return 0;
    } catch(const std::exception& error) { std::cerr<<error.what()<<'\n'; return 1; }
}
