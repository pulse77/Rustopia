// SPDX-License-Identifier: MIT
#pragma once
// The rest of GameClient::ProcessSMODCommands @005509f0 and the super moderator
// commands of OnInput, read from the old binary's assembly (Ghidra could not
// decompile the function). Replies are the binary's own texts, typos included.
// Left out on purpose: the address and device lookups, /master, /wtail,
// /lagthefuckout, /setintvar and /setstringvar, which manage the old server
// farm. /modbackpack is parsed there and does nothing.
namespace smod {
using V=wire::Variant;
using Args=std::vector<std::string>;
constexpr size_t tiles=6000;

inline bool number(const Args& args,size_t i,long long& out) { return i<args.size() && dialogs::integer(args[i],out); }
inline long long number(const Args& args,size_t i) { long long n=0; number(args,i,n); return n; } // strtol: 0 when unreadable
inline size_t item_count() { return worlds.base.item_actions.size(); }
inline std::string rest(const Args& args,size_t from) {
    std::string out;
    for(size_t i=from;i<args.size();++i) out+=(i>from?" ":"")+args[i];
    return out;
}
// An id or a full name; otherwise 0, with up to 20 near matches.
inline uint16_t find_item(const std::string& text,std::string& matches) {
    if(side::digits(text,5)) { const auto id=std::stoul(text); return id && id<item_count()?uint16_t(id):uint16_t(0); }
    const auto wanted=side::lower(text);
    unsigned found=0;
    for(size_t id=1;id<item_count();++id) {
        const auto name=side::lower(side::item_name(uint16_t(id)));
        if(name==wanted) return uint16_t(id);
        if(!wanted.empty() && name.find(wanted)!=std::string::npos && found++<20)
            matches+=(matches.empty()?"":", ")+side::item_name(uint16_t(id));
    }
    return 0;
}
// ModItemNetworked(id, n): as many as still fit.
inline void fill(Session& s,uint16_t id,unsigned n=200) {
    if(id>=item_count()) return;
    const auto have=s.inventory.quantity(id), most=std::min(200u,worlds.base.max_stack(id));
    if(have<most) s.inventory.add(id,std::min(n,most-have));
}
inline void fill_all(ENetPeer* peer,Session& s,std::initializer_list<uint16_t> ids) {
    for(auto id:ids) fill(s,id);
    side::send_inventory(peer,s);
}

// ---- GiveCheatItems @00515d20 ----
constexpr unsigned cheat_slots=246;
enum class Kind { consumables, blocks, seeds };
inline void cheat_items(ENetPeer* peer,Session& s,size_t start,Kind kind) {
    s.inventory.slots=std::max(s.inventory.slots,cheat_slots);
    const auto& base=worlds.base;
    for(size_t i=start;i<item_count();++i) {
        const auto id=uint16_t(i); const auto action=base.item_actions[i];
        if(!id || id==18 || id==32) continue;
        if(s.inventory.items.size()+2+(s.inventory.dirt?1:0)>=s.inventory.slots) break;
        if(kind==Kind::consumables) { if(action==8) fill(s,id); continue; }
        if((kind==Kind::seeds)!=(action==19) || action==40) continue;
        const auto name=side::item_name(id);
        if(name.rfind("null_item",0)==0) continue;
        if(kind==Kind::seeds && (i<1 || i==0xcc || i==0x968 || i==0xeb0 || i==0x704)) continue;
        const bool single=action==20 || (i<base.item_max.size() && !base.item_max[i]);
        if(single && s.inventory.quantity(id)) continue;
        fill(s,id,unsigned(single?side::random_range(1,4):side::random_range(25,56)));
    }
    side::send_inventory(peer,s);
}
struct Cheat { const char* command; size_t start; Kind kind; const char* reply; };
inline constexpr Cheat cheats[]={
    {"/cheatconsum",0,Kind::consumables,">> Cheat activated, giving you 200 of every consumable."},
    {"/cheatcards",0x8f4,Kind::blocks,">> Cheat activated, giving you all superpower cards and some other crap."},
    {"/cheat",1,Kind::blocks,">> Cheat activated, gave you all blocks."},
    {"/cheat2",1,Kind::seeds,">> Cheat activated, gave you all seeds."},
    {"/cheat3",480,Kind::blocks,">> Cheat activated, gave you items past 480."},
    {"/cheat4",800,Kind::blocks,">> Cheat activated, gave you items past 800."},
    {"/cheat5",1150,Kind::blocks,">> Cheat activated, gave you items past 1150."},
    {"/cheat6",1500,Kind::blocks,">> Cheat activated, gave you items past 1500."},
    {"/cheat7",1800,Kind::blocks,">> Cheat activated, gave you items past 1800."},
    {"/cheat8",2100,Kind::blocks,">> Cheat activated, gave you items past 2100."},
    {"/cheat9",2400,Kind::blocks,">> Cheat activated, gave you items past 2400."},
    {"/cheat10",2700,Kind::blocks,">> Cheat activated, gave you items past 2700."},
    {"/cheat11",3000,Kind::blocks,">> Cheat activated, gave you items past 3000."},
    {"/cheat12",3300,Kind::blocks,">> Cheat activated, gave you items past 3300."},
    {"/cheat13",3600,Kind::blocks,">> Cheat activated, gave you items past 3600."},
    {"/cheat14",3918,Kind::blocks,">> Cheat activated, gave you items past 3918 (Paleo)."},
    {"/cheat15",4200,Kind::blocks,">> Cheat activated, gave you items past 4200"},
    {"/cheat16",4400,Kind::blocks,">> Cheat activated, gave you items past 4400"},
    {"/cheat17",4600,Kind::blocks,">> Cheat activated, gave you items past 4600"},
    {"/cheat18",4828,Kind::blocks,">> Cheat activated, gave you items past 4828"},
    {"/cheat19",5258,Kind::blocks,">> Cheat activated, gave you items past 5258"},
};

// ---- Terraform @0059ea20, TerraformTile @0059e760 ----
enum Mode { add=0, add_object=1, replace=2, clear=3, clear_object=4 };
// Contents this server keeps beside the tile go with its extra.
inline void forget_contents(size_t index) {
    const auto world=travel::world(); const auto i=unsigned(index);
    const auto drop=[&](auto& map,auto key) { if(const auto w=map.find(world); w!=map.end()) w->second.erase(key); };
    drop(containers::boxes,i); drop(dialogs::door_passwords,i); drop(dialogs::race_options,i);
    drop(challenge_timer::timers,i); drop(machines::store,i); drop(crystals::clusters,index);
}
// [S] Only items that belong in a world: the old server wrote any id.
inline bool placeable(uint16_t id) {
    if(!id || id>=item_count()) return false;
    switch(worlds.base.item_actions[id]) {
        case 0: case 1: case 3: case 8: case 13: case 15: case 20: case 37: case 44: case 64: case 107: return false;
    }
    return true;
}
inline void place(size_t i,uint16_t id) {
    auto& g=room().game; const auto now=gameplay::World::clock_ms();
    forget_contents(i);
    consumable_items::set_tile(i,id);
    if(!id) return;
    const auto action=side::item_action(id);
    if(action==19) { g.trees[i]=g.new_tree(id,now); return; }
    if(const auto p=g.provider_items.find(id); p!=g.provider_items.end()) { g.provider_tiles[i]={now,0,p->second->minutes*60}; return; }
    switch(action) { // the tiles modern_special.hpp writes
        case 2: case 10: case 26: case 33: case 34: case 36: case 46: case 47: case 49: case 55: case 59: case 61: case 62: case 83: case 93: case 116:
        room().specials[unsigned(i)]={"","","",0,0,false};
        social::write_special(unsigned(i));
        return;
    }
    const auto start=g.initial_extra(action,i);
    if(!start) return;
    const auto extra=*start;
    auto& tile=g.fixture_tiles[i]; tile.extra=extra; tile.flags|=1;
    if(gameplay::World::timed_layout(extra)) g.timed[i]={now,0};
}
inline bool edit_tile(size_t i,Mode mode,uint16_t item,std::optional<int32_t> user,gameplay::Result& r) {
    auto& g=room().game;
    const float left=float(i%100*32), top=float(i/100*32);
    for(const auto& [peer,p]:room().players) // GetPlayerRectWorld: 20 by 30
        if(p->x<left+32 && p->x+20>left && p->y<top+32 && p->y+30>top) return false;
    const auto action=side::item_action(g.foreground[i]);
    if(action==13 || action==15 || action==3) return false;
    if(user && !g.can_edit(i,*user)) return false;
    if(mode==add_object) {
        if(g.foreground[i]) return false;
        for(int tries=200;!item && tries;--tries) if(const int id=side::random_range(2,int(item_count())); quests::valid_item(quests::catalog(),id)) item=uint16_t(id);
        if(item) g.spawn_scattered(r,int(i%100),int(i/100),item,1);
        return false;
    }
    if(mode==clear) { place(i,0); g.background[i]=0; return true; }
    if(gameplay::World::background_action(side::item_action(item))) {
        if(mode==add && g.background[i]) return false;
        g.background[i]=item; return true;
    }
    if(mode==add && g.foreground[i]) return false;
    place(i,item);
    return true;
}
// `safe` (/edit) leaves tiles alone that nobody but their owner may edit.
inline void terraform(const Session& s,Mode mode,int radius,uint16_t item,bool safe) {
    auto& g=room().game; gameplay::Result r;
    const float cx=s.x+10, cy=s.y+15;
    const int tx=int(cx/32), ty=int(cy/32);
    const int x0=std::max(0,tx-radius), x1=std::min(99,tx+radius), y0=std::max(0,ty-radius), y1=std::min(59,ty+radius);
    if(mode==clear_object) {
        for(auto it=g.drops.begin();it!=g.drops.end();) {
            const auto& d=it->second;
            if(d.x+16<float(x0*32) || d.x>float(x1*32) || d.y+16<float(y0*32) || d.y>float(y1*32)) { ++it; continue; }
            r.packets.push_back(side::object_removal(it->first)); it=g.drops.erase(it);
        }
    } else {
        const std::optional<int32_t> nobody=safe?std::optional<int32_t>(-2):std::nullopt;
        for(int y=y0;y<=y1;++y) for(int x=x0;x<=x1;++x) {
            if(std::hypot(cx-float(x*32+16),cy-float(y*32+16))/32>float(radius)) continue;
            const auto i=size_t(y*100+x);
            if(edit_tile(i,mode,item,nobody,r)) r.packets.push_back(g.lock_update(i));
        }
    }
    room().dirty=true;
    for(const auto& p:r.packets) side::world_packet(p);
}
inline void edit(ENetPeer* peer,const Session& s,const Args& args,bool safe) {
    static const std::map<std::string,Mode> modes={{"add",add},{"addobject",add_object},{"replace",replace},{"clear",clear},{"clearobject",clear_object}};
    if(args.empty()) {
        say(peer,"Edit usage: `w/edit add 3 lava``, or `w/edit replace 3 dirt`` or `w/edit addobject 3 <optional objectname>`` or `w/edit clear 5`` (or `5clearobject`` for floating stuff).  Use /unsafeedit to work on locked areas too.");
        return;
    }
    const auto mode=modes.find(side::lower(args[0]));
    if(mode==modes.end()) { say(peer,"Unknown mode.  Use add, addobject, clear or clearobject."); return; }
    uint16_t item=0;
    if(const auto name=rest(args,2); !name.empty()) {
        std::string matches;
        item=find_item(name,matches);
        if(!item) { say(peer,"Can't locate item "+name+" in item database!  Valid names: "+matches); return; }
    } else if(mode->second==add || mode->second==replace) item=4; // TerraformTile's default record
    if((mode->second==add || mode->second==replace) && !placeable(item)) { say(peer,side::item_name(item)+" can't be part of a world."); return; }
    say(peer,"Terraforming world...");
    terraform(s,mode->second,int(std::clamp(number(args,1),0ll,100ll)),item,safe);
}

// ---- time ----
inline void age_world(uint32_t seconds) { // World::ArtificallyAge @0073cff0, Tile @0078f6a0
    auto& g=room().game; const auto now=gameplay::World::clock_ms();
    const auto later=[&](uint32_t n) { return uint32_t(std::min<uint64_t>(UINT32_MAX,uint64_t(n)+seconds)); };
    for(auto& [i,t]:g.trees) t.initial_age=later(t.initial_age);
    for(auto& [i,p]:g.provider_tiles) p.initial_age=later(p.initial_age);
    std::vector<size_t> counting;
    for(const auto& [i,t]:g.timed) counting.push_back(i);
    for(auto i:counting) {
        const auto tile=g.fixture_tiles.find(i);
        const auto layout=tile==g.fixture_tiles.end()?std::nullopt:gameplay::World::timed_layout(tile->second.extra);
        if(!layout) continue;
        const auto value=g.timed_value(i,now);
        g.set_timed(i,layout->second?(value>seconds?value-seconds:0):later(value),now);
    }
    for(auto& [at,since]:growch::cut) if(at.first==travel::world()) since-=std::min<uint64_t>(since,uint64_t(seconds)*1000);
    room().dirty=true;
}
inline void age_player(Session& s,uint32_t seconds) { // PlayModManager::ModSecondsAge
    const auto ms=uint64_t(seconds)*1000;
    for(auto& slot:s.progress.mods) if(slot.mod && slot.duration) {
        const auto back=std::min(slot.start_ms,ms);
        slot.start_ms-=back;
        const auto left=uint32_t((ms-back+999)/1000); // the clock starts with the machine
        slot.duration=slot.duration>left?slot.duration-left:1;
    }
}
// ForceAllClientsToReconnect: everybody loads the world again.
inline std::vector<std::pair<ENetPeer*,Session*>> empty_world() {
    std::vector<std::pair<ENetPeer*,Session*>> everyone;
    side::each_player([&](ENetPeer* p,Session& o) { everyone.emplace_back(p,&o); });
    for(const auto& entry:everyone) leave_players(entry.first);
    return everyone;
}
inline void refill_world(const std::vector<std::pair<ENetPeer*,Session*>>& everyone,const std::string& world) {
    for(const auto& [p,o]:everyone) transfer(p,*o,world,"");
}

// ---- world files: ExportWorld @00585450, ImportWorld ----
inline bool file_name(const std::string& name) {
    return !name.empty() && name.size()<=32 && std::all_of(name.begin(),name.end(),[](unsigned char c) { return std::isalnum(c) || c=='_' || c=='-'; });
}
inline std::filesystem::path map_file(const std::string& name) { return worlds.root/(name+".map"); }
inline bool export_world(const std::string& name) {
    if(!file_name(name)) return false;
    try {
        room().game.commit_timed(gameplay::World::clock_ms());
        world_store::save(map_file(name),room().game,room().specials,travel::world());
        return true;
    } catch(const std::exception& e) { log(std::string("EXPORT failed: ")+e.what()); return false; }
}
inline bool import_world(const std::string& name) {
    if(!file_name(name) || !std::filesystem::exists(map_file(name))) return false;
    const auto world=travel::world();
    const auto everyone=empty_world();
    bool ok=false;
    try {
        auto& g=room().game;
        ok=world_store::load(map_file(name),g,room().specials,world);
        const auto now=gameplay::World::clock_ms();
        g.provider_tiles.clear(); g.restore_providers(now); g.restore_timed(now); g.timed_tiles.clear();
        g.current_weather=0;
        room().dirty=true; room().initialized=true;
    } catch(const std::exception& e) { log(std::string("IMPORT failed: ")+e.what()); ok=false; }
    refill_world(everyone,world);
    return ok;
}
inline void import(ENetPeer* peer,const std::string& name,bool holiday) {
    if(name.find('.')!=std::string::npos) { say(peer,"No, don't add the file extension, .map will be added automatically."); return; }
    const auto world=travel::world();
    if(!import_world(name)) { say(peer,"Error importing "+name+".  File doesn't exist maybe?"); return; }
    if(holiday) { moderation::world_bits[world].insert("norank"); moderation::world_bits[world].insert("noevents"); }
    say(peer,"Imported "+name+(holiday?" and set flags norank and noevents.":" (not using /holidayimport)"));
}

// ---- extra stats: AchievementManager::GetExtraStat, SetExtraStat ----
// The ones this server keeps in fields of their own are mapped to them.
inline uint32_t get_stat(const Session& s,unsigned id) {
    const auto& p=s.progress;
    if(id==0x8a) return p.daily_bits;
    if(id==0x86) return p.awesomeness;
    if(id>=0x87 && id<=0x89) return p.goals[id-0x87];
    if(id==0x82) return p.hair;
    return seasonal::get_stat(s,uint16_t(id));
}
inline void set_stat(Session& s,unsigned id,uint32_t value) {
    auto& p=s.progress;
    if(id==0x8a) p.daily_bits=value;
    else if(id==0x86) p.awesomeness=std::min(value,100u);
    else if(id>=0x87 && id<=0x89) p.goals[id-0x87]=life_goals::index_of(value)<life_goals::count?value:0;
    else if(id==0x82) p.hair=value;
    else seasonal::set_stat(s,uint16_t(id),value);
}

// ---- play mods ----
inline void drop_mods(ENetPeer* peer,Session& s,const std::function<bool(uint16_t)>& which) {
    playmod_manager::Change all;
    for(auto& slot:s.progress.mods) if(slot.mod && which(slot.mod)) playmod_manager::remove_slot(slot,all);
    all.removed.clear(); // ClearAll skips RemoveItemEffect, so no prizes
    playmod_manager::apply(peer,s,all);
}
inline bool pineapple_mod(uint16_t mod) { return playmod_manager::pineapple(mod) || (mod>=109 && mod<=111); }

// ---- Balloon Warz ----
inline int put_leader(const std::string& key,const std::string& name,int kills) {
    auto& board=faction_warz::leaders;
    faction_warz::refresh_leaders();
    board.erase(std::remove_if(board.begin(),board.end(),[&](const auto& l) { return l.key==key; }),board.end());
    board.push_back({key,name,kills});
    std::stable_sort(board.begin(),board.end(),[](const auto& a,const auto& b) { return a.kills>b.kills; });
    int rank=1;
    for(const auto& l:board) { if(l.key==key) break; ++rank; }
    if(board.size()>5) board.resize(5);
    return rank;
}
inline bool balloon_command(ENetPeer* peer,Session& s,const std::string& cmd,const Args& args) {
    using namespace faction_warz;
    if(cmd=="/changefaction") {
        if(!faction_warz::running()) { say(peer,"Failture , Cannot change faction as the assign node is null"); return true; }
        const int f=int(std::clamp(number(args,0),0ll,3ll));
        score(s).faction=f; broadcast(s);
        say(peer,"Success , changed the faction to "+team(f));
        return true;
    }
    if(cmd=="/checkbwmdroprate") {
        const auto table=balloonomatic::melt_table(60,faction(s));
        int hits=0;
        for(int i=0;i<10000;++i) hits+=balloonomatic::draw(table)==0x131c;
        std::ostringstream out; out<<" >> Drop Chance is "<<double(hits)/10000;
        say(peer,out.str());
        return true;
    }
    if(cmd=="/giveballooncontribprizes" || cmd=="/giveballooninterprizes") {
        const auto a=uint32_t(std::clamp(number(args,0),0ll,1000000ll)), b=uint32_t(std::clamp(number(args,1),0ll,1000000ll));
        if(b>a) { if(cmd=="/giveballooncontribprizes") balloonomatic::give_prizes(peer,s,a,b); else balloonomatic::give_balloons(peer,s,a,b); }
        say(peer," >> Done");
        return true;
    }
    if(cmd=="/givefactionpoints") {
        refresh_cycle();
        points[size_t(std::clamp(number(args,0),0ll,3ll))]+=number(args,1);
        say(peer," >> Points Given");
        return true;
    }
    if(cmd=="/setupballoonwars") {
        fill_all(peer,s,{4830,4834,4836,4838,4844,4846,4848,4850,4852,4854});
        say(peer,">> Setup complete");
        return true;
    }
    if(cmd=="/showfwphase") { say(peer," >> Current Phase is "+std::to_string(int(phase().status))); return true; }
    if(cmd=="/showfwlb") {
        refresh_cycle();
        say(peer," >> Red Team :"+std::to_string(points[1])+"\n >> Green Team :"+std::to_string(points[2])+"\n >> Blue Team :"+std::to_string(points[3]));
        return true;
    }
    if(cmd=="/givebwkills") {
        if(!faction_warz::running()) { say(peer," >> Cannot add kills , is the faction war running? "); return true; }
        if(const int n=int(std::clamp(number(args,0),0ll,100000ll)); n>0) {
            board_kills(s); auto& m=score(s); m.kills+=n-1; m.streak+=n-1;
            add_kill(s); broadcast(s);
        }
        say(peer," >> Kills added , Total kills are "+std::to_string(score(s).kills));
        return true;
    }
    if(cmd=="/resetbwstreak") {
        if(!faction_warz::running()) { say(peer," >> Cannot reset kills as the faction war not running? "); return true; }
        score(s).streak=0; broadcast(s);
        say(peer," >> Current kill streak is"+std::to_string(score(s).streak));
        return true;
    }
    if(cmd=="/givebwlbscore") {
        const auto id=uint32_t(std::clamp(number(args,0),0ll,999999999ll)); const int kills=int(number(args,1));
        std::string key="id:"+std::to_string(id), name="#"+std::to_string(id);
        for(const auto& o:side::online()) if(o.s->user_id()==id) { key=side::key_of(*o.s); name=o.s->name; }
        refresh_cycle();
        say(peer," >> Added to leaderboard , Your rank is "+std::to_string(put_leader(key,name,kills)));
        return true;
    }
    if(cmd=="/adddummybwlb") {
        if(!faction_warz::running()) { say(peer,"Cannot see leaderboard as factionwar is not running"); return true; }
        refresh_cycle();
        for(int id=100;id<105;++id) put_leader("id:"+std::to_string(id),"#"+std::to_string(id),id);
        say(peer," >> Setup complete");
        return true;
    }
    if(cmd=="/endbwlb") { close_board(); say(peer," >> Done"); return true; }
    if(cmd=="/showbwlb") {
        if(!faction_warz::running()) { say(peer,"Cannot see leaderboard as factionwar is not running"); return true; }
        refresh_cycle(); refresh_leaders();
        std::string out;
        for(const auto& l:leaders) out+=l.name+"|"+std::to_string(l.kills)+"\n";
        say(peer,out+" >> , Leaderboard Id is "+std::to_string(leaders_id));
        return true;
    }
    if(cmd=="/whatsmybwdata") {
        if(!faction_warz::running()) { say(peer,"Cannot see leaderboard as factionwar is not running"); return true; }
        board_kills(s); const auto& m=score(s); const auto user=std::to_string(s.user_id());
        say(peer,"ID:"+user+"\nKillCount:"+std::to_string(m.kills)+"\nKillStreak:"+std::to_string(m.streak)+"\nLBID:"+std::to_string(m.board_id)
            +"\nLBStartValue:"+std::to_string(m.board_start)+"\nPrizeCollected:"+std::to_string(int(m.claimed))+"\nUserID:"+user);
        return true;
    }
    return false;
}

// ---- quests ----
inline bool quest_command(ENetPeer* peer,Session& s,const std::string& cmd) {
    auto& q=s.progress.quests;
    if(cmd=="/legcheat") {
        legendary::burst(s,0x5a);
        if(const auto* step=legendary::current(q)) q.legendary_progress=uint32_t(std::min<int64_t>(step->amount,int64_t(q.legendary_progress)+100000));
        say(peer,"Legendary cheat, progress+100000");
    } else if(cmd=="/ringcheat") {
        legendary::burst(s,0x5a);
        if(legendary::ring_active(q)) q.ring_progress=uint32_t(std::min<int64_t>(legendary::ring_amount(q),int64_t(q.ring_progress)+19000));
        say(peer,"ring quest cheat, progress+19000");
    } else if(cmd=="/goalcheat") {
        legendary::burst(s,0x5a);
        for(auto& packed:s.progress.goals) {
            const auto i=life_goals::index_of(packed);
            if(i>=2 && i<life_goals::count) packed=life_goals::pack(i,unsigned(std::min<int64_t>(life_goals::goal(i).amount,int64_t(life_goals::progress_of(packed))+19000)));
        }
        say(peer,"life goal cheat, progress+19000");
    } else if(cmd=="/biweeklycheat") {
        for(unsigned slot=0;slot<3;++slot) if(const auto i=q.weekly[slot]&0x1fff)
            q.weekly[slot]=uint32_t(i)|uint32_t(std::min<int64_t>(int64_t(quests::weekly_goal(int(i),slot).amount),0x7ffff))<<13;
        say(peer,"biweekly quest cheat, progress + 9999999");
    } else return false;
    return true;
}

inline std::string pineapple_list() { // ListPineapplePrizes @005fb720
    std::map<uint16_t,std::array<int,4>> count;
    for(int luck=0;luck<4;++luck) for(int i=0;i<10000;++i) ++count[pineapples::draw(luck)][size_t(luck)];
    std::string out="10,000 pineapple pick trials =\n";
    for(const auto& prize:pineapples::prizes) if(const auto at=count.find(prize.item); at!=count.end()) {
        const auto share=[&](int luck) { char b[32]; std::snprintf(b,sizeof b,"%.2f",at->second[size_t(luck)]/100.); return std::string(b); };
        out+="> "+side::item_name(prize.item)+": "+share(0)+"%  -  x2="+share(1)+"%  -  x3="+share(2)+"%  -  x4="+share(3)+"%\n";
    }
    return out;
}
// WorldBalancer::BalancedWorldName and LocalBalance: the emptiest open copy.
inline std::string balanced(const std::string& name) {
    std::string best=name; size_t people=SIZE_MAX;
    for(const auto& [other,r]:worlds.rooms) {
        if(other.rfind("CARNIVAL",0)!=0 || !std::all_of(other.begin()+8,other.end(),[](unsigned char c) { return std::isdigit(c); })) continue;
        if(r.players.size()<people && r.players.size()<60) { best=other; people=r.players.size(); }
    }
    return best;
}
inline std::string ratings_info(const std::string& world) { // GetDebugInfoForWorld @007d6ad0
    const auto now=side::wall_seconds();
    const auto list=ratings::top(ratings::worlds_info[world].category,now);
    if(list.empty()) return "No ranked worlds.";
    for(size_t i=0;i<list.size();++i) if(list[i].first==world) {
        std::ostringstream out; out<<world<<" is ranked "<<i+1<<" with avg rating of "<<list[i].second<<". ";
        return out.str();
    }
    std::ostringstream out; out<<world<<" is ranked 0 with avg rating of "<<ratings::score(ratings::worlds_info[world],now)<<". ";
    return out.str();
}
inline std::string dupe_check() { // GameServer::DupeCheck @004ed970
    std::string out; const auto all=side::online();
    for(const auto& a:all) for(const auto& b:all)
        if(a.s!=b.s && a.s->user_id()==b.s->user_id()) out+="DUPE FOUND: "+a.s->name+" (#"+std::to_string(a.s->user_id())+") in "+a.world+"\n";
    return out.empty()?"No dupes found.":out;
}

inline bool command(ENetPeer* peer,Session& s,const std::string& text) {
    std::istringstream in(text);
    std::string cmd; in>>cmd; cmd=side::lower(cmd);
    Args args; for(std::string a;in>>a;) args.push_back(a);
    const auto world=travel::world();
    if(cmd=="/worldbalancetest" && moderation::is_mod(s)) {
        for(const std::string name:{"CARNIVAL","CARNIVAL4"})
            say(peer,name+" world balances to "+balanced(name)+" and local balance of "+name+" goes to "+balanced(name));
        return true;
    }
    if(cmd=="/setserver" && moderation::is_mod(s)) { say(peer,"You're already on sub server 1"); return true; } // there is only one
    if(!moderation::is_smod(s)) return false;
    if(balloon_command(peer,s,cmd,args) || quest_command(peer,s,cmd)) return true;
    for(const auto& c:cheats) if(cmd==c.command) { cheat_items(peer,s,c.start,c.kind); say(peer,c.reply); return true; }
    if(cmd=="/searchnotes") { say(peer,"Seth disabled it, too slow now!"); return true; }
    if(cmd=="/give" || cmd=="/sgive") { // names as well as ids; /sgive gives 200
        const bool all=cmd=="/sgive"; const size_t at=all?1:2;
        const char* bad="Error.  Example: /give <user name/ID> <count of items> <item name or id>";
        if(args.size()<=at) { say(peer,bad); return true; }
        bool ambiguous=false; const auto o=side::find_player(args[0],ambiguous);
        const auto n=all?200:number(args,1);
        std::string matches; const auto id=find_item(rest(args,at),matches);
        if(!o || n<1 || n>200) { say(peer,bad); return true; }
        if(!id) { say(peer,"Can't locate item "+rest(args,at)+" in item database!  Valid names: "+matches); return true; }
        if(all) say(peer,"Working...");
        const auto before=o->s->inventory.quantity(id);
        fill(*o->s,id,unsigned(n));
        const auto given=o->s->inventory.quantity(id)-before;
        side::in_room(o->world,[&] { side::send_inventory(o->peer,*o->s); });
        if(!given) { say(peer,"Couldn't give that."); return true; }
        log("SYS: Gave "+printable(o->s->name)+" "+std::to_string(given)+" (tried "+std::to_string(n)+") "+side::item_name(id));
        say(o->peer,"Given `w"+std::to_string(given)+" "+side::item_name(id)+"``. Rarity: `w"+std::to_string(worlds.base.rarity_of(id))+"``");
        say(peer,"Gave "+std::to_string(given)+" "+side::item_name(id)+" to "+o->s->name+".");
        return true;
    }

    // ---- maintenance ----
    if(cmd=="/maint") { // DoPlayerDailyMaint
        s.progress.goals_day=-1; s.progress.daily_day=-1; s.progress.quests.daily_done_day=-1;
        seasonal::set_stat(s,seasonal::maintenance_day,0);
        features::maintenance(peer,s); life_goals::on_join(s);
        say(peer,"Did player daily maint.");
        return true;
    }
    if(cmd=="/worldmaint") { // OnDailyMaintIfNeeded @00585620: ratings, and a fossil one time in a hundred
        if(side::random(100)==0) families::add_fossil(world);
        say(peer,"Did world maint.");
        return true;
    }
    if(cmd=="/dupecheck") { say(peer,dupe_check()); return true; }
    if(cmd=="/seedtest") { say(peer,"re-implement this if you want it.  Yoinked by Hamumu!!!!"); return true; }
    if(cmd=="/whistlepig") { say(peer,"Whistle pig disabled."); return true; }
    if(cmd=="/itemstats") { say(peer,"Itemstats disabled now\n"); return true; }
    if(cmd=="/ratingsworldmaint" || cmd=="/profileratingsworldmaint" || cmd=="/ratingsinfo") {
        auto& info=ratings::worlds_info[world];
        if(!info.category) {
            say(peer,cmd=="/ratingsinfo"?"World doesn't have a category, what info would you be speaking of?":"World doesn't have a category, can't rate it.");
            return true;
        }
        if(cmd=="/ratingsinfo") { say(peer,ratings_info(world)); return true; }
        const auto start=std::chrono::steady_clock::now();
        ratings::score(info,side::wall_seconds());
        const auto ms=std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::steady_clock::now()-start).count();
        say(peer,cmd=="/ratingsworldmaint"?"Ratings maint added to queue for this world."
            :"Took "+std::to_string(ms)+" ms to process ratings (and log extra data with RATINGPROFILE tag) for world "+world);
        return true;
    }
    if(cmd=="/forceratingsupdate") { say(peer,"Forced ratings update on this sub-server."); return true; } // lists are computed when read

