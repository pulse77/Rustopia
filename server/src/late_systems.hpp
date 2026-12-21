// SPDX-License-Identifier: MIT
#pragma once
// Hook declarations for the systems included after item_effects.hpp: Legendary
// and Ring quests, seasonal holidays and the late player features. side_more.hpp
// calls these like any other side system; seasonal_systems.hpp defines them.
namespace late {
using Names=std::vector<std::pair<uint16_t,const char*>>;
inline Names catalog_names;
struct Register { explicit Register(const Names& names) { catalog_names.insert(catalog_names.end(),names.begin(),names.end()); } };
inline bool tile_action(ENetPeer*,Session&,uint32_t,int,int);
inline bool handle_text(ENetPeer*,Session&,const std::string&,const std::map<std::string,std::string>&);
inline bool command(ENetPeer*,Session&,const std::string&);
inline bool use_door(ENetPeer*,Session&,unsigned);
inline bool activate(ENetPeer*,Session&,unsigned,unsigned);
inline std::string wrench_extra(const Session&,const Session&);
inline std::string self_buttons(const Session&);                    // own wrench menu
inline std::string self_lines(const Session&);
inline void world_select(ENetPeer*,Session&);                        // the world selector was opened
inline void play_music(ENetPeer*,Session&,int,int);
inline bool blocked(ENetPeer*,Session&,uint32_t,int,int);
inline bool quiet_punch(size_t);
inline void on_enter(ENetPeer*,Session&);
inline void on_leave(ENetPeer*,Session&);
inline void on_death(Session&);
inline void on_pickup(ENetPeer*,Session&,uint32_t);
inline void tick(uint64_t);
inline void after_edit(ENetPeer*,Session&,const gameplay::Result&); // a tile edit or pickup is finished
inline bool join_filter(ENetPeer*,Session&,const std::string&);     // false = the player may not enter
inline void on_load();                                              // before the map goes to the first visitor
inline void on_equip(ENetPeer*,Session&,uint16_t);
inline void credit(Session&,uint8_t,int64_t,bool);                  // achievement progress, true = keep the maximum
inline int sdb_cost=0;                                              // config sdb_cost: 0 = only super moderators ("50 is normal")
inline bool activate_item(ENetPeer*,Session&,uint32_t);             // game packet 10
inline std::string select_holiday(const std::string&);              // "" or the list of holidays
inline void self_test();
}
