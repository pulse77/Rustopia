// SPDX-License-Identifier: MIT
#pragma once
// Forging: the type 8 rows of gConsumables in GameWorld::OnUseConsumableItem
// @005c01f0-005c2446. Nuclear Fuel is in steam.hpp.
#include "side_packets.hpp"

namespace forging {
using namespace side_hooks;
constexpr uint16_t anvil=3176, forge=3194, tools=3180, ring=3174, apron=3178, icy_axe=3244, icy_heart=3210, bridle=4544,
    bridle_design=4538, pick_blade=3614, buckle_design=3690, buckle=3692;
constexpr uint32_t working_heat=1000;
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {3176,"Anvil"},{3194,"Forge"},{3180,"Crystal Smithing Tools"},{3174,"Ring Of Smithing"},{3178,"Blacksmith's Apron"},{3244,"Icy Axe Blade"},
    {3210,"Icy Heart Of Winter"},{4544,"Cosmic Bridle"},{4538,"Bridle Design"},{3614,"Pick Blade"},{3690,"Buckle Design"},{3692,"Iron Buckle"}};

inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(item>65535 || x<0 || y<0 || x>99 || y>59) return false;
    const auto row=std::find_if(std::begin(playmods::consumables),std::end(playmods::consumables),[&](const auto& c) { return c.item==item && c.type==8; });
    if(row==std::end(playmods::consumables) || !s.inventory.quantity(uint16_t(item)) || side::item_name(uint16_t(item))!=row->name
        || side::item_name(row->result)!=row->result_name) return false;
    const float dx=(s.x+10)-(x*32+16), dy=(s.y+15)-(y*32+16);
    if(std::sqrt(dx*dx+dy*dy)/32>10.5f) return false;
    const auto& c=*row;
    const auto refuse=[&](const std::string& text) { side::bubble(peer,s.id,text); side::send_inventory(peer,s); return true; };
    auto& g=room().game;
    const auto index=size_t(y*100+x);
    if(s.inventory.quantity(uint16_t(item))<c.need) return refuse(c.fail);
    if(g.foreground[index]!=anvil) return refuse("You need an Anvil to forge that!");
    size_t fire=SIZE_MAX;
    if(x>0 && g.foreground[index-1]==forge) fire=index-1; else if(x<99 && g.foreground[index+1]==forge) fire=index+1;
    if(fire==SIZE_MAX) return refuse("You'll need a Forge next to your Anvil!");
    if(!s.inventory.quantity(tools)) return refuse("`4I need Smithing Tools to forge this!``");
    if(s.clothing[5]!=ring) return refuse("`4I can't just be forging all willy-nilly! I need a Ring of Smithing!``");
    if(s.clothing[8]!=apron) return refuse("`4I need a Blacksmith's Apron or I'll end up horribly burned!``");
    if(g.timed_value(fire,side::now_ms())<working_heat) return refuse("`4I need more heat to forge this!``");
    auto next=s.inventory;
    uint16_t made=c.result;
    if(made==icy_axe && !next.remove(icy_heart,1)) return refuse("`4I need the `7Icy Heart Of Winter`` to forge this!``");
    if(made==bridle && !next.remove(bridle_design,1)) return refuse("`4I don't have a plan for what to make!``");
    if(made==pick_blade && next.remove(buckle_design,1)) made=buckle;
    if(!next.remove(uint16_t(item),c.need) || !next.remove(tools,1) || !next.add(made,1)) return refuse("You can't fit all that in your backpack!");
    s.inventory=next;
    side::send_inventory(peer,s);
    if(made==buckle) quests::epic(peer,s,6);
    std::string text="You forged a `6"+side::item_name(made)+"!`` Your Crystal Smithing Tools broke, though.";
    if(made==icy_axe) text+=" The Icy Heart Of Winter melted too.";
    if(made==buckle) text+=" Looks like your Buckle Design burned up in all the heat!";
    side::bubble(peer,s.id,text);
    g.set_timed(fire,0,side::now_ms());                              // ModGrowth(9999)
    side::publish(fire);
    gain_xp(peer,s,100);
    life_goals::earn(peer,s,21,1);                                  // EarnQuestProgress(0x15, 1)
    side::world_effect(0x2c,side::centre(s));
    return true;
}
inline void self_test() {
    using side::expect;
    {
        side::TestWorld t("FORGETEST",{{forge,66}});
        std::vector<std::string> names(side::TestWorld::ids,"?"); names[3612]="Deep Iron Ingot"; names[pick_blade]="Pick Blade";
        const auto* kept=side::names_ref(); side::names_ref()=&names;
        Session s; auto* p=t.add(s,811,"Smith",20,20);
        s.inventory.add(3612,200); s.inventory.add(tools,2); s.inventory.add(buckle_design,1); s.inventory.add(ring,1); s.inventory.add(apron,1);
        auto& g=room().game; g.foreground[2021]=anvil; g.foreground[2022]=forge;
        g.fixture_tiles[2022].extra=*g.initial_extra(66,2022);
        tile_action(p,s,3612,21,20); expect(t.sent("Ring of Smithing"),"forge ring");
        s.clothing[5]=ring; s.clothing[8]=apron;
        tile_action(p,s,3612,21,20); expect(t.sent("more heat"),"cold forge");
        g.set_timed(2022,1500,side::now_ms());
        tile_action(p,s,3612,21,20);
        expect(s.inventory.quantity(buckle)==1 && s.inventory.quantity(3612)==100 && s.inventory.quantity(tools)==1 && !g.timed_value(2022,side::now_ms()),"iron buckle");
        g.set_timed(2022,1500,side::now_ms());
        tile_action(p,s,3612,21,20); expect(s.inventory.quantity(pick_blade)==1 && !s.inventory.quantity(3612),"pick blade");
        side::names_ref()=kept;
    }
}
} // namespace forging
