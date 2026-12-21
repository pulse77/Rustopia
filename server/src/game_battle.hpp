// SPDX-License-Identifier: MIT
#pragma once
// Game Generator battles (Battle, BattlePlayer and the Game Generator / team
// dialogs) from the reference server, references/server-binaries/... :
// Battle::* @005d1280..005d7aa0, ClientDialog::OnRequestDialogGameGen @00645970,
// ClientDialog::HandleGameGenDialog @0063f120, ClientDialog::OnRequestDialogTeam
// @00644d50, ClientDialog::HandleTeamDialog @0063eea0, and the battle branches of
// GameWorld::HandleTileActivateRequest @00598450, HandleObjectActivateRequest
// @0059a530, HandlePunchRequest @005a7220 and HandleTileChangeRequest @005afa70.
//
// Storage. The 5.63 client reads tile extra kind 16 (team tiles, action 52) as a
// single team byte and kind 17 (Game Generator, action 53) as no data
// (client/src/modern_extra.rs). The reference also sends no generator data on the
// network (TileExtra case 0x11 calls Battle::Serialize only for files), so the
// generator definition is kept server-side in the world's specials record
// (persisted with the world) and the team byte in the tile's fixture extra.
//
// Packets. Team joins are game packet 0x1b and battle events game packet 0x1c
// (Battle::BroadcastPlayerJoin @005d1740, BroadcastEvent @005d1910,
// SendBattleState @005d1970). The 5.63 client reads the event fields in
// HandleBattleEvent 0x14054e5f0 and the state in BattleStatus::Serialize
// 0x140636e70; it prints its own score and flag lines from them.
namespace game_battle {
using V=wire::Variant;

// Item ids, checked by name in --check-items (5.63 catalog).
constexpr uint16_t staging_platform=1616, game_block=1618, busted_block=1620, game_flag=1622,
    missing_flag=1624, carried_flag=1626, game_grave=1656, game_goal=1658, game_generator=1660;
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {staging_platform,"Staging Platform"},{game_block,"Game Block"},{busted_block,"Busted Game Block"},
    {game_flag,"Game Flag"},{missing_flag,"Missing Game Flag"},{carried_flag,"Carried Game Flag"},
    {game_grave,"Game Grave"},{game_goal,"Game Goal"},{game_generator,"Game Generator"}};
constexpr uint8_t team_action=52;      // TileExtra init: action 0x34 -> kind 0x10, team byte default 4
constexpr uint8_t generator_action=53; // action 0x35 -> kind 0x11 plus a new Battle
constexpr uint8_t no_team=0xff, ffa_team=4;
constexpr int effect_score=0x45;       // GameWorld::BroadcastEffect type 0x45 (OnPlayerDeath, OnGoalStep)

// Battle +0xfc flag bits (HandleGameGenDialog check_* order, OnRequestDialogGameGen texts).
enum : uint32_t {
    respawn_on_score=0x1, reset_on_score=0x2, owner_plays=0x4, late_joins=0x8, smash_enemy=0x10,
    smash_own=0x20, no_music=0x40, no_log=0x80, auto_restart=0x100
};
// Point slots +0xf6..+0xfb.
enum { p_kill, p_last, p_goal, p_flag, p_smash, p_die };

// Battle definition (Battle::Serialize @005d1280 field order; defaults from the
// Battle constructor as read by OnRequestDialogGameGen for a fresh generator).
struct Definition {
    std::string name="Classic Deathmatch";
    uint8_t teams=0, lives=3;
    uint32_t time=60, score=5;
    uint8_t min=0, max=0;
    int8_t points[6]={1,0,0,0,0,-1};
    uint32_t flags=0;
    uint8_t punch=3, block=3;
};
// BattlePlayer (BattlePlayer::Reset @005d2a00): team +0, lives +1, score +4,
// carried flag team +8, last attacker +0x10, cooldown tick +0x18.
struct Player {
    uint8_t team=no_team, lives=0; int score=0; uint8_t carrying=no_team;
    uint32_t attacker=0; uint64_t cooldown=0;
    bool grave_respawn=false; // stand-in: send to a team grave after the normal respawn
};
// BattleFlagInfo (0x14 bytes at Battle +0x40): team, state (0 home, 1 carried,
// 2 dropped), tick, object id or carrier net id, tile index.
struct FlagInfo { uint8_t team=0; int state=0; uint64_t tick=0; uint32_t object=0; size_t tile=0; };
struct Battle {
    Definition def;
    bool active=false, skip_death=false, reset_pending=false, ending=false;
    int time_left=0;                    // +0xc: game seconds left, or the restart countdown when inactive
    int team_score[4]={0,0,0,0};        // +0x10
    uint8_t team_count[4]={0,0,0,0};    // +0x20 (FFA uses slot 0)
    std::vector<uint32_t> order;        // +0x28 players in join order (session ids)
    std::vector<FlagInfo> flags;        // +0x40
    uint64_t tick_base=0;               // +0x58
    std::vector<size_t> graves[5];      // +0x60 + team*0x18
    size_t generator=SIZE_MAX;          // +0x110
};
inline std::map<std::string,Battle> battles;      // by world name
inline std::map<uint32_t,Player> players;         // by session id (GameClient battle state)
inline std::set<std::string> loaded;              // worlds checked by AutoStartOnLoad
inline std::map<uint32_t,uint32_t> flag_objects;  // dropped 1626 object uid -> flag team
inline std::set<uint32_t> inventory_refresh;      // sessions to resync after a flag pickup

inline Battle& battle() { return battles[travel::world()]; }
// The current world's battle without creating one.
inline bool running() { const auto f=battles.find(travel::world()); return f!=battles.end() && f->second.active; }
inline Player& player(const Session& s) { return players[s.id]; }
inline ENetPeer* peer_of(const Session& s) {
    for(auto& [peer,other]:room().players) if(other==&s) return peer;
    return nullptr;
}
inline Session* session_by_id(uint32_t id) {
    for(auto& [peer,other]:room().players) if(other->id==id) return other;
    return nullptr;
}

// --- text helpers ----------------------------------------------------------------
// BattleTeamName @008809c0. DescribeWinners passes colored=false, LastManStanding
// and PlayerOutOfLives pass colored=true (edx at 0x5d66a6 / 0x5d6e3a).
inline std::string team_name(uint8_t team,bool colored) {
    static const char* plain[]={"Red Rabbits","Blue Bombers","Yellow Yaks","Purple Penguins","Spooky Skulls"};
    static const char* color[]={"`4Red Rabbits``","`1Blue Bombers``","`6Yellow Yaks``","`#Purple Penguins``","`bSpooky Skulls``"};
    return team<5?(colored?color[team]:plain[team]):"";
}
// IntToTimeSeconds @004a0190 (seconds, words). words: "2 mins, 30 secs" with
// " min"/" hour"/" day" singulars and "None" for zero; otherwise "M:SS" or "H:MM:SS".
inline std::string time_seconds(unsigned seconds,bool words) {
    const unsigned secs=seconds%60, mins=seconds/60%60, hours_total=seconds/3600, hours=hours_total%24, days=hours_total/24;
    if(words) {
        if(!seconds) return "None";
        std::string out;
        if(secs) out=std::to_string(secs)+" secs";
        auto part=[&](unsigned n,const char* many,const char* one) {
            if(!n) return;
            out=std::to_string(n)+(n==1?one:many)+(out.empty()?"":", "+out);
        };
        part(mins," mins"," min"); part(hours," hours"," hour"); part(days," days"," day");
        return out.empty()?"Now!":out;
    }
    char text[48];
    if(!hours && !days) std::snprintf(text,sizeof text,"%u:%02u",mins,secs);
    else std::snprintf(text,sizeof text,"%u:%02u:%02u",hours_total,mins,secs);
    return text;
}
// "A", "A and B", "A, B and C".
inline std::string join_and(const std::vector<std::string>& names) {
    std::string out;
    for(size_t i=0;i<names.size();++i) {
        if(i) out+=i+1==names.size()?" and ":", ";
        out+=names[i];
    }
    return out;
}
// Battle::DescribeBattle @005d2a30.
inline std::string describe(const Battle& b) {
    const auto& d=b.def;
    std::string out=d.teams?std::to_string(d.teams)+" Teams battle it out":"Free-for-all battle";
    if(d.lives>1) out+=" with "+std::to_string(d.lives)+" lives";
    out+=d.score<1?". Highest score wins! ":". "+std::to_string(d.score)+" points to win! ";
    return out+"(`5"+time_seconds(unsigned(std::max(0,b.time_left)),false)+"``) ";
}
inline std::string headline(const Battle& b) { return "`2"+b.def.name+":`` `o"; }

