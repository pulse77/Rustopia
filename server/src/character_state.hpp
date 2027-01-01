// SPDX-License-Identifier: MIT
#pragma once
#include <set>
#include "../data/playmods.hpp"
#include "../data/item_effects.hpp"
#include "../data/punch_slots.hpp"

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
// One entry per worn granting item (each takes a PlayModManager slot).
inline std::vector<const playmods::Mod*> worn(const Session& actor) {
    std::vector<const playmods::Mod*> mods;
    for(auto id:actor.clothing) {
        auto found=grants.find(id);
        if(id && found!=grants.end()) mods.push_back(found->second);
        if(const auto* effect=item_effects::find(id)) mods.push_back(&effect->mod); // ItemEffectManager
    }
    if(const auto* effect=item_effects::find(actor.progress.artifact)) mods.push_back(&effect->mod);
    return mods;
}
// Worn and timed (consumable) mods; drives the mod-added/removed lines.
inline std::set<const playmods::Mod*> active(const Session& actor) {
    std::set<const playmods::Mod*> mods;
    for(const auto* mod:worn(actor)) mods.insert(mod);
    for(const auto& slot:actor.progress.mods) if(slot.mod) if(const auto* mod=playmods::find(slot.mod)) mods.insert(mod);
    return mods;
}
struct Stats {
    float speed=250, water=125, gravity=1000, knockback=200, acceleration=1200, fire=1;
    int damage_add=0, punch_range=0, build_range=0;
    uint8_t punch_fx=0;
    uint32_t flags=0, all_flags=0;
};
// The Xenonite Crystal of the current world (world_effects.hpp).
inline void (*world_powers)(const Session&,Stats&)=nullptr;
// The punch type of the worn clothes: the last slot that has one wins, as the mods of the
// reference do. Newer items without a mod have the type of their slot (punch_slots.hpp).
inline uint8_t punch_type(const Session& actor) {
    uint8_t type=0;
    uint16_t all[10]={};
    std::copy(std::begin(actor.clothing),std::end(actor.clothing),all);
    all[9]=actor.progress.artifact; // the tenth slot
    for(auto id:all) {
        uint8_t own=0;
        if(auto found=grants.find(id); id && found!=grants.end()) own=uint8_t(found->second->punch_fx);
        if(const auto* effect=item_effects::find(id); effect && effect->mod.punch_fx) own=uint8_t(effect->mod.punch_fx);
        if(!own) own=punch_slots::type_of(id);
        if(own) type=own;
    }
    return type;
}
// PlayModManager::GetActiveMods @007f1c90: every slot adds its deltas; High
// Jump (mod 6) counts once however many jetpacks are worn.
inline Stats stats(const Session& actor) {
    Stats s;
    auto mods=worn(actor);
    const auto clothes=mods.size();
    s.punch_fx=punch_type(actor);
    for(const auto& slot:actor.progress.mods) if(slot.mod) if(const auto* mod=playmods::find(slot.mod)) mods.push_back(mod);
    bool high_jump=false, dragoscarf=false, lightning=false;
    for(size_t i=0;i<mods.size();++i) {
        const auto* mod=mods[i];
        if(mod->id==6) { if(high_jump) continue; high_jump=true; }
        dragoscarf|=mod->id==174; lightning|=mod->id==193;
        s.speed+=mod->speed; s.water+=mod->water; s.gravity+=mod->gravity; s.knockback+=mod->knockback;
        s.damage_add+=mod->damage; s.punch_range+=mod->punch_range; s.build_range+=mod->build_range;
        s.fire+=float(mod->fire)/100;
        if(i>=clothes && mod->punch_fx) s.punch_fx=uint8_t(mod->punch_fx);
        s.all_flags|=mod->flags;
        s.flags|=mod->flags&verified_flags;
    }
    if(dragoscarf && s.damage_add<1) s.damage_add+=2;   // Dragoscarf
    if(lightning && s.speed<=250.1f) s.speed+=60;       // Lightning Trails
    if(world_powers) world_powers(actor,s);
    s.flags|=actor.character_flags;
    if(s.speed<=0) s.speed=0.01f;
    s.speed=std::clamp(s.speed,-240.f,430.f);
    if(s.speed<10) s.speed=10;
    if(s.water<=0) s.water=0.01f;
    s.water=std::min(s.water,245.f);
    s.gravity=std::max(s.gravity,-60.f);
    s.fire=std::max(s.fire,0.5f);
    s.punch_range=std::min(s.punch_range,2);
    return s;
}
// PlayMod::InitModBase @007ece80 re-sends the skin of a mod that sets one. The
// newest timed mod wins over worn items, which win over the chosen skin.
inline uint32_t skin(const Session& actor) {
    const TimedMod* newest=nullptr;
    for(const auto& slot:actor.progress.mods) {
        const auto* mod=slot.mod?playmods::find(slot.mod):nullptr;
        if(mod && mod->skin!=UINT32_MAX && (!newest || slot.start_ms>=newest->start_ms)) newest=&slot;
    }
    if(newest) return playmods::find(newest->mod)->skin;
    for(const auto* mod:worn(actor)) if(mod->skin!=UINT32_MAX) return mod->skin;
    return actor.skin;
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
    wire::put32(state, 44, actor.progress.hair); // GameClient::SendCharFlags @00526680: extra stat 0x82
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
