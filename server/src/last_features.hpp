// SPDX-License-Identifier: MIT
#pragma once
// Smaller player features of the old server: the wrench menu's status lines,
// World Lock options, world renders (mock), instruments, line of sight, timed
// effects of worn items and a few commands. New-player tips are in tips.hpp.
// Hooked in seasonal_systems.hpp.
#include "autosave.hpp"
#include "tips.hpp"
namespace last {
using V=wire::Variant;
using Fields=std::map<std::string,std::string>;
constexpr uint16_t hand_torch=3578, world_key=1424, waste_barrel=776, toxic_waste=778, cosmic_cape=3144, comet_dust=2034,
    demon_crystal=5274, celestial_lance=5276, celestial_halo=5278, emerald_lock=2408;

inline std::optional<gameplay::World::Lock> world_lock() {
    const auto at=room().game.world_lock();
    return at?room().game.lock_at(*at):std::nullopt;
}
inline bool owns_world(const Session& s) { const auto l=world_lock(); return l && l->owner==int32_t(s.user_id()); }
inline bool world_access(const Session& s) { const auto at=room().game.world_lock(); return at && room().game.can_edit(*at,int32_t(s.user_id())); }
inline uint16_t tile_flags(size_t i) { const auto t=room().game.fixture_tiles.find(i); return t==room().game.fixture_tiles.end()?uint16_t(0):t->second.flags; }

// ---- own wrench menu: ClientDialog::OnRequestPlayerPopUpDialog @0062bc70 ----
inline std::string self_buttons(const Session& s) {
    return game_battle::running() && (world_access(s) || moderation::is_mod(s))?"add_button|battleoff|`$End Game``|noflags|0|0|\n":"";
}
// GameClient::GetMusicKeyFromPos @00519830: rows count down from G.
inline char music_key(size_t tile) { return char('G'-((int(tile/100)-2)%7+7)%7); }
inline std::string self_lines(const Session& s) {
    std::string d=pineapples::wrench_line(s);
    const auto n=[](auto v) { return std::to_string(v); };
    if(const auto f=families::fires_put_out.find(s.user_id()); f!=families::fires_put_out.end() && f->second)
        d+="add_spacer|small|\nadd_smalltext|Fires Put Out: "+n(f->second)+"|left|\n";
    if(const auto w=carnival::wins.find(side::key_of(s)); w!=carnival::wins.end() && w->second)
        d+="add_smalltext|Carnival games won: "+n(w->second)+"|left|\n";
    d+="add_spacer|small|\nadd_textbox|`oYou have `w"+n(s.inventory.slots)+"`` backpack slots.``|left|\n";
    const size_t tile=side::tile_of(s), people=room().players.size();
    d+="add_textbox|`oCurrent world: `w"+travel::world()+"`` (`w"+n(tile%100)+"``, `w"+n(tile/100)+"``) (`w"+n(people)+"`` "+(people==1?"person":"people")+")````|left|\n";
    std::string owned;
    for(const auto& [name,info]:ratings::worlds_info) if(info.owner && info.owner==int32_t(s.user_id())) owned+=" "+name;
    if(!owned.empty()) d+="add_textbox|`oWorlds owned :"+owned+"``|left|\n"; // GetWorldsLockedByThisID, from the worlds seen so far
    d+=supporter::status_line(s);
    if(world_lock()) d+=std::string("add_textbox|`oYou are standing on the note \"")+music_key(tile)+"\".``|left|\n";
    char hours[32]; std::snprintf(hours,sizeof hours,"%.2f",double(seasonal::stat(s,seasonal::play_seconds))/3600);
    const auto first=int64_t(seasonal::stat(s,seasonal::first_day));
    d+=std::string("add_textbox|`oTotal time played is `w")+hours+"`` hours.  This account was created `w"
        +n(first?std::max<int64_t>(0,side::wall_day()-first):int64_t(0))+"`` days ago.``|left|\n";
    return d;
}

// ---- World Lock: OnRequestDialogLock @00622f00, HandleLockEdit @006184e0 ----
inline std::string lock_options(const Session& s,int32_t owner) {
    const std::string name=ratings::categories[ratings::worlds_info[travel::world()].category];
    if(owner!=int32_t(s.user_id()) && !moderation::is_mod(s)) return "add_textbox|Category: "+name+"|left|\n";
    std::string d="add_button|changecat|`wCategory: "+name+"``|noflags|0|0|\n";
    if(!s.inventory.quantity(world_key) && owner==int32_t(s.user_id())) d+="add_button|getKey|Get World Key|noflags|0|0|\n";
    return d;
}
// World::ObjectsAreUncovered @0073d4b0. [I] The old test also counts drops inside
// items with property bit 28 (treasure chests), which the catalog reader does not keep.
inline bool objects_uncovered() {
    const auto& g=room().game;
    static const std::set<uint16_t> small={0x342,0x7f2,0x7f4,0x262,0x118a};
    for(const auto& [uid,d]:g.drops) {
        if(d.item==0x70 || (small.count(d.item) && d.amount<10)) continue;
        const int x=int((d.x+8)/32), y=int((d.y+8)/32);
        if(x<0 || y<0 || x>=100 || y>=60) continue;
        const auto fg=g.foreground[size_t(y*100+x)];
        if(fg>=g.item_collision.size() || g.item_collision[fg]!=1) return true;
    }
    return false;
}
inline void get_key(ENetPeer* peer,Session& s) {
    const auto tell=[&](const char* text) { side::bubble(peer,s.id,text); };
    auto& g=room().game;
    if(s.inventory.quantity(world_key)) return tell("You already have a World Key!");
    size_t locks=0;
    for(const auto& [i,t]:g.fixture_tiles) if(g.lock_at(i)) ++locks;
    if(locks!=1) return tell("To trade a world, you can only have one lock on it, the `5World Lock``.  Remove the rest!");
    if(const auto lock=world_lock(); !lock || !lock_access::users_of(*lock).empty())
        return tell("You'll first need to `4remove all co-owners`` from your `5World Lock`` to get a `#World Key`` to trade this world.");
    if(objects_uncovered()) return tell("`4Oop - Can't trade a world with floating items that are unblocked or in treasure chests!``");
    for(auto id:g.foreground) if(id && (g.flags_of(id)&gameplay::World::untradeable)) return tell("`4Oop - Can't trade a world with Untradeable blocks in it!``");
    if(!s.inventory.add(world_key,1)) return tell("You can't fit all that in your backpack!"); // [S]
    tell("You got a `#World Key``! You can now trade this world to other players.");
    side::send_inventory(peer,s);
    side::sfx(peer,"audio/use_lock.wav");
}
inline bool lock_button(ENetPeer* peer,Session& s,const std::string& button) {
    if(button=="changecat") social::dialog(peer,ratings::category_dialog(ratings::worlds_info[travel::world()].category));
    else if(button=="getKey") get_key(peer,s);
    else return false;
    return true;
}

// ---- messages to moderators: SendPrivateMsg @004f63a0 ----
constexpr uint64_t mod_message_cooldown=30000;     // GameServer +0x888, constructor 004f846d
inline std::map<uint32_t,uint64_t> mod_message_at; // GameClient +0x8a8, by connection
inline std::string mod_message(const Session& from,const Session& to,bool& blocked) {
    if(!moderation::is_mod(to) || moderation::is_mod(from)) return ""; // CanMessageAMod @00514c50
    const auto now=side::now_ms();
    if(const auto at=mod_message_at.find(from.id); at!=mod_message_at.end() && now<=at->second) {
        blocked=true;
        return " (`4Note: ``To reduce spam to mods, your message was not sent.  Please wait longer before messaging a mod again.";
    }
    mod_message_at[from.id]=now+mod_message_cooldown;                  // OnMessagedAMod @00514c10
    // The original also names its support mailbox, which this server does not have.
    return " (`4Note: ``Message a mod `4ONLY ONCE`` about an issue. Mods don't fix scams or replace items, they punish players who break the `5/rules``.)";
}

// ---- world renders: OnGRenderWarn @006c82f0, HandleRenderReply @006ca360, OnGRenderDone @006c8780 ----
// Mock: no picture server exists, so a queued render only finishes after a while.
// The done dialog leaves out the View, Tweet and Facebook buttons, which need its link.
struct Render { std::string world; uint32_t user=0; uint64_t ready=0; };
constexpr size_t render_queue=50;                  // GameServer +0x40c, constructor 004f817b
constexpr uint64_t render_ms=20000;                // [S]
inline std::vector<Render> renders;
inline std::map<std::string,int64_t> rendered;     // world -> day of its last picture
inline void render_warn(ENetPeer* peer) {
    social::dialog(peer,"set_default_color|`o\nadd_label_with_icon|big|`wWorld Render``|left|656|\n"
        "add_textbox|World rendering means we'll make a picture of your `5ENTIRE world`` and host it on our server publicly, for anybody to view.<CR><CR>"
        "`4Warning:`` This picture will also include you and all co-owners on your `5World Lock``.<CR>If you'd like to keep that information private, click Cancel!|left|\n"
        "end_dialog|render_reply|Cancel|Render it!|\n");
}
inline void render_done(ENetPeer* peer,bool old) {
    social::dialog(peer,std::string("set_default_color|`o\nadd_label_with_icon|big|`wWorld Render Share``|left|656|\nadd_textbox|")
        +(old?"Oops, you can't render your world again so soon. (`5Try again tomorrow``)  But here is the last one.":"Your world has been rendered!")
        +"|left|\nend_dialog|sharing_reply|Back||\n");
}
inline void render_reply(ENetPeer* peer,Session& s) {
    const bool smod=moderation::is_smod(s);
    if(!world_lock()) { say(peer,">> Sorry, only world `5World Locked`` worlds that you own can be rendered."); return; }
    if(!owns_world(s) && !smod) { say(peer,">> Sorry, only the world owner can render it."); return; }
    const auto world=travel::world();
    if(const auto r=rendered.find(world); r!=rendered.end() && r->second==side::wall_day() && !smod) { render_done(peer,true); return; }
    if(renders.size()>=render_queue) { say(peer,">> `4OOPS:`` Render server is too busy, please try again later."); return; }
    autosave::save_world(autosave::pacer,worlds,world);
    say(peer,"Rendering world into a picture.  It might take a few minutes, keep playing and we'll let you know when it's ready.");
    rendered[world]=side::wall_day();
    renders.push_back({world,s.user_id(),side::now_ms()+render_ms});
}

// ---- instruments: HandleClientPacket @005b9050, GetInstrumentParticleFromHand @00775650 ----
inline int instrument(uint16_t hand) { return hand==1714?0x4c:hand==1710?0x4a:hand==1712?0x4b:hand==4644?0xe0:0; }
inline std::map<uint32_t,uint64_t> next_note; // ResetLastPunchTimeToNow(150), by connection
inline void play_music(ENetPeer* peer,Session& s,int x,int y) {
    const int particle=instrument(s.clothing[5]);
    if(!particle || x<0 || y<0 || x>=100 || y>=60) return;
    const auto now=side::now_ms();
    if(now<next_note[s.id]) return;
    next_note[s.id]=now+150;
    if(!room().game.can_edit(side::tile_of(s),int32_t(s.user_id())) && !moderation::is_mod(s)) {
        side::bubble(peer,s.id,"You can only `5jam`` in areas you have access to."); return;
    }
    // SendParticleEffectJustForMe @0052f1d0: the last number is how far the target is to the side.
    const auto at=side::centre(size_t(y*100+x));
    call(peer,{V::str("OnParticleEffect"),V::uint(uint32_t(particle)),V::vec2(at.x,at.y),V::real(0),V::real(float(int(side::tile_of(s)%100)-x))});
}

// ---- line of sight: HasLineOfSightToTile @00518a30, HasLineOfSightRestriction @00773950 ----
inline bool sight_restricted(uint16_t id) {
    switch(id) { case 0x694: case 0x778: case 0x774: case 0xee0: case 0xedc: case 0xede: case 0x115e: case 0x1182: return true; default: break; }
    const auto a=side::item_action(id);
    return a==2 || a==3 || a==26 || a==43 || a==27 || a==101;
}
// PlayerHasAccessToEditNoLock @0078f940: a public lock gives no key.
inline bool has_key(size_t i,int32_t user) {
    const auto at=room().game.controlling_lock(i);
    if(!at) return true;
    const auto lock=room().game.lock_at(*at);
    return lock && (lock->owner==user || std::find(lock->access.begin(),lock->access.end(),user)!=lock->access.end());
}
inline bool sight_blocked(size_t i,int32_t user) {
    const auto& g=room().game;
    const auto id=g.foreground[i];
    if(id==0xeb0 || id==8) return true;
    const int c=id<g.item_collision.size()?g.item_collision[id]:0;
    if(!c || c==5 || (c==4 && (tile_flags(i)&0x40))) return false;   // IsCollidable @0078fae0
    return !has_key(i,user);
}
inline bool line_of_sight(const Session& s,int tx,int ty) {
    const auto from=side::tile_of(s);
    const int px=int(from%100), py=int(from/100), dx=tx-px, dy=ty-py, steps=(std::abs(dx)+std::abs(dy))*2;
    static constexpr float starts[4][2]={{.25f,.25f},{.75f,.25f},{.75f,.25f},{.25f,.75f}}; // the second ray runs twice
    int last_x=-1,last_y=0;
    for(const auto& start:starts) {
        float x=float(px)+start[0], y=float(py)+start[1];
        for(int i=0;i<steps;++i,x+=float(dx)/float(steps),y+=float(dy)/float(steps)) {
            const int cx=int(x), cy=int(y);
            if((cx==last_x && cy==last_y) || (cx==tx && cy==ty)) continue;
            last_x=cx; last_y=cy;
            if(cx<0 || cy<0 || cx>=100 || cy>=60) continue;
            if(sight_blocked(size_t(cy*100+cx),int32_t(s.user_id()))) return false;
        }
    }
    return true;
}
// A tile request (x>=0) or a pickup (x<0) that ends here.
inline bool blocked(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(x<0) { // HandleObjectActivateRequest 0059a795: IsBanWanded @00518d90
        if(item || (!playmod_manager::has(s,31) && !playmod_api::active(side::key_of(s),playmod_api::ban,side::now_ms()))) return false;
        say(peer,"Banned people can't pick up items.");
        return true;
    }
    if(item>65535 || x>=100 || y<0 || y>=60 || s.respawn_at || !within_reach(s,x,y) || moderation::is_smod(s)) return false;
    const auto tile=size_t(y*100+x);
    if(!sight_restricted(uint16_t(item)) && !(item==32 && sight_restricted(room().game.foreground[tile]))) return false;
    if(line_of_sight(s,x,y)) return false;
    side::bubble(peer,s.id,"Something is blocking the way, get closer.");
    side::positioned(s,"audio/punch_locked.wav");
    send_bytes(peer,room().game.lock_update(tile)); // undo the client's prediction
    send_bytes(peer,wire::update(9,s.inventory.serialize()));
    return true;
}
// AutoHoliday_NoClangWhenPunched @008e4ea0: the carnival's targets stay quiet.
inline bool quiet_punch(size_t tile) { const auto id=room().game.foreground[tile]; return id==0x774 || id==0x76c; }

// ---- effects of worn items, once a second: PlayMod::Update @007eeea0 ----
inline void unwear(ENetPeer* peer,Session& s,uint16_t item) {
    const auto before=character_state::active(s);
    for(auto& id:s.clothing) if(id==item) id=0;
    item_effects::announce(peer,before,character_state::active(s));
    side::each_player([&](ENetPeer* p,Session&) { social::appearance(p,s); });
}
inline void burn_torch(ENetPeer* peer,Session& s,bool out) { // OnUpdateTorch @007ebc20
    const bool wet=(tile_flags(side::tile_of(s))&gameplay::World::water)!=0;
    if(!out && !wet) return;
    const std::string text=wet?"The water put out my torch":"My torch went out";
    s.inventory.remove(hand_torch,1);
    const unsigned left=s.inventory.quantity(hand_torch);
    if(wet || !left) unwear(peer,s,hand_torch);
    side::send_inventory(peer,s);
    side::bubble(peer,s.id,"`4"+text+(left?", but I have "+std::to_string(left)+" more!``":std::string("!``")));
}
inline std::map<uint32_t,size_t> gem_tile;      // GameClient +0x10
inline std::map<uint32_t,uint64_t> next_heart;  // PlayMod +4
inline void drop_own_gem(ENetPeer* peer,Session& s) { // SpawnGemFromMe @00538180
    const auto tile=side::tile_of(s);
    const auto fg=room().game.foreground[tile];
    if(!s.mock_gems || world_balance::set_of(travel::world()) || fg==1422 || fg==2488) return; // IsDisplayBox
    if(const auto t=gem_tile.find(s.id); t!=gem_tile.end() && t->second==tile) return;
    gem_tile[s.id]=tile;
    gameplay::Result r; room().game.spawn_gems(r,int(tile%100),int(tile/100),1);
    for(const auto& p:r.packets) side::world_packet(p);
    room().dirty=true;
    --s.mock_gems;
    send_gems(peer,s);
}
inline void valentine(Session& s,uint64_t now) { // OnUpdateValentine @007eec20
    const auto partner=consumables::valentine_of.find(s.id);
    if(partner==consumables::valentine_of.end() || now<next_heart[s.id] || npcs::untouchable(s)) return;
    for(const auto& [p,o]:room().players) if(o->id==partner->second && !npcs::untouchable(*o)) {
        next_heart[s.id]=now+2000;
        side::world_effect(0xd,{s.x+16,s.y+16},float(o->id));
        return;
    }
}
inline std::map<uint32_t,uint64_t> next_look;   // GameClient +0x490: every 10 s
inline void second(ENetPeer* peer,Session& s,uint64_t now) {
    if(s.respawn_at) return;
    if(side::wears(s,hand_torch)) burn_torch(peer,s,side::random(100)==0);
    if(playmod_manager::has(s,1) || (playmod_manager::has(s,109) && seasonal::is(seasonal::pineapple))) drop_own_gem(peer,s);
    if(playmod_manager::has(s,19)) valentine(s,now);
    auto& look=next_look[s.id];
    if(now<look) return;
    if(look && ratings::worlds_info[travel::world()].category) tips::show(peer,s,tips::worlds_rated);
    look=now+10000;
}

inline uint64_t tile_reset_ms(const gameplay::World& g,uint16_t id) { return id<g.item_reset_seconds.size()?uint64_t(g.item_reset_seconds[id])*1000:0; }

// ---- Toxic Waste Barrel: HandleTileChangeRequest 005b28f9, ScatterBlocksFromTile @0059f8a0 ----
inline void scatter(size_t from,uint16_t item,int count,int tiles) {
    auto& g=room().game;
    const auto c=side::centre(from);
    for(int i=0;i<count;++i) for(int tries=0;tries<20;++tries) {
        const float reach=npcs::spread(32,float(tiles*32)), angle=npcs::spread(0,6.28319f);
        size_t spot=SIZE_MAX;
        for(float d=16;;d+=16) {
            const float x=c.x+std::cos(angle)*d, y=c.y+std::sin(angle)*d;
            if(x<0 || y<0 || x>=3200 || y>=1920) break;
            const auto tile=size_t(int(y/32)*100+int(x/32));
            const auto id=g.foreground[tile];
            const int solid=id<g.item_collision.size()?g.item_collision[id]:0;
            if(solid && solid!=2 && solid!=5) break;
            if(!id && tile!=from) spot=tile;
            if(d>=reach) break;
        }
        if(spot==SIZE_MAX) continue;
        side::set_tile(spot,item);
        side::publish(spot);
        side::world_effect(1,side::centre(spot),4);
        break;
    }
}

// ---- drops that depend on the player: GameWorld::SpawnObjectFromDestroyedTile @0059d7e0 ----
inline bool lucky() { // LuckyEffectTriggered @008ae0a0
    const auto* s=item_effects::actor;
    return (s && playmod_manager::has(*s,25) && side::random(10)==0) || (seasonal::is(4) && side::random(15)==0); // Lucky!, Apology Day
}
inline void extra_drops(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t broken,bool ordinary) {
    const auto* s=item_effects::actor;
    const float cx=float(x*32+16), cy=float(y*32+16);
    if(s && s->clothing[6]==cosmic_cape && side::random(1000)==0) g.spawn_scattered(r,x,y,comet_dust,1);
    if(!ordinary || (g.flags_of(broken)&gameplay::World::permanent)) return;
    if(broken==demon_crystal) {
        const auto tile=size_t(y*100+x);
        const auto death=g.crystal_deaths.find(tile);
        const auto reset=tile_reset_ms(g,broken);
        if(death!=g.crystal_deaths.end() && s && side::wears(*s,celestial_lance) && side::now_ms()<=death->second+500+reset) {
            g.spawn_scattered(r,x,y,celestial_halo,1);
            r.packets.push_back(consumable_effects::effect_packet(0x61,cx,cy,float(demon_crystal),0));
            r.packets.push_back(consumable_effects::effect_packet(0x6c,cx,cy,0,0));
        }
        if(death!=g.crystal_deaths.end()) g.crystal_deaths.erase(death);
    }
    if(const auto lock=g.world_lock(); lock && g.foreground[*lock]==emerald_lock && side::random(20)==0) {
        g.spawn_gems(r,x,y,1);
        r.packets.push_back(consumable_effects::effect_packet(0x7c,cx,cy,0,0,200));
    }
}
inline const bool drops_hooked=[] { gameplay::World::lucky_hook=lucky; gameplay::World::smash_extra=extra_drops; return true; }();

// ---- hourly work: GameWorld::OnHourlyMaint @00588e30 ----
// A world under the undead weather (31) gets another infection, event 10.
inline void infect_world() {
    if(growch::active_weather(room().game)==0x1f && !room().players.empty()) side::spawn_event(travel::world(),10);
}
inline void hourly() { // everything at once, for /hourly
    gameplay::Result r; room().game.hourly_maintenance(r,side::now_ms());
    for(const auto& p:r.packets) side::world_packet(p);
    if(seasonal::is(seasonal::stpatricks) && !moderation::world_bit(travel::world(),"noevents")) seasonal::shard();
    infect_world();
}
inline std::map<std::string,uint64_t> next_hour;
inline void tick(uint64_t now) { // once a second
    std::vector<std::string> due;
    for(const auto& [name,r]:worlds.rooms) if(!r.players.empty()) {
        auto& at=next_hour[name];
        if(at && now>=at) due.push_back(name);
        if(!at || now>=at) at=now+3600000;
    }
    // gameplay::World::tick and seasonal::tick run the other hourly work.
    for(const auto& name:due) side::in_room(name,infect_world);
    for(size_t i=0;i<renders.size();) {
        if(now<renders[i].ready) { ++i; continue; }
        for(const auto& o:side::online()) if(o.s->user_id()==renders[i].user) render_done(o.peer,false);
        renders.erase(renders.begin()+std::ptrdiff_t(i));
    }
}

// ---- commands: ProcessSlashCommand @00558c30 and ProcessMODCommands @0053fa20 ----
inline int world_love() { // ScanForCarePutIntoIt @00589ad0
    int sum=0;
    const auto& g=room().game;
    for(const auto* layer:{&g.foreground,&g.background})
        for(auto id:*layer) { const int r=int(g.rarity_of(id)); if(id && r>1) sum+=std::min(r,100); }
    return sum;
}
inline int defossil() { // DeFossil @0058bce0
    int n=0;
    auto& g=room().game;
    for(size_t i=0;i<g.foreground.size();++i) if(const auto rock=gameplay::World::rock_of(g.foreground[i])) {
        g.foreground[i]=rock; g.damage.erase(i); side::publish(i); ++n;
    }
    return n;
}
inline std::string trap_ghosts(Session& s) { // 0053ff10: jars under about half of the ghosts
    const int before=npcs::ghosts(npcs::here());
    std::vector<size_t> spots;
    int skip=1, left=before/2-1;
    for(const auto& n:npcs::here().npcs) {
        if(!npcs::is_ghost(n.type)) continue;
        if(skip) { --skip; continue; }
        if(left--<=0) break;
        const int x=int(n.at.x/32), y=int(n.at.y/32)+1;
        if(x>=0 && x<100 && y>=0 && y<60) spots.push_back(size_t(y*100+x));
    }
    for(auto tile:spots) npcs::add(npcs::jar,side::centre(tile),{},0,int(s.id));
    return "Randomly killed some ghosts, maybe.  Started with "+std::to_string(before)+" ghosts, now there are "+std::to_string(npcs::ghosts(npcs::here()));
}
inline bool command(ENetPeer* peer,Session& s,const std::string& text) {
    std::istringstream in(text);
    std::string cmd,arg; in>>cmd>>arg;
    cmd=side::lower(cmd);
    if(cmd=="/friends") { dialogs::show(peer,dialogs::friends_script(s,false)); return true; }   // 0055fbc8
    if(cmd=="/news") { features::news(peer); return true; }
    if(cmd=="/newuser") { tips::new_user(peer); return true; }                                   // 0055be6a
    if(cmd=="/beta") { say(peer,"Beta is not available to anyone right now."); return true; }
    if(cmd=="/renderworld") {
        if(owns_world(s) || moderation::is_mod(s)) render_warn(peer);
        else say(peer,"`4Unknown command.``  Enter `$/?`` for a list of valid commands.");
        return true;
    }
    if(!moderation::is_mod(s)) return false;
    if(cmd=="/hourly") { hourly(); say(peer,"hourly maint forced"); return true; }                // 0053fd96
    if(cmd=="/saveworld") {                                                                      // 0053fe93
        autosave::save_world(autosave::pacer,worlds,travel::world());
        player_store::save(worlds.root,s);
        say(peer,"Ok, saved you and the world.");
        return true;
    }
    if(cmd=="/reloadworld") {                                                                    // 0053fe0b
        say(peer,"Ok, world marked for deletion so it will be reloaded when you come back.");
        const auto world=travel::world();
        const auto everyone=room().players;
        for(const auto& [p,o]:everyone) if(p->state==ENET_PEER_STATE_CONNECTED) world_menu(p,*o);
        worlds.rooms.at(world).empty_since=1; // main.cpp saves and unloads it on its next pass
        return true;
    }
    if(cmd=="/killsomeghosts") { say(peer,trap_ghosts(s)); return true; }
    if(cmd=="/phoenixcrown") {                                                                   // 0054068a
        if(!side::digits(arg,6)) { say(peer,"Usage: /phoenixcrown <X> to set Phoenix Crown count to X."); return true; }
        consumable_items::phoenix_given[4820]=unsigned(std::stoul(arg));
        say(peer,"Set Phoenix Pacifier count to "+arg);
        return true;
    }
    if(cmd=="/checklove") { say(peer,"This world is loved "+std::to_string(world_love())); return true; } // 00542f08
    if(cmd=="/defossil") { defossil(); room().dirty=true; return true; }                         // 005457c8
    return false;
}

// ---- hooks ----
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const Fields& f) {
    const auto button=field(f,"buttonClicked");
    if(which=="render_reply") { if(button.empty() || button=="OK") render_reply(peer,s); return true; }
    if(which=="sharing_reply") return true;
    if(which=="generic" && button=="checkpunch") { tips::show(peer,s,tips::punch,100); return true; } // HandleGenericButtonItem @006183f0
    if(which=="popup" && button=="battleoff") {                                                       // 0062e43c
        if(game_battle::running() && (world_access(s) || moderation::is_mod(s))) {
            side::world_say(s.name+" cancelled the game!");
            game_battle::end(game_battle::battle());
        }
        return true;
    }
    return false;
}
inline void on_leave(Session& s) { gem_tile.erase(s.id); next_heart.erase(s.id); next_look.erase(s.id); next_note.erase(s.id); }
inline void after_edit(ENetPeer* peer,Session& s,const gameplay::Result& r) {
    tips::after_edit(peer,s,r);
    if(r.event.rfind("PLACE world lock",0)==0) legendary::name_state(s); // OnTryingToUseALockOnSomething 005aecb1
    if(r.broken==waste_barrel && r.broken_index>=0) {
        scatter(size_t(r.broken_index),toxic_waste,6,5);
        side::world_sfx("audio/explode.wav");
    }
}
inline const late::Register names({{3578,"Hand Torch"},{1424,"World Key"},{776,"Toxic Waste Barrel"},{778,"Toxic Waste"},{1714,"Tambourine"},
    {1710,"Keytar"},{1712,"Bass Guitar"},{4644,"Saxamaphone"},{4802,"Royal Lock"},{2302,"Crime In Progress"},{1422,"Display Box"},
    {3144,"Cosmic Cape"},{2034,"Comet Dust"},{5274,"Demon Crystal"},{5276,"Celestial Lance"},{5278,"Celestial Halo"},{2408,"Emerald Lock"}});

