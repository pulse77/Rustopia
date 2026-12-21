// SPDX-License-Identifier: MIT
#pragma once
// Players hitting players (HandlePunchRequest @005a7220, client packet 23: the
// victim reports who hit them) and the g-Virus: infecting, curing by gun, the
// Pandemic's counters and news, the Info Sign and the Zombie Apocalypse
// (AH_Zombie @008e18d0-008e34a0). Game Generator battles have their own hit
// code in game_battle.hpp. [S] marks stand-ins, [I] inferences.
#include "side_packets.hpp"
#include "mod_theater.hpp"

namespace zombies {
using namespace side_hooks;
constexpr uint16_t virus=764, antidote=782, brain=4450, cell=4490, info_sign=4488, jammer=1278, antlers=1382, freeze_wand=274,
    wet_cloak=5206, rapier=2636, carrot=2908;
constexpr uint16_t mod_infected=34, mod_immune=36, mod_cured=171, mod_soaked=204;
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {764,"g-Virus"},{782,"Antidote"},{4450,"Zombie Brain"},{4490,"Mutated Cell"},{4488,"g-Virus Info Sign"},{1278,"Zombie Jammer"},
    {1382,"Antler Hat"},{274,"Freeze Wand"},{5206,"Cloak of Falling Waters"},{2636,"Rapier"},{2908,"Carrot Sword"},
    {2638,"Foxy Hat"},{2640,"Swordsman's Mask"},{2642,"Cape of Shadows"},{1780,"Legendbot-009"}};

// ---------------------------------------------------------------- pandemic
// The reference sends its counts to the master server, which changes the state.
// Here they are counted in memory, with the rules of logon LogonZombies @004cca80,
// LogonSeeds @004cd070 and LogonKills @004cd530. config.txt: infections_for_pandemic,
// infections_to_end_world, zombie_kills_to_win, zombie_seeds_for_apocalypse, timers.
constexpr int64_t infections_for_pandemic=5000000, infections_to_end_world=2000000, kills_to_win=4000000, seeds_for_apocalypse=128000;
constexpr uint64_t news_ms=300000, seeds_ms=600000;
constexpr float seed_ratio=0.2f;
struct Epidemic { int64_t infections=0, kills=0, seeds=0; bool apocalypse=false, was_on=false; uint64_t news=0, sprouted=0; };
inline Epidemic state;
// AutoHoliday_ZombieEffectsActive @008e45a0: not during the Apocalypse.
inline bool effects() { return holidays::active(holidays::zombie) && !state.apocalypse; }
inline std::string money(int64_t n) {                                // FloatToMoney
    auto text=std::to_string(n);
    for(int i=int(text.size())-3;i>0;i-=3) text.insert(size_t(i),",");
    return text;
}
inline int percent(int64_t n,int64_t of) { return int(std::min<int64_t>(100,n*100/of)); }
// EpidemicStats @008e2130: the sign's text; news is the broadcast line.
inline std::string stats() {
    const auto infected=percent(state.infections,holidays::active(holidays::zombie)?infections_to_end_world:infections_for_pandemic);
    if(!holidays::active(holidays::zombie)) {
        std::string out="add_textbox|Since the last outbreak, we've had "+money(state.infections)+" cases of g-Virus infection.";
        if(infected<25) return out+" The Growtopian Disease Center considers this a `2Low Risk`` situation. We will continue to monitor the situation as it develops.|left|\n";
        if(infected<50) return out+" The Growtopian Disease Center considers this a `9Threatening`` situation. If the number of cases continues to rise as it has been, we are in danger of a major pandemic.|left|\n";
        if(infected<75) return out+" The Growtopian Disease Center considers this a `4High Risk`` situation. g-Virus infections are being spread at a dangerous pace. The GDC encourages everyone to remain indoors and avoid contact with others to limit the spread.|left|\n";
        return out+" The Growtopian Disease Center considers this a `4Nightmare Scenario``! A pandemic is imminent at any moment. Quarantine yourself and ensure you have plenty of food and water stocked.|left|\n";
    }
    if(state.apocalypse) return "add_textbox|The g-Virus has devastated the entire population of Growtopia. The few survivors that remain are trying to pick up the pieces and learn to create new items with the `2Mutated Cells`` which sprout from the rubble.|left|\n";
    return "add_textbox|`4We are in the middle of a g-Virus Pandemic!!`` Conventional medicine no longer has any effect on the G-Virus. The only cure is violence!|left|\n"
        "add_textbox|Infected Growtopians: "+money(state.infections)+"|left|\nadd_textbox|Zombies \"Cured\": "+money(state.kills)
        +"|left|\nadd_textbox|The Growtopian Disease Center has calculated that we are `4"+std::to_string(infected)
        +"%`` of the way to the end of all Growtopia, and that progress toward a global vaccine is `1"+std::to_string(percent(state.kills,kills_to_win))+"%`` complete.|left|\n";
}
inline std::string news() {
    return "`4We are in the middle of a g-Virus Pandemic!!`` The Growtopian Disease Center has calculated that we are `4"
        +std::to_string(percent(state.infections,infections_to_end_world))+"%`` of the way to the end of all Growtopia, and that progress toward a global vaccine is `1"
        +std::to_string(percent(state.kills,kills_to_win))+"%`` complete.";
}
inline void weather(ENetPeer* peer) { call(peer,{V::str("OnSetCurrentWeather"),V::sint(state.apocalypse?31:room().game.current_weather)}); }
inline void weather_everywhere() { for(const auto& o:side::online()) side::in_room(o.world,[&] { weather(o.peer); }); }
inline void apocalypse() {                                           // Apocalypse @008e1fa0
    state.apocalypse=true; state.infections=state.kills=state.seeds=0; state.sprouted=side::now_ms();
    side::global_say("`2It's a Zombie Apocalypse!`` The world lies in ruins. Maybe we can rebuild with the `2Mutated Cells`` that are appearing all around...");
    weather_everywhere();
}
inline void end_pandemic() { holidays::forced[holidays::zombie]=0; }
inline void infection() {                                            // InfectionOccurred @008e2f40
    if(state.apocalypse || ++state.infections<(holidays::active(holidays::zombie)?infections_to_end_world:infections_for_pandemic)) return;
    // A full count starts the Pandemic; during it, it ends Growtopia.
    state.infections=0;
    if(holidays::active(holidays::zombie)) apocalypse(); else holidays::forced[holidays::zombie]=1;
}
inline void kills(int n) {                                           // KillOccurred @008e30a0
    if(effects() && (state.kills+=n)>=kills_to_win) end_pandemic();
}
// SpawnMutatedSeeds @008e31f0: one cell per five players away from the door.
inline void sprout() {
    auto& g=room().game;
    const auto door=side::centre(g.main_door());
    int distant=0, have=0;
    side::each_player([&](ENetPeer*,Session& s) { distant+=side::distance({s.x,s.y},door)>96; });
    for(const auto& [uid,d]:g.drops) have+=d.item==cell;
    gameplay::Result r;
    for(int want=int(float(distant)*seed_ratio);have<want;++have) {
        holidays::spawn_on_ground(g,r,cell,1);
        if(++state.seeds>=seeds_for_apocalypse) end_pandemic();
    }
    for(const auto& p:r.packets) side::world_packet(p);
}

