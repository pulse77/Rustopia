// SPDX-License-Identifier: MIT
#pragma once
// Grand Tournament: AH_Tournament, TournamentManager and TournamentWorld. Placeholder: not implemented yet.
// Hook contract (called from side_more.hpp): return true from a bool hook
// when the action was consumed.

namespace tournament {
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
// Called by pet_battles when a battle between two players ends in a
// tournament world. fled is true when the loser forfeited by leaving.
inline void pet_battle_finished(const std::string& world,Session& winner,Session& loser,bool fled) { (void)world; (void)winner; (void)loser; (void)fled; }
 inline void self_test() {}
} // namespace tournament