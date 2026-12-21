// SPDX-License-Identifier: MIT
#pragma once

// Timed playmods, consumables, store, achievements and daily bonus. The
// session, command and gameplay code call only the hooks in this namespace.
#include "playmod_manager.hpp"
#include "achievements.hpp"
#include "daily_bonus.hpp"
#include "consumables.hpp"
#include "consumable_effects.hpp"
#include "store.hpp"

namespace life_goals {
inline bool handle_text(ENetPeer*,Session&,const std::map<std::string,std::string>&);
inline void after_result(ENetPeer*,Session&,const gameplay::Result&);
inline void on_join(Session&);
inline void configure(const std::vector<std::string>&);
}
namespace quests {
inline void configure(const wire::Items&);
inline bool open(ENetPeer*,Session&,int,int,int);
inline bool reply(ENetPeer*,Session&,int,const std::string&,size_t);
inline void earn(ENetPeer*,Session&,unsigned,int64_t);
inline void on_join(ENetPeer*,Session&);
inline void after_result(ENetPeer*,Session&,const gameplay::Result&);
inline std::string dropped();
}
inline unsigned life_goals_count();
inline bool life_goals_usable(unsigned);
namespace progress {
inline void configure(const wire::Items& items) {
    life_goals::configure(items.names);
    quests::configure(items);
    consumables::configure(items.names);
    achievements::configure(items.names);
    store::configure(items);
}
// Historical rows dropped because the installed catalog names a different item.
inline std::string dropped() {
    std::string out;
    for(const auto& row:playmods::consumables)
        if(!consumables::table.count(row.item)) out+=" consumable:"+std::to_string(row.item);
    for(const auto& product:store_data::products) {
        bool kept=false;
        for(const auto* p:store::catalogue) kept|=p==&product;
        if(!kept) out+=" store:"+std::string(product.code);
    }
    for(unsigned i=0;i<life_goals_count();++i) if(!life_goals_usable(i)) out+=" goal:"+std::to_string(i);
    return out+quests::dropped();
}
// Gem gains: achievement event 3 (balance after a gain, GameClient::ModGems
// @005348a0) and the daily Gem Bonus.
inline void gems(ENetPeer* peer,Session& s,unsigned gained) {
    if(!gained) return;
    std::vector<std::string> lines;
    if(const auto bonus=daily_bonus::on_gems(s,gained,lines)) {
        s.mock_gems=unsigned(std::min<uint64_t>(UINT32_MAX>>1,uint64_t(s.mock_gems)+bonus));
        call(peer,{wire::Variant::str("OnSetBux"),wire::Variant::uint(s.mock_gems)});
    }
    for(const auto& line:lines) say(peer,line);
    achievements::record(peer,s,achievements::gem_balance,s.mock_gems);
}
// After a tile edit, pickup, drop or trash: achievement events 0, 1, 2, 5, 8.
inline void after_result(ENetPeer* peer,Session& s,const gameplay::Result& r) {
    const auto& e=r.event;
    auto starts=[&](const char* prefix) { return e.rfind(prefix,0)==0; };
    if(starts("BREAK ")) achievements::record(peer,s,achievements::smashed,1);
    else if(starts("PLACE ") || starts("PLANT ")) achievements::record(peer,s,achievements::placed,1);
    else if(starts("HARVEST ")) achievements::record(peer,s,achievements::harvested,1);
    else if(starts("trash: item ")) {
        const auto x=e.rfind(" x");
        if(x!=std::string::npos) achievements::record(peer,s,achievements::trashed,std::atoi(e.c_str()+x+2));
    }
    gems(peer,s,r.gems);
    achievements::record(peer,s,achievements::level,s.level);
    life_goals::after_result(peer,s,r);
    quests::after_result(peer,s,r);
}
// World entry: PlayModManager::OnEnterWorld @007f1a80 drops expired mods;
// achievement event 9 counts the players in the world.
inline void on_join(ENetPeer* peer,Session& s) {
    life_goals::on_join(s);
    quests::on_join(peer,s); // GameWorld::AddClient @005a9f00: RetroactiveEpicQuests
    playmod_manager::apply(peer,s,playmod_manager::expire(s,gameplay::World::clock_ms()));
    const auto count=int64_t(room().players.size());
    for(const auto& [other,player]:room().players)
        if(other->state==ENET_PEER_STATE_CONNECTED) achievements::record(other,*player,achievements::players_in_world,count);
}
// After a clothing change: a worn item may evict the weakest timed mod.
inline void on_equip(ENetPeer* peer,Session& s) {
    playmod_manager::apply(peer,s,playmod_manager::fit(s,gameplay::World::clock_ms()));
    // ToggleClothing @005667d0: Epic Quest 7, the Locke costume with an empty back slot.
    const auto& c=s.clothing;
    if(!c[6] && c[4]==2466 && c[1]==2472 && c[7]==2468 && c[0]==2470 && c[2]==2474) quests::epic(peer,s,7);
}
}
namespace challenge_timer { inline bool reply(ENetPeer*,Session&,const std::map<std::string,std::string>&); }
namespace progress {
// Store requests and the Daily Bonus button of the wrench menu.
inline bool handle_text(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    if(store::handle(peer,s,f)) return true;
    if(life_goals::handle_text(peer,s,f)) return true;
    if(consumable_effects::handle_text(peer,s,f)) return true;
    if(consumable_items::handle_text(peer,s,f)) return true;
    if(challenge_timer::reply(peer,s,f)) return true;
    if(s.phase==Phase::world && field(f,"action")=="dialog_return" && field(f,"dialog_name")=="popup"
       && field(f,"buttonClicked")=="bonus") {
        call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str(daily_bonus::dialog(s))});
        return true;
    }
    return false;
}
} // namespace progress
#include "life_goals.hpp"
#include "quests.hpp"
