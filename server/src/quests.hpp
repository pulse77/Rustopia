// SPDX-License-Identifier: MIT
#pragma once

// Crazy Jim's Daily Quest, Epic Quests and Biweekly Soul Quests, reached from
// his Telephone menu (life_goals.hpp). Rules from the historical server;
// addresses cite its functions. Stand-ins are marked [S], inferences [I].
// Per-player state lives in QuestState (quest_state.hpp).
namespace quests {
using life_goals::Goal;
constexpr int daily_page=-3, epic_page=-5, weekly_page=-29; // PhoneCall numbers (Telephone::Telephone @006f0b50)
constexpr uint16_t growtoken=1486, soul_stone=5202;

// ---------------------------------------------------------------- CRandom
// CRandom @004a4d30..004a5150: MT19937 with the old 69069 seeding
// (SetRandomSeed @004a50c0); RandomRange @004a5150 returns [a,b).
struct CRandom {
    std::array<uint32_t,624> mt{};
    int mti=625;
    void seed(uint32_t s) { mt[0]=s; for(int i=1;i<624;++i) mt[size_t(i)]=mt[size_t(i-1)]*69069u; mti=624; }
    uint32_t next() {
        static constexpr uint32_t mag[2]={0,0x9908b0dfu};
        if(mti>=624) {
            if(mti==625) seed(4357);
            int k=0;
            for(;k<227;++k) { const uint32_t y=(mt[size_t(k)]&0x80000000u)|(mt[size_t(k+1)]&0x7fffffffu); mt[size_t(k)]=mt[size_t(k+397)]^(y>>1)^mag[y&1]; }
            for(;k<623;++k) { const uint32_t y=(mt[size_t(k)]&0x80000000u)|(mt[size_t(k+1)]&0x7fffffffu); mt[size_t(k)]=mt[size_t(k-227)]^(y>>1)^mag[y&1]; }
            const uint32_t y=(mt[623]&0x80000000u)|(mt[0]&0x7fffffffu);
            mt[623]=mt[396]^(y>>1)^mag[y&1];
            mti=0;
        }
        uint32_t y=mt[size_t(mti++)];
        y^=y>>11; y^=(y<<7)&0x9d2c5680u; y^=(y<<15)&0xefc60000u; y^=y>>18;
        return y;
    }
    int range(int a,int b) { return b-a?int(next()%uint32_t(b-a))+a:a; }
};

// ---------------------------------------------------------------- catalog
struct Catalog {
    std::vector<uint16_t> flags, rarity;
    std::vector<uint8_t> actions;
    std::vector<std::pair<uint16_t,uint16_t>> ingredients;
    std::vector<std::string> names;
    size_t size() const { return names.size(); }
};
inline Catalog& catalog() { static Catalog c; return c; }

// Item ids the rules below name, with the historical names
// (item_definitions.txt). An id whose 5.63 name differs disables its rule.
struct Named { uint16_t id; const char* name; };
inline constexpr Named named[]={
    {growtoken,"Growtoken"},{soul_stone,"Soul Stone"},{1438,"Golden Pickaxe"},{2408,"Emerald Lock"},
    {1874,"Ring Of Force"},{1876,"Ring Of Winds"},{1904,"The One Ring"},{1932,"Fistful Of Rings"},
    {1986,"Gemini Ring"},{1996,"Ring of Wisdom"},{2970,"Ring Of Water"},{3174,"Ring Of Smithing"},
    {2592,"Legendary Katana"},{1782,"Dragon of Legend"},{1780,"Legendbot-009"},{1784,"Legendary Wings"},
    {3912,"Wool Scarf"},{2072,"Xenonite Crystal"},{2212,"Black Crystal Dragon"},{3812,"Octopus Head"},{3814,"Stonefish"},
};
inline std::set<uint16_t>& renamed() { static std::set<uint16_t> ids; return ids; }
inline bool known(uint16_t id) { return !renamed().count(id); }
inline void configure(const wire::Items& items) {
    auto& c=catalog();
    c.flags=items.flags; c.rarity=items.rarity; c.actions=items.actions; c.ingredients=items.ingredients; c.names=items.names;
    renamed().clear();
    auto lower=[](std::string t) { for(char& ch:t) ch=char(std::tolower(static_cast<unsigned char>(ch))); return t; };
    for(const auto& n:named)
        if(n.id>=c.size() || lower(c.names[n.id])!=lower(n.name)) renamed().insert(n.id);
}
inline std::string name(uint16_t id) {
    const auto& c=catalog();
    return id<c.size() && !c.names[id].empty()?c.names[id]:"item #"+std::to_string(id);
}

// IsValidItem(id, false) @00775c40: the reference's fixed id exclusions and
// rarity 999; a seed whose block is clothing (20), type 107 or seedless
// (flag 4) is refused, a block whose seed has no splice recipe is refused;
// then neither the seed's recipe nor the recipe of the checked record (the
// block for a seed, else the item itself) may use 611/2035/2037/4455, and
// that record may not carry flags 0x4000, 0x100 or 0x400.
// [I] The flag bits and action numbers keep their historical meaning in 5.63.
inline bool valid_item(const Catalog& c,int id) {
    if(id<0 || size_t(id)+1>=c.size()) return false; // [S] bounds; the reference indexes id+1 unchecked
    if(id==0x18b) return false;
    if(id>0x18b) {
        if(id>0xeb1) {
            if(id>0x118b) { if(id>=0x13a8 && id<=0x13b5) return false; }
            else if(id>=0x118a || id==0x1166 || id==0x1167) return false;
        } else if(id>=0xeb0 || id==0x3d4 || id==0x18d || id==0x262 || id==0xaa4 || id==0xaa5) return false;
    } else if(id>0x21) {
        if(id==0xe3 || id==0x70 || id==0x71 || id==0xf4 || id==0xf5) return false;
    } else if(id>=0x20 || id==0x12 || id==0x13 || (id<=9 && (id>=6 || id<=1))) return false;
    if(id>=0x1040 && id<=0x1045) return false;
    const auto u=size_t(id);
    if(c.rarity[u]==999) return false;
    auto bad=[](uint16_t v) { return v==611 || v==2035 || v==2037 || v==4455; };
    size_t record=u;
    if(c.actions[u]==19) {
        record=u-1;
        if(c.actions[record]==20 || c.actions[record]==107 || (c.flags[record]&0x4)) return false;
        if(bad(c.ingredients[u].first) || bad(c.ingredients[u].second)) return false;
    } else {
        const auto [s1,s2]=c.ingredients[u+1];
        if(!s1 || !s2 || bad(s1) || bad(s2)) return false;
    }
    const auto f=c.flags[record];
    if((f&0x4000) || bad(c.ingredients[record].first) || bad(c.ingredients[record].second) || (f&0x100) || (f&0x400))
        return false;
    return true;
}
// ItemInfoManager::GetRandomItemInRarityRange @00775f90: up to 10000 draws of
// RandomRange(2, item count); an item flagged 0x800 is folded onto the first
// two ids of its historical colour family; 16 when nothing fits.
inline int random_item(const Catalog& c,int low,int high,CRandom& r) {
    static constexpr std::pair<int,int> families[]={
        {0x246,10},{0x268,4},{0x272,0x18},{0x2e6,8},{0x322,0xc},{0x81a,0x78},{0x892,10},{0x8f4,10},{0x904,10},
        {0x910,10},{0x91c,10},{0xa58,0xc},{0xa64,0xc},{0xa7c,0xc},{0xa70,0xc},{0xafe,0x14},{0xb12,0x14},
        {0xdac,0xc},{0xd96,0x10},{0x12b0,8}};
    for(int tries=10000;tries>0;--tries) {
        int id=r.range(2,int(c.size()));
        if(id>=0 && size_t(id)<c.size() && (c.flags[size_t(id)]&0x800)) {
            const int odd=id%2;
            if((id>=0x10d4 && id<0x10d4+0xc) || (id>=0x4ea && id<0x4ea+0xe)) id=0x4ea+odd;
            else for(auto [base,span]:families) if(id>=base && id<base+span) { id=base+odd; break; }
        }
        if(id<0 || size_t(id)>=c.size()) continue;
        const int rarity=c.rarity[size_t(id)];
        if(rarity>=low && rarity<=high && valid_item(c,id)) return id;
    }
    return 16;
}

// ---------------------------------------------------------------- Daily Quest
// DailyQuestInfo @008e5060: seeded by the date (month*49 + day + year*381),
// a rarity 2-30 item (x200), a rarity 31-100 item and its count
// (100-rarity)*32/70 + RandomRange(-5,5), clamped to 1..40.
struct Daily { int first=16, second=16, count=1; };
inline Daily daily_info(int month,int day,int year,const Catalog& c=catalog()) {
    Daily d;
    if(c.size()<3) return d;
    CRandom r; r.seed(uint32_t(month*49+day+year*381));
    d.first=random_item(c,2,30,r);
    d.second=random_item(c,31,100,r);
    const int base=(100-int(c.rarity[size_t(d.second)]))*32/70;
    d.count=base+r.range(-5,5);
    if(d.count>40) d.count=40;
    else if(d.count<=0) d.count=1;
    return d;
}
// GetDateAndTime @004b2100 reads the server's local time. [I] This server's
// day boundary is UTC midnight (daily_bonus::day), so the date is UTC too.
inline Daily daily_today(std::time_t now=std::time(nullptr)) {
    const std::tm t=*std::gmtime(&now);
    return daily_info(t.tm_mon+1,t.tm_mday,t.tm_year+1900);
}
inline bool daily_done(const Session& s,int64_t today) { return s.progress.quests.daily_done_day==today; }
struct Page { std::string body, console; };
// Telephone::GenerateDailyQuestPage @006ecdd0.
inline Page daily_text(const Session& s,const Daily& d,bool done) {
    Page p;
    if(done) {
        p.body="add_textbox|You've already completed my Daily Quest for today! Call me back after midnight to hear about my next cravings.|left|\n";
        return p;
    }
    const auto a=uint16_t(d.first), b=uint16_t(d.second);
    p.body="add_textbox|I guess some people call me Crazy Jim because I'm a bit of a hoarder. But I'm very particular about what I want! And today, what I want is this:|left|\n"
        "add_label_with_icon|small|`2200 "+name(a)+"|left|"+std::to_string(a)+"|\n"
        "add_smalltext|and|left|\n"
        "add_label_with_icon|small|`2"+std::to_string(d.count)+" "+name(b)+"|left|"+std::to_string(b)+"|\n"
        "add_spacer|small|\n"
        "add_smalltext|You shove all that through the phone (it works, I've tried it), and I will hand you one of the `2Growtokens`` from my personal collection!  But hurry, this offer is only good until midnight, and only one `2Growtoken`` per person!|left|\n"
        "add_spacer|small|\n";
    const auto have_a=s.inventory.quantity(a), have_b=s.inventory.quantity(b);
    p.body+="add_smalltext|`6(You have "+std::to_string(have_a)+" "+name(a)+" and "+std::to_string(have_b)+" "+name(b)+")``|left|\n";
    if(have_a>=200 && int(have_b)>=d.count) p.body+="add_button|turnin|Turn in items|noflags|0|0|\n";
    p.console="The Daily Quest requires 200 "+name(a)+" and "+std::to_string(d.count)+" "+name(b)+".";
    return p;
}
inline bool room_for(const Session& s,uint16_t id) { auto copy=s.inventory; return copy.add(id,1); }
// HandleCallClick @006f5360, page -3 button "turnin".
struct TurnIn { std::string bubble, console; bool paid=false; };
inline TurnIn daily_turn_in(Session& s,const Daily& d,int64_t today) {
    TurnIn t;
    if(daily_done(s,today)) { t.bubble="You've already done today's Quest!"; return t; }
    if(!known(growtoken) || !room_for(s,growtoken)) { t.bubble="I can't carry another Growtoken!"; return t; }
    const auto a=uint16_t(d.first), b=uint16_t(d.second);
    if(s.inventory.quantity(a)<200 || int(s.inventory.quantity(b))<d.count) return t; // nothing happens
    s.inventory.remove(a,200);
    s.inventory.remove(b,unsigned(d.count));
    s.inventory.add(growtoken,1);
    s.progress.quests.daily_done_day=today;
    t.paid=true;
    t.console="[`6You jammed 200 "+name(a)+" and "+std::to_string(d.count)+" "+name(b)
        +" into the phone, and a `2Growtoken`` popped out!``]";
    t.bubble="Thanks, pardner! Have a `2Growtoken``!";
    return t;
}

// ---------------------------------------------------------------- Epic Quests
// gEpicQuestText, filled by InitCrazyJim @00705670; GetEpicQuestText @006fdf80.
inline constexpr const char* epic_text[33]={
    "None","Catch a Perfect Stonefish","Sew a Wool Scarf","Lock a world with an Emerald Lock","Discover the Truth",
    "Plant a Wizard's Staff Tree","Forge an Iron Buckle","Dress up as Locke","Own a Top-10 Rated world",
    "Achieve 100% Awesomeness","Complete a Massive Trauma surgery","Craft a Xenonite Crystal","Hatch a Black Crystal Dragon",
    "Beat a Blanket Cape out of a Supervillain","Find a Topaz Block in a Golden Treasure Hoard",
    "Buy a Riding Bumblebee or Riding Raven in the Gem Shop","Buy a Golden Pickaxe for Growtokens",
    "Buy the Phlogiston for Pet Trainer Medals","Collect all 4 treasures in Valhowla",
    "Get a Ghost Charm from a Spirit Storage explosion","Get a Teddy Bear from an Awkward Friendly Unicorn",
    "Compact a dress into a Mystery Dress",
    "In a world you own, combust a stack of 200 Highly Combustible Boxes you earned","Catch an Octopus Head",
    "Complete the Growtopian Of The Year achievement","Splice a Weather Machine - Comet","Win 200 Carnival Games",
    "Buy a Diamond Dragon from Locke","Win World Of The Day or Video Of The Week",
    "Have all Ringmaster Rings in your inventory","Level up to level 100",
    "Hold 3 different Legendary items in your inventory","Complete all achievements"};
inline std::string epic_quest_text(int n) { return n>=1 && n<=32?epic_text[n]:"???"; }
inline uint32_t epic_bit(int n) { return n>=1 && n<=32?uint32_t(1)<<(n-1):0; }
// Telephone::GenerateEpicQuestPage @006eb6b0.
inline std::string epic_text_page(uint32_t done) {
    std::string out="add_textbox|Epic Quests are the ultimate goals in Growtopia. It will take you thousands of hours and absolute dedication to complete all. But if you can complete all of these - while maintaining a `2clean record`` of behavior - we'll make you your own original in-game item! Click below to learn more.|left|\n"
        "add_url_button|urlstuff|`2Rules & Regulations``|noflags|http://growtopiagame.com/epicquests.php|Open the Rules webpage in your browser?|0|0|\n";
    out+=done?"add_textbox|Uncompleted:|left|\n":"add_textbox|Epic Quests:|left|\n";
    for(int n=1;n<=32;++n) if(!(done&epic_bit(n))) out+="add_label_with_icon|small|`3"+epic_quest_text(n)+"``|left|482|\n";
    if(done) {
        out+="add_textbox|Completed:|left|\n";
        for(int n=1;n<=32;++n) if(done&epic_bit(n)) out+="add_label_with_icon|small|`9"+epic_quest_text(n)+"``|left|3764|\n";
    }
    return out;
}
// GetEpicQuestCredit @006ffd70 (always called with announce=true): sets the
// bit once; notification, world message and log.
inline bool credit(QuestState& q,int n) {
    const auto bit=epic_bit(n);
    if(!bit || (q.epic&bit)) return false;
    q.epic|=bit;
    return true;
}
inline void epic(ENetPeer* peer,Session& s,int n) {
    if(!credit(s.progress.quests,n)) return;
    const auto text=epic_quest_text(n);
    if(peer) side::notify(peer,"COMPLETED: "+text,"audio/achievement.wav","interface/large/epic.rttex");
    // World field 0x264 is 1 only for EXIT (GameWorld::InitWorld @005ad350), which has no players here.
    side::world_say(safe_name(s.name)+" just completed the `9Epic Quest`` \""+text+"\"!!");
    log(printable(s.name)+" did epic quest "+text);
}
// RetroactiveEpicQuests @006fdfd0 (GameWorld::AddClient). Quest 28 reads
// the World Of The Day / Video Of The Week settings bits 0x200000/0x400000
// (rankings.hpp). The fifth Legendary source is the title bit 0x80000.
inline std::vector<int> retroactive_due(const Session& s) {
    std::vector<int> due;
    const auto& inv=s.inventory;
    auto has=[&](uint16_t id) { return known(id) && inv.quantity(id)>0; };
    if(s.progress.achievements[70]==achievements::earned) due.push_back(24);
    if(has(1874) && has(1876) && has(1904) && has(1932) && has(1986) && has(1996) && has(2970) && has(3174)) due.push_back(29);
    if(has(1438)) due.push_back(16);
    if(rankings::won(s)) due.push_back(28);
    const int legendary=int(has(2592))+int(has(1782))+int(has(1780))+int(has(1784))+int(s.progress.quests.legend);
    if(legendary>2) due.push_back(31);
    bool all=true;
    for(auto value:s.progress.achievements) all&=value==achievements::earned;
    if(all) due.push_back(32);
    return due;
}

// ---------------------------------------------------------------- Biweekly Soul Quests
// CreateWeeklyGoals @00704420: three lists; row 0 of each is a placeholder
// never handed out (selection is RandomRange(1, size)).
inline constexpr Goal weekly1[]={
    {5,4800,0,0,0,""},{5,4800,0,0,0,""},{4,2000,0,0,0,""},{2,1000,0,0,0,""},{3,10000,0,0,0,""},{8,2000,0,0,0,""}};
inline constexpr Goal weekly2[]={
    {1,80,0,0,0,""},{1,80,0,0,0,""},{7,100,0,0,0,""},{9,8,0,0,0,""},{11,6,0,0,0,""},{12,13,0,0,0,""},{14,200,0,0,0,""},
    {15,10,0,0,0,""},{16,100,0,0,0,""},{19,3,0,0,0,""},{20,100,0,0,0,""},{24,4,0,0,0,""}};
inline constexpr Goal weekly3[]={
    {6,3,0,0,0,""},{6,3,0,0,0,""},{6,3,0,0,0,""},{6,3,0,0,0,""},{6,3,0,0,0,""},{6,3,0,0,0,""},{6,3,0,0,0,""},{6,3,0,0,0,""},
    {6,3,0,0,0,""},{17,15,0,0,0,""},{18,3,0,0,0,""},{13,5,0,0,0,""},{13,5,0,0,0,""},{13,5,0,0,0,""},
    {25,5,0,0,0,""},{25,5,0,0,0,""},{25,5,0,0,0,""},{25,5,0,0,0,""},{21,3,0,0,0,""},{21,3,0,0,0,""},{21,3,0,0,0,""}};
inline size_t weekly_size(unsigned slot) {
    return slot==0?std::size(weekly1):slot==1?std::size(weekly2):std::size(weekly3);
}
// GetCrazyJimWeeklyGoal @00700620: out-of-range indexes give row 0.
inline const Goal& weekly_goal(int index,unsigned slot) {
    const Goal* list=slot==0?weekly1:slot==1?weekly2:weekly3;
    return index>=0 && size_t(index)<weekly_size(slot)?list[index]:list[0];
}
// Telephone::GetWeeklyQuestDuation @006eba50 (14 days), GetWeeklyQuestOffset
// @006eba60 (3 days): period = (time + offset) / duration.
constexpr int64_t weekly_duration=0x127500, weekly_offset=0x3f480;
inline int32_t period(int64_t now) { return int32_t((now+weekly_offset)/weekly_duration); }
inline uint32_t reset_in(int64_t now) { return uint32_t((int64_t(period(now))+1)*weekly_duration-(now+weekly_offset)); }
inline std::mt19937& rng() { static std::mt19937 r{std::random_device{}()}; return r; }
// LoadUpCrazyJimWeeklyGoalsForPlayer @00700460: an empty slot, or an index
// above the list size, gets RandomRange(1, size).
inline void load_weekly(QuestState& q,std::mt19937& r) {
    for(unsigned slot=0;slot<3;++slot) {
        const auto index=q.weekly[slot]&0x1fff, n=uint32_t(weekly_size(slot));
        if(index>n || index==0) q.weekly[slot]=1+uint32_t(r()%(n-1));
    }
}
inline int64_t weekly_progress(const Session& s,unsigned slot) {
    const auto v=s.progress.quests.weekly[slot];
    const auto& g=weekly_goal(int(v&0x1fff),slot);
    if(g.type==life_goals::bring) return s.inventory.quantity(g.item); // BRING counts the held stack
    return int64_t(v>>13);
}
// Telephone::GenerateWeeklyGoalsPage @006edaf0, button "default". A new
// period clears the slots and the reward flag first.
inline std::string weekly_text(Session& s,int64_t now,std::mt19937& r=rng()) {
    auto& q=s.progress.quests;
    const auto current=period(now);
    const auto reset="add_textbox|Biweekly Soul Quests will reset in "+playmod_manager::time_left(reset_in(now))+"|left|\n";
    if(current==q.weekly_period && q.weekly_done)
        return "add_textbox|You've already completed my Biweekly Soul Quests! Call me back soon.|left|\n"+reset;
    if(current!=q.weekly_period) { q.weekly_done=false; q.weekly_period=current; q.weekly={0,0,0}; }
    load_weekly(q,r);
    std::string out="add_textbox|I guess some people call me Crazy Jim because I'm a bit of a hoarder. But I'm very particular about what I want! And today, what I want is this:|left|\n"
        "add_spacer|small|\n";
    int finished=0;
    for(unsigned slot=0;slot<3;++slot) {
        const auto& g=weekly_goal(int(q.weekly[slot]&0x1fff),slot);
        const auto progress=weekly_progress(s,slot);
        std::string tail;
        if(progress<int64_t(g.amount)) tail=" ("+std::to_string(progress)+"/"+std::to_string(g.amount)+")";
        else { tail=" `2(OK!)``"; ++finished; }
        out+="add_textbox|- "+life_goals::describe(g)+tail+"|left|\n";
    }
    if(finished==3) {
        out+="add_spacer|small|\n";
        out+=s.inventory.quantity(soul_stone)<200?"add_button|completegoals|Finish Goals|noflags|0|0|\n"
            :"add_textbox|Sorry friend, you're already carrying the maximum amount of soul stones. Use some up then come back and see me, but hurry before the quest resets!|left|\n";
    }
    return out+"add_spacer|small|\n"
        "add_smalltext|You shove all that through the phone (it works, I've tried it), and I will hand you one of the `5Soul Stones`` from my personal collection! But hurry, this offer is only available during the Biweekly Soul Quests, and only one `5Soul Stone`` per person!|left|\n"
        "add_spacer|small|\n"+reset+"add_spacer|small|\n";
}
// Button "completegoals": all three goals finished in the current period;
// BRING goals take their items, the reward is one Soul Stone (thrown to the
// player) and the period is marked done. The dialog closes.
// [S] The reference does not re-check the done flag here; a repeated reply
// is refused like a wrong period ("Is somebody hacking this?").
inline bool weekly_complete(Session& s,int64_t now) {
    auto& q=s.progress.quests;
    if(period(now)!=q.weekly_period || q.weekly_done) { log("Is somebody hacking this?"); return false; }
    for(unsigned slot=0;slot<3;++slot)
        if(weekly_progress(s,slot)<int64_t(weekly_goal(int(q.weekly[slot]&0x1fff),slot).amount)) {
            log("Is somebody hacking this?"); return false;
        }
    for(unsigned slot=0;slot<3;++slot) {
        const auto& g=weekly_goal(int(q.weekly[slot]&0x1fff),slot);
        if(g.type==life_goals::bring) s.inventory.remove(g.item,g.amount);
    }
    if(known(soul_stone)) s.inventory.add(soul_stone,1); // [I] ModItemNetworked; a full stack takes nothing
    q.weekly_done=true;
    log("[track] [SOULSTONE_EARNED]");
    return true;
}
// EarnCrazyJimWeeklyProgress @00702f50 via EarnQuestProgress @008ae510:
// only once the player has opened the current period's page.
inline life_goals::Earned weekly_earn(QuestState& q,unsigned type,int64_t n,int64_t now) {
    life_goals::Earned out;
    if(period(now)!=q.weekly_period) return out;
    if(type>=3 && type<=5 && n==999) return out;
    for(unsigned slot=0;slot<3;++slot) {
        const auto index=q.weekly[slot]&0x1fff;
        if(!index) continue;
        const auto& g=weekly_goal(int(index),slot);
        const int64_t old=q.weekly[slot]>>13;
        if(g.type!=type || old>=int64_t(g.amount)) continue;
        const int64_t now_progress=n<0 && -n>old?0:old+n;
        q.weekly[slot]=uint32_t(index)|uint32_t(std::min<int64_t>(now_progress,0x7ffff)<<13);
        const auto desc=life_goals::describe(g);
        if(now_progress>=int64_t(g.amount)) out.bubble="`9Biweekly Goal \"`2"+desc+"``\" is complete! Go call Crazy Jim!``";
        else {
            const auto before=old*100/g.amount, after=now_progress*100/g.amount;
            if(before<90 && after/10>before/10)
                out.lines.push_back("`9Biweekly Goal \"`2"+desc+"``\" is "+std::to_string(after)+"% complete!``");
        }
    }
    return out;
}

// ---------------------------------------------------------------- hooks
} namespace legendary { inline void earn(ENetPeer*,Session&,unsigned,int64_t); } namespace quests {
inline void earn(ENetPeer* peer,Session& s,unsigned type,int64_t n) {
    legendary::earn(peer,s,type,n); // EarnLegendaryQuestProgress, EarnRingQuestProgress
    const auto e=weekly_earn(s.progress.quests,type,n,int64_t(std::time(nullptr)));
    for(const auto& line:e.lines) say(peer,line);
    if(!e.bubble.empty())
        call(peer,{wire::Variant::str("OnTalkBubble"),wire::Variant::sint(int32_t(s.id)),wire::Variant::str(e.bubble),
                   wire::Variant::sint(0),wire::Variant::sint(1)});
}
// Telephone::MakeTelephonePage @006fb480 for PhoneCall types 1, 3 and 11:
// header, generated text, the "Back" choice (to 12345), Hang Up.
inline std::string page(const std::string& title,int x,int y,int number,const std::string& body) {
    return life_goals::page_head(title,life_goals::jim_icon,x,y,number)+body+life_goals::choice(0,"Back")+life_goals::hang_up();
}
inline bool open(ENetPeer* peer,Session& s,int number,int x,int y) {
    if(number==daily_page) {
        const auto today=daily_bonus::day();
        const auto p=daily_text(s,daily_today(),daily_done(s,today));
        if(!p.console.empty()) say(peer,p.console);
        life_goals::show(peer,page("Crazy Jim's Daily Quest",x,y,number,p.body));
        return true;
    }
    if(number==epic_page) { life_goals::show(peer,page("Crazy Jim's Epic Quests",x,y,number,epic_text_page(s.progress.quests.epic))); return true; }
    if(number==weekly_page) {
        life_goals::show(peer,page("Crazy Jim's Soul Stone Quest",x,y,number,weekly_text(s,int64_t(std::time(nullptr)))));
        return true;
    }
    return false;
}
// HandleCallClick @006f5360: "turnin" on page -3, any button on page -29.
inline bool reply(ENetPeer* peer,Session& s,int num,const std::string& button,size_t phone) {
    if(button.rfind("chc",0)==0) return false;
    if(num==daily_page && button=="turnin") {
        const auto t=daily_turn_in(s,daily_today(),daily_bonus::day());
        if(t.paid) {
            side::send_inventory(peer,s);
            say(peer,t.console);
            broadcast_target(s.id,{wire::Variant::str("OnPlayPositioned"),wire::Variant::str("audio/piano_nice.wav")});
            life_goals::earn(peer,s,life_goals::tokens,1);
            const auto d=daily_today();
            throws::to_tile(s,phone,uint16_t(d.first),200);
            throws::to_tile(s,phone,uint16_t(d.second),unsigned(d.count),300);
            throws::from_tile(s,phone,growtoken,1,600);
            log("DAILY: "+printable(s.name)+" -200 "+name(uint16_t(d.first))+", -"+std::to_string(d.count)+" "
                +name(uint16_t(d.second))+", +1 Token ("+travel::world()+")");
        }
        if(!t.bubble.empty()) side::bubble(peer,s.id,t.bubble);
        return true;
    }
    if(num==weekly_page) {
        // The generated text is discarded: a finished claim closes the dialog.
        if(button=="completegoals" && weekly_complete(s,int64_t(std::time(nullptr)))) side::send_inventory(peer,s);
        return true;
    }
    return false;
}
inline void on_join(ENetPeer* peer,Session& s) { for(int n:retroactive_due(s)) epic(peer,s,n); }
// Lock a world with an Emerald Lock (OnTryingToUseALockOnSomething @005ae3a0).
inline void after_result(ENetPeer* peer,Session& s,const gameplay::Result& r) {
    // GameWorld::OnTryingToUseASeedOnSomething @005a5400: the splice grows Weather Machine - Comet (2046).
    const std::string comet=" result=2047";
    if(r.event.rfind("SPLICE ",0)==0 && r.event.size()>comet.size()
       && !r.event.compare(r.event.size()-comet.size(),comet.size(),comet)) epic(peer,s,25);
    if(r.event.rfind("PLACE world lock",0)!=0 || !known(2408)) return;
    const auto lock=room().game.world_lock();
    if(lock && room().game.foreground[*lock]==2408) epic(peer,s,3);
}
// ClientStore::OnPurchaseItem @005e2c30: riding_bee / riding_raven give
// quest 15, golden_axe (Golden Pickaxe for Growtokens) quest 16.
inline void bought(ENetPeer* peer,Session& s,const std::string& code) {
    if(code=="riding_bee" || code=="riding_raven") epic(peer,s,15);
    else if(code=="golden_axe") epic(peer,s,16);
}
inline std::string dropped() {
    std::string out;
    for(auto id:renamed()) out+=" quest-item:"+std::to_string(id);
    return out;
}
} // namespace quests

// ClientFishing::CatchOfTheDay @007c3e50: the comet and the holidays have their
// own fish, any other day is seeded by the date (@004744ca).
inline uint16_t fishing::catch_of_the_day(int64_t day) {
    if(holidays::active(holidays::comet)) return 3440;
    switch(holidays::legacy) {
        case 3: return 3436; case 2: return 3434; case 5: return 3550; case 12: return 3620; case 6: return 3746; case 7: return 5100;
        default: break;
    }
    const auto now=std::time_t(day*86400);
    const std::tm t=*std::gmtime(&now);
    quests::CRandom r; r.seed(uint32_t((t.tm_mon+1)*47+t.tm_mday+(t.tm_year+1900)*379));
    const int roll=r.range(0,100);
    if(roll<=9) { const uint16_t rare[]={3438,3544,3820}; return rare[r.range(0,3)]; }
    const uint16_t common[]={3024,3000,3026,3030,3032,3034,3036};
    const int last[]={20,31,42,53,64,75,86};
    for(int i=0;i<7;++i) if(roll<=last[i]) return common[i];
    return 3038;
}
