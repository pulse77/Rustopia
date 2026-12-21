// The colour a dyed or recoloured item family gives when it is harvested or bought.
// Used by the store packs (store.hpp).
#pragma once
#include <cstdint>

namespace tree_fruit {
// ItemInfoManager::ChooseFruitForTree @00773c80. `flags` are the item's flags,
// `random(n)` draws 0..n-1. Items without flag 0x800 return themselves.
template<class Random>
inline uint16_t choose(uint16_t id,uint16_t flags,Random&& random) {
    if(!(flags&0x800) || id%2) return id;
    const auto one_of=[&](uint16_t base,int count) { return uint16_t(base+2*int(random(count))); };
    const auto weighted=[&](uint16_t base,const auto& chances) { // hundredths of a percent, 10000 in all
        int roll=int(random(10000)), n=0;
        for(int c:chances) { if(roll<c) return uint16_t(base+2*n); roll-=c; ++n; }
        return uint16_t(base+2*(n-1));
    };
    const auto within=[&](unsigned base,unsigned span) { return id>=base && id<base+span; };
    static constexpr int blocks[]={4000,1500,20,4000,480}; // the last row is the remainder
    static constexpr int metals[]={1500,500,3875,3875,50,200};
    static constexpr int dyes[]={1200,1200,1200,1200,1000,1000,1000,1000,300,300,300,300};
    if(within(0x246,9)) return weighted(0x246,blocks);
    if(within(0x268,3)) return random(100)>94?0x26a:0x268;
    if(within(0x272,0x17)) return weighted(0x272,dyes);
    if(within(0x2e6,7)) return one_of(0x2e6,4);
    if(within(0x322,0xb)) return weighted(0x322,metals);
    if(within(0x10d4,0xb) || within(0x4ea,0xd)) {
        const int n=int(random(13));
        return uint16_t((n<7?0x4ea:0x10c6)+2*n);
    }
    if(within(0x81a,0x78)) { // superhero clothes: six colours a piece, four of them grow
        for(;;) { const int n=int(random(58)); if(n%6<=3) return uint16_t(0x81a+2*n); }
    }
    struct Family { uint16_t base; uint8_t span,count; };
    static constexpr Family even[]={{0x892,10,5},{0x8f4,10,5},{0x904,10,5},{0x910,10,5},{0x91c,10,5},{0xa58,0xc,6},{0xa64,0xc,6},
        {0xa7c,0xc,6},{0xa70,0xc,6},{0xafe,0x14,10},{0xb12,0x14,10},{0xdac,0xc,6},{0xd96,0x10,8},{0x12b0,8,4}};
    for(const auto& f:even) if(within(f.base,f.span)) return one_of(f.base,f.count);
    return id;
}
} // namespace tree_fruit
