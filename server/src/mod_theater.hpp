// SPDX-License-Identifier: MIT
#pragma once
// Mod theater: references/server-binaries/... by_class/ClientTheater.c and
// TheaterDB.c. TheaterDB::TheaterDB @00888780 (scene rows), GetDressed
// @008845b0, Destructo @00884890, Cultist @00884dc0, PrezGob @00885210,
// EndSceneBasics @00885410, EndScene @00885950, RaiseTheCurtain @00885b10,
// OnModTookDamage @00886400, SaySomething @00886df0, OnModKilledGuy @00886ef0,
// Update @008878e0, PrezGobSpeak @00888300; GoblinPresent @005f0dc0; the mod
// commands in GameClient::ProcessSlashCommand (/destructo, /undestructo,
// /cultist, /uncultist); ClientDialog::OnRequestPresentGoblin @006b5b50 and
// HandlePresentGoblin @00697610 (dialog `prezgob`); Event::OnEndEvent
// @005e7b00 -> GameWorld::EndAllTheater @0058a780; GameWorld client-left ->
// EndScene; GameClient chat -> PrezGobSpeak.
//
// The Destructo fight runs from zombies.hpp (players hitting players). The
// "gobdrop"/"gobdone" master-server requests are not sent.

namespace mod_theater {
enum Scene { none=-1, destructo=0, cultist=1, prez_gob=2 };
// TheaterDB rows: linked world event and name.
struct Row { int event; const char* name; };
inline const Row rows[3]={{16,"Destructo"},{20,"Cultist"},{-1,"Prez Gob"}};

using Outfit=std::array<uint16_t,9>;   // body parts 0..8 (hat, shirt, pants, feet, face, hand, back, hair, neck)
// Costumes written to ClientTheater+0x26..0x36 by Destructo, Cultist and PrezGob.
inline const Outfit destructo_costume={0,466,468,78,576,1010,0,0,0};
inline const Outfit cultist_costume={0,1218,0,0,0,0,0,2030,0};
inline const Outfit prez_gob_costume={0,0,0,0,4260,0,0,0,0};
inline const Outfit& costume_of(int scene) {
    return scene==destructo?destructo_costume:scene==cultist?cultist_costume:prez_gob_costume;
}

inline const std::pair<uint16_t,const char*> catalog_names[]={
    {466,"Pinstripe Suit"},{468,"Pinstripe Pants"},{78,"Patent Leather Shoes"},{576,"Baneful Mask"},
    {1010,"Destructo Ray"},{1218,"Cultist Robe"},{2030,"Special Cultist Hood"},{4260,"Present Goblin Disguise"},
    {4284,"Rubber Band Airplane"},{4266,"Letter Block - Zerp"},{4268,"Letter Block - Forg"},{4270,"Letter Block - Wump"},
    {4272,"Letter Block - Doozle"},{4262,"Toy Train"},{4278,"Yo-Yo"},{4294,"Betty Bluetooth Doll"}};

// GoblinPresent @005f0dc0: CWeightRand over the Prez Gob drops.
inline const std::pair<uint16_t,int> gob_presents[]={
    {4284,1000},{4266,500},{4268,500},{4270,500},{4272,500},{4262,50},{4278,50},{4294,10}};
template<class R> inline uint16_t goblin_present(R&& random) {
    int total=0; for(const auto& p:gob_presents) total+=p.second;
    int roll=random(total);
    for(const auto& p:gob_presents) if((roll-=p.second)<0) return p.first;
    return gob_presents[0].first;
}

// ---------------------------------------------------------------- lines
// Update (scene 1): RandomRange(0,21) picks one of 21 lines; the default
// ("It rises.") is unreachable. The case order was lost by the decompiler
// (the assign arguments are not shown), so the lines are in string-table
// order; the pick is uniform, so the order does not change the behaviour.
inline const char* const cultist_lines[21]={
    "Growga Growga phtah PHTAH","It devours us.","Wretched mortals, cower now!","It comes for us all!",
    "The end is coming...","K'Tesh an perok mos kalah!","It comes.","Hunger is its birthright.","It is eternal!",
    "It waits.","It feeds on your fear.","The hour draws nigh...","It is older than this world.",
    "The name shall not be spoken.","It waits in the silence between worlds.","Cling to your sanity while you still can!",
    "Shadows grow longer, something waits in the silence.","It will consume all that breathes.",
    "It knows only hunger, only hatred.","You cannot stop the awakening.","Silence mortals! You are not worthy."};
// PrezGobSpeak: RandomRange(0,10).
inline const char* const gob_lines[10]={
    "Hee hee hee!","Toys for the needy!",
    "I've got toys for girls and boys! But they're the same toys for both because I'm not going to reinforce gender stereotypes!",
    "Merry Winterfest!","I come from the land of the ice and snow!","Toys! Toys! Toys!",
    "Stuff-4-Toys is a wholly owned subsidiary of Harmtech Biological And Chemical Weapons, Inc. `3\"If you're still breathing, it wasn't a Harmtech!\"``",
    "Don't forget to donate your stuff in your local GROWCH world!","Kek kek kek","Follow me for toys!"};
// Each spoken line is wrapped in a two-character prefix (0x94b69f for the
// Cultist, 0x9573ae for Prez Gob, not in the string table) and a
// two-character suffix at 0x9414c2, taken to be "``" (inferred). The unknown
// prefixes are left out.
inline std::string wrap(const std::string& line) { return line+"``"; }
inline std::string gob_speech(int pick) {
    return "<`9*Present Goblin*``> "+wrap(gob_lines[std::clamp(pick,0,9)]);
}
// OnModKilledGuy @00886ef0: RandomRange(0,11) over 11 lines (the default
// "ALL TOO EASY." is unreachable), wrapped as "`4" + line + "``". The name
// prefix at 0x979bb7 is taken to be "`w" and the 7-byte suffix at 0x993f22
// (not in the string table) is replaced by "``!" (both inferred).
inline std::string killed_line(int pick,const std::string& victim,const std::string& world) {
    std::string line;
    switch(pick) {
        case 0: line="`w"+victim+"``, something wrong? HAHAH!"; break;
        case 1: line="All who refuse to bow shall end up like `w"+victim+"``!"; break;
        case 2: line="THIS WORLD IS MINE NOW!"; break;
        case 3: line="Seriously, that's all you got?"; break;
        case 4: line="Last chance, bow or be punished like `w"+victim+"`` was!"; break;
        case 5: line="I'm faster, stronger, and quite frankly, `5better looking``."; break;
        case 6: line="Where's your precious `w@HeroMan`` now? BAHAHAH!"; break;
        case 7: line="I will rain fire down on all of `w"+world+"``!"; break;
        case 8: line="Bet you wish my name was `wDr. NiceGuy`` right about now, don't you."; break;
        case 9: line="Don't get up."; break;
        case 10: line="FREEZE!  HAHAHA"; break;
        default: line="ALL TOO EASY.";
    }
    return "`4"+line+"``";
}
// OnModTookDamage @00886400 / Update (scene 0): world console and bubble.
inline std::string health_line(const std::string& name,int percent) {
    return "`p<`#"+name+"`4 at `w"+std::to_string(std::clamp(percent,0,100))+"%`` health`p>``";
}
inline std::string strip_colours(const std::string& text) {
    std::string out;
    for(size_t i=0;i<text.size();++i) { if(text[i]=='`' && i+1<text.size()) { ++i; continue; } out+=text[i]; }
    return out;
}
// OnRequestPresentGoblin @006b5b50. The label icon (toString<eItemID>) is
// taken to be the Present Goblin Disguise (inferred).
inline std::string volunteer_dialog() {
    return "set_default_color|`o\nadd_label_with_icon|big|`9Stuff-4-Toys Volunteer Drive``|left|4260|\nadd_spacer|small|\n"
        "add_textbox|`9Stuff-4-Toys`` is looking for volunteers! Are you willing to hand out some toys right now, dressed in our `2Present Goblin Disguise``?|left|\n"
        "add_smalltext|- It will only take about 30 seconds of your time!|left|\n"
        "add_smalltext|- You won't be able to pick up items while in disguise.|left|\n"
        "add_smalltext|- You will be teleported to the white door, and your Checkpoint will be reset.|left|\n"
        "add_smalltext|- You'll be bringing joy to Growtopia!|left|\n"
        "add_smalltext|- `4You only have 30 seconds to respond to this message!``|left|\n"
        "end_dialog|prezgob|I hate joy!|I am happy to help!|\n";
}
// HandlePresentGoblin: 0-30 s accept window, 30-120 s "too long".
enum class Reply { accept_window, too_late, expired };
inline Reply offer_state(uint64_t offered,uint64_t now) {
    if(offered+30000>=now) return Reply::accept_window;
    return now<offered+120000?Reply::too_late:Reply::expired;
}
// Prez Gob drops one present every 1500 ms. The scene ends when this+0x38
// (+DAT_0092b594 per drop) reaches DAT_00942954; neither float is readable in
// the export. 1 and 20 are stand-ins matching "about 30 seconds".
constexpr float gob_step=1.f, gob_limit=20.f;

// ---------------------------------------------------------------- state
struct State {
    int scene=none;
    Outfit saved{}, costume{};
    std::string country, world;
    float health=0.9f;          // this+0x38 (Prez Gob: drop counter)
    uint64_t talked=0;          // this+0x48
};
inline std::map<uint32_t,State> scenes;      // connection id -> scene
inline std::map<uint32_t,uint64_t> offers;   // connection id -> volunteer offer time (GameClient+0x834)

inline const events::Event* event_here(const std::string& world,int id) {
    for(const auto& e:events::manager.active) if(e.world==world && e.id==id) return &e;
    return nullptr;
}
inline void each(const std::function<void(ENetPeer*,Session&)>& f) { side::each_player(f); }
inline void show_appearance(Session& s) { each([&](ENetPeer* p,Session&) { social::appearance(p,s); }); }
inline void show_name(Session& s) {
    each([&](ENetPeer* p,Session&) { call_target(p,s.id,{side::V::str("OnNameChanged"),side::V::str(legendary::shown_name(s))}); });
}
inline void set_invisible(Session& s,bool on) {
    auto& bits=moderation::settings[side::key_of(s)];
    bits=on?(bits|moderation::invisible_bit):(bits&~moderation::invisible_bit);
    each([&](ENetPeer* p,Session&) { call_target(p,s.id,{side::V::str("OnInvis"),side::V::sint(on?1:0)}); });
}
inline void rename(Session& s,const std::string& name) {
    if(!side::real_names().count(s.id)) side::real_names()[s.id]=s.name;
    s.name=name;
    show_name(s);
}
// GetDressed @008845b0: remember the worn outfit, then wear the costume
// exactly (an empty costume slot takes that piece off).
inline void get_dressed(Session& s,State& st) {
    for(size_t i=0;i<9;++i) { st.saved[i]=s.clothing[i]; s.clothing[i]=st.costume[i]; }
}
// ResetCheckpointToWhiteDoor and SendPositionCorrection to the map start.
inline void to_white_door(ENetPeer* peer,Session& s) {
    const auto door=room().game.main_door();
    s.checkpoint=unsigned(door);
    call_target(peer,s.id,{side::V::str("SetRespawnPos"),side::V::uint(uint32_t(door))});
    s.x=float(door%100*32); s.y=float(door/100*32);
    broadcast_target(s.id,{side::V::str("OnSetPos"),side::V::vec2(s.x,s.y)});
}
// SaySomething @00886df0: the actor's talk bubble, then the /mad action.
inline void say_something(Session& s,State& st,const std::string& text) {
    each([&](ENetPeer* p,Session&) {
        call(p,{side::V::str("OnTalkBubble"),side::V::sint(int32_t(s.id)),side::V::str(text),side::V::sint(0)});
        call_target(p,s.id,{side::V::str("OnAction"),side::V::str("/mad")});
    });
    st.talked=side::now_ms();
}
// SendToConsoleAndBubbleToAllExceptIgnored.
inline void speak_to_all(Session& s,const std::string& text) {
    each([&](ENetPeer* p,Session& o) {
        if(o.ignored.count(s.id)) return;
        call(p,{side::V::str("OnTalkBubble"),side::V::sint(int32_t(s.id)),side::V::str(text),side::V::sint(0)});
        say(p,text);
    });
}
// OnModKilledGuy @00886ef0 and OnModTookDamage @00886400, for Dr. Destructo only.
inline void on_killed(Session& s,const Session& victim) {
    const auto i=scenes.find(s.id);
    if(i==scenes.end() || i->second.scene!=destructo || side::now_ms()<i->second.talked+uint64_t(side::random_range(25,40))*1000) return;
    say_something(s,i->second,killed_line(side::random_range(0,11),victim.name,travel::world()));
}
inline void on_damage(Session& s,float left) {                       // left: the part of the health that remains
    const auto i=scenes.find(s.id);
    if(i==scenes.end() || i->second.scene!=destructo || left>i->second.health) return;
    i->second.health=left-0.1f;
    speak_to_all(s,health_line(s.name,int(left*100)));
}

// EndSceneBasics @00885410 and EndScene @00885950.
inline void end_scene(ENetPeer* peer,Session& s) {
    auto found=scenes.find(s.id);
    if(found==scenes.end()) return;
    State st=found->second;
    scenes.erase(found);
    if(st.scene==cultist) side::smoke_poof(s.x+10,s.y+15);
    for(size_t i=0;i<9;++i) s.clothing[i]=st.saved[i];
    for(auto id:st.costume) if(id) s.inventory.remove(id,1);
    s.country=st.country;
    side::send_inventory(peer,s);
    show_appearance(s);
    to_white_door(peer,s);
    if(st.scene!=prez_gob && moderation::is_mod(s)) {
        // ChangeDisplayName("TempName") restores the mod's own name.
        auto real=side::real_names().find(s.id);
        if(real!=side::real_names().end()) { s.name=real->second; side::real_names().erase(real); show_name(s); }
        set_invisible(s,true);
        // Event::EndEventASAP on the scene's world event.
        for(auto& e:events::manager.active) if(e.world==st.world && e.id==rows[st.scene].event) e.duration=0;
    }
    log("MODTHEATER: "+printable(s.name)+" ended "+rows[st.scene].name+" on "+st.world);
}
// RaiseTheCurtain @00885b10; returns the reply line.
inline std::string raise(ENetPeer* peer,Session& s,int scene) {
    if(scene<0 || scene>2) return "Bad theaterID";
    if(scene!=prez_gob && !moderation::is_mod(s)) return "Access error";
    const auto world=travel::world();
    if(world.empty()) return "No world?!";
    if(rows[scene].event>=0 && event_here(world,rows[scene].event))
        return "Event is already active in this world, can't have two of you doing it at once!";
    end_scene(peer,s);
    modern_trade::finish(peer,"");
    const auto now=side::now_ms();
    State st;
    st.scene=scene; st.world=world; st.health=0.9f;
    st.talked=now-uint64_t(side::random_range(10,40))*1000;
    st.country=s.country; s.country="";
    st.costume=costume_of(scene);
    for(auto id:st.costume) if(id) s.inventory.add(id,1);
    get_dressed(s,st);
    std::string reply;
    if(scene==prez_gob) {
        st.talked=now; st.health=0;
        reply="Bringing joy to Growtopia!";
    } else {
        moderation::add_note(side::key_of(s),std::string("MODTHEATER: ")+rows[scene].name+" started on "+world);
        if(scene==cultist) st.talked=now-uint64_t(side::random_range(0,10))*1000;
        rename(s,scene==destructo?"`4@Dr. Destructo":"`1@Mysterious Cultist");
        set_invisible(s,false);
        // SpawnRandomEventByID with the scene's event. Rows 16 and 20 have no
        // items; their start texts were not recovered, so nothing is announced.
        events::Event e; e.world=world; e.id=rows[scene].event; e.start=now;
        e.duration=uint64_t(events::table[e.id].seconds)*1000;
        events::manager.active.push_back(e);
        reply=scene==destructo?"Bringing destruction to this world...":"Striking fear into the hearts of Growtopians...";
    }
    scenes[s.id]=st;
    side::send_inventory(peer,s);
    show_appearance(s);
    if(scene==cultist) side::smoke_poof(s.x+10,s.y+15);
    log("MODTHEATER: "+printable(side::real_name(s))+" raised "+rows[scene].name+" on "+world);
    return reply;
}

inline bool tile_action(ENetPeer*,Session&,uint32_t,int,int) { return false; }
// HandlePresentGoblin @00697610. The accept button's compared string is not
// shown; the OK button (no buttonClicked, or its label) accepts (inferred).
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    if(which!="prezgob") return false;
    auto found=offers.find(s.id);
    if(found==offers.end()) return true;
    const auto offered=found->second;
    offers.erase(found);
    switch(offer_state(offered,side::now_ms())) {
        case Reply::too_late: side::bubble(peer,s.id,"Sorry, you took too long, and we had to find other volunteers!"); return true;
        case Reply::expired: return true;
        case Reply::accept_window: break;
    }
    if(holidays::legacy!=9) {
        side::bubble(peer,s.id,"Sorry, the Stuff-4-Toys program only runs during WinterFest. That's the only time orphans want toys!");
        return true;
    }
    const auto button=field(f,"buttonClicked");
    if(f.count("buttonClicked") && button!="I am happy to help!") return true;
    to_white_door(peer,s);
    say(peer,raise(peer,s,prez_gob));
    return true;
}
// The mod commands of ProcessSlashCommand, plus a stand-in for the master
// server's "gob" request (LogonListener picks a random player of a world and
// calls OnRequestPresentGoblin): /prezgob <player>, super mods only.
inline bool command(ENetPeer* peer,Session& s,const std::string& text) {
    std::istringstream in(text);
    std::string cmd, arg; in>>cmd>>arg;
    cmd=side::lower(cmd);
    if(cmd!="/destructo" && cmd!="/undestructo" && cmd!="/cultist" && cmd!="/uncultist" && cmd!="/prezgob") return false;
    if(!moderation::is_mod(s)) return false;
    if(cmd=="/destructo") say(peer,raise(peer,s,destructo));
    else if(cmd=="/cultist") say(peer,raise(peer,s,cultist));
    else if(cmd=="/undestructo" || cmd=="/uncultist") { end_scene(peer,s); say(peer,"undoing"); }
    else {
        if(!moderation::is_smod(s)) return false;
        bool ambiguous=false;
        auto o=arg.empty()?std::nullopt:side::find_player(arg,ambiguous);
        if(!o) { say(peer,"Usage: /prezgob <player>"); return true; }
        offers[o->s->id]=side::now_ms();
        social::dialog(o->peer,volunteer_dialog());
        say(peer,"Sent the Stuff-4-Toys offer to "+o->s->name+".");
    }
    return true;
}
// GameClient chat: a player in a scene does not chat; Prez Gob speaks a
// goblin line instead when the colour-stripped text is longer than 4.
inline bool chat(ENetPeer*,Session& s,const std::string& text) {
    auto found=scenes.find(s.id);
    if(found==scenes.end()) return false;
    if(found->second.scene==prez_gob && strip_colours(text).size()>4) {
        speak_to_all(s,gob_speech(side::random_range(0,10)));
        found->second.talked=side::now_ms();
    }
    return true;
}
inline bool use_door(ENetPeer*,Session&,unsigned) { return false; }
inline std::string wrench_extra(const Session&,const Session&) { return ""; }
inline void on_enter(ENetPeer*,Session&) {}
inline void on_leave(ENetPeer* peer,Session& s) { end_scene(peer,s); }
inline void on_death(Session&) {}
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}
// ClientTheater::Update @008878e0 from GameClient's update, and
// Event::OnEndEvent -> EndAllTheater for events 16 and 20.
inline void tick(uint64_t now) {
    std::vector<std::pair<uint32_t,std::string>> list;
    for(const auto& [id,st]:scenes) list.emplace_back(id,st.world);
    for(const auto& [id,world]:list) {
        if(!worlds.rooms.count(world)) { scenes.erase(id); continue; }
        side::in_room(world,[&,id=id,world=world] {
            ENetPeer* peer=nullptr; Session* s=nullptr;
            side::each_player([&](ENetPeer* p,Session& o) { if(o.id==id) { peer=p; s=&o; } });
            if(!s) { scenes.erase(id); return; }
            auto& st=scenes.at(id);
            if(st.scene!=prez_gob && !event_here(world,rows[st.scene].event)) {
                if(moderation::is_mod(*s)) end_scene(peer,*s);
                return;
            }
            if(st.scene==cultist && now-st.talked>10000) {
                say_something(*s,st,wrap(cultist_lines[side::random_range(0,21)]));
                st.talked-=uint64_t(side::random_range(0,4001));   // RandomRange(-4000,0)
            }
            if(st.scene==prez_gob && st.talked+1500<now) {
                st.talked=now;
                const auto item=goblin_present([](int n) { return side::random(n); });
                gameplay::Result r;
                const auto tile=side::tile_of(*s);
                room().game.spawn_scattered(r,int(tile%100),int(tile/100),item,1);
                for(const auto& packet:r.packets) side::world_packet(packet);
                room().dirty=true;
                log(printable(s->name)+" gob-drop "+side::item_name(item)+" in "+world);
                st.health+=gob_step;
                if(st.health>=gob_limit) end_scene(peer,*s);
            }
        });
    }
}

