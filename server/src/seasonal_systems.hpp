// SPDX-License-Identifier: MIT
#pragma once
// Systems included after item_effects.hpp, and the late:: hooks that dispatch to them.
#include "legendary_quests.hpp"
#include "seasonal_holidays.hpp"
#include "growganoth.hpp"
#include "pineapple_festival.hpp"
#include "valhowla.hpp"
#include "late_features.hpp"
namespace late {
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    return valhowla::tile_action(peer,s,item,x,y) || legendary::tile_action(peer,s,item,x,y) || growganoth::tile_action(peer,s,item,x,y)
        || seasonal::tile_action(peer,s,item,x,y) || features::tile_action(peer,s,item,x,y);
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    return legendary::handle_text(peer,s,which,f) || growganoth::handle_text(peer,s,which,f) || features::handle_text(peer,s,which,f);
}
inline bool command(ENetPeer* peer,Session& s,const std::string& text) { return legendary::command(peer,s,text) || features::command(peer,s,text); }
inline bool use_door(ENetPeer* peer,Session& s,unsigned index) { return features::use_door(peer,s,index); }
inline bool activate_item(ENetPeer* peer,Session& s,uint32_t id) { return features::activate_item(peer,s,id); }
inline void got_punched(ENetPeer* peer,Session& s,uint32_t by) { features::got_punched(peer,s,by); }
inline bool activate(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    return x<100 && y<60 && (legendary::activate(peer,s,x,y) || valhowla::activate(peer,s,x,y) || seasonal::activate(peer,s,x,y) || growganoth::activate(peer,s,x,y));
}
inline std::string wrench_extra(const Session& me,const Session& other) { return me.id==other.id?pineapples::wrench_line(me):""; }
inline void on_enter(ENetPeer* peer,Session& s) { seasonal::greet(peer,s); valhowla::on_enter(peer,s); features::on_enter(peer,s); features::first_news(peer,s); }
inline void on_leave(ENetPeer*,Session& s) { seasonal::still.erase(s.id); }
inline void on_death(Session&) {}
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}
inline uint64_t next_second=0;
inline void tick(uint64_t now) {
    seasonal::tick(now);
    growganoth::tick(now);
    if(now<next_second) return;
    next_second=now+1000;
    for(const auto& o:side::online()) side::in_room(o.world,[&] { pineapples::second(o.peer,*o.s); features::second(o.peer,*o.s); valhowla::expel(o.peer,*o.s); });
}
inline void after_edit(ENetPeer* peer,Session& s,const gameplay::Result& r) {
    auto work=std::move(seasonal::deferred);
    seasonal::deferred.clear();
    for(const auto& f:work) f(peer,s);
    features::after_edit(peer,s,r);
    if(r.picked_item) seasonal::picked(peer,s,r.picked_item);
}
inline bool join_filter(ENetPeer* peer,Session& s,const std::string& name) {
    // OnJoinRequest @0053c860 / MayEnterWorld @005f1b40.
    const int n=seasonal::blarney_number(name);
    if(n && (seasonal::stat(s,seasonal::blarney)>>(n-1)&1) && !seasonal::blarney_challenge()) {
        say(peer,"`2You already kissed this Blarney Stone today!``");
        return false;
    }
    return valhowla::may_join(peer,s,name);
}
inline void on_load() {
    valhowla::on_load();
    if(room().players.empty()) { growganoth::stand_in(room().game); seasonal::blarney_stand_in(room().game); }
}
inline void on_equip(ENetPeer* peer,Session& s,uint16_t item) {
    features::costumes(peer,s);
    if(item==features::gazette_item) features::news(peer); // ToggleClothing @005667d0
}
inline void credit(Session& s,uint8_t id,int64_t n,bool max) { seasonal::credit(s,id,n,max); }
inline std::string select_holiday(const std::string& text) { return seasonal::select(text); }
inline void removed(ENetPeer* peer,Session& s,uint16_t mod) { pineapples::removed(peer,s,mod); valhowla::removed(peer,s,mod); }
// World::harvest_special: OnPunchedTreeWithFruit @005a83b0 after the tree is gone.
inline bool harvest(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t seed,unsigned& fruit,bool& drops_seed) {
    if(legendary::harvested(g,r,x,y,seed)) return true;
    if(legendary::seed_only(seed)) { fruit=0; drops_seed=true; return false; }
    seasonal::harvested(g,r,x,y,seed,fruit);
    return false;
}
inline const bool hooked=[] {
    gameplay::World::harvest_special=harvest;
    gameplay::World::break_special=[](gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t block,const wire::Bytes& extra) {
        return seasonal::broke(g,r,x,y,block,extra) || features::chest(g,r,x,y,block);
    };
    gameplay::World::provider_special=seasonal::provider;
    gameplay::World::splice_special=features::splice;
    playmod_manager::on_removed=removed;
    consumable_items::eat_pineapple=pineapples::eaten;
    dialogs::drop_special=growganoth::dropped;
    daily_bonus::after_earn=features::bonus;
    lock_access::on_shared=features::lock_shared;
    modern_trade::on_world_bought=features::lock_bought;
    return true;
}();
inline void self_test() {}
} // namespace late
