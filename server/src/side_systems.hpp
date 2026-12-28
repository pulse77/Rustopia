// SPDX-License-Identifier: MIT
#pragma once
// Side systems glue: moderation, random world events, ratings and rankings,
// auto-holidays (comet, Locke), surgery, fishing and laboratory mixing.
// session.hpp, commands.hpp and main.cpp only call the hooks at the bottom.
#include "side_common.hpp"
#include "side_packets.hpp"
#include "auto_holidays.hpp"
#include "world_events.hpp"
#include "world_ratings.hpp"
#include "moderation.hpp"
#include "surgery.hpp"
#include "fishing.hpp"
#include "laboratory.hpp"
#include "side_crafting.hpp"
#include "side_more.hpp"

static bool within_reach(const Session& s,int x,int y);

namespace steam { inline bool took_prize(uint32_t uid); }
namespace side {
inline uint64_t next_calendar=0, next_comet=0;
inline std::set<uint32_t> welcomed, prompted;

inline bool option(const std::string& arg,int& i,int argc,char** argv) {
    auto value=[&]()->std::string { if(i+1>=argc) throw std::runtime_error("Missing value for "+arg); return argv[++i]; };
    auto number=[&](int max) { auto v=value(); if(!digits(v,6) || std::stoi(v)>max) throw std::runtime_error("Invalid value for "+arg); return std::stoi(v); };
    if(arg=="--mod") moderation::cli_mods.insert(lower(value()));
    else if(arg=="--smod") moderation::cli_smods.insert(lower(value()));
    else if(arg=="--test-server") moderation::test_server=true;
    else if(arg=="--no-events") { events::manager.enabled=false; for(auto& f:holidays::forced) f=std::max(f,0); } // no calendar either
    else if(arg=="--holiday") { if(const auto why=late::select_holiday(value()); !why.empty()) throw std::runtime_error(why); }
    else if(arg=="--sdb-cost") late::sdb_cost=number(200);
    else if(arg=="--autoholiday") holidays::forced[number(holidays::auto_count-1)]=1;
    else if(arg=="--rate-min-seconds") ratings::min_seconds=unsigned(number(3600));
    else return false;
    return true;
}
inline void configure(const wire::Items& items) { names_ref()=&items.names; silkworm::seed_colors()=items.seed_colors; }

// Item ids referenced by these systems, checked by name against the 5.63
// catalog (%LOCALAPPDATA%\Growtopia\cache\items.dat, v27) in --check-items.
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {121,"Mystery Block Seed"},{392,"Heartstone"},{528,"Lucky Clover"},{540,"Green Beer"},{542,"Pot O' Gold"},
    {611,"Magic Egg"},{263,"Crystal Block Seed"},{830,"Beach Blast"},{834,"Fireworks"},{822,"Water Bucket"},
    {778,"Toxic Waste"},{942,"Desert Blast"},{1050,"Secret Of Growtopia"},{1058,"Harmony Mooncake"},{1056,"Songpyeon"},
    {1360,"Winter Gift"},{1368,"Snowball"},{1396,"Doohickey"},{1636,"Awkward Friendly Unicorn"},{2704,"Gold Choker"},
    {2798,"Well"},{2992,"Wolf Whistle"},{3682,"Lock-Bot"},{3786,"Jigsaw Wallpaper"},{1270,"Surgical Stitches"},
    {3402,"Golden Booty Chest"},{4522,"Lucky Kitty"},{4524,"Unlucky Kitty"},{4774,"Jungle Blast"},{5002,"Playful Fire Sprite"},
    {5256,"Pumpkin Candy"},{2034,"Comet Dust"},{2036,"Antimatter Dust"},{2398,"Locke The Salesman"},
    {202,"Small Lock"},{204,"Big Lock"},{206,"Huge Lock"},{242,"World Lock"},{1796,"Diamond Lock"},
    {3676,"Pet Trainer Whistle"},{3684,"Lock-Bot Remote"},{1486,"Growtoken"},{5202,"Soul Stone"},
    {1256,"Hospital Bed"},{4296,"Surg-E"},{1258,"Surgical Sponge"},{1260,"Surgical Scalpel"},{1262,"Surgical Anesthetic"},
    {1264,"Surgical Antiseptic"},{1266,"Surgical Antibiotics"},{1268,"Surgical Splint"},{4308,"Surgical Pins"},
    {4310,"Surgical Transfusion"},{4312,"Surgical Defibrillator"},{4314,"Surgical Clamp"},{4316,"Surgical Ultrasound"},
    {4318,"Surgical Lab Kit"},{4320,"Empty Surgery Tray"},{4298,"Caduceus"},{4300,"Golden Caduceus"},{3130,"Stethoscope"},
    {2912,"Fishing Rod"},{3008,"E-Z Rod"},{3010,"Licorice Rod"},{3100,"Cursed Fishing Rod"},{3040,"Goldenrod"},
    {2914,"Wiggly Worm"},{3012,"Shiny Flashy Thing"},{3014,"Salmon Eggs"},{3016,"Fishing Fly"},{3018,"Shrimp Lure"},
    {3020,"Whizmo Gizmo"},{3098,"Otherworldly Bait"},{3218,"Candy Cane Bait"},{3432,"Catch-of-the-Day Bait"},
    {4246,"Minor Otherworldly Bait"},{4248,"Lesser Otherworldly Bait"},{3000,"Goldfish"},{3024,"Whale"},{4960,"Megalodon"},
    {912,"Laboratory"},{914,"Chemical G"},{916,"Chemical R"},{918,"Chemical P"},{920,"Chemical B"},{924,"Chemical Y"},
    {2918,"Cryptic Scroll"},{2790,"Leaf Block"},{4334,"Spare Body Part"},{3204,"Tree Decorations"},
};
inline unsigned verify_catalog(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& [id,expected]:catalog_names)
        if(id>=names.size() || names[id]!=expected) { ++bad; log("CATALOG side-system id "+std::to_string(id)+" is not '"+expected+"'"); }
    bad+=more::verify_catalog(names);
    for(const auto& [id,expected]:crafting::catalog_names)
        if(id>=names.size() || names[id]!=expected) { ++bad; log("CATALOG side-system id "+std::to_string(id)+" is not '"+expected+"'"); }
    return bad;
}

