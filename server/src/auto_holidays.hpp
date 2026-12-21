// SPDX-License-Identifier: MIT
#pragma once
// Auto-holiday framework (AH_Base and the AutoHoliday_* dispatchers), legacy
// holidays, Night of the Comet and Locke / Lock-Bot. Source:
// docs/research/server-parity/side-systems.md. The historical start/stop
// decision came from the master server; here it is a local calendar (comet)
// plus SMOD commands and the --holiday / --autoholiday options.
#include "daily_challenge.hpp"

namespace holidays {
// AutoHoliday_Init @008e51a0 order.
enum Auto { carnival, comet, locke, challenge, tournament, surgery_day, wolf, zombie, geiger, auto_count };
// Legacy holiday ids used by the event table: 1 Valentine's, 2 St. Patrick's,
// 3 Easter, 5 Cinco, 6 Summer, 7 Harvest, 8 Halloween, 9 Winterfest, 10 Anniversary.
inline int legacy=0;
inline bool enabled[auto_count]={true,true,true,true,true,true,true,true,true}; // autoholidays|111111111
inline bool active_flag[auto_count]={};
inline int forced[auto_count]={-1,-1,-1,-1,-1,-1,-1,-1,-1}; // -1 calendar, 0 off, 1 on
inline bool active(int id) { return id>=0 && id<auto_count && active_flag[id]; }

struct Text { const char* name; const char* start; const char* welcome; const char* end; };
// Strings from AH_Surgery @008e14f0, AH_Wolf @008e1840, AH_Geiger @008e3b50,
// AH_Comet::HolidayStarted @008ce720, AH_Locke::HolidayStarted @008ced40,
// AH_Carnival::HolidayStarted @008c9950, AH_Tournament, AH_Zombie.
// Empty strings were not recovered and are not sent.
inline const Text texts[auto_count]={
    {"Carnival","`8*** THE CARNIVAL HAS COME TO TOWN!!!`` Visit the world `8CARNIVAL``!",
     "`2The Carnival has come to Growtopia!`` Check out the fun and games in the world `9CARNIVAL``! Hurry, it only lasts 3 days!",
     "`8*** THE CARNIVAL HAS LEFT TOWN!!!`` They'll be back sometime next month!"},
    {"Night of the Comet","What's that in the sky?? `2A Comet is blazing a trail through the night!`` It will only be here for 24 hours...",
     "It's the `2Night of the Comet!`` Stardust is sprinkling down from the sky, and you just might be able to get items that can only be spliced in the cosmic energy of the comet!",
     "`2The Comet has passed us by!`` It should return in a month!"},
    {"Traveling Salesman","`2A traveling salesman has come to Growtopia for the day!``",
     "A `2Traveling Salesman`` has come to Growtopia! Go trade him some of your Locks for fabulous items before he leaves town again!",
     "`2The traveling salesman has moved on!`` Hope he comes back in a couple weeks!"},
    {"Daily Challenge","","",""},
    {"Grand Tournament","`8*** THE GRAND TOURNAMENT HAS BEGUN!!!`` Visit the world `8TOURNAMENT``!",
     "`2The Grand Tournament has come to Growtopia!`` See who's the champion this month in the world TOURNAMENT!",
     "`8*** THE GRAND TOURNAMENT HAS ENDED!!!``"},
    {"Surgery Day","`3*** It's Surgery Day!`` Start cutting people open!",
     "`3Today is Surgery Day!`` `4Malpractice`` and `4Recovering`` effects only last a few minutes, and bonus items can be found doing surgery.",
     "`3*** Surgery Day has ended.`` Everyone return to your homes, nothing to see here."},
    {"All Howl's Eve","`3*** It's All Howl's Eve!`` Blow a Wolf Whistle!",
     "`3Tonight is All Howl's Eve!`` The halls of Valhowla are open to the worthy!",
     "`3*** All Howl's Eve has ended.`` You should probably shave."},
    {"g-Virus Pandemic","",
     "`2It's a g-Virus Pandemic!`` Lock your doors and grab your guns! Or get infected and spread the plague yourself!",
     "`9*** The g-Virus Pandemic has been cured!`` Congratulations human race!"},
    {"Geiger Day","`7*** It's Geiger Day!`` Geiger Counters recharge faster, among other surprises!","",
     "`3*** Geiger Day has ended.`` Everyone return to your homes, nothing to see here."},
};
// Local calendar. Only these two dates are in the reference config:
// comet_day|28 (24 hours), tournament_day_of_month|7 with tournament_length|5.
inline bool calendar(int id,const std::tm& date) {
    if(id==comet) return date.tm_mday==28;
    if(id==tournament) return date.tm_mday>=7 && date.tm_mday<7+5;
    if(id==challenge) { std::tm copy=date; return challenge::in_window(int64_t(std::mktime(&copy))); } // stand-in schedule
    return false;
}
// AutoHoliday_ChangeState @008e4840: announce start and end globally.
inline std::vector<std::string> update_states(const std::tm& date) {
    std::vector<std::string> lines;
    for(int id=0;id<auto_count;++id) {
        const bool want=enabled[id] && (forced[id]>=0?forced[id]==1:calendar(id,date));
        if(want==active_flag[id]) continue;
        active_flag[id]=want;
        const char* text=want?texts[id].start:texts[id].end;
        if(*text) lines.push_back(text);
    }
    return lines;
}
// AutoHoliday_LoggedIn @008e45f0: every active holiday's WelcomeMessage.
inline std::vector<std::string> welcome() {
    std::vector<std::string> lines;
    for(int id=0;id<auto_count;++id) if(active_flag[id] && *texts[id].welcome) lines.push_back(texts[id].welcome);
    return lines;
}
inline std::tm local_date() {
    const auto t=std::time(nullptr); std::tm out{};
    localtime_s(&out,&t);
    return out;
}

// ---------- Night of the Comet: AH_Comet::UpdateAll @008ce8d0, SpawnDust @008ceac0
constexpr uint16_t comet_dust=2034, antimatter_dust=2036;
constexpr uint64_t comet_spawn_ms=300000;      // comet_spawntime|300
constexpr int comet_antimatter_percent=1;      // comet_antimatter_odds|1 (uncertain unit)
constexpr float comet_door_distance=32*10;     // "a fixed distance" from the door; value not recovered
// Top the world up to half the number of players away from the main door.
inline unsigned comet_target(const gameplay::World& world,const std::vector<std::pair<float,float>>& players) {
    const auto door=world.main_door();
    const float dx0=float(door%100*32), dy0=float(door/100*32);
    unsigned distant=0;
    for(auto [x,y]:players) if(std::hypot(x-dx0,y-dy0)>comet_door_distance) ++distant;
    return distant/2;
}
inline unsigned comet_dust_count(const gameplay::World& world) {
    unsigned n=0;
    for(const auto& [uid,drop]:world.drops) if(drop.item==comet_dust || drop.item==antimatter_dust) ++n;
    return n;
}
// Random air tile for a ground drop (GameWorld::SpawnRandomItemsOnGround).
inline std::optional<size_t> random_air(const gameplay::World& world) {
    for(int attempt=0;attempt<500;++attempt) {
        const auto index=size_t(side::random(6000));
        if(!world.foreground[index]) return index;
    }
    return std::nullopt;
}
inline uint32_t spawn_on_ground(gameplay::World& world,gameplay::Result& r,uint16_t item,uint8_t amount) {
    const auto air=random_air(world);
    if(!air || !world.can_spawn(1)) return 0;
    const float x=float(*air%100*32+8+side::random_range(-8,8)), y=float(*air/100*32+8);
    world.spawn_at(r,std::clamp(x,0.f,3200.f-9),y,item,amount);
    return world.last_uid;
}
inline unsigned spawn_comet_dust(gameplay::World& world,gameplay::Result& r,unsigned target) {
    unsigned spawned=0;
    for(auto have=comet_dust_count(world);have<target;++have,++spawned)
        if(!spawn_on_ground(world,r,side::random(100)<comet_antimatter_percent?antimatter_dust:comet_dust,1)) break;
    return spawned;
}

// ---------- Locke the Traveling Salesman: GetLockeItems @008d1510, LockeBuyBox @00668df0,
// ClientDialog::OnRequestLockeDialog @00682a50, HandleLockeDialog @0068d0e0.
constexpr uint16_t locke_tile=2398, lockbot_tile=3682;
constexpr uint64_t locke_world_ms=600000;   // locke_worldtime|600
constexpr uint64_t lockbot_ms=600000;       // Lock-Bot recharge time not recovered; private policy
struct ShopRow { uint16_t item; unsigned price; uint16_t currency; bool multi; };
// Item names checked against the 5.63 catalog (see verify_catalog). Row 2724 is
// "Basic Blue Block" in 5.63, which looks like an id shift from the old database.
inline const ShopRow shop[]={
    {204,5,202,true},{206,3,204,true},{5262,2,206,true},{242,5,206,true},
    {2478,1,242,false},{2724,1,242,false},{3676,5,242,true},{3684,10,242,true},{5258,10,242,true},
    {2480,20,242,true},{3560,20,242,true},{2992,20,242,false},{3798,25,242,false},{3314,30,242,false},
    {3188,40,242,false},{2476,50,242,false},
    {2452,1,1796,false},{1486,1,1796,true},{2720,1,1796,false},{2702,3,1796,false},{2722,5,1796,false},
    {4972,5,1796,false},{4970,5,1796,false},{5264,5,1796,true},{5260,10,1796,true},{4948,10,1796,false},
    {3040,10,1796,false},{3686,15,1796,false},{2450,100,1796,false},
};
constexpr size_t shop_size=sizeof(shop)/sizeof(shop[0]);
struct LockeState {
    std::string world;          // where Locke stands while the holiday is on
    size_t tile=0;
    uint64_t next_move=0;
    std::map<std::string,std::map<size_t,uint64_t>> lockbots; // world -> tile -> leave time
};
inline LockeState locke_state;
// AH_Locke::NewLockeLocation @008cef00: beside the main door, random side first,
// else a random empty tile (500 tries).
inline std::optional<size_t> locke_spot(const gameplay::World& world) {
    const auto door=world.main_door();
    const int dx[2]={side::random(2)?1:-1,0};
    for(int side_try:{dx[0],-dx[0]}) {
        const int x=int(door%100)+side_try;
        if(x>=0 && x<100 && !world.foreground[door/100*100+size_t(x)]) return door/100*100+size_t(x);
    }
    return random_air(world);
}
// Count the four lock currencies for the shop header line.
inline std::string lock_summary(const gameplay::Inventory& bag) {
    return "You have "+std::to_string(bag.quantity(204))+" Big Locks, "+std::to_string(bag.quantity(206))+" Huge Locks, "
        +std::to_string(bag.quantity(242))+" World Locks and "+std::to_string(bag.quantity(1796))+" Diamond Locks.";
}
inline std::string shop_dialog(const gameplay::Inventory& bag,bool lockbot,uint64_t remaining_ms,size_t tile) {
    std::string d="set_default_color|`o\n";
    d+=lockbot?"add_label_with_icon|big|`wLock-Bot``|left|3682|\nadd_textbox|...I must leave to recharge in "+side::duration(remaining_ms/1000)+".|left|\n"
              :"add_label_with_icon|big|`wLocke The Traveling Salesman``|left|2398|\nadd_textbox|Ho there, friend! Locke's my name, and locks are my game.|left|\n";
    d+="add_smalltext|"+lock_summary(bag)+"|left|\n";
    for(size_t i=0;i<shop_size;++i)
        d+="add_button|buy"+std::to_string(i)+"|Buy "+side::item_name(shop[i].item)+" for "+std::to_string(shop[i].price)+" "+side::item_name(shop[i].currency)+"|noflags|0|0|\n";
    d+="add_button|askq|Ask Locke Something|noflags|0|0|\nembed_data|tilex|"+std::to_string(tile%100)+"\nembed_data|tiley|"+std::to_string(tile/100)+"\nend_dialog|locke|Goodbye!||\n";
    return d;
}
// LockeBuyBox: take price*count currency, give count items. Returns the error or "".
inline std::string buy(gameplay::Inventory& bag,size_t row,unsigned count) {
    if(row>=shop_size || !count || count>200 || (!shop[row].multi && count!=1)) return "Invalid purchase.";
    const auto& r=shop[row];
    const unsigned total=r.price*count, have=bag.quantity(r.currency);
    if(have<total) return "You don't have "+std::to_string(total)+" "+side::item_name(r.currency)+"! You only have "+std::to_string(have)+".";
    auto next=bag;
    if(!next.remove(r.currency,total) || !next.add(r.item,count)) return "You don't have room in your backpack!";
    bag=next;
    return "";
}
inline bool is_shop_tile(const std::string& world,size_t tile,uint16_t item) {
    if(item==locke_tile) return locke_state.world==world && locke_state.tile==tile;
    if(item==lockbot_tile) { auto w=locke_state.lockbots.find(world); return w!=locke_state.lockbots.end() && w->second.count(tile); }
    return false;
}
} // namespace holidays