// ------------------------------------------------------------------- hits
inline bool infected(const Session& s) { return playmod_manager::has(s,mod_infected); }
inline bool infect(ENetPeer* peer,Session& s,uint32_t seconds) {
    if(infected(s)) return false;
    const auto change=playmod_manager::add(s,virus,mod_infected,seconds,side::now_ms());
    playmod_manager::apply(peer,s,change);
    if(change.ok) infection();
    return change.ok;
}
inline void cure(ENetPeer* peer,Session& s) {
    playmod_manager::apply(peer,s,playmod_manager::remove(s,mod_infected));
    playmod_manager::apply(peer,s,playmod_manager::add(s,brain,mod_cured,0,side::now_ms()));
}
// PlayModManager::HasGunMod @007ef410.
inline bool armed(const Session& s) { for(auto mod:{28,22,35,48,172}) if(playmod_manager::has(s,uint16_t(mod))) return true; return false; }
inline events::Event* event_here(int id) {
    for(auto& e:events::manager.active) if(e.world==travel::world() && e.id==id) return &e;
    return nullptr;
}
inline int scene_of(const Session& s) { const auto i=mod_theater::scenes.find(s.id); return i==mod_theater::scenes.end()?mod_theater::none:i->second.scene; }
inline bool on_door(const Session& s) { return room().game.foreground[side::tile_of(s)]==6; }
// OnDamage @0052e670 with instant death.
inline bool hurt(Session& s,float damage,const char* reason) {
    if(!session_rules::damage(s,damage)) return false;
    begin_death(s,reason);
    return true;
}
// Dr. Destructo falls: four explosions and gems on every free tile within 5.
inline void destructo_beaten(ENetPeer* peer,Session& s,events::Event& e) {
    const auto at=side::centre(s); const int cx=int(at.x/32), cy=int(at.y/32);
    e.success=true;
    for(int turn=0;turn<360;turn+=90) side::world_effect(0x25,at,float(turn));
    auto& g=room().game; gameplay::Result r;
    for(int y=std::max(0,cy-5);y<=std::min(59,cy+5);++y) for(int x=std::max(0,cx-5);x<=std::min(99,cx+5);++x)
        if(std::hypot(x-cx,y-cy)<=5 && !g.foreground[size_t(y*100+x)]) g.spawn_gems(r,x,y,1);
    for(const auto& p:r.packets) side::world_packet(p);
    const int event=e.id;
    mod_theater::end_scene(peer,s);
    if(auto* left=event_here(event)) left->duration=0;               // EndEventASAP
}
inline void punched(ENetPeer* peer,Session& s,uint32_t who) {
    if(s.respawn_at) return;
    ENetPeer* from=nullptr; Session* a=nullptr;
    side::each_player([&](ENetPeer* p,Session& o) { if(o.id==who && &o!=&s) { from=p; a=&o; } });
    if(!a || a->respawn_at) return;
    const auto now=side::now_ms();
    if(a->clothing[5]==rapier) {
        if(a->clothing[0]==2638 && a->clothing[4]==2640 && a->clothing[6]==2642)
            achievements::announce(from,*a,achievements::credit(a->progress,92,1,true));
        side::world_effect(0x84,{},0,float(a->id));
    }
    if(a->clothing[5]==carrot) side::world_effect(0x94,{},0,float(a->id));
    if(armed(*a) && side::wears(s,antlers)) {
        achievements::announce(from,*a,achievements::credit(a->progress,53,1,false));
        begin_death(s,"hunted");
    }
    if(infected(*a)) {
        if(!infected(s)) {
            auto bite=[&](uint32_t seconds) {
                if(infect(peer,s,seconds)) side::notify(peer,"`4You were infected by "+a->name+"!``","audio/squish.wav","interface/large/infected.rttex");
            };
            if(effects()) { if(!playmod_manager::has(s,mod_cured)) bite(1200); }
            else if(on_door(s)) { side::bubble(from,a->id,"Can't infect people on the white door!"); return; }
            else if(playmod_manager::has(s,mod_immune) || playmod_manager::has(s,mod_cured))
                side::world_packet(side::throw_between(s.id,s.id,antidote));
            else if(scene_of(s)!=mod_theater::destructo) {
                if(session_rules::jammer_active(jammer)) { side::bubble(from,a->id,"(can't infect people on this world)"); return; }
                bite(0);
            }
        }
    } else if(infected(s) && (effects() || state.apocalypse || room().game.current_weather==31)
              // [I] The reference tests a flag of the hand item; the gun mods stand for it.
              && (a->clothing[1]==1780 || armed(*a))) {
        if(on_door(s)) { side::bubble(from,a->id,"Can't shoot zombies on the white door!"); return; }
        const auto tile=side::tile_of(s);
        if(hurt(s,2,"zombie shot")) {
            if(effects()) {
                if(!side::random(10)) {
                    gameplay::Result r; room().game.spawn_scattered(r,int(tile%100),int(tile/100),brain,1);
                    for(const auto& p:r.packets) side::world_packet(p);
                }
                kills(1);
                crafting::score(from,*a,13,1);
            }
            cure(peer,s);
        }
    }
    if(auto* fight=event_here(16)) {
        if(scene_of(s)!=mod_theater::destructo) {
            if(scene_of(*a)==mod_theater::destructo) {
                playmod_manager::apply(peer,s,playmod_manager::add(s,freeze_wand,11,7,now));
                mod_theater::on_killed(*a,s);
            }
        } else if(hurt(s,0.2f,"Dr. Destructo")) destructo_beaten(peer,s,*fight);
        else mod_theater::on_damage(s,session_rules::health_left(s));
    }
    if(event_here(2)) {                                              // Deathmatch
        if(on_door(s)) { side::bubble(from,a->id,"Can't hurt people on the white door!"); return; }
        if(hurt(s,3,"deathmatch")) {
            const int prize=side::random_range(2,5);
            if(int(s.mock_gems)>=prize) {
                s.mock_gems-=unsigned(prize); side::add_gems(peer,s,0); side::add_gems(from,*a,unsigned(prize));
                life_goals::earn(from,*a,1,1);                       // EarnQuestProgress(1, 1)
                say(from,"Found `$"+std::to_string(prize)+"`` gems on `$"+s.name+"``'s dead body!");
            }
        }
    }
    if(a->clothing[6]==wet_cloak && !playmod_manager::has(s,mod_soaked))
        playmod_manager::apply(peer,s,playmod_manager::add(s,wet_cloak,mod_soaked,0,now));
}

