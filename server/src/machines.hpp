// SPDX-License-Identifier: MIT
// Machines: Clothing Compactor, Food Grinder, DNA Extractor and Processor, Stuff-4-Toys
// Box, Howler (blaster), Autoclave, Geiger Charger, Forge and Anvil, Steam Organ and
// Balloon-O-Matic. Rules cite the historical server export.
#pragma once
namespace consumable_items { inline std::string gate(const Session&,uint16_t); }
namespace machines {
using namespace displays;
constexpr uint16_t compactor=2452, grinder=4582, extractor=4124, extractium=4234, processor=4080, toy_box=4264, autoclave=4322;
constexpr uint16_t charger=4654, geiger=2204, dead_geiger=2286, organ=3282, anvil=3176, forge=3194, smithing_tools=3180;
constexpr uint16_t smithing_ring=3174, smithing_apron=3178, gem=112, garbage=856, mystery_dress=2644;
constexpr uint8_t kind_organ=30, kind_charger=57, kind_forge=27, stat_donated=0x8b;
inline const std::pair<uint16_t,const char*> machine_names[]={
    {compactor,"Clothing Compactor"},{grinder,"Food Grinder"},{extractor,"DNA Extractor"},{extractium,"Extractium Ore"},{processor,"DNA Processor"},
    {toy_box,"Stuff-4-Toys Box"},{autoclave,"Autoclave"},{charger,"Geiger Charger"},{geiger,"Geiger Counter"},{dead_geiger,"Dead Geiger Counter"},
    {organ,"Steam Organ"},{anvil,"Anvil"},{forge,"Forge"},{smithing_tools,"Crystal Smithing Tools"},{smithing_ring,"Ring Of Smithing"},
    {smithing_apron,"Blacksmith's Apron"},{garbage,"Garbage"},{mystery_dress,"Mystery Dress"},{2462,"Patchwork Quilt"},{5010,"Plate Greaves"},
    {3942,"Dino Ribcage"},{3946,"Ancient Plant Seed"},{3948,"Amber Block"},{3950,"T-Rex Skull"},{4082,"Dino DNA Strand A-273"},
    {4090,"Plant DNA Strand X-277"},{4120,"Raptor DNA Strand Alpha"},{4122,"Raptor DNA Strand Omega"},{4110,"Flowersaurus Rex"},
    {1258,"Surgical Sponge"},{4318,"Surgical Lab Kit"},{3210,"Icy Heart Of Winter"},{3244,"Icy Axe Blade"},{4538,"Bridle Design"},
    {4544,"Cosmic Bridle"},{3614,"Pick Blade"},{3690,"Buckle Design"},{3692,"Iron Buckle"},{4286,"Stuff-4-Toys Shirt"},
    {4288,"Present Goblin Home Edition"},{4292,"Stuff-4-Toys Tote Bag"},{4344,"Howler"},{4830,"Balloon-O-Matic"},
};
// Words the client is never sent: DNA Processor strands; Howler {seconds, speed, disabled}.
// Saved in the world file behind tag 'M' (persistence.hpp).
using Words=std::vector<uint32_t>;
inline std::map<std::string,std::map<unsigned,Words>> store;
inline Words* words(unsigned index) {
    const auto w=store.find(travel::world());
    if(w==store.end()) return nullptr;
    const auto t=w->second.find(index);
    return t==w->second.end()?nullptr:&t->second;
}
inline void keep(unsigned index,Words v) { store[travel::world()][index]=std::move(v); room().dirty=true; }

inline std::string an(const std::string& name) { return families::article_of(name)+" "+name; }
inline bool reserved_tool(uint16_t item) { const auto a=item_action(item); return a==18 || a==28; } // backgrounds go behind the machine
inline std::string embed_item(uint16_t item) { return "embed_data|itemID|"+std::to_string(item)+"\n"; }
inline bool item_and_count(const Fields& f,uint16_t& item,long long& count) {
    long long id=0;
    if(!integer(value(f,"itemID"),id) || id<=0 || id>65535 || !integer(value(f,"count"),count)) return false;
    item=uint16_t(id); return true;
}

// --- Clothing Compactor (dialog compactor) ------------------------------------------------
// ItemInfoManager::GetBaseItem @00773a20: recolours map to the first item of their family.
inline uint16_t base_item(uint16_t id,uint16_t flags) {
    if(!(flags&0x800)) return id;
    struct Range { uint16_t start,length; };
    static constexpr Range ranges[]={{0x246,10},{0x268,4},{0x272,0x18},{0x2e6,8},{0x322,0xc},{0x81a,0x78},{0x892,10},{0x8f4,10},{0x904,10},
        {0x910,10},{0x91c,10},{0xa58,0xc},{0xa64,0xc},{0xa7c,0xc},{0xa70,0xc},{0xafe,0x14},{0xb12,0x14},{0xdac,0xc},{0xd96,0x10},{0x12b0,8}};
    if((id>=0x4ea && id<0x4ea+0xe) || (id>=0x10d4 && id<0x10d4+0xc)) return uint16_t(0x4ea+id%2);
    for(const auto& r:ranges) if(id>=r.start && id<r.start+r.length) return uint16_t(r.start+id%2);
    return id;
}
inline std::optional<std::pair<uint16_t,uint16_t>> ingredients(uint16_t item) { // the two seeds of the item's seed
    for(const auto& [pair,result]:game().splice_recipes) if(result==item+1) return std::make_pair(uint16_t(pair.first),uint16_t(pair.second));
    return {};
}
// RecycleGemAmount @008ae270 for one item. The per-item override (ItemInfo+0x90) is
// server data the export does not contain, so only the rarity rule applies.
inline unsigned recycle_gems(uint16_t item) {
    const auto rarity=game().rarity_of(item);
    unsigned high=rarity>>2;
    if(rarity==999 || rarity==1 || !ingredients(item)) high=0;
    else if(rarity<31) high=(high*3)>>2;
    high=std::min(high,250u);
    return unsigned(side::random(20)==0)+unsigned(side::random_range(0,int(high)+1));
}
struct Choice { uint16_t item; int weight; };
inline std::vector<Choice> compactor_choices(uint16_t item,uint16_t base,unsigned rarity,uint16_t seed_a,uint16_t seed_b) { // 0068b3a0
    std::vector<Choice> out={{garbage,1000},{gem,1000},{2462,100}};
    if(rarity>50) for(const auto& c:{Choice{2454,10},{2456,10},{2460,10},{2458,10},{2936,10},{3178,2},{5010,10}}) out.push_back(c);
    if(item>=0xa58 && item<0xa58+0x17) out.push_back({mystery_dress,100});
    out.push_back({uint16_t(base+1),100});
    out.push_back({seed_a,2000}); out.push_back({seed_b,2000});
    for(auto seed:{seed_a,seed_b}) { // grown items, except the egg and core whose seeds are the item
        auto grown=uint16_t(seed-1);
        if(grown==610) grown=611; else if(grown==4454) grown=4455;
        out.push_back({grown,500});
    }
    return out;
}
inline uint16_t pick(const std::vector<Choice>& rows) {
    int total=0; for(const auto& r:rows) total+=r.weight;
    int n=side::random(total);
    for(const auto& r:rows) { if(n<r.weight) return r.item; n-=r.weight; }
    return rows.back().item;
}
inline std::string crush_refusal(uint16_t item,uint16_t& base) {
    if(item_action(item)!=20) return "`5[`2I can only crush clothing in here!``]``";
    base=base_item(item,uint16_t(game().flags_of(item)));
    const auto parts=ingredients(base);
    if(!parts) return "`5[`2Only spliceable clothing can be crushed!``]``";
    if((game().flags_of(base)&0x8400) || game().rarity_of(base)>200) return "`5[`2Those clothes are too fancy to destroy!``]``";
    for(auto seed:{parts->first,parts->second}) if(seed==2035 || seed==2037) return "`5[`2Those clothes are too cosmic to destroy!``]``";
    return "";
}
inline void compactor_info(ENetPeer* peer,unsigned index) {
    show(peer,header(index,item_name(compactor))+"add_textbox|Tap (almost) any clothing on this device to crush it down, permanently destroying it. If you just have extra clothes taking up space, crush 'em!|left|\n"
        "add_textbox|The results may surprise you! But probably you will get seeds or gems.|left|\nend_dialog|compactor|Thanks for the info!||\n");
}
constexpr const char* beware="add_textbox|`4Beware:`` If you don't have room in your inventory for the resulting items, they will drop on the floor.|left|\n";
inline void use_compactor(ENetPeer* peer,Session& s,unsigned index,uint16_t item) { // OnDropItemOnCompactor @0067d150
    uint16_t base=0;
    if(const auto why=crush_refusal(item,base); !why.empty()) { bubble(peer,s,why); return; }
    const auto n=std::to_string(s.inventory.quantity(item));
    show(peer,icon_header(item,"Crush "+item_name(item)+"?")+"add_textbox|You have "+n+" "+item_name(item)+". How many will you crush?|left|\n"+beware
        +"add_text_input|count||"+n+"|5|\n"+embed_item(item)+embed_tile(index)+"end_dialog|compactor|Cancel|OK|\n");
}
inline std::string and_list(const std::vector<std::string>& parts) { // "a, b, and c"; two parts read "a, and b"
    std::string out;
    for(size_t i=0;i<parts.size();++i) out+=(i?", ":"")+std::string(i && i+1==parts.size()?"and ":"")+parts[i];
    return out;
}
inline void finish_compactor(ENetPeer* peer,Session& s,const Fields& f) { // HandleCompactor @0068b1e0
    uint16_t item=0,base=0; long long count=0;
    if(!item_and_count(f,item,count)) return;
    const auto index=tile_from(s,f);
    if(!index || game().foreground[*index]!=compactor) { bubble(peer,s,"The Compactor has vanished!"); return; }
    if(!count || !access(s,*index)) return;
    if(count<0) { bubble(peer,s,"Nice try, kiddo."); return; }
    if(const auto why=crush_refusal(item,base); !why.empty()) { bubble(peer,s,why); return; }
    if(s.inventory.quantity(item)<count) { bubble(peer,s,"`5[`2You don't have that many!``]``"); return; }
    take(peer,s,item,unsigned(count));
    gain_xp(peer,s,unsigned(count));
    const auto parts=*ingredients(base);
    const auto rows=compactor_choices(item,base,game().rarity_of(base),parts.first,parts.second);
    std::vector<std::pair<uint16_t,unsigned>> got;
    for(long long i=0;i<count;++i) {
        const auto result=pick(rows);
        const unsigned amount=result==gem?std::max(1u,recycle_gems(item)):1;
        const auto same=std::find_if(got.begin(),got.end(),[&](const auto& g) { return g.first==result; });
        if(same==got.end()) got.push_back({result,amount}); else same->second+=amount;
    }
    std::vector<std::string> text;
    for(const auto& [id,n]:got) {
        if(id==gem) { side::add_gems(peer,s,n); text.push_back(n==1?"a Gem":std::to_string(n)+" Gems"); continue; }
        const auto name=item_name(id);
        text.push_back((n==1?families::article_of(name):std::to_string(n))+(id==garbage?" `1":" `2")+name+"``");
        families::give(peer,s,id,n);
        if(id==mystery_dress) quests::epic(peer,s,21);
    }
    const auto line="From crushing "+std::to_string(count)+" "+item_name(item)+", "+s.name+" extracted "+and_list(text)+".";
    side::each_player([&](ENetPeer* p,Session&) { say(p,line); session_rules::bubble_to(p,s.id,line); });
}

// --- Food Grinder (dialog grinder) ----------------------------------------------------------
struct Grind { uint16_t food; int needed; uint16_t result; };
inline constexpr Grind grinds[]={ // g_grindingFoods, InitCooking
    {4578,1,4580},{954,100,4572},{3836,20,4572},{3406,10,4572},{3404,20,4572},{712,1,4570},{4584,100,4570},{4566,100,4568},{1004,50,4564},{192,50,4564},
    {880,50,4562},{326,50,4586},{2564,20,4610},{4422,20,4610},{2566,20,4610},{4668,50,4670},{2734,50,4764},{4982,100,4984},
};
inline const Grind* grind_of(uint16_t item) { // IsGrindableFood @0063b8d0, GetGrindInfo @0063b940
    for(const auto& g:grinds) if(g.food==item) return &g;
    return nullptr;
}
inline void grinder_info(ENetPeer* peer,unsigned index) {
    show(peer,header(index,"Food Grinder")+"add_textbox|Tap items on here to try to grind them up into tasty food. Only certain things can be ground up.|left|\n"
        "add_textbox|You might be surprised what you can grind!|left|\nend_dialog|grinder|Thanks for the info!||\n");
}
inline void use_grinder(ENetPeer* peer,Session& s,unsigned index,uint16_t item) { // OnDropItemOnFoodGrinder @006bbfe0
    if(tile_distance(s,index)>=4) { bubble(peer,s,"`5[`2I'll need to get closer``]``"); return; }
    const auto* g=grind_of(item);
    if(!g) { bubble(peer,s,"`5[`2That's not grindable``]``"); return; }
    const int have=int(s.inventory.quantity(item)), most=have/g->needed;
    if(!most) { bubble(peer,s,"`5[`2I need "+std::to_string(g->needed)+" of those to grind them!``]``"); return; }
    show(peer,icon_header(item,"Grind "+item_name(item))+embed_tile(index)+"add_textbox|You have "+std::to_string(have)+" "+item_name(item)
        +". It takes "+std::to_string(g->needed)+" per grind. How many times will you grind (max "+std::to_string(most)+")?|left|\n"+beware
        +"add_text_input|count||"+std::to_string(most)+"|5|\n"+embed_item(item)+"end_dialog|grinder|Cancel|OK|\n");
}
inline void finish_grinder(ENetPeer* peer,Session& s,const Fields& f) { // HandleFoodGrinder @006bb010
    uint16_t item=0; long long count=0;
    if(!item_and_count(f,item,count)) return;
    const auto index=tile_from(s,f);
    if(!index || game().foreground[*index]!=grinder) { bubble(peer,s,"The Food Grinder has vanished!"); return; }
    if(!count || !access(s,*index)) return;
    const auto* g=grind_of(item);
    if(count<0 || !g) { bubble(peer,s,"Nice try, kiddo."); return; }
    if(count>200 || s.inventory.quantity(item)<count*g->needed) { bubble(peer,s,"I don't have enough."); return; }
    const auto used=unsigned(count)*unsigned(g->needed);
    throws::to_tile(s,*index,item,used);
    side::world_packet(consumable_effects::effect_packet(0xdd,float(*index%100*32+16),float(*index/100*32+16),float(item),0));
    take(peer,s,item,used);
    families::give(peer,s,g->result,unsigned(count));
    throws::from_tile(s,*index,g->result,unsigned(count),600);
    bubble(peer,s,"Ground up "+std::to_string(used)+" "+item_name(item)+" into "+std::to_string(count)+" "+item_name(g->result)+"!");
}

// --- DNA Extractor (dialog dnaget) -------------------------------------------------------------
struct Dna { int chance=0; bool plant=false; };
inline Dna dna_of(uint16_t item) { // 0069685e
    switch(item) { case 3946: return {20,true}; case 3948: return {20,false}; case 3942: case 3950: return {5,false}; default: return {}; }
}
inline void use_extractor(ENetPeer* peer,Session& s,unsigned index,uint16_t item) { // OnDropItemOnDNAExtractor @0069b6a0
    if(!access(s,index)) { bubble(peer,s,"That's not your extractor."); return; }
    if(!s.inventory.quantity(item)) { bubble(peer,s,"Your item vanished!"); return; }
    if(!dna_of(item).chance) { bubble(peer,s,"No ancient DNA detected."); return; }
    std::string d=icon_header(extractor,"EXTRACTOR "+item_name(item))+"add_spacer|small|\n"+embed_tile(index)+"embed_data|item|"+std::to_string(item)+"\n"
        "add_textbox|Are you sure you want to destroy "+an(item_name(item))+" for a slim chance of extracting a tiny bit of prehistoric DNA?|left|\n";
    if(const auto ore=s.inventory.quantity(extractium))
        d+="add_smalltext|You have "+std::to_string(ore)+" Extractium. If you use one, it will guarantee success.|left|\n"
           "add_button|extract|`2Use 1 Extractium``|noflags|0|0|\nend_dialog|dnaget|Cancel|Don't use Extractium|\n";
    else d+="end_dialog|dnaget|No|Yes|\n";
    show(peer,d);
}
inline uint16_t dna_strand(bool plant) {
    if(plant) return uint16_t(4090+2*side::random(2));
    return side::random(100)<80?uint16_t(4082+2*side::random(4)):uint16_t(4120+2*side::random(2));
}
inline void finish_extractor(ENetPeer* peer,Session& s,const Fields& f) { // HandleDNAExtractor @006967a0
    const auto index=tile_from(s,f);
    long long id=0;
    if(!index || game().foreground[*index]!=extractor || !integer(value(f,"item"),id) || id<=0 || id>65535) return;
    const auto item=uint16_t(id);
    auto dna=dna_of(item);
    if(!dna.chance || !s.inventory.quantity(item) || !access(s,*index)) return;
    const bool ore=value(f,"buttonClicked")=="extract" && s.inventory.quantity(extractium);
    if(ore) { take(peer,s,extractium,1); dna.chance=100; }
    take(peer,s,item,1);
    positioned_sound(s,"audio/ch_start.wav");
    throws::to_tile(s,*index,item);
    std::string text="You ground up "+an(item_name(item))+", "+(ore?"used up 1 Extractium, ":"");
    if(side::random(100)<dna.chance) {
        const auto strand=dna_strand(dna.plant);
        families::give(peer,s,strand,1);
        throws::from_tile(s,*index,strand,1,500);
        for(const auto& [p,player]:room().players) if(p->state==ENET_PEER_STATE_CONNECTED) session_rules::sound(p,"audio/bell.wav",500);
        text+="`9and found "+item_name(strand)+" inside!``";
    } else text+="`3but any DNA inside was destroyed in the process.``";
    bubble(peer,s,text);
}

// --- DNA Processor (dialog dnaproc, extra kind 51 without data) ------------------------------------
inline bool strand(uint32_t id) { return (id>=4082 && id<=4092) || id==4120 || id==4122; }
inline uint16_t dna_combo(const Words& v) { // DNACombo @00696580; the order of the strands matters
    if(v.size()!=3) return 0;
    auto kind=[](uint32_t id) { return id>=4090 && id<=4092?0:id>=4082 && id<=4088?1:id>=4120 && id<=4122?2:3; };
    const int k[3]={kind(v[0]),kind(v[1]),kind(v[2])};
    if(k[0]==3 || k[1]==3 || k[2]==3) return 0;
    const bool plant=!k[0] || !k[1] || !k[2];
    if(plant && (k[0] || k[1] || k[2])) return 4110;          // any mixture with a plant
    if(plant) {
        static constexpr uint16_t plants[]={0x1002,0x1004,0x1008,0x100c,0x1000,0x1006,0xffe,0x100a};
        return plants[(v[0]-4090)/2+(v[1]-4090)/2*2+(v[2]-4090)/2*4];
    }
    if(k[0]==1 && k[1]==1 && k[2]==1) return uint16_t(((v[0]-4082)/2+(v[1]-4082)/2*4+0x7b8+(v[2]-4082)/2*16)*2);
    if(v[0]==4120 && v[2]==4122 && k[1]==1) return uint16_t(v[1]+0x1e); // raptors
    return 0;
}
inline void processor_menu(ENetPeer* peer,Session& s,unsigned index,const std::string& message="") { // OnWrenchDNAProcessor @006a5a00
    if(!access(s,index)) return;
    auto d=header(index,item_name(processor));
    if(!message.empty()) d+="add_textbox|"+message+"|left|\nadd_spacer|small|\n";
    const auto* v=words(index);
    if(!v || v->empty())
        d+="add_textbox|DNA Processing ready. Please insert DNA strand.|left|\nadd_item_picker|choose|Insert DNA Here|Select a DNA Strand|\n";
    else {
        d+="add_smalltext|[`2DNA sequence "+std::to_string(v->size()*33+(v->size()==3))+"% complete``]|left|\n";
        for(size_t i=0;i<v->size();++i)
            d+="add_button_with_icon|remove"+std::to_string(i)+"|`9"+item_name(unsigned((*v)[i]))+"``|noflags|"+std::to_string((*v)[i])+"||\n";
        d+="add_button_with_icon||END_LIST|noflags|0||\n";
        if(v->size()<3) d+="add_item_picker|choose|Insert DNA Here|Select a DNA Strand|\n";
        else d+=dna_combo(*v)?"add_button|combine|`2Combine DNA sequence``|noflags|0|0|\n":"add_smalltext|`4DNA SEQUENCE INVALID``|left|\n";
    }
    show(peer,d+"end_dialog|dnaproc|Exit||\n");
}
inline void finish_processor(ENetPeer* peer,Session& s,const Fields& f) { // HandleDNAProcessor @006a68b0
    const auto index=tile_from(s,f);
    if(!index || game().foreground[*index]!=processor || !access(s,*index)) return;
    const auto* held=words(*index);
    Words v=held?*held:Words{};
    const auto button=value(f,"buttonClicked");
    long long id=0;
    if(integer(value(f,"choose"),id) && id>0 && id<=65535) {
        const auto item=uint16_t(id);
        if(!s.inventory.quantity(item) || (game().flags_of(item)&0x500) || v.size()>=3) return;
        if(item==1152) return processor_menu(peer,s,*index,"`4ERROR:`` DNA molecules not recognized. Is this from Earth?");
        if(item==1348 || item==1346) return processor_menu(peer,s,*index,"`4ERROR:`` DNA sequence about 60 million years too modern.");
        if(!strand(item)) return processor_menu(peer,s,*index,"`4ERROR:`` That's not a DNA sample.");
        v.push_back(item); keep(*index,v);
        take(peer,s,item,1);
        return processor_menu(peer,s,*index,"`2DNA analyzed.``");
    }
    if(button.size()==7 && button.rfind("remove",0)==0 && button[6]>='0' && button[6]<='2') {
        const auto at=size_t(button[6]-'0');
        if(at>=v.size()) return;
        const auto item=uint16_t(v[at]);
        if(!room_for(s,item,1)) return processor_menu(peer,s,*index,"`4ERROR: No room in inventory to remove DNA.``");
        v.erase(v.begin()+long(at)); keep(*index,v);
        families::give(peer,s,item,1);
        return processor_menu(peer,s,*index,"`2"+item_name(item)+" removed.``");
    }
    if(button!="combine") return;
    const auto result=dna_combo(v);
    if(!result) return;
    if(!room_for(s,result,1)) return processor_menu(peer,s,*index,"`4ERROR: No room in inventory to combine DNA.``");
    keep(*index,{});
    families::give(peer,s,result,1);
    bubble(peer,s,"DNA Processing complete! The DNA combined into a `2"+item_name(result)+"``!");
    throws::from_tile(s,*index,result);
    effect_at(*index,0x2c);
    silkworm::equip(peer,s,result);
}

// --- Stuff-4-Toys (dialog stuff4toys) ----------------------------------------------------------------
constexpr const char* no_toys="Sorry, the Stuff-4-Toys program only runs during WinterFest. That's the only time orphans want toys!";
inline uint64_t rarity_donated=0; // since this process started; the reference kept a server-wide total
inline std::string grouped(uint64_t n) {
    auto text=std::to_string(n);
    for(int i=int(text.size())-3;i>0;i-=3) text.insert(size_t(i),",");
    return text;
}
inline int32_t donated(const Session& s) { const auto it=s.progress.stats.find(stat_donated); return it==s.progress.stats.end()?0:it->second; }
inline std::string donor_line(int32_t total) {
    const auto n=grouped(uint64_t(std::max(0,total)));
    if(total<100000) return "You have personally donated "+n+" rarity.";
    return "You are a "+std::string(total<250000?"`6Bronze":total<500000?"`wSilver":"`9Gold")+" Level Donator``, with "+n+" rarity donated!";
}
inline void use_toy_box(ENetPeer* peer,Session& s,unsigned index,uint16_t item) { // OnDropItemOnStuffForToys @006a74d0, 0 = the info page
    if(!game().controlling_lock(index)) return;
    if(holidays::legacy!=9) { bubble(peer,s,no_toys); return; }
    auto d=header(index,item_name(toy_box));
    if(!item) {
        d+="add_textbox|Welcome to the `9Stuff-4-Toys Program``! You can drop off any unwanted items here (as long as they have rarity!). 'Tis the season for giving!|left|\n" // the toy price is live server data
           "add_smalltext|To donate an item, tap it in your inventory, then tap the Stuff-4-Toys Box. Don't use the Drop button!|left|\nadd_spacer|small|\n"
           "add_smalltext|Total rarity donated: "+grouped(rarity_donated)+"|left|\nadd_spacer|small|\nadd_smalltext|"+donor_line(donated(s)>>2)+"|left|\nend_dialog|stuff4toys|Exit||\n";
        show(peer,d); return;
    }
    const auto have=s.inventory.quantity(item);
    if(!have) { bubble(peer,s,"Your item vanished!"); return; }
    if(game().rarity_of(item)==999) { bubble(peer,s,"I'm sorry, we can't accept items without rarity!"); return; }
    if(game().flags_of(item)&0x8000) { bubble(peer,s,"You can't donate untradeable items."); return; }
    show(peer,d+"add_textbox|How many `2"+item_name(item)+"`` (rarity "+std::to_string(game().rarity_of(item))+") do you want to donate to our program? You are carrying "
        +std::to_string(have)+" right now.|left|\nadd_text_input|amt||"+std::to_string(have)+"|3|\n"+embed_item(item)
        +"add_textbox|We appreciate you donating whatever you can! You are bringing light into the lives of Growtopians who can't scrape together a World Lock of their own.|left|\n"
         "end_dialog|stuff4toys|Exit|Donate!|\n");
}
inline void donate(ENetPeer* peer,Session& s,int32_t rarity) { // DonatedRarity @005f7580: total*4 + the gifts already sent
    struct Gift { int32_t goal; uint16_t item; const char* text; };
    static constexpr Gift gifts[]={
        {100000,4292,"We declare you a `6Bronze Level Donator``, and award you our fabulous `2Stuff-4-Toys Tote Bag!``"},
        {250000,4286,"We declare you a `wSilver Level Donator``, and award you our fabulous `2Stuff-4-Toys T-Shirt!``"},
        {500000,4288,"We declare you a `9Gold Level Donator``, and award you the amazing `2Present Goblin Home Edition!``"}};
    if(rarity<=0) return;
    rarity_donated+=uint64_t(rarity);
    const auto old=donated(s);
    const int32_t total=int32_t(std::min<int64_t>(int64_t(old>>2)+rarity,99999999));
    int32_t stage=old&3;
    std::string text="Thank you for your generosity!";
    if(stage<3 && total>=gifts[stage].goal) {
        const auto& g=gifts[stage];
        if(room_for(s,g.item,1)) { families::give(peer,s,g.item,1); text+=std::string(" ")+g.text; ++stage; }
        else text+=" We have a special gift for you, but you need more room in your inventory for it. Donate again when you have room!";
    }
    bubble(peer,s,text);
    s.progress.stats[stat_donated]=total*4+stage;
}
inline void finish_toy_box(ENetPeer* peer,Session& s,const Fields& f) { // HandleStuff4Toys @006971e0
    const auto index=tile_from(s,f);
    if(!index || game().foreground[*index]!=toy_box || !game().controlling_lock(*index)) return;
    if(holidays::legacy!=9) { bubble(peer,s,no_toys); return; }
    long long id=0,amount=0;
    if(!integer(value(f,"itemID"),id) || !integer(value(f,"amt"),amount) || id<=0 || id>65535 || amount<1) return;
    const auto item=uint16_t(id);
    const auto have=s.inventory.quantity(item);
    if(have<amount) { bubble(peer,s,"You don't have that many!"); return; }
    if(game().rarity_of(item)==999 || (game().flags_of(item)&0x8000)) return;
    if(item_action(item)==64 && have!=amount) { bubble(peer,s,"You can't donate part of a fish!"); return; }
    take(peer,s,item,unsigned(amount));
    positioned_sound(s,"audio/blorb.wav");
    throws::to_tile(s,*index,item);
    donate(peer,s,int32_t(game().rarity_of(item)*unsigned(amount)));
}

// --- Howler and Trickster (action 93, dialog blaster, extra kind 52 without data) -----------------------
// The settings are kept; the projectiles are NPCs and belong to the NPC code.
struct Blaster { int seconds=10, speed=100; bool disabled=true; };
inline Blaster blaster_at(unsigned index) { // TileExtra::Init, case 0x5d
    const auto* v=words(index);
    if(!v || v->size()<3) return {};
    return {int((*v)[0]),int((*v)[1]),(*v)[2]!=0};
}
inline void blaster_menu(ENetPeer* peer,unsigned index) { // OnRequestBlaster @006a1b40
    const auto b=blaster_at(index);
    const auto id=game().foreground[index];
    show(peer,"set_default_color|`o\nadd_label_with_icon|big|`9"+item_name(id)+"``|left|"+std::to_string(id)+"|\nadd_spacer|small|\n"+embed_tile(index)
        +"add_textbox|Rate of fire? (2-20 seconds)|left|\nadd_text_input|often|Seconds:|"+std::to_string(b.seconds)
        +"|3|\nadd_textbox|Speed of projectiles? (10-250 pixels/second)|left|\nadd_text_input|speed|Speed:|"+std::to_string(b.speed)
        +"|3|\nadd_checkbox|disable|Disabled|"+(b.disabled?"1":"0")+"\n"
         "add_smalltext|You can install as many Howlers as you want in a world, but only 10 projectiles can exist at one time, so don't go crazy!|left|\nend_dialog|blaster|Cancel|Update|\n");
}
inline void finish_blaster(ENetPeer* peer,Session& s,const Fields& f) { // HandleBlasterDialog @00697d80
    const auto index=tile_from(s,f);
    if(!index || item_action(game().foreground[*index])!=93) { bubble(peer,s,"No blaster here."); return; }
    if(!access_or_mod(s,*index)) return;
    const auto old=blaster_at(*index);
    auto b=old;
    long long n=0;
    if(integer(value(f,"often"),n)) b.seconds=int(std::clamp<long long>(n,2,20));
    if(integer(value(f,"speed"),n)) b.speed=int(std::clamp<long long>(n,10,250));
    if(f.count("disable")) b.disabled=value(f,"disable").substr(0,1)=="1";
    if(b.seconds==old.seconds && b.speed==old.speed && b.disabled==old.disabled) return;
    keep(*index,{uint32_t(b.seconds),uint32_t(b.speed),uint32_t(b.disabled)});
    bubble(peer,s,"Settings updated!");
}

// --- Autoclave (dialog autoclave) ------------------------------------------------------------------------
inline std::array<uint16_t,13> surgical_tools() {
    std::array<uint16_t,13> out{};
    for(size_t i=0;i<7;++i) out[i]=uint16_t(1258+2*i);
    for(size_t i=0;i<6;++i) out[7+i]=uint16_t(4308+2*i);
    return out;
}
inline bool surgical_tool(long long id) { for(auto t:surgical_tools()) if(t==id) return true; return false; }
inline void autoclave_menu(ENetPeer* peer,Session& s,unsigned index) { // OnRequestAutoclave @006b6b40
    std::string d="set_default_color|`o\nadd_label_with_icon|big|`9Autoclave``|left|"+std::to_string(autoclave)+"|\nadd_spacer|small|\n"+embed_tile(index), buttons;
    for(auto tool:surgical_tools()) if(const auto n=s.inventory.quantity(tool); n>=20)
        buttons+="add_button_with_icon|tool"+std::to_string(tool)+"|`$"+item_name(tool)+"``|noflags|"+std::to_string(tool)+"|"+std::to_string(n)+"|\n";
    if(buttons.empty()) d+="add_textbox|With this device, you can exchange 20 of any one surgical tool for 1 each of all the other tools. You don't have enough tools right now to use it, though.|left|\n";
    else d+="add_textbox|With this device, you can exchange 20 of any one surgical tool for 1 each of all the other tools. Choose an instrument to dispose of:|left|\n"
            "text_scaling_string|Defibrillator|\n"+buttons+"add_button_with_icon||END_LIST|noflags|0||\n";
    show(peer,d+"end_dialog|autoclave|Cancel||\n");
}
inline void finish_autoclave(ENetPeer* peer,Session& s,const Fields& f) { // HandleAutoclave @006b84d0
    const auto index=tile_from(s,f);
    if(!index || game().foreground[*index]!=autoclave) { bubble(peer,s,"No autoclave here!"); return; }
    const auto button=value(f,"buttonClicked");
    long long id=0;
    const bool verify=button=="verify";
    if(!(verify?integer(value(f,"itemID"),id):button.rfind("tool",0)==0 && integer(button.substr(4),id)) || !surgical_tool(id)) return;
    const auto tool=uint16_t(id);
    if(s.inventory.quantity(tool)<20) return;
    auto next=s.inventory;
    bool fits=next.remove(tool,20);
    for(auto other:surgical_tools()) if(other!=tool) fits=fits && next.add(other,1);
    if(!fits) { bubble(peer,s,"Sorry, you need more backpack space to make that swap."); return; }
    if(!verify) {
        show(peer,"set_default_color|`o\nadd_label_with_icon|big|`9Autoclave``|left|"+std::to_string(autoclave)+"|\nadd_spacer|small|\n"+embed_tile(*index)+embed_item(tool)
            +"add_textbox|Are you sure you want to destroy 20 "+item_name(tool)+" in exchange for one of each of the other 12 surgical tools?|left|\n"
             "add_button|verify|Yes!|noflags|0|0|\nend_dialog|autoclave|Cancel||\n");
        return;
    }
    s.inventory=next;
    send_inventory(peer,s);
    positioned_sound(s,"audio/hiss4.wav");
    effect_at(*index,0xa2);
    bubble(peer,s,"[`3I swapped 20 "+item_name(tool)+" for 1 of every other instrument!``]");
}

// --- Geiger Charger (extra kind 57: seconds on charge) ----------------------------------------------------
constexpr uint32_t charge_seconds=3600;
inline bool charging(unsigned index) { const auto t=game().fixture_tiles.find(index); return t!=game().fixture_tiles.end() && (t->second.flags&0x40); }
inline void use_charger(ENetPeer* peer,Session& s,unsigned index,uint16_t item) { // OnDropItemOnGeigerCharger @006b9ac0
    if(!access(s,index)) return;
    if(item==geiger) { bubble(peer,s,"Your Geiger Counter doesn't need charging!"); return; }
    if(item!=dead_geiger) return;
    if(charging(index)) { bubble(peer,s,"That charger is already in use!"); return; }
    take(peer,s,dead_geiger,1);
    game().fixture_tiles[index].flags|=0x40;
    game().set_timed(index,0,gameplay::World::clock_ms());
    throws::to_tile(s,index,dead_geiger);
    side::sfx(peer,"audio/sungate.wav");
    changed(index);
}
inline bool punch_charger(ENetPeer* peer,Session& s,unsigned index) { // OnPunchGeigerCharger @006b9d30
    if(!access(s,index) || !charging(index)) return false;
    if(game().timed_value(index,gameplay::World::clock_ms())<charge_seconds) { bubble(peer,s,"That's not done charging!"); return false; }
    if(!room_for(s,geiger,1)) { bubble(peer,s,"No room to pick it up!"); return false; }
    families::give(peer,s,geiger,1);
    throws::from_tile(s,index,geiger);
    side::sfx(peer,"audio/object_collect.wav");
    game().fixture_tiles[index].flags&=uint16_t(~0x40u);
    game().set_timed(index,0,gameplay::World::clock_ms());
    changed(index);
    return true;
}

// --- Steam Organ (extra kind 30: u8 instrument, u32 note) ----------------------------------------------------
inline constexpr const char* instruments[]={"Silent","Piano","Bass","Drums","Sax"};
inline constexpr const char* notes[]={"Low B","    C","    C#/Db","    D","    D#/Eb","    E","    F","    F#/Gb","    G","    G#/Ab","    A","    A#/Bb","    B",
    "Hi  C","    C#/Db","    D","    D#/Eb","    E","    F","    F#/Gb","    G","    G#/Ab","    A","    A#/Bb","    B","    C"};
inline void organ_menu(ENetPeer* peer,Session& s,unsigned index) { // OnRequestOrgan @00671d30
    const auto* e=extra(index,kind_organ);
    if(!e || e->size()<6 || !access(s,index)) return;
    auto d=header(index,item_name(organ))+"add_textbox|Choose an instrument:|left|\n";
    for(size_t i=0;i<std::size(instruments);++i) d+="add_checkbox|ins"+std::to_string(i)+"|"+instruments[i]+"|"+((*e)[1]==i?"1":"0")+"\n";
    d+="add_spacer|small|\nadd_textbox|Choose a note to play:|left|\n";
    for(size_t i=0;i<std::size(notes);++i) d+="add_checkbox|note"+std::to_string(i)+"|"+notes[i]+"|"+(wire::at32(e->data()+2)==i?"1":"0")+"\n";
    show(peer,d+"end_dialog|organ|Close|Update|\n");
}
// The boxes are not exclusive: the last checked one wins, as in the reference.
template<size_t N> inline uint32_t chosen(const Fields& f,const std::string& key,const char* const (&)[N],uint32_t now) {
    auto out=now;
    for(size_t i=0;i<N;++i) if(value(f,key+std::to_string(i)).substr(0,1)=="1") out=uint32_t(i);
    return out;
}
inline void finish_organ(ENetPeer*,Session& s,const Fields& f) { // HandleOrgan @00669af0
    const auto index=tile_from(s,f);
    auto* e=index?extra(*index,kind_organ):nullptr;
    if(!e || e->size()<6 || !access(s,*index)) return;
    (*e)[1]=uint8_t(chosen(f,"ins",instruments,(*e)[1]));
    wire::put32(*e,2,chosen(f,"note",notes,wire::at32(e->data()+2)));
    changed(*index);
}

// --- Forge and Anvil: consumables of type 8 (OnUseConsumableItem 005c1c0d..005c2700) ----------------------------
struct Extra { uint16_t result, item; const char* missing; const char* burnt; };
inline constexpr Extra forge_extras[]={
    {3244,3210,"`4I need the `7Icy Heart Of Winter`` to forge this!``"," The Icy Heart Of Winter melted too."},
    {4544,4538,"`4I don't have a plan for what to make!``",""},
};
inline bool worn(const Session& s,uint16_t item) { return std::find(std::begin(s.clothing),std::end(s.clothing),item)!=std::end(s.clothing); }
inline std::optional<unsigned> forge_beside(unsigned index) {
    if(index%100>0 && game().foreground[index-1]==forge) return index-1;
    if(index%100<99 && game().foreground[index+1]==forge) return index+1;
    return {};
}
inline bool smith(ENetPeer* peer,Session& s,unsigned index,uint16_t item) {
    const auto row=consumables::table.find(item);
    if(row==consumables::table.end() || row->second->type!=8) return false;
    const auto& c=*row->second;
    auto refuse=[&](const char* text) { bubble(peer,s,text); send_inventory(peer,s); return true; };
    if(const auto why=consumable_items::gate(s,item); !why.empty()) return refuse(why.c_str());
    if(game().foreground[index]!=anvil) return refuse("You need an Anvil to forge that!");
    if(s.inventory.quantity(item)<c.need) return refuse(c.fail); // its place before the tool checks is inferred
    const auto fire=forge_beside(index);
    if(!fire) return refuse("You'll need a Forge next to your Anvil!");
    if(!s.inventory.quantity(smithing_tools)) return refuse("`4I need Smithing Tools to forge this!``");
    if(!worn(s,smithing_ring)) return refuse("`4I can't just be forging all willy-nilly! I need a Ring of Smithing!``");
    if(!worn(s,smithing_apron)) return refuse("`4I need a Blacksmith's Apron or I'll end up horribly burned!``");
    if(game().timed_value(*fire,gameplay::World::clock_ms())<1000) return refuse("`4I need more heat to forge this!``");
    uint16_t result=c.result;
    std::string tail;
    auto next=s.inventory;
    for(const auto& e:forge_extras) if(e.result==result) {
        if(!next.remove(e.item,1)) return refuse(e.missing);
        tail=e.burnt;
    }
    bool buckle=false;
    if(result==3614 && next.remove(3690,1)) { result=3692; buckle=true; tail=" Looks like your Buckle Design burned up in all the heat!"; }
    if(!next.remove(item,c.need) || !next.remove(smithing_tools,1) || !next.add(result,1)) return refuse("You can't fit all that in your backpack!");
    s.inventory=next;
    send_inventory(peer,s);
    if(buckle) quests::epic(peer,s,6);
    bubble(peer,s,"You forged a `6"+item_name(result)+"!`` Your Crystal Smithing Tools broke, though."+tail);
    game().set_timed(*fire,0,gameplay::World::clock_ms()); // ModGrowth(9999): all the heat is spent
    changed(*fire);
    gain_xp(peer,s,100);
    life_goals::earn(peer,s,21,1);
    side::world_packet(consumable_effects::effect_packet(0x2c,s.x+10,s.y+15,0,0));
    return true;
}
inline std::string forge_label(unsigned index) { // Tile::GetForgeString @007918a0
    return "`4Forge``\n"+std::to_string(game().timed_value(index,gameplay::World::clock_ms()))+" degrees``";
}

// --- hooks ------------------------------------------------------------------------------------------------------
inline bool balloon_machine(uint16_t item) { const auto a=item_action(item); return a>=103 && a<=106; }
constexpr const char* no_war="`5[`2This only works during Balloon Warz``]``"; // OnDropItemOnBalloonOMatic @0064dcf0
inline bool wrench(ENetPeer* peer,Session& s,unsigned index) {
    const auto fg=game().foreground[index];
    switch(fg) {
        case compactor: compactor_info(peer,index); return true;
        case grinder: grinder_info(peer,index); return true;
        case extractor: bubble(peer,s,"This appears to be a standard model DNA Extractor. I could use items with ancient DNA on it to try to extract some."); return true;
        case processor: processor_menu(peer,s,index); return true;
        case toy_box: use_toy_box(peer,s,index,0); return true;
        case autoclave: autoclave_menu(peer,s,index); return true;
        case organ: organ_menu(peer,s,index); return true;
        case forge: bubble(peer,s,forge_label(index)); return true; // the reference shows this on the tile
    }
    if(item_action(fg)==93) { if(access_or_mod(s,index)) blaster_menu(peer,index); return true; }
    if(balloon_machine(fg)) { bubble(peer,s,no_war); return true; }
    return false;
}
inline bool tile(ENetPeer* peer,Session& s,uint32_t tool,uint32_t x,uint32_t y) {
    if(x>=100 || y>=60 || s.respawn_at || tool>65535) return false;
    const auto index=unsigned(y*100+x);
    const auto fg=game().foreground[index];
    if(!fg && tool<=32) return false;
    if(tool==32) return lock_reach(s,int(x),int(y)) && !game().lock_at(index) && wrench(peer,s,index);
    if(!within_reach(s,int(x),int(y))) return false;
    if(tool==18) { // HandleTileChangeRequest @005afa70, fist
        if(fg==charger) return undamaged(index) && punch_charger(peer,s,index);
        if(fg==toy_box && undamaged(index)) use_toy_box(peer,s,index,0);
        if(fg==processor && access(s,index) && would_break(s,index)) if(const auto* v=words(index); v && !v->empty())
            return refuse_break(peer,s,index,"Empty the machine before smashing!");
        return false;
    }
    const auto item=uint16_t(tool);
    if(!s.inventory.quantity(item)) return false;
    if(smith(peer,s,index,item)) return true;
    if(reserved_tool(item)) return false;
    auto done=[&] { families::reconcile(peer,s,index); return true; };
    if(fg==compactor || fg==grinder) {
        if(!access(s,index)) overlay(peer,"You don't have access to use that!");
        else if(body_in_tile(index)) overlay(peer,"Somebody is in the way of the "+item_name(fg)+"!");
        else if(fg==compactor) use_compactor(peer,s,index,item);
        else use_grinder(peer,s,index,item);
        return done();
    }
    if(fg==extractor) { use_extractor(peer,s,index,item); return done(); }
    if(fg==toy_box) { use_toy_box(peer,s,index,item); return done(); }
    if(fg==charger) { use_charger(peer,s,index,item); return done(); }
    if(balloon_machine(fg)) { bubble(peer,s,no_war); return done(); }
    return false;
}
// Called by World::edit when a foreground breaks; true replaces the ordinary drops.
inline bool drops(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t broken) {
    if(broken!=charger || !(g.broken_flags&0x40)) return false;
    g.spawn_scattered(r,x,y,g.broken_clock<charge_seconds?dead_geiger:geiger,1); // the counter inside, besides the charger's own drop
    return false;
}
inline void after_edit(const gameplay::Result& r) {
    if(r.broken_index<0) return;
    if(const auto w=store.find(travel::world()); w!=store.end()) w->second.erase(unsigned(r.broken_index));
}
inline bool reply(ENetPeer* peer,Session& s,const Fields& f) {
    const auto name=value(f,"dialog_name");
    if(name=="compactor") finish_compactor(peer,s,f);
    else if(name=="grinder") finish_grinder(peer,s,f);
    else if(name=="dnaget") finish_extractor(peer,s,f);
    else if(name=="dnaproc") finish_processor(peer,s,f);
    else if(name=="stuff4toys") finish_toy_box(peer,s,f);
    else if(name=="blaster") finish_blaster(peer,s,f);
    else if(name=="autoclave") finish_autoclave(peer,s,f);
    else if(name=="organ") finish_organ(peer,s,f);
    else return false;
    return true;
}
inline unsigned verify_names(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& [id,name]:machine_names)
        if(id>=names.size() || names[id]!=name) { log(std::string("CATALOG machine id ")+std::to_string(id)+" is not "+name); ++bad; }
    return bad;
}
// ---- world file section 'M': count, then {u16 tile, u8 words, u32 each} ----
// Six words are a crystal cluster (crystals.hpp): four targets, challenge flag, code digits.
inline std::map<unsigned,Words> all_words(const std::string& world) {
    std::map<unsigned,Words> out;
    if(const auto w=store.find(world); w!=store.end()) out=w->second;
    if(const auto w=crystals::clusters.find(world); w!=crystals::clusters.end()) for(const auto& [index,c]:w->second)
        out[unsigned(index)]={uint32_t(c.target[0]),uint32_t(c.target[1]),uint32_t(c.target[2]),uint32_t(c.target[3]),uint32_t(c.challenge),uint32_t(std::stoul(c.code))};
    return out;
}
inline void restore(const std::string& world,const std::map<unsigned,Words>& all) {
    store.erase(world); crystals::clusters.erase(world);
    for(const auto& [index,v]:all) {
        if(v.size()!=6) { store[world][index]=v; continue; }
        crystals::Cluster c;
        for(size_t i=0;i<4;++i) c.target[i]=int(v[i]);
        c.challenge=v[4]!=0; c.code=std::to_string(v[5]);
        const bool valid=c.code.size()<=5 && std::all_of(c.code.begin(),c.code.end(),[](char d) { return d>='1' && d<='5'; });
        if(valid) crystals::clusters[world][index]=c;
    }
}
inline bool saved(const std::string& world) { return !all_words(world).empty(); }
inline void write(wire::Writer& out,const std::string& world) {
    const auto w=all_words(world);
    out.u32(uint32_t(w.size()));
    for(const auto& [index,v]:w) { out.u16(uint16_t(index)); out.u8(uint8_t(v.size())); for(auto n:v) out.u32(n); }
}
inline std::map<unsigned,Words> read(wire::Reader& in) {
    std::map<unsigned,Words> out;
    for(auto n=in.u32();n;--n) {
        const auto index=in.u16();
        if(index>=6000 || out.count(index)) throw std::runtime_error("invalid machine state");
        Words v;
        for(auto k=in.u8();k;--k) v.push_back(in.u32());
        out.emplace(index,std::move(v));
    }
    return out;
}
} // namespace machines
