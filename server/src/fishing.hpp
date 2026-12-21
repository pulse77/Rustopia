// SPDX-License-Identifier: MIT
#pragma once
// Rod fishing: ClientFishing::StartFishing @007c39e0, Update @007c3c00,
// PunchedWhileFishing @007cb6c0, TryToCatch @007c9330, ChooseItem @007c7670,
// QuitFishing @007c3ae0, CatchOfTheDay @007c3e50, fish table @007c79d0;
// IsFishingRod @007757a0, IsBait @007757d0, FishMaxSize @007c3900.
// See docs/research/server-parity/side-systems.md ("Fishing and Lobster Traps").

namespace fishing {
inline bool is_rod(uint16_t id) { return id==2912 || id==3040 || id==3008 || id==3010 || id==3100; }
struct Bait { uint16_t item; uint16_t mask; int max; };
inline const Bait baits[]={
    {2914,0x01,10},{3012,0x02,25},{3014,0x04,50},{3016,0x08,100},{3018,0x10,200},{3020,0x20,200},
    {3098,0x40,200},{4246,0x40,20},{4248,0x40,100},{3218,0x80,200},{3432,0,200}};
inline const Bait* bait(uint16_t id) {
    for(const auto& b:baits) if(b.item==id) return &b;
    return nullptr;
}
struct Fish { uint16_t item; int min, max; uint16_t mask; };
inline const Fish table[]={
    {846,1,1,0x1f},{344,1,1,0x1f},{444,1,1,0x0e},{3008,150,200,0x10},{3184,100,200,0x1f},{3448,190,200,0x1c},
    {3810,190,200,0x1c},{3012,1,1,0x01},{3014,1,1,0x02},{3016,1,1,0x04},{3018,1,1,0x08},{1520,1,1,0x34},
    {1522,1,1,0x38},{1542,1,1,0x2c},{3022,1,1,0x32},{3028,1,1,0x23},{3024,100,200,0x30},{3000,1,15,0x27},
    {3026,5,30,0x2c},{3030,10,50,0x26},{3032,15,90,0x3c},{3034,10,120,0x31},{3036,20,160,0x3a},{3038,1,70,0x2f},
    {3814,20,160,0x22c},{4958,20,200,0x30},{3092,30,200,0x40},{3094,1,200,0x40},{3096,1,200,0x40},{1208,1,1,0x40},
    {1992,5,200,0x40},{1198,10,200,0x40},{1200,15,200,0x40},{1220,50,200,0x40},{1202,25,200,0x40},{1238,30,200,0x40},
    {3222,20,120,0x80},{3220,1,200,0x80},{3224,1,150,0x80},{3226,15,180,0x80},{3228,1,1,0x80},{1360,1,1,0x80},
    {3204,1,1,0x80},
    {3434,1,150,0},{3436,1,150,0},{3438,1,150,0},{3440,1,150,0},{3544,1,150,0},{3550,1,150,0},{3620,1,150,0},
    {3746,1,150,0},{3820,1,150,0},{5100,1,150,0},
    {3450,20,150,0x100},{3452,1,100,0x100},{3454,100,200,0x100},{3456,30,100,0x100},{3458,1,50,0x100},
    {3460,1,200,0x100},{3464,150,200,0x100},{3812,190,200,0x100},{4760,200,200,0x100}};
inline const Fish* fish(uint16_t id) {
    for(const auto& f:table) if(f.item==id) return &f;
    return nullptr;
}
// Fish records in items.dat carry item type 64; their stack count is the weight.
inline bool counts_weight(uint16_t id) { return side::item_action(id)==64; }

struct Catch { uint16_t item=0; int weight=1; bool enormous=false; };
inline uint16_t catch_of_the_day(int64_t day); // quests.hpp, which has CRandom
// ChooseItem: candidates whose mask intersects the bait mask and whose minimum
// fits the bait's maximum, uniform pick, weight RandomRange(1, min(max, bait max)),
// which never gives the upper bound; the Goldenrod's extra quarter can reach it.
// Mask 0x200 (Stonefish) bites only in front of Dark Cave Background (3556).
inline Catch choose(uint16_t bait_id,uint16_t rod,std::mt19937& rng,int64_t day,uint16_t background=0) {
    auto roll=[&](int n){ return n<=0?0:int(rng()%unsigned(n)); };
    Catch c;
    const auto* b=bait(bait_id);
    if(!b) { c.item=846; return c; } // invalid bait falls back to item 846 x1
    if(bait_id==3432) {
        // TryToCatch @007ca958: RandomRange(1, max*125/100), at most 200.
        c.item=catch_of_the_day(day);
        const auto* f=counts_weight(c.item)?fish(c.item):nullptr;
        c.weight=std::min(200,1+roll((f?f->max:1)*125/100-1));
        c.enormous=f && c.weight>f->max;
        return c;
    }
    std::vector<const Fish*> candidates;
    for(const auto& f:table) if((f.mask&b->mask) && f.min<=b->max && (!(f.mask&0x200) || background==3556)) candidates.push_back(&f);
    if(candidates.empty()) { c.item=846; return c; }
    const auto* f=candidates[size_t(roll(int(candidates.size())))];
    c.item=f->item;
    if(!counts_weight(c.item)) return c;
    const int limit=std::min(f->max,b->max);
    c.weight=1+roll(limit-1);
    if(rod==3040) c.weight=std::min(limit,c.weight*5/4);
    if(bait_id!=3020 && c.weight>100 && roll(100)==0) { c.item=3020; c.weight=1; }
    return c;
}
inline std::string caught_text(const Catch& c) {
    if(!counts_weight(c.item)) return "You caught a `2"+side::item_name(c.item)+"!``";
    return std::string(c.enormous?"You caught an `2enormous ":"You caught a `2")+std::to_string(c.weight)+" lb. "+side::item_name(c.item)+"!``";
}
struct State {
    std::string world; size_t tile=0; float x=0, y=0;
    uint16_t bait=0, rod=0;
    uint64_t bite=0; bool bite_shown=false;
};
inline std::map<uint32_t,State> active; // by connection id
// StartFishing: bite after RandomRange(3000,30000) ms, halved with rod 3010.
inline uint64_t bite_time(uint64_t now,uint16_t rod,std::mt19937& rng) {
    uint64_t wait=3000+rng()%27000;
    if(rod==3010) wait/=2;
    return now+wait;
}
// TryToCatch window: bite .. bite+1500 ms (3000 ms with rod 3008).
inline bool in_window(const State& f,uint64_t now) {
    return now>=f.bite && now<=f.bite+(f.rod==3008?3000:1500);
}
} // namespace fishing