// --- definition storage --------------------------------------------------------------
inline std::string encode(const Definition& d) {
    std::string out=std::to_string(d.teams)+","+std::to_string(d.lives)+","+std::to_string(d.time)+","
        +std::to_string(d.score)+","+std::to_string(d.min)+","+std::to_string(d.max);
    for(const auto p:d.points) out+=","+std::to_string(int(p));
    return out+","+std::to_string(d.flags)+","+std::to_string(d.punch)+","+std::to_string(d.block);
}
inline Definition decode(const std::string& label,const std::string& text) {
    Definition d;
    std::vector<long long> v; std::stringstream in(text); std::string part;
    while(std::getline(in,part,',')) { try { v.push_back(std::stoll(part)); } catch(...) { return d; } }
    if(v.size()!=15) return d;
    if(!label.empty()) d.name=label;
    d.teams=uint8_t(std::clamp(v[0],0LL,4LL)); d.lives=uint8_t(std::clamp(v[1],0LL,100LL));
    d.time=uint32_t(std::clamp(v[2],0LL,3600LL)); d.score=uint32_t(std::clamp(v[3],0LL,1000000LL));
    d.min=uint8_t(std::clamp(v[4],0LL,100LL)); d.max=uint8_t(std::clamp(v[5],0LL,100LL));
    for(int i=0;i<6;++i) d.points[i]=int8_t(std::clamp(v[size_t(6+i)],-100LL,100LL));
    d.flags=uint32_t(v[12])&0x1ff; d.punch=uint8_t(std::clamp(v[13],0LL,20LL)); d.block=uint8_t(std::clamp(v[14],0LL,100LL));
    return d;
}
inline Definition definition_at(size_t tile) {
    const auto found=room().specials.find(unsigned(tile));
    return found==room().specials.end()?Definition{}:decode(found->second.label,found->second.target);
}
inline void save_definition(size_t tile,const Definition& d,uint32_t owner) {
    auto& special=room().specials[unsigned(tile)];
    special.label=d.name; special.target=encode(d);
    if(!special.owner) special.owner=owner;
    room().dirty=true;
}

// --- tiles -------------------------------------------------------------------------------
inline bool team_tile(uint16_t id) { return id<worlds.base.item_actions.size()?worlds.base.item_actions[id]==team_action:side::item_action(id)==team_action; }
// TileExtra kind 0x10 team byte (+0x30), default 4 when the tile has none yet.
inline uint8_t tile_team(size_t index) {
    const auto tile=room().game.fixture_tiles.find(index);
    if(tile!=room().game.fixture_tiles.end() && tile->second.extra.size()==2 && tile->second.extra[0]==16)
        return tile->second.extra[1];
    return ffa_team;
}
inline void set_tile_team(size_t index,uint8_t team) {
    auto& tile=room().game.fixture_tiles[index];
    tile.extra={16,team}; tile.flags|=1;
    room().dirty=true;
}
inline void tile_update(size_t index) { side::world_packet(room().game.lock_update(index)); }
inline void set_item(size_t index,uint16_t id) { room().game.foreground[index]=id; room().dirty=true; }
inline std::optional<size_t> world_lock() { return room().game.world_lock(); }
// TileExtra::HasActualKeyToLock: the owner or an access-list entry (public access is not a key).
inline bool has_key(const Session& s) {
    const auto lock=world_lock();
    if(!lock) return false;
    const auto info=room().game.lock_at(*lock);
    const auto user=int32_t(s.user_id());
    return info && (info->owner==user || std::find(info->access.begin(),info->access.end(),user)!=info->access.end());
}
inline bool ghost(const Session& s) {
    return moderation::is_mod(s) && playmod_api::active(side::key_of(s),playmod_api::ghost,side::now_ms());
}
inline bool dead(const Session& s) { return s.respawn_at!=0; }
inline std::pair<float,float> centre(const Session& s) { return {s.x+10.f,s.y+15.f}; }
inline void world_effect(float x,float y) { side::each_player([&](ENetPeer* p,Session&) { side::effect(p,effect_score,x,y); }); }

// --- battle packets --------------------------------------------------------------------
enum : uint32_t { ev_state=0, ev_end=1, ev_player_score=2, ev_team_score=3, ev_flag_taken=4, ev_flag=5, ev_out=6 };
// Header: net id +0x04 (-1 for none), team or captured flag +0x14, event +0x2c, value +0x30.
inline wire::Bytes event_packet(uint32_t event,int net_id,int value,int extra=0) {
    auto b=wire::update(0x1c,{},net_id,extra);
    wire::put32(b,48,event); wire::put32(b,52,uint32_t(value));
    return b;
}
inline wire::Bytes join_packet(uint32_t net_id,uint8_t team) {
    auto b=wire::update(0x1b,{},int32_t(net_id),0);
    wire::put32(b,48,team);
    return b;
}
// BattleStatus: name, seconds left, team count and one score per team; the
// battle flags are at +0x30. The name argument is lost in the export; the
// game's name is inferred.
inline wire::Bytes state_packet(const Battle& b) {
    wire::Writer w;
    w.str16(b.def.name); w.u32(uint32_t(b.time_left)); w.u8(b.def.teams);
    for(int t=0;t<b.def.teams && t<4;++t) w.u32(uint32_t(b.team_score[t]));
    auto out=wire::update(0x1c,w.data,0,0);
    wire::put32(out,48,ev_state); wire::put32(out,52,b.def.flags);
    return out;
}
inline void broadcast_event(uint32_t event,int net_id,int value,int extra=0) { side::world_packet(event_packet(event,net_id,value,extra)); }

// --- players --------------------------------------------------------------------------
inline bool in_battle(const Session& s) { auto f=players.find(s.id); return f!=players.end() && f->second.team!=no_team; }
inline void reset_player(Session& s,uint8_t team=no_team) {
    auto& p=player(s); p=Player{}; p.team=team; p.cooldown=side::now_ms()+1000;
}
inline void join_team(Battle& b,Session& s,uint8_t team) {
    auto& p=player(s);
    p=Player{}; p.team=team; p.lives=b.def.lives; p.cooldown=side::now_ms()+1000;
    ++b.team_count[team==ffa_team?0:team];
    b.order.push_back(s.id);
}
// Battle::AssignToARandomTeam @005d4070: FFA team 4 under the max size; otherwise
// the least-filled team below max, a tie switching with Random(2).
inline bool assign_random(Battle& b,Session& s) {
    if(ghost(s)) return false;
    if(has_key(s) && !(b.def.flags&owner_plays)) return false;
    if(!b.def.teams) {
        if(b.def.max && b.def.max<=b.team_count[0]) return false;
        join_team(b,s,ffa_team); return true;
    }
    int pick=-1;
    for(int t=0;t<b.def.teams;++t) {
        if(b.def.max && b.team_count[t]>=b.def.max) continue;
        if(pick<0 || b.team_count[t]<b.team_count[pick]) pick=t;
        else if(b.team_count[pick]==b.team_count[t] && side::random(2)) pick=t;
    }
    if(pick<0) return false;
    join_team(b,s,uint8_t(pick)); return true;
}
// Battle::AssignToATeam @005d47b0: a valid team below max, otherwise a random team.
inline bool assign_team(Battle& b,Session& s,uint8_t team) {
    if(ghost(s)) return false;
    if(b.def.teams && team<b.def.teams) {
        if(b.def.max && b.def.max<=b.team_count[team]) return assign_random(b,s);
        join_team(b,s,team); return true;
    }
    return assign_random(b,s);
}
// Battle::AssignTeams @005d4ad0: Staging Platform players first, then the rest;
// lock holders sit out unless Owner Plays.
inline bool assign_teams(Battle& b) {
    b.order.clear();
    std::vector<Session*> list;
    for(auto& [peer,s]:room().players) if(peer->state==ENET_PEER_STATE_CONNECTED) list.push_back(s);
    for(auto* s:list) reset_player(*s);
    for(auto* s:list) {
        const auto tile=side::tile_of(*s);
        if(room().game.foreground[tile]!=staging_platform) continue;
        if(has_key(*s) && !(b.def.flags&owner_plays)) continue;
        assign_team(b,*s,tile_team(tile));
    }
    for(auto* s:list) {
        if((has_key(*s) && !(b.def.flags&owner_plays)) || in_battle(*s)) continue;
        assign_random(b,*s);
    }
    if(b.order.empty()) return false;
    if(!b.def.teams) return b.def.min<=b.team_count[0];
    for(int t=0;t<b.def.teams;++t) if(b.team_count[t]<b.def.min) return false;
    return true;
}
inline void set_pos(Session& s,size_t tile) {
    s.x=float(tile%100*32); s.y=float(tile/100*32); s.movement.clear();
    broadcast_target(s.id,{V::str("OnSetPos"),V::vec2(s.x,s.y)});
}
// Battle::RespawnSansDeath @005d20d0: a random grave of the player's team, else
// the normal respawn tile; cooldown 1000 ms, then a SmokePoof unless invisible.
inline void respawn(Battle& b,Session& s) {
    const auto team=player(s).team;
    if(team<5 && !b.graves[team].empty()) set_pos(s,b.graves[team][size_t(side::random(int(b.graves[team].size())))]);
    else set_pos(s,session_rules::respawn_tile(s));
    player(s).cooldown=side::now_ms()+1000;
    player(s).attacker=0;
    if(!ghost(s)) { const auto [x,y]=centre(s); side::smoke_poof(x,y); }
}

