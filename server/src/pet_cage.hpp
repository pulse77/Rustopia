// SPDX-License-Identifier: MIT
// Battle Pet Cages (item 3548, extra kind 36: str16 name, u32 pet, u32 ability 1, u32
// ability 2): caging, gene-splicing, resequencing, and moving pets to and from the
// Battle Leash. The leash holds two pets in the player's stats 0x7b-0x80.
// Dialog battlecage: OnWrenchBattlePetCage @006789f0, HandleBattlePetCage @00685730.
#pragma once
namespace pet_cage {
using namespace displays;
namespace pb=pet_battles;
constexpr uint16_t cage=pb::cage_id, crispr=3668, resequencer=3670, world_lock=242;
constexpr uint8_t kind_cage=36;
inline unsigned verify_names(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& [id,name]:std::initializer_list<std::pair<uint16_t,const char*>>{{cage,"Battle Pet Cage"},{pb::leash_id,"Battle Leash"},
            {crispr,"CRISPR Technology"},{resequencer,"Genetic Resequencer"},{world_lock,"World Lock"}})
        if(id>=names.size() || names[id]!=name) { log(std::string("CATALOG pet cage id ")+std::to_string(id)+" is not "+name); ++bad; }
    return bad;
}
struct Cage { std::string name; std::array<uint32_t,3> pet{}; };
inline std::optional<Cage> read(unsigned index) {
    const auto* e=extra(index,kind_cage);
    if(!e) return {};
    Cage c; size_t at=0;
    c.name=text_at(*e,1,&at);
    if(at+12>e->size()) return {};
    for(size_t i=0;i<3;++i) c.pet[i]=wire::at32(e->data()+at+i*4);
    return c;
}
inline void write(unsigned index,const Cage& c) {
    wire::Writer e(64); e.u8(kind_cage); e.str16(c.name); for(auto id:c.pet) e.u32(id);
    set_extra(index,e.data); changed(index);
}
inline std::string species(const Cage& c) { return pb::full_name(int(c.pet[0]),int(c.pet[1]),int(c.pet[2])); }
inline std::string titled(const Cage& c) { return c.name+" the "+species(c); }
inline std::string random_name() { return std::string(pb::name_parts[side::random(50)])+pb::name_parts[side::random(50)]; } // GetRandomPart @00721190 twice
inline int element(uint32_t id) { const auto* d=pb::find(int(id)); return d?d->element:-1; }
inline std::string power(uint32_t id) { const auto* d=pb::find(int(id)); return d?pb::element_color(d->element)+d->power+"``":""; }
// GameWorld::SendToConsoleAndBubbleToAllDifferent
inline void announce(const Session& s,const std::string& console,const std::string& said) {
    side::each_player([&](ENetPeer* p,Session&) { say(p,console); session_rules::bubble_to(p,s.id,said); });
}
inline std::string title(unsigned index) {
    return "set_default_color|`o\nadd_label_with_icon|big|`wBattle Pet Cage``|left|"+std::to_string(cage)+"|\nadd_spacer|small|\n"+embed_tile(index);
}
inline std::string behaviour() {
    static constexpr const char* rows[]={"is sleeping in the back of the cage.","paces back and forth in the cage.","stares at you, unblinking.",
        "claws at the bars.","eyes you hungrily.","growls menacingly.","snarls and snaps as you get close.","bares razor fangs at you in silence."};
    return rows[side::random(8)];
}
inline void menu(ENetPeer* peer,Session& s,unsigned index) {
    const auto c=read(index);
    if(!c) return;
    auto d=title(index);
    const bool mine=access(s,index), leash=pb::has_leash(s);
    const auto held=pb::pets_of(s);
    const auto held_name=[&](size_t p) { const auto& n=s.progress.pet_names[p]; return n.empty()?pb::full_name(held[p*3],held[p*3+1],held[p*3+2]):n; };
    if(!c->pet[0]) {
        if(!mine) {
            d+=c->name.empty()?"add_textbox|This cage is empty.|left|\n":"add_textbox|This cage is empty, but labeled \""+c->name+"\".|left|\n";
            show(peer,d+"end_dialog|battlecage|Back away slowly||\n"); return;
        }
        d+="add_textbox|This cage is empty.|left|\nadd_item_picker|critter|`wCage Beast``|Select any pet to cage|\n";
        if(leash) {
            const std::string text=!held[0]?"Your Battle Leash is empty.":"Your Battle Leash contains "+held_name(0)+(held[3]?" and "+held_name(1):"")+".";
            d+="add_textbox|"+text+"|left|\n";
            if(held[0]) d+="add_button|dropoff1|Cage your "+held_name(0)+"|noflags|0|0|\n";
            if(held[3]) d+="add_button|dropoff2|Cage your "+held_name(1)+"|noflags|0|0|\n";
        }
        show(peer,d+"end_dialog|battlecage|Cancel||\n"); return;
    }
    d+="add_textbox|"+pb::element_color(element(c->pet[0]))+titled(*c)+"`` "+behaviour()+"|left|\n";
    if(!mine) {
        d+="add_textbox|`wAbilities:`` "+power(c->pet[0]);
        for(size_t i=1;i<3;++i) if(c->pet[i]) d+=", "+power(c->pet[i]);
        show(peer,d+"|left|\nend_dialog|battlecage|Back away slowly||\n"); return;
    }
    const auto ability=[&](uint32_t id) { return "add_label_with_icon|sml|"+pb::describe_power(int(id))+"|left|"+std::to_string(id)+"|\n"; };
    d+="add_smalltext|`wNatural ability:``|left|\n"+ability(c->pet[0]);
    for(int i=1;i<3;++i) {
        const auto n=std::to_string(i);
        if(c->pet[size_t(i)]) d+="add_smalltext|`wGene-spliced ability:``|left|\n"+ability(c->pet[size_t(i)])
            +"add_item_picker|replace"+n+"|Replace this ability|Select any pet to splice its genes|\n";
        else { d+="add_item_picker|replace"+n+"|Gene-splice a new ability|Select any pet to splice its genes|\n"; break; }
    }
    d+="add_smalltext|It costs 10 World Locks to splice in the genes from another creature and add or replace an ability. A Battle Pet needs 3 Abilities to be used in battles.|left|\n";
    if(s.inventory.quantity(resequencer) && c->pet[2]) d+="add_button|resequence|Resequence this pet's genome|noflags|0|0|\n";
    if(leash) d+="add_button|pickitup|Put "+c->name+" in your Battle Leash|noflags|0|0|\n";
    show(peer,d+"add_text_input|setname|Name:|"+c->name+"|20|\nend_dialog|battlecage|Cancel|Rename|\n");
}
inline void confirm_cage(ENetPeer* peer,Session& s,unsigned index,uint16_t item) {
    if(!pb::find(item)) { bubble(peer,s,"A "+item_name(item)+" would not make a very good Battle Pet."); return; }
    show(peer,title(index)+"add_textbox|Are you absolutely sure you want to `4permanently destroy`` your `2"+item_name(item)
        +"`` to make a Battle Pet? Once caged, a Battle Pet can never be removed because it becomes too dangerous. Destroying the Battle Pet Cage will also destroy the pet inside.|left|\n"
         "embed_data|critter|"+std::to_string(item)+"\nadd_button|docage|Yes, I am sure!|noflags|0|0|\nend_dialog|battlecage|Nevermind||\n");
}
inline void do_cage(ENetPeer* peer,Session& s,unsigned index,Cage c,uint16_t item) {
    if(!pb::find(item)) { bubble(peer,s,"A "+item_name(item)+" would not make a very good Battle Pet."); return; }
    if(c.pet[0]) { bubble(peer,s,"Something already lives in there!"); return; }
    if(!s.inventory.quantity(item)) { bubble(peer,s,"You don't have that item!"); return; }
    take(peer,s,item,1);
    c.pet={item,0,0}; c.name=random_name();
    write(index,c);
    announce(s,s.name+" has caged "+titled(c)+".","I have caged "+titled(c)+".");
    effect_at(index,0x2c);
}
// What stops splicing `item` into slot 1 or 2, or "".
inline std::string splice_problem(const Session& s,const Cage& c,uint16_t item) {
    if(!pb::find(item)) return "A "+item_name(item)+" has no Battle Pet abilities to splice!";
    if(!pb::find(int(c.pet[0]))) return "Whaaa....?!!";
    if(std::find(c.pet.begin(),c.pet.end(),uint32_t(item))!=c.pet.end()) return "Your pet already has that ability!";
    if(s.inventory.quantity(world_lock)<10) return "You don't have 10 World Locks!";
    if(!s.inventory.quantity(item)) return "You don't have that item!";
    return "";
}
inline void confirm_splice(ENetPeer* peer,Session& s,unsigned index,const Cage& c,int slot,uint16_t item) {
    if(const auto why=splice_problem(s,c,item); !why.empty()) { bubble(peer,s,why); return; }
    const bool other=element(item)!=element(c.pet[0]);
    if(other && !s.inventory.quantity(crispr)) { bubble(peer,s,"You can only splice creatures of the same element together without advanced technology!"); return; }
    auto d=title(index)+"add_textbox|Are you absolutely sure you want to `4permanently destroy`` your `2"+item_name(item)
        +"`` to gene-splice its ability into "+c.name+"? "+(other
            ?"Because this pet is of a different element, it will cost you `410 World Locks``, `41 CRISPR Technology``, and the item you are gene-splicing."
            :"This will cost you `410 World Locks`` and the item you are gene-splicing.")+"|left|\n";
    if(c.pet[size_t(slot)]) d+="add_textbox|You will also lose your pet's existing "+power(c.pet[size_t(slot)])+" ability.|left|\n";
    show(peer,d+"embed_data|replace"+std::to_string(slot)+"|"+std::to_string(item)+"\nadd_button|doreplace|Yes, I am sure!|noflags|0|0|\nend_dialog|battlecage|Nevermind||\n");
}
inline void do_splice(ENetPeer* peer,Session& s,unsigned index,Cage c,int slot,uint16_t item) {
    if(!slot) { bubble(peer,s,"Zorp?!?"); return; }
    if(const auto why=splice_problem(s,c,item); !why.empty()) { bubble(peer,s,why); return; }
    const bool other=element(item)!=element(c.pet[0]);
    // The reference took the locks and the pet before this check; nothing is taken here.
    if(other && !s.inventory.quantity(crispr)) { bubble(peer,s,"You need CRISPR Technology!"); return; }
    s.inventory.remove(world_lock,10); s.inventory.remove(item,1);
    if(other) s.inventory.remove(crispr,1);
    send_inventory(peer,s);
    if(slot==2 && !c.pet[1]) slot=1;
    c.pet[size_t(slot)]=item;
    write(index,c);
    side::world_say(s.name+" gene-spliced '"+power(item)+"' into "+c.name+".");
    bubble(peer,s,std::string("You spent 10 World Locks")+(other?", 1 CRISPR Technology,":"")+" and 1 "+item_name(item)
        +" to gene-splice the ability '"+power(item)+"' into your Battle Pet "+c.name+"!");
    effect_at(index,0x2c);
}
inline Cage resequenced(Cage c) { c.pet={c.pet[1],c.pet[2],c.pet[0]}; return c; }
inline void resequence(ENetPeer* peer,Session& s,unsigned index,const Cage& c,bool confirmed) {
    if(!s.inventory.quantity(resequencer)) { bubble(peer,s,"You don't have a Genetic Resequencer!"); return; }
    if(!c.pet[2]) { bubble(peer,s,"You need a completely spliced pet to resequence its genes."); return; }
    const auto next=resequenced(c);
    if(!confirmed) {
        const auto e=element(next.pet[0]);
        show(peer,title(index)+"add_textbox|Resequencing "+c.name+"'s genes will cost you 1 `5Genetic Resequencer``, and will leave it with the same 3 skills, but in a new order.|left|\n"
            "add_textbox|It will become a "+species(next)+", which looks like a "+pb::find(int(next.pet[0]))->name+", and is a"+((e==0 || e==2)?"n ":" ")
            +pb::element_color(e)+pb::element_name(e)+"`` pet.|left|\nadd_button|doresequence|Yes, I am sure!|noflags|0|0|\nend_dialog|battlecage|Nevermind||\n");
        return;
    }
    write(index,next);
    take(peer,s,resequencer,1);
    announce(s,s.name+" has resequenced "+c.name+"'s genes, it is now a "+species(next)+".","I have resequenced "+c.name+"'s genes, it is now a "+species(next)+"!");
    effect_at(index,0x2c);
}
inline void drop_off(Session& s,unsigned index,Cage c,size_t which) {
    auto held=pb::pets_of(s);
    if(c.pet[0] || !held[which*3]) return;
    for(size_t i=0;i<3;++i) c.pet[i]=uint32_t(held[which*3+i]);
    c.name=s.progress.pet_names[which].empty()?random_name():s.progress.pet_names[which];
    if(!which) { // the second pet moves up
        for(size_t i=0;i<3;++i) held[i]=held[3+i];
        s.progress.pet_names[0]=s.progress.pet_names[1];
    }
    for(size_t i=3;i<6;++i) held[i]=0;
    s.progress.pet_names[1].clear();
    pb::set_pets(s,held);
    write(index,c);
    pb::show_pet(s);
    announce(s,s.name+" caged "+titled(c)+".","I caged "+titled(c)+"!");
    effect_at(index,0x2c);
}
inline void pick_up(ENetPeer* peer,Session& s,unsigned index,Cage c) {
    if(!c.pet[0]) return;
    if(!c.pet[1] || !c.pet[2]) { bubble(peer,s,"A pet needs 3 powers to be put in a Battle Leash!"); return; }
    if(!pb::has_leash(s)) { bubble(peer,s,"You don't have a Battle Leash!"); return; }
    auto held=pb::pets_of(s);
    const size_t which=!held[0]?0:!held[3]?1:2;
    if(which==2) { bubble(peer,s,"Your Battle Leash is full, take somebody out of it!"); return; }
    for(size_t i=0;i<3;++i) held[which*3+i]=int(c.pet[i]);
    s.progress.pet_names[which]=c.name;
    pb::set_pets(s,held);
    const auto text=titled(c);
    write(index,Cage{});
    pb::show_pet(s);
    announce(s,s.name+" put "+text+" in their Battle Leash.","I stuffed "+text+" into my Battle Leash!");
    effect_at(index,0x2c);
}
inline void finish(ENetPeer* peer,Session& s,const Fields& f) {
    const auto index=tile_from(s,f);
    const auto c=index && game().foreground[*index]==cage && access(s,*index)?read(*index):std::nullopt;
    if(!c) return;
    const auto item=[&](const char* key) { long long n=0; return integer(value(f,key),n) && n>0 && n<=65535?uint16_t(n):uint16_t(0); };
    const auto critter=item("critter"), one=item("replace1"), two=item("replace2");
    const int slot=one?1:two?2:0;
    const auto button=value(f,"buttonClicked");
    if(button=="docage") { if(critter) do_cage(peer,s,*index,*c,critter); return; }
    if(button=="doreplace") { do_splice(peer,s,*index,*c,slot,one?one:two); return; }
    if(button=="doresequence" || button=="resequence") { resequence(peer,s,*index,*c,button[0]=='d'); return; }
    if(button=="dropoff1" || button=="dropoff2") { drop_off(s,*index,*c,button=="dropoff2"); return; }
    if(button=="pickitup") { pick_up(peer,s,*index,*c); return; }
    if(critter) {
        if(c->pet[0]) bubble(peer,s,"Something already lives in there!"); else confirm_cage(peer,s,*index,critter);
        return;
    }
    if(slot) { if(c->pet[0]) confirm_splice(peer,s,*index,*c,slot,one?one:two); return; }
    if(!c->pet[0] || !f.count("setname")) return;
    auto next=*c;
    next.name=clean(value(f,"setname"),20);
    if(next.name==c->name) return;
    if(next.name.empty()) { bubble(peer,s,"That's not a very appropriate name."); return; }
    write(*index,next);
    announce(s,s.name+" has renamed a "+species(next)+" '"+next.name+"'!","I renamed my "+species(next)+" '"+next.name+"'!");
}
inline bool tile(ENetPeer* peer,Session& s,uint32_t tool,uint32_t x,uint32_t y) {
    if(x>=100 || y>=60 || s.respawn_at || tool!=32 || game().foreground[y*100+x]!=cage || !lock_reach(s,int(x),int(y))) return false;
    menu(peer,s,unsigned(y*100+x));
    return true;
}
} // namespace pet_cage
