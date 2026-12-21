// SPDX-License-Identifier: MIT
// Tiles that act on everybody in the world: the Xenonite Crystal and the jammers.
// Also the Bunny Egg that grows from Magic Eggs. Rules cite the historical server export.
#pragma once
namespace world_effects {
using namespace displays;
constexpr uint16_t xenonite=2072, xenonite_mod=86, bunny_egg=610, magic_egg=611;
constexpr uint16_t punch_jammer=1276, zombie_jammer=1278, signal_jammer=226, balloon_jammer=4884, ghost_charm=3750, antigravity=4992, guardian_pineapple=3616;
constexpr uint8_t kind_xenonite=18, kind_egg=15;
inline const std::pair<uint16_t,const char*> effect_names[]={
    {xenonite,"Xenonite Crystal"},{bunny_egg,"Bunny Egg"},{magic_egg,"Magic Egg"},{punch_jammer,"Punch Jammer"},{zombie_jammer,"Zombie Jammer"},
    {signal_jammer,"Signal Jammer"},{balloon_jammer,"Balloon Jammer"},{ghost_charm,"Ghost Charm"},{antigravity,"Antigravity Generator"},
    {guardian_pineapple,"Guardian Pineapple"},{4758,"Mini-Mod"},{4624,"Marshmallow"},{616,"Cuddly Bunny"},{618,"Psychotic Bunny"},
    {1548,"Easter Bonnet"},{1550,"Bubble Wings"},{1552,"Pet Bunny"},
};
inline unsigned verify_names(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& [id,name]:effect_names)
        if(id>=names.size() || names[id]!=name) { log(std::string("CATALOG world effect id ")+std::to_string(id)+" is not "+name); ++bad; }
    return bad;
}
// GameWorld::IsGhostJammed @00589660: ghosts and haunted events stay away. For the NPC code.
inline bool ghost_jammed() { return session_rules::jammer_active(ghost_charm); }