// --- flags --------------------------------------------------------------------------------
inline FlagInfo* flag_carried_by(Battle& b,uint32_t id) {
    for(auto& f:b.flags) if(f.state==1 && f.object==id) return &f;
    return nullptr;
}
inline void restore_flag_tile(size_t tile) {
    if(tile<room().game.foreground.size() && room().game.foreground[tile]==missing_flag) {
        set_item(tile,game_flag); tile_update(tile);
    }
}
// Battle::ReturnMyFlag @005d1b60: the carried flag goes home. Event 5 with
// team 0xff clears the carrier; captured marks a score.
inline void return_my_flag(Battle& b,Session& s,bool captured=false) {
    auto& p=player(s);
    if(!b.active || p.carrying==no_team) return;
    if(auto* f=flag_carried_by(b,s.id)) { restore_flag_tile(f->tile); f->state=0; }
    p.carrying=no_team;
    broadcast_event(ev_flag,int(s.id),0xff,captured);
}
// Battle::DropMyFlag @005d1cb0: a Carried Game Flag object at the player's centre.
inline void drop_my_flag(Battle& b,Session& s) {
    auto& p=player(s);
    if(!b.active || p.carrying==no_team) return;
    if(auto* f=flag_carried_by(b,s.id)) {
        gameplay::Result r;
        const auto [x,y]=centre(s);
        room().game.spawn_at(r,x-8.f,y-8.f,carried_flag,1);
        for(const auto& packet:r.packets) side::world_packet(packet);
        f->state=2; f->tick=side::now_ms(); f->object=room().game.last_uid;
        flag_objects[f->object]=p.carrying;
    }
    p.carrying=no_team;
    broadcast_event(ev_flag,int(s.id),0xff);
}
inline void remove_flag_object(uint32_t uid) {
    flag_objects.erase(uid);
    if(room().game.drops.erase(uid)) side::world_packet(side::object_removal(uid));
}
// Battle::PickUpDroppedFlag @005d1e20 (s==nullptr: the server returns it).
// Own team -> the flag goes home; another team's -> the player carries it.
inline bool pick_up_dropped(Battle& b,Session* s,uint32_t uid) {
    if(!b.active) return false;
    const auto team=flag_objects.find(uid);
    if(team==flag_objects.end()) return false;
    if(s) {
        const auto& p=player(*s);
        if(dead(*s) || side::now_ms()<=p.cooldown || p.team==no_team || p.carrying!=no_team) return false;
    }
    for(auto& f:b.flags) {
        if(f.state!=2 || f.object!=uid) continue;
        if(!s || player(*s).team==team->second) { restore_flag_tile(f.tile); f.state=0; }
        else { f.state=1; f.object=s->id; player(*s).carrying=uint8_t(team->second); }
        break;
    }
    broadcast_event(ev_flag,s?int(s->id):-1,int(team->second));
    flag_objects.erase(team);
    return true;
}

