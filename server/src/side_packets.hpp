// SPDX-License-Identifier: MIT
#pragma once
// Game packets shared by the later side systems, named after the reference
// sender. The headers match docs/research/5.63-audit/protocol.md; what is still
// open is listed in docs/research/server-parity/confirm-with-5.63.md. A header
// offset X is byte X+4 of the vector, after the 4-byte message type.
#include "side_common.hpp"
#include <list>

namespace side_hooks {
// Defaults for the side_more.hpp hook contract. A system writes
// `using namespace side_hooks;` and defines only the hooks it needs: a
// qualified call such as geiger::tick prefers the system's own function.
using Fields=std::map<std::string,std::string>;
using V=wire::Variant;
inline constexpr std::array<std::pair<uint16_t,const char*>,0> catalog_names{};
inline bool tile_action(ENetPeer*,Session&,uint32_t,int,int) { return false; }
inline bool handle_text(ENetPeer*,Session&,const std::string&,const Fields&) { return false; }
inline bool command(ENetPeer*,Session&,const std::string&) { return false; }
inline bool use_door(ENetPeer*,Session&,unsigned) { return false; }
inline std::string wrench_extra(const Session&,const Session&) { return ""; }
inline void on_enter(ENetPeer*,Session&) {}
inline void on_leave(ENetPeer*,Session&) {}
inline void on_death(Session&) {}
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}
inline void tick(uint64_t) {}
inline void self_test() {}
}

