// SPDX-License-Identifier: MIT
// Private loopback regression peer. Reads a mock session token from stdin.
#include <enet/enet.h>
#include <iostream>
#include <memory>
#include "protocol.hpp"

static void require(bool ok) {
    if(!ok) throw std::runtime_error("unexpected account probe response");
}

static void probe(int port,bool restore) {
    std::string token;
    require(bool(std::getline(std::cin,token)) && token.rfind("mock-",0)==0);
    std::unique_ptr<ENetHost,decltype(&enet_host_destroy)> host(
        enet_host_create(nullptr,1,2,0,0),enet_host_destroy);
    require(bool(host));
    host->checksum=enet_crc32;
    require(enet_host_compress_with_range_coder(host.get())==0);
    ENetAddress remote{};
    require(enet_address_set_host(&remote,"127.0.0.1")==0);
    remote.port=enet_uint16(port);
    auto peer=enet_host_connect(host.get(),&remote,2,0);
    require(peer!=nullptr);
    auto send_text=[&](uint32_t type,const std::string& text) {
        wire::Writer out;
        out.u32(type); out.raw(reinterpret_cast<const unsigned char*>(text.c_str()),text.size()+1);
        auto packet=enet_packet_create(out.data.data(),out.data.size(),ENET_PACKET_FLAG_RELIABLE);
        require(packet!=nullptr);
        if(enet_peer_send(peer,0,packet)) { enet_packet_destroy(packet); require(false); }
    };
    const auto started=enet_time_get();
    bool confirmed=false,accepted=false,changed=false;
    while(enet_time_get()-started<8000) {
        ENetEvent event{};
        int count=enet_host_service(host.get(),&event,100);
        require(count>=0 && event.type!=ENET_EVENT_TYPE_DISCONNECT);
        if(!count || event.type!=ENET_EVENT_TYPE_RECEIVE) continue;
        std::unique_ptr<ENetPacket,decltype(&enet_packet_destroy)> packet(event.packet,enet_packet_destroy);
        auto p=packet->data;
        auto n=packet->dataLength;
        require(n>=4);
        if(wire::at32(p)==1) {
            send_text(2,"protocol|228\nltoken|"+token+"\nplatformID|0,1,1\nadc|0\n");
            continue;
        }
        if(wire::at32(p)!=4) continue;
        wire::validate_update(p,n);
        if(p[4]==1) {
            auto args=wire::parse_variants(p+60,n-60);
            auto name=args.at(0).text;
            if(name=="OnSuperMainStartAcceptLogonHrdxs47254722215a") accepted=true;
            if(name=="SetHasGrowID") {
                require(accepted && args.at(2).text=="TestOne");
                confirmed=true;
                send_text(2,"action|enter_game\n");
            }
            if(name=="OnRequestWorldSelectMenu") send_text(3,"action|join_request\nname|ACCOUNT\n");
            if(name=="OnSetBaseWeather" && args.at(1).number==3 && changed) return;
        } else if(p[4]==4 && restore) {
            require(n>=82 && wire::at32(p+n-22)==3);
        } else if(p[4]==9) {
            require(confirmed);
            wire::Reader in(p+60,n-60);
            in.skip(5);
            unsigned dirt=0;
            for(auto i=in.u16();i;--i) {
                auto id=in.u16(); auto quantity=in.u8(); in.skip(1);
                if(id==2) dirt=quantity;
            }
            in.end();
            if(restore) { require(dirt==27); return; }
            if(!changed) {
                require(dirt==20);
                changed=true;
                send_text(2,"action|input\n|text|/give 2 7\n");
            } else {
                require(dirt==27);
                send_text(2,"action|input\n|text|/weather 3\n");
            }
        }
    }
    throw std::runtime_error("account probe timeout");
}

int main(int argc,char** argv) {
    if(argc!=3 || enet_initialize()!=0) return 1;
    int result=0;
    try { probe(std::stoi(argv[1]),std::string(argv[2])=="restore"); }
    catch(const std::exception& e) { std::cerr<<e.what()<<std::endl; result=1; }
    enet_deinitialize();
    return result;
}