// --- game flow ------------------------------------------------------------------------------
inline void end(Battle& b);
// Battle::RestoreGameBlocks @005d5980: Missing flags and busted blocks come back.
inline void restore_blocks() {
    auto& g=room().game;
    for(size_t i=0;i<g.foreground.size();++i) {
        if(g.foreground[i]==missing_flag) { set_item(i,game_flag); g.damage.erase(i); tile_update(i); }
        else if(g.foreground[i]==busted_block) { set_item(i,game_block); g.damage.erase(i); tile_update(i); }
    }
}
// Battle::DescribeWinners @005d3350 (plain team names).
inline std::string describe_winners(Battle& b) {
    if(!b.def.teams) {
        std::vector<Session*> list;
        for(const auto id:b.order) if(auto* s=session_by_id(id)) list.push_back(s);
        if(list.empty()) return "Everybody quit!";
        int best=INT_MIN;
        for(auto* s:list) best=std::max(best,player(*s).score);
        std::vector<std::string> names;
        for(auto* s:list) if(player(*s).score==best) names.push_back(s->name);
        if(names.size()==1) return names[0]+" wins with "+std::to_string(best)+"!";
        return "It's a tie! "+join_and(names)+" win with "+std::to_string(best)+"!";
    }
    int best=INT_MIN;
    for(int t=0;t<b.def.teams && t<4;++t) best=std::max(best,b.team_score[t]);
    std::vector<std::string> names;
    for(int t=0;t<b.def.teams && t<4;++t) if(b.team_score[t]==best) names.push_back(team_name(uint8_t(t),false));
    if(names.size()==1) return "The "+names[0]+" win with "+std::to_string(best)+"!";
    return "It's a tie! "+join_and(names)+" win with "+std::to_string(best)+"!";
}
// Battle::Score @005d75c0 / part @005d6270.
inline void score(Battle& b,Session& s,int points,bool respawn_now) {
    if(!b.active || !points) return;
    auto& p=player(s);
    int total;
    if(!b.def.teams) { total=(p.score+=points); broadcast_event(ev_player_score,int(s.id),points); }
    else {
        const auto t=std::min<uint8_t>(p.team,3);
        total=(b.team_score[t]+=points);
        broadcast_event(ev_team_score,-1,points,t);
    }
    if(b.def.score>0 && total>=int(b.def.score)) { end(b); return; }
    p.cooldown=side::now_ms()+1000;
    if((b.def.flags&respawn_on_score) && respawn_now) respawn(b,s);
    if(b.def.flags&reset_on_score) b.reset_pending=true;
}
// Battle::End @005d5b20.
inline void end(Battle& b) {
    if(!b.active) return;
    b.ending=true;
    const auto text=headline(b)+(b.time_left==0?"Time's up! ":"")+describe_winners(b)+"``";
    side::each_player([&](ENetPeer* peer,Session&) {
        side::notify(peer,text,"audio/race_end.wav","interface/large/game_over.rttex");
        say(peer,text);
    });
    for(const auto id:b.order) if(auto* s=session_by_id(id)) {
        if(player(*s).carrying!=no_team) return_my_flag(b,*s);
        reset_player(*s);
        respawn(b,*s);
    }
    for(auto& f:b.flags) if(f.state==2) {
        const auto uid=f.object;
        pick_up_dropped(b,nullptr,uid);
        remove_flag_object(uid);
    }
    for(auto& g:b.graves) g.clear();
    b.order.clear();
    b.active=false;
    broadcast_event(ev_end,-1,0);
    restore_blocks();
    if(b.def.flags&auto_restart) b.time_left=5;
}
// Battle::Restart @005d4c50.
inline bool restart(Battle& b) {
    auto& g=room().game;
    if(b.generator>=g.foreground.size() || g.foreground[b.generator]!=game_generator) { b.active=false; return false; }
    b.ending=false; b.active=true; b.order.clear(); b.flags.clear();
    b.tick_base=side::now_ms(); b.skip_death=false; b.reset_pending=false;
    for(int t=0;t<4;++t) { b.team_score[t]=0; b.team_count[t]=0; }
    for(auto& v:b.graves) v.clear();
    for(size_t i=0;i<g.foreground.size();++i)
        if(g.foreground[i]==game_grave) { const auto t=tile_team(i); if(t<5) b.graves[t].push_back(i); }
    b.time_left=int(b.def.time);
    if(!assign_teams(b)) {
        side::world_say("Game couldn't start because there aren't enough players!");
        b.active=false; b.order.clear();
        for(auto& [peer,s]:room().players) reset_player(*s);
        return false;
    }
    for(const auto id:b.order) if(auto* s=session_by_id(id)) {
        respawn(b,*s);
        side::world_packet(join_packet(s->id,player(*s).team));
    }
    const auto text=headline(b)+describe(b)+"``";
    side::each_player([&](ENetPeer* peer,Session&) {
        side::notify(peer,text,"audio/race_start.wav","interface/large/game_on.rttex");
        say(peer,text);
    });
    side::world_packet(state_packet(b));   // SendBattleState(NULL)
    return true;
}
// Battle::Start @005d53d0 (from the Game Generator dialog).
inline void start(ENetPeer* peer,Session& s,size_t generator) {
    auto& b=battle();
    if(b.active) { side::bubble(peer,s.id,"Can't start a game during another game!"); return; }
    if(!world_lock()) { side::bubble(peer,s.id,"Can't start a game in an unlocked world!"); return; }
    if(!has_key(s) && !moderation::is_mod(s)) {
        side::bubble(peer,s.id,"Only people with access to the World Lock can start games!"); return;
    }
    b.def=definition_at(generator); b.generator=generator;
    if(!restart(b)) return;
    // Battle::RuleChecker @005d1500 runs the same test.
    if(b.def.points[p_goal] && !(b.def.flags&respawn_on_score))
        say(peer,"`4RULE WARNING:`` You get points for touching a `5Goal Block`` but you didn't check `5Respawn On Score`` so people can score like crazy!");
}
// Battle::LastManStanding @005d6660.
inline void last_standing(Battle& b,Session& s) {
    const auto text=b.def.teams?"The "+team_name(player(s).team,true)+" are the last team standing!"
                               :s.name+" is the last player standing!";
    side::world_say(text);
    score(b,s,b.def.points[p_last],false);
    if(b.def.teams!=1) end(b);
}
// Battle::OnPlayerLeft @005d69b0.
inline void player_left(Battle& b,Session& s) {
    auto found=players.find(s.id);
    if(!b.active || found==players.end() || found->second.team==no_team) { if(found!=players.end()) found->second=Player{}; return; }
    auto& p=found->second;
    auto& count=b.team_count[p.team==ffa_team?0:std::min<uint8_t>(p.team,3)];
    if(count) --count;
    return_my_flag(b,s);
    p=Player{};
    b.order.erase(std::remove(b.order.begin(),b.order.end(),s.id),b.order.end());
    std::vector<Session*> rest;
    for(const auto id:b.order) if(auto* other=session_by_id(id)) rest.push_back(other);
    if(rest.empty()) { end(b); return; }
    if(rest.size()==1) { last_standing(b,*rest[0]); return; }
    if(b.def.teams>1) {
        const auto t=player(*rest[0]).team;
        if(std::all_of(rest.begin(),rest.end(),[&](Session* o) { return player(*o).team==t; })) last_standing(b,*rest[0]);
    }
}
// Battle::PlayerOutOfLives @005d6d30.
inline void out_of_lives(Battle& b,Session& s) {
    const auto& p=player(s);
    side::world_say(b.def.teams?s.name+" of the "+team_name(p.team,true)+" is out of the game!"
                               :s.name+" is out of the game, with "+std::to_string(p.score)+" points!");
    broadcast_event(ev_out,int(s.id),0);
    player_left(b,s);
}
// Battle::OnPlayerDeath @005d71d0 (called from GameClient::OnDeathSpike @0052de60).
inline void player_death(Battle& b,Session& s) {
    if(!b.active || !in_battle(s)) return;
    auto& p=player(s);
    p.cooldown=side::now_ms()+1000;
    if(!b.ending && p.attacker) {
        if(auto* killer=session_by_id(p.attacker); killer && killer!=&s && in_battle(*killer)) {
            for(const auto& [other,player]:room().players)
                if(player==killer) { life_goals::earn(other,*killer,1,1); break; } // EarnQuestProgress(1, 1)
            score(b,*killer,b.def.points[p_kill],true);
            if(b.def.points[p_kill]>0) { const auto [x,y]=centre(s); world_effect(x,y); }
        }
    }
    if(!b.active) return;
    p.attacker=0;
    drop_my_flag(b,s);
    if(!b.skip_death && !b.ending) {
        score(b,s,b.def.points[p_die],false);
        if(!b.active) return;
        if(p.lives && b.def.lives) {
            --p.lives;
            if(auto* peer=peer_of(s)) {
                if(p.lives==1) side::overlay(peer,"`4ONE LIFE LEFT!!``");
                else if(p.lives>=2) side::overlay(peer,std::to_string(p.lives)+" lives left!");
            }
            if(!p.lives) { b.skip_death=false; out_of_lives(b,s); return; }
        }
        p.grave_respawn=true;
    }
    b.skip_death=false;
}
// Battle::OnFlagTouch @005d5780.
inline void flag_touch(Battle& b,Session& s,size_t tile) {
    if(!b.active || dead(s)) return;
    auto& p=player(s);
    if(side::now_ms()<=p.cooldown || p.carrying!=no_team || p.team==no_team) return;
    const auto team=tile_team(tile);
    if(p.team==team) return;
    set_item(tile,missing_flag);           // the client changes the tile itself on event 4
    broadcast_event(ev_flag_taken,int(s.id),int(tile));
    p.carrying=team;
    FlagInfo* slot=nullptr;
    for(auto& f:b.flags) if(f.state==0) { slot=&f; break; }
    if(!slot) { b.flags.push_back({}); slot=&b.flags.back(); }
    *slot={team,1,side::now_ms(),s.id,tile};
}
// Battle::OnGoalStep @005d6420.
inline void goal_step(Battle& b,Session& s,size_t tile) {
    if(dead(s)) return;
    auto& p=player(s);
    if(side::now_ms()<=p.cooldown) return;
    const bool carrying=p.carrying!=no_team;
    const float cx=float(tile%100*32+16), cy=float(tile/100*32+16);
    score(b,s,b.def.points[p_goal],!carrying);
    if(b.def.points[p_goal]>0) world_effect(cx,cy);
    if(!b.active || p.carrying==no_team) return;
    if(b.def.points[p_flag]>0) world_effect(cx,cy);
    return_my_flag(b,s,true);
    score(b,s,b.def.points[p_flag],true);
}
// Battle::ResetAllTheThings @005d77d0.
inline void reset_all(Battle& b) {
    for(const auto id:b.order) if(auto* s=session_by_id(id)) {
        return_my_flag(b,*s);
        respawn(b,*s);
    }
    for(auto& f:b.flags) if(f.state==2) {
        const auto uid=f.object;
        pick_up_dropped(b,nullptr,uid);
        remove_flag_object(uid);
    }
    restore_blocks();
}
// Battle::BroadcastTimeLeftIfNeeded @005d2250.
inline std::string time_left_text(const Battle& b,int left) {
    if(left==int(b.def.time)) return "";
    std::string what;
    switch(left) {
        case 60: what="1 minute"; break;
        case 30: what="30 seconds"; break;
        case 10: what="10 seconds"; break;
        case 5: case 4: case 3: case 2: what=std::to_string(left)+" seconds"; break;
        case 1: what="1 second"; break;
        default: if(left>0 && left%60==0) what=time_seconds(unsigned(left),true);
    }
    return what.empty()?"":"Game ends in `5"+what+"``!";
}
// Battle::Update @005d7aa0 (GameWorld::Update), once per second of game time.
inline void update(Battle& b,uint64_t now) {
    if(!b.active) {
        if(!(b.def.flags&auto_restart) || b.time_left<1 || now-b.tick_base<1000) return;
        b.tick_base+=1000;
        if(b.time_left==4) side::world_say("The game is restarting for another round in a few seconds!");
        if(--b.time_left==0) restart(b);
        return;
    }
    if(!world_lock()) { end(b); return; }
    if(b.reset_pending) { reset_all(b); b.reset_pending=false; }
    if(now-b.tick_base>999) {
        b.tick_base+=1000;
        if(b.time_left>0) {
            --b.time_left;
            if(const auto text=time_left_text(b,b.time_left); !text.empty()) side::world_say(text);
            if(b.time_left==0) { end(b); return; }
        }
    }
    for(auto& f:b.flags) {
        if(f.state!=2 || now-f.tick<=10000) continue;
        const auto uid=f.object;
        restore_flag_tile(f.tile);
        f.state=0;
        broadcast_event(ev_flag,-1,f.team);
        remove_flag_object(uid);
    }
}

// --- Game Block smashing (HandleTileChangeRequest @005afa70, 0x5b2068..0x5b3487) ------
// Battle::CanBreakBlock @005d27e0.
inline bool can_break(const Battle& b,uint8_t player_team,uint8_t block_team) {
    if(player_team==block_team) return (b.def.flags&smash_own)!=0;
    return (b.def.flags&smash_enemy)!=0;
}
// Battle::BlockDamageModifier @005d27a0 and the rounding in HandleTileChangeRequest.
inline int block_damage(unsigned durability,unsigned block_hits,unsigned punch) {
    if(!block_hits) return 0;
    const double modifier=(double(durability)/double(block_hits))/6.0;
    return int(double(punch)*modifier+0.5);
}
// Battle::GetPunchDamage @005d29e0.
inline float punch_damage(const Battle& b) { return b.def.punch?5.f/float(b.def.punch):0.f; }

inline bool smash(ENetPeer* peer,Session& s,int x,int y) {
    auto& b=battle();
    const auto index=size_t(y*100+x);
    auto& g=room().game;
    if(!b.active || g.foreground[index]!=game_block) return false;
    if(dead(s) || !lock_reach(s,x,y)) return true;
    if(!session_rules::can_punch_again(s,true)) return true;
    const auto& p=player(s);
    if(!in_battle(s) || !b.def.block || !can_break(b,p.team,tile_team(index))) {
        send_bytes(peer,g.lock_update(index));
        side::each_player([&](ENetPeer* other,Session&) {
            send_bytes(other,wire::update(1,wire::variants({V::str("OnPlayPositioned"),V::str("audio/punch_locked.wav")}),int32_t(s.id),0));
        });
        return true;
    }
    const unsigned limit=game_block<g.item_durability.size()?g.item_durability[game_block]:0;
    if(!limit) return true;
    const int hit=std::max(1,block_damage(limit,b.def.block,character_state::punch_damage(s)));
    const auto now=side::now_ms();
    auto& state=g.damage[index];
    if(state.expires<now) state={};
    state.amount=uint8_t(std::min(limit,unsigned(state.amount)+unsigned(hit)));
    state.expires=now+(game_block<g.item_reset_seconds.size()?uint64_t(g.item_reset_seconds[game_block])*1000:10000);
    side::world_packet(gameplay::tile_change(8,x,y,uint32_t(hit),int32_t(s.id)));
    if(state.amount<limit) return true;
    g.damage.erase(index);
    set_item(index,busted_block);
    tile_update(index);
    score(b,s,b.def.points[p_smash],true);
    return true;
}
// HandlePunchRequest @005a7220: both players in the battle and on different teams
// (or free-for-all) -> OnDamage(victim, GetPunchDamage()). Returns the victim hit.
inline Session* pvp_hit(Battle& b,Session& s,int x,int y) {
    if(!b.active || !in_battle(s) || dead(s)) return nullptr;
    for(auto& [peer,target]:room().players) {
        if(target==&s || dead(*target) || int((target->x+10)/32)!=x || int((target->y+15)/32)!=y) continue;
        if(!in_battle(*target)) continue;
        if(player(s).team==player(*target).team && b.def.teams) continue;
        const auto damage=punch_damage(b);
        if(damage<=0.f) continue;
        player(*target).attacker=s.id;
        if(session_rules::damage(*target,damage)) begin_death(*target,"battle");
        return target;
    }
    return nullptr;
}