    // ---- worlds ----
    if(cmd=="/edit" || cmd=="/unsafeedit") { edit(peer,s,args,cmd=="/edit"); return true; }
    if(cmd=="/addfossil") { families::add_fossil(world); say(peer,"Adding fossils."); return true; }
    if(cmd=="/age") {
        long long minutes=0;
        if(!number(args,0,minutes) || minutes<1) { say(peer,"Usage: /age <minutes>  (it will artifically age the current map only)"); return true; }
        minutes=std::min(minutes,5000000ll);
        age_world(uint32_t(minutes*60));
        say(peer,"World "+world+" aged "+std::to_string(minutes)+" minutes.");
        refill_world(empty_world(),world);
        return true;
    }
    if(cmd=="/exportworld") {
        const auto name=rest(args,0);
        if(name.empty()) say(peer,"Exports a map to disk, so you can use /importworld later to copy it somewhere. Usage:  /exportmap somename (the .map extension is added to the fname automatically)");
        else if(name.find('.')!=std::string::npos) say(peer,"No, don't add the file extension, .map will be added automatically.");
        else if(export_world(name)) say(peer,"Exporting world to "+name+".  Do /importworld "+name+" to import it somewhere.");
        else say(peer,"Error exporting world to "+name+".");
        return true;
    }
    if(cmd=="/importworld" || cmd=="/holidayimport") {
        const bool holiday=cmd=="/holidayimport";
        if(args.empty()) say(peer,holiday?"Imports a map from disk, a file you made with /exportworld earlier. Usage:  /holidayworld somename (the .map extension is added to the fname automatically)  Sets norank and noevents too."
            :"Imports a map from disk, a file you made with /exportworld earlier. Usage:  /importworld somename (the .map extension is added to the fname automatically)");
        else import(peer,rest(args,0),holiday);
        return true;
    }
    if(cmd=="/hi") {
        if(world.find("GROWGA")==std::string::npos) say(peer,"This can only be used from worlds with GROWGA in the name.");
        else import(peer,"growga",true);
        return true;
    }