// --- Xenonite Crystal (extra kind 18: a byte and a 32-bit word of switches) ---------------
struct Power { const char* key; const char* name; bool word; uint32_t force, block; };
inline constexpr Power powers[]={ // dialog order of @006497a0
    {"dbl","Double Jump",false,1,2}, {"hig","High Jump",false,4,8}, {"asb","Heat Resist",true,1,2}, {"pun","Strong Punch",false,0x10,0x20},
    {"lng","Long Punch",true,4,8}, {"spd","Speedy",false,0x40,0x80}, {"lngb","Long Build",true,0x20,0x40},
};
constexpr uint32_t block_powerups=0x10; // in the word
struct Switches { uint8_t bits=0; uint32_t word=0; };
inline std::optional<unsigned> xenonite_tile() { // World::GetXenoniteTile
    const auto& fg=game().foreground;
    const auto at=std::find(fg.begin(),fg.end(),xenonite);
    if(at==fg.end()) return {};
    return unsigned(at-fg.begin());
}
inline std::optional<Switches> switches_at(unsigned index) {
    const auto* e=extra(index,kind_xenonite);
    if(!e || e->size()<6) return {};
    return Switches{(*e)[1],wire::at32(e->data()+2)};
}
// The Xenonite part of GameClient::SendCharFlags @00526680. Returns the change text.
inline std::string bend(const Switches& x,character_state::Stats& s) {
    std::string text;
    auto change=[&](auto& value,bool force,bool block,auto forced,auto blocked,bool below,bool above,const char* name) {
        if(force) { if(below) { value=forced; text+=std::string("`2")+name+" granted!`` "; } }
        else if(block && above) { value=blocked; text+=std::string("`6")+name+" blocked!`` "; }
    };
    const bool jump=s.flags&character_state::double_jump;
    uint32_t flag=s.flags&character_state::double_jump;
    change(flag,x.bits&1,x.bits&2,character_state::double_jump,0u,!jump,jump,"Double Jump");
    s.flags=(s.flags&~character_state::double_jump)|flag;
    change(s.gravity,x.bits&4,x.bits&8,700.f,1000.f,s.gravity>700,s.gravity<1000,"High Jump");
    change(s.knockback,x.bits&0x10,x.bits&0x20,500.f,200.f,s.knockback<500,s.knockback>200,"Strong Punch");
    change(s.speed,x.bits&0x40,x.bits&0x80,310.f,250.f,s.speed<310,s.speed>250,"Super Speed");
    change(s.punch_range,x.word&4,x.word&8,2,0,s.punch_range<2,s.punch_range>0,"Long Punch");
    change(s.fire,x.word&1,x.word&2,.5f,1.f,s.fire>.5f,s.fire<1,"Heat Resist");
    change(s.build_range,x.word&0x20,x.word&0x40,1,0,s.build_range<1,s.build_range>0,"Long Build");
    return text;
}
inline std::string last_change;
inline void stats_hook(const Session& s,character_state::Stats& stats) {
    last_change.clear();
    if(!playmod_manager::has(s,xenonite_mod)) return;
    const auto at=xenonite_tile();
    const auto x=at?switches_at(*at):std::nullopt;
    if(x) last_change=bend(*x,stats);
}
inline void tell(ENetPeer* peer,Session& s) {
    character_state::stats(s);
    if(!last_change.empty()) bubble(peer,s,"Xenonite has changed everyone's powers! "+last_change);
}
inline void toggle(bool on) { // GameWorld::XenoniteToggle @0058a8a0
    side::each_player([&](ENetPeer* peer,Session& s) {
        if(on && !playmod_manager::has(s,xenonite_mod))
            playmod_manager::apply(peer,s,playmod_manager::add(s,xenonite,xenonite_mod,0,gameplay::World::clock_ms()));
        else if(!on) playmod_manager::apply(peer,s,playmod_manager::remove(s,xenonite_mod));
        else side::each_player([&](ENetPeer* other,Session&) { character_state::send(other,s); });
        if(on) tell(peer,s);
    });
}
inline std::string xenonite_script(const Session& s,unsigned index) { // ShowXenoniteEdit @006497a0
    const auto x=switches_at(index).value_or(Switches{});
    std::string d=icon_header(xenonite,item_name(xenonite))+embed_tile(index)
        +"add_textbox|This crystal can either grant or block super powers for all players in your world! Any power that's unchecked will work as normal - people will have the power if they equip an item with it.|left|\nadd_spacer|small|\n";
    const bool edit=access(s,index);
    for(const auto& p:powers) {
        const auto bits=p.word?x.word:uint32_t(x.bits);
        const bool force=bits&p.force, block=bits&p.block;
        const std::string name=p.name;
        if(edit) d+=std::string("add_checkbox|checkbox_force_")+p.key+"|Force "+name+"|"+(force?"1":"0")+"\nadd_checkbox|checkbox_block_"
            +p.key+"|Block "+name+"|"+(block?"1":"0")+"\nadd_spacer|small|\n";
        else d+="add_textbox|"+(force?"`2"+name+" power is given to all players.``":block?"`6"+name+" power is blocked for all players.``"
            :name+" power can be used if equipped.")+"|left|\n";
    }
    const bool pwr=x.word&block_powerups;
    if(edit) return d+"add_checkbox|checkbox_block_pwr|Block Use of Powerups|"+(pwr?"1":"0")+"\nend_dialog|xenonite_edit|Cancel|Update|\n";
    if(pwr) d+="add_textbox|`6Temporary powerups like Balloons and Coffee are not usable.``|left|\n";
    return d+"end_dialog|xenonite_edit|OK||\n";
}
inline Switches parse_switches(const Fields& f) { // both boxes of a power checked means neither
    Switches out;
    auto on=[&](const std::string& key) { return value(f,"checkbox_"+key).substr(0,1)=="1"; };
    for(const auto& p:powers) {
        const bool force=on(std::string("force_")+p.key), block=on(std::string("block_")+p.key);
        if(force==block) continue;
        const auto bit=force?p.force:p.block;
        if(p.word) out.word|=bit; else out.bits|=uint8_t(bit);
    }
    if(on("block_pwr")) out.word|=block_powerups;
    return out;
}
inline void finish_xenonite(ENetPeer* peer,Session& s,const Fields& f) { // HandleXenoniteEdit @006403b0
    if(!f.count("checkbox_block_pwr")) return; // the viewer's OK carries no boxes
    const auto index=tile_from(s,f);
    if(!index || game().foreground[*index]!=xenonite) { bubble(peer,s,"Huh? The crystal is gone!"); return; }
    if(!access(s,*index)) { bubble(peer,s,"No hacking the crystal!"); return; }
    const auto x=parse_switches(f);
    wire::Writer e(8); e.u8(kind_xenonite); e.u8(x.bits); e.u32(x.word);
    set_extra(*index,e.data); changed(*index);
    world_say("The Xenonite Crystal has shifted...");
    toggle(true);
}
// IsPowerupBlockedByXenoniteCrystal @007f2cb0: a consumable whose playmod changes a power.
inline bool powerup(const playmods::Mod& m) {
    return m.speed || m.water || m.gravity || m.knockback || m.damage || m.punch_range || m.build_range || m.punch_fx || m.fire || (m.flags&0x10903);
}
inline std::string powerup_refusal(uint16_t item) { // OnUseConsumableItem 005c0430
    const auto row=consumables::table.find(item);
    if(row==consumables::table.end() || !row->second->mod) return "";
    const auto* mod=playmods::find(row->second->mod);
    if(!mod || !powerup(*mod)) return "";
    const auto at=xenonite_tile(); const auto x=at?switches_at(*at):std::nullopt;
    return x && (x->word&block_powerups)?"The Xenonite Crystal won't let me use "+item_name(item)+"!":"";
}

