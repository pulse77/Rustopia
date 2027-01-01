// SPDX-License-Identifier: MIT
// Worn item effects and the artifact slot. The state part of an effect (speed, punch,
// double jump) is summed by character_state.hpp; this header holds the rolled bonuses
// and GameClient::ToggleArtifact. Include after consumable_effects.hpp and dialogs.hpp.
#pragma once
namespace item_effects {
constexpr uint8_t artifact_type=107;
inline unsigned verify_catalog(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& e:table) if(e.item>=names.size() || names[e.item]!=e.item_name) {
        log("CATALOG item effect id "+std::to_string(e.item)+" is not "+e.item_name); ++bad;
    }
    return bad;
}
// Active effects: worn clothes, then the equipped artifact (InitializeEffects @004c4850).
template<class F> inline void each_worn(const Session& s,F f) {
    for(auto id:s.clothing) if(const auto* e=find(id)) f(*e);
    if(const auto* e=find(s.progress.artifact)) f(*e);
}
inline bool chance(int percent) { return percent>0 && side::random(100000)<percent*1000; } // RandomRangeFloat(0,100) < chance
inline void particle(uint8_t type,const Session&,float x,float y,float b,int delay=0) { side::world_packet(consumable_effects::effect_packet(type,x,y,0,b,delay)); }
// Update 36 (ScheduleParticleEffectV2; 5.63 140567dda reads the id from the net id field).
// The reference writes it to byte 7 only, so both are set.
inline wire::Bytes particle_v2(uint8_t type,float x,float y) {
    auto b=wire::update(36,{},int32_t(type),0);
    b[7]=type; wire::put_float(b,0x1c,x); wire::put_float(b,0x20,y);
    return b;
}
// GameClient::GainXP @0054ca60: effect bonus, then Food: Extra XP (mod 60, 25 %).
inline unsigned xp(const Session& s,unsigned amount) {
    int total=0;
    each_worn(s,[&](const Effect& e) { if(chance(e.xp_chance)) total+=e.xp; });
    if(total>0) if(const int divisor=100/total) { amount+=amount/unsigned(divisor); if(amount) particle(0x31,s,s.x+10,s.y+15,1); }
    if(playmod_manager::has(s,60) && side::random(100)<25) { amount*=2; if(amount) particle(0x31,s,s.x+10,s.y+15,1); }
    return amount;
}
// GameWorld::OnItemKilledSpawnItemsOnTile @0059d2b0, after the ordinary drop. `gems` is
// what the block is about to drop.
inline void smash_bonus(const Session& s,gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t item,unsigned& gems) {
    const float cx=float(x*32+16), cy=float(y*32+16);
    const auto flags=g.flags_of(item);
    const auto rarity=g.rarity_of(item);
    if(playmod_manager::has(s,180) && side::random(10)==0) { // Food: Breaking Gems
        ++gems; r.packets.push_back(consumable_effects::effect_packet(0x1c,cx,cy-10,0,1));
    }
    // Seed bonus (modifier 0x12) is not used by any item in the data.
    int blocks=0;
    if(rarity<999 && !(flags&gameplay::World::dropless)) each_worn(s,[&](const Effect& e) { if(chance(e.block_chance)) blocks+=e.block; });
    if(blocks>0) { g.spawn_scattered(r,x,y,item,1); r.packets.push_back(particle_v2(0x17,cx,cy)); }
    if(gems && playmod_manager::has(s,167) && side::random(10)==0) { // Gem Bonus
        gems*=2; r.packets.push_back(consumable_effects::effect_packet(0x1d,cx,cy,0,0,500));
    }
    float extra=0;
    each_worn(s,[&](const Effect& e) {
        if(!chance(e.gem_chance)) return;
        if(rarity<999 && !(flags&gameplay::World::seedless)) {
            int q=rarity>>2;
            if(q>1) { if(rarity<31) q=(q*3)>>2; extra=float(side::random(q)+1); } else extra=1;
        }
        extra=std::min(100.f,extra*float(e.gem)*.01f);
    });
    if(int(extra)>0) { gems+=unsigned(extra); r.packets.push_back(consumable_effects::effect_packet(0x1d,cx,cy,0,0,500)); }
}
// The world does not know the player, so the session names the actor around an edit.
inline const Session* actor=nullptr;
inline void smash_hook(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t item,unsigned& gems) {
    if(actor) smash_bonus(*actor,g,r,x,y,item,gems);
}
inline unsigned provider_hook() {
    int total=0;
    if(actor) each_worn(*actor,[&](const Effect& e) { total+=e.provider; });
    return unsigned(std::clamp(total,0,100));
}
struct Acting {
    explicit Acting(const Session& s) { actor=&s; gameplay::World::smash_bonus=smash_hook; gameplay::World::provider_bonus=provider_hook; }
    ~Acting() { actor=nullptr; }
};
// Digger's Spade (reference @005b61a4..@005b639f): the holder breaks Dirt, and Cave
// Background with nothing in front of it, in one hit.
constexpr uint16_t spade=2952;
inline bool digs(const Session& s,const gameplay::World& g,int x,int y) {
    if(s.clothing[5]!=spade || x<0 || x>=100 || y<0 || y>=60) return false;
    const auto at=size_t(y*100+x);
    return g.foreground[at]==2 || (!g.foreground[at] && g.background[at]==14);
}
// The flying pieces of the dug block, sent only when the punch went through.
inline void dug(gameplay::Result& r,int x,int y,uint16_t block) {
    if(r.event.rfind("DAMAGE",0)!=0 && r.event.rfind("BREAK",0)!=0) return;
    r.packets.insert(r.packets.begin(),side::particle(0x61,side::centre(size_t(y*100+x)),0,float(block)));
}
// OnTryingToUseASeedOnSomething @005a5400: Food: Tree Growth (mod 176, 1/20 of the grow
// time) and ApplyClientItemEffectGrowMods @00586c10, for planting and splicing.
inline void after_plant(ENetPeer* peer,const Session& s,gameplay::Result& r) {
    if(r.planted<0) return;
    auto& g=room().game;
    const auto t=g.trees.find(size_t(r.planted));
    if(t==g.trees.end()) return;
    auto& tree=t->second;
    uint32_t add=playmod_manager::has(s,176)?tree.duration/20:0;
    int total=0;
    each_worn(s,[&](const Effect& e) { if(chance(e.grow_chance)) total+=e.grow; });
    if(total>0 && 100/total) { consumable_effects::bubble(peer,s,"Accelerated tree growth!"); add+=tree.duration/uint32_t(100/total); }
    if(!add) return;
    tree.initial_age=std::min(tree.duration,tree.initial_age+add);
    r.packets.push_back(g.lock_update(size_t(r.planted)));
}
// CheckForResonanceWithArtifact @00776470 (5.63 14065a320, which adds level 6 and the Orb
// of Time): levels 2-6 pair with one clothing item.
inline bool resonates(uint16_t clothing,uint16_t artifact) {
    auto within=[&](int first) { return artifact>=first && artifact<=first+8; };
    return (clothing==3236 && within(5126)) || (clothing==3790 && within(5144)) || (clothing==4778 && within(5162)) || (clothing==310 && within(5180))
        || (clothing==3124 && ((artifact>=7168 && artifact<=7174) || artifact==9212));
}
// Tail of GameClient::ToggleClothing @005667d0 after putting something on.
inline void worn_with_artifact(ENetPeer* peer,const Session& s,uint16_t clothing) {
    if(resonates(clothing,s.progress.artifact))
        say(peer,"Your "+side::item_name(clothing)+" is resonating with your "+side::item_name(s.progress.artifact)+"!");
}
// ItemEffect::RemoveEffect @004c3480 plays a sound; adding one is silent.
inline void announce(ENetPeer* peer,const std::set<const playmods::Mod*>& before,const std::set<const playmods::Mod*>& after) {
    for(const auto& line:character_state::changes(before,after)) say(peer,line);
    for(const auto* mod:before) if(mod->id>=1000 && !after.count(mod)) { side::sfx(peer,"audio/dialog_confirm.wav"); break; }
}
// GameClient::ToggleArtifact @00538900, EquipArtifact @0051c870, UnEquipArtifact @0051c610.
inline bool toggle_artifact(ENetPeer* peer,Session& s,uint32_t item) {
    if(item>65535 || dialogs::item_action(item)!=artifact_type) return false;
    if(!s.inventory.quantity(uint16_t(item))) { side::send_inventory(peer,s); return true; }
    const auto before=character_state::active(s);
    const auto old=s.progress.artifact;
    for(auto id:s.clothing) if(old && resonates(id,old)) say(peer,"Your "+side::item_name(id)+" has returned to normal.");
    s.progress.artifact=old==item?0:uint16_t(item);
    announce(peer,before,character_state::active(s));
    if(s.progress.artifact) for(auto id:s.clothing) worn_with_artifact(peer,s,id);
    for(const auto& player:room().players) social::appearance(player.first,s);
    return true;
}
}
