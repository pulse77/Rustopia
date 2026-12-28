// SPDX-License-Identifier: MIT
#pragma once
// Systems included after item_effects.hpp, and the late:: hooks that dispatch to them.
#include "legendary_quests.hpp"
#include "seasonal_holidays.hpp"
#include "growganoth.hpp"
#include "pineapple_festival.hpp"
#include "late_features.hpp"
#include "last_features.hpp"
#include "smod_tools.hpp"
namespace late {
inline const bool store_hooks=[] { store::heartstone=&seasonal::heartstone_contents; store::maw_gift=&growganoth::maw_contents; return true; }();
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    return legendary::tile_action(peer,s,item,x,y) || growganoth::tile_action(peer,s,item,x,y)
        || seasonal::tile_action(peer,s,item,x,y) || features::tile_action(peer,s,item,x,y);
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    return legendary::handle_text(peer,s,which,f) || growganoth::handle_text(peer,s,which,f) || features::handle_text(peer,s,which,f)
        || last::handle_text(peer,s,which,f);
}
inline bool command(ENetPeer* peer,Session& s,const std::string& text) { return legendary::command(peer,s,text) || features::command(peer,s,text)
        || supporter::command(peer,s,text) || last::command(peer,s,text)
        || smod::command(peer,s,text); }
inline bool use_door(ENetPeer*,Session&,unsigned) { return false; }
inline bool activate_item(ENetPeer* peer,Session& s,uint32_t id) { return features::activate_item(peer,s,id); }
inline bool activate(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    return x<100 && y<60 && (legendary::activate(peer,s,x,y) || seasonal::activate(peer,s,x,y) || growganoth::activate(peer,s,x,y));
}
inline std::string wrench_extra(const Session&,const Session&) { return ""; }
inline std::string self_buttons(const Session& s) { return last::self_buttons(s); }
inline std::string self_lines(const Session& s) { return last::self_lines(s); }
inline void world_select(ENetPeer* peer,Session& s) { tips::world_select(peer,s); }
inline void play_music(ENetPeer* peer,Session& s,int x,int y) { last::play_music(peer,s,x,y); }
inline bool blocked(ENetPeer* peer,Session& s,uint32_t item,int x,int y) { return last::blocked(peer,s,item,x,y); }
inline bool quiet_punch(size_t tile) { return last::quiet_punch(tile); }
inline void on_enter(ENetPeer* peer,Session& s) { seasonal::greet(peer,s); features::on_enter(peer,s); features::first_news(peer,s); tips::on_enter(peer,s); supporter::process(peer,s,true); }
inline void on_leave(ENetPeer*,Session& s) { last::on_leave(s); }
inline void on_death(Session&) {}
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}
inline uint64_t next_second=0;
inline void tick(uint64_t now) {
    seasonal::tick(now);
    growganoth::tick(now);
    if(now<next_second) return;
    next_second=now+1000;
    for(const auto& o:side::online()) side::in_room(o.world,[&] { pineapples::second(o.peer,*o.s); features::second(o.peer,*o.s); last::second(o.peer,*o.s,now); });
    last::tick(now);
}
inline void after_edit(ENetPeer* peer,Session& s,const gameplay::Result& r) {
    auto work=std::move(seasonal::deferred);
    seasonal::deferred.clear();
    for(const auto& f:work) f(peer,s);
    features::after_edit(peer,s,r);
    last::after_edit(peer,s,r);
    if(r.picked_item) seasonal::picked(peer,s,r.picked_item);
}
inline bool join_filter(ENetPeer* peer,Session& s,const std::string& name) {
    // OnJoinRequest @0053c860 / MayEnterWorld @005f1b40.
    const int n=seasonal::blarney_number(name);
    if(n && (seasonal::get_stat(s,seasonal::blarney)>>(n-1)&1) && !seasonal::blarney_challenge()) {
        say(peer,"`2You already kissed this Blarney Stone today!``");
        return false;
    }
    return true;
}
inline void on_load() {
    if(room().players.empty()) { growganoth::stand_in(room().game); seasonal::blarney_stand_in(room().game); }
}
inline void on_equip(ENetPeer* peer,Session& s,uint16_t item) {
    features::costumes(peer,s);
    if(item==features::gazette_item) features::news(peer); // ToggleClothing @005667d0
}
inline void credit(Session& s,uint8_t id,int64_t n,bool max) { seasonal::credit(s,id,n,max); }
inline std::string select_holiday(const std::string& text) { return seasonal::select(text); }
inline void removed(ENetPeer* peer,Session& s,uint16_t mod) { pineapples::removed(peer,s,mod); }
// World::harvest_special: OnPunchedTreeWithFruit @005a83b0 after the tree is gone.
inline bool harvest(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t seed,unsigned& fruit,bool& drops_seed) {
    if(legendary::harvested(g,r,x,y,seed)) return true;
    if(legendary::seed_only(seed)) { fruit=0; drops_seed=true; return false; }
    seasonal::harvested(g,r,x,y,seed,fruit);
    return false;
}
inline const bool hooked=[] {
    gameplay::World::harvest_special=harvest;
    gameplay::World::break_special=[](gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t block) {
        return tiles_machines::break_drops(g,r,x,y,block) || seasonal::broke(g,r,x,y,block) || features::chest(g,r,x,y,block);
    };
    gameplay::World::provider_special=seasonal::provider;
    gameplay::World::splice_special=features::splice;
    playmod_manager::on_removed=removed;
    consumable_items::eat_pineapple=pineapples::eaten;
    dialogs::drop_special=growganoth::dropped;
    daily_bonus::after_earn=features::bonus;
    lock_access::on_shared=features::lock_shared;
    modern_trade::on_world_bought=features::lock_bought;
    lock_access::world_options=last::lock_options;
    lock_access::world_button=last::lock_button;
    session_rules::banned_world=[](const Session& s) { return moderation::world_bit(travel::world(),"nogo") && !moderation::is_mod(s); };
    session_rules::mod_message=last::mod_message;
    return true;
}();
inline void self_test() { supporter::self_test(); tips::self_test(); last::self_test(); smod::self_test(); }
} // namespace late