    // ---- the player ----
    if(cmd=="/selfage") {
        long long seconds=0;
        if(!number(args,0,seconds) || seconds<1) { say(peer,"Usage: /selfage <seconds>  (it will artificially age YOU only, so effects wear off/etc)"); return true; }
        age_player(s,uint32_t(seconds));
        say(peer,"You've been aged by "+std::to_string(seconds)+" seconds.");
        return true;
    }
    if(cmd=="/flag") {
        const auto code=args.empty()?std::string():side::lower(args[0]);
        if(code.size()!=2 || !std::all_of(code.begin(),code.end(),[](unsigned char c) { return c>='a' && c<='z'; })) { say(peer,"Usage: /flag <two letter country code>"); return true; }
        s.country=code;
        side::each_player([&](ENetPeer* p,Session&) { call_target(p,s.id,{V::str("OnCountryState"),V::str(code)}); });
        say(peer,"Changed your country flag to '"+code+"'");
        return true;
    }
    if(cmd=="/whatsmyid") { say(peer," >> , Your Id is "+std::to_string(s.user_id())); return true; }
    if(cmd=="/showachievestats") {
        const auto id=unsigned(std::clamp(number(args,0),0ll,65535ll));
        say(peer,std::to_string(id)+" value : "+std::to_string(get_stat(s,id)));
        return true;
    }
    if(cmd=="/setachieve") {
        set_stat(s,unsigned(std::clamp(number(args,0),0ll,65535ll)),uint32_t(std::max(number(args,1),0ll)));
        say(peer,"Value Set");
        return true;
    }
    if(cmd=="/setsettingbit" || cmd=="/unsetsettingbit") {
        const auto mask=uint32_t(std::max(number(args,0),0ll));
        auto& bits=moderation::settings[side::key_of(s)];
        if(cmd=="/setsettingbit") bits|=mask; else bits&=~mask;
        say(peer,"Done");
        return true;
    }
    if(cmd=="/dropall") {
        s.inventory.items.clear(); s.inventory.dirt=0; s.inventory.slots=16;
        side::send_inventory(peer,s); // takes off what is no longer owned
        say(peer,">> Removed all items.  You po again.");
        return true;
    }
    if(cmd=="/resetpine") {
        seasonal::set_stat(s,seasonal::pineapples_today,0); seasonal::set_stat(s,seasonal::pineapples_now,0);
        drop_mods(peer,s,pineapple_mod);
        say(peer,"Unpineappled!");
        return true;
    }
    if(cmd=="/pineapplemodkill") { drop_mods(peer,s,pineapple_mod); say(peer,"Pineapple effect removed"); return true; }
    if(cmd=="/listpine") { say(peer,pineapple_list()); return true; }
    if(cmd=="/cheatpine") {
        long long n=0;
        if(!number(args,0,n)) { say(peer,"Usage: \"/cheatpine X\" - X=# of pineapples to pretend the community ate (can be negative)."); return true; }
        auto& total=pineapples::total;
        total=n<0 && uint64_t(-n)>total?0:total+uint64_t(n);
        say(peer,"Global pineapple count adjusted by "+std::to_string(n)+". Other servers won't notice the change until they reach the next threshold.");
        return true;
    }
    if(cmd=="/resetlifegoals") {
        s.progress.goals={}; s.progress.goals_day=-1; life_goals::on_join(s);
        say(peer,"Resetted the Daily Goals!");
        return true;
    }
    if(cmd=="/clearplaymods") { drop_mods(peer,s,[](uint16_t) { return true; }); say(peer,"All mods  removed"); return true; }
    if(cmd=="/addplaymod" || cmd=="/clearplaymod") {
        const auto id=uint16_t(std::clamp(number(args,0),0ll,65535ll));
        if(!playmods::find(id)) { say(peer,"No Playmod found"); return true; }
        if(cmd=="/clearplaymod") {
            if(!playmod_manager::timed(s,id)) { say(peer,"Playmod not equipped"); return true; }
            playmod_manager::apply(peer,s,playmod_manager::remove(s,id));
            say(peer,"Removed playmod "+std::to_string(id));
            return true;
        }
        playmod_manager::apply(peer,s,playmod_manager::add(s,0,id,0,side::now_ms()));
        const auto* slot=playmod_manager::timed(s,id);
        say(peer,"Added playmod "+std::to_string(id)+" on slot "+std::to_string(slot?slot-s.progress.mods.data():-1));
        return true;
    }
    if(cmd=="/addxp") { gain_xp(peer,s,unsigned(std::clamp(number(args,0),0ll,100000000ll))); say(peer,"XP Added"); return true; }
    if(cmd=="/setuppet") {
        fill_all(peer,s,{0xddc,0x372,0x5e8,0x7b0,0x6f6,0x6ce,0xe5c,0xde0,0x7ce,0x8a4,0x992,0x9b4,0xaca,0xb26,0xe98,0x12a2});
        say(peer,"Added Items!");
        return true;
    }
    if(cmd=="/setupcrystal") {
        fill_all(peer,s,{0x8c2,0x8c4,0x8c6,0x8c8,0x8ca,0x6dc,0x418,0x11e,0x154,0xebc,0x134,0x20e,0xcd6,0x336,0x1b8,0xbbc,0x3ea,0xe0,0x3c,0x104,0xefe});
        say(peer,"Added Items! \nSlightly more = rarity 1-15, \nMore = rarity 15-25,\nFar more = rarity 25-40,\nVastly more = rarity 40+\n");
        return true;
    }
    return false;
}

