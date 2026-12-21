// SPDX-License-Identifier: MIT
// One entry point for the session into world_effects.hpp, machines.hpp and hoards.hpp.
#pragma once
#include "world_effects.hpp"
#include "machines.hpp"
#include "balloon_o_matic.hpp"
#include "pet_cage.hpp"
#include "hoards.hpp"
namespace tiles_machines {
// break_drops, hoards::provider and hoards::splice are called from seasonal_systems.hpp.
inline bool break_drops(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t broken) {
    return world_effects::egg_drops(g,r,x,y,broken) || hoards::drops(g,r,x,y,broken);
}
inline const bool installed=[] {
    character_state::world_powers=world_effects::stats_hook;
    consumables::xenonite_block=world_effects::powerup_refusal;
    return true;
}();
inline unsigned verify_catalog(const std::vector<std::string>& names) { return world_effects::verify_names(names)+machines::verify_names(names)+balloonomatic::verify_names(names)+pet_cage::verify_names(names)+hoards::verify_names(names); }
inline bool tile(ENetPeer* peer,Session& s,uint32_t tool,uint32_t x,uint32_t y) { return world_effects::tile(peer,s,tool,x,y) || machines::tile(peer,s,tool,x,y) || balloonomatic::tile(peer,s,tool,x,y) || pet_cage::tile(peer,s,tool,x,y) || hoards::tile(peer,s,tool,x,y); }
inline void after_edit(ENetPeer* peer,Session& s,const gameplay::Result& r) { world_effects::after_edit(peer,s,r); machines::after_edit(r); balloonomatic::after_edit(s,r); hoards::after_edit(peer,s,r); }
inline bool reply(ENetPeer* peer,Session& s,const dialogs::Fields& f) {
    if(dialogs::value(f,"dialog_name")=="xenonite_edit") { world_effects::finish_xenonite(peer,s,f); return true; }
    if(dialogs::value(f,"dialog_name")=="battlecage") { pet_cage::finish(peer,s,f); return true; }
    return balloonomatic::reply(peer,s,f) || machines::reply(peer,s,f);
}
} // namespace tiles_machines
// Session hooks declared in session.hpp.
static void machines_on_enter(ENetPeer* peer,Session& s) { world_effects::on_enter(peer,s); }
static void machines_on_leave(Session& s) { world_effects::on_leave(s); }
