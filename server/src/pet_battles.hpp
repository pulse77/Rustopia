// SPDX-License-Identifier: MIT
#pragma once
// Pet battles: PetBattle, BattlePetDefList, BattlePetDef and BattleStatus. Placeholder: not implemented yet.
// Hook contract (called from side_more.hpp): return true from a bool hook
// when the action was consumed.

namespace pet_battles {
inline const std::pair<uint16_t,const char*> catalog_names[]={{0,"Blank"}};
inline bool tile_action(ENetPeer*,Session&,uint32_t,int,int) { return false; }
inline bool handle_text(ENetPeer*,Session&,const std::string&,const std::map<std::string,std::string>&) { return false; }
inline bool command(ENetPeer*,Session&,const std::string&) { return false; }
inline bool use_door(ENetPeer*,Session&,unsigned) { return false; }
inline std::string wrench_extra(const Session&,const Session&) { return ""; }
inline void on_enter(ENetPeer*,Session&) {}
inline void on_leave(ENetPeer*,Session&) {}
inline void on_death(Session&) {}
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}
inline void tick(uint64_t) {}
 inline void self_test() {}
} // namespace pet_battles