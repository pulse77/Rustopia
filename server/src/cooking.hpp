// SPDX-License-Identifier: MIT
// Ovens (item action 98, tile extra 55): the oven dialog, ingredients, heat,
// timing and results. Rules from the historical server export; each cites its
// function address. Stand-ins are marked [S], inferences [I].
//
// Wire layout of extra 55, confirmed for 5.63 (TileExtra::Serialize 0x1406adc70,
// docs/research/5.63-audit/protocol.md; 5.43 PDB TileExtra::Serialize case 0x36):
//   u8 55, u32 heat, u32 count, count x u32 (item id, progress pairs), u32 growth,
//   u64 (world version > 13).
// The 5.63 caption (0x1406966b0, xrefs to "`wCooking on Low``") reads heat 0 = idle,
// 3 Low, 6 Medium, otherwise High, folds growth into progress with GetGrowth
// (0x1406ac710) and shows progress*100/cook time. The historical
// TileExtra::GetGrowth @00796290 does the same fold: progress += seconds * heat.
// Server-side state kept in memory only [S]: the fold clock and the cook owner
// (the reference keeps the owner in the TileExtra lock-owner field, which the
// 5.63 layout does not send).
#pragma once
namespace cooking {
using namespace dialogs;
constexpr uint8_t extra_kind=55;
constexpr uint16_t salt=4568, pepper=4570, sugar=4572, mess=4574, mush=4576, star=4612, star_stack=4614;
constexpr uint16_t master_oven=4620;
constexpr unsigned low=3, medium=6, high=9;

// InitCooking @00638af0: g_cookingCombos {A, B -> C} and g_cookingRecipes
// {result, five ingredients, three spices}; 0 = none.
struct Combo { uint16_t a,b,result; };
inline constexpr Combo combos[]={{962,712,4560},{822,4562,956}};
struct Recipe { uint16_t result; uint16_t ingredients[5]; uint16_t spices[3]; };
inline constexpr Recipe recipes[]={
    {4592,{3468,956,4564,4560,0},{salt,pepper,0}},
    {4594,{956,676,874,3836,0},{sugar,sugar,salt}},
    {1474,{956,4586,874,868,0},{salt,0,0}},
    {4596,{4562,874,868,196,0},{sugar,sugar,0}},
    {4598,{956,4580,4586,4564,962},{salt,pepper,sugar}},
    {4600,{3468,4562,3428,540,0},{salt,pepper,0}},
    {4604,{4588,3472,962,4602,0},{salt,pepper,pepper}},
    {3240,{4610,868,3836,4624,0},{sugar,sugar,sugar}},
    {4674,{4670,822,4672,4666,4560},{salt,salt,0}},
    {4768,{4764,956,3622,4766,0},{sugar,sugar,0}},
};
// Catalog ids used here, checked against the 5.63 names at startup.
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {4498,"Commercial Oven"},{4618,"Home Oven"},{master_oven,"Master Chef's Oven"},{salt,"Salt"},{pepper,"Pepper"},
    {sugar,"Sugar"},{mess,"Disgusting Mess"},{mush,"Bland Mush"},{star,"Mac n' Cheese Star"},
    {star_stack,"Plethora Of Mac n' Cheese Stars"},{962,"Tomato"},{712,"Habanero Pepper"},{4560,"Salsa"},
    {822,"Water Bucket"},{4562,"Flour"},{956,"Dough"},{4592,"Homemade Fish Taco"},{3468,"Fish Chunk"},
    {4564,"Lettuce"},{4594,"Apple Strudel"},{676,"Apple"},{874,"Egg"},{3836,"Honey"},{1474,"Eggs Benedict"},
    {4586,"Bacon"},{868,"Milk"},{4596,"Berry Crepes"},{196,"Blueberry"},{4598,"BBQ Bacon Burger"},
    {4580,"Ground Beef"},{4600,"Beer-Battered Fish And Chips"},{3428,"Potato"},{540,"Green Beer"},
    {4604,"Arroz Con Pollo"},{4588,"Chicken Meat"},{3472,"Rice"},{4602,"Onion"},{3240,"Hot Chocolate"},
    {4610,"Baking Chocolate"},{4624,"Marshmallow"},{4674,"Chips And Guacamole"},{4670,"Corn Meal"},
    {4672,"Avocado"},{4666,"Lemon"},{4768,"Pineapple Turnover"},{4764,"Pineapple Slice"},
    {3622,"Pineapple Daiquiri"},{4766,"Cherry"},
};
inline unsigned verify_catalog(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& [id,name]:catalog_names)
        if(id>=names.size() || names[id]!=name) { log(std::string("CATALOG cooking id ")+std::to_string(id)+" is not "+name); ++bad; }
    return bad;
}
// ItemInfo cooking time from items.dat (record field after the texture hash and
// visual effect); -1 means the item cannot be cooked.
inline std::vector<int32_t> cook_time;
inline void configure(const wire::Items& items) { cook_time=items.cook_seconds; }
inline int32_t cook_of(unsigned id) { return id<cook_time.size()?cook_time[id]:-1; }
// IsSpice @00776450.
inline bool spice(unsigned id) { return id==salt || id==pepper || id==sugar; }

