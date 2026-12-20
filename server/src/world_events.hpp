// SPDX-License-Identifier: MIT
#pragma once
// Random world events: EventManager::Update @005e6bd0, ResetNextRandomEventTime
// @005e53f0, SpawnRandomEvent @005e68c0, SpawnRandomEventByID @005e58d0,
// Event::Init @005ea980, Event::Update @005e95d0, Event::OnItemPickup @005e98e0,
// Event::OnEndEvent @005e7b00 and the EventDB table @00806120.
// See docs/research/server-parity/side-systems.md ("Random world events").

namespace events {
enum class Action { none, items, pair_items, gems, blocks, kill_then_items, weighted, share, unsupported };
struct Row {
    const char* name; unsigned seconds; int holiday, auto_holiday; bool not_random, tracked;
    Action action; uint16_t item; uint16_t count; uint16_t item2, count2;
    const char* start; const char* end; const char* fail;
    const char* start_sound; const char* end_sound;
};
constexpr const char* chime="audio/double_chance.wav"; // EventInfo::EventInfo @0080d220 default
// Item names checked against the 5.63 catalog (verify_catalog). Start texts the
// decompilation shows are reproduced; rows with an empty start text use a
// private generic line because the literal was not recovered.
inline const Row table[]={
    /*0*/ {"Magical Seeds",60,0,-1,false,true,Action::items,121,4,0,0,"Four `wMystery Block Seeds`` have magically spawned here!  You've got `w60`` seconds to find them all.","","",chime,""},
    /*1*/ {"Jackpot!",10,0,-1,false,false,Action::gems,112,50,0,0,"Gems be everywhere!","","","audio/slot_win.wav",""},
    /*2*/ {"Deathmatch",60,0,-1,false,false,Action::none,0,0,0,0,"Punch your friends and take their gems!","ROUND COMPLETE","","audio/gong.wav",""},
    /*3*/ {"Love-In",60,1,-1,false,false,Action::unsupported,0,0,0,0,"Can you feel the /love tonight?","Okay, back to hating everybody.","",chime,""},
    /*4*/ {"Growtopia Loves You!",10,1,-1,false,false,Action::blocks,392,3,0,8,"Heartstones have appeared all over!","","",chime,""},
    /*5*/ {"Luck Of The Growrish",10,2,-1,false,false,Action::pair_items,528,5,540,5,"Lucky Clovers and Green Beer all around!","","",chime,""},
    /*6*/ {"Rabid Leprechaun Attack!",30,2,-1,false,true,Action::kill_then_items,542,1,0,0,"A Leprechaun played a trick on you and hid his pot of gold! Find it in `w30`` seconds!","","","audio/skel.wav",""},
    /*7*/ {"Egg Hunt!",10,3,-1,false,false,Action::items,611,20,0,0,"Go find them eggs!","","",chime,""},
    /*8*/ {"Beautiful Crystal",30,0,-1,false,true,Action::items,263,1,0,0,"You have `w30`` seconds to find the `w1`` `#Crystal Seed`` hidden in this world!","","",chime,""},
    /*9*/ {"Pinata Bash!",100,5,-1,false,false,Action::unsupported,0,0,0,0,"","","","audio/cumbia_horns.wav",""},
    /*10*/{"Infected!",10,0,-1,true,false,Action::unsupported,0,0,0,0,"Someone in this world has been infected with the `pg-Virus``! `4RUN.``","","",chime,""},
    /*11*/{"Beach Party!",30,6,-1,false,true,Action::items,830,1,0,0,"","","",chime,""},
    /*12*/{"Summer Celebration!",30,6,-1,false,true,Action::items,834,20,0,0,"","","","audio/boom.wav",""},
    /*13*/{"Beat The Heat!",10,6,-1,false,false,Action::items,822,10,0,0,"Cool off with some free `#Water Buckets``!","","","audio/splash.wav",""},
    /*14*/{"Chemical Spill!",10,0,-1,false,false,Action::blocks,778,50,0,50,"`#Toxic Waste`` has splattered everywhere!","","","audio/wscream.wav",""},
    /*15*/{"Desert Blast",30,0,-1,false,true,Action::items,942,1,0,0,"","","",chime,""},
    /*16*/{"`4Dr. Destructo`` Attacks!",90,0,-1,true,false,Action::unsupported,0,0,0,0,"","","",chime,""},
    /*17*/{"Spoiler Alert!",30,0,-1,false,true,Action::items,1050,10,0,0,"","","","audio/secret.wav",""},
    /*18*/{"Mooncake Madness",30,7,-1,false,true,Action::items,1058,40,0,0,"","","",chime,""},
    /*19*/{"Songpyeon Hunt",30,7,-1,false,true,Action::items,1056,3,0,0,"","","",chime,""},
    /*20*/{"",45,0,-1,true,false,Action::unsupported,0,0,0,0,"","","","audio/oracle.wav",""},
    /*21*/{"Party With The Growch!",10,9,-1,true,false,Action::unsupported,0,0,0,0,"","","",chime,""},
    /*22*/{"Spirit of Giving!",10,9,-1,false,false,Action::items,1360,10,0,0,"","","","audio/choir.wav",""},
    /*23*/{"Let it Snow!",30,9,-1,false,true,Action::items,1368,30,0,0,"","","",chime,""},
    /*24*/{"What's That?",10,0,-1,false,true,Action::items,1396,1,0,0,"","","",chime,""},
    /*25*/{"Anniversary Party!",40,10,-1,false,true,Action::weighted,0,4,0,0,"","","",chime,""},
    /*26*/{"Wild Unicorn Hunt",20,0,-1,false,true,Action::items,1636,1,0,0,"","","",chime,""},
    /*27*/{"Crime In Progress!",10,0,-1,false,false,Action::unsupported,0,0,0,0,"","","",chime,""},
    /*28*/{"Crime Wave!",10,0,-1,false,false,Action::unsupported,0,0,0,0,"","","","audio/siren.wav",""},
    /*29*/{"Free Gold!",30,0,-1,false,true,Action::items,2704,1,0,0,"","","",chime,""},
    /*30*/{"Well, Well, Well...",30,0,-1,false,true,Action::items,2798,3,0,0,"","","",chime,""},
    /*31*/{"Howling At The Moon",30,0,-1,false,true,Action::items,2992,3,0,0,"","","","audio/snd037.wav",""},
    /*32*/{"Wildfire!",60,0,-1,false,false,Action::unsupported,0,0,0,0,"","","","audio/fire.wav",""},
    /*33*/{"Pet Showdown!",10,0,-1,false,false,Action::unsupported,0,0,0,0,"","","","audio/race_start.wav",""},
    /*34*/{"Lock-Bot Malfunction",10,0,-1,false,false,Action::blocks,3682,1,0,1,"","","","audio/keypad_hit.wav",""},
    /*35*/{"The Haunting",10,0,-1,false,false,Action::unsupported,0,0,0,0,"","","","audio/mp3/scary1.mp3",""},
    /*36*/{"That's Puzzling...",20,0,-1,false,true,Action::items,3786,20,0,0,"","","",chime,""},
    /*37*/{"Surgical Supply Drop",30,0,holidays::surgery_day,false,true,Action::items,1270,20,0,0,"","","",chime,""},
    /*38*/{"Share The Love!",10,1,-1,false,false,Action::share,3402,1,0,0,"","","",chime,""},
    /*39*/{"g-Virus Outbreak",10,0,holidays::zombie,false,false,Action::unsupported,0,0,0,0,"It's a massive g-Virus outbreak!!","","",chime,""},
    /*40*/{"Lucky Kitty!",20,2,-1,false,true,Action::items,4522,1,0,0,"","","",chime,""},
    /*41*/{"Unlucky Kitty!",20,2,-1,false,true,Action::items,4524,1,0,0,"","","",chime,""},
    /*42*/{"Jungle Blast",30,0,-1,false,true,Action::items,4774,1,0,0,"","","",chime,""},
    /*43*/{"Playful Sprite",15,0,-1,false,true,Action::items,5002,1,0,0,"A magical sprite is playing in this world! You have `w15`` seconds to go catch it!","","","audio/magic.wav",""},
    /*44*/{"Creapy Candy!",30,8,-1,true,true,Action::items,5256,30,0,0,"","","",chime,""},
};
constexpr int row_count=int(sizeof(table)/sizeof(table[0]));
// Event 25 weighted picks.
inline const std::pair<uint16_t,int> anniversary[]={
    {1406,20},{1412,20},{1410,20},{1408,20},{1414,20},{1416,20},{1418,20},{2280,20},{2288,20},{2290,20},
    {4372,20},{4370,20},{4378,20},{3274,1},{4366,1}};

struct Event {
    std::string world; int id=0;
    uint64_t start=0, duration=0;
    bool success=true;
    std::string finder;
    std::vector<uint32_t> tracked;
    unsigned total=0, found=0;
    uint16_t item=0;
};
struct Manager {
    std::vector<Event> active;
    uint64_t next=0;
    bool enabled=true;
    // ResetNextRandomEventTime: RandomRange(min*f,max*f)*1000 with f=K/max(150,players).
    // spawn_min_seconds|720, spawn_max_seconds|1250; K at 0x0093ed98 is not
    // shown by the export, 150 assumed so that f=1 at or below 150 players.
    static constexpr unsigned spawn_min=720, spawn_max=1250;
    void reset(uint64_t now,size_t players) {
        const double f=150.0/double(std::max<size_t>(150,players));
        next=now+uint64_t(side::random_range(int(spawn_min*f),int(spawn_max*f)))*1000;
    }
    static bool eligible(int id) {
        const auto& r=table[id];
        if(r.not_random || r.action==Action::unsupported) return false;
        if(r.holiday && r.holiday!=holidays::legacy) return false;
        if(r.auto_holiday>=0 && !holidays::active(r.auto_holiday)) return false;
        return true;
    }
    // Up to 300 random draws; while a legacy holiday other than 4 is active a
    // coin flip first tries a holiday-only draw.
    static int choose() {
        if(holidays::legacy && holidays::legacy!=4 && side::random(2))
            for(int i=0;i<300;++i) { const int id=side::random(row_count); if(table[id].holiday==holidays::legacy && eligible(id)) return id; }
        for(int i=0;i<300;++i) { const int id=side::random(row_count); if(eligible(id)) return id; }
        return -1;
    }
    unsigned count_in(const std::string& world) const {
        return unsigned(std::count_if(active.begin(),active.end(),[&](const Event& e){ return e.world==world; }));
    }
};
inline Manager manager;

inline std::string header(const Event& e) { return "`2"+std::string(table[e.id].name)+":`` "; }
inline std::string start_line(const Event& e) {
    const auto& r=table[e.id];
    std::string text=r.start;
    if(text.empty()) text=r.tracked?"Find the `w"+std::to_string(e.total)+" "+side::item_name(e.item)+"`` hidden in this world!":std::string(r.name);
    for(size_t at;(at=text.find("@WORLD@"))!=std::string::npos;) text.replace(at,7,e.world);
    return header(e)+"`o"+text+"``";
}
// Event::Init steps 1-4 on the given world; returns the packets to broadcast.
inline gameplay::Result init(gameplay::World& world,Event& e,const std::vector<Session*>& players,
                             std::vector<std::pair<size_t,uint16_t>>* placed=nullptr) {
    gameplay::Result r;
    const auto& row=table[e.id];
    e.duration=uint64_t(row.seconds)*1000; e.item=row.item;
    auto drop=[&](uint16_t item,unsigned count) {
        for(unsigned i=0;i<count;++i) {
            const auto uid=holidays::spawn_on_ground(world,r,item,1);
            if(uid && row.tracked) e.tracked.push_back(uid);
        }
    };
    switch(row.action) {
        case Action::items: case Action::kill_then_items: drop(row.item,row.count); break;
        case Action::gems: drop(gameplay::World::gem_item,row.count); break;
        case Action::pair_items: drop(row.item,row.count); drop(row.item2,row.count2); break;
        case Action::weighted: {
            int total=0; for(const auto& [item,weight]:anniversary) total+=weight;
            for(unsigned pick=0;pick<row.count;++pick) {
                int roll=side::random(total);
                for(const auto& [item,weight]:anniversary) { if((roll-=weight)<0) { drop(item,1); e.item=item; break; } }
            }
            break;
        }
        case Action::blocks: {
            const int n=side::random_range(row.count,row.count2+1);
            for(int i=0;i<n;++i) if(auto air=holidays::random_air(world)) {
                world.foreground[*air]=row.item;
                r.packets.push_back(world.lock_update(*air));
                if(placed) placed->emplace_back(*air,row.item);
            }
            break;
        }
        case Action::share:
            for(auto* s:players) if(!s->inventory.add(row.item,1)) r.messages.push_back(s->name);
            r.inventory_changed=true;
            break;
        case Action::none: case Action::unsupported: break;
    }
    e.total=unsigned(e.tracked.size());
    return r;
}
// Event::OnItemPickup: returns the broadcast line, and whether the event ended.
inline std::string pickup(Event& e,uint32_t uid,const std::string& player,bool& finished) {
    finished=false;
    auto found=std::find(e.tracked.begin(),e.tracked.end(),uid);
    if(found==e.tracked.end()) return "";
    e.tracked.erase(found); ++e.found;
    if(e.tracked.empty()) {
        e.finder=player; finished=true;
        return e.total>1?header(e)+player+" found the last `p"+side::item_name(e.item)+"``!":"";
    }
    return header(e)+player+" found a `p"+side::item_name(e.item)+"``! ("+std::to_string(e.found)+"/"+std::to_string(e.total)+")";
}
// Event::OnEndEvent: line and sound. Leftover tracked objects are removed by the caller.
inline std::pair<std::string,std::string> end_text(const Event& e) {
    const auto& r=table[e.id];
    if(r.tracked) {
        if(!e.tracked.empty())
            return {header(e)+(e.total==1?"`oTime's up! Nobody found it!``":"`oTime's up! "+std::to_string(e.found)+" of "+std::to_string(e.total)+" items found.``"),"audio/loser.wav"};
        return {header(e)+(e.total==1?"`oSuccess! "+e.finder+" found it!``":"`oSuccess! All items found.``"),"audio/choir.wav"};
    }
    if(e.success) return {*r.end?header(e)+"`o"+r.end+"``":"",r.end_sound};
    return {*r.fail?header(e)+"`o"+r.fail+"``":"",r.end_sound};
}
inline const Event* in_world(const std::string& world) {
    for(const auto& e:manager.active) if(e.world==world) return &e;
    return nullptr;
}
} // namespace events