// --- dialogs ---------------------------------------------------------------------------------
inline std::string header(uint16_t item,size_t tile) {
    return "set_default_color|`o\nadd_label_with_icon|big|`w"+side::item_name(item)+"``|left|"+std::to_string(item)
        +"|\nembed_data|tilex|"+std::to_string(tile%100)+"\nembed_data|tiley|"+std::to_string(tile/100);
}
inline bool taped(const Session& s) { return playmod_api::active(side::key_of(s),playmod_api::duct_tape,side::now_ms()); }
// ClientDialog::OnRequestDialogGameGen @00645970.
inline std::string generator_dialog(const Session& s,size_t tile,bool& refused) {
    refused=false;
    const auto& b=battle();
    const bool access=room().game.can_edit(tile,int32_t(s.user_id())) || moderation::is_mod(s);
    std::string out=header(game_generator,tile);
    const bool running=b.active && b.generator==tile;
    if(!b.active && access) {
        if(taped(s)) { refused=true; return ""; }
        const auto d=definition_at(tile);
        auto n=[](long long v) { return std::to_string(v); };
        auto bit=[&](uint32_t f) { return std::string((d.flags&f)?"1":"0"); };
        out+="\nadd_spacer|small|\nadd_button|start|`4Start Game!``|noflags|0|0|\nadd_url_button|comment|`wGet Help``|noflags|http://growtopiagame.com/game_gen.php|Open Game Generator instructions in your browser?|0|0|\n"
            "add_text_input|gamename|Name:|"+d.name+"|64|\nadd_text_input|teams|Teams:|"+n(d.teams)+"|2|\nadd_text_input|lives|Lives:|"+n(d.lives)
            +"|3|\nadd_text_input|time|Time (Seconds):|"+n(d.time)+"|6|\nadd_text_input|score|Goal Score:|"+n(d.score)
            +"|8|\nadd_text_input|minsize|Min Team Size:|"+n(d.min)+"|3|\nadd_text_input|maxsize|Max Team Size:|"+n(d.max)
            +"|3|\nadd_textbox|Point Values:|left|\nadd_text_input|point0| - Kill:|"+n(d.points[0])+"|4|\nadd_text_input|point1| - Last Standing:|"+n(d.points[1])
            +"|4|\nadd_text_input|point2| - Goal:|"+n(d.points[2])+"|4|\nadd_text_input|point3| - Flag:|"+n(d.points[3])
            +"|4|\nadd_text_input|point4| - Smash:|"+n(d.points[4])+"|4|\nadd_text_input|point5| - Die:|"+n(d.points[5])
            +"|4|\nadd_checkbox|check_respawn|Respawn on Score|"+bit(respawn_on_score)+"\nadd_checkbox|check_reset|Reset on Score|"+bit(reset_on_score)
            +"\nadd_checkbox|check_owner|Owner Plays|"+bit(owner_plays)+"\nadd_checkbox|check_late|Late Joins|"+bit(late_joins)
            +"\nadd_checkbox|check_smash1|Smash Enemy Blocks|"+bit(smash_enemy)+"\nadd_checkbox|check_smash2|Smash Own Blocks|"+bit(smash_own)
            +"\nadd_checkbox|check_nomusic|Disable Game Music|"+bit(no_music)+"\nadd_checkbox|check_nolog|Don't Use Chat Log|"+bit(no_log)
            +"\nadd_checkbox|check_autostart|Restart Automatically|"+bit(auto_restart)+"\nadd_text_input|punch|Player Hits:|"+n(d.punch)
            +"|2|\nadd_text_input|block|Block Hits:|"+n(d.block)+"|3|\nadd_spacer|small|\nend_dialog|game_edit|Cancel|Update|\n";
        return out;
    }
    const auto d=running?b.def:definition_at(tile);
    out+="\nadd_spacer|small|\n";
    if(!access) {
        if(!b.active) out+="add_label|small|`4No game active now.|left|\n";
        else out+="add_label|small|`2Game active!``"+(b.def.time>0?" Time left: `w"+time_seconds(unsigned(std::max(0,b.time_left)),false)+"``":std::string())+"|left|\n";
    } else out+="add_button|quit|`4Cancel Game!``|noflags|0|0|\n";
    out+="add_textbox|"+d.name+"|64|\n";
    std::string teams=d.teams?"add_smalltext|"+std::to_string(d.teams)+" Teams":"add_smalltext|Free-for-all";
    if(d.min || d.max) {
        const auto range=std::to_string(d.min)+"-"+std::to_string(d.max)+" players";
        if(d.teams) teams+=d.min?" of "+range:" of up to "+std::to_string(d.max)+" players";
        else teams+=d.min?" ("+range+")":" (up to "+std::to_string(d.max)+" players)";
    }
    out+=teams+"|left|\n";
    if(d.lives) out+="add_smalltext|"+std::to_string(d.lives)+" Lives|left|\n";
    if(d.time) out+="add_smalltext|Time Limit: "+std::to_string(d.time)+"s|left|\n";
    if(d.score) out+="add_smalltext|Score Limit: "+std::to_string(d.score)+"|left|\n";
    out+="add_textbox|Point Values:|left|\n";
    const char* labels[]={" - Kill a player: ",d.teams?" - Last team standing: ":" - Last player standing: ",
        " - Touch Game Goal: "," - Capture a Game Flag: "," - Smash a Game Block: "," - Die: "};
    for(int i=0;i<6;++i) if(d.points[i]) out+="add_smalltext|"+std::string(labels[i])+std::to_string(int(d.points[i]))+"|left|\n";
    out+="add_spacer|small|\n";
    if(d.flags&respawn_on_score) out+="add_smalltext|Players respawn when they score.|left|\n";
    if(d.flags&reset_on_score) out+="add_smalltext|All players, flags, and blocks reset when someone scores.|left|\n";
    if(d.flags&late_joins) out+="add_smalltext|Players who arrive late can join.|left|\n";
    if(d.block) {
        const bool enemy=d.flags&smash_enemy, own=d.flags&smash_own;
        const auto hits=std::to_string(d.block)+" hits.|left|\n";
        if(enemy && own) out+="add_smalltext|Players can smash all Game Blocks in "+hits;
        else if(enemy) out+="add_smalltext|Players can smash enemy Game Blocks in "+hits;
        else if(own) out+="add_smalltext|Players can smash their team's Game Blocks in "+hits; // suffix inferred
    } else out+="add_smalltext|Game Blocks are indestructible.|left|\n";
    if(d.punch) out+="add_smalltext|Players can kill enemies in "+std::to_string(d.punch)+" hits.|left|\n";
    if(d.flags&auto_restart) out+="add_smalltext|The game will automatically restart when it ends.|left|\n";
    return out+"add_spacer|small|\nend_dialog|game_inprog|Exit||\n";
}
// ClientDialog::OnRequestDialogTeam @00644d50.
inline std::string team_dialog(const Session& s,size_t tile) {
    std::string out=header(room().game.foreground[tile],tile)+"\nadd_spacer|small|\nadd_textbox|Choose a team:|left|\n";
    if(!room().game.can_edit(tile,int32_t(s.user_id())) && !moderation::is_mod(s)) out+="add_textbox|You can't hack this!|left|\n";
    else {
        static const char* names[]={"Rabbits","Bombers","Yaks","Penguins","None"};
        out+="text_scaling_string|Penguins|\n";
        for(int i=0;i<5;++i)
            out+="add_button_with_icon|team"+std::to_string(i)+"|`$"+names[i]+"``|noflags|"+std::to_string(-10-i)+"||\n";
        out+="add_button_with_icon||END_LIST|noflags|0||\n";
    }
    return out+"add_spacer|small|\nend_dialog|team_edit|Cancel||\n";
}
// GetIntFromTextSpecial @0063f0f0: a missing value reads as 0, then clamp.
inline long long int_field(const std::map<std::string,std::string>& f,const std::string& key,long long lo,long long hi) {
    long long v=0;
    try { const auto text=field(f,key); if(!text.empty()) v=std::stoll(text); } catch(...) { v=0; }
    return std::clamp(v,lo,hi);
}
inline std::optional<size_t> dialog_tile(const std::map<std::string,std::string>& f) {
    if(!side::digits(field(f,"tilex"),3) || !side::digits(field(f,"tiley"),3)) return std::nullopt;
    const auto x=std::stoul(field(f,"tilex")), y=std::stoul(field(f,"tiley"));
    if(x>=100 || y>=60) return std::nullopt;
    return size_t(y*100+x);
}