// --- extra 55 and the server-side clock -----------------------------------------
struct Oven { uint32_t heat=0; std::vector<int32_t> list; uint32_t growth=0; uint64_t tail=0; };
inline std::optional<Oven> parse(const wire::Bytes& e) {
    if(e.size()<21 || e[0]!=extra_kind) return {};
    Oven o; o.heat=wire::at32(e.data()+1);
    const auto count=wire::at32(e.data()+5);
    if(count>64 || e.size()!=size_t(21)+count*4) return {};
    for(uint32_t i=0;i<count;++i) o.list.push_back(int32_t(wire::at32(e.data()+9+i*4)));
    const auto* tail=e.data()+9+count*4;
    o.growth=wire::at32(tail);
    o.tail=uint64_t(wire::at32(tail+4))|uint64_t(wire::at32(tail+8))<<32;
    return o;
}
inline wire::Bytes serialize(const Oven& o) {
    wire::Writer w(21+64*4);
    w.u8(extra_kind); w.u32(o.heat); w.u32(uint32_t(o.list.size()));
    for(auto v:o.list) w.u32(uint32_t(v));
    w.u32(o.growth); w.u32(uint32_t(o.tail)); w.u32(uint32_t(o.tail>>32));
    return w.data;
}
struct Meta { uint64_t since=0; int32_t owner=0; };
inline std::map<std::string,std::map<unsigned,Meta>> meta;
inline std::map<uint32_t,uint64_t> last_action;   // GameClient MSSinceLastAction, oven actions only [S]
inline Meta& meta_of(const std::string& world,unsigned index) { return meta[world][index]; }

// TileExtra::GetGrowth @00796290: whole seconds since the last fold accumulate in
// growth (the remainder is kept); with heat > 0 each progress word gains
// growth * heat and growth returns to 0.
inline void fold(Oven& o,Meta& m,uint64_t now) {
    if(!m.since) m.since=now;
    const uint64_t elapsed=now>m.since?now-m.since:0;
    m.since=now-elapsed%1000;
    o.growth+=uint32_t(elapsed/1000);
    if(o.growth && int32_t(o.heat)>0) {
        for(size_t i=1;i<o.list.size();i+=2) o.list[i]+=int32_t(o.growth*o.heat);
        o.growth=0;
    }
}
inline gameplay::World& game() { return room().game; }
inline wire::Bytes* oven_extra(unsigned index) {
    auto t=game().fixture_tiles.find(index);
    if(t==game().fixture_tiles.end() || t->second.extra.empty() || t->second.extra[0]!=extra_kind) return nullptr;
    return &t->second.extra;
}
// Load and fold to now (written back at once); store() writes later changes.
inline std::optional<Oven> load(unsigned index,uint64_t now) {
    auto* e=oven_extra(index);
    if(!e) return {};
    auto o=parse(*e);
    if(!o) return {};
    fold(*o,meta_of(travel::world(),index),now);
    *e=serialize(*o);   // the fold clock moved, so the stored words must follow
    return o;
}
inline void store(unsigned index,const Oven& o) {
    if(auto* e=oven_extra(index)) { *e=serialize(o); room().dirty=true; }
}
// Percent cooked as the caption shows it (Tile::GetOvenString @0078f100).
inline int percent(int32_t progress,int32_t cook) { return cook?progress*100/cook:0; }

