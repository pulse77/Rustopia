// SPDX-License-Identifier: MIT
#pragma once
#include <random>
#include "throw_packets.hpp"

// Consumables: gConsumables (initializer @00475430) dispatched by
// GameWorld::OnUseConsumableItem @005bf910, which did not decompile; rules come
// from its strings and calls (docs/research/server-parity/playmods-store.md 3).
// Implemented: every type-2 timed playmod, type-0 items that grant a playmod
// (eggs, tomato, ectoplasm, avocado, war balloons, wolf whistle, Fenrir),
// Antidote, Flipping Coin, type-3 food and the combine types 1, 8 and 10.
// consumable_effects.hpp adds Experience Potion, Birth Certificate, blasts,
// paint and hair dye; consumable_items.hpp the use gates and the remaining
// type-0 and type-6 items.
// Grow sprays (type 4) and the Water Bucket stay in gameplay.hpp.
namespace consumable_effects { inline bool use(ENetPeer*,Session&,uint16_t,int,int); }
namespace consumable_items {
inline bool use(ENetPeer*,Session&,uint16_t,int,int);
inline bool handle_text(ENetPeer*,Session&,const std::map<std::string,std::string>&);
inline void maybe_prize(ENetPeer*,Session&,uint16_t);
}
namespace consumables {
using playmods::Consumable;
inline std::map<uint16_t,const Consumable*> table;
inline std::string (*xenonite_block)(uint16_t)=nullptr; // world_effects.hpp: refusal, or ""
// Rows whose item (and combine product) still have the same name in the catalog.
inline void configure(const std::vector<std::string>& names) {
    table.clear();
    auto named=[&](uint16_t id,const char* name) { return id<names.size() && names[id]==name; };
    for(const auto& row:playmods::consumables)
        if(named(row.item,row.name) && (!row.result || named(row.result,row.result_name))) table[row.item]=&row;
}
inline bool implemented(const Consumable& c) {
    if(c.type==2 || c.type==3 || c.type==1 || c.type==8 || c.type==10) return true;
    return c.type==0 && (c.mod || c.item==752);
}
// Target bits of ConsumableDef.a (meanings inferred from the rows, I):
// 1 = use on a person, 2 = only on yourself, 4 = thrown at a tile,
// 16 = only on somebody else.
constexpr uint16_t on_person=1, self_only=2, on_tile=4, other_only=16;
struct Effect {
    bool handled=true;
    std::string refusal;                 // talk bubble / console text for the user
    unsigned consumed=0;                 // items removed from the user
    uint16_t give=0;                     // combine product (one)
    Session* holder=nullptr;             // who receives the mod change
    playmod_manager::Change change;
    std::vector<std::string> user_lines, world_lines;
    std::string bubble;                  // public talk bubble from the holder
    bool kill=false, hell=false;
};
// Resolves one use. target is the player standing on the used tile, if any.
// coin: 0/1 for the flipped coin (caller supplies randomness).
inline std::map<uint32_t,uint32_t> valentine_of; // PlayMod+8 of mod 19: holder -> partner, by connection
inline Effect resolve(Session& user,uint16_t item,Session* target,uint64_t now,int coin=0) {
    Effect e;
    const auto found=table.find(item);
    if(found==table.end() || !implemented(*found->second)) { e.handled=false; return e; }
    const auto& c=*found->second;
    const auto refuse=[&](const std::string& why) { e.refusal=why; return e; };
    if(!user.inventory.quantity(item)) return refuse("");
    const auto name=[](const Session& s) { return safe_name(s.name); };
    // Combine: need `need` of the item, get one `result`.
    if(c.type==1 || c.type==8 || c.type==10) {
        if(user.inventory.quantity(item)<c.need) return refuse(c.fail);
        auto next=user.inventory;
        if(!next.remove(item,c.need) || !next.add(c.result,1)) return refuse("You can't fit all that in your backpack!");
        e.consumed=c.need; e.give=c.result;
        if(*c.success) e.user_lines.push_back(c.success);
        return e;
    }
    if(c.item==752) { // Flipping Coin
        e.consumed=1;
        e.world_lines.push_back(name(user)+(coin?" flipped a coin... HEADS!":" flipped a coin... TAILS!"));
        return e;
    }
    // Who is affected.
    Session* holder=&user;
    if(c.target&(on_person|self_only|on_tile)) {
        if(!target) return refuse("Click on a person to use this.");
        holder=target;
    }
    if((c.target&self_only) && holder!=&user) return refuse(*c.refusal?c.refusal:"You can't use that here.");
    if((c.target&other_only) && holder==&user) return refuse("Use that on somebody else!");
    e.holder=holder;
    if(c.type==3) { // food: the eater says the line
        e.consumed=1; e.bubble=":D`#YUM!``";
        return e;
    }
    // War balloons are thrown by faction_warz.hpp; this is what is left without it.
    if(c.mod==195) {
        if(playmod_manager::has(user,195) || playmod_manager::has(user,199)) return refuse("You can't use that here.");
        if(playmod_manager::has(*holder,197) || playmod_manager::has(*holder,199)) return refuse("You can't use that here.");
    }
    if(c.item==782 && events::zombies_effects()) // AH_Zombie::EffectsActive
        return refuse("The g-Virus is unaffected by antidotes during this Pandemic!");
    if(c.item==782) { // Antidote: cures the g-Virus, then grants immunity
        e.change=playmod_manager::remove(*holder,34);
        e.world_lines.push_back(holder==&user?name(user)+" is cured!":name(user)+" cured "+name(*holder));
    }
    const auto change=playmod_manager::add(*holder,item,c.mod,0,now);
    if(!change.ok) {
        e.change.merge(change);
        if(!change.bubble.empty()) { e.bubble=change.bubble; e.change.bubble.clear(); }
        return e;
    }
    e.change.merge(change);
    e.consumed=1;
    // PlayMod::InitItemMod special cases.
    if(c.mod==12) e.kill=true;                                   // Fireball
    if(c.item==278) { e.kill=true; e.hell=true; }                // Curse Wand
    if(c.mod==19) valentine_of[holder->id]=user.id;
    if(c.mod==19) e.world_lines.push_back("`4>> `#"+name(user)+"`` is now `#"+name(*holder)+"``'s valentine!``");
    return e;
}

inline Session* person_at(int x,int y,const Session& user) {
    Session* found=nullptr;
    for(const auto& [peer,player]:room().players) {
        if(peer->state!=ENET_PEER_STATE_CONNECTED || player->respawn_at) continue;
        const int px=int((player->x+10)/32), py=int((player->y+15)/32);
        if(px!=x || py!=y) continue;
        if(player!=&user) return player; // prefer someone else over yourself
        found=player;
    }
    return found;
}
// Hook for a subtype-3 tile request carrying a consumable. Returns false when
// this server does not handle the item, so gameplay can process it.
inline bool handle(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    using V=wire::Variant;
    if(item>65535 || !table.count(uint16_t(item))) return false;
    const float dx=(s.x+10)-(x*32+16), dy=(s.y+15)-(y*32+16);
    if(x<0 || y<0 || x>=100 || y>=60 || std::sqrt(dx*dx+dy*dy)/32>10.5f) return false;
    if(consumable_items::use(peer,s,uint16_t(item),x,y)) return true;
    if(consumable_effects::use(peer,s,uint16_t(item),x,y)) return true;
    if(!implemented(*table.at(uint16_t(item)))) return false;
    static std::mt19937 rng{std::random_device{}()};
    auto e=resolve(s,uint16_t(item),person_at(x,y,s),gameplay::World::clock_ms(),int(rng()%2));
    if(!e.handled) return false;
    if(!e.refusal.empty())
        call(peer,{V::str("OnTalkBubble"),V::sint(int32_t(s.id)),V::str(e.refusal),V::sint(0),V::sint(1)});
    ENetPeer* holder_peer=e.holder?playmod_manager::peer_of(*e.holder):nullptr;
    if(e.holder) playmod_manager::apply(holder_peer,*e.holder,e.change);
    if(e.consumed) {
        // GameWorld::ConsumableConsume @005bf600: XP per item (x3 with Food:
        // Consumable XP, mod 190), achievement event 6, removal.
        s.inventory.remove(uint16_t(item),e.consumed);
        if(e.give) s.inventory.add(e.give,1);
        for(const auto& line:e.user_lines) say(peer,line);
        for(const auto& line:e.world_lines)
            for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED) say(other,line);
        if(!e.bubble.empty() && e.holder)
            for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED)
                call(other,{V::str("OnTalkBubble"),V::sint(int32_t(e.holder->id)),V::str(e.bubble),V::sint(0),V::sint(0)});
        if(table.at(uint16_t(item))->type==3 && e.holder) { // food, 005c1100..005c1219
            playmod_manager::play(*e.holder,"audio/eat.wav");
            const auto packet=throws::throw_at_player(s.id,e.holder->id,uint16_t(item),1);
            for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED) send_bytes(other,packet);
        }
        gain_xp(peer,s,e.consumed*(playmod_manager::has(s,190)?3:1));
        achievements::record(peer,s,achievements::consumed,e.consumed);
        if(item==2034 && e.consumed==200) achievements::announce(peer,s,achievements::credit(s.progress,78,1,true)); // We Are All Stardust
        consumable_items::maybe_prize(peer,s,uint16_t(item)); // Wasabi Peas
        log("CONSUMABLE item="+std::to_string(item)+" count="+std::to_string(e.consumed)
            +" holder="+std::to_string(e.holder?e.holder->id:s.id));
    } else if(!e.bubble.empty() && e.holder && holder_peer) {
        call(holder_peer,{V::str("OnTalkBubble"),V::sint(int32_t(e.holder->id)),V::str(e.bubble),V::sint(0),V::sint(0)});
    }
    // Reconcile the user's predicted inventory either way.
    send_bytes(peer,wire::update(9,s.inventory.serialize()));
    if(e.kill && e.holder && !e.holder->respawn_at) begin_death(*e.holder,"consumable",gameplay::World::clock_ms());
    if(e.hell && holder_peer && e.holder->world_name!="HELL") transfer(holder_peer,*e.holder,"HELL","");
    return true;
}
} // namespace consumables
