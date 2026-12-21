// SPDX-License-Identifier: MIT
#pragma once
// Lobster Trap (tile 3448): ClientFishing::BaitLobsterTrap @007c3ed0 and
// PunchedLobsterTrap @007c4fd0. The bait and growth live in memory per world
// and tile (TileExtra +0x34 and growth in the reference); they are not saved.

namespace lobster {
constexpr uint16_t trap=3448;
constexpr uint16_t fancy_bait=3432, candy_bait=3218, fallback_item=846;
constexpr int64_t ready_s=259200, window_s=172800;   // 72 h to ripen, 48 h to collect
constexpr int start_growth_max=233280;                // RandomRange(0, 233280)
struct Trap { uint16_t bait=0; int64_t growth_base=0, baited_at=0; };
inline std::map<std::string,std::map<size_t,Trap>> traps;
inline int64_t growth(const Trap& t,int64_t now) { return t.growth_base+std::max<int64_t>(0,now-t.baited_at); }

// BaitLobsterTrap refusals, in order. Empty means bait accepted.
struct Bait { std::string message; bool ok=false; };
inline Bait bait(const Trap& t,uint16_t bait_id,bool access,bool in_water,bool floor_below,unsigned have,
                 const std::function<std::string(uint16_t)>& name) {
    if(bait_id==fancy_bait) return {"That bait is too fancy for lobsters!"};
    if(bait_id==candy_bait) return {"Lobsters don't eat candy!"};
    if(!access) return {"That's not your Lobster Trap!"};
    if(!in_water) return {"You won't catch a lobster on land..."};
    if(!floor_below) return {"Lobsters don't swim. Put your trap on the floor!"};
    if(t.bait) return {"That trap is already baited with 5 "+name(t.bait)+"!"};
    if(have<5) return {"You need 5 bait to bait a Lobster Trap!"};
    return {"You baited the trap with 5 "+name(bait_id)+"!",true};
}
// Weight limit by bait and the depth tier below. Wiggly Worm and the minor
// bait get the smallest limit, Whizmo Gizmo always 200, other bait none.
inline int limit(uint16_t bait_id,int tier) {
    static const int tiers[3][5]={{10,30,50,80,100},{15,45,75,120,150},{20,60,100,160,200}};
    const int* row=tiers[std::clamp(tier,0,2)];
    switch(bait_id) {
        case 4246: case 2914: return row[0];
        case 3012: return row[1];
        case 3014: return row[2];
        case 4248: case 3016: return row[3];
        case 3018: case 3098: case 3218: return row[4];
        case 3020: return 200;
        default: return 0;
    }
}
// Depth tier from the water flags of the tiles above the trap: y-1 dry -> no
// catch (-1); y-2 dry -> tier 0; y-3 outside the map -> tier 1; y-3 water ->
// tier 2, else tier 1.
inline int tier(bool above1,bool above2,bool above3_exists,bool above3) {
    if(!above1) return -1;
    if(!above2) return 0;
    if(!above3_exists) return 1;
    return above3?2:1;
}
struct Catch { uint16_t item=fallback_item; int amount=1; int weight=1; };
// Uniform pick among lobster-trap fishables (mask 0x100) whose minimum fits
// the limit; weight RandomRange(1, min(max, limit)) raised to the minimum for
// fish (item type 64), otherwise one item. No candidates: 1 Seaweed (logged).
template<class R> inline Catch choose(int cap,R&& random_range,const std::function<bool(uint16_t)>& is_fish) {
    std::vector<const fishing::Fish*> candidates;
    for(const auto& f:fishing::table) if((f.mask&0x100) && f.min<=cap) candidates.push_back(&f);
    Catch c;
    if(candidates.empty()) { log("Lob trap with invalid bait ("+std::to_string(cap)+")?"); return c; }
    const auto* f=candidates[size_t(random_range(0,int(candidates.size())))];
    c.item=f->item;
    c.weight=random_range(1,std::min(f->max,cap));
    if(is_fish(c.item)) { c.weight=std::max(c.weight,f->min); c.amount=c.weight; }
    else { c.amount=1; c.weight=1; }
    return c;
}
// Catch text: "`9Your trap caught a " + weight + name. The joiners (0x9421d3,
// 0x942fcd) were not recovered: " lb. " and "!``" are stand-ins.
inline std::string caught_text(const Catch& c,bool fish,const std::string& name,bool bonus) {
    const std::string body=fish?std::to_string(c.weight)+" lb. "+name:name;
    return (bonus?"`8Bonus:`` `w":"`9Your trap caught a ")+body+"!``";
}
} // namespace lobster