// ------------------------------------------------------------ events glue
inline std::string end_event(size_t index) {
    auto e=events::manager.active[index];
    events::manager.active.erase(events::manager.active.begin()+long(index));
    in_room(e.world,[&] {
        const auto [text,sound]=events::end_text(e);
        for(auto uid:e.tracked) if(room().game.drops.erase(uid)) world_packet(object_removal(uid));
        event_extras::ended(e);
        if(!text.empty()) each_player([&](ENetPeer* p,Session&) { notify(p,text,sound); say(p,text); });
        room().dirty=true;
    });
    log("EVENT end id="+std::to_string(e.id)+" world="+e.world);
    return e.world;
}
// EventManager::SpawnRandomEventByID.
inline std::string spawn_event(const std::string& world,int id) {
    if(id<0 || id>=events::row_count) return "Invalid event ID: "+std::to_string(id);
    const auto& row=events::table[id];
    if(row.action==events::Action::unsupported) return "Event "+std::to_string(id)+" ("+row.name+") needs a system this server lacks.";
    if(!worlds.rooms.count(world)) return "Unable to locate an appropriate random world, aborting";
    events::Event e; e.world=world; e.id=id; e.start=now_ms();
    in_room(world,[&] {
        std::vector<Session*> players;
        each_player([&](ENetPeer*,Session& s) { players.push_back(&s); });
        std::vector<std::pair<size_t,uint16_t>> placed;
        auto r=events::init(room().game,e,players,&placed);
        for(const auto& packet:r.packets) world_packet(packet);
        for(const auto& [tile,item]:placed) if(item==holidays::lockbot_tile) holidays::locke_state.lockbots[world][tile]=e.start+holidays::lockbot_ms;
        if(row.action==events::Action::share) each_player([&](ENetPeer* p,Session& s) { send_inventory(p,s); });
        if(row.action==events::Action::kill_then_items) each_player([&](ENetPeer*,Session& s) { begin_death(s,"event"); });
        const auto own=event_extras::start(e);
        const auto text=own.empty()?events::start_line(e):own;
        each_player([&](ENetPeer* p,Session&) { notify(p,text,row.start_sound); say(p,text); });
        room().dirty=true;
    });
    events::manager.active.push_back(e);
    log("EVENT start id="+std::to_string(id)+" world="+world);
    return "Spawning random event "+std::to_string(id)+" ("+row.name+") on world "+world+" ("+std::to_string(events::manager.active.size())+" events active)";
}
inline void tick_events(uint64_t now) {
    for(size_t i=0;i<events::manager.active.size();) {
        const auto& e=events::manager.active[i];
        if(now>=e.start+e.duration || !worlds.rooms.count(e.world)) end_event(i); else ++i;
    }
    if(!events::manager.enabled) return;
    const auto players=online();
    if(!events::manager.next) { events::manager.reset(now,players.size()); return; }
    if(now<events::manager.next) return;
    events::manager.reset(now,players.size());
    // GetRandomWorldBasedOnCurrentPopularity: a random player's world weights by population.
    std::vector<std::string> candidates;
    for(const auto& o:players) if(!moderation::world_bit(o.world,"noevents") && !world_balance::set_of(o.world)) candidates.push_back(o.world);
    if(candidates.empty()) { log("Unable to locate an appropriate random world, aborting"); return; }
    const auto id=events::Manager::choose();
    if(id<0) { log("Unable to find a valid event!"); return; }
    log(spawn_event(candidates[size_t(random(int(candidates.size())))],id));
}

// ------------------------------------------------------------ holidays glue
inline void place_locke(const std::string& world) {
    in_room(world,[&] {
        auto spot=holidays::locke_spot(room().game);
        if(!spot) return;
        room().game.foreground[*spot]=holidays::locke_tile;
        world_packet(room().game.lock_update(*spot));
        holidays::locke_state.world=world; holidays::locke_state.tile=*spot;
        const bool jammed=false; // signal jammers are not implemented
        world_say(jammed?"`9Pssst... hey guys! It's me, Locke! Since this world is jammed, my visit will just be our little secret. Come buy stuff from me, quick!``"
                        :"`9Hello everybody! It's me, Locke! Come buy stuff from me, quick!``");
        world_sfx("audio/cash_register.wav");
    });
    unsigned told=0;
    for(const auto& o:online()) if(told++<500) say(o.peer,"`9Locke has stopped by the world `#"+world+"``! Go buy stuff from him!``"); // locke_broadcast|500
}
inline void remove_shop_tile(const std::string& world,size_t tile,const std::string& line) {
    in_room(world,[&] {
        auto& game=room().game;
        if(game.foreground[tile]!=holidays::locke_tile && game.foreground[tile]!=holidays::lockbot_tile) return;
        if(!line.empty()) world_say(line);
        game.foreground[tile]=0; game.fixture_tiles.erase(tile);
        world_packet(game.lock_update(tile));
        each_player([&](ENetPeer* p,Session&) { effect(p,4,float(tile%100*32+16),float(tile/100*32+16)); });
        room().dirty=true;
    });
}
inline void remove_locke() {
    auto& st=holidays::locke_state;
    if(st.world.empty()) return;
    if(worlds.rooms.count(st.world))
        remove_shop_tile(st.world,st.tile,"`9Well, I wouldn't be much of a traveling salesman if I didn't travel. I'll see you guys later!``");
    st.world.clear();
}
inline void tick_holidays(uint64_t now) {
    if(now>=next_calendar) {
        next_calendar=now+60000;
        for(const auto& line:holidays::update_states(holidays::local_date())) global_say(line);
    }
    // Night of the Comet dust top-up every comet_spawntime seconds.
    if(holidays::active(holidays::comet) && now>=next_comet) {
        next_comet=now+holidays::comet_spawn_ms;
        for(auto& [name,other]:worlds.rooms) {
            if(other.players.empty() || moderation::world_bit(name,"noevents")) continue;
            in_room(name,[&] {
                std::vector<std::pair<float,float>> positions;
                each_player([&](ENetPeer*,Session& s) { positions.emplace_back(s.x,s.y); });
                gameplay::Result r;
                const auto before=room().game.last_uid;
                if(holidays::spawn_comet_dust(room().game,r,holidays::comet_target(room().game,positions))) room().dirty=true;
                crafting::comet_spawned(name,room().game,before);
                for(const auto& packet:r.packets) world_packet(packet);
            });
        }
    }
    auto& st=holidays::locke_state;
    if(!holidays::active(holidays::locke)) { remove_locke(); st.next_move=0; }
    else if(now>=st.next_move) {
        st.next_move=now+holidays::locke_world_ms;
        remove_locke();
        std::vector<std::string> candidates;
        for(const auto& o:online()) if(!moderation::world_bit(o.world,"nogo") && !worlds.rooms.at(o.world).parity) candidates.push_back(o.world);
        if(!candidates.empty()) place_locke(candidates[size_t(random(int(candidates.size())))]);
    }
    for(auto w=st.lockbots.begin();w!=st.lockbots.end();) {
        for(auto t=w->second.begin();t!=w->second.end();) {
            if(now<t->second) { ++t; continue; }
            if(worlds.rooms.count(w->first)) remove_shop_tile(w->first,t->first,"");
            t=w->second.erase(t);
        }
        w=w->second.empty()?st.lockbots.erase(w):std::next(w);
    }
}