// --- hooks ------------------------------------------------------------------------------------
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(x<0 || y<0 || x>=100 || y>=60) return false;
    const auto index=size_t(y*100+x);
    const auto fg=room().game.foreground[index];
    if(item==32 && fg==game_generator) {
        if(!social::near_tile(s,unsigned(x),unsigned(y)) && !lock_reach(s,x,y)) return true;
        bool refused=false;
        const auto text=generator_dialog(s,index,refused);
        if(refused) side::bubble(peer,s.id,"Can't do that while taped!");
        else social::dialog(peer,text);
        return true;
    }
    if(item==32 && fg && team_tile(fg)) {
        if(!lock_reach(s,x,y)) return true;
        if(running()) { side::overlay(peer,"Can't change that during a Game!"); return true; }
        social::dialog(peer,team_dialog(s,index));
        return true;
    }
    if(item==18) {
        if(!running()) return false;
        auto& b=battle();
        if(b.active && lock_reach(s,x,y) && session_rules::now()>session_rules::next_punch[&s]) pvp_hit(b,s,x,y);
        return smash(peer,s,x,y);
    }
    return false;
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& name,const std::map<std::string,std::string>& f) {
    if(name!="game_edit" && name!="game_inprog" && name!="game_view" && name!="team_edit") return false;
    const auto tile=dialog_tile(f);
    if(!tile) return true;
    auto& g=room().game;
    if(name=="team_edit") {
        // ClientDialog::HandleTeamDialog @0063eea0.
        if(!team_tile(g.foreground[*tile])) { say(peer,"Huh? The item is gone!"); return true; }
        if(!g.can_edit(*tile,int32_t(s.user_id())) && !moderation::is_mod(s)) return true;
        if(running()) { side::overlay(peer,"Can't change that during a Game!"); return true; }
        const auto button=field(f,"buttonClicked");
        if(button.size()==5 && button.rfind("team",0)==0 && button[4]>='0' && button[4]<'5') {
            set_tile_team(*tile,uint8_t(button[4]-'0'));
            tile_update(*tile);
        }
        return true;
    }
    // ClientDialog::HandleGameGenDialog @0063f120: game_edit 0, game_view 1, game_inprog 2.
    if(name=="game_view") return true;
    if(g.foreground[*tile]!=game_generator) return true;
    if(!g.can_edit(*tile,int32_t(s.user_id())) && !moderation::is_mod(s)) return true;
    auto& b=battle();
    if(name=="game_inprog") {
        if(field(f,"buttonClicked")=="quit" && b.active) {
            side::world_say(s.name+" cancelled the game!");
            end(b);
            b.time_left=0;
        }
        return true;
    }
    if(taped(s)) { side::bubble(peer,s.id,"Can't do that while taped!"); return true; }
    Definition d;
    d.name=swear::filter(dialogs::strip_dangerous(field(f,"gamename")));
    if(d.name.size()>32) d.name.resize(32);
    d.teams=uint8_t(int_field(f,"teams",0,4));
    d.lives=uint8_t(int_field(f,"lives",0,100));
    d.time=uint32_t(int_field(f,"time",0,3600));
    if(d.time>0 && d.time<30) d.time=30;
    d.score=uint32_t(int_field(f,"score",0,1000000));
    d.min=uint8_t(int_field(f,"minsize",0,100));
    d.max=uint8_t(int_field(f,"maxsize",0,100));
    for(int i=0;i<6;++i) d.points[i]=int8_t(int_field(f,"point"+std::to_string(i),-100,100));
    static const std::pair<const char*,uint32_t> checks[]={{"check_respawn",respawn_on_score},{"check_reset",reset_on_score},
        {"check_owner",owner_plays},{"check_late",late_joins},{"check_smash1",smash_enemy},{"check_smash2",smash_own},
        {"check_nomusic",no_music},{"check_nolog",no_log},{"check_autostart",auto_restart}};
    d.flags=0;
    for(const auto& [key,bit]:checks) if(int_field(f,key,0,1)>0) d.flags|=bit;
    d.punch=uint8_t(int_field(f,"punch",0,20));
    d.block=uint8_t(int_field(f,"block",0,100));
    save_definition(*tile,d,s.user_id());
    if(field(f,"buttonClicked")=="start") start(peer,s,*tile);
    return true;
}
inline bool command(ENetPeer*,Session&,const std::string&) { return false; }
// GameWorld::HandleTileActivateRequest @00598450: 0x656 -> OnFlagTouch, 0x67a -> OnGoalStep.
// Reached through the action-52 line in social::activate (modern_social.hpp).
inline bool use_door(ENetPeer*,Session& s,unsigned index) {
    if(index>=6000) return false;
    const auto fg=room().game.foreground[index];
    if(fg==game_flag) { if(running()) flag_touch(battle(),s,index); return true; }
    if(fg==game_goal) { if(running()) goal_step(battle(),s,index); return true; }
    return false;
}
inline std::string wrench_extra(const Session&,const Session&) { return ""; }
// GameWorld::AddClient @005a9f00: BattlePlayer::Reset(0xff), then OnNewPlayerJoined @005d4280.
inline void on_enter(ENetPeer* peer,Session& s) {
    players[s.id]=Player{};
    const auto world=travel::world();
    if(!loaded.count(world)) {
        // GameWorld::InitWorld @005ad130 -> AutoStartOnLoad @005d15b0: the first
        // auto-restart generator arms a 10 s countdown. Stand-in: run on the first
        // entry after the server loaded the world (the state is dropped on unload).
        loaded.insert(world);
        auto& g=room().game;
        for(size_t i=0;i<g.foreground.size();++i) {
            if(g.foreground[i]!=game_generator) continue;
            const auto d=definition_at(i);
            if(!(d.flags&auto_restart)) continue;
            auto& fresh=battle();
            if(fresh.active) break;
            fresh.def=d; fresh.generator=i; fresh.time_left=10; fresh.tick_base=side::now_ms();
            break;
        }
    }
    if(!running()) return;
    auto& b=battle();
    // Late joiners get a team; everyone sees the running game.
    if((b.def.flags&late_joins) && assign_random(b,s)) {
        respawn(b,s);                                             // BroadcastPlayerJoin
        side::world_packet(join_packet(s.id,player(s).team));
    }
    const auto text=headline(b)+describe(b)+"``";
    side::notify(peer,text,"audio/race_start.wav","interface/large/game_on.rttex");
    say(peer,text);
    send_bytes(peer,state_packet(b));
}
// GameWorld::RemoveClient @005a1630 -> Battle::OnPlayerLeft @005d69b0.
inline void on_leave(ENetPeer*,Session& s) {
    auto found=battles.find(travel::world());
    if(found!=battles.end()) player_left(found->second,s);
    players.erase(s.id);
    inventory_refresh.erase(s.id);
}
inline void on_death(Session& s) {
    auto found=battles.find(travel::world());
    if(found!=battles.end()) player_death(found->second,s);
}
// HandleObjectActivateRequest @0059a530: object 0x65a goes to PickUpDroppedFlag and
// never into the backpack. Here the pickup already ran, so the flag is taken back
// out; a refused pickup puts the object back where it was (stand-in).
inline void on_pickup(ENetPeer*,Session& s,uint32_t uid) {
    auto team=flag_objects.find(uid);
    if(team==flag_objects.end()) return;
    auto& b=battle();
    s.inventory.remove(carried_flag,1);
    inventory_refresh.insert(s.id);
    if(pick_up_dropped(b,&s,uid)) return;
    // Refused: the object was collected by the generic path; put it back.
    for(auto& f:b.flags) if(f.state==2 && f.object==uid) {
        gameplay::Result r;
        const auto [x,y]=centre(s);
        room().game.spawn_at(r,x-8.f,y-8.f,carried_flag,1);
        for(const auto& packet:r.packets) side::world_packet(packet);
        const auto t=team->second;
        flag_objects.erase(team);
        f.object=room().game.last_uid; flag_objects[f.object]=t;
        return;
    }
    flag_objects.erase(team);
}
inline void tick(uint64_t now) {
    std::vector<std::string> names;
    for(auto it=battles.begin();it!=battles.end();) {
        // An unloaded world loses its game, as GameWorld's Battle member does.
        if(!worlds.rooms.count(it->first)) { loaded.erase(it->first); it=battles.erase(it); continue; }
        names.push_back(it->first); ++it;
    }
    for(auto it=loaded.begin();it!=loaded.end();) it=worlds.rooms.count(*it)?std::next(it):loaded.erase(it);
    for(const auto& world:names) side::in_room(world,[&] {
        auto& b=battles[world];
        update(b,now);
        // Stand-in for GameWorld's battle respawn: after the normal respawn (tick_respawns)
        // a dead battle player is moved to a grave of their team.
        for(auto& [peer,s]:room().players) {
            auto found=players.find(s->id);
            if(found==players.end()) continue;
            if(found->second.grave_respawn && !s->respawn_at) {
                found->second.grave_respawn=false;
                if(b.active && in_battle(*s)) respawn(b,*s);
            }
            if(inventory_refresh.erase(s->id)) side::send_inventory(peer,*s);
        }
    });
}

