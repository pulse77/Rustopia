// SPDX-License-Identifier: MIT
#pragma once
// Systems included after item_effects.hpp, and the late:: hooks that dispatch to them.
#include "legendary_quests.hpp"
namespace late {
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) { return legendary::tile_action(peer,s,item,x,y); }
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    return legendary::handle_text(peer,s,which,f);
}
inline bool command(ENetPeer* peer,Session& s,const std::string& text) { return legendary::command(peer,s,text); }
inline bool use_door(ENetPeer*,Session&,unsigned) { return false; }
inline bool activate(ENetPeer* peer,Session& s,unsigned x,unsigned y) { return legendary::activate(peer,s,x,y); }
inline std::string wrench_extra(const Session&,const Session&) { return ""; }
inline void on_enter(ENetPeer*,Session&) {}
inline void on_leave(ENetPeer*,Session&) {}
inline void on_death(Session&) {}
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}
inline void tick(uint64_t) {}
// World::harvest_special: OnPunchedTreeWithFruit @005a83b0 after the tree is gone.
inline bool harvest(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t seed,unsigned& fruit,bool& drops_seed) {
    if(legendary::harvested(g,r,x,y,seed)) return true;
    if(legendary::seed_only(seed)) { fruit=0; drops_seed=true; }
    return false;
}
inline const bool hooked=(gameplay::World::harvest_special=harvest,true);
inline void self_test() {}
} // namespace late
