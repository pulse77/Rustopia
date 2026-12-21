// SPDX-License-Identifier: MIT
// Thrown-item visuals: game update 19 with the kind in header byte 3 (wire byte 7).
// Layouts from the historical ThrowItem functions; delay in ms at wire byte 24.
#pragma once
namespace throws {
inline wire::Bytes packet(uint8_t kind,int32_t net,uint32_t second,uint16_t item,unsigned count,unsigned delay) {
    auto b=wire::update(19,{},net,0);
    b[7]=kind; wire::put32(b,12,second); wire::put32(b,24,delay); wire::put32(b,48,item); wire::put32(b,52,count);
    return b;
}
// ThrowItemAtPlayerFromPlayer @005871e0 (kind 3).
inline wire::Bytes throw_at_player(uint32_t from,uint32_t to,uint16_t item,unsigned count=1) { return packet(3,int32_t(to),from,item,count,0); }
// ThrowItemAtPositionFromPlayer @00587300 (kind 4).
inline wire::Bytes throw_at_position(uint32_t from,float x,float y,uint16_t item,unsigned count=1,unsigned delay=0) {
    auto b=packet(4,0,from,item,count,delay);
    wire::put_float(b,28,x); wire::put_float(b,32,y);
    return b;
}
// ThrowItemAtPlayerFromPosition @00587430 (kind 5).
inline wire::Bytes throw_from_position(uint32_t to,float x,float y,uint16_t item,unsigned count=1,unsigned delay=0) {
    auto b=packet(5,0,to,item,count,delay);
    wire::put_float(b,28,x); wire::put_float(b,32,y);
    return b;
}
inline void all(const wire::Bytes& b) {
    for(const auto& [peer,player]:room().players) if(peer->state==ENET_PEER_STATE_CONNECTED) send_bytes(peer,b);
}
// Between a player and the centre of a tile.
inline void to_tile(const Session& s,size_t index,uint16_t item,unsigned count=1,unsigned delay=0) {
    all(throw_at_position(s.id,float(index%100*32+16),float(index/100*32+16),item,count,delay));
}
inline void from_tile(const Session& s,size_t index,uint16_t item,unsigned count=1,unsigned delay=0) {
    all(throw_from_position(s.id,float(index%100*32+16),float(index/100*32+16),item,count,delay));
}
}