// --- Bunny Egg (extra kind 15: u32 eggs added) ----------------------------------------------
// BreakBunnyEgg @005ecff0; `r` returns a number in [0,n). Zero means the smasher is egged.
template<class Random> inline uint16_t egg_prize(uint32_t eggs,Random r) {
    if(eggs<100) return 0;
    if(eggs<200) return uint16_t(510+2*r(7));
    if(eggs<300) return 4624;
    if(eggs<400) return r(100)<5?618:616;
    if(eggs<500) return 1548;
    if(eggs<600) { static constexpr uint16_t v[]={502,500,498,508}; return v[r(4)]; }
    if(eggs<700) { static constexpr uint16_t v[]={524,506,504}; return v[r(3)]; }
    if(eggs<800) return uint16_t(1554+2*r(7));
    if(eggs<900) return 2558;
    return eggs<1000?1550:1552;
}
inline bool plant_egg(ENetPeer* peer,Session& s,unsigned index,uint16_t item) { // OnTryingToUseASeedOnSomething @005a5400
    const auto fg=game().foreground[index];
    if(fg!=bunny_egg && (fg || item!=magic_egg)) return false;
    if(item_action(item)!=19 || !access(s,index)) return false; // the ordinary edit answers these
    auto refuse=[&](const char* text) { bubble(peer,s,text); families::reconcile(peer,s,index); return true; };
    const uint16_t below=index+100<6000?game().foreground[index+100]:uint16_t(0);
    const int solid=below<game().item_collision.size()?game().item_collision[below]:0;
    if(solid!=1 && solid!=2 && solid!=4) return refuse("Can't plant a tree in the air!");
    if(item!=magic_egg) return refuse("Only Magic Eggs can be added to a Bunny Egg!");
    uint32_t eggs=0;
    if(fg) {
        const auto* e=extra(index,kind_egg);
        eggs=e && e->size()>=5?wire::at32(e->data()+1):0;
        if(eggs>=1000) return refuse("That egg can't get any bigger!");
        ++eggs;
    }
    game().foreground[index]=bunny_egg;
    wire::Writer e(8); e.u8(kind_egg); e.u32(eggs);
    set_extra(index,e.data);
    auto& t=game().fixture_tiles[index]; t.flags&=uint16_t(~0xe000u); // paint
    changed(index);
    take(peer,s,item,1);
    effect_at(index,fg?0x42:0x43);
    life_goals::earn(peer,s,4,game().rarity_of(item));
    return true;
}
// Called by World::edit when a foreground breaks; true replaces the ordinary drops.
inline bool egg_drops(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t broken) {
    if(broken!=bunny_egg) return false;
    const auto& e=g.broken_extra;
    const auto eggs=e.size()>=5 && e[0]==kind_egg?wire::at32(e.data()+1):0;
    const auto prize=egg_prize(eggs,[](int n) { return side::random(n); });
    if(!prize) r.credits.push_back({'e',0});
    else if(prize<g.item_actions.size()) g.spawn_at(r,float(x*32+8),float(y*32+8),prize,1);
    if(eggs>=1000) r.credits.push_back({'a',0x3e});
    r.packets.push_back(consumable_effects::effect_packet(0x43,float(x*32+16),float(y*32+16),0,0));
    return true;
}
inline void egged(ENetPeer* peer,Session& s) {
    const float x=s.x+10+float(side::random_range(-16,17)), y=s.y+15+float(side::random_range(-16,17));
    side::world_packet(consumable_effects::effect_packet(0x2a,x,y,0,0,300));
    const auto row=consumables::table.find(874); // the thrown Egg's playmod
    if(row!=consumables::table.end())
        playmod_manager::apply(peer,s,playmod_manager::add(s,874,row->second->mod,0,gameplay::World::clock_ms()));
}

