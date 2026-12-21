// SPDX-License-Identifier: MIT
// Rules built on the server-only item fields in data/item_data.hpp.
#pragma once
#include "../data/item_data.hpp"
#include <initializer_list>
#include <map>
#include <string>
#include <vector>
namespace item_data {
// Rows whose name matches the running catalog. Ids the old file does not list, or whose
// 5.63 item is a different one, fall back to `newer`.
struct Table {
    std::map<uint16_t,const Row*> known;
    std::multimap<uint16_t,const Goodie*> drops;
    bool loaded=false;
    void configure(const std::vector<std::string>& names) {
        known.clear(); drops.clear(); loaded=names.size()>2;
        const auto named=[&](unsigned id,const char* name) { return id<names.size() && names[id]==name; };
        for(const auto& r:rows) if(named(r.id,r.name)) known[r.id]=&r;
        for(const auto& g:goodies) if(known.count(g.source) && named(g.item,g.item_name)) drops.emplace(g.source,&g);
    }
    // Upper bound (exclusive) of the fruit from one tree unit, ItemInfo+0x68.
    // [S] Items newer than the file: 1 for clothes like the old loader, else 4, the
    // most common value of the listed blocks.
    unsigned grow(uint16_t item,bool clothes) const {
        const auto r=known.find(item);
        return r!=known.end()?r->second->grow:!loaded || clothes?1:4;
    }
    unsigned recycle(uint16_t item) const { const auto r=known.find(item); return r==known.end()?0:r->second->recycle; }
};
// ItemInfoManager::GetBaseItem @00773a20: recolours map to the first item of their family.
inline uint16_t base_item(uint16_t id,uint16_t flags) {
    if(!(flags&0x800)) return id;
    struct Range { uint16_t start,length; };
    static constexpr Range ranges[]={{0x246,10},{0x268,4},{0x272,0x18},{0x2e6,8},{0x322,0xc},{0x81a,0x78},{0x892,10},{0x8f4,10},{0x904,10},
        {0x910,10},{0x91c,10},{0xa58,0xc},{0xa64,0xc},{0xa7c,0xc},{0xa70,0xc},{0xafe,0x14},{0xb12,0x14},{0xdac,0xc},{0xd96,0x10},{0x12b0,8}};
    if((id>=0x4ea && id<0x4ea+0xe) || (id>=0x10d4 && id<0x10d4+0xc)) return uint16_t(0x4ea+id%2);
    for(const auto& r:ranges) if(id>=r.start && id<r.start+r.length) return uint16_t(r.start+id%2);
    return id;
}
// ChooseFruitForTree @00773c80: random-grow families (item flag 0x800) give one of their
// recolours. `item` is the grown (even) id; pick(n) is 0..n-1, percent() is 0..100.
template<class Pick,class Percent> uint16_t choose_fruit(uint16_t item,uint16_t flags,Pick pick,Percent percent) {
    if(!(flags&0x800) || (item&1)) return item;
    const auto weighted=[&](uint16_t start,std::initializer_list<float> weights) {
        const float roll=percent(); float sum=0; int i=0;
        for(const float w:weights) { sum+=w; if(roll<sum) break; if(i+1<int(weights.size())) ++i; }
        return uint16_t(start+i*2);
    };
    const auto in=[&](unsigned start,unsigned length) { return item>=start && item<start+length; };
    if(in(0x246,9)) return weighted(0x246,{40,15,.2f,40,5});
    if(in(0x268,3)) return pick(100)>0x5e?0x26a:0x268;
    if(in(0x272,0x17)) return weighted(0x272,{12,12,12,12,10,10,10,10,3,3,3,3});
    if(in(0x322,0xb)) return weighted(0x322,{15,5,38.75f,38.75f,.5f,2.5f});
    if(in(0x10d4,0xb) || in(0x4ea,0xd)) { const int i=pick(13); return uint16_t(i<7?0x4ea+i*2:0x10c6+i*2); }
    if(in(0x81a,0x78)) { int i; do i=pick(0x88e - 0x81a)/2; while(i%6>3); return uint16_t(0x81a+i*2); }
    struct Even { uint16_t start,length; int count; };
    static constexpr Even evens[]={{0x2e6,7,4},{0x892,10,5},{0x8f4,10,5},{0x904,10,5},{0x910,10,5},{0x91c,10,5},{0xa58,0xc,6},{0xa64,0xc,6},
        {0xa7c,0xc,6},{0xa70,0xc,6},{0xafe,0x14,10},{0xb12,0x14,10},{0xdac,0xc,6},{0xd96,0x10,8},{0x12b0,8,4}};
    for(const auto& e:evens) if(in(e.start,e.length)) return uint16_t(e.start+pick(e.count)*2);
    return item;
}
} // namespace item_data