// ------------------------------------------------------------------- hooks
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) { // OnRequestGVirusSign @006b7930
    if(item!=32 || x<0 || y<0 || x>=100 || y>=60 || room().game.foreground[size_t(y*100+x)]!=info_sign || !within_reach(s,x,y)) return false;
    social::dialog(peer,"set_default_color|`o\nadd_label_with_icon|big|`9Worldwide g-Virus Statistics``|left|4488|\nadd_spacer|small|\n"
        +stats()+"end_dialog|gvirussign|Exit||\n");
    return true;
}
inline bool command(ENetPeer* peer,Session& s,const std::string& text) { // starts the Apocalypse without the count
    if(text!="/apocalypse" || !moderation::is_smod(s)) return false;
    if(!holidays::active(holidays::zombie)) say(peer,"Start the g-Virus Pandemic first."); else apocalypse();
    return true;
}
inline void on_enter(ENetPeer* peer,Session&) { if(state.apocalypse) weather(peer); }
inline void tick(uint64_t now) {                                     // UpdateAll @008e34a0
    const bool on=holidays::active(holidays::zombie);
    if(on!=state.was_on) {                                           // HolidayStarted, HolidayEnded @008e1b40
        const bool fixed=state.apocalypse;
        state=Epidemic{}; state.was_on=on; state.news=state.sprouted=now;
        if(on) side::global_say(holidays::texts[holidays::zombie].welcome);
        else if(fixed) { side::global_say("`9*** The Zombie Apocalypse has ended!`` The whole world is fixed now. Yay!"); weather_everywhere(); }
        return;
    }
    if(!on) return;
    if(!state.apocalypse) { if(now>=state.news+news_ms) { state.news=now; side::global_say(news()); } return; }
    if(now<state.sprouted+seeds_ms) return;
    state.sprouted=now;
    std::set<std::string> live;
    for(const auto& o:side::online()) live.insert(o.world);
    for(const auto& w:live) if(worlds.rooms.count(w)) side::in_room(w,sprout);
}
inline void self_test() {
    using side::expect;
    const bool on=holidays::active_flag[holidays::zombie]; const auto keep=state;
    const auto running=events::manager.active;
    holidays::active_flag[holidays::zombie]=false; state=Epidemic{}; events::manager.active.clear();
    {
        side::TestWorld t("ZOMBIETEST");
        Session a,b; auto* pa=t.add(a,711,"Ann",20,20); auto* pb=t.add(b,712,"Bob",21,20);
        infect(pa,a,0);
        expect(infected(a) && state.infections==1,"infected and counted");
        room().game.foreground[side::tile_of(b)]=6; punched(pb,b,a.id);
        expect(!infected(b) && t.sent("Can't infect people on the white door!"),"white door is safe");
        room().game.foreground[side::tile_of(b)]=0;
        room().game.foreground[7]=jammer; room().game.fixture_tiles[7].flags=0x40; punched(pb,b,a.id);
        expect(!infected(b),"zombie jammer"); room().game.fixture_tiles.erase(7);
        punched(pb,b,a.id); expect(infected(b) && t.sent("You were infected by Ann!"),"bite infects");
        playmod_manager::remove(a,mod_infected);
        punched(pb,b,a.id); expect(infected(b) && !b.respawn_at,"no cure outside the pandemic");
        holidays::active_flag[holidays::zombie]=true; a.clothing[1]=1780;
        for(int i=0;i<3 && !b.respawn_at;++i) punched(pb,b,a.id);
        expect(b.respawn_at && !infected(b) && playmod_manager::has(b,mod_cured) && state.kills==1,"shot zombie is cured");
        b.respawn_at=0;
        events::Event e; e.world=t.name; e.id=2; events::manager.active.push_back(e); b.mock_gems=100; a.mock_gems=0;
        for(int i=0;i<3 && !b.respawn_at;++i) punched(pb,b,a.id);
        expect(a.mock_gems>=2 && a.mock_gems+b.mock_gems==100,"deathmatch moves gems");
        session_rules::forget(a); session_rules::forget(b);
        expect(money(1234567)=="1,234,567" && money(12)=="12","money text");
    }
    holidays::active_flag[holidays::zombie]=on; state=keep; events::manager.active=running;
}
} // namespace zombies
inline void chemsynth::pandemic_kills(int n) { zombies::kills(n); }
inline bool events::zombies_effects() { return zombies::effects(); }
