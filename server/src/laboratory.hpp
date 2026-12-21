// SPDX-License-Identifier: MIT
#pragma once
// Laboratory / cooking mixing: GameWorld::ApplyEffectAfterPunchingTile @005a3980
// -> Laboratory::Process @006dc380, LabRecipe::DoConversion @006dbae0.
// Punch an item-type-39 tile (Laboratory 912, ...) holding three dropped stacks.
#include "../data/lab-recipes.hpp"

namespace laboratory {
constexpr uint8_t lab_type=39;
inline bool matches(int want,uint16_t item) {
    // LabRecipe::Matches
    if(want==-1) return item==1742 || item==2702;                // X*
    if(want==-2) return item>=2684 && item<=2694 && item%2==0; // CHEM*
    return want==int(item);
}
struct Mix { std::string bubble; uint16_t output=0; unsigned count=0; };
// Process: exactly three stacks inside the tile rect; multiplier is the
// smallest floor(stack/count), capped so the output stays within 200.
inline Mix process(gameplay::World& world,gameplay::Result& r,int x,int y,const std::tm& clock) {
    Mix m;
    std::vector<uint32_t> stacks;
    for(const auto& [uid,d]:world.drops) {
        const float cx=d.x+8, cy=d.y+8;
        if(cx>=x*32 && cx<x*32+32 && cy>=y*32 && cy<y*32+32) stacks.push_back(uid);
    }
    if(stacks.size()<3) { m.bubble="I need 3 ingredients!"; return m; }
    if(stacks.size()>3) { m.bubble="It won't mix more than 3 items at once!"; return m; }
    for(const auto& recipe:lab_data::recipes) {
        // Output 2918 only at midnight (and on a Laboratory above a Leaf Block).
        if(recipe.out==2918 && !(clock.tm_hour==0 && clock.tm_min==0 && world.foreground[size_t(y*100+x)]==912
            && y+1<60 && world.foreground[size_t((y+1)*100+x)]==2790)) continue;
        int order[3]={0,1,2};
        do {
            bool ok=true; unsigned mult=200;
            for(int i=0;i<3 && ok;++i) {
                const auto& d=world.drops.at(stacks[size_t(order[i])]);
                ok=matches(recipe.in[i],d.item);
                if(ok) mult=std::min<unsigned>(mult,d.amount/unsigned(recipe.count[i]));
            }
            if(!ok) continue;
            mult=std::min<unsigned>(mult,200u/unsigned(recipe.out_count));
            if(recipe.out==2918) mult=std::min(mult,1u);
            if(!mult) continue;
            for(int i=0;i<3;++i) {
                auto& d=world.drops.at(stacks[size_t(order[i])]);
                const unsigned used=mult*unsigned(recipe.count[i]);
                if(d.amount==used) { const auto uid=d.uid; r.packets.push_back(side::object_removal(uid)); world.drops.erase(uid); }
                else {
                    d.amount=uint8_t(d.amount-used);
                    auto b=wire::update(14,{},-3,int32_t(d.item)); wire::put32(b,12,d.uid);
                    wire::put_float(b,20,float(d.amount)); wire::put_float(b,28,d.x); wire::put_float(b,32,d.y);
                    r.packets.push_back(b);
                }
            }
            m.output=uint16_t(recipe.out); m.count=mult*unsigned(recipe.out_count);
            world.spawn_scattered(r,x,y,m.output,m.count);
            m.bubble=recipe.out==2918?"SCIENCE SO INTENSE YOU FREEZE IN YOUR TRACKS!":"SCIENCE!";
            return m;
        } while(std::next_permutation(order,order+3));
    }
    m.bubble="Those items don't seem to combine!";
    return m;
}
} // namespace laboratory