// --- dialogs --------------------------------------------------------------------
// ClientDialog::OnRequestOven @006b9fb0.
inline std::string header(unsigned index) {
    const auto fg=game().foreground[index];
    return "set_default_color|`o\nadd_label_with_icon|big|`w"+item_name(fg)+"``|left|"+std::to_string(fg)
        +"|\nadd_spacer|small|\nembed_data|tilex|"+std::to_string(index%100)+"\nembed_data|tiley|"+std::to_string(index/100)+"\n";
}
inline constexpr const char* manual_button="add_button|manual|Read Instruction Manual|noflags|0|0|\n";
// Returns the dialog, or a bubble for items that cannot start a meal.
inline std::pair<std::string,std::string> oven_dialog(unsigned index,unsigned item) {
    auto script=header(index);
    if(item==32) {
        script+="add_textbox|To begin cooking, tap your first ingredient on the oven.|left|\n";
        script+=manual_button;
    } else {
        if(cook_of(item)==-1) return {"","You can't cook that!"};
        if(spice(item)) return {"","Put food in first!"};
        script+=manual_button;
        script+="add_textbox|At what temperature do you want to cook your "+item_name(item)+"?|left|\n";
        script+="add_button|low|`wLow``|noflags|0|0|\nadd_button|med|`9Medium``|noflags|0|0|\nadd_button|high|`4High``|noflags|0|0|\n";
        script+="embed_data|cookthis|"+std::to_string(item)+"\n";
    }
    return {script+"end_dialog|oven|Exit||\n",""};
}
// ClientDialog::HandleOvenDialog @006ba8e0, button "manual" (strings 0x963cd0..0x9642b8).
inline std::string manual(unsigned index) {
    const auto fg=game().foreground[index];
    static constexpr const char* texts[]={
        "add_smalltext|Cooking is easy! Just tap ingredients on your oven! The first ingredient you put in asks you to choose Low, Medium, or High heat. You can use whatever heat you like - higher heat gets the job done more quickly, but that also makes it harder to be accurate with your timing.|left|\n",
        "add_smalltext|When you think your food is perfectly cooked, just punch the oven to collect the results!|left|\n",
        "add_smalltext|Some ingredients, like Flour, don't cook at all. Throw those in at any time in the process. But most ingredients need a certain amount of cook time. Watch them as they cook. Your best food will be made when all ingredients are `8Perfect``, which means you'll need to put them in the oven at the right time.|left|\n",
        "add_smalltext|A few ingredients, like Lettuce, should not be cooked! If you throw in an ingredient and it says `8Perfect`` immediately, it will only go downhill from there! Save those ingredients for the last second.|left|\n",
        "add_smalltext|You also need to spice your food. There are three spices: `2Sugar``, `2Salt``, and `2Pepper``. Different dishes need different amounts of each. You'll figure it out!|left|\n",
        "add_smalltext|Some ingredients will combine with others to make new ingredients, like `1Water Bucket`` and `9Flour`` combine into `9Dough``. Be careful: ingredients won't combine if any of them are already cooked beyond a certain point, so put one in right after the other.|left|\n",
        "add_smalltext|If you just try random piles of ingredients, you probably won't make any food... so ask your friends for recipes! `9Good luck!``|left|\n",
    };
    std::string script="set_default_color|`o\nadd_label_with_icon|big|`2How To Cook``|left|"+std::to_string(fg)
        +"|\nadd_spacer|small|\nembed_data|tilex|"+std::to_string(index%100)+"\nembed_data|tiley|"+std::to_string(index/100)+"\n";
    for(size_t i=0;i<std::size(texts);++i) { if(i) script+="add_spacer|small|\n"; script+=texts[i]; }
    return script+"end_dialog|oven|Exit||\n";
}

