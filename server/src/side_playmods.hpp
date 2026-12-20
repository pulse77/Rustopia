// SPDX-License-Identifier: MIT
#pragma once
// Punishment and surgery playmods used by the moderation, surgery and event
// code. Unlike the slot-based manager in playmod_manager.hpp, which lives on a
// connected Session, these are keyed by a stable player key so bans, curses and
// tape outlast a disconnect, as the historical server kept them on the account.
//
// Playmod type ids are the historical server's ePlayModType values used by
// GameServer::ApplyPlayModToPerson @004fb950 and ClientSurgery.
#include <map>
#include <string>
#include <vector>

namespace playmod_api {
enum Type : uint16_t {
    ghost=0x03, freeze=0x0b, kick=0x0c, curse=0x0d, duct_tape=0x15, ban=0x1f,
    recovering=0x35, malpractice=0x36,
};
inline const char* name(uint16_t type) {
    switch(type) {
        case ghost: return "Ghost";
        case freeze: return "Freeze";
        case kick: return "Kick";
        case curse: return "Curse";
        case duct_tape: return "Duct Tape";
        case ban: return "Ban";
        case recovering: return "Recovering";
        case malpractice: return "Malpractice";
    }
    return "Unknown";
}
struct Active { uint64_t expires=0; std::string comment, issuer; };
// Player key -> playmod type -> state. In memory only, like the accounts.
inline std::map<std::string,std::map<uint16_t,Active>>& table() {
    static std::map<std::string,std::map<uint16_t,Active>> mods;
    return mods;
}
inline void apply(const std::string& key,uint16_t type,uint64_t duration_ms,uint64_t now,
                  const std::string& comment="",const std::string& issuer="") {
    table()[key][type]=Active{now+duration_ms,comment,issuer};
}
inline bool remove(const std::string& key,uint16_t type) {
    auto found=table().find(key);
    if(found==table().end() || !found->second.erase(type)) return false;
    if(found->second.empty()) table().erase(found);
    return true;
}
inline uint64_t remaining_ms(const std::string& key,uint16_t type,uint64_t now) {
    auto found=table().find(key);
    if(found==table().end()) return 0;
    auto mod=found->second.find(type);
    return mod==found->second.end() || mod->second.expires<=now?0:mod->second.expires-now;
}
inline bool active(const std::string& key,uint16_t type,uint64_t now) { return remaining_ms(key,type,now)>0; }
// Drop expired entries and report them so callers can undo client effects.
inline std::vector<std::pair<std::string,uint16_t>> expire(uint64_t now) {
    std::vector<std::pair<std::string,uint16_t>> gone;
    for(auto player=table().begin();player!=table().end();) {
        for(auto mod=player->second.begin();mod!=player->second.end();) {
            if(mod->second.expires<=now) { gone.emplace_back(player->first,mod->first); mod=player->second.erase(mod); }
            else ++mod;
        }
        player=player->second.empty()?table().erase(player):std::next(player);
    }
    return gone;
}
} // namespace playmod_api
