// SPDX-License-Identifier: MIT
#pragma once

// GameLogicComponent case 0x16, Windows 5.63 140567613. Local policy:
// one outstanding sample, no session penalty on a stale or lost reply.
struct AppPing {
    uint64_t sent=0, next=0, rtt=0;
    uint32_t expected=0;
    bool pending=false;
    wire::Bytes request(uint64_t now) {
        auto challenge=int32_t(now&0x7fffffff);
        auto decimal=std::to_string(challenge);
        expected=wire::hash(wire::Bytes(decimal.begin(),decimal.end()));
        sent=now;
        next=now+5000;
        pending=true;
        return wire::update(22,{},-1,challenge);
    }
    bool receive(const unsigned char* p,size_t n,uint64_t now) {
        if(!pending || (n!=60 && n!=61) || wire::at32(p)!=4 || p[4]!=21 ||
           (wire::at32(p+16)&8) || wire::at32(p+12)!=expected || now<sent || now>=next)
            return false;
        pending=false;
        rtt=now-sent;
        return true;
    }
};

inline void transport_test() {
    auto check=[](bool ok) { if(!ok) throw std::runtime_error("transport regression"); };
    AppPing ping;
    auto request=ping.request(123);
    check(request[4]==22 && wire::at32(request.data()+24)==123);
    auto reply=wire::update(21,{});
    check(!ping.receive(reply.data(),reply.size(),130));
    wire::put32(reply,12,wire::hash({'1','2','3'}));
    reply.push_back(0);
    check(ping.receive(reply.data(),reply.size(),130) && ping.rtt==7);
    check(!ping.receive(reply.data(),reply.size(),131));
    ping.request(123);
    check(!ping.receive(reply.data(),reply.size(),5123));

    std::vector<std::string> items;
    auto fields=log_fields("action|trade_accept\nitem|2|4\nitem|12|1\n",items);
    check(fields.at("action")=="trade_accept" && items==std::vector<std::string>{"2|4","12|1"});
    ENetHost host{};
    host.address.port=0x4321;
    host.checksum=enet_crc32;
    // Four-byte sent-time header, anonymous initial peer, zero seed.
    wire::Bytes raw={0,1,0x43,0x20,0x92,0x0d,0x8f,0xff,0,1,0,0,0,0,1,2,3,4};
    ENetBuffer frame{};
    frame.data=raw.data();
    frame.dataLength=raw.size();
    wire::put32(raw,10,enet_crc32(&frame,1));
    host.receivedData=raw.data();
    host.receivedDataLength=raw.size();
    raw.back()^=1;
    check(native_enet::receive(&host,nullptr)==1);
    raw.back()^=1;
    check(native_enet::receive(&host,nullptr)==0 && host.receivedData==raw.data()+6);
    check(host.receivedDataLength==raw.size()-6);
    auto crc=wire::at32(raw.data()+10);
    wire::put32(raw,10,0);
    frame.data=host.receivedData;
    frame.dataLength=host.receivedDataLength;
    check(crc==enet_crc32(&frame,1));
    host.receivedDataLength=3;
    check(native_enet::receive(&host,nullptr)==1);
}