// ------------------------------------------------------------ surgery glue
inline Online* find_by_id(uint32_t id,std::vector<Online>& list) {
    for(auto& o:list) if(o.s->id==id) return &o;
    return nullptr;
}
// PlayModManager::AddItemMod @007ef7e0: both effects last a quarter as long on Surgery Day.
inline void surgery_mod(const Session& s,uint16_t type) {
    uint64_t seconds=type==playmod_api::recovering?14400:3600;
    if(holidays::active(holidays::surgery_day)) seconds/=4;
    playmod_api::apply(key_of(s),type,seconds*1000,now_ms());
}
inline void surgery_exit(surgery::Active& a) {
    if(a.patient) return;
    in_room(a.world,[&] {
        auto& game=room().game;
        if(game.foreground[a.robot_tile]!=surgery::robot) return;
        game.foreground[a.robot_tile]=0; game.fixture_tiles.erase(a.robot_tile);
        world_packet(game.lock_update(a.robot_tile));
        room().dirty=true;
    });
}
inline void surgery_fail(ENetPeer* peer,Session& surgeon,surgery::Active a,const std::string& text) {
    surgery::active.erase(surgeon.id);
    say(peer,text+" `4YOUR MEDICAL LICENSE IS REVOKED!``");
    auto list=online();
    in_room(a.world,[&] {
        const auto line="`w"+surgeon.name+"`` `4failed to save`` "+a.patient_name+" from "+a.state.info().name+"!";
        each_player([&](ENetPeer* p,Session&) { say(p,line); bubble(p,a.patient?a.patient:surgeon.id,line); });
        if(auto* p=find_by_id(a.patient,list)) begin_death(*p->s,"surgery");
        else sfx(peer,"audio/metal_destroy.wav");
    });
    surgery_exit(a);
}
// ClientSurgery::GivePrize @0070b9e0: once for the operation and once more for
// the daily Surgery Bonus. Food 177 gives 195 XP instead of 150.
inline void surgery_prize(ENetPeer* peer,Session& surgeon,const surgery::Active& a,bool bonus) {
    auto& r=rng();
    const auto prize=surgery::roll_prize(r);
    uint16_t item=prize.first;
    // HolidaySpliceCheck(2240): once the Growch's heart allows it, 2% are Winterfest's own prize.
    if(gameplay::World::holiday_splice && gameplay::World::holiday_splice(2240).empty() && random(100)<2) item=2240;
    if(holidays::active(holidays::surgery_day)) item=surgery::surgery_day_swap(item,r);
    const auto prize_name=item_name(item);
    const auto article=(std::string("AEIOU").find(prize_name.empty()?'x':prize_name[0])!=std::string::npos?"an ":"a ")+prize_name;
    std::string line="`8Bonus prize: ``"+article+"!";
    if(!bonus) {
        const int kind=random(4);
        line=kind==2 && !a.patient?surgery::robot_flavour:surgery::flavour[kind];
        for(size_t at;(at=line.find("%p"))!=std::string::npos;) line.replace(at,2,a.patient_name);
        line.replace(line.find("%s"),2,article);
    }
    say(peer,line); bubble(peer,surgeon.id,line);
    give(peer,surgeon,item,1);
    if(prize.second>=127) {
        if(surgery::add_caduceus(surgeon.inventory)) { send_inventory(peer,surgeon); say(peer,"You got 1 `2"+prize_name+"`` and a `3Caduceus``!"); }
        else say(peer,"You got 1 `2"+prize_name+"``, and would get a `3Caduceus`` but you don't have room to carry one!");
    } else say(peer,"You got 1 `2"+prize_name+"``!");
    if(!bonus && holidays::active(holidays::surgery_day) && random(10)==0) { give(peer,surgeon,4334,1); say(peer,"You also swiped a `2Spare Body Part``!"); world_packet(throw_from_position(surgeon.id,centre(tile_of(surgeon)),4334,1,500)); }
    if(!bonus && holidays::legacy==9) { if(const int n=random(5);n>0) {
        say(peer,n==1?std::string(" You also extracted a `2Tree Decoration``!"):" You also extracted "+std::to_string(n)+" `2Tree Decorations``!");
        give(peer,surgeon,3204,unsigned(n)); crafting::score(peer,surgeon,8,n);
    } }
    gain_xp(peer,surgeon,playmod_manager::has(surgeon,177)?195:150);
    crafting::score(peer,surgeon,2,std::max(1,50-a.state.tools_used));
}
inline void surgery_win(ENetPeer* peer,Session& surgeon,surgery::Active a) {
    surgery::active.erase(surgeon.id);
    say(peer,(a.state.note.empty()?"":a.state.note)+" `2YOU SAVED YOUR PATIENT!``");
    if(a.state.illness==12) quests::epic(peer,surgeon,10); // ClientSurgery::Update @0070dab5: massive trauma
    surgery_prize(peer,surgeon,a,false);
    if(crafting::daily_bonus_earned(peer,surgeon,2)) surgery_prize(peer,surgeon,a,true); // Surgery Bonus
    for(uint8_t id:{49,50,51}) late::credit(surgeon,id,1,false);
    life_goals::earn(peer,surgeon,9,1); // ClientSurgery::Update: EarnQuestProgress(SURGERY, 1)
    sfx(peer,"audio/double_chance.wav");
    auto list=online();
    in_room(a.world,[&] {
        if(auto* p=find_by_id(a.patient,list)) {
            add_gems(p->peer,*p->s,100);
            say(p->peer,"You are healed! Celebrate with 100 Gems!");
        }
        const auto cured="`w"+surgeon.name+"`` `2cured`` "+a.patient_name+" of "+a.state.info().name+"!";
        each_player([&](ENetPeer* p,Session&) { say(p,cured); bubble(p,surgeon.id,cured); });
    });
    surgery_exit(a);
}
inline void surgery_start(ENetPeer* peer,Session& surgeon,uint32_t patient,const std::string& name,size_t robot_tile) {
    surgery::Active a;
    a.state=surgery::start(rng()); a.surgeon=surgeon.id; a.patient=patient; a.patient_name=name;
    a.world=travel::world(); a.robot_tile=robot_tile;
    surgery::active[surgeon.id]=a;
    const auto line=surgeon.name+" is performing surgery on "+name+"!";
    each_player([&](ENetPeer* p,Session&) { say(p,line); bubble(p,surgeon.id,line); });
    // InitSickness gives both effects when the operation starts.
    auto list=online();
    if(auto* p=find_by_id(patient,list)) surgery_mod(*p->s,playmod_api::recovering);
    surgery_mod(surgeon,playmod_api::malpractice);
    social::dialog(peer,surgery::dialog(a.state,name,surgeon.inventory));
}
inline bool surgery_dialog(ENetPeer* peer,Session& s,const std::string& button) {
    auto found=surgery::active.find(s.id);
    if(found==surgery::active.end()) return true;
    auto& a=found->second;
    if(button=="cancel") { surgery_fail(peer,s,a,"You couldn't save them!"); return true; }
    if(button.rfind("tool",0)!=0 || !digits(button.substr(4),5)) return true;
    const auto tool=uint16_t(std::stoul(button.substr(4)));
    // Patient still there and within range.
    auto list=online();
    float px=0, py=0;
    if(a.patient) {
        auto* p=find_by_id(a.patient,list);
        if(!p || p->world!=a.world || room().game.foreground[tile_of(*p->s)]!=surgery::bed) { surgery::active.erase(found); say(peer,"Your patient left!"); return true; }
        px=p->s->x+10; py=p->s->y+15;
    } else {
        if(room().game.foreground[a.robot_tile]!=surgery::robot) { surgery_fail(peer,s,a,"Someone seems to have smashed your surgical robot."); return true; }
        px=float(a.robot_tile%100*32+16); py=float(a.robot_tile/100*32+16);
    }
    if(std::hypot(s.x+10-px,s.y+15-py)>96) { say(peer,"You can't perform surgery at long range."); return true; }
    const bool known=std::any_of(std::begin(surgery::tools),std::end(surgery::tools),[&](const auto& t){ return t.first==tool; });
    if(!known || (tool!=surgery::fix_it && !s.inventory.quantity(tool))) { say(peer,"You can't use an item you don't have!"); return true; }
    if(!surgery::can_use(a.state,tool)) { say(peer,tool==surgery::fix_it?"You can't fix his problem right now.":"You can't use that tool right now."); social::dialog(peer,surgery::dialog(a.state,a.patient_name,s.inventory)); return true; }
    if(tool!=surgery::fix_it) { s.inventory.remove(tool,1); send_inventory(peer,s); }
    const bool scope=std::find(std::begin(s.clothing),std::end(s.clothing),surgery::stethoscope)!=std::end(s.clothing);
    surgery::use(a.state,tool,rng(),scope,-1,s.progress.achievements.at(51)); // achievement 51: Surgeon Skill
    if(a.state.outcome!=surgery::Outcome::died) say(peer,a.state.last);
    if(a.state.outcome==surgery::Outcome::ongoing && !a.state.note.empty()) say(peer,a.state.note);
    if(a.state.last.rfind("[`4Skill Fail",0)==0 && a.patient)
        if(auto* p=find_by_id(a.patient,list)) say(p->peer,"[`4Skill Fail``] `6"+s.name+" made a mistake.``");
    if(a.state.outcome==surgery::Outcome::died) surgery_fail(peer,s,a,a.state.last);
    else if(a.state.outcome==surgery::Outcome::cured) surgery_win(peer,s,a);
    else social::dialog(peer,surgery::dialog(a.state,a.patient_name,s.inventory));
    return true;
}
inline void surgery_left(ENetPeer* peer,Session& s) {
    if(auto found=surgery::active.find(s.id);found!=surgery::active.end()) {
        auto a=found->second; surgery::active.erase(found);
        say(peer,"You abandoned your patient!");
        surgery_exit(a);
    }
    auto list=online();
    for(auto i=surgery::active.begin();i!=surgery::active.end();) {
        if(i->second.patient!=s.id) { ++i; continue; }
        if(auto* surgeon=find_by_id(i->first,list)) say(surgeon->peer,"Your patient left!");
        i=surgery::active.erase(i);
    }
}

