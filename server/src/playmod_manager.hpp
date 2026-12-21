// SPDX-License-Identifier: MIT
#pragma once

// Timed playmods per player: the historical server's PlayModManager
// (docs/research/server-parity/playmods-store.md 1.1-1.2). Clothing mods are
// derived from worn items in character_state.hpp; both share the 12 slots.
// Logic functions return a Change; apply() turns it into packets.
namespace playmod_manager {
constexpr unsigned slot_count=12;
constexpr uint32_t no_skin=UINT32_MAX;

// IntToTimeSeconds @004a0190: "2 days, 1 hour, 5 mins, 3 secs", zero units
// omitted, " min"/" hour"/" day" when the count is 1, "None" for zero.
inline std::string time_left(uint32_t seconds) {
    if(!seconds) return "None";
    std::string out;
    auto unit=[&](unsigned n,const char* one,const char* many) {
        if(!n) return;
        const auto part=std::to_string(n)+(n==1?one:many);
        out=out.empty()?part:part+", "+out;
    };
    unit(seconds%60," secs"," secs");
    unit(seconds/60%60," min"," mins");
    unit(seconds/3600%24," hour"," hours");
    unit(seconds/86400," day"," days");
    return out;
}
struct Change {
    std::vector<std::string> lines;   // console lines for the holder
    std::vector<std::string> sounds;  // played at the holder's position
    std::string bubble;               // private talk bubble for the holder
    bool state=false, skin=false, ok=true;
    std::vector<uint16_t> removed;    // mods that ended, for PlayMod::RemoveItemEffect @007eead0
    void merge(const Change& other) {
        lines.insert(lines.end(),other.lines.begin(),other.lines.end());
        sounds.insert(sounds.end(),other.sounds.begin(),other.sounds.end());
        if(!other.bubble.empty()) bubble=other.bubble;
        state|=other.state; skin|=other.skin;
        removed.insert(removed.end(),other.removed.begin(),other.removed.end());
    }
};
inline uint64_t end_ms(const TimedMod& slot) { return slot.start_ms+uint64_t(slot.duration)*1000; }
inline uint32_t remaining(const TimedMod& slot,uint64_t now) {
    return now>=end_ms(slot)?0:uint32_t((end_ms(slot)-now+999)/1000);
}
// PlayModManager::IsFoodMod @007f26f0.
inline bool food(uint16_t mod) { return mod==60 || (mod>=175 && mod<=181) || mod==184 || mod==190; }
// Pineapple Magic 112-115 and Super Pineapple Magic 186-189 (AddItemMod @007ef7e0).
inline bool pineapple(uint16_t mod) { return (mod>=112 && mod<=115) || (mod>=186 && mod<=189); }
inline unsigned used(const Session& s) {
    unsigned n=unsigned(character_state::worn(s).size());
    for(const auto& slot:s.progress.mods) n+=slot.mod!=0;
    return n;
}
inline TimedMod* timed(Session& s,uint16_t mod) {
    for(auto& slot:s.progress.mods) if(slot.mod && slot.mod==mod) return &slot;
    return nullptr;
}
inline bool has(const Session& s,uint16_t mod) {
    for(const auto& slot:s.progress.mods) if(slot.mod==mod && mod) return true;
    for(const auto* worn:character_state::worn(s)) if(worn->id==mod) return true;
    return false;
}
// PlayMod::RemoveMod @007ee140: off line only when the off message is set,
// skin restored, dialog_confirm.wav, state re-sent.
inline void remove_slot(TimedMod& slot,Change& c) {
    if(const auto* mod=playmods::find(slot.mod)) {
        if(*mod->off) c.lines.push_back(std::string(mod->off)+" (`$"+mod->name+"`` mod removed)");
        c.skin|=mod->skin!=no_skin;
    }
    c.sounds.push_back("audio/dialog_confirm.wav");
    c.state=true;
    c.removed.push_back(slot.mod);
    slot={};
}
inline Change remove(Session& s,uint16_t mod) {
    Change c;
    if(auto* slot=timed(s,mod)) remove_slot(*slot,c);
    return c;
}
// PlayModManager::KillWeakestSlot @007ef2e0: the timed mod with the least time
// left, trying removal priority 5 first, then 4..1. Priority 0 is never evicted.
inline bool kill_weakest(Session& s,uint64_t now,Change& c) {
    for(int prio=5;prio>=1;--prio) {
        TimedMod* weakest=nullptr;
        for(auto& slot:s.progress.mods) {
            const auto* mod=slot.mod?playmods::find(slot.mod):nullptr;
            if(!mod || mod->prio!=prio) continue;
            if(!weakest || remaining(slot,now)<remaining(*weakest,now)) weakest=&slot;
        }
        if(weakest) { remove_slot(*weakest,c); return true; }
    }
    return false;
}
// PlayModManager::AddItemMod @007ef7e0 and PlayMod::InitItemMod @007ed410.
// seconds 0 = the table duration. No stacking: holding the mod already only
// replays its sound (the timer restarts, I).
inline Change add(Session& s,uint16_t item,uint16_t mod_id,uint32_t seconds,uint64_t now) {
    Change c;
    const auto* mod=playmods::find(mod_id);
    if(!mod) { c.ok=false; return c; }
    if(pineapple(mod_id))
        for(const auto& slot:s.progress.mods) if(pineapple(slot.mod)) {
            c.ok=false; c.bubble="I already have Pineapple Magic!"; return c;
        }
    const auto duration=seconds?seconds:mod->duration;
    if(auto* slot=timed(s,mod_id)) {
        slot->item=item; slot->start_ms=now; slot->duration=duration;
        if(*mod->sound) c.sounds.push_back(mod->sound);
        return c;
    }
    if(has(s,mod_id)) { if(*mod->sound) c.sounds.push_back(mod->sound); return c; }
    if(food(mod_id))
        for(auto& slot:s.progress.mods) if(slot.mod && food(slot.mod)) remove_slot(slot,c);
    if(used(s)>=slot_count && !kill_weakest(s,now,c)) { c.ok=false; return c; }
    for(auto& slot:s.progress.mods) {
        if(slot.mod) continue;
        slot={mod_id,item,now,duration};
        break;
    }
    if(!timed(s,mod_id)) { c.ok=false; return c; } // every slot taken by worn items
    std::string line=mod->on;
    line+=" (`$"+std::string(mod->name)+"`` mod added";
    if(duration) line+=", `$"+time_left(duration)+"`` left";
    c.lines.push_back(line+")");
    if(*mod->sound) c.sounds.push_back(mod->sound);
    c.state=true; c.skin=mod->skin!=no_skin;
    return c;
}
// PlayModManager::Update @007f0820 / PlayMod::Update @007eeea0: a timed mod
// ends when start + duration < now.
inline Change expire(Session& s,uint64_t now) {
    Change c;
    for(auto& slot:s.progress.mods)
        if(slot.mod && slot.duration && end_ms(slot)<now) remove_slot(slot,c);
    return c;
}
// PlayModManager::OnWearClothes @007f02d0: a newly worn item takes a slot,
// evicting the weakest timed mod when all 12 are full.
inline Change fit(Session& s,uint64_t now) {
    Change c;
    while(used(s)>slot_count && kill_weakest(s,now,c)) {}
    return c;
}

inline ENetPeer* peer_of(const Session& s) {
    for(const auto& [peer,player]:room().players) if(player==&s) return peer;
    return nullptr;
}
inline void play(const Session& s,const std::string& sound) {
    for(const auto& [other,player]:room().players)
        if(other->state==ENET_PEER_STATE_CONNECTED)
            call_target(other,s.id,{wire::Variant::str("OnPlayPositioned"),wire::Variant::str(sound)});
}
inline void (*on_removed)(ENetPeer*,Session&,uint16_t)=nullptr;
inline void apply(ENetPeer* peer,Session& s,const Change& c) {
    if(!peer || peer->state!=ENET_PEER_STATE_CONNECTED) return;
    for(const auto& line:c.lines) say(peer,line);
    if(!c.bubble.empty())
        call(peer,{wire::Variant::str("OnTalkBubble"),wire::Variant::sint(int32_t(s.id)),
                   wire::Variant::str(c.bubble),wire::Variant::sint(0),wire::Variant::sint(0)});
    for(const auto& sound:c.sounds) play(s,sound);
    if(c.skin || c.state)
        for(const auto& [other,player]:room().players) {
            if(other->state!=ENET_PEER_STATE_CONNECTED) continue;
            if(c.skin) social::appearance(other,s); // skin, clothing and state
            else character_state::send(other,s);
        }
    if(on_removed) for(auto mod:c.removed) on_removed(peer,s,mod);
}
// Called by the game loop for the selected room.
inline void tick(uint64_t now) {
    for(const auto& [peer,player]:room().players) {
        if(now<player->progress.mods_ticked+1000) continue;
        player->progress.mods_ticked=now;
        apply(peer,*player,expire(*player,now));
    }
}
} // namespace playmod_manager
