// SPDX-License-Identifier: MIT
#pragma once
// World events that need another system: Event::Init @005ea980 and
// Event::Update @005e95d0 for Love-In, Pinata Bash, Infected!, Dr. Destructo,
// the Growch party, crimes, Wildfire, Pet Showdown, The Haunting and the
// g-Virus Outbreak.
#include "npcs.hpp"
#include "zombies.hpp"
#include "superhero.hpp"

namespace event_extras {
using namespace side_hooks;
constexpr uint16_t pet_trainer=3554;
inline const std::pair<uint16_t,const char*> catalog_names[]={{2302,"Crime In Progress"},{3554,"Pet Trainer"}};

// ------------------------------------------------------------------ emotes
struct Emote { std::string name; uint64_t at=0; size_t gem_tile=SIZE_MAX; };
inline std::map<uint32_t,Emote> emotes;                              // GameClient+0x4f0, by connection
inline void emoted(const Session& s,const std::string& name) { auto& e=emotes[s.id]; e.name=name; e.at=side::now_ms(); }
inline void on_leave(ENetPeer*,Session& s) { emotes.erase(s.id); }
// GemsFromClientsDoingAction @00588940 and SpawnGemFromMe @00538180: a gem for
// each tile a player loves on.
inline void love_gems(uint64_t now) {
    if(world_balance::set_of(travel::world())) return;
    side::each_player([&](ENetPeer*,Session& s) {
        auto e=emotes.find(s.id);
        if(e==emotes.end() || e->second.name!="/love" || e->second.at+3000<=now) return;
        const auto tile=side::tile_of(s);
        if(tile==e->second.gem_tile) return;
        e->second.gem_tile=tile;
        gameplay::Result r; room().game.spawn_gems(r,int(tile%100),int(tile/100),1);
        for(const auto& p:r.packets) side::world_packet(p);
    });
}

// Tile::IsFlammable @00790450 and IgniteTile @0058ac90.
inline bool ignite(size_t tile) {
    auto& g=room().game;
    const auto fg=g.foreground[tile], bg=g.background[tile];
    const auto flags=g.fixture_tiles.count(tile)?g.fixture_tiles[tile].flags:0;
    const auto action=side::item_action(fg);
    if((!fg && !bg) || (flags&(gameplay::World::fire|gameplay::World::water)) || fg==718 || fg==3760) return false;
    for(int a:{13,15,2,26,27,43,52,3,101}) if(action==a) return false;
    if(tile>=100) { const auto above=side::item_action(g.foreground[tile-100]); if(above==52 || above==27) return false; }
    g.set_fire(tile,true);
    side::publish(tile);
    return true;
}
inline std::optional<size_t> place(uint16_t item,wire::Bytes extra={}) {
    const auto air=holidays::random_air(room().game);
    if(!air) return {};
    side::set_tile(*air,item,std::move(extra));
    room().game.timed_tiles[*air]=side::now_ms();
    side::publish(*air);
    return air;
}
// Event::Init. Returns the console line, "" for the table's own.
inline std::string start(events::Event& e) {
    switch(e.id) {
        case 3: side::each_player([&](ENetPeer*,Session& s) { emoted(s,"/dance"); broadcast_target(s.id,{V::str("OnAction"),V::str("/dance")}); }); break;
        case 9: e.npc=npcs::add_pinata(); break;
        case 10: case 39: {
            std::vector<std::pair<ENetPeer*,Session*>> all;
            side::each_player([&](ENetPeer* p,Session& s) { if(!npcs::untouchable(s)) all.emplace_back(p,&s); });
            if(e.id==10) { if(!all.empty()) { auto [p,s]=all[size_t(side::random(int(all.size())))]; zombies::infect(p,*s,0); } }
            else for(auto [p,s]:all) if(side::random(6)) zombies::infect(p,*s,0);
            break;
        }
        case 16: e.success=false; break;
        case 27: {
            if(const auto at=place(side::crime_block,superhero::crime())) return "`2Crime in Progress!`` `o"+superhero::crime_line(*at)+"``";
            break;
        }
        case 28: for(int i=0;i<4;++i) place(side::crime_block,superhero::crime()); break;
        case 32: {
            auto& g=room().game;
            for(int i=0;i<4;++i) for(int tries=0;tries<500;++tries) {
                const auto tile=size_t(side::random(6000));
                if((g.foreground[tile] || g.background[tile]) && !(g.fixture_tiles.count(tile) && (g.fixture_tiles[tile].flags&gameplay::World::fire))) { ignite(tile); break; }
            }
            break;
        }
        case 33: place(pet_trainer); break;
        case 35: for(int i=0;i<5;++i) npcs::add_ghost(size_t(side::random_range(1,58)*100+side::random_range(1,98))); break;
        default: break;
    }
    return "";
}
inline void ended(const events::Event& e) {                          // Event::OnEndEvent @005e7b00
    if(e.id==16 && e.success) side::each_player([&](ENetPeer* p,Session& s) { achievements::announce(p,s,achievements::credit(s.progress,44,1,false)); });
}
inline void tick(uint64_t now) {
    for(auto& e:events::manager.active) {
        if((e.id!=3 && e.id!=21) || now<e.pulse+2000 || !worlds.rooms.count(e.world)) continue;
        e.pulse=now;
        side::in_room(e.world,[&] {
            if(e.id==3) { love_gems(now); return; }
            const side::Point at{1600.f+side::random_range(-120,120),960.f+side::random_range(-180,100)};
            for(int i=0;i<3;++i) side::world_effect(0x25+side::random_range(0,4),at,npcs::spread(181,359),npcs::spread(120,200));
        });
    }
}
inline void self_test() {
    using side::expect;
    const auto running=events::manager.active; events::manager.active.clear();
    {
        side::TestWorld t("EVENTTEST");
        Session s; auto* p=t.add(s,721,"Eve",20,20); (void)p;
        const auto now=side::now_ms();
        emoted(s,"/love"); love_gems(now); love_gems(now);
        expect(room().game.drops.size()==1,"one love gem per tile");
        events::Event e; e.world=t.name; e.id=9; start(e); events::manager.active.push_back(e); events::manager.active[0].duration=1000;
        npcs::pinata_done(e.npc,true);
        expect(events::manager.active[0].success && !events::manager.active[0].duration,"pinata ends its event");
        events::Event c; c.world=t.name; c.id=27;
        expect(start(c).find("Crime in Progress!")!=std::string::npos,"crime line");
        room().game.foreground[4000]=2; expect(ignite(4000) && !ignite(4000),"ignite once");
        npcs::lists.erase(t.name); emotes.clear();
    }
    events::manager.active=running;
}
} // namespace event_extras
inline void npcs::pinata_done(int id,bool smashed) {                 // Event::OnNPCKilled @005e7ac0
    for(auto& e:events::manager.active) if(e.id==9 && e.world==travel::world() && e.npc==id) { e.success=smashed; e.duration=0; }
}