inline void self_test() {
    using side::expect;
    side::TestWorld t("LASTTEST",{{242,3},{4802,3},{100,17}});
    Session s,other;
    auto* p=t.add(s,81,"Lee",20,20);
    auto* q=t.add(other,82,"Kim",40,20);
    auto& g=room().game;
    g.set_lock(3000,4802,int32_t(s.user_id()));
    // wrench menu and lock dialog
    expect(music_key(200)=='G' && music_key(300)=='F' && music_key(900)=='G' && music_key(0)=='B',"music keys");
    expect(self_lines(s).find("`oCurrent world: `wLASTTEST`` (`w20``, `w20``) (`w2`` people)")!=std::string::npos,"world line");
    expect(self_buttons(s).empty(),"no game to end");
    const auto script=lock_access::owner_dialog(3000,*g.lock_at(3000),s);
    expect(script.find("add_button|changecat|")!=std::string::npos && script.find("add_button|getKey|")!=std::string::npos
        && script.find("Ye Royal Options")!=std::string::npos,"World Lock dialog");
    expect(lock_button(p,s,"changecat") && t.sent("end_dialog|worldcategory|"),"category dialog");
    lock_button(p,s,"getKey");
    expect(s.inventory.quantity(world_key)==1 && t.sent("You got a `#World Key``!"),"World Key");
    // renders
    t.out.clear(); command(q,other,"/renderworld"); expect(t.sent("Unknown command"),"only the owner renders");
    t.out.clear(); command(p,s,"/renderworld"); expect(t.sent("end_dialog|render_reply|"),"render warning");
    renders.clear(); rendered[t.name]=side::wall_day();
    t.out.clear(); handle_text(p,s,"render_reply",{}); expect(renders.empty() && t.sent("Try again tomorrow"),"one render a day");
    // line of sight
    g.item_collision[100]=1;
    expect(line_of_sight(other,45,20),"free view");
    g.foreground[20*100+43]=100;
    expect(!line_of_sight(other,45,20) && line_of_sight(s,25,20),"wall in the way");
    t.out.clear(); expect(blocked(q,other,242,45,20) && t.sent("Something is blocking the way"),"no lock behind a wall");
    // instruments and torch
    s.clothing[5]=1714; t.out.clear(); play_music(p,s,22,20); expect(t.sent("OnParticleEffect"),"tambourine note");
    s.clothing[5]=hand_torch; s.inventory.add(hand_torch,2); t.out.clear(); burn_torch(p,s,true);
    expect(s.inventory.quantity(hand_torch)==1 && t.sent("but I have 1 more!"),"torch replaced");
    g.fixture_tiles[side::tile_of(s)].flags|=gameplay::World::water; burn_torch(p,s,false);
    expect(!s.clothing[5] && t.sent("The water put out my torch!"),"water puts the torch out");
    // Cheerful Giver
    s.mock_gems=5; const auto drops=g.drops.size(); drop_own_gem(p,s); drop_own_gem(p,s);
    expect(s.mock_gems==4 && g.drops.size()==drops+1,"one gem per tile");
    // barrel, fossils
    scatter(30*100+70,toxic_waste,6,5);
    expect(std::count(g.foreground.begin(),g.foreground.end(),toxic_waste)>0,"waste scattered");
    g.foreground[10]=3918; expect(defossil()==1 && g.foreground[10]==10,"fossil rock restored");
    // names and luck
    expect(legendary::shown_name(s)=="`2Lee``" && legendary::shown_name(other)=="`wKim``","owner name colour");
    { gameplay::Result r; gameplay::World::lucky_hook=[]{ return true; }; g.drops.clear(); g.smash_rewards(r,60,10,242);
      gameplay::World::lucky_hook=lucky; expect(!g.drops.empty(),"luck always drops the block"); }
    // Demon Crystal: broken with the lance right after a death on it
    { gameplay::Result r; g.crystal_deaths[1070]=side::now_ms(); s.clothing[5]=celestial_lance;
      const item_effects::Acting acting(s); extra_drops(g,r,70,10,demon_crystal,true); s.clothing[5]=0;
      expect(std::any_of(g.drops.begin(),g.drops.end(),[](const auto& d){ return d.second.item==celestial_halo; }) && g.crystal_deaths.empty(),"Celestial Halo"); }
    // Paddy O'Malice moves
    for(int x=0;x<100;++x) g.foreground[size_t(50*100+x)]=100;
    seasonal::spawn_paddy(); seasonal::spawn_paddy();
    int paddies=0; for(size_t i=0;i<g.foreground.size();++i) paddies+=superhero::villain_at(i)==seasonal::paddy;
    expect(paddies==1,"a single Paddy O'Malice");
    bool held=false;
    moderation::settings[side::key_of(other)]=moderation::mod_bit;
    expect(mod_message(s,other,held).find("ONLY ONCE")!=std::string::npos && !held,"first message to a mod");
    expect(mod_message(s,other,held).find("was not sent")!=std::string::npos && held,"mod message cooldown");
    moderation::settings.erase(side::key_of(other));
    expect(travel::valid("BLARNEY3_12") && travel::valid("GEIGERHILLS_4") && !travel::valid("HELLO_4") && !travel::valid("BLARNEY9_1"),"balance world names");
    on_leave(s); on_leave(other); mod_message_at.erase(s.id); rendered.erase(t.name); next_hour.erase(t.name); ratings::worlds_info.erase(t.name);
}
} // namespace last