// --- ingredients ----------------------------------------------------------------
inline void publish(unsigned index) { social::publish(index); }
inline void burn_sound(unsigned) {
    for(const auto& [other,player]:room().players)
        if(other->state==ENET_PEER_STATE_CONNECTED) session_rules::sound(other,"audio/burn.wav");
}
// GetCookingIngredientSlot @006399b0: the slot holding `id` that has cooked less
// than `limit` percent (or never cooks); -1 if none.
inline int slot_below(const Oven& o,unsigned id,int limit) {
    for(size_t i=0;i+1<o.list.size();i+=2) {
        if(o.list[i]!=int32_t(id)) continue;
        const auto cook=cook_of(id);
        if(cook!=-1 && (cook==0 || percent(o.list[i+1],cook)<limit)) return int(i);
    }
    return -1;
}
// CookingAddIngredient @0063ca90. Returns true when the item went in.
inline bool add_ingredient(ENetPeer* peer,Session& s,unsigned index,unsigned item,uint64_t now) {
    auto o=load(index,now);
    if(!o) return false;
    if(!o->list.empty()) {
        int spices=0, foods=0;
        for(size_t i=0;i<o->list.size();i+=2) { if(spice(unsigned(o->list[i]))) ++spices; else if(o->list[i]) ++foods; }
        if(spice(item) && spices>2) { bubble(peer,s,"Don't go nuts!"); return false; }
        if(!spice(item) && foods>4) { bubble(peer,s,"There's no more room in the oven!"); return false; }
    }
    // [S] The reference removes one without re-checking the count after the dialog.
    if(!s.inventory.remove(uint16_t(item),1)) return false;
    send_inventory(peer,s);
    // [S] ThrowItemAtPositionFromPlayer (the flying-item visual) is not sent.
    burn_sound(index);
    const auto& world=travel::world();
    log(printable(s.name)+" ingred "+item_name(item)+" in "+world);
    auto& m=meta_of(world,index);
    for(const auto& c:combos) {
        for(int side=0;side<2;++side) {
            const auto added=side?c.b:c.a, partner=side?c.a:c.b;
            if(item!=added) continue;
            const int slot=slot_below(*o,partner,40);
            if(slot<0) continue;
            o->list[size_t(slot)]=c.result;
            o->list[size_t(slot)+1]/=2;
            store(index,*o);
            publish(index);
            say(peer,"The `2"+item_name(item)+"`` combines with the `2"+item_name(partner)+"`` to make `3"+item_name(c.result)+"``!");
            return true;
        }
    }
    o->list.push_back(int32_t(item));
    o->list.push_back(0);
    store(index,*o);
    publish(index);
    if(m.owner!=int32_t(s.user_id())) m.owner=0;
    if(item==salt) say(peer,"You salted your food!");
    else if(item==pepper) say(peer,"BAM! You kicked your food up with some pepper!");
    else if(item==sugar) say(peer,"You sweetened your food with sugar!");
    else say(peer,"You toss a `2"+item_name(item)+"`` into the oven!");
    return true;
}