// ------------------------------------------------------------ fishing glue
inline void fishing_event(const fishing::State& f,uint32_t id,int sub) {
    world_packet(fishing_line(id,uint8_t(sub),int(f.tile%100),int(f.tile/100)));
}
inline void stop_fishing(ENetPeer* peer,Session& s,const std::string& message) {
    auto found=fishing::active.find(s.id);
    if(found==fishing::active.end()) return;
    fishing_event(found->second,s.id,2);
    fishing::active.erase(found);
    if(!message.empty()) bubble(peer,s.id,message);
}
inline bool still(const Session& s) {
    if(s.movement.size()<60) return true;
    float vx=0, vy=0; std::memcpy(&vx,s.movement.data()+36,4); std::memcpy(&vy,s.movement.data()+40,4);
    return vx==0 && vy==0;
}
inline bool water(size_t tile) {
    auto f=room().game.fixture_tiles.find(tile);
    return f!=room().game.fixture_tiles.end() && (f->second.flags&gameplay::World::water);
}
inline bool start_fishing(ENetPeer* peer,Session& s,uint16_t bait,int x,int y) {
    const auto* rod_slot=std::find_if(std::begin(s.clothing),std::end(s.clothing),[](uint16_t id){ return fishing::is_rod(id); });
    if(rod_slot==std::end(s.clothing)) { bubble(peer,s.id,"You'll need a fishing rod to fish!"); return true; }
    const auto tile=size_t(y*100+x), me=tile_of(s);
    if(!water(tile)) { bubble(peer,s.id,"You can only fish in water, oddly!"); return true; }
    if(room().game.foreground[tile]) { bubble(peer,s.id,"There's stuff in the way there!"); return true; }
    if(water(me)) { bubble(peer,s.id,"You're scaring the fish by being in the water!"); return true; }
    const int dx=x-int(me%100), dy=y-int(me/100);
    if(std::abs(dx)>1 || dy<0 || dy>1) { bubble(peer,s.id,"You can only fish in the water at your feet in front of you."); return true; }
    if(!still(s)) { bubble(peer,s.id,"Sit perfectly still before trying to fish!"); return true; }
    if(s.inventory.items.size()+2+(s.inventory.dirt?1:0)>=100) { bubble(peer,s.id,"You need backpack space to fish!"); return true; }
    if(!s.inventory.remove(bait,1)) return true;
    send_inventory(peer,s);
    fishing::State f; f.world=travel::world(); f.tile=tile; f.x=s.x; f.y=s.y; f.bait=bait; f.rod=*rod_slot;
    f.bite=fishing::bite_time(now_ms(),f.rod,rng());
    fishing::active[s.id]=f;
    fishing_event(f,s.id,0);
    return true;
}
// FishMaxSize @007c3900: 1 for anything that is not a fish.
inline int fish_max(uint16_t item) {
    const auto* f=fishing::counts_weight(item)?fishing::fish(item):nullptr;
    return f?f->max:1;
}
// One catch of TryToCatch's loop (from @007c982d); returns its text.
// Food 181 makes the fish 5% larger, 179 gives 30% more XP, 175 a gem for every 5 lb.
inline std::string land(ENetPeer* peer,Session& s,fishing::Catch& c,size_t from,int delay) {
    const int top=fish_max(c.item);
    if(c.weight>1 && c.weight<top && playmod_manager::has(s,181)) c.weight=std::min(top,c.weight*105/100);
    c.enormous=c.weight>top;
    give(peer,s,c.item,unsigned(c.weight));
    std::string text=fishing::caught_text(c);
    late::credit(s,96,c.weight,true);            // Fishmaster
    if(fishing::counts_weight(c.item)) {
        crafting::score(peer,s,1,c.weight);      // fish only
        life_goals::earn(peer,s,14,c.weight);    // FISHING += weight
    }
    if(holidays::legacy==9 && random(2)==0) {
        crafting::score(peer,s,8,1); give(peer,s,3204,1);
        text+=" You also caught a `2Tree Decoration!``";
    }
    // @007c9e28: a Stonefish at its fishable maximum weight is Epic Quest 1.
    if(c.item==3814 && c.weight>=top) quests::epic(peer,s,1);
    const int xp=c.weight/10+1;
    gain_xp(peer,s,unsigned(playmod_manager::has(s,179)?xp*130/100:xp));
    if(playmod_manager::has(s,175) && c.weight>=5) {
        add_gems(peer,s,unsigned(c.weight/5));
        world_packet(throw_from_position(s.id,centre(from),112,1,500));
    }
    world_packet(throw_from_position(s.id,centre(from),c.item,c.weight,delay)); // @007c97d1
    return text;
}
inline void try_catch(ENetPeer* peer,Session& s) {
    auto f=fishing::active.at(s.id);
    if(!fishing::in_window(f,now_ms())) { stop_fishing(peer,s,"There was nothing on the line!"); return; }
    auto& r=rng();
    const auto choose=[&] { return fishing::choose(f.bait,f.rod,r,wall_day(),room().game.background[f.tile]); };
    auto c=choose();
    std::string text;
    int catches=1;
    if(f.rod==3100) { // the Cursed Fishing Rod's switch @007ca654
        const char* creepy="`2You get a creepy feeling...``\n";
        switch(random(10)) {
            case 0: stop_fishing(peer,s,"`2The curse eats your soul!``"); begin_death(s,"cursed rod"); return;
            case 1: {
                const int top=fish_max(c.item);
                if(top<=1) { text=creepy; break; }
                text="`2Yikes, a giant fish!``\n";
                c.weight=std::min(top,std::max(100,c.weight*2));
                if(c.weight==top && random(100)<5) {
                    text+="`2AAAAHHHHH!!!! The Megalodon just ate your giant fish!``\n";
                    c.item=4960; c.weight=1;
                    log("FISHING Megalodon "+printable(s.name));
                }
                break;
            }
            case 2: each_player([&](ENetPeer* p,Session&) { effect(p,0x61,float(f.tile%100*32+16),float(f.tile/100*32+16)); });
                    stop_fishing(peer,s,"`2You catch an amazing fish, but it explodes in your face!``");
                    return;
            case 3: text="`2You face the curse of undying bait!``\n"; give(peer,s,f.bait,1); break;
            case 4: stop_fishing(peer,s,"`2The Eye of Growganoth is upon ye!!``"); transfer(peer,s,"GROWGANOTH",""); return;
            case 5: text="`2You are cursed with more fish than you can handle!``\n"; catches=2; break;
            case 6: text=creepy; break;
            case 7: text="`2Is something watching you?``\n"; break;
            case 8: text="`2Your skin crawls...``\n"; break;
            default: text="`2You feel a ghostly chill...``\n"; break;
        }
    }
    // Fish Bonus (EarnDailyBonus(1) @007c93e5) doubles the catch.
    const int base=catches;
    if(crafting::daily_bonus_earned(peer,s,1)) catches*=2;
    for(int i=0;i<catches;++i) {
        if(i) { text+="\n"; c=choose(); }
        if(i>=base) text+="`8Bonus: ``";
        text+=land(peer,s,c,f.tile,i*250);
    }
    each_player([&](ENetPeer* p,Session&) { sfx(p,"audio/teleport.wav"); });
    stop_fishing(peer,s,text);
    say(peer,text);
}
inline void tick_fishing(uint64_t now) {
    auto list=online();
    for(auto i=fishing::active.begin();i!=fishing::active.end();) {
        auto* o=find_by_id(i->first,list);
        auto& f=i->second;
        if(!o || o->world!=f.world) { i=fishing::active.erase(i); continue; }
        bool erase=false;
        in_room(f.world,[&] {
            if(!water(f.tile) || room().game.foreground[f.tile] || std::hypot(o->s->x-f.x,o->s->y-f.y)>16) {
                // The original ends the pose here too (QuitFishing sends sub-event 2).
                fishing_event(f,o->s->id,2);
                bubble(o->peer,o->s->id,"Sit still if you wanna fish!"); erase=true; return;
            }
            if(now>=f.bite && !f.bite_shown) {
                f.bite_shown=true;
                const float x=float(f.tile%100*32+16), y=float(f.tile/100*32);
                each_player([&](ENetPeer* p,Session&) { effect(p,0x22,x,y); sfx(p,"audio/splash.wav"); });
            } else if(f.bite_shown && now>f.bite+(f.rod==3008?3000:1500)) {
                f.bite=fishing::bite_time(now,f.rod,rng()); f.bite_shown=false;
            }
        });
        i=erase?fishing::active.erase(i):std::next(i);
    }
}

