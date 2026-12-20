// SPDX-License-Identifier: MIT
#pragma once
#include <set>
#include "../data/playmods.hpp"

// Character state (update 20) and extra modifiers (45). Packet offsets below
// include the four-byte ENet application type. 5.63 receiver evidence is in
// ../state-evidence.md. Values come from the historical server's playmod
// system: SendCharFlags @00526680 and PlayModManager::GetActiveMods
// @007f1c90 (docs/research/server-parity/playmods-store.md, sections 1.3-1.5).
namespace character_state {
constexpr uint32_t double_jump = 2;
// Only the double-jump bit is confirmed for 5.63 (5.43 CHAR_FLAG_DOUBLE_JUMP).
// Other historical flag bits are cosmetic and unverified, so they are not sent.
constexpr uint32_t verified_flags = double_jump;

// Clothing grants keyed by item id, kept only where the installed catalog
// still names the same item as the historical table.
inline std::map<uint16_t,const playmods::Mod*> grants;
inline void configure(const std::vector<std::string>& names) {
    grants.clear();
    for(const auto& grant:playmods::clothing) {
        if(grant.item>=names.size() || names[grant.item]!=grant.name) continue;
        for(const auto& mod:playmods::mods) if(mod.id==grant.mod) grants[grant.item]=&mod;
    }
}
inline std::set<const playmods::Mod*> active(const Session& actor) {
    std::set<const playmods::Mod*> mods;
    for(auto id:actor.clothing) {
        auto found=grants.find(id);
        if(id && found!=grants.end()) mods.insert(found->second); // a mod counts once
    }
    return mods;
}
struct Stats {
    float speed=250, water=125, gravity=1000, knockback=200, acceleration=1200;
    int damage_add=0, punch_range=0, build_range=0;
    uint8_t punch_fx=0;
    uint32_t flags=0;
};
inline Stats stats(const Session& actor) {
    Stats s;
    for(const auto* mod:active(actor)) {
        s.speed+=mod->speed; s.water+=mod->water; s.gravity+=mod->gravity; s.knockback+=mod->knockback;
        s.damage_add+=mod->damage; s.punch_range+=mod->punch_range; s.build_range+=mod->build_range;
        if(mod->punch_fx) s.punch_fx=uint8_t(mod->punch_fx);
        s.flags|=mod->flags&verified_flags;
    }
    s.flags|=actor.character_flags;
    if(s.speed<=0) s.speed=0.01f;
    s.speed=std::clamp(s.speed,-240.f,430.f);
    if(s.speed<10) s.speed=10;
    if(s.water<=0) s.water=0.01f;
    s.water=std::min(s.water,245.f);
    s.gravity=std::max(s.gravity,-60.f);
    s.punch_range=std::min(s.punch_range,2);
    return s;
}
// GameClient::GetPunchDamage @00518640.
inline unsigned punch_damage(const Session& actor) { return unsigned(std::max(0,6+stats(actor).damage_add)); }

template<class Emit>
inline void emit(const Session& actor, Emit output) {
    const auto s=stats(actor);
    auto state = wire::update(20, {}, int32_t(actor.id), int32_t(s.flags));
    state[5] = s.punch_fx;
    state[6] = uint8_t(128+std::clamp(s.build_range,-128,127));
    state[7] = uint8_t(128+std::clamp(s.punch_range,-128,127));
    wire::put32(state, 12, 0xff);          // pupil color (5.43 constructor default)
    wire::put_float(state, 20, s.water);
    wire::put_float(state, 28, s.acceleration);
    wire::put_float(state, 32, s.knockback);
    wire::put_float(state, 36, s.speed);
    wire::put_float(state, 40, s.gravity);
    wire::put32(state, 52, UINT32_MAX);    // eye color
    output(state);
    // 5.63 0x140521790 clears jump grants. Only reapply active grants, and
    // always after the reset, on the same ordered channel.
    if(actor.jump_mods)
        output(wire::update(45, {actor.jump_mods}, int32_t(actor.id), 0));
}

inline void send(ENetPeer* peer, const Session& actor) {
    emit(actor, [peer](const wire::Bytes& bytes) { send_bytes(peer, bytes); });
}
// PlayMod::InitClothesMod @007ed060 and RemoveMod @007ee140 console lines.
inline std::vector<std::string> changes(const std::set<const playmods::Mod*>& before,
                                        const std::set<const playmods::Mod*>& after) {
    std::vector<std::string> lines;
    for(const auto* mod:before) if(!after.count(mod) && *mod->off)
        lines.push_back(std::string(mod->off)+" (`$"+mod->name+"`` mod removed)");
    for(const auto* mod:after) if(!before.count(mod))
        lines.push_back(std::string(mod->on)+" (`$"+mod->name+"`` mod added)");
    return lines;
}
}