inline void self_test() {
    using side::expect;
    side::TestWorld t("SMODTEST",{{8,15},{202,3},{3,19},{14,18},{880,8},{48,20}});
    Session s,other;
    auto* p=t.add(s,71,"Ada",50,30);
    auto* q=t.add(other,72,"Bo",10,10);
    auto& g=room().game;
    expect(!command(p,s,"/cheat"),"cheats need a super moderator");
    moderation::settings[side::key_of(s)]=moderation::smod_bit;
    const auto run=[&](const std::string& text,const std::string& reply) {
        t.out.clear();
        expect(server_command(p,s,text),text+" is answered"); // the whole chat chain
        expect(t.sent(reply),text+": "+reply);
    };
    const auto at=[](int x,int y) { return size_t(y*100+x); };

    // /edit
    const int px=int((s.x+10)/32), py=int((s.y+15)/32);
    g.foreground[at(px+2,py)]=8; g.foreground[at(px-2,py)]=202; g.foreground[at(px,py-2)]=2;
    run("/edit add 3 4","Terraforming world...");
    expect(g.foreground[at(px+3,py)]==4 && g.foreground[at(px+4,py)]==0,"radius of an edit");
    expect(g.foreground[at(px,py)]==0,"no block on top of a player");
    expect(g.foreground[at(px,py-2)]==2,"add leaves blocks alone");
    run("/edit replace 3 10","Terraforming world...");
    expect(g.foreground[at(px,py-2)]==10 && g.foreground[at(px+2,py)]==8 && g.foreground[at(px-2,py)]==202,"bedrock and locks stay");
    run("/edit add 3 14","Terraforming world...");
    expect(g.background[at(px+3,py)]==14 && g.foreground[at(px+3,py)]==10,"backgrounds go behind");
    run("/edit replace 3 3","Terraforming world...");
    expect(g.trees.count(at(px+3,py))==1,"trees grow");
    g.set_lock(at(px+3,py-1),202,int32_t(other.user_id()));
    g.fixture_tiles[at(px+3,py)]={0,uint16_t(at(px+3,py-1)),{}};
    run("/edit clear 3","Terraforming world...");
    expect(g.foreground[at(px+3,py)]==3 && g.foreground[at(px,py-2)]==0,"/edit keeps out of locked areas");
    run("/unsafeedit clear 3","Terraforming world...");
    expect(g.foreground[at(px+3,py)]==0 && g.trees.empty() && g.background[at(px+3,py)]==0,"/unsafeedit does not");
    run("/edit addobject 2 4","Terraforming world...");
    expect(!g.drops.empty(),"objects appear");
    run("/edit clearobject 9","Terraforming world...");
    expect(g.drops.empty(),"objects go");
    run("/edit what 3","Unknown mode.");
    run("/edit add 3 no such thing","Can't locate item");
    run("/edit","Edit usage:");

    // ageing
    const auto tree=at(20,20);
    g.foreground[tree]=3; g.trees[tree]={gameplay::World::clock_ms(),7200};
    run("/age 60","aged 60 minutes.");
    { const auto age=gameplay::World::tree_age(g.trees.at(tree),gameplay::World::clock_ms()); expect(age>=3600 && age<3610,"trees age"); }
    expect(room().players.size()==2,"everybody is back");
    run("/age","Usage: /age");
    s.progress.mods={}; s.progress.mods[0]={playmod_api::curse,0,side::now_ms(),600};
    run("/selfage 200","aged by 200 seconds.");
    { const auto left=playmod_manager::remaining(s.progress.mods[0],side::now_ms()); expect(left>=399 && left<=401,"play mods age"); }
    run("/clearplaymods","All mods  removed"); expect(!s.progress.mods[0].mod,"no mods left");
    run("/addplaymod 60000","No Playmod found");
    run("/addplaymod 1","Added playmod 1 on slot 0");
    run("/clearplaymod 1","Removed playmod 1");
    run("/clearplaymod 1","Playmod not equipped");

    // items
    s.inventory=gameplay::Inventory{}; s.inventory.slots=16;
    run("/cheatconsum","200 of every consumable");
    expect(s.inventory.slots==cheat_slots && s.inventory.quantity(880)==200 && !s.inventory.quantity(4),"consumables");
    s.inventory.items.clear();
    run("/cheat","gave you all blocks");
    expect(s.inventory.quantity(4)>=25 && s.inventory.quantity(48)<=3 && s.inventory.quantity(48)>0 && !s.inventory.quantity(3),"blocks");
    expect(s.inventory.items.size()+2+(s.inventory.dirt?1:0)<=cheat_slots,"backpack limit");
    run("/dropall","You po again");
    expect(s.inventory.items.empty() && !s.inventory.dirt && s.inventory.slots==16,"po again");
    run("/sgive Bo 4","Gave 200"); expect(other.inventory.quantity(4)==200,"/sgive");
    run("/give Bo 3 2","Gave 3"); run("/give Bo 999 2","Error.  Example");

    // stats, bits, pineapples
    run("/setachieve 117 5","Value Set"); run("/showachievestats 117","117 value : 5");
    run("/resetpine","Unpineappled!"); expect(!get_stat(s,0x75),"pineapples forgotten");
    const auto eaten=pineapples::total; pineapples::total=100;
    run("/cheatpine 50","adjusted by 50"); expect(pineapples::total==150,"pineapple count");
    run("/cheatpine -500","adjusted by -500"); expect(!pineapples::total,"never below zero");
    pineapples::total=eaten;
    run("/setsettingbit 4096","Done"); expect(moderation::bits(s)&4096,"setting bit");
    run("/unsetsettingbit 4096","Done"); expect(!(moderation::bits(s)&4096),"setting bit cleared");
    run("/flag SE","flag to 'se'"); run("/flag swe","Usage: /flag");
    run("/worldbalancetest","CARNIVAL world balances to CARNIVAL");
    run("/dupecheck","No dupes found.");

    // Balloon Warz
    const int forced=faction_warz::forced;
    faction_warz::forced=faction_warz::unavailable;
    run("/changefaction 2","Failture"); run("/givebwkills 3","Cannot add kills");
    faction_warz::forced=faction_warz::war; faction_warz::refresh_cycle();
    run("/changefaction 2","changed the faction to"); expect(faction_warz::faction(s)==2,"faction");
    run("/givebwkills 3","Total kills are 3"); run("/showbwlb","Ada|3"); run("/adddummybwlb","Setup complete");
    run("/givebwlbscore 5 1000","rank is 1"); run("/resetbwstreak","streak is0");
    run("/givefactionpoints 1 70","Points Given"); run("/showfwlb","Red Team :70"); run("/endbwlb","Done");
    faction_warz::clear(); faction_warz::closed.clear(); faction_warz::closed_at=0; faction_warz::forced=forced;

    // quests
    s.progress.goals={life_goals::pack(5,0),0,0};
    run("/goalcheat","progress+19000");
    expect(life_goals::progress_of(s.progress.goals[0])==unsigned(std::min<int64_t>(life_goals::goal(5).amount,19000)),"life goal progress");
    run("/legcheat","progress+100000"); run("/ringcheat","progress+19000"); run("/biweeklycheat","9999999");

    // world files
    const auto old_root=worlds.root;
    const auto folder=std::filesystem::temp_directory_path()/("growtopia-smod-"+std::to_string(gameplay::World::clock_ms()));
    std::filesystem::create_directories(folder); worlds.root=folder;
    g.foreground[at(40,40)]=10;
    run("/exportworld a.map","don't add the file extension");
    run("/exportworld ../a","don't add the file extension");
    run("/exportworld one","Exporting world to one.");
    g.foreground[at(40,40)]=2; g.drops.clear();
    run("/importworld one","Imported one (not using");
    expect(g.foreground[at(40,40)]==10 && room().players.size()==2,"world restored");
    run("/importworld two","Error importing two.");
    run("/holidayimport one","set flags norank and noevents.");
    expect(moderation::world_bit(t.name,"norank") && moderation::world_bit(t.name,"noevents"),"holiday flags");
    run("/hi","only be used from worlds with GROWGA");
    worlds.root=old_root;
    std::error_code ignored; std::filesystem::remove_all(folder,ignored);

    moderation::world_bits.erase(t.name); moderation::settings.erase(side::key_of(s));
    ratings::worlds_info.erase(t.name);
    (void)q;
}
} // namespace smod