namespace side {
struct Point { float x=0, y=0; };
inline Point centre(const Session& s) { return {s.x+10,s.y+15}; }
inline Point centre(size_t tile) { return {float(tile%100*32+16),float(tile/100*32+16)}; }
inline float distance(Point a,Point b) { return std::hypot(a.x-b.x,a.y-b.y); }

// GameClient::SendEffect @0051a040 / GameWorld::BroadcastEffect @00588d00.
// 5.63 takes the id from +4, or from the float at +0x24 when the server
// announces protocol 44 or later, so both carry it. first is the reference's
// float at +0x28, second the one at +0x20.
inline wire::Bytes particle(int id,Point at,float first=0,float second=0,int delay=0) {
    auto b=wire::update(17,{},id,0);
    b[7]=uint8_t(id);
    wire::put32(b,24,uint32_t(delay));
    wire::put_float(b,28,at.x); wire::put_float(b,32,at.y);
    wire::put_float(b,36,second); wire::put_float(b,40,float(id)); wire::put_float(b,44,first);
    return b;
}
// Packet 19, item effects, by mode byte +3.
inline wire::Bytes item_effect(uint8_t mode,int item,int count,int delay) {
    auto b=wire::update(19,{},0,0);
    b[7]=mode;
    wire::put32(b,24,uint32_t(delay)); wire::put32(b,48,uint32_t(item)); wire::put32(b,52,uint32_t(count));
    return b;
}
// GameWorld::ThrowItemAtPlayerFromPosition @00587430: mode 5, target at +8.
inline wire::Bytes throw_from_position(uint32_t net_id,Point from,int item,int count=1,int delay=0) {
    auto b=item_effect(5,item,count,delay);
    wire::put32(b,12,net_id); wire::put_float(b,28,from.x); wire::put_float(b,32,from.y);
    return b;
}
// GameWorld::ThrowItemAtPositionFromPlayer @00587300: mode 4, thrower at +8.
inline wire::Bytes throw_to_position(uint32_t net_id,Point to,int item,int count=1,int delay=0) {
    auto b=throw_from_position(net_id,to,item,count,delay); b[7]=4; return b;
}
// GameWorld::ThrowItemAtPlayerFromPlayer @005871e0: mode 3, players at +8 and +4.
inline wire::Bytes throw_between(uint32_t first,uint32_t second,int item,int count=1,int delay=0) {
    auto b=item_effect(3,item,count,delay);
    wire::put32(b,12,first); wire::put32(b,8,second);
    return b;
}
// GameWorld::BroadcastFishingEvent @007c3980: 0 casts the line at a tile, 2 reels it in.
inline wire::Bytes fishing_line(uint32_t net_id,uint8_t event,int x,int y) {
    auto b=wire::update(31,{},int32_t(net_id),0);
    b[7]=event; wire::put32(b,48,uint32_t(x)); wire::put32(b,52,uint32_t(y));
    return b;
}
// GameWorld::SendNPCPacket @0058b9b0.
inline wire::Bytes npc_packet(uint8_t type,uint8_t id,uint8_t event,Point from={},Point to={},float speed=0,int first=0,int second=0) {
    auto b=wire::update(34,{},0,0);
    b[5]=type; b[6]=id; b[7]=event;
    wire::put_float(b,28,from.x); wire::put_float(b,32,from.y);
    wire::put_float(b,36,to.x); wire::put_float(b,40,to.y);
    wire::put_float(b,44,speed); wire::put32(b,48,uint32_t(first)); wire::put32(b,52,uint32_t(second));
    return b;
}
inline void world_effect(int id,Point at,float first=0,float second=0,int delay=0) { world_packet(particle(id,at,first,second,delay)); }
inline void positioned(const Session& s,const std::string& file) {
    broadcast_target(s.id,{V::str("OnPlayPositioned"),V::str(file)});
}
// GameWorld::SendToConsoleAndBubbleToAllDifferent @005a44e0: the console line
// and a talk bubble with its own text, for everybody in the world.
inline void console_and_bubble(const Session& s,const std::string& console,const std::string& text) {
    each_player([&](ENetPeer* p,Session&) { say(p,console); bubble(p,s.id,text); });
}
// GameWorld::GiveItemOrDropIfCant: true when it had to be dropped.
inline bool give_or_drop(ENetPeer* peer,Session& s,uint16_t id,unsigned amount=1) {
    auto copy=s.inventory;
    const bool fits=copy.add(id,amount);
    give(peer,s,id,amount);
    return !fits;
}
// ModItemNetworked -1/+1 and ToggleClothing: trade a worn tool for its other
// form, put on when `wear` is set.
inline void exchange(ENetPeer* peer,Session& s,uint16_t from,uint16_t to,bool wear) {
    const auto before=character_state::active(s);
    s.inventory.remove(from,1); s.inventory.add(to,1);
    for(auto& id:s.clothing) if(id==from && !s.inventory.quantity(from)) id=0;
    if(wear && to<clothing_slots.size() && clothing_slots[to]<9) s.clothing[clothing_slots[to]]=to;
    for(const auto& line:character_state::changes(before,character_state::active(s))) say(peer,line);
    send_bytes(peer,wire::update(9,s.inventory.serialize()));
    each_player([&](ENetPeer* p,Session&) { social::appearance(p,s); });
}
inline bool wears(const Session& s,uint16_t item) { return item && std::find(std::begin(s.clothing),std::end(s.clothing),item)!=std::end(s.clothing); }
inline void publish(size_t tile) { room().dirty=true; world_packet(room().game.lock_update(tile)); }
inline void clear_tile(size_t tile) {
    auto& g=room().game;
    g.foreground[tile]=0; g.damage.erase(tile); g.trees.erase(tile); g.timed.erase(tile); g.timed_tiles.erase(tile);
    if(auto t=g.fixture_tiles.find(tile);t!=g.fixture_tiles.end()) {
        t->second.extra.clear(); t->second.flags&=uint16_t(~1u);
        if(!t->second.flags && !t->second.parent) g.fixture_tiles.erase(t);
    }
}
inline void set_tile(size_t tile,uint16_t item,wire::Bytes extra={}) {
    clear_tile(tile);
    auto& g=room().game;
    g.foreground[tile]=item;
    if(!extra.empty()) { auto& t=g.fixture_tiles[tile]; t.flags|=1; t.extra=std::move(extra); }
}
// Crime In Progress (2302, item action 57): tile extra 21, the villain's name,
// a timer and the villain number (TileExtra::Serialize case 0x15 @00797a60).
constexpr uint16_t crime_block=2302;
inline wire::Bytes crime_extra(const std::string& name,uint8_t villain,uint32_t timer=0) {
    wire::Writer e(64+name.size()); e.u8(21); e.str16(name); e.u32(timer); e.u8(villain); return e.data;
}

// A synthetic world with captured output for the self-tests of these systems.
struct TestWorld {
    static constexpr size_t ids=17000;
    std::vector<std::pair<ENetPeer*,std::vector<unsigned char>>> out;
    gameplay::World saved=worlds.base;
    std::vector<uint8_t> saved_slots=clothing_slots;
    std::string name;
    std::list<ENetPeer> peers;
    explicit TestWorld(const std::string& world,std::initializer_list<std::pair<uint16_t,uint8_t>> actions={}) : name(world) {
        auto& b=worlds.base;
        b.item_actions.resize(ids,0); b.item_flags.resize(ids,0); b.item_collision.resize(ids,0); b.item_durability.resize(ids,36);
        b.item_rarity.resize(ids,1); b.item_max.resize(ids,200); b.item_reset_seconds.resize(ids,8); b.item_grow_seconds.resize(ids,30);
        for(auto [id,action]:actions) b.item_actions[id]=action;
        clothing_slots.assign(ids,255);
        add_room(world);
        worlds.select(world);
        test_outbox=&out;
    }
    void add_room(const std::string& world) {
        Room r; r.game=worlds.base; r.initialized=true;
        r.game.foreground.assign(6000,0); r.game.background.assign(6000,0);
        r.game.foreground[24*100+50]=6;
        worlds.rooms.erase(world); worlds.rooms.emplace(world,std::move(r));
    }
    ENetPeer* add(Session& s,uint32_t id,const std::string& who,int x,int y) {
        peers.emplace_back(); auto* p=&peers.back(); p->state=ENET_PEER_STATE_CONNECTED;
        s.id=id; s.name=who; s.phase=Phase::world; s.account_id=90000+id; s.world_name=name;
        s.x=float(x*32+6); s.y=float(y*32+1);
        room().players[p]=&s;
        return p;
    }
    bool sent(const std::string& text) const {
        for(const auto& [p,b]:out) if(std::string(b.begin(),b.end()).find(text)!=std::string::npos) return true;
        return false;
    }
    std::vector<std::vector<unsigned char>> updates(uint8_t type) const {
        std::vector<std::vector<unsigned char>> list;
        for(const auto& [p,b]:out) if(b.size()>=60 && wire::at32(b.data())==4 && b[4]==type) list.push_back(b);
        return list;
    }
    static float float_at(const std::vector<unsigned char>& b,size_t at) { float f; std::memcpy(&f,b.data()+at,4); return f; }
    ~TestWorld() {
        test_outbox=nullptr; worlds.select(""); worlds.rooms.erase(name);
        worlds.base=saved; clothing_slots=saved_slots;
    }
};
inline void expect(bool ok,const std::string& what) { if(!ok) throw std::runtime_error("side self-test: "+what); }
} // namespace side