// ------------------------------------------------------------ hooks
inline bool login_allowed(ENetPeer* peer,Session& s) {
    moderation::on_login(s);
    if(auto ms=playmod_api::remaining_ms(key_of(s),playmod_api::ban,now_ms())) {
        say(peer,"You've been `4BANNED`` from `wGrowtopia`` for "+duration(ms/1000));
        return false;
    }
    return true;
}
inline bool join_filter(ENetPeer* peer,Session& s,std::string& name) {
    // Curse (playmod 0xd) keeps the player in HELL.
    if(playmod_api::active(key_of(s),playmod_api::curse,now_ms())) name="HELL";
    if(!late::join_filter(peer,s,name)) {
        call(peer,{V::str("OnFailedToEnterWorld")});
        if(s.phase!=Phase::world) world_menu(peer,s);
        return false;
    }
    if(moderation::world_bit(name,"nogo") && !moderation::is_mod(s)) {
        say(peer,"That world is inaccessible."); // GetStringFromFailReason @005876c0
        call(peer,{V::str("OnFailedToEnterWorld")});
        world_menu(peer,s);
        return false;
    }
    geiger::prepare(name);
    return wolfworld::join(peer,s,name);
}
inline void on_enter(ENetPeer* peer,Session& s) {
    const auto world=travel::world();
    entered()[s.id]=now_ms(); prompted.erase(s.id);
    if(welcomed.insert(s.id).second) for(const auto& line:holidays::welcome()) say(peer,line);
    ratings::visit(world,key_of(s),wall_seconds());
    // Event::NotifyClientOnEnter.
    for(const auto& e:events::manager.active) if(e.world==world) say(peer,events::start_line(e));
    more::on_enter(peer,s);
    if(moderation::bits(s)&moderation::invisible_bit)
        each_player([&](ENetPeer* p,Session&) { call_target(p,s.id,{V::str("OnInvis"),V::sint(1)}); });
}
inline void on_leave(ENetPeer* peer,Session& s) {
    stop_fishing(peer,s,"");
    surgery_left(peer,s);
    more::on_leave(peer,s);
    entered().erase(s.id);
}
inline std::string chat_filter(const Session& s,const std::string& text) {
    // ProcessTextCommand @00563e1b: Duct Tape and Iron MMMFF, then Infected, then Transylvanian Accent.
    if(playmod_api::active(key_of(s),playmod_api::duct_tape,now_ms()) || playmod_manager::has(s,21) || playmod_manager::has(s,30))
        return moderation::garble(text);
    if(playmod_manager::has(s,34)) return moderation::zombify(text);
    return playmod_manager::has(s,49)?moderation::transylvanian(text):text;
}
inline bool lock_access(const Session& s) {
    const auto lock=room().game.world_lock();
    return lock && room().game.lock_at(*lock) && room().game.can_edit(*lock,int32_t(s.user_id()));
}
inline bool command(ENetPeer* peer,Session& s,const std::string& text) {
    if(moderation::command(peer,s,text)) return true;
    if(more::command(peer,s,text)) return true;
    std::istringstream in(text);
    std::string cmd, arg; in>>cmd>>arg;
    cmd=lower(cmd);
    const auto world=travel::world();
    if(cmd=="/help" || cmd=="/?") {
        say(peer,"World commands: /rate 1-5, /report, /category, /top [category], /sdb. Fish with a rod and bait on water.");
        return false;
    }
    if(cmd=="/rate") {
        const int value=digits(arg,1)?arg[0]-'0':0;
        if(value>=1 && value<=5 && (s.level<10 || !s.account_id) && !moderation::is_mod(s)) { say(peer,ratings::not_yet); return true; }
        const auto error=ratings::rate(world,key_of(s),value,lock_access(s),seconds_in_world(s,now_ms()),wall_seconds());
        say(peer,error.empty()?ratings::thanks:error);
        return true;
    }
    if(cmd=="/report") {
        if(lock_access(s)) say(peer,"No need to report this place.");
        else social::dialog(peer,ratings::report_dialog());
        return true;
    }
    if(cmd=="/category") {
        const auto lock=room().game.world_lock();
        const auto owner=lock?room().game.lock_at(*lock):std::nullopt;
        if(!owner || owner->owner!=int32_t(s.user_id())) { say(peer,"You don't own this world!"); return true; }
        social::dialog(peer,ratings::category_dialog());
        return true;
    }
    if(cmd=="/top") {
        int category=1;
        for(int i=1;i<ratings::category_count;++i) if(lower(ratings::categories[i])==lower(arg)) category=i;
        if(digits(arg,2) && std::stoi(arg)>0 && std::stoi(arg)<ratings::category_count) category=std::stoi(arg);
        social::dialog(peer,ratings::top_dialog(category,wall_seconds()));
        return true;
    }
    if(!moderation::is_smod(s)) return false;
    if(cmd=="/spawnevent") {
        std::string target; in>>target;
        if(!digits(arg,2)) { say(peer,"Usage: /spawnevent <type> [world]"); return true; }
        say(peer,spawn_event(target.empty() || target=="-1"?world:social::upper(target),std::stoi(arg)));
        return true;
    }
    if(cmd=="/autoholiday") {
        std::string state; in>>state;
        if(!digits(arg,1) || std::stoi(arg)>=holidays::auto_count || (state!="0" && state!="1" && state!="auto")) {
            say(peer,"Usage: /autoholiday <0-8> <0|1|auto>"); return true;
        }
        holidays::forced[std::stoi(arg)]=state=="auto"?-1:state[0]-'0';
        next_calendar=0;
        say(peer,"Forced autoholiday update.");
        return true;
    }
    if(cmd=="/holiday") {
        const auto why=late::select_holiday(arg);
        say(peer,why.empty()?"Legacy holiday set to "+arg+".":why);
        return true;
    }
    return false;
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    if(s.phase!=Phase::world || field(f,"action")!="dialog_return") return false;
    const auto which=field(f,"dialog_name"), button=field(f,"buttonClicked");
    const auto world=travel::world();
    if(which=="surgery") return surgery_dialog(peer,s,button);
    if(crafting::handle_text(peer,s,which,f)) return true;
    if(more::handle_text(peer,s,which,f)) return true;
    if(which=="popup" && button=="start_surgery") {
        const auto id=modern_trade::number(field(f,"netID"));
        Session* patient=nullptr;
        each_player([&](ENetPeer*,Session& other) { if(other.id==id && &other!=&s) patient=&other; });
        if(!patient) { say(peer,"Player left the world."); return true; }
        const auto now=now_ms();
        if(room().game.foreground[tile_of(*patient)]!=surgery::bed) say(peer,"The patient needs to be on a Hospital Bed.");
        else if(surgery::involved(s.id) || surgery::involved(patient->id)) say(peer,"Someone is already operating on that patient.");
        else if(playmod_api::active(key_of(*patient),playmod_api::recovering,now) || playmod_api::active(key_of(s),playmod_api::malpractice,now))
            say(peer,"Recovering from surgery...");
        else if(std::hypot(s.x-patient->x,s.y-patient->y)>96) say(peer,"You can't perform surgery at long range.");
        else surgery_start(peer,s,patient->id,patient->name,0);
        return true;
    }
    if(which=="worldreport") { // HandleReportDialog @00695e20
        const auto answer=ratings::report(world,key_of(s),lock_access(s),playmod_api::active(key_of(s),playmod_api::duct_tape,now_ms()),wall_seconds());
        if(!answer.empty()) bubble(peer,s.id,answer);
        return true;
    }
    if(which=="worldcategory") { // HandleCategoryDialog @006b91c0
        const auto lock=room().game.world_lock();
        const auto owner=lock?room().game.lock_at(*lock):std::nullopt;
        if(!moderation::is_mod(s) && (!owner || owner->owner!=int32_t(s.user_id()))) { bubble(peer,s.id,"That's not your world"); return true; }
        const auto chosen=field(f,"chosencat");
        const bool listing=chosen=="-1";
        const auto value=listing?button.rfind("cat",0)==0?button.substr(3):std::string():chosen;
        if(!digits(value,2) || std::stoi(value)>=ratings::category_count) return true;
        const int category=std::stoi(value);
        if(category==ratings::worlds_info[world].category) bubble(peer,s.id,"Your world is already in that category!");
        else if(listing) social::dialog(peer,ratings::category_dialog(category));
        else world_say(ratings::change_category(world,category));
        return true;
    }
    if(which=="punish" && moderation::is_mod(s)) {
        std::string error;
        auto t=moderation::resolve(field(f,"target"),error);
        if(!t) { say(peer,error); return true; }
        if(button=="warp" && t->online) { transfer(peer,s,t->online->world,""); return true; }
        if(button=="fban") {
            if(!t->online) { say(peer,"User is offline."); return true; }
            in_room(t->online->world,[&] {
                world_say("`4** "+t->online->s->name+"`` AUTO-BANNED BY SYSTEM ** (`$/rules`` to view rules)");
                world_sfx("audio/keypad_hit.wav");
            });
            say(peer,"User fake auto-banned.");
            return true;
        }
        // ban_<days>_<reason>
        const auto first=button.find('_'), second=button.find('_',first+1);
        if(button.rfind("ban_",0)!=0 || second==std::string::npos || !digits(button.substr(4,second-4),4)) return true;
        const long days=std::stol(button.substr(4,second-4));
        say(peer,moderation::apply(s.name,key_of(s),playmod_api::ban,*t,days*1440,false,button.substr(second+1),world));
        return true;
    }
    if(which=="locke" || which=="locke_count" || which=="locke_confirm" || which=="locke_ask") {
        const auto tx=field(f,"tilex"), ty=field(f,"tiley");
        if(!digits(tx,2) || !digits(ty,2) || std::stoi(tx)>=100 || std::stoi(ty)>=60) return true;
        const auto tile=size_t(std::stoi(ty)*100+std::stoi(tx));
        if(!holidays::is_shop_tile(world,tile,room().game.foreground[tile])) { say(peer,"Looks like Locke has moved on to another world."); return true; }
        const auto embed="embed_data|tilex|"+tx+"\nembed_data|tiley|"+ty+"\n";
        if(which=="locke" && button=="askq") {
            social::dialog(peer,"set_default_color|`o\nadd_label|big|`wAsk Locke``|left|\nadd_text_input|question||Ask away|64|\n"+embed+"end_dialog|locke_ask|Cancel|Ask|\n");
            return true;
        }
        if(which=="locke_ask") { bubble(peer,s.id,"`9Locke's Wisdom:`` A lock in the hand is worth two in the bush."); return true; }
        const auto row_text=which=="locke"?button.substr(button.rfind("buy",0)==0?3:button.size()):field(f,"row");
        if(!digits(row_text,2) || size_t(std::stoi(row_text))>=holidays::shop_size) return true;
        const auto row=size_t(std::stoi(row_text));
        const auto& r=holidays::shop[row];
        const auto item=item_name(r.item), lock=item_name(r.currency);
        if(which=="locke") {
            social::dialog(peer,"set_default_color|`o\nadd_textbox|How many "+item+" do you want to buy, for "+std::to_string(r.price)+" "+lock+"s each?|left|\nadd_text_input|count||1|5|\nembed_data|row|"+row_text+"\n"+embed+"end_dialog|locke_count|Cancel|OK|\n");
            return true;
        }
        const auto count_text=field(f,"count");
        if(!digits(count_text,3) || !std::stoi(count_text)) { say(peer,"Invalid amount."); return true; }
        const unsigned count=unsigned(std::stoi(count_text));
        if(which!="locke_confirm") {
            social::dialog(peer,"set_default_color|`o\nadd_textbox|Are you sure you want to buy "+std::to_string(count)+" "+item+" for "+std::to_string(count*r.price)+" "+lock+"?|left|\nembed_data|row|"+row_text+"\nembed_data|count|"+count_text+"\n"+embed+"end_dialog|locke_confirm|Cancel|OK|\n");
            return true;
        }
        if(!button.empty() && button!="OK") return true;
        if(!within_reach(s,int(tile%100),int(tile/100))) { say(peer,"You can't reach Locke from there."); return true; }
        const auto error=holidays::buy(s.inventory,row,count,room().game.foreground[tile]==holidays::lockbot_tile);
        if(!error.empty()) { say(peer,error); return true; }
        send_inventory(peer,s);
        sfx(peer,"audio/cash_register.wav");
        say(peer,"You bought "+std::to_string(count)+" "+item+" for "+std::to_string(count*r.price)+" "+lock+".");
        if(r.item==2450) quests::epic(peer,s,27); // HandleLockeDialog @0068d0e0: Diamond Dragon
        log("LOCKE>"+printable(s.name)+" bought "+std::to_string(count)+" "+item+" for "+std::to_string(count*r.price)+" "+lock);
        return true;
    }
    return false;
}
// Tile actions that replace the ordinary edit: wrench on Locke, Lock-Bot and
// Surg-E, bait on water, punching while fishing. Laboratory mixing runs and
// then lets the punch continue (ApplyEffectAfterPunchingTile).
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(s.respawn_at || x<0 || x>=100 || y<0 || y>=60) return false;
    const auto world=travel::world();
    const auto tile=size_t(y*100+x);
    auto& game=room().game;
    const auto fg=game.foreground[tile];
    if(item==18 && fishing::active.count(s.id)) { try_catch(peer,s); return true; }
    if(crafting::tile_action(peer,s,item,x,y)) return true;
    if(more::tile_action(peer,s,item,x,y)) return true;
    if(item==32 && holidays::is_shop_tile(world,tile,fg)) {
        uint64_t remaining=0;
        if(fg==holidays::lockbot_tile) { auto at=holidays::locke_state.lockbots[world][tile]; remaining=at>now_ms()?at-now_ms():0; }
        social::dialog(peer,holidays::shop_dialog(s.inventory,fg==holidays::lockbot_tile,remaining,tile));
        return true;
    }
    if(item==32 && fg==surgery::robot) {
        const auto flags=game.fixture_tiles.count(tile)?game.fixture_tiles[tile].flags:0;
        if(!game.can_edit(tile,int32_t(s.user_id()))) say(peer,"That's not your robot!");
        else if(flags&0x40) say(peer,"Someone is already operating on that robot.");
        else if(playmod_api::active(key_of(s),playmod_api::malpractice,now_ms())) say(peer,"Recovering from surgery...");
        else if(surgery::involved(s.id)) say(peer,"You're already performing surgery!");
        else if(!within_reach(s,x,y)) say(peer,"You can't perform surgery at long range.");
        else {
            game.fixture_tiles[tile].flags|=0x40;
            world_packet(game.lock_update(tile));
            surgery_start(peer,s,0,"Surg-E",tile);
        }
        return true;
    }
    if(item<=65535 && fishing::bait(uint16_t(item)) && s.inventory.quantity(uint16_t(item))) return start_fishing(peer,s,uint16_t(item),x,y);
    if(item==18 && item_action(fg)==laboratory::lab_type && within_reach(s,x,y)
       && !(game.fixture_tiles.count(tile) && (game.fixture_tiles[tile].flags&0x40))) {
        gameplay::Result r;
        const auto mix=laboratory::process(game,r,x,y,holidays::local_date());
        for(const auto& packet:r.packets) world_packet(packet);
        bubble(peer,s.id,mix.bubble);
        if(mix.output) {
            each_player([&](ENetPeer* p,Session&) { effect(p,44,float(x*32+16),float(y*32+16)); });
            log("[R] "+printable(s.name)+" lab-mix "+std::to_string(mix.count)+" "+item_name(mix.output));
            for(uint8_t id:{41,42,43}) late::credit(s,id,int64_t(mix.count),false);  // Laboratory::Process @006dc380
            if(mix.output==968 && fg==1664) late::credit(s,66,1,false); // a Cheeseburger on the grill
            if(mix.output==2072) quests::epic(peer,s,11); // Laboratory::Process @006dc9a7: Xenonite Crystal
            room().dirty=true;
        }
    }
    return false;
}
inline void on_pickup(ENetPeer* peer,Session& s,uint32_t uid) {
    crafting::on_pickup(peer,s,uid);
    more::on_pickup(peer,s,uid);
    if(steam::took_prize(uid)) quests::epic(peer,s,19);
    const auto world=travel::world();
    for(size_t i=0;i<events::manager.active.size();++i) {
        auto& e=events::manager.active[i];
        if(e.world!=world) continue;
        bool finished=false;
        const auto line=events::pickup(e,uid,s.name,finished);
        if(!line.empty()) world_say(line);
        if(finished) { end_event(i); return; }
        if(!line.empty()) return;
    }
}
inline std::string wrench_extra(const Session& surgeon,const Session& patient) {
    const auto more_extra=more::wrench_extra(surgeon,patient);
    if(room().game.foreground[tile_of(patient)]!=surgery::bed) return more_extra;
    const auto now=now_ms();
    if(playmod_api::active(key_of(patient),playmod_api::recovering,now) || playmod_api::active(key_of(surgeon),playmod_api::malpractice,now))
        return "add_textbox|Recovering from surgery...|left|\n"+more_extra;
    const auto skill=surgeon.progress.achievements.at(51);
    return "add_smalltext|Surgeon Skill: "+std::to_string(skill<0?100:skill)+"|left|\nadd_button|start_surgery|`9Surgery``|noflags|0|0|\n"+more_extra;
}
inline void tick(uint64_t now) {
    for(const auto& [key,type]:playmod_api::expire(now)) moderation::unenforce(key,type);
    tick_events(now);
    tick_holidays(now);
    tick_fishing(now);
    crafting::tick(now);
    more::tick(now);
    // WorldRatingManager prompt after 32 minutes in a categorised world without lock access.
    for(const auto& o:online()) {
        if(prompted.count(o.s->id) || seconds_in_world(*o.s,now)<ratings::prompt_seconds) continue;
        in_room(o.world,[&] {
            if(!ratings::worlds_info[o.world].category || lock_access(*o.s)) return;
            prompted.insert(o.s->id);
            say(o.peer,"`9Type /rate to give your opinion of this world!`` `4/rate 1`` if you hate it, `2/rate 5`` if you love it, or anywhere in between. Share your thoughts!");
        });
    }
}
} // namespace side

