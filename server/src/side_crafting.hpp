// SPDX-License-Identifier: MIT
#pragma once
// Glue for the Daily Challenge, harmonic crystals, Lobster Traps and the
// Sewing Machine. side_systems.hpp calls the hooks in namespace crafting.
// Rules and addresses are in daily_challenge.hpp, crystals.hpp,
// lobster_traps.hpp and sewing.hpp.
#include "crystals.hpp"
#include "../data/item_chi.hpp"
#include "lobster_traps.hpp"
#include "sewing.hpp"
#include "../data/store.hpp"
#include "daily_bonus.hpp"

static bool within_reach(const Session& s,int x,int y);

namespace achievements { // achievements.hpp, included later
inline std::vector<uint8_t> credit(PlayerProgress& p,uint8_t id,int64_t n,bool max);
inline void announce(ENetPeer* peer,Session& s,const std::vector<uint8_t>& ids);
}
namespace crafting {
using side::bubble; using side::effect; using side::each_player; using side::world_packet;
using challenge::challenge_board;

// GameClient::IsGameSupporter: store purchases grant achievement 30 (Supporter).
inline bool supporter(const Session& s) { return is_supporter(s); }
// AutoHoliday_ScoreChallenge @008e4fc0.
inline void score(ENetPeer* peer,Session& s,int type,int points) {
    const auto out=challenge::score(challenge::state,side::key_of(s),side::real_name(s),supporter(s),type,points,false,side::wall_seconds());
    if(!out.bubble.empty()) bubble(peer,s.id,out.bubble);
    if(!out.console.empty()) say(peer,out.console);
}
// EarnDailyBonus @008c0950 with its console lines; true when the bonus is earned now.
inline bool daily_bonus_earned(ENetPeer* peer,Session& s,unsigned index) {
    std::vector<std::string> lines;
    if(!daily_bonus::earn(s,index,lines)) return false;
    for(const auto& line:lines) say(peer,line);
    return true;
}

// ------------------------------------------------------------ challenge
// AH_Challenge::HolidayStarted @008d4f10 (start line, race_start.wav),
// UpdateAll @008d6720 (time-up line, beep.wav), HolidayEnded @008d6970.
// Prizes wait here (in memory) until the winner is in a world.
inline std::vector<challenge::Prize> owed;
// The master's "give" commands and AdminServer::DailyChallengeWin @00509b10.
inline void award(const side::Online& o,const challenge::Prize& p) {
    side::in_room(o.world,[&] {
        side::give(o.peer,*o.s,p.item,1);
        side::give(o.peer,*o.s,p.extra,1);
        auto ids=achievements::credit(o.s->progress,98,1,false);
        for(auto id:achievements::credit(o.s->progress,97,1,false)) ids.push_back(id);
        if(!p.rank) for(auto id:achievements::credit(o.s->progress,99,1,false)) ids.push_back(id);
        side::notify(o.peer,"You got #"+std::to_string(p.rank+1)+" in the Daily Challenge!","audio/achievement.wav","interface/large/friend_button.rttex");
        achievements::announce(o.peer,*o.s,ids);
    });
}
inline void tick_challenge() {
    auto& st=challenge::state;
    const auto now=side::wall_seconds();
    const bool on=holidays::active(holidays::challenge);
    if(on && !st.active) {
        const bool scheduled=holidays::forced[holidays::challenge]<0;
        const int type=challenge::choose(holidays::legacy,[](int id){ return holidays::active(id); },side::rng());
        const auto line=challenge::start(st,type,scheduled?challenge::window_start(now):now);
        for(const auto& o:side::online()) { say(o.peer,line); side::sfx(o.peer,"audio/race_start.wav"); }
        log("CHALLENGE start type="+std::to_string(type));
    } else if(!on && st.active) {
        const auto text=challenge::final_text(st,now);
        for(const auto& p:challenge::prizes(st)) owed.push_back(p);
        challenge::end(st);
        if(!text.empty()) for(const auto& o:side::online()) { say(o.peer,text); side::sfx(o.peer,"audio/race_end.wav"); }
        log("CHALLENGE end");
    }
    for(auto p=owed.begin();p!=owed.end();) {
        const auto winner=side::online_by_key(p->key);
        if(!winner || winner->world.empty()) { ++p; continue; }
        const auto prize=*p;
        p=owed.erase(p);
        award(*winner,prize);
    }
    if(st.active && !st.final && now>st.start-10+challenge::duration_s) {
        st.final=true;
        for(const auto& o:side::online()) {
            say(o.peer,"`2Daily Challenge:`` Time is up! Figuring out the winners...");
            side::sfx(o.peer,"audio/beep.wav");
        }
    }
}

// ------------------------------------------------------------ crystals
inline crystals::View view() {
    auto& game=room().game;
    return {&game.foreground,&game.background,
        [&game](size_t i) { auto f=game.fixture_tiles.find(i); return f!=game.fixture_tiles.end() && (f->second.flags&gameplay::World::water); },
        [&game](uint16_t id) { return uint16_t(game.rarity_of(id)); },
        [](uint16_t id) { return itemdb::chi(id); }};
}
// SetupTileExtra @0079c930: the client sees the code, never the targets.
inline void write_crystal_extra(size_t tile,const std::string& code) {
    auto& t=room().game.fixture_tiles[tile];
    wire::Writer e(16); e.u8(20); e.str16(code);
    t.extra=e.data; t.flags=uint16_t((t.flags&0x1fff)|1); // adding a crystal removes paint (005a5400)
}
inline void clear_crystal_extra(size_t tile) {
    const auto t=room().game.fixture_tiles.find(tile);
    if(t!=room().game.fixture_tiles.end()) { t->second.extra.clear(); t->second.flags&=uint16_t(~1u); }
}
// The cluster for a crystal foreground; created on demand for worlds saved without one.
inline crystals::Cluster* cluster(size_t tile) {
    auto& map=crystals::clusters[travel::world()];
    const auto fg=room().game.foreground[tile];
    if(side::item_action(fg)!=crystals::crystal_type) { map.erase(tile); return nullptr; }
    auto found=map.find(tile);
    if(found==map.end() || found->second.code.find(crystals::digit(fg))==std::string::npos)
        found=map.insert_or_assign(tile,crystals::make(crystals::is_crystal(fg)?crystals::digit(fg):'1',side::random_range)).first, write_crystal_extra(tile,found->second.code);
    return &found->second;
}
inline int tolerance(size_t tile) {
    const auto lock=room().game.world_lock();
    return crystals::tolerance(room().game.background[tile],lock?room().game.foreground[*lock]:0);
}
inline void tile_changed(size_t tile) {
    world_packet(room().game.lock_update(tile));
    room().dirty=true;
}
// GameWorld::OnTryingToUseASeedOnSomething, crystal branch.
inline bool use_crystal(ENetPeer* peer,Session& s,uint16_t item,int x,int y) {
    auto& game=room().game;
    const auto tile=size_t(y*100+x);
    const auto fg=game.foreground[tile];
    if(fg && side::item_action(fg)!=crystals::crystal_type) {
        bubble(peer,s.id,"You can only use crystals on blank tiles or existing crystals.");
        return true;
    }
    // Ordinary edit rules (private policy: the reference checks access in its caller).
    if(!within_reach(s,x,y) || !game.can_edit(tile,int32_t(s.user_id()))) return false;
    if(!fg) {
        game.foreground[tile]=item;
        auto c=crystals::make(crystals::digit(item),side::random_range);
        c.challenge=challenge::state.active && challenge::state.type==7;
        crystals::clusters[travel::world()][tile]=c;
        write_crystal_extra(tile,c.code);
    } else {
        auto* c=cluster(tile);
        if(c->code.size()==5) { bubble(peer,s.id,"That crystal's energy is already at its highest vibration!"); return true; }
        if(!(challenge::state.active && challenge::state.type==7)) c->challenge=false;
        c->code=crystals::add(c->code,crystals::digit(item));
        write_crystal_extra(tile,c->code);
        if(c->code.size()==5) {
            if(!crystals::recipe(c->code,holidays::legacy)) {
                // No recipe: the cluster shatters (effect 0x61).
                each_player([&](ENetPeer* p,Session&) { effect(p,0x61,float(x*32+16),float(y*32+16)); });
                game.foreground[tile]=0;
                clear_crystal_extra(tile);
                crystals::clusters[travel::world()].erase(tile);
            } else bubble(peer,s.id,"The crystals have reached their highest vibration!");
        }
    }
    s.inventory.remove(item,1);
    side::send_inventory(peer,s);
    tile_changed(tile);
    return true;
}
// ApplyEffectAfterPunchingTile -> FengShuiOK -> BreakCrystal.
inline bool punch_crystal(ENetPeer* peer,Session& s,int x,int y) {
    auto& game=room().game;
    const auto tile=size_t(y*100+x);
    if(!game.can_edit(tile,int32_t(s.user_id())) || !within_reach(s,x,y)) return false;
    auto* c=cluster(tile);
    if(!c) return false;
    if(!crystals::feng_shui_ok(*c,crystals::feng_shui(view(),tile),tolerance(tile))) return false;
    const auto* r=crystals::recipe(c->code,holidays::legacy);
    if(!r) return false;
    gameplay::Result out;
    game.spawn_scattered(out,x,y,r->item,r->count);
    if(y+1<60 && game.foreground[size_t((y+1)*100+x)]==crystals::rainbow_block && side::random(5)==0)
        game.spawn_scattered(out,x,y,crystals::item_of(c->code[size_t(side::random(5))]),1);
    if(game.background[tile]==crystals::chi_harmonizer) {
        game.background[tile]=0;
        say(peer,"Your Chi Harmonizer helped to resonate the elements!");
        bubble(peer,s.id,"Your Chi Harmonizer helped to resonate the elements!");
    }
    each_player([&](ENetPeer* p,Session&) { effect(p,0x61,float(x*32+16),float(y*32+16)); });
    if(c->challenge) score(peer,s,7,crystals::challenge_points(c->code));
    log(printable(side::real_name(s))+" smashed "+side::item_name(r->item)+" in "+travel::world());
    life_goals::earn(peer,s,13,1); // ApplyEffectAfterPunchingTile: EarnQuestProgress(0xd, 1)
    if(r->item==2212) quests::epic(peer,s,12); // CrystalSystem::BreakCrystal @0079e211: Black Crystal Dragon
    gain_xp(peer,s,20);
    // The reference leaves the tile to the punch path; the cluster is removed
    // here so one cluster yields one result (inferred).
    game.foreground[tile]=0;
    clear_crystal_extra(tile);
    crystals::clusters[travel::world()].erase(tile);
    for(const auto& packet:out.packets) world_packet(packet);
    tile_changed(tile);
    return true;
}
inline void wrench_crystal(ENetPeer* peer,Session& s,int x,int y) {
    const auto tile=size_t(y*100+x);
    auto* c=cluster(tile);
    if(!c) return;
    std::string reading;
    if(room().game.can_edit(tile,int32_t(s.user_id()))) // inferred access gate on the reading
        reading=c->code.size()<5?crystals::combos(c->code,holidays::legacy)
                                :crystals::feng_shui_text(*c,crystals::feng_shui(view(),tile),tolerance(tile));
    social::dialog(peer,crystals::dialog(*c,x,y,reading));
}

// ------------------------------------------------------------ lobster traps
inline bool water_at(int x,int y) {
    if(x<0 || y<0 || x>=100 || y>=60) return false;
    auto f=room().game.fixture_tiles.find(size_t(y*100+x));
    return f!=room().game.fixture_tiles.end() && (f->second.flags&gameplay::World::water);
}
inline bool solid_below(int x,int y) {
    if(y+1>=60) return false;
    const auto fg=room().game.foreground[size_t((y+1)*100+x)];
    const auto& col=room().game.item_collision;
    return fg && fg<col.size() && col[fg]!=0;
}
inline lobster::Trap& trap(size_t tile) { return lobster::traps[travel::world()][tile]; }
inline bool bait_trap(ENetPeer* peer,Session& s,uint16_t bait,int x,int y) {
    const auto tile=size_t(y*100+x);
    auto& t=trap(tile);
    const auto check=lobster::bait(t,bait,room().game.can_edit(tile,int32_t(s.user_id())),water_at(x,y),solid_below(x,y),
                                   s.inventory.quantity(bait),side::item_name);
    bubble(peer,s.id,check.message);
    if(!check.ok) return true;
    s.inventory.remove(bait,5);
    side::send_inventory(peer,s);
    t.bait=bait; t.growth_base=side::random_range(0,lobster::start_growth_max); t.baited_at=side::wall_seconds();
    log(printable(side::real_name(s))+" baited with "+side::item_name(bait)+" in "+travel::world());
    tile_changed(tile);
    return true;
}
inline bool punch_trap(ENetPeer* peer,Session& s,int x,int y) {
    const auto tile=size_t(y*100+x);
    if(!room().game.can_edit(tile,int32_t(s.user_id()))) { bubble(peer,s.id,"That's not your Lobster Trap!"); return true; }
    auto& t=trap(tile);
    if(!t.bait) {
        bubble(peer,s.id,"That trap isn't even baited!");
        return false;
    }
    const auto now=side::wall_seconds();
    const auto grown=lobster::growth(t,now);
    if(grown<lobster::ready_s) { bubble(peer,s.id,"No catch yet!\n`w(Bait: "+side::item_name(t.bait)+")``"); return true; }
    const auto bait=t.bait;
    t=lobster::Trap{};
    tile_changed(tile);
    if(!solid_below(x,y)) { bubble(peer,s.id,"`4Your trap wasn't on the sea floor, so a fish ate the bait!``"); return true; }
    if(grown-lobster::ready_s>=lobster::window_s+1) { bubble(peer,s.id,"`4You left the trap alone too long, the bait is gone!``"); return true; }
    const int tier=lobster::tier(water_at(x,y-1),water_at(x,y-2),y-3>=0,water_at(x,y-3));
    if(side::random(100)<=19 || tier<0) {
        bubble(peer,s.id,"`4The "+side::item_name(bait)+(bait==3014?" were eaten!``":"s were eaten!``"));
        return true;
    }
    const auto cap=lobster::limit(bait,tier);
    // Lobster Bonus (EarnDailyBonus(6) @007c5d21): a second catch.
    for(const bool bonus:{false,true}) {
        if(bonus && !daily_bonus_earned(peer,s,6)) break;
        const auto c=lobster::choose(cap,side::random_range,[](uint16_t id){ return fishing::counts_weight(id); });
        gain_xp(peer,s,unsigned(c.weight/10+1));
        side::give(peer,s,c.item,unsigned(c.amount));
        life_goals::earn(peer,s,20,c.amount); // PunchedLobsterTrap: EarnQuestProgress(0x14, amount)
        if(c.item==3812) quests::epic(peer,s,23); // PunchedLobsterTrap @007c615d: Octopus Head
        bubble(peer,s.id,lobster::caught_text(c,fishing::counts_weight(c.item),side::item_name(c.item),bonus));
    }
    return true;
}

// ------------------------------------------------------------ sewing machine
inline bool use_bolt(ENetPeer* peer,Session& s,uint16_t bolt,int x,int y) {
    const auto tile=size_t(y*100+x);
    if(!room().game.can_edit(tile,int32_t(s.user_id()))) { bubble(peer,s.id,"`4Use your own sewing machine!``"); return true; }
    const auto& parts=sewing::machines[travel::world()][tile];
    social::dialog(peer,sewing::dialog(parts,bolt,sewing::stitches(side::key_of(s)),x,y,side::item_name));
    return true;
}
inline bool sewing_return(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    const auto tx=field(f,"tilex"), ty=field(f,"tiley"), item=field(f,"item"), button=field(f,"buttonClicked");
    if(!side::digits(tx,2) || !side::digits(ty,2) || !side::digits(item,5)) return true;
    const int x=std::stoi(tx), y=std::stoi(ty);
    if(x>=100 || y>=60) return true;
    const auto tile=size_t(y*100+x);
    const auto bolt=uint16_t(std::stoul(item));
    auto& game=room().game;
    if(game.foreground[tile]!=sewing::machine) { bubble(peer,s.id,"`4You need a Sewing Machine to make this cloth into something!``"); return true; }
    if(!game.can_edit(tile,int32_t(s.user_id())) || !sewing::is_bolt(bolt) || !s.inventory.quantity(bolt)) return true;
    auto& parts=sewing::machines[travel::world()][tile];
    const auto key=side::key_of(s);
    if(parts.empty()) {
        if(button.rfind("stitch",0)==0) return true;
        parts.push_back(bolt);
    } else {
        if(button.rfind("stitch",0)!=0 || !side::digits(button.substr(6),1)) return true;
        const int stitch=button[6]-'0';
        if(stitch>6 || !(sewing::stitches(key)&(1u<<stitch))) return true;
        parts.push_back(stitch); parts.push_back(bolt);
    }
    s.inventory.remove(bolt,1);
    side::send_inventory(peer,s);
    if(parts.size()<5) { side::sfx(peer,"audio/change_clothes.wav"); return true; }
    const float ex=float(x*32+16), ey=float(y*32+16);
    each_player([&](ENetPeer* p,Session&) { effect(p,0x2c,ex,ey); });
    const auto* r=sewing::match(parts);
    parts.clear();
    if(!r) {
        bubble(peer,s.id,"Um, sewing?");
        side::give(peer,s,sewing::mess,1);
        say(peer,"You sewed a "+side::item_name(sewing::mess)+"!");
        log(printable(side::real_name(s))+" sewed mess in "+travel::world());
        return true;
    }
    side::give(peer,s,r->out,1);
    life_goals::earn(peer,s,19,1); // SewingMachine::Process: EarnQuestProgress(0x13, 1)
    if(r->out==3912) quests::epic(peer,s,2); // SewingMachine::Process @008f8ab7: Wool Scarf
    bubble(peer,s.id,"SEWING!");
    auto bits=sewing::stitches(key);
    for(int learned:sewing::learn(bits,side::random)) {
        each_player([&](ENetPeer* p,Session&) { effect(p,0x30,ex,ey); });
        say(peer,"`9You discovered how to do a `2"+std::string(sewing::stitch_name(learned))+" Stitch!````");
    }
    sewing::known[key]=bits;
    say(peer,"You sewed a "+side::item_name(r->out)+"!");
    gain_xp(peer,s,20);
    log(printable(side::real_name(s))+" sewed "+side::item_name(r->out)+" in "+travel::world());
    return true;
}

// ------------------------------------------------------------ hooks
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(item>65535) return false;
    const auto tile=size_t(y*100+x);
    const auto fg=room().game.foreground[tile];
    const auto id=uint16_t(item);
    if(crystals::is_crystal(id) && s.inventory.quantity(id)) return use_crystal(peer,s,id,x,y);
    if(fg==lobster::trap && fishing::bait(id) && s.inventory.quantity(id)) return bait_trap(peer,s,id,x,y);
    if(fg==sewing::machine && sewing::is_bolt(id) && s.inventory.quantity(id)) return use_bolt(peer,s,id,x,y);
    if(item==18 && fg==lobster::trap) { punch_trap(peer,s,x,y); return false; } // @005b4606: the punch always goes on
    if(item==18 && side::item_action(fg)==crystals::crystal_type) return punch_crystal(peer,s,x,y);
    if(item==32 && side::item_action(fg)==crystals::crystal_type) { wrench_crystal(peer,s,x,y); return true; }
    if(item==32 && fg==challenge_board) { social::dialog(peer,challenge::board(challenge::state,side::wall_seconds())); return true; }
    return false;
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    if(which=="sewing") return sewing_return(peer,s,f);
    return which=="crystal_edit" || which=="challenge";
}
// Comet dust spawned by the comet carries the reference's object flag 8; only
// those pickups score Cosmic Crown (1 point, 20 for Antimatter Dust).
inline std::map<std::string,std::map<uint32_t,uint16_t>> comet_drops;
inline void comet_spawned(const std::string& world,const gameplay::World& game,uint32_t before) {
    for(auto i=game.drops.upper_bound(before);i!=game.drops.end();++i)
        if(i->second.item==holidays::comet_dust || i->second.item==holidays::antimatter_dust) comet_drops[world][i->first]=i->second.item;
}
inline void on_pickup(ENetPeer* peer,Session& s,uint32_t uid) {
    auto w=comet_drops.find(travel::world());
    if(w==comet_drops.end()) return;
    auto found=w->second.find(uid);
    if(found==w->second.end()) return;
    score(peer,s,6,found->second==holidays::antimatter_dust?20:1);
    w->second.erase(found);
}
inline void tick(uint64_t) { tick_challenge(); }
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {2242,"Red Crystal"},{2244,"Green Crystal"},{2246,"Blue Crystal"},{2248,"White Crystal"},{2250,"Black Crystal"},
    {3146,"Rainbow Crystal Block"},{5258,"Chi Harmonizer"},{5260,"Harmonic Lock"},{2212,"Black Crystal Dragon"},
    {3142,"Challenge Board"},{3448,"Lobster Trap"},{3354,"Sewing Machine"},{3358,"Patchwork Mess"},
    {3336,"Silk Bolt - Red"},{3344,"Silk Bolt - White"},{3892,"Wool Bolt"},{4804,"Silk Bolt - Floral"},{846,"Seaweed"},
};
} // namespace crafting
