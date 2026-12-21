// SPDX-License-Identifier: MIT
// Blocks and providers with their own prize tables (Locke's Mystery Box, the Golden
// Treasure Hoard, Deep Iron, the Awkward Friendly Unicorn and others), the hidden
// Wizard's Staff and Shifting Scroll splices, the "I knew it!!" door, and the crystal
// tile data. Rules cite the historical server export.
#pragma once
namespace item_effects { extern const Session* actor; }
namespace hoards {
using namespace displays;
using Row=gameplay::World::Weighted;
constexpr uint16_t locke_box=2478, golden_hoard=3604, deep_iron=3608, deep_iron_ore=3610, topaz_block=3606;
constexpr uint16_t unicorn=1636, teddy_bear=2582, science_station=928, cow=866, atm=1008, shears=3914, wool=3890, crystal_gate=2274, illuminati=3916;
constexpr uint16_t staff_seed=2867, scroll_seed=2917, starseed=2035;
inline const std::pair<uint16_t,const char*> hoard_names[]={
    {locke_box,"Locke's Mystery Box"},{golden_hoard,"Golden Treasure Hoard"},{deep_iron,"Deep Iron"},{deep_iron_ore,"Deep Iron Ore"},
    {topaz_block,"Topaz Block"},{unicorn,"Awkward Friendly Unicorn"},{teddy_bear,"Teddy Bear"},{science_station,"Science Station"},{cow,"Cow"},
    {atm,"ATM Machine"},{shears,"Sheep Shears"},{wool,"Wool"},{crystal_gate,"Crystal Gate"},{illuminati,"Illuminati Stone"},
    {staff_seed,"Wizard's Staff Seed"},{scroll_seed,"Shifting Scroll Seed"},{starseed,"Starseed"},{189,"Poppy Seed"},{53,"Wooden Background Seed"},
    {1322,"Cliffside"},{1630,"Lava Cube"},{3906,"Code Block: Charlie"},{2466,"Pencil Mustache"},{2468,"Distinguished Grey Hair"},
    {2470,"Pink Fedora"},{2472,"Pink Suitcoat"},{2474,"Fancy Pants"},{3758,"B.O.O. Sign"},{3574,"Spelunker's Headlamp"},{828,"Ruby Block"},
    {826,"Emerald Block"},{262,"Crystal Block"},{2812,"Sapphire Block"},{3582,"Golden Cave Crystal"},{2002,"Golden Apple"},{2914,"Wiggly Worm"},
    {3012,"Shiny Flashy Thing"},{3014,"Salmon Eggs"},{3016,"Fishing Fly"},{3018,"Shrimp Lure"},{3198,"Gift of the Unicorn"},
};
inline unsigned verify_names(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& [id,name]:hoard_names)
        if(id>=names.size() || names[id]!=name) { log(std::string("CATALOG hoard id ")+std::to_string(id)+" is not "+name); ++bad; }
    return bad;
}
inline constexpr Row locke_rows[]={{2472,10},{2470,10},{2474,10},{2466,10},{2468,10},{2,500},{3758,10}};                       // LockesMysteryBox @008d05c0
inline constexpr Row hoard_rows[]={{112,200},{3574,200},{828,200},{golden_hoard,100},{3582,100},{262,100},{826,100},{2812,100},
    {topaz_block,100},{2002,1}};                                                                                              // TreasureHoard @005f2210
inline constexpr Row unicorn_rows[]={{308,1000},{306,1000},{360,1000},{728,1000},{1646,400},{1644,200},{1642,200},{1638,10},{1640,10},
    {teddy_bear,10},{2966,1000},{3198,5},{3524,100}};                                                                         // 0059cc00
