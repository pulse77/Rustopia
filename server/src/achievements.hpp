// SPDX-License-Identifier: MIT
#pragma once
#include "../data/store.hpp"

static void gain_xp(ENetPeer* peer,Session& s,unsigned amount);

// AchievementSystem @0087d8f0 rows and AchievementManager progress
// (docs/research/server-parity/playmods-store.md 6). Progress is kept in
// memory on the session; it is not saved.
namespace achievements {
constexpr int32_t earned=-2;
enum Event { smashed, placed, harvested, gem_balance, gems_spent, trashed, consumed, backpack, level,
             players_in_world };
// AchievementManager::AchievementEvent @00881bc0: each event feeds one family.
// Events 3, 4, 7, 8 and 9 raise progress to the value (GetCreditMax), the
// others add (GetCredit). Families 10-16 have no feature in this server.
struct Family { uint8_t ids[3]; bool max; };
inline constexpr Family families[]={
    {{6,7,8},false}, {{0,1,2},false}, {{3,4,5},false}, {{9,10,11},true}, {{12,13,14},true},
    {{15,16,17},false}, {{18,19,20},false}, {{21,22,23},true}, {{27,28,29},true}, {{31,32,33},true}};
inline std::vector<std::string> catalog_names;
inline void configure(const std::vector<std::string>& names) { catalog_names=names; }

// GetCredit @008817f0 / GetCreditMax @00881a70. Returns the ids reaching their goal.
inline std::vector<uint8_t> credit(PlayerProgress& p,uint8_t id,int64_t n,bool max) {
    auto& value=p.achievements.at(id);
    if(value==earned || n<=0) return {};
    const int64_t next=max?std::max<int64_t>(value,n):int64_t(value)+n;
    if(next>=int64_t(store_data::achievements[id].goal)) { value=earned; return {id}; }
    value=int32_t(std::min<int64_t>(next,INT32_MAX));
    return {};
}
inline std::vector<uint8_t> event(PlayerProgress& p,Event e,int64_t n) {
    std::vector<uint8_t> out;
    const auto& family=families[e];
    for(auto id:family.ids) for(auto got:credit(p,id,n,family.max)) out.push_back(got);
    return out;
}
// GameClient::AchievementFX @0052ee30 (+100 XP, no gems) and
// AchievementManager::GivePrizeItem @008812e0.
inline void announce(ENetPeer* peer,Session& s,const std::vector<uint8_t>& ids) {
    using V=wire::Variant;
    for(auto id:ids) {
        const auto& a=store_data::achievements[id];
        if(id==70) quests::epic(peer,s,24); // GetCreditMax @00881b65: Epic Quest 24
        for(const auto& [other,player]:room().players)
            if(other->state==ENET_PEER_STATE_CONNECTED && other!=peer)
                say(other,safe_name(s.name)+" `5earned the achievement \""+a.name+"\"!``");
        if(!peer) continue;
        call(peer,{V::str("OnTextOverlay"),V::str(std::string("You got the achievement \"")+a.name+"\"!")});
        say(peer,safe_name(s.name)+" `5earned the achievement \""+a.name+"\"!``");
        call_target(peer,s.id,{V::str("OnPlayPositioned"),V::str("audio/achievement.wav")});
        if(a.prize && a.prize<catalog_names.size() && catalog_names[a.prize]==a.prize_name && s.inventory.add(a.prize,1)) {
            say(peer,std::string("For achieving `#")+a.name+"``, you got a `2"+a.prize_name+"``!");
            send_bytes(peer,wire::update(9,s.inventory.serialize()));
        }
        const auto before=s.level;
        gain_xp(peer,s,100);
        if(s.level!=before) announce(peer,s,event(s.progress,level,s.level));
    }
}
inline void record(ENetPeer* peer,Session& s,Event e,int64_t n) { announce(peer,s,event(s.progress,e,n)); }
} // namespace achievements
