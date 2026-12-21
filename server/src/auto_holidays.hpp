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
// A date the master server rolled as RandomRange(low,high), high excluded. It kept
// the next one in its database; here the month decides, so a restart changes nothing.
inline int rolled_day(int id,const std::tm& date,int low,int high) {
    std::mt19937 rng(unsigned((date.tm_year*12+date.tm_mon)*100+id*2+(low>1)));
    return low+int(rng()%unsigned(high-low));
}
// Local calendar, the DailyUpdate of each holiday in the master server (logon):
// AH_Carnival @004c3ad0 (three days a month), AH_Comet @004c3df0 (comet_day|28),
// AH_Locke @004c3f10 (a day in each half of the month), AH_Tournament @004ca450
// (tournament_day_of_month|7, tournament_length|5), AH_Surgery @004cbfc0, AH_Wolf
// @004cc2d0 and AH_Geiger @004cee30 (a day a month). The Pandemic (AH_Zombie
// @004cc610) follows its infection count, the challenge its own clock.
inline bool calendar(int id,const std::tm& date) {
    const int day=date.tm_mday;
    switch(id) {
        case carnival: { const int first=rolled_day(id,date,1,25); return day>=first && day<first+3; }
        case comet: return day==28;
        case locke: return day==rolled_day(id,date,1,16) || day==rolled_day(id,date,16,28);
        case challenge: { std::tm copy=date; return challenge::in_window(int64_t(std::mktime(&copy))); }
        case tournament: return day>=7 && day<7+5;
        case surgery_day: case wolf: case geiger: return day==rolled_day(id,date,1,29);
    }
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
constexpr float comet_door_distance=96;        // 0093edf0, read at 008ce9c7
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
constexpr uint64_t lockbot_ms=86400000;     // 0x15180 s: OnRequestLockeDialog 00682d53 and the tile sweep in GameWorld
struct ShopRow { uint16_t item; unsigned price; uint16_t currency; bool lockbot; }; // lockbot: LockeItem+0x18, also sold by Lock-Bot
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
// The header line of the shop: the locks in the backpack (0095c318..0095c3a0).
inline std::string lock_summary(const gameplay::Inventory& bag,bool lockbot) {
    static constexpr std::pair<uint16_t,const char*> kinds[]={{202," Small Lock"},{204," Big Lock"},{206," Huge Lock"},{242," World Lock"},{1796," Diamond Lock"}};
    std::vector<std::string> parts;
    for(const auto& [id,name]:kinds) if(const auto n=bag.quantity(id)) parts.push_back(std::to_string(n)+name+(n>1?"s":""));
    if(parts.empty()) return "add_smalltext|`9Wait, you don't have any locks at all!  Why are you wasting my time?``|left|\n";
    std::string out=lockbot?"add_smalltext|`9(Sensors detect ":"add_smalltext|`9(Hmm, smells like you are carrying ";
    for(size_t i=0;i<parts.size();++i) out+=(i?i+1<parts.size()?", ":", and ":"")+parts[i];
    return out+")``|left|\nadd_spacer|small|\n";
}
inline std::string shop_dialog(const gameplay::Inventory& bag,bool lockbot,uint64_t remaining_ms,size_t tile) {
    std::string d="set_default_color|`o\n";
    const auto hours=remaining_ms/3600000;
    d+=lockbot?"add_label_with_icon|big|`9Lock-Bot``|left|3682|\nadd_smalltext|Greetings human. I am Lock-Bot. I can provide convenient access to Locke's supply of goods, in exchange for Locks. However, I must leave to recharge in "
                +(!hours || hours>24?std::string("`4EMERGENCY POWER! RECHARGE IMMINENT``"):hours==1?std::string("less than 1 hour"):std::to_string(hours)+" hours")+".|left|\n"
              :"add_label_with_icon|big|`9Locke The Traveling Salesman``|left|2398|\nadd_smalltext|Ho there, friend! Locke's my name, and locks are my game. I love 'em all, Diamond, Huge... even Small! If you can part with some locks, I'll give you something special in return. Whaddya say?|left|\n";
    d+="add_spacer|small|\n"+lock_summary(bag,lockbot);
    for(size_t i=0;i<shop_size;++i) if(!lockbot || shop[i].lockbot)
        d+="add_button|buy"+std::to_string(i)+"|Buy "+side::item_name(shop[i].item)+" for "+std::to_string(shop[i].price)+" "+side::item_name(shop[i].currency)+(shop[i].price>1?"s":"")+"|noflags|0|0|\n";
    d+="add_button|askq|Ask Locke Something|noflags|0|0|\nembed_data|tilex|"+std::to_string(tile%100)+"\nembed_data|tiley|"+std::to_string(tile/100)+"\nend_dialog|locke|Goodbye!||\n";
    return d;
}
// LockeBuyBox: take price*count currency, give count items. Returns the error or "".
inline std::string buy(gameplay::Inventory& bag,size_t row,unsigned count,bool lockbot=false) {
    if(row>=shop_size || !count || count>200 || (lockbot && !shop[row].lockbot)) return "Invalid purchase.";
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