// --- results --------------------------------------------------------------------
struct Outcome { uint16_t item=mush; uint16_t recipe=0; int score=100; std::string adjective="bland"; };
// PunchedActiveOven @00639a70, recipe match and score.
inline Outcome judge(const Oven& o,uint16_t oven_item) {
    Outcome out;
    for(const auto& r:recipes) {
        std::vector<bool> used(o.list.size()/2,false);
        bool all=true;
        for(auto want:r.ingredients) {
            if(!want) continue;
            bool found=false;
            for(size_t i=0;i+1<o.list.size();i+=2)
                if(o.list[i]==want && !used[i/2]) { used[i/2]=true; found=true; break; }
            if(!found) { all=false; break; }
        }
        if(!all) continue;
        int salted=0, peppered=0, sweet=0, score=100;
        for(auto sp:r.spices) { if(sp==salt) --salted; else if(sp==pepper) --peppered; else if(sp==sugar) --sweet; }
        for(size_t i=0;i+1<o.list.size();i+=2) {
            const auto id=o.list[i];
            if(id==salt) ++salted;
            else if(id==sugar) ++sweet;
            else if(id==pepper) ++peppered;
            else {
                const auto cook=cook_of(unsigned(id));
                if(cook>0) score-=std::abs(o.list[i+1]*100/cook-100);
                else if(cook<-1) { const int pct=o.list[i+1]*-100/cook; if(pct>99) score-=pct-100; }
            }
        }
        out.adjective=!salted && !sweet && !peppered?"tasty":salted>0?"salty":sweet>0?"sweet":peppered>0?"spicy":"bland";
        score-=10*(std::abs(salted)+std::abs(peppered)+std::abs(sweet));
        out.recipe=r.result;
        out.item=r.result;
        const int pass=oven_item==master_oven?50:60;
        if(score<pass) { out.item=mess; if(score<0) score=0; }
        out.score=score;
        return out;
    }
    return out;
}
// Mac n' Cheese Star grant: overflow above 200 stars becomes Plethora stacks of 100.
inline bool give_star(Session& s) {
    auto& bag=s.inventory;
    const bool room_for=bag.quantity(star)<200 && (bag.quantity(star) || bag.items.size()+2+(bag.dirt?1:0)<bag.slots);
    const bool room_stack=bag.quantity(star_stack)<200 && (bag.quantity(star_stack) || bag.items.size()+2+(bag.dirt?1:0)<bag.slots);
    if(!room_for && !room_stack) return false;
    const int have=int(bag.quantity(star)), stacks=int(bag.quantity(star_stack));
    int next=have+1, next_stacks=stacks;
    while(next_stacks<200 && next>200) { next-=100; ++next_stacks; }
    if(next>have) bag.add(star,unsigned(next-have)); else if(next<have) bag.remove(star,unsigned(have-next));
    if(next_stacks>stacks) bag.add(star_stack,unsigned(next_stacks-stacks));
    return true;
}
inline void punched_active(ENetPeer* peer,Session& s,unsigned index,uint64_t now) {
    auto o=load(index,now);
    if(!o) return;
    if(game().fixture_tiles[index].flags&gameplay::World::fire) return;
    const auto last=last_action.find(s.id);
    if(last!=last_action.end() && now-last->second<=499) return;
    auto& m=meta_of(travel::world(),index);
    if(m.owner!=int32_t(s.user_id())) m.owner=0;
    const auto result=judge(*o,game().foreground[index]);
    const bool cooked=result.item==result.recipe && result.recipe;
    // GiveItemOrDropIfCant: dropped at the oven when the backpack is full.
    if(s.inventory.add(result.item,1)) send_inventory(peer,s);
    else {
        gameplay::Result r;
        game().spawn_scattered(r,int(index%100),int(index/100),result.item,1);
        broadcast(r.packets);
    }
    // [S] ThrowItemAtPlayerFromPosition (the flying-item visual) is not sent.
    const float cx=float(index%100*32+16), cy=float(index/100*32+16);
    for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED) side::effect(other,0x2c,cx,cy);
    std::string text, entry=printable(s.name)+" cooked ";
    if(result.item==mush) { text="Ugh, all you've done is thrown together inedible `2Bland Mush``."; entry+="mush"; }
    else if(result.item==mess) {
        text="(`4"+std::to_string(result.score)+"%``) You tried to make "+item_name(result.recipe)+", but ended up with a `2Disgusting Mess``.";
        entry+="["+std::to_string(result.score)+"%] mess (tried "+item_name(result.recipe)+")";
    } else {
        text="(`9"+std::to_string(result.score)+"%``) You cooked up some "+result.adjective+" `2"+item_name(result.item)+"``!";
        entry+="["+std::to_string(result.score)+"%] "+result.adjective+" "+item_name(result.item);
    }
    if(cooked) {
        life_goals::earn(peer,s,life_goals::cooking,1);   // EarnQuestProgress(25, 1)
        std::vector<std::string> lines;
        if(daily_bonus::earn(s,10,lines)) {               // EarnDailyBonus(10): Cooking Bonus
            for(const auto& line:lines) say(peer,line);
            if(give_star(s)) { text+=" `8Daily Bonus: `2Mac n' Cheese Star``!``"; entry+="(+bonus mac)"; }
            else { text+=" `8Daily Bonus: `2Mac n' Cheese Star``! You didn't have room for it, it is lost!``"; entry+="(-bonus mac)"; }
        }
        if(result.score>94) {
            if(give_star(s)) { text+=" `9Amazing job! You've earned a `2Mac n' Cheese Star``!``"; entry+="(+mac)"; }
            else { text+=" `9Amazing job! But you don't have room to pick up a `2Mac n' Cheese Star``!``"; entry+="(-mac)"; }
        }
        send_inventory(peer,s);
    }
    call(peer,{V::str("OnTalkBubble"),V::sint(int32_t(s.id)),V::str(text),V::sint(0),V::sint(1)});
    o->list.clear();
    o->heat=0;
    store(index,*o);
    publish(index);
    log(entry+" in "+travel::world());
    // AutoHoliday_ScoreChallenge(14 Chef Showdown): only the sole cook of a success.
    if(m.owner==int32_t(s.user_id()) && cooked)
        crafting::score(peer,s,14,std::max(1,((result.score-60)*(result.score-60)+5)/10));
}