inline void self_test() {
    auto check=[](bool ok,const char* what) { if(!ok) throw std::runtime_error(std::string("mod_theater: ")+what); };
    check(rows[0].event==16 && rows[1].event==20 && rows[2].event==-1 && std::string(rows[2].name)=="Prez Gob","TheaterDB");
    check(costume_of(destructo)[1]==466 && costume_of(destructo)[5]==1010 && costume_of(cultist)[7]==2030
          && costume_of(prez_gob)[4]==4260 && !costume_of(prez_gob)[0],"costumes");
    check(goblin_present([](int){ return 0; })==4284 && goblin_present([](int n){ return n-1; })==4294
          && goblin_present([](int){ return 1000; })==4266,"GoblinPresent weights");
    check(gob_speech(1)=="<`9*Present Goblin*``> Toys for the needy!``","Prez Gob line");
    check(killed_line(1,"Bob","TEST")=="`4All who refuse to bow shall end up like `wBob``!``"
          && killed_line(7,"Bob","TEST")=="`4I will rain fire down on all of `wTEST``!``"
          && killed_line(11,"Bob","TEST")=="`4ALL TOO EASY.``","Destructo taunts");
    check(health_line("`4@Dr. Destructo",45)=="`p<`#`4@Dr. Destructo`4 at `w45%`` health`p>``","health line");
    check(strip_colours("`4abc``d")=="abcd" && strip_colours("ab").size()==2,"colour strip");
    check(offer_state(1000,20000)==Reply::accept_window && offer_state(1000,31001)==Reply::too_late
          && offer_state(1000,121000)==Reply::expired,"volunteer window");
    check(volunteer_dialog().find("end_dialog|prezgob|I hate joy!|I am happy to help!|")!=std::string::npos,"volunteer dialog");
    Session s; s.clothing[0]=10; s.clothing[2]=370;
    State st; st.costume=destructo_costume;
    get_dressed(s,st);
    check(st.saved[0]==10 && st.saved[2]==370 && s.clothing[0]==0 && s.clothing[1]==466 && s.clothing[5]==1010,"GetDressed");
    check(std::string(cultist_lines[20])=="Silence mortals! You are not worthy." && std::string(gob_lines[9])=="Follow me for toys!","line tables");
}
} // namespace mod_theater
