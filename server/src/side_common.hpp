// SPDX-License-Identifier: MIT
#pragma once
// Shared helpers for the side systems (moderation, events, ratings, holidays,
// surgery, fishing, laboratory). Included from session.hpp before commands.hpp.
#include "side_playmods.hpp"
#include <ctime>
#include <functional>

static void gain_xp(ENetPeer* peer,Session& s,unsigned amount);

namespace side {
using V=wire::Variant;
inline std::mt19937& rng() { static std::mt19937 r{std::random_device{}()}; return r; }
inline int random(int n) { return n<=0?0:int(rng()()%unsigned(n)); }
// RandomRange @0049e550 as used elsewhere in this server: [a,b).
inline int random_range(int a,int b) { return a>=b?a:a+random(b-a); }
inline uint64_t now_ms() { return gameplay::World::clock_ms(); }
// Wall-clock seconds for day-based rules (ratings age, rankings, holidays).
inline int64_t wall_seconds() { return int64_t(std::time(nullptr)); }
inline int64_t wall_day() { return wall_seconds()/86400; }

inline const std::vector<std::string>*& names_ref() { static const std::vector<std::string>* names=nullptr; return names; }
inline std::string item_name(uint16_t id) {
    const auto* names=names_ref();
    return names && id<names->size() && !(*names)[id].empty()?(*names)[id]:"item #"+std::to_string(id);
}
inline uint8_t item_action(uint16_t id) {
    return id<worlds.base.item_actions.size()?worlds.base.item_actions[id]:255;
}

inline std::string lower(std::string text) {
    for(char& c:text) c=char(std::tolower(static_cast<unsigned char>(c)));
    return text;
}
// Real (un-nicked) display names by connection id; see moderation /nick.
inline std::map<uint32_t,std::string>& real_names() { static std::map<uint32_t,std::string> names; return names; }
inline std::string real_name(const Session& s) {
    auto found=real_names().find(s.id);
    return found==real_names().end()?s.name:found->second;
}
// Stable punishment key. Accounts use their GrowID. Guests have no stable
// identity, so the chosen name stands in for FilterDB's device match
// (private policy; FilterDB @0083cb90 matches IP and device ids).
inline std::string key_of(const Session& s) {
    return s.grow_id.empty()?"g:"+lower(real_name(s)):"a:"+lower(s.grow_id);
}

// World entry times by connection id (rating minimum, casino ban, prompts).
inline std::map<uint32_t,uint64_t>& entered() { static std::map<uint32_t,uint64_t> times; return times; }
inline uint64_t seconds_in_world(const Session& s,uint64_t now) {
    auto found=entered().find(s.id);
    return found==entered().end() || now<found->second?0:(now-found->second)/1000;
}
struct Online { ENetPeer* peer; Session* s; std::string world; };
inline std::vector<Online> online() {
    std::vector<Online> out;
    for(auto& [name,other]:worlds.rooms)
        for(auto& [peer,player]:other.players)
            if(peer->state==ENET_PEER_STATE_CONNECTED) out.push_back({peer,player,name});
    return out;
}
inline std::optional<Online> online_by_key(const std::string& key) {
    for(const auto& entry:online()) if(key_of(*entry.s)==key) return entry;
    return std::nullopt;
}
// AdminShared::GetUserIDAndServerIDFromFirstWord @007264d0: a name prefix or #id.
inline std::optional<Online> find_player(const std::string& query,bool& ambiguous) {
    ambiguous=false;
    std::optional<Online> match;
    if(query.size()>1 && query[0]=='#') {
        for(const auto& entry:online()) if(std::to_string(entry.s->user_id())==query.substr(1)) return entry;
        return std::nullopt;
    }
    if(query.empty() || query.find_first_of("%^")!=std::string::npos) return std::nullopt;
    const auto needle=lower(query);
    for(const auto& entry:online()) {
        const auto name=lower(real_name(*entry.s)), shown=lower(entry.s->name);
        if(name==needle || shown==needle) { ambiguous=false; return entry; }
        if(name.rfind(needle,0)==0 || shown.rfind(needle,0)==0) { ambiguous=ambiguous || match.has_value(); match=entry; }
    }
    return ambiguous?std::nullopt:match;
}
// Run f with another room selected, then restore the dispatcher's selection.
inline void in_room(const std::string& world,const std::function<void()>& f) {
    auto* old_active=worlds.active; const auto old_current=travel::current;
    if(!world.empty() && worlds.rooms.count(world)) worlds.select(world);
    f();
    worlds.active=old_active; travel::current=old_current;
}

inline void bubble(ENetPeer* peer,uint32_t id,const std::string& text) {
    call(peer,{V::str("OnTalkBubble"),V::sint(int32_t(id)),V::str(text),V::sint(0),V::sint(0)});
}
inline void overlay(ENetPeer* peer,const std::string& text) { call(peer,{V::str("OnTextOverlay"),V::str(text)}); }
inline void sfx(ENetPeer* peer,const std::string& file,int delay=0) {
    send_text(peer,3,"action|play_sfx\nfile|"+file+"\ndelayMS|"+std::to_string(delay)+"\n");
}
// GameWorld::AddNotification (OnAddNotification variant).
inline void notify(ENetPeer* peer,const std::string& text,const std::string& sound,
                   const std::string& image="interface/large/special_event.rttex") {
    call(peer,{V::str("OnAddNotification"),V::str(image),V::str(text),V::str(sound),V::uint(0)});
}
inline void effect(ENetPeer* peer,int id,float x,float y) {
    call(peer,{V::str("OnParticleEffect"),V::sint(id),V::vec2(x,y)});
}
// GameWorld::SmokePoof @00588be0: raw game packet 17 with +0x03=1, the position
// at +0x18/+0x1c, 1.0 at +0x20 and particle id 0 (5.63 handler 0x140569a20).
inline wire::Bytes smoke_packet(float x,float y) {
    auto b=wire::update(17,{},0,0);
    b[7]=1; wire::put_float(b,28,x); wire::put_float(b,32,y); wire::put_float(b,36,1.f);
    return b;
}
// Each helper below acts on the currently selected room.
template<class F> inline void each_player(F f) {
    for(auto& [peer,player]:room().players) if(peer->state==ENET_PEER_STATE_CONNECTED) f(peer,*player);
}
inline void world_say(const std::string& text) { each_player([&](ENetPeer* p,Session&) { say(p,text); }); }
inline void world_sfx(const std::string& file) { each_player([&](ENetPeer* p,Session&) { sfx(p,file); }); }
inline void world_packet(const wire::Bytes& packet) { each_player([&](ENetPeer* p,Session&) { send_bytes(p,packet); }); }
inline void smoke_poof(float x,float y) { world_packet(smoke_packet(x,y)); }
inline void global_say(const std::string& text) { for(const auto& entry:online()) say(entry.peer,text); }

inline size_t tile_of(const Session& s) {
    const int x=std::clamp(int((s.x+10)/32),0,99), y=std::clamp(int((s.y+15)/32),0,59);
    return size_t(y*100+x);
}
inline void send_inventory(ENetPeer* peer,Session& s) {
    refresh_equipment(s);
    send_bytes(peer,wire::update(9,s.inventory.serialize()));
}
// Give to the backpack, or drop at the player's feet when it is full.
inline void give(ENetPeer* peer,Session& s,uint16_t id,unsigned amount) {
    if(!amount) return;
    if(s.inventory.add(id,amount)) { send_inventory(peer,s); return; }
    gameplay::Result r;
    const auto tile=tile_of(s);
    room().game.spawn_scattered(r,int(tile%100),int(tile/100),id,amount);
    for(const auto& packet:r.packets) world_packet(packet);
}
inline void add_gems(ENetPeer* peer,Session& s,unsigned gems) {
    s.mock_gems=unsigned(std::min<uint64_t>(UINT32_MAX>>1,uint64_t(s.mock_gems)+gems));
    call(peer,{V::str("OnSetBux"),V::uint(s.mock_gems)});
}
// Remove a world object for every viewer (subtype 14, non-player actor).
inline wire::Bytes object_removal(uint32_t uid) { return wire::update(14,{},-2,int32_t(uid)); }

// IntToTimeSeconds @004a0190, long form.
inline std::string duration(uint64_t seconds) {
    if(!seconds) return "None";
    std::string out;
    auto part=[&](uint64_t n,const char* unit) {
        if(!n) return;
        if(!out.empty()) out+=", ";
        out+=std::to_string(n)+" "+unit+(n==1?"":"s");
    };
    part(seconds/86400,"day"); part(seconds/3600%24,"hour"); part(seconds/60%60,"min");
    if(seconds%60) out+=(out.empty()?"":", ")+std::to_string(seconds%60)+" secs";
    return out;
}
inline bool digits(const std::string& text,size_t max=9) {
    return !text.empty() && text.size()<=max && text.find_first_not_of("0123456789")==std::string::npos;
}
} // namespace side