inline constexpr Row bait_rows[]={{2914,500},{3012,400},{3014,300},{3016,200},{3018,100}};
// GetRandomItem(-1,1,70) @005dee80: any valid item, seeds included, of rarity 1..70.
inline uint16_t common_item() {
    const auto& c=quests::catalog();
    std::vector<uint16_t> pool;
    for(size_t i=0;i<c.size();++i)
        if(c.rarity[i]>=1 && c.rarity[i]<=70 && !((i&1) && (c.flags[i]&0x800)) && quests::valid_item(c,int(i))) pool.push_back(uint16_t(i));
    return pool.empty()?uint16_t(2):pool[size_t(side::random(int(pool.size())))];
}
// SpawnObjectFromDestroyedTile @0059d7e0: these blocks drop a prize and nothing else.
inline bool drops(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t broken) {
    if(broken==deep_iron) { g.spawn_scattered(r,x,y,deep_iron_ore,unsigned(side::random(4)+1)); return true; }
    if(broken==locke_box) {
        const auto item=g.roll(locke_rows,std::size(locke_rows));
        g.spawn_scattered(r,x,y,item==2?common_item():item,1); return true;
    }
    if(broken!=golden_hoard) return false;
    const auto item=g.roll(hoard_rows,std::size(hoard_rows));
    if(item==112) { g.spawn_gems(r,x,y,unsigned(side::random_range(50,200))); return true; }
    if(item==topaz_block) r.credits.push_back({'q',14});
    g.spawn_scattered(r,x,y,item,1);
    return true;
}
// OnPunchedProviderWithFruit @0059c9b0: changes what a ripe provider gives. True = nothing to spawn.
inline bool provider(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t tile,uint16_t& item,unsigned& amount) {
    if(tile==science_station) { // percent table 40, 25, 7, 13, 0, 16; the fifth row counts as the first
        static constexpr Row rows[]={{914,40},{916,25},{918,7},{920,13},{924,16}};
        item=g.roll(rows,std::size(rows));
    } else if(tile==unicorn) { item=g.roll(unicorn_rows,std::size(unicorn_rows)); amount=1; }
    else if(tile==cow) { // a cow painted blue in the top left corner under weather 2
        const auto t=g.fixture_tiles.find(size_t(y*100+x));
        if(t!=g.fixture_tiles.end() && (t->second.flags&0xe000)==0x8000 && g.current_weather==2 && x<6 && y<3) { item=3906; amount=1; return false; }
    } else if(tile==atm) {
        if(side::random_range(0,100)<1) {
            amount=100;
            r.packets.push_back(consumable_effects::effect_packet(0x1d,float(x*32+16),float(y*32+16),0,0));
            r.sounds.push_back("audio/cash_register.wav");
        }
        r.gems+=amount; // paid straight to the player
        return true;
    }
    if(item==2914) item=g.roll(bait_rows,std::size(bait_rows));
    if(item==wool && item_effects::actor && item_effects::actor->clothing[5]==shears) { amount*=2; r.sounds.push_back("audio/ch_slash.wav"); }
    if(item==teddy_bear) r.credits.push_back({'q',20});
    return false;
}
// OnTryingToUseASeedOnSomething @005a5400: two splices that depend on the place.
inline uint16_t splice(gameplay::World& g,gameplay::Result& r,size_t index,uint16_t tree,uint16_t seed) {
    const auto pair=std::minmax(tree,seed);
    const auto below=index+100<6000?g.foreground[index+100]:uint16_t(0);
    (void)r;
    if(pair.first==53 && pair.second==189 && below==172) {
        bool cliff=true;
        for(size_t i=2;i<7;++i) cliff=cliff && index+i*100<6000 && g.background[index+i*100]==1322;
        if(cliff) return staff_seed; // Epic Quest 5 in after_edit, once the splice went through
    }
    if(pair.first==3 && pair.second==starseed && (below==4 || below==1630) && !g.splice_recipes.count({pair.first,pair.second})) return scroll_seed;
    return 0;
}
// HandleTileActivateRequest @00598900: a Crystal Gate to KILIMA:OKAVANGO in a world starting with Y.
inline bool activate(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    if(x>=100 || y>=60 || s.respawn_at || !within_reach(s,int(x),int(y)) || travel::world().empty() || travel::world()[0]!='Y') return false;
    const auto index=y*100+x;
    if(game().foreground[index]!=crystal_gate) return false;
    const auto info=room().specials.find(index);
    if(info==room().specials.end()) return false;
    auto target=info->second.target;
    if(target.find(':')==std::string::npos && !info->second.id.empty()) target+=":"+info->second.id;
    if(target!="KILIMA:OKAVANGO") return false;
    game().foreground[index]=0;
    room().specials.erase(info);
    if(auto t=game().fixture_tiles.find(index); t!=game().fixture_tiles.end()) { t->second.extra.clear(); t->second.flags&=uint16_t(~1u); }
    effect_at(index,0x61);
    gameplay::Result r;
    game().spawn_scattered(r,int(x),int(y),illuminati,1);
    broadcast(r.packets);
    changed(index);
    quests::epic(peer,s,4);
    bubble(peer,s,"I knew it!!");
    call_target(peer,s.id,{wire::Variant::str("OnSetFreezeState"),wire::Variant::sint(0)});
    return true;
}
inline bool tile(ENetPeer* peer,Session& s,uint32_t tool,uint32_t x,uint32_t y) {
    if(x>=100 || y>=60 || (tool!=2035 && tool!=2037) || holidays::legacy==1 || !within_reach(s,int(x),int(y))) return false;
    const auto index=unsigned(y*100+x);
    const auto fg=game().foreground[index]; // planting and splicing alike
    if((fg && item_action(fg)!=19) || !s.inventory.quantity(uint16_t(tool)) || !access(s,index)) return false;
    bubble(peer,s,"The starseed won't seem to grow without cosmic radiation striking it!"); // 005a5400
    families::reconcile(peer,s,index);
    return true;
}
inline void after_edit(ENetPeer* peer,Session& s,const gameplay::Result& r) {
    if(r.broken_index>=0) if(const auto w=crystals::clusters.find(travel::world()); w!=crystals::clusters.end()) w->second.erase(size_t(r.broken_index));
    unsigned first=0,second=0,result=0;
    if(std::sscanf(r.event.c_str(),"SPLICE seeds=%u,%u result=%u",&first,&second,&result)!=3) return;
    const auto pair=std::minmax(first,second);
    if(result==staff_seed && pair.first==53 && pair.second==189) quests::epic(peer,s,5);
    if(first==2037 || second==2037) achievements::announce(peer,s,achievements::credit(s.progress,0x4f,1,1)); // GetCreditMax(0x4f)
}
} // namespace hoards