// --- self-test ------------------------------------------------------------------------------
inline void self_test() {
    auto check=[](bool ok,const char* what) { if(!ok) throw std::runtime_error(std::string("game_battle self-test: ")+what); };
    // Text helpers.
    check(time_seconds(150,true)=="2 mins, 30 secs" && time_seconds(60,true)=="1 min" && time_seconds(0,true)=="None","IntToTimeSeconds words");
    check(time_seconds(3661,true)=="1 hour, 1 min, 1 secs","IntToTimeSeconds hours");
    check(time_seconds(75,false)=="1:15" && time_seconds(3725,false)=="1:02:05","IntToTimeSeconds clock");
    check(team_name(0,true)=="`4Red Rabbits``" && team_name(3,false)=="Purple Penguins" && team_name(9,false).empty(),"BattleTeamName");
    check(join_and({"A","B","C"})=="A, B and C" && join_and({"A","B"})=="A and B","name lists");
    {
        Battle b; b.time_left=60;
        check(describe(b)=="Free-for-all battle with 3 lives. 5 points to win! (`51:00``) ","DescribeBattle FFA");
        b.def.teams=2; b.def.lives=1; b.def.score=0;
        check(describe(b)=="2 Teams battle it out. Highest score wins! (`51:00``) ","DescribeBattle teams");
        check(time_left_text(b,60).empty() && time_left_text(b,30)=="Game ends in `530 seconds``!","time left skips the full time");
        check(time_left_text(b,1)=="Game ends in `51 second``!" && time_left_text(b,120)=="Game ends in `52 mins``!","time left texts");
        check(time_left_text(b,45).empty(),"no time left text off the schedule");
        Definition d; d.name="War"; d.teams=3; d.points[2]=7; d.flags=respawn_on_score|auto_restart;
        const auto back=decode(d.name,encode(d));
        check(back.name=="War" && back.teams==3 && back.points[2]==7 && back.points[5]==-1 && back.flags==(respawn_on_score|auto_restart),"definition round trip");
        check(decode("x","garbage").name=="Classic Deathmatch","bad record keeps defaults");
    }
    // Rules.
    {
        Battle b;
        check(!can_break(b,0,1) && !can_break(b,0,0),"blocks indestructible by default");
        b.def.flags=smash_enemy; check(can_break(b,0,1) && !can_break(b,1,1),"smash enemy blocks");
        b.def.flags=smash_own; check(!can_break(b,0,1) && can_break(b,1,1),"smash own blocks");
        check(block_damage(36,3,6)==12 && block_damage(36,0,6)==0,"BlockDamageModifier");
        b.def.punch=3; check(std::abs(punch_damage(b)-5.f/3.f)<1e-6f,"GetPunchDamage");
        b.def.punch=0; check(punch_damage(b)==0.f,"no punch damage");
    }
    // Packet layouts read by the 5.63 client (offsets after the message type).
    {
        const auto e=event_packet(ev_team_score,-1,-2,1);
        check(e.size()==60 && e[4]==0x1c && wire::at32(e.data()+8)==UINT32_MAX && wire::at32(e.data()+24)==1
              && wire::at32(e.data()+48)==3 && wire::at32(e.data()+52)==uint32_t(-2),"0x1c event");
        const auto j=join_packet(42,3);
        check(j.size()==60 && j[4]==0x1b && wire::at32(j.data()+8)==42 && wire::at32(j.data()+48)==3,"0x1b join");
        Battle b; b.def.name="War"; b.def.teams=2; b.time_left=90; b.team_score[1]=-4; b.def.flags=no_log;
        const auto st=state_packet(b);
        wire::Reader r(st.data()+60,st.size()-60);
        check(st[4]==0x1c && st[16]==8 && wire::at32(st.data()+48)==0 && wire::at32(st.data()+52)==0x80 && st.size()==60+5+4+1+8,"battle state header");
        check(r.str16()=="War" && r.u32()==90 && r.u8()==2 && r.u32()==0 && r.u32()==uint32_t(-4),"battle state body");
    }
    // Synthetic world.
    static std::vector<std::pair<ENetPeer*,std::vector<unsigned char>>> out;
    auto sent=[&](const std::string& text) {
        for(const auto& [peer,bytes]:out) if(std::string(bytes.begin(),bytes.end()).find(text)!=std::string::npos) return true;
        return false;
    };
    // Events of the 0x1c packets sent so far, as {event, net id, value, extra}.
    auto events=[&] {
        std::vector<std::array<int,4>> list;
        for(const auto& [peer,b]:out) if(b.size()==60 && wire::at32(b.data())==4 && b[4]==0x1c)
            list.push_back({int(wire::at32(b.data()+48)),int(wire::at32(b.data()+8)),int(wire::at32(b.data()+52)),int(wire::at32(b.data()+24))});
        return list;
    };
    auto had=[&](std::array<int,4> e) { const auto l=events(); return std::find(l.begin(),l.end(),e)!=l.end(); };
    const auto saved_actions=worlds.base.item_actions;
    if(worlds.base.item_actions.size()<6000) worlds.base.item_actions.resize(6000,0);
    for(const auto id:{staging_platform,game_block,busted_block,game_flag,missing_flag,carried_flag,game_grave,game_goal})
        worlds.base.item_actions[id]=team_action;
    worlds.base.item_actions[game_generator]=generator_action;
    worlds.base.item_actions[242]=3;
    const std::string world="BATTLETEST";
    Room fixture;
    auto& fg=fixture.game;
    fg.item_actions=worlds.base.item_actions;
    fg.item_flags.assign(6000,0); fg.item_collision.assign(6000,0); fg.item_durability.assign(6000,36);
    fg.item_rarity.assign(6000,1); fg.item_max.assign(6000,200); fg.item_reset_seconds.assign(6000,8);
    worlds.rooms.erase(world);
    worlds.rooms.emplace(world,std::move(fixture));
    worlds.select(world);
    test_outbox=&out;
    ENetPeer pa{}, pb{}, pc{}; pa.state=pb.state=pc.state=ENET_PEER_STATE_CONNECTED;
    Session a, c, e;
    a.id=71; a.name="Owner"; a.phase=Phase::world; a.account_id=9001;
    c.id=72; c.name="Bob"; c.phase=Phase::world; c.account_id=9002;
    e.id=73; e.name="Cat"; e.phase=Phase::world; e.account_id=9003;
    auto cleanup=[&] {
        test_outbox=nullptr; worlds.base.item_actions=saved_actions;
        battles.erase(world); loaded.erase(world);
        for(const auto id:{71u,72u,73u}) { players.erase(id); inventory_refresh.erase(id); }
        for(const auto* s:{&a,&c,&e}) { session_rules::health.erase(s); session_rules::next_punch.erase(s); }
        flag_objects.clear();
        worlds.rooms.erase(world); worlds.select("");
    };
    try {
        auto& g=room().game;
        auto at=[](Session& s,int x,int y) { s.x=float(x*32); s.y=float(y*32); };
        auto act=[&](Session& s,ENetPeer* p,uint32_t item,int x,int y) { out.clear(); return tile_action(p,s,item,x,y); };
        auto submit=[&](Session& s,ENetPeer* p,const std::string& which,std::map<std::string,std::string> f) {
            out.clear(); return handle_text(p,s,which,f);
        };
        const size_t gen=20*100+10;
        g.foreground[gen]=game_generator;
        room().players={{&pa,&a}};
        on_enter(&pa,a);
        // The wrench opens the edit dialog for someone with access (unlocked world).
        at(a,10,20);
        check(act(a,&pa,32,10,20) && sent("end_dialog|game_edit|Cancel|Update|") && sent("add_text_input|gamename|Name:|Classic Deathmatch|64|"),"edit dialog");
        check(sent("add_checkbox|check_autostart|Restart Automatically|0"),"edit dialog checkboxes");
        // Start in an unlocked world is refused.
        std::map<std::string,std::string> form{{"tilex","10"},{"tiley","20"},{"gamename","Arena|x"},{"teams","2"},{"lives","2"},
            {"time","12"},{"score","3"},{"minsize","1"},{"maxsize","0"},{"point0","1"},{"point1","2"},{"point2","1"},{"point3","2"},
            {"point4","1"},{"point5","-1"},{"check_respawn","0"},{"check_smash1","1"},{"punch","2"},{"block","3"},{"buttonClicked","start"}};
        check(submit(a,&pa,"game_edit",form) && sent("Can't start a game in an unlocked world!"),"unlocked world");
        auto d=definition_at(gen);
        check(d.name=="Arenax" && d.teams==2 && d.time==30 && d.flags==smash_enemy && d.punch==2 && d.block==3,"dialog clamps and saves");
        // Lock the world for the owner; Bob joins; owner sits out (no Owner Plays).
        g.set_lock(0,242,int32_t(a.user_id()));
        at(c,30,20); at(e,31,20);
        room().players={{&pa,&a},{&pb,&c}};
        on_enter(&pb,c);
        check(submit(a,&pa,"game_edit",form) && sent("Game couldn't start because there aren't enough players!"),"not enough players");
        room().players={{&pa,&a},{&pb,&c},{&pc,&e}};
        on_enter(&pc,e);
        g.foreground[40*100+30]=game_grave; set_tile_team(40*100+30,0);
        g.foreground[40*100+31]=game_grave; set_tile_team(40*100+31,1);
        // Bob stands on a Blue staging platform.
        g.foreground[side::tile_of(c)]=staging_platform; set_tile_team(side::tile_of(c),1);
        check(submit(a,&pa,"game_edit",form) && sent("game_on.rttex") && sent("`2Arenax:`` `o2 Teams battle it out with 2 lives. 3 points to win! (`50:30``) ``"),"game starts");
        check(sent("RULE WARNING"),"rule warning for goal points without respawn");
        auto& b=battle();
        check(b.active && player(c).team==1 && player(e).team==0 && !in_battle(a),"teams assigned");
        check(player(c).lives==2 && b.team_count[0]==1 && b.team_count[1]==1,"lives and counts");
        check(int(c.x)/32==31 && int(c.y)/32==40,"respawn at a team grave");
        // Starting again while active.
        check(submit(a,&pa,"game_edit",form) && sent("Can't start a game during another game!"),"one game at a time");
        // Team tiles are locked during a game.
        g.foreground[50*100+50]=game_goal;
        at(a,50,50);
        check(act(a,&pa,32,50,50) && sent("Can't change that during a Game!"),"team change locked");
        // Info dialog while active.
        at(a,10,20);
        check(act(a,&pa,32,10,20) && sent("add_button|quit|`4Cancel Game!``") && sent("add_smalltext|2 Teams of 1-0 players|left|") && sent("end_dialog|game_inprog|Exit||"),"in-progress dialog");
        check(sent("add_smalltext|Players can smash enemy Game Blocks in 3 hits.|left|") && sent("add_smalltext|Players can kill enemies in 2 hits.|left|"),"in-progress rules");
        // PvP: Cat punches Bob twice (punch 2 -> 2.5 damage each) -> death, kill point.
        at(c,40,30); at(e,39,30);
        player(e).cooldown=0;
        check(pvp_hit(b,e,40,30)==&c && player(c).attacker==e.id && !dead(c),"first hit");
        check(pvp_hit(b,e,40,30)==&c && dead(c),"second hit kills");
        check(b.team_score[0]==1 && b.team_score[1]==-1 && player(c).lives==1 && sent("`4ONE LIFE LEFT!!``"),"kill and die points, lives");
        check(player(c).grave_respawn && player(c).attacker==0,"death bookkeeping");
        c.respawn_at=0;
        tick(side::now_ms());
        check(int(c.y)/32==40 && !player(c).grave_respawn,"grave respawn after death");
        // Flags: Cat takes Blue's flag, dies, the flag drops, Bob returns it.
        const size_t flag_tile=10*100+60;
        g.foreground[flag_tile]=game_flag; set_tile_team(flag_tile,1);
        player(e).cooldown=0; out.clear();
        flag_touch(b,e,flag_tile);
        check(had({4,int(e.id),int(flag_tile),0}),"flag taken event");
        check(g.foreground[flag_tile]==missing_flag && player(e).carrying==1,"flag taken");
        at(e,20,30);
        b.def.points[p_kill]=0;
        e.respawn_at=0;
        out.clear(); player_death(b,e);
        check(had({5,int(e.id),0xff,0}),"flag dropped event");
        check(player(e).carrying==no_team && flag_objects.size()==1 && b.flags[0].state==2,"flag dropped");
        const auto uid=flag_objects.begin()->first;
        check(g.drops.count(uid) && g.drops[uid].item==carried_flag,"Carried Game Flag object");
        g.collect(uid,c.inventory,c.id);
        player(c).cooldown=0; out.clear();
        on_pickup(&pb,c,uid);
        check(had({5,int(c.id),1,0}),"flag returned event");
        check(g.foreground[flag_tile]==game_flag && c.inventory.quantity(carried_flag)==0 && flag_objects.empty(),"own team returns the flag");
        check(inventory_refresh.count(c.id),"inventory resync queued");
        // Goal step with a captured flag (Bob takes Red's flag and scores it).
        const size_t red_flag=10*100+61;
        g.foreground[red_flag]=game_flag; set_tile_team(red_flag,0);
        player(c).cooldown=0;
        flag_touch(b,c,red_flag);
        check(player(c).carrying==0,"enemy flag carried");
        player(c).cooldown=0;
        const auto before=b.team_score[1];
        out.clear(); goal_step(b,c,50*100+50);
        check(had({3,-1,1,1}) && had({5,int(c.id),0xff,1}) && had({3,-1,2,1}),"goal, capture and score events");
        check(b.team_score[1]==before+1+2 && g.foreground[red_flag]==game_flag && player(c).carrying==no_team,"goal and capture points");
        // Dropped flags go home after 10 s.
        player(c).cooldown=0; player(c).lives=5;
        flag_touch(b,c,red_flag);
        at(c,22,30);
        out.clear();
        player_death(b,c);
        check(b.active && player(c).lives==4 && sent("4 lives left!"),"death with lives left");
        // Game Blocks: Cat smashes a Blue block in 3 hits.
        check(b.active,"game still running"); {
            const size_t blk=30*100+41;
            g.foreground[blk]=game_block; set_tile_team(blk,1);
            at(e,40,30); e.respawn_at=0;
            for(int i=0;i<3;++i) { session_rules::next_punch.erase(&e); act(e,&pc,18,41,30); }
            check(g.foreground[blk]==busted_block,"block busted in 3 hits");
            const size_t own=30*100+39;
            g.foreground[own]=game_block; set_tile_team(own,0);
            session_rules::next_punch.erase(&e);
            check(act(e,&pc,18,39,30) && sent("punch_locked.wav") && g.foreground[own]==game_block,"own block refused");
            // Dropped flag times out.
            for(auto& f:b.flags) if(f.state==2) f.tick=0;
            b.tick_base=side::now_ms();
            update(b,side::now_ms()+20000);
            check(flag_objects.empty() && g.foreground[red_flag]==game_flag,"dropped flag returned after 10 s");
        }
        // Cancel from the dialog: End broadcasts, restores blocks.
        check(b.active,"game running before cancel"); {
            check(submit(a,&pa,"game_inprog",{{"tilex","10"},{"tiley","20"},{"buttonClicked","quit"}}) && sent("Owner cancelled the game!") && sent("game_over.rttex"),"cancel game");
            check(had({1,-1,0,0}),"game end event");
        }
        check(!b.active && !in_battle(c) && !in_battle(e),"game ended");
        for(size_t i=0;i<g.foreground.size();++i) check(g.foreground[i]!=busted_block && g.foreground[i]!=missing_flag,"blocks restored");
        // Team dialog after the game.
        at(a,50,50);
        check(act(a,&pa,32,50,50) && sent("add_button_with_icon|team3|`$Penguins``|noflags|-13||") && sent("end_dialog|team_edit|Cancel||"),"team dialog");
        check(submit(a,&pa,"team_edit",{{"tilex","50"},{"tiley","50"},{"buttonClicked","team2"}}) && tile_team(50*100+50)==2,"team set");
        check(act(c,&pb,32,50,50)==true,"team dialog for others");
        // Auto-restart countdown and the FFA winner text.
        form["teams"]="0"; form["check_autostart"]="1"; form["score"]="0"; form["minsize"]="0"; form["time"]="60";
        check(submit(a,&pa,"game_edit",form) && b.active && player(c).team==ffa_team && player(e).team==ffa_team,"FFA start");
        player(c).score=4; player(e).score=4;
        b.time_left=0;
        out.clear(); end(b);
        check(sent("Time's up! It's a tie! ") && sent(" win with 4!") && b.time_left==5,"tie and restart countdown");
        uint64_t t=side::now_ms(); b.tick_base=t;
        out.clear();
        for(int i=0;i<5;++i) { t+=1000; update(b,t); }
        check(sent("The game is restarting for another round in a few seconds!") && b.active,"auto restart");
        // Leaving players: last player standing ends the game.
        out.clear();
        room().players={{&pa,&a},{&pb,&c}};
        on_leave(&pc,e);
        check(sent("Bob is the last player standing!") && !b.active,"last player standing");
    } catch(...) { cleanup(); throw; }
    cleanup();
}
} // namespace game_battle