// --- hooks ----------------------------------------------------------------------
// ActivateOven @0063dae0. Subtype 3 hook: punch (from ActivateSpecialTile on an
// undamaged oven, asm 5a4340; the punch then still damages the tile, so this
// returns false), wrench, and any other item (HandleTileChangeRequest asm 5b05bf).
inline bool tile(ENetPeer* peer,Session& s,uint32_t tool,uint32_t x,uint32_t y,uint64_t now=now_ms()) {
    if(x>=100 || y>=60 || tool>65535 || s.respawn_at) return false;
    const auto index=unsigned(y*100+x);
    auto& g=game();
    if(item_action(g.foreground[index])!=98 || !oven_extra(index) || !within_reach(s,int(x),int(y))) return false;
    if(!g.can_edit(index,int32_t(s.user_id())) && !moderation::is_mod(s)) return false;
    if(g.fixture_tiles[index].flags&gameplay::World::fire) return false;
    if(tool==18) {
        const auto d=g.damage.find(index);
        const bool undamaged=d==g.damage.end() || d->second.expires<now || !d->second.amount;
        const auto o=parse(*oven_extra(index));
        if(undamaged && o && o->heat) punched_active(peer,s,index,now);
        return false;
    }
    if(tool==32) { show(peer,oven_dialog(index,32).first); return true; }
    last_action[s.id]=now;                                 // GameClient::ResetLastAction
    if(cook_of(tool)==-1 || !s.inventory.quantity(uint16_t(tool))) return false;
    const auto o=load(index,now);
    if(o && o->list.empty()) {
        const auto [script,refusal]=oven_dialog(index,tool);
        if(!script.empty()) show(peer,script); else bubble(peer,s,refusal);
        return true;
    }
    return add_ingredient(peer,s,index,tool,now);
}
// ClientDialog::HandleOvenDialog @006ba8e0 (dialog "oven"). The reference checks
// edit access but not reach.
inline bool reply(ENetPeer* peer,Session& s,const Fields& f,uint64_t now=now_ms()) {
    if(value(f,"dialog_name")!="oven") return false;
    long long x=0,y=0;
    if(!integer(value(f,"tilex"),x) || !integer(value(f,"tiley"),y) || x<0 || x>=100 || y<0 || y>=60) return true;
    const auto index=unsigned(y*100+x);
    if(!oven_extra(index)) return true;
    if(!game().can_edit(index,int32_t(s.user_id())) && !moderation::is_mod(s)) return true;
    long long item=-1;
    if(!integer(value(f,"cookthis"),item)) item=-1;
    const auto button=value(f,"buttonClicked");
    unsigned heat=0;
    if(button=="low") heat=low;
    else if(button=="med") heat=medium;
    else if(button=="high") heat=high;
    else { if(button=="manual") show(peer,manual(index)); return true; }
    auto o=load(index,now);
    if(!o || o->heat) return true;
    if(item<=0 || item>65535 || cook_of(unsigned(item))==-1 || spice(unsigned(item))) return true;
    o->heat=heat;
    o->list.clear();
    store(index,*o);
    meta_of(travel::world(),index).owner=int32_t(s.user_id());
    log(printable(s.name)+" cooking("+std::to_string(heat)+") in "+travel::world());
    add_ingredient(peer,s,index,unsigned(item),now);
    return true;
}
// Keep stored extras current for map sends: fold every lit oven once a second.
inline uint64_t next_fold=0;
inline void tick(uint64_t now) {
    if(now<next_fold) return;
    next_fold=now+1000;
    for(auto& [name,r]:worlds.rooms) {
        auto found=meta.find(name);
        if(found==meta.end()) continue;
        for(auto it=found->second.begin();it!=found->second.end();) {
            auto t=r.game.fixture_tiles.find(it->first);
            if(t==r.game.fixture_tiles.end() || t->second.extra.empty() || t->second.extra[0]!=extra_kind) { it=found->second.erase(it); continue; }
            if(auto o=parse(t->second.extra); o && o->heat) { fold(*o,it->second,now); t->second.extra=serialize(*o); }
            ++it;
        }
    }
}
} // namespace cooking
