// SPDX-License-Identifier: MIT
#pragma once
// Dispatcher for the later side systems: silkworms, Chemsynth, Sales-Man,
// ancestral artifacts, Secrets, Game Generator battles, carnival, pet
// battles, the Grand Tournament, mod theater and adventure items. Each system
// lives in its own header with the same hook names; side_systems.hpp and the
// session hooks call only the functions below.
#include "silkworm.hpp"
#include "chemsynth.hpp"
#include "salesman.hpp"
#include "artifacts.hpp"
#include "secrets.hpp"
#include "tournament.hpp"
#include "pet_battles.hpp"
#include "game_battle.hpp"
#include "carnival.hpp"
#include "mod_theater.hpp"
#include "adventure.hpp"
#include "late_systems.hpp"
#include "geiger.hpp"
#include "npcs.hpp"
#include "wolfworld.hpp"
#include "zombies.hpp"
#include "superhero.hpp"
#include "event_extras.hpp"
#include "faction_warz.hpp"
#include "rankings.hpp"

namespace more {
// The parts of the "World ... entered." line that live in later modules.
inline const bool entry_line=[] {
    session_rules::category_tag=[] { return ratings::category_tag(travel::world(),side::wall_seconds()); };
    session_rules::honors_text=[] { return ratings::honors(travel::world(),rankings::unranked(),side::wall_day(),rankings::was_wotd(travel::world())); };
    session_rules::punished=[](const Session& s,uint16_t mod) { return playmod_api::active(side::key_of(s),mod,side::now_ms()) || playmod_manager::has(s,mod); };
    session_rules::haunted=[] { return npcs::count(npcs::here(),[](npcs::Type t) { return t==npcs::ghost; })>0; };
    return true;
}();
#define MORE_EACH(F) F(silkworm) F(chemsynth) F(salesman) F(artifacts) F(secrets) F(tournament) \
    F(pet_battles) F(game_battle) F(carnival) F(mod_theater) F(adventure) \
    F(geiger) F(wolfworld) F(npcs) F(zombies) F(superhero) F(event_extras) F(faction_warz) F(rankings) F(late)

inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
#define F(ns) if(ns::tile_action(peer,s,item,x,y)) return true;
    MORE_EACH(F)
#undef F
    return false;
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
#define F(ns) if(ns::handle_text(peer,s,which,f)) return true;
    MORE_EACH(F)
#undef F
    return false;
}
inline bool command(ENetPeer* peer,Session& s,const std::string& text) {
#define F(ns) if(ns::command(peer,s,text)) return true;
    MORE_EACH(F)
#undef F
    return false;
}
inline bool use_door(ENetPeer* peer,Session& s,unsigned index) {
#define F(ns) if(ns::use_door(peer,s,index)) return true;
    MORE_EACH(F)
#undef F
    return false;
}
inline std::string wrench_extra(const Session& me,const Session& other) {
    std::string out;
#define F(ns) out+=ns::wrench_extra(me,other);
    MORE_EACH(F)
#undef F
    return out;
}
inline void on_enter(ENetPeer* peer,Session& s) {
#define F(ns) ns::on_enter(peer,s);
    MORE_EACH(F)
#undef F
}
inline void on_leave(ENetPeer* peer,Session& s) {
#define F(ns) ns::on_leave(peer,s);
    MORE_EACH(F)
#undef F
}
inline void on_death(Session& s) {
#define F(ns) ns::on_death(s);
    MORE_EACH(F)
#undef F
}
inline void on_pickup(ENetPeer* peer,Session& s,uint32_t uid) {
#define F(ns) ns::on_pickup(peer,s,uid);
    MORE_EACH(F)
#undef F
}
inline void tick(uint64_t now) {
#define F(ns) ns::tick(now);
    MORE_EACH(F)
#undef F
}
// Item ids are checked by name against the 5.63 catalog in --check-items.
inline unsigned verify_catalog(const std::vector<std::string>& names) {
    unsigned bad=0;
    auto check=[&](const auto& list) {
        for(const auto& [id,expected]:list)
            if(id && (id>=names.size() || names[id]!=expected)) { ++bad; log("CATALOG side-system id "+std::to_string(id)+" is not '"+expected+"'"); }
    };
#define F(ns) check(ns::catalog_names);
    MORE_EACH(F)
#undef F
    return bad;
}
inline void self_test() {
#define F(ns) ns::self_test();
    MORE_EACH(F)
#undef F
}
#undef MORE_EACH
} // namespace more
