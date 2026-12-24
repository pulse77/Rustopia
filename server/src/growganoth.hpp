// SPDX-License-Identifier: MIT
#pragma once
// Halloween and WinterFest offerings: FeedTheMaw @005f3aa0, HallowModItem
// @005f3130, MawContents @005efbe0, UpdateMawWorld @005faeb0, the drop rules of
// OnDropItem @0054ddb0, and the Stuff-4-Toys Box (DonatedRarity @005f7580,
// OnDropItemOnStuffForToys @006a74d0, HandleStuff4Toys @006971e0).
namespace growganoth {
using namespace seasonal;
constexpr const char* god="Growganoth"; // g_elderGod
constexpr uint16_t maw_weather=9, evil_eye=1226, platform=1222, disabled_platform=1224;

struct Swap { uint16_t from, to; const char* before; const char* after; };
inline const Swap swaps[]={ // tried before the rarity rule
    {0x6d2,0x7a8,"`4The touch of "," corrupts your Fuel Pack!``"},{0x48a,0xc36,"`4The touch of "," corrupts your Forcefield!``"},
    {0x45a,0x103c,"`4The touch of "," twists your tail into a sinister form!``"},
    {0xbe0,0xc1c,"`4"," has cursed your fishing rod!``"},{0x5e,0xc24,"`4"," swaps out your archaic technology for something more 'cutting edge'!``"},
    {0xb5c,0xc24,"`4"," swaps out your archaic technology for something more 'cutting edge'!``"},{0xa4c,0xc24,"`4"," swaps out your archaic technology for something more 'cutting edge'!``"},
    {0x25c,0xc24,"`4"," swaps out your archaic technology for something more 'cutting edge'!``"},
    {0xb2c,0x104c,"`4"," likes skulls that are more evil!``"},{0x8dc,0x104c,"`4"," likes skulls that are more evil!``"},
    {0xb9c,0x1056,"`4Your hair is too cheerful for ","!``"},{0x2fa,0x105e,"`4"," prefers questions of a creepy sort!``"},{0x4ae,0x1488,"`4"," pimps your block!``"},
};
inline const Swap rare_swaps[]={ // tried for items of rarity 200 and more
    {0x16e,0x1028,"`4"," nearly throws up in his own gaping maw at your sickening weaponry!``"},
    {0x112,0x7a4,"`4"," curses your wand!``"},{0x114,0x7a4,"`4"," curses your wand!``"},{0x116,0x7a4,"`4"," curses your wand!``"},
    {0xf2,0x4bc,"`4"," makes a terrible pun that explodes your brain!``"},{0x16a,0x4d2,"`4"," tears your wings apart and curses them with evil!``"},
    {0x250,0x49a,"`4"," consumes the flesh of your beast!``"},{0x3fa,0x49a,"`4"," consumes the flesh of your beast!``"},
    {0x372,0x4d0,"`4"," finds your Butterfly disgustingly colorful!``"},{0x38e,0x4e2,"`4"," calls Frank's wife and she sends him home!``"},
    {0x4de,0x145e,"`4"," curses your scrub top!``"},{0x4a6,0x4be,"`4"," infuses your cat with eldritch magicks!``"},
    {0x4da,0x1460,"`4"," infests your cap with evil!``"},{0x4dc,0x1462,"`4"," curses your mask!``"},
    {0x4e4,0x79c,"`4"," shocks your magnifying glass!``"},{0x4e6,0x79c,"`4"," shocks your magnifying glass!``"},{0x4e0,0x1464,"`4"," curses your pants!``"},
    {0x50e,0x1474,"`4"," turns your door into something torturous!``"},{0x956,0xc32,"`4"," chews your wings and spits out the tough bits!``"},
    {0xed0,0x147c,"`4"," turns your glowstick into something spooky!``"},
    {0xaa2,0xc2a,"`4","'s gaze blackens your aura!``"},{0x136a,0xc2a,"`4","'s gaze blackens your aura!``"},{0x136c,0xc2a,"`4","'s gaze blackens your aura!``"},
    {0xba8,0xc2e,"`4"," infused your wolf with demonic energy!``"},{0x10ee,0x1482,"`4"," curses your body part with something evil!``"},
    {0x10f2,0x1484,"`4"," takes issue with your connectors and makes some adjustments!``"},{0x1360,0x1458,"`4"," infuses your megalodon with demonic energies!``"},
    {0x139a,0x145a,"`4"," turns your chicken into an egg and hatches it with evil!``"},{0x5c2,0x7c6,"`4"," turns your eggs into spider eggs!``"},
    {0x580,0x1486,"`4"," turns your pants to the dark side!``"},{0x5b4,0x7b2,"`4"," turns your wings to the dark side!``"},{0x5e2,0x7b0,"`4"," infests your scarf with evil!``"},
    {0x78e,0xc34,"`4"," infuses your orbs with the souls of the dead!``"},{0x726,0x7ae,"`4"," pimps your ride!``"},
    {0x79e,0x1038,"`4"," infuses your motorcycle with demonic energies!``"},{0x952,0x1046,"`4"," takes issue with your scythe and makes some adjustments!``"},
    {0x384,2000,"`4"," eats your dragon and spits out a bone!``"},{0x562,2000,"`4"," eats your dragon and spits out a bone!``"},{0x628,2000,"`4"," eats your dragon and spits out a bone!``"},
    {0x3a6,0x4ba,"`4This weather displeases ","! He makes it Spooky!``"},{0x3b2,0x4ba,"`4This weather displeases ","! He makes it Spooky!``"},{0x3d8,0x4ba,"`4This weather displeases ","! He makes it Spooky!``"},
    {0x554,0x4ba,"`4This weather displeases ","! He makes it Spooky!``"},{0x5d2,0x4ba,"`4This weather displeases ","! He makes it Spooky!``"},{0x6d6,0x4ba,"`4This weather displeases ","! He makes it Spooky!``"},
    {0x12a8,0x4ba,"`4This weather displeases ","! He makes it Spooky!``"},{0x131c,0x4ba,"`4This weather displeases ","! He makes it Spooky!``"},{0x13f8,0x4ba,"`4This weather displeases ","! He makes it Spooky!``"},
};
inline bool corrupted(uint16_t id) {
    static const uint16_t rows[]={0x7a8,0x7aa,0xc36,0xc1a,0xc24,0x102a,0x102c,0x102e,0x1030,0x1032,0x1034,0x104c,0x105c,0x1056,0x105e,0x103c,0xc1c,0x105a,0x1060,0x1096,0x1098};
    return std::find(std::begin(rows),std::end(rows),id)!=std::end(rows);
}
inline bool chemical(uint16_t id) { return (id>=0x392 && id<=0x39c) || id==0x7aa || id==0x7f6 || id==0x89e || id==0x115c; } // IsChemical @00775760
inline const uint16_t maw_items[]={1208,1992,5256,1222,1198,1982,1200,4160,1220,1202,5240,1238,4162,5238,1168,4164,3116,1172,1230,1194,1192,1226,1196,1236,1182,1184,1186,1188,1994,1972,1980,4154,3102,5222,5224,5232,1988,4158,1170,1984,1216,1218,5248,3106,3110};
// MawContents @005efbe0: `count` draws no rarer than the offering, the rarest wins.
inline uint16_t maw_contents(unsigned rarity,unsigned count) {
    const auto& g=worlds.base;
    std::vector<uint16_t> fits;
    for(auto id:maw_items) if(g.rarity_of(id)<=rarity) fits.push_back(id);
    if(fits.empty()) return maw_items[0];
    uint16_t best=0;
    for(unsigned i=0;i<count;++i) { const auto got=fits[size_t(side::random(int(fits.size())))]; if(!best || g.rarity_of(got)>g.rarity_of(best)) best=got; }
    return best;
}
struct Offer { std::string line; bool taken=true; std::vector<std::pair<uint16_t,unsigned>> gifts; };
// The text, whether the offering is taken, and what comes back.
inline Offer judge(uint16_t id,unsigned count,unsigned rarity) {
    const auto message=[](const char* before,const char* after) { return std::string(before)+god+after; };
    if(corrupted(id)) return {message("`4"," has already corrupted this! He eats you instead!``"),false,{}};
    for(const auto& s:swaps) if(s.from==id) return {message(s.before,s.after),true,{{s.to,count}}};
    if(chemical(id)) return {message("`4The touch of "," corrupts your chemicals!``"),true,{{0x7aa,count}}};
    if(fishing::bait(id) && id!=0xd68) { // IsBait @007757d0
        const uint16_t to=id==0xbc4 || id==0xbc6 || id==0xb62?0x1096:id==0xbc8 || id==0xbca?0x1098:id==0xc92 || id==0xbcc?0xc1a:0;
        Offer o{message("`4The touch of "," twists your bait into something... wrong!``"),true,{}};
        if(to) o.gifts.push_back({to,count});
        return o;
    }
    if(id>=0xcd8 && id<=0xce2 && !(id&1)) return {message("`4"," prefers Doompunk to Steampunk!``"),true,{{uint16_t(id+0x352),count}}};
    if(id==0xde4) {
        unsigned houses=0;
        for(unsigned i=0;i<count;++i) houses+=side::random(100)<80;
        Offer o{message("`4Caves are nice, but "," prefers haunted houses!``"),true,{}};
        if(houses) o.gifts.push_back({0x105a,houses});
        if(count>houses) o.gifts.push_back({0x105c,count-houses});
        return o;
    }
    if(((id>=0x121a && id<=0x121e) || (id>=0x19e && id<=0x1aa)) && !(id&1)) return {message("`4Your earthly music displeases ","!``"),true,{{0x1060,count}}};
    if(!rarity) return {"",false,{}};
    if(rarity<200) return {message("`4"," is pleased by your offering and grants a reward! Also, he eats you.``"),true,{{maw_contents(rarity,count),1}}};
    for(const auto& s:rare_swaps) if(s.from==id) return {message(s.before,s.after),true,{{s.to,count}}};
    return {message("`4"," rejects your puny offering and eats you instead!``"),false,{}};
}
inline bool open_maw() { return is(halloween) && growch::active_weather(room().game)==maw_weather; }
inline bool at_maw(const Session& s) { return std::fabs(s.x+10-1600)<96 && std::fabs(s.y+15-480)<32; }
inline void feed(ENetPeer* peer,Session& s,uint16_t id,unsigned count) {
    const auto offer=judge(id,count,room().game.rarity_of(id));
    const auto plural=[](unsigned n,const std::string& name) { return n==1?"`2"+name+"``":std::to_string(n)+" `2"+name+"``"; };
    if(!offer.line.empty()) { say(peer,offer.line); side::bubble(peer,s.id,offer.line); }
    if(offer.taken && s.inventory.remove(id,count)) { // HallowModItem @005f3130
        say(peer,plural(count,side::item_name(id))+(count==1?" was":" were")+" devoured by Growganoth!");
        credit(s,47,1,false);
        for(const auto& [gift,n]:offer.gifts) {
            side::give(peer,s,gift,n);
            say(peer,(n==1?"A `2"+side::item_name(gift)+"`` was":std::to_string(n)+" `2"+side::item_name(gift)+"s`` were")+" bestowed upon you!");
        }
        refresh_equipment(s);
        side::send_inventory(peer,s);
    }
    crafting::score(peer,s,11,1);
    begin_death(s,"Growganoth");
}
// OnDropItem @0054ddb0: true when the drop ends here.
inline bool dropped(ENetPeer* peer,Session& s,unsigned id,long long count) {
    if(id>65535 || count<=0 || count>s.inventory.quantity(uint16_t(id)) || dialogs::unlimited(id) || dialogs::untradeable(id)) return false;
    if((id==4364 && playmod_manager::has(s,169)) || (id==2992 && playmod_manager::has(s,131))) {
        side::overlay(peer,"You can't drop that while wolfed out."); side::sfx(peer,"audio/cant_place_tile.wav",0); return true;
    }
    if(open_maw()) {
        if(dialogs::fish(id) && count!=s.inventory.quantity(uint16_t(id))) return false;
        if(s.respawn_at) return true;
        if(at_maw(s)) feed(peer,s,uint16_t(id),unsigned(count));
        else side::overlay(peer,"Not close enough to the maw!");
        return true;
    }
    if(id==magic_egg) if(const auto tile=dialogs::front_tile(s); tile && room().game.foreground[*tile]==bunny_egg) {
        const auto size=egg_size(*tile);
        const auto fed=unsigned(std::min<long long>(count,1000-std::min<uint32_t>(size,1000)));
        if(!fed || !s.inventory.remove(magic_egg,fed)) return true;
        set_egg(*tile,size+fed); consumable_items::publish(*tile); side::send_inventory(peer,s);
        fx(fed>3?0x43:0x42,px(*tile),py(*tile));
        return true;
    }
    return false;
}
inline void update_maw() {
    auto& g=room().game;
    const int limit=int(percent);
    int eyes=0, platforms=0;
    for(int tries=0;tries<300 && (eyes<limit || platforms<limit);++tries) {
        const int x=side::random(100), y=side::random(55);
        if(std::abs(y-15)<=1 && x>=47 && x<=52) continue;
        const auto tile=size_t(y*100+x);
        auto& fg=g.foreground[tile];
        if(fg==evil_eye && eyes<limit) { ++eyes; consumable_items::set_flags(tile,uint16_t(consumable_items::flags_at(tile)^0x40)); }
        else if((fg==platform || fg==disabled_platform) && platforms<limit) { ++platforms; fg=fg==platform?disabled_platform:platform; }
        else continue;
        consumable_items::publish(tile);
    }
}
// [S] The map of GROWGANOTH was an external file. This stand-in opens the maw's
// weather and hangs a few Creepstone Platforms and Evil Eyes over the ordinary world.
inline void stand_in(gameplay::World& g) {
    if(!is(halloween) || world_balance::set_of(travel::world())!=1 || std::count(g.foreground.begin(),g.foreground.end(),platform)) return;
    g.weather=maw_weather;
    const auto door=g.main_door();
    const auto row=[&](int y,int from,int to,uint16_t id) {
        for(int x=from;x<=to;++x) if(const auto tile=size_t(y*100+x); tile!=door && tile!=door+100) g.foreground[tile]=id;
    };
    for(int y=8;y<int(door/100);++y) for(int x=38;x<=61;++x) if(const auto tile=size_t(y*100+x); tile!=door) g.foreground[tile]=0;
    row(16,47,52,platform);
    for(int y=19;y<int(door/100);y+=3) row(y,(y/3)%2?41:51,(y/3)%2?48:58,platform);
    for(int x:{44,46,53,55}) row(11,x,x,evil_eye);
    room().dirty=true;
}

// ---- Stuff-4-Toys Box ----
constexpr uint16_t toy_box=4264;
inline uint64_t donated_total=0; // counter "stuffdonate", in memory [S]
inline const char* donor_level(uint32_t given) { return given>=500000?"`9Gold":given>=250000?"`wSilver":given>=100000?"`6Bronze":nullptr; }
inline std::string toy_dialog(const Session& s,size_t tile,uint16_t id) {
    std::string out="set_default_color|`o\nadd_label_with_icon|big|`w"+side::item_name(toy_box)+"``|left|"+std::to_string(toy_box)+"|\nadd_spacer|small|\nembed_data|tilex|"
        +std::to_string(tile%100)+"\nembed_data|tiley|"+std::to_string(tile/100)+"\n";
    if(id) {
        const auto have=std::to_string(s.inventory.quantity(id));
        return out+"add_textbox|How many "+item(id)+" (rarity "+std::to_string(room().game.rarity_of(id))+") do you want to donate to our program? You are carrying "+have
            +" right now.|left|\nadd_text_input|amt||"+have+"|3|\nembed_data|itemID|"+std::to_string(id)+"\nadd_textbox|We appreciate you donating whatever you can! You are bringing light into the lives of Growtopians who can't scrape together a World Lock of their own.|left|\nend_dialog|stuff4toys|Exit|Donate!|\n";
    }
    const auto toy=uint64_t(std::max(1.f,rare)), given=uint64_t(get_stat(s,rarity_given)>>2);
    const auto* level=donor_level(uint32_t(given));
    return out+"add_textbox|Welcome to the `9Stuff-4-Toys Program``! You can drop off any unwanted items here (as long as they have rarity!), and for every "+std::to_string(toy)
        +" rarity donated, our specially trained `2Present Goblins`` will give away a holiday toy to a needy Growtopian. 'Tis the season for giving!|left|\n"
          "add_smalltext|To donate an item, tap it in your inventory, then tap the Stuff-4-Toys Box. Don't use the Drop button!|left|\nadd_spacer|small|\n"
          "add_smalltext|Total rarity donated: "+std::to_string(donated_total)+"|left|\nadd_smalltext|Total toys given away: "+std::to_string(donated_total/toy)
        +"|left|\nadd_smalltext|Toys awaiting delivery: 0|left|\nadd_spacer|small|\nadd_smalltext|" // goblins deliver at once here [S]
        +(level?std::string("You are a ")+level+" Level Donator``, with "+std::to_string(given)+" rarity donated!":"You have personally donated "+std::to_string(given)+" rarity.")
        +"|left|\nend_dialog|stuff4toys|Exit||\n";
}
inline void donated(ENetPeer* peer,Session& s,uint32_t rarity) { // DonatedRarity @005f7580
    donated_total+=rarity;
    const auto old=get_stat(s,rarity_given);
    const auto total=uint32_t(std::min<uint64_t>(uint64_t(old>>2)+rarity,99999999));
    auto level=old&3;
    struct Gift { uint32_t need; uint16_t id; const char* line; };
    static const Gift gifts[]={{100000,0x10c4,"We declare you a `6Bronze Level Donator``, and award you our fabulous `2Stuff-4-Toys Tote Bag!``"},
        {250000,0x10be,"We declare you a `wSilver Level Donator``, and award you our fabulous `2Stuff-4-Toys T-Shirt!``"},
        {500000,0x10c0,"We declare you a `9Gold Level Donator``, and award you the amazing `2Present Goblin Home Edition!``"}};
    std::string line="Thank you for your generosity!";
    if(level<3 && total>=gifts[level].need) {
        if(s.inventory.add(gifts[level].id,1)) { line+=std::string(" ")+gifts[level].line; ++level; side::send_inventory(peer,s); }
        else line+=" We have a special gift for you, but you need more room in your inventory for it. Donate again when you have room!";
    }
    set_stat(s,rarity_given,total*4+level);
    side::bubble(peer,s.id,line);
}
inline bool use_box(ENetPeer* peer,Session& s,size_t tile,uint16_t id) {
    if(!is(winterfest)) { side::bubble(peer,s.id,"Sorry, the Stuff-4-Toys program only runs during WinterFest. That's the only time orphans want toys!"); return true; }
    if(id) {
        if(!s.inventory.quantity(id)) { side::bubble(peer,s.id,"Your item vanished!"); return true; }
        if(dialogs::untradeable(id)) { side::bubble(peer,s.id,"You can't donate untradeable items."); return true; }
        if(const auto rarity=room().game.rarity_of(id); !rarity || rarity==999) { side::bubble(peer,s.id,"I'm sorry, we can't accept items without rarity!"); return true; }
    }
    social::dialog(peer,toy_dialog(s,tile,id));
    return true;
}
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t held,int x,int y) {
    if(x<0 || y<0 || x>=100 || y>=60 || s.respawn_at || !within_reach(s,x,y)) return false;
    const auto tile=size_t(y*100+x);
    if(held==toy_box) {
        const auto& g=room().game; // IsLockedOrWorldLocked; the refusal text was not recovered
        if(!g.controlling_lock(tile) && !g.world_lock()) return false;
        return place(peer,s,toy_box,tile,{});
    }
    if(room().game.foreground[tile]!=toy_box || held>65535 || !room().game.controlling_lock(tile)) return false;
    if(held==18) { if(displays::undamaged(unsigned(tile))) use_box(peer,s,tile,0); return false; } // the punch still counts
    return use_box(peer,s,tile,held==32?0:uint16_t(held));
}
inline bool activate(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    const auto tile=size_t(y*100+x);
    return social::near_tile(s,x,y) && room().game.foreground[tile]==toy_box && use_box(peer,s,tile,0);
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    if(which!="stuff4toys") return false;
    const auto number=[&](const char* key) { auto v=field(f,key); if(!v.empty() && v.back()=='|') v.pop_back(); return side::digits(v,5)?std::stoi(v):-1; };
    const int id=number("itemID"), amount=number("amt"), x=number("tilex"), y=number("tiley");
    if(id<=0 || id>65535 || amount<=0 || x<0 || x>=100 || y<0 || y>=60 || !within_reach(s,x,y)) return true;
    const auto tile=size_t(y*100+x);
    if(!is(winterfest) || room().game.foreground[tile]!=toy_box || dialogs::untradeable(unsigned(id))) return true;
    const auto rarity=room().game.rarity_of(uint16_t(id));
    if(!rarity || rarity==999) return true;
    const auto have=s.inventory.quantity(uint16_t(id));
    if(amount>int(have)) { side::bubble(peer,s.id,"You don't have that many!"); return true; }
    if(dialogs::fish(unsigned(id)) && amount!=int(have)) { side::bubble(peer,s.id,"You can't donate part of a fish!"); return true; }
    if(!s.inventory.remove(uint16_t(id),unsigned(amount))) return true;
    refresh_equipment(s); side::send_inventory(peer,s);
    playmod_manager::play(s,"audio/blorb.wav");
    throws::to_tile(s,tile,uint16_t(id));
    donated(peer,s,uint32_t(rarity)*uint32_t(amount));
    return true;
}
inline uint64_t next_maw=0;
inline void tick(uint64_t now) {
    if(!is(halloween) || now<next_maw) return;
    next_maw=now+uint64_t(effect_rate)*1000;
    std::vector<std::string> names;
    for(const auto& [name,r]:worlds.rooms) if(!r.players.empty() && growch::active_weather(r.game)==maw_weather) names.push_back(name);
    for(const auto& name:names) side::in_room(name,[] { update_maw(); });
}
inline const late::Register names({{1226,"Evil Eye"},{1222,"Creepstone Platform"},{1224,"Disabled Platform"},{4264,"Stuff-4-Toys Box"},{4292,"Stuff-4-Toys Tote Bag"},
    {4286,"Stuff-4-Toys Shirt"},{4288,"Present Goblin Home Edition"}});
} // namespace growganoth