// --- hooks ----------------------------------------------------------------------------------
inline bool tile(ENetPeer* peer,Session& s,uint32_t tool,uint32_t x,uint32_t y) {
    if(x>=100 || y>=60 || s.respawn_at || tool>65535) return false;
    const auto index=unsigned(y*100+x);
    const auto fg=game().foreground[index];
    if(tool==32) {
        if(fg!=xenonite || !lock_reach(s,int(x),int(y))) return false;
        show(peer,xenonite_script(s,index)); return true;
    }
    if(!within_reach(s,int(x),int(y))) return false;
    if(tool==18) { // asm 005b61cc: the bubble only; the punch still counts
        if((fg==balloon_jammer || fg==guardian_pineapple) && !undamaged(index)) bubble(peer,s,"Can't use "+item_name(fg)+" while damaged");
        return false;
    }
    return s.inventory.quantity(uint16_t(tool)) && plant_egg(peer,s,index,uint16_t(tool));
}
inline void after_edit(ENetPeer* peer,Session& s,const gameplay::Result& r) {
    if(r.broken_index>=0 && r.broken==xenonite) toggle(false);
    for(const auto& [kind,n]:r.credits) {
        if(kind=='q') quests::epic(peer,s,n);
        if(kind=='a') achievements::announce(peer,s,achievements::credit(s.progress,uint8_t(n),1,true));
        if(kind=='e') egged(peer,s);
    }
}
inline void on_enter(ENetPeer* peer,Session& s) { // GameWorld::AddClient @005a9f00
    const bool here=xenonite_tile().has_value();
    const auto change=here?playmod_manager::add(s,xenonite,xenonite_mod,0,gameplay::World::clock_ms()):playmod_manager::remove(s,xenonite_mod);
    playmod_manager::apply(peer,s,change);
    if(here) tell(peer,s);
}
inline void on_leave(Session& s) { playmod_manager::remove(s,xenonite_mod); }
} // namespace world_effects
