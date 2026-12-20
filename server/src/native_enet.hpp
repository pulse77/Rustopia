// SPDX-License-Identifier: MIT
#pragma once
#include <array>

// The extra six bytes exist only on client datagrams. ENet computes CRC over
// the complete header plus *uncompressed* commands. Authenticate the frame's
// checksum before removing the prefix, then hand ordinary ENet the same
// commands with its own checksum. Peer/session dispatch remains in ENet.
namespace native_enet {
inline unsigned word(const unsigned char* p) { return (unsigned(p[0])<<8)|p[1]; }
inline bool prefixed(const unsigned char* p,size_t n,unsigned port) {
    return n>=6 && word(p)<=port && (word(p)^word(p+2))==port
        && (word(p+4)&0x9e2d)==0x920d;
}
inline int ENET_CALLBACK receive(ENetHost* host, ENetEvent*) {
    auto* data=host->receivedData;
    const size_t size=host->receivedDataLength;
    if(size<2) return 1;
    const bool modern=prefixed(data,size,host->address.port);
    const size_t prefix=modern?6:0;
    if(size<prefix+2) return 1;
    const auto tag=word(data+prefix);
    const size_t header=prefix+((tag&0x8000)?4:2)+(host->checksum?4:0);
    if(size<header+4) return 1;
    if(!modern) return 0;
    if(!host->checksum) return 1;
    auto peer=tag&0xfff;
    if(peer!=0xfff && peer>=host->peerCount) return 1;
    const enet_uint32 seed=peer==0xfff?0:host->peers[peer].connectID;
    std::array<enet_uint8,ENET_PROTOCOL_MAXIMUM_MTU> plain;
    if(size>plain.size()) return 1;
    std::memcpy(plain.data(),data,header);
    size_t length=size-header;
    if(tag&0x4000) {
        auto& codec=host->compressor;
        if(!codec.context || !codec.decompress) return 1;
        length=codec.decompress(codec.context,data+header,length,plain.data()+header,plain.size()-header);
        if(length<4 || length>plain.size()-header) return 1;
    } else std::memcpy(plain.data()+header,data+header,length);
    std::memcpy(plain.data()+header-4,&seed,4);
    ENetBuffer frame{};
    frame.data=plain.data();
    frame.dataLength=header+length;
    const auto crc=host->checksum(&frame,1);
    if(std::memcmp(data+header-4,&crc,4)!=0) return 1;
    // Leave the original compressed payload intact. ENet will decompress
    // and verify it in its usual receive path.
    frame.data=plain.data()+prefix;
    frame.dataLength-=prefix;
    const auto standard=host->checksum(&frame,1);
    std::memcpy(data+header-4,&standard,4);
    host->receivedData+=prefix;
    host->receivedDataLength-=prefix;
    return 0;
}
}