static bool side_join_filter(ENetPeer* peer,Session& s,std::string& name) { return side::join_filter(peer,s,name); }
static void side_world_select(ENetPeer* peer,Session& s) { late::world_select(peer,s); }
static void side_play_music(ENetPeer* peer,Session& s,int x,int y) { late::play_music(peer,s,x,y); }
static bool side_blocked(ENetPeer* peer,Session& s,uint32_t item,int x,int y) { return late::blocked(peer,s,item,x,y); }
static bool side_quiet_punch(size_t tile) { return late::quiet_punch(tile); }
static int side_active_holiday() { return holidays::legacy; }
static void side_npc_input(Session& s,uint8_t event,uint8_t id,float x,float y,float from_x,float from_y) {
    if(event==npcs::punched) npcs::punch(s,id,{x,y},{from_x,from_y});
}
static void side_harvested(size_t tile) { npcs::on_harvest(tile); }
static void side_emoted(const Session& s,const std::string& name) { event_extras::emoted(s,name); }
static void side_player_hit(ENetPeer* peer,Session& s,uint32_t attacker) { zombies::punched(peer,s,attacker); }
static bool side_forced_world(const Session& s,const std::string& name) {
    return name=="HELL" && playmod_api::active(side::key_of(s),playmod_api::curse,side::now_ms());
}
static void side_on_enter(ENetPeer* peer,Session& s) { side::on_enter(peer,s); }
static void side_on_leave(ENetPeer* peer,Session& s) { side::on_leave(peer,s); }
static void side_on_death(Session& s) { more::on_death(s); }
static bool side_use_door(ENetPeer* peer,Session& s,unsigned index) { return more::use_door(peer,s,index); }
static std::string side_wrench_extra(const Session& surgeon,const Session& patient) { return side::wrench_extra(surgeon,patient); }
static std::string side_self_buttons(const Session& s) { return late::self_buttons(s); }
static std::string side_self_lines(const Session& s) { return late::self_lines(s); }
static std::string side_chat_filter(const Session& s,const std::string& text) { return side::chat_filter(s,text); }
