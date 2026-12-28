// SPDX-License-Identifier: MIT
#pragma once
// Silkworm (tile 3316, item action 72, tile extra 31): WormSystem @005cd620..
// @005d02e0, TileExtra::GetTamagotchiFood/Water/Sick @00796530/@00796770/
// @007969a0 (the shared growth step), TileExtra::Init case 0x48 @007957d0,
// TileExtra::Serialize case 0x1f @00797a60, ClientDialog::OnWrenchSilkworm
// @0068c290, HandleSilkwormDialog @006846f0, OnUseLeashOrSaddleOnSilkworm
// @00677ff0 and HandleLeashOrSaddleDialog @00666cd0. String addresses that the
// export lost were read from the reference ELF's string table.
//
// State lives in the tile extra itself (saved with the world). The 5.63
// layout (client/src/modern_extra.rs kind 31, protocol audit row 31) is the
// reference's: u8 flags, string name, u32 age, u32 silk, u32 timer, u8 anim,
// then the action-72 record of four u32: food, water, colour, sick.

namespace progress { inline void on_equip(ENetPeer* peer,Session& s); }
namespace playmod_manager { inline std::string time_left(uint32_t seconds); }
namespace silkworm {
constexpr uint16_t worm=3316, leash=3628, saddle=3630, medicine=782, devil=126, angel=128, gruel=4410;
constexpr uint8_t kind=31;
constexpr uint32_t day=86400, cap=259200, half_day=43200, life=1728000, elderly=1296000;
// TileExtra flag byte (+9): 1 dead, 2 supercharged for this harvest, 4
// supercharged for the next one, 8 devilish, 16 angelic.
constexpr uint8_t dead=1, super_now=2, super_next=4, devilish=8, angelic=16;

struct Worm {
    uint8_t flags=0; std::string name;
    uint32_t age=0, silk=0, timer=0; uint8_t anim=0;
    uint32_t food=0, water=0, colour=0, sick=0;
};
inline wire::Bytes serialize(const Worm& w) {
    wire::Writer out(64);
    out.u8(kind); out.u8(w.flags); out.str16(w.name);
    out.u32(w.age); out.u32(w.silk); out.u32(w.timer); out.u8(w.anim);
    out.u32(w.food); out.u32(w.water); out.u32(w.colour); out.u32(w.sick);
    return out.data;
}
inline std::optional<Worm> parse(const wire::Bytes& b) {
    if(b.size()<4 || b[0]!=kind) return std::nullopt;
    Worm w; w.flags=b[1];
    const size_t n=size_t(b[2]|b[3]<<8);
    if(b.size()!=4+n+29) return std::nullopt;
    w.name.assign(b.begin()+4,b.begin()+4+long(n));
    const auto* p=b.data()+4+n;
    w.age=wire::at32(p); w.silk=wire::at32(p+4); w.timer=wire::at32(p+8); w.anim=p[12];
    w.food=wire::at32(p+13); w.water=wire::at32(p+17); w.colour=wire::at32(p+21); w.sick=wire::at32(p+25);
    return w;
}

// GetRandomPart @00721190: Random(50) into this table (the same table the
// pet trainers use, transcribed in pet_battle_engine.hpp).
inline const char* const name_parts[50]={"Death","Gar","Lite","Wave","Rat","Zero","Grow","Mouse","Luck","Bucks","Cry","Board",
    "You","Flash","Banana","Einst","Azure","Grip","Punch","Laugh","Solid","Snake","Duck","Len","Sickle","Bill","Smile","Joy",
    "Shiny","Watch","Pie","Dawn","Brave","Head","Tor","Fairy","Smell","Dar","Tiny","Krazy","Bob","Burp","Tickle","Wiggle",
    "Squish","Fun","Good","Bad","Fire","Cake"};
// TileExtra::Init case 0x48: two random parts, food and water 21 600 s, a
// random opaque colour, everything else zero.
template<class R> inline Worm make(R&& random_range) {
    Worm w;
    w.name=std::string(name_parts[random_range(0,50)])+name_parts[random_range(0,50)];
    const int r=random_range(0,256), g=random_range(0,256), b=random_range(0,256);
    w.colour=uint32_t(b)*0x1000000u+uint32_t(r)*0x100u+0xffu+uint32_t(g)*0x10000u;
    w.food=w.water=0x5460;
    return w;
}

// TileExtra::GetTamagotchiFood @00796530 (and the identical Water/Sick
// getters): advance a worm by dt whole seconds.
inline void advance(Worm& w,uint32_t dt) {
    const bool was_dead=w.flags&dead;
    uint32_t starve=0;
    if(dt<w.food) w.food-=dt; else { starve=dt-w.food; w.food=0; }
    if(dt<w.water) w.water-=dt; else { starve=std::max(starve,dt-w.water); w.water=0; }
    if(w.sick==0) {
        if(starve) {
            w.sick=starve;
            if(starve<dt) w.silk+=dt-starve;
            if(w.sick>day) w.flags|=dead;
        }
    } else {
        w.sick+=dt;
        if(w.sick>day) w.flags|=dead;
    }
    if(int64_t(w.timer)-int64_t(dt)<1) { w.timer=0; w.anim=0; } else w.timer-=dt;
    if(!(w.flags&dead) || !was_dead) {
        const auto old=w.age;
        w.age+=dt;
        if(w.age>life) w.flags|=dead;
        if(w.sick==0 && w.age>=day) {
            const uint32_t productive=old<day?w.age-day:dt;
            w.silk=productive+w.silk<=day?productive+w.silk:day;
        }
    } else w.anim=0;
}

// Item classes. IsMedicine @005cd700, IsSuperFood @005cd710, IsSickening
// @005cd750, IsWater @005cd770, IsFood @005cd820 (the decompiler shows its
// argument in ESI, which is the fed item).
inline bool is_medicine(int id) { return id==medicine; }
inline bool is_super_food(int id) { return id==1488 || id==1662 || id==1602 || id==2002 || id==1056; }
inline bool is_sickening(int id) { return id==614 || id==540; }
inline bool is_water(int id) {
    switch(id) {
        case 1602: case 1634: case 822: case 1488: case 3064: case 540: case 868: case 1368: case 1374:
        case 3240: case 1662: case 3228: case 3622: case 4984: case 4844: case 4846: case 4848: return true;
        default: return false;
    }
}
inline bool is_food(int id) {
    if(id==868 || id==540 || id==3228 || id==1374) return true; // food and drink
    return !is_water(id) && id!=medicine;
}
// FeedWorm's own list of water items (one more than IsWater: 1634 is in
// IsWater through the 0x642 mask, 1634 is also listed explicitly).
inline bool feed_water_branch(int id) { return is_water(id); }
// WormSystem::WormSystem @005d02e0: the explicit worm foods; IsWormFood
// @005cd680 also accepts consumables of type 3 (food) and 10.
inline const uint16_t foods[]={386,782,822,874,962,1488,2734,3064,3240,196,540,614,676,712,960,868,1368,1056,1474,
    1602,1634,1772,1964,2002,1662,126,128,4666,4564,4578,4580,4586,4588,4602,4672,4766,4844,4846,4848,4982,4984};
inline bool is_worm_food(int id,int consumable_type) {
    if(consumable_type==3 || consumable_type==10) return true;
    return std::find(std::begin(foods),std::end(foods),id)!=std::end(foods);
}

// EatColors @005cd900: each RGB channel moves 25 toward the colour of the
// item's seed (even ids use id+1). Gruel is colourless. The seed colour is
// items.dat's first seed-appearance colour (ItemInfo+0x54, inferred).
inline int toward(int value,int target) {
    return target<value?std::max(target,value-25):std::min(target,value+25);
}
inline uint32_t eat_colors(uint32_t worm_colour,int item,const std::vector<uint32_t>& seed_colors) {
    if(item==gruel) return worm_colour;
    const size_t seed=size_t(item+((item&1)==0?1:0));
    const uint32_t c=seed<seed_colors.size()?seed_colors[seed]:0;
    const int r=toward(int(worm_colour>>8&0xff),int(c>>8&0xff));
    const int g=toward(int(worm_colour>>16&0xff),int(c>>16&0xff));
    const int b=toward(int(worm_colour>>24),int(c>>24));
    return uint32_t(b)*0x1000000u+uint32_t(r)*0x100u+0xffu+uint32_t(g)*0x10000u;
}

// CalculateSilkColor @005cf590: the nearest of nine thread colours (table
// at 0x9457c0), first match wins ties.
struct Thread { int r,g,b; uint16_t item; };
inline const Thread threads[9]={{255,0,0,3318},{0,255,0,3320},{0,0,255,3322},{0,0,0,3324},{255,255,255,3326},
    {128,128,128,3328},{255,255,0,3330},{255,0,255,3332},{0,255,255,3334}};
inline uint16_t silk_color(uint32_t colour) {
    const int r=int(colour>>8&0xff), g=int(colour>>16&0xff), b=int(colour>>24);
    int best=-1; uint16_t item=0;
    for(const auto& t:threads) {
        const int d=(t.r-r)*(t.r-r)+(t.g-g)*(t.g-g)+(t.b-b)*(t.b-b);
        if(d<best || best<0) { best=d; item=t.item; }
    }
    return item;
}
// HandleLeashOrSaddleDialog: purple and yellow swap places in the mount
// ranges; the leash adds 314 (Leashed Silkworm), the saddle 332 (Riding).
inline uint16_t mount_for(uint16_t thread,uint16_t tool) {
    if(thread==3332) thread=3330; else if(thread==3330) thread=3332;
    return uint16_t(thread+(tool==leash?0x13a:0x14c));
}

// FeedWorm @005cda20. Returns whether the item is consumed (FeedWorm's
// result); the bubble is private to the feeder. Gaining 10 XP and the
// eating animation (timer 2, anim 1: SetLockOwner(2) and
// SetFruitCountToSpawn(1), field mapping inferred from Serialize) happen
// on every consumed feed except the devil/angel marks.
struct Fed { bool consumed=false, xp=false; std::string bubble; };
template<class R> inline Fed feed(Worm& w,int item,const std::string& item_name,R&& random) {
    Fed out;
    if(w.flags&dead) { out.bubble=w.name+" has gone to a better place."; return out; }
    if(item==devil) { out.bubble=w.name+" is a devilish worm."; w.flags|=devilish; out.consumed=true; return out; }
    if(item==angel) { out.bubble=w.name+" is an angelic worm."; w.flags|=angelic; out.consumed=true; return out; }
    if(is_medicine(item)) {
        if(!w.sick) { out.bubble=w.name+" is already healthy!"; return out; }
        w.sick=0; w.food=std::max(w.food,300u); w.water=std::max(w.water,300u);
        out.bubble="`2"+w.name+" got better!``";
        w.anim=1; w.timer=2; out.consumed=out.xp=true;
        return out;
    }
    if(w.sick) { out.bubble="`4"+w.name+" is too sick to eat or drink!``"; return out; }
    bool ate=false;
    if(feed_water_branch(item)) {
        if(is_food(item)) {
            if(w.water>=cap) { out.bubble="`4"+w.name+" is too bloated to drink anything!``"; return out; }
            if(w.food>=cap) { out.bubble="`4"+w.name+" is too stuffed to eat!``"; return out; }
            w.water+=half_day; w.food+=half_day;
            out.bubble="`2"+w.name+" slurps up the "+item_name+"!``";
            ate=true;
        } else {
            if(w.water>=cap) { out.bubble="`4"+w.name+" is too bloated to drink anything!``"; return out; }
            w.water+=day;
            out.bubble="`2"+w.name+" drinks down the "+item_name+"!``";
        }
    } else {
        if(w.food>=cap) { out.bubble="`4"+w.name+" is too stuffed to eat!``"; return out; }
        w.food+=day;
        out.bubble="`2"+w.name+" devours the "+item_name+"!``";
        ate=true;
    }
    (void)ate; // EatColors runs for the food branches; the caller applies it.
    if(is_super_food(item)) w.flags|=w.silk<day?super_now:super_next;
    if(is_sickening(item) || (is_food(item) && random(100)==1)) {
        out.bubble="`5"+w.name+" got violently ill!``"; // replaces the eating line (sent second in the reference)
        w.sick=1;
    }
    w.anim=1; w.timer=2; out.consumed=out.xp=true;
    return out;
}
// Whether FeedWorm's colour step applies (both food branches, not drinks).
inline bool colours_on_feed(int item) { return !is_medicine(item) && item!=devil && item!=angel && is_food(item); }

// Punched @005cf690: with a day of silk, take it and make 1-10 threads
// (10 when supercharged); the flags roll forward and the marks clear.
struct Harvest { uint16_t item=0; int amount=0; std::string bubble; };
template<class R> inline Harvest punch(Worm& w,const std::function<std::string(uint16_t)>& name,R&& random_range) {
    Harvest h;
    if(w.silk<day || (w.flags&dead)) return h;
    w.silk-=day;
    h.item=silk_color(w.colour);
    h.amount=random_range(1,11);
    if(w.flags&super_now) h.amount=10;
    // The reference also builds a "`2"/"`9" prefix here that the visible
    // concatenation does not use; the bubble follows the visible order.
    h.bubble=w.name+" produced "+std::to_string(h.amount)+" "+name(h.item)+"!``";
    if(w.flags&super_next) w.flags=uint8_t((w.flags&~super_next)|super_now); else w.flags&=uint8_t(~super_now);
    w.flags&=uint8_t(~(devilish|angelic));
    return h;
}

// OnWrenchSilkworm @0068c290.
inline std::string wrench_dialog(const Worm& w,int x,int y,const std::function<std::string(uint32_t)>& time) {
    std::string d="set_default_color|`o\nadd_label_with_icon|big|`w"+w.name+" the Silkworm``|left|"+std::to_string(worm)
        +"|\nadd_spacer|small|\nembed_data|tilex|"+std::to_string(x)+"\nembed_data|tiley|"+std::to_string(y)+"\n";
    if(w.flags&dead) {
        d+="add_textbox|While it's possible that "+w.name+" is just pining for the fjords, it's more likely that it's joined the choir invisible, met its maker, shuffled off this mortal coil, and is an ex-worm. Not much left to do but clean up the mess with a few punches.|left|\n";
        d+="add_textbox|Died at age: "+time(w.age)+"|left|\n";
        return d+"end_dialog|silkworm|Close||\n";
    }
    d+="add_text_input|wormname|Name:|"+w.name+"|20|\n";
    d+="add_smalltext|(note: Inappropriate names will result in your worm being deleted entirely)|left|\n";
    d+="add_textbox|Status: ";
    if(w.age>elderly) d+="`wElderly`` and ";
    if(w.flags&(super_now|super_next)) d+="`9Supercharged`` and ";
    if(w.sick) d+="`2Feeling ill.``";
    else if(w.food<half_day) d+="`5Hungry!``";
    else if(w.water<half_day) d+="`1Thirsty!``";
    else if(w.food>=cap) d+="`5Stuffed full!``";
    else if(w.water>=cap) d+="`1Bloated!``";
    else d+="`wHealthy.";
    d+="|left|\n";
    if(w.silk>=day) d+="add_textbox|- ready to produce silk.|left|\n";
    d+="add_textbox|Age: "+time(w.age)+"|left|\n";
    return d+"add_spacer|small|\nend_dialog|silkworm|Close|Update|\n";
}
// HandleSilkwormDialog @006846f0: colour codes stripped, an empty name
// becomes two random parts, names over 20 characters or changed by the swear
// filter are refused.
template<class R> inline std::string rename(Worm& w,std::string name,R&& random_range,bool& changed) {
    changed=false;
    std::string clean;
    for(size_t i=0;i<name.size();++i) { if(name[i]=='`' && i+1<name.size()) { ++i; continue; } clean+=name[i]; }
    if(clean.empty()) clean=std::string(name_parts[random_range(0,50)])+name_parts[random_range(0,50)];
    if(clean==w.name) return "";
    if(clean.size()>20 || !swear::clean(clean)) return "That's not a good name for a silkworm!";
    w.name=clean; changed=true;
    return "";
}
// OnUseLeashOrSaddleOnSilkworm @00677ff0.
inline std::string leash_dialog(const Worm& w,uint16_t tool,int x,int y,const std::function<std::string(uint16_t)>& name) {
    const auto mount=mount_for(silk_color(w.colour),tool);
    std::string d="set_default_color|`o\nadd_label_with_icon|big|`w"+w.name+" the Silkworm``|left|"+std::to_string(worm)
        +"|\nadd_spacer|small|\nembed_data|itemID|"+std::to_string(tool)+"\nembed_data|tilex|"+std::to_string(x)
        +"\nembed_data|tiley|"+std::to_string(y)+"\n";
    d+=tool==leash?"add_textbox|You wanna take your Silkworm for a walk? Here's what you need to know:|left|\n"
                  :"add_textbox|You wanna ride your Silkworm? Here's what you need to know:|left|\n";
    d+="add_smalltext|- This will consume the `5"+name(tool)+"``, and permanently change your `5Silkworm`` into a `5"+name(mount)+"``.|left|\n";
    d+="add_smalltext|- Your Silkworm will become immortal and never require food or water again! Like a vampire!|left|\n";
    d+="add_smalltext|- Once it has had a taste of freedom, there is no way to get your worm to go back to producing silk.|left|\n";
    d+="add_textbox|So are you sure you want to leash your Silkworm?|left|\n";
    return d+"end_dialog|leashsaddle|No Way|Absolutely I Do|\n";
}

// ------------------------------------------------------------ server glue
inline std::vector<uint32_t>& seed_colors() { static std::vector<uint32_t> c; return c; }
// Last growth step per world and tile (wall ms). The reference ages worms
// only while their world is loaded, so a worm not stepped for over five
// seconds (unloaded world, restart) restarts its clock without ageing.
inline std::map<std::string,std::map<size_t,uint64_t>> clocks;
inline uint64_t next_scan=0;
constexpr uint64_t stale_ms=5000;

inline std::optional<Worm> load(size_t tile) {
    auto& game=room().game;
    if(game.foreground[tile]!=worm) return std::nullopt;
    const auto found=game.fixture_tiles.find(tile);
    if(found==game.fixture_tiles.end()) return std::nullopt;
    return parse(found->second.extra);
}
inline void store(size_t tile,const Worm& w) {
    auto& t=room().game.fixture_tiles[tile];
    t.extra=serialize(w); t.flags|=1;
    room().dirty=true;
}
// The growth step that GetGrowth/Serialize run before every read.
inline std::optional<Worm> current(size_t tile,uint64_t now) {
    auto w=load(tile);
    if(!w) return w;
    auto& last=clocks[travel::world()][tile];
    if(!last || now<last || now-last>stale_ms) { last=now; return w; }
    const auto dt=uint32_t((now-last)/1000);
    if(!dt) return w;
    last=now-(now-last)%1000;
    advance(*w,dt);
    store(tile,*w);
    return w;
}
inline void publish(size_t tile) { social::publish(unsigned(tile)); }

inline bool feed_tile(ENetPeer* peer,Session& s,uint16_t item,int x,int y) {
    const auto tile=size_t(y*100+x);
    if(!room().game.can_edit(tile,int32_t(s.user_id())) || !within_reach(s,x,y)) return false; // inferred access gate
    auto w=current(tile,side::now_ms());
    if(!w) return false;
    int type=-1; // gConsumables row type (IsWormFood reads it through the consumable table)
    for(const auto& row:playmods::consumables) if(row.item==item) { type=row.type; break; }
    if(!is_worm_food(item,type)) return false;
    const auto colour=w->colour;
    auto fed=feed(*w,item,side::item_name(item),side::random);
    side::bubble(peer,s.id,fed.bubble);
    if(!fed.consumed) return true;
    if(colours_on_feed(item)) w->colour=eat_colors(colour,item,seed_colors());
    s.inventory.remove(item,1);
    side::send_inventory(peer,s);
    if(fed.xp) gain_xp(peer,s,10);
    store(tile,*w);
    publish(tile);
    return true;
}
inline bool punch_tile(ENetPeer* peer,Session& s,int x,int y) {
    const auto tile=size_t(y*100+x);
    if(!room().game.can_edit(tile,int32_t(s.user_id())) || !within_reach(s,x,y)) return false;
    auto w=current(tile,side::now_ms());
    if(!w) return false;
    auto h=punch(*w,side::item_name,side::random_range);
    if(!h.item) return false; // not ready (or dead): the punch damages the tile
    side::bubble(peer,s.id,h.bubble);
    store(tile,*w);
    // GiveItemOrDropIfCant: into the backpack, else dropped on the worm's tile.
    if(s.inventory.add(h.item,unsigned(h.amount))) side::send_inventory(peer,s);
    else {
        gameplay::Result r;
        room().game.spawn_scattered(r,x,y,h.item,unsigned(h.amount));
        for(const auto& packet:r.packets) side::world_packet(packet);
    }
    publish(tile);
    return true;
}
inline void equip(ENetPeer* peer,Session& s,uint16_t id) {
    if(id>=clothing_slots.size() || clothing_slots[id]>=9) return;
    auto& slot=s.clothing[clothing_slots[id]];
    if(slot==id) return;
    const auto before=character_state::active(s);
    slot=id;
    for(const auto& line:character_state::changes(before,character_state::active(s))) say(peer,line);
    progress::on_equip(peer,s);
    for(auto& player:room().players) social::appearance(player.first,s);
}
inline bool leash_return(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    const auto tx=field(f,"tilex"), ty=field(f,"tiley"), item=field(f,"itemID");
    if(!side::digits(tx,2) || !side::digits(ty,2) || !side::digits(item,5)) return true;
    const int x=std::stoi(tx), y=std::stoi(ty);
    const auto tool=uint16_t(std::stoul(item));
    if(x>=100 || y>=60 || (tool!=leash && tool!=saddle)) return true;
    const auto tile=size_t(y*100+x);
    if(!room().game.can_edit(tile,int32_t(s.user_id()))) return true;
    auto w=current(tile,side::now_ms());
    if(!w) return true;
    const auto thread=silk_color(w->colour);
    if(!thread || !s.inventory.quantity(tool)) return true;
    const auto mount=mount_for(thread,tool);
    auto& game=room().game;
    game.foreground[tile]=0; game.damage.erase(tile);
    if(auto t=game.fixture_tiles.find(tile);t!=game.fixture_tiles.end()) {
        t->second.extra.clear(); t->second.flags&=uint16_t(~1u);
        if(!t->second.flags && !t->second.parent) game.fixture_tiles.erase(t);
    }
    clocks[travel::world()].erase(tile);
    room().dirty=true;
    publish(tile);
    side::each_player([&](ENetPeer* p,Session&) { side::effect(p,0x2c,s.x+10,s.y+15); });
    s.inventory.remove(tool,1);
    if(!s.inventory.add(mount,1)) side::give(peer,s,mount,1); // inventory was checked by the reference's caller (inferred)
    side::send_inventory(peer,s);
    log("[R] "+printable(side::real_name(s))+(tool==leash?" leashed ":" saddled ")+side::item_name(mount)+" in "+travel::world());
    equip(peer,s,mount);
    side::bubble(peer,s.id,tool==leash?"Let's go!!":"Giddy up!!");
    return true;
}
inline bool rename_return(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    const auto tx=field(f,"tilex"), ty=field(f,"tiley");
    if(!side::digits(tx,2) || !side::digits(ty,2)) return true;
    const int x=std::stoi(tx), y=std::stoi(ty);
    if(x>=100 || y>=60) return true;
    const auto tile=size_t(y*100+x);
    if(!room().game.can_edit(tile,int32_t(s.user_id()))) return true;
    auto w=current(tile,side::now_ms());
    if(!w || (w->flags&dead)) return true;
    bool changed=false;
    const auto error=rename(*w,field(f,"wormname"),side::random_range,changed);
    if(!error.empty()) { side::bubble(peer,s.id,error); return true; }
    if(changed) { store(tile,*w); publish(tile); }
    return true;
}

// Placing a Silkworm creates its extra with TileExtra::Init case 0x48 and
// sends the tile with it (the generic edit path refuses action 72 because it
// has no extra). Placement rules follow the generic ones.
inline bool place(ENetPeer* peer,Session& s,int x,int y) {
    const auto tile=size_t(y*100+x);
    auto& game=room().game;
    if(s.respawn_at || !within_reach(s,x,y) || !game.can_edit(tile,int32_t(s.user_id()))) return false;
    if(const auto problem=game.placement_problem(tile,worm,int32_t(s.user_id()));!problem.empty()) {
        say(peer,problem); send_bytes(peer,game.lock_update(tile)); return true;
    }
    if(!s.inventory.remove(worm,1)) return false;
    game.foreground[tile]=worm; game.damage.erase(tile);
    store(tile,make(side::random_range));
    clocks[travel::world()][tile]=side::now_ms();
    publish(tile);
    send_bytes(peer,wire::inventory_delta(worm,1,0));
    return true;
}
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {3316,"Silkworm"},{3628,"Silkworm Leash"},{3630,"Silkworm Saddle"},{782,"Antidote"},{126,"Devil Horns"},
    {128,"Golden Halo"},{614,"Rotten Egg"},{540,"Green Beer"},{4410,"Gruel"},
    {3318,"Silk Thread - Red"},{3320,"Silk Thread - Green"},{3322,"Silk Thread - Blue"},{3324,"Silk Thread - Black"},
    {3326,"Silk Thread - White"},{3328,"Silk Thread - Grey"},{3330,"Silk Thread - Yellow"},{3332,"Silk Thread - Purple"},
    {3334,"Silk Thread - Aqua"},{3632,"Leashed Silkworm - Red"},{3644,"Leashed Silkworm - Purple"},
    {3646,"Leashed Silkworm - Yellow"},{3648,"Leashed Silkworm - Aqua"},{3650,"Riding Silkworm - Red"},
    {3662,"Riding Silkworm - Purple"},{3664,"Riding Silkworm - Yellow"},{3666,"Riding Silkworm - Aqua"},
};
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(item>65535 || x<0 || y<0 || x>=100 || y>=60) return false;
    const auto tile=size_t(y*100+x);
    if(item==worm && !room().game.foreground[tile]) return place(peer,s,x,y);
    if(room().game.foreground[tile]!=worm || !load(tile)) return false;
    const auto id=uint16_t(item);
    if(id==18) return punch_tile(peer,s,x,y);
    if(id==32) {
        // OnWrenchSilkworm sends nothing without edit access.
        if(room().game.can_edit(tile,int32_t(s.user_id())))
            if(auto w=current(tile,side::now_ms())) social::dialog(peer,wrench_dialog(*w,x,y,[](uint32_t t){ return playmod_manager::time_left(t); }));
        return true;
    }
    if(!s.inventory.quantity(id)) return false;
    if(id==leash || id==saddle) {
        if(!room().game.can_edit(tile,int32_t(s.user_id()))) return false;
        auto w=current(tile,side::now_ms());
        if(w && silk_color(w->colour)) social::dialog(peer,leash_dialog(*w,id,x,y,side::item_name));
        return true;
    }
    return feed_tile(peer,s,id,x,y);
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    if(which=="silkworm") return rename_return(peer,s,f);
    if(which=="leashsaddle") return leash_return(peer,s,f);
    return false;
}
inline bool command(ENetPeer*,Session&,const std::string&) { return false; }
inline bool use_door(ENetPeer*,Session&,unsigned) { return false; }
inline std::string wrench_extra(const Session&,const Session&) { return ""; }
inline void on_enter(ENetPeer*,Session&) {}
inline void on_leave(ENetPeer*,Session&) {}
inline void on_death(Session&) {}
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}
// Every 250 ms in each loaded world: create the extra for newly placed worms
// (TileExtra::Init; the placement itself goes through the generic edit
// path, so the extra follows within one scan, a stand-in for sending it with
// the placement), drop stale kind-31 extras whose worm is gone, and step
// every worm so its stored bytes (sent with the map and tile updates) stay
// current. Updates are not broadcast here; clients project from the bytes.
inline void tick(uint64_t now) {
    if(now<next_scan) return;
    next_scan=now+250;
    for(auto& [name,other]:worlds.rooms) {
        if(other.parity) continue;
        side::in_room(name,[&] {
            auto& game=room().game;
            for(size_t tile=0;tile<game.foreground.size();++tile) {
                if(game.foreground[tile]!=worm) continue;
                auto found=game.fixture_tiles.find(tile);
                if(found==game.fixture_tiles.end() || found->second.extra.empty()) {
                    store(tile,make(side::random_range));
                    clocks[name][tile]=now;
                    publish(tile);
                    continue;
                }
                if(found->second.extra[0]==kind) current(tile,now);
            }
            for(auto& [tile,t]:game.fixture_tiles)
                if(!t.extra.empty() && t.extra[0]==kind && game.foreground[tile]!=worm) { t.extra.clear(); t.flags&=uint16_t(~1u); clocks[name].erase(tile); }
        });
    }
}

inline void self_test() {
    auto check=[](bool ok,const char* what) { if(!ok) test_failed(std::string("silkworm self-test: ")+what); };
    int pick=0;
    auto fixed=[&](int a,int b) { (void)b; return a+pick; };
    auto w=make(fixed);
    check(w.name=="DeathDeath" && w.food==21600 && w.water==21600 && (w.colour&0xff)==0xff,"Init defaults");
    // Layout: kind, flags, name, then 29 bytes (client modern_extra.rs case 31).
    auto bytes=serialize(w);
    check(bytes.size()==1+1+2+10+29 && bytes[0]==31,"5.63 kind-31 layout");
    auto back=parse(bytes);
    check(back && back->name==w.name && back->food==w.food && back->colour==w.colour,"round trip");
    // Growth: healthy worms age; silk only after the first day, capped at a day.
    Worm g; g.food=g.water=200000;
    advance(g,100000);
    check(g.age==100000 && g.silk==100000-day && g.food==100000 && !g.sick,"first day produces nothing");
    advance(g,90000);
    check(g.silk==day,"silk capped at one day");
    // Starvation: the shortfall becomes sickness; over a day of it kills.
    Worm st; st.food=100; st.water=50; st.age=2*day;
    advance(st,150);
    check(st.sick==100 && st.food==0 && st.water==0 && st.silk==50,"starving worm falls ill after the healthy part");
    advance(st,day);
    check(st.flags&dead,"sickness over a day kills");
    const auto age=st.age; advance(st,10);
    check(st.age==age,"dead worms stop ageing");
    Worm old; old.food=old.water=cap; old.age=life;
    advance(old,1);
    check(old.flags&dead,"old age at 20 days");
    Worm anim; anim.food=anim.water=1000; anim.timer=2; anim.anim=1;
    advance(anim,1);
    check(anim.timer==1 && anim.anim==1,"animation timer counts down");
    advance(anim,1);
    check(anim.timer==0 && anim.anim==0,"eating animation ends");
    // Feeding.
    auto never=[](int) { return 0; };
    Worm f; f.name="Bob"; f.food=f.water=1000;
    auto r=feed(f,196,"Blueberry",never);
    check(r.consumed && r.xp && f.food==1000+day && r.bubble=="`2Bob devours the Blueberry!``" && f.anim==1 && f.timer==2,"food");
    r=feed(f,822,"Water Bucket",never);
    check(r.consumed && f.water==1000+day && r.bubble=="`2Bob drinks down the Water Bucket!``","water");
    r=feed(f,868,"Milk",never);
    check(r.consumed && f.water==1000+day+half_day && f.food==1000+day+half_day && r.bubble.find("slurps up the Milk")!=std::string::npos,"food and drink");
    f.food=cap; r=feed(f,196,"Blueberry",never);
    check(!r.consumed && r.bubble=="`4Bob is too stuffed to eat!``","stuffed");
    f.water=cap; r=feed(f,822,"Water Bucket",never);
    check(!r.consumed && r.bubble=="`4Bob is too bloated to drink anything!``","bloated");
    Worm sick; sick.name="Sid"; sick.food=sick.water=1000;
    r=feed(sick,614,"Rotten Egg",never);
    check(r.consumed && sick.sick==1 && r.bubble=="`5Sid got violently ill!``","sickening food");
    r=feed(sick,196,"Blueberry",never);
    check(!r.consumed && r.bubble=="`4Sid is too sick to eat or drink!``","sick worms refuse");
    sick.food=10;
    r=feed(sick,782,"Antidote",never);
    check(r.consumed && !sick.sick && sick.food==300 && r.bubble=="`2Sid got better!``","antidote cures");
    r=feed(sick,782,"Antidote",never);
    check(!r.consumed && r.bubble=="Sid is already healthy!","antidote on a healthy worm");
    auto one=[](int) { return 1; };
    Worm unlucky; unlucky.name="U"; unlucky.food=unlucky.water=1000;
    feed(unlucky,196,"Blueberry",one);
    check(unlucky.sick==1,"1% food sickness");
    Worm drink; drink.food=drink.water=1000; feed(drink,822,"Water Bucket",one);
    check(!drink.sick,"drinks never sicken by chance");
    Worm s1; s1.food=s1.water=1000; feed(s1,1056,"Songpyeon",never);
    check(s1.flags&super_now,"super food before the harvest");
    Worm s2; s2.food=s2.water=1000; s2.silk=day; feed(s2,1488,"Experience Potion",never);
    check((s2.flags&super_next) && !(s2.flags&super_now),"super food after silk is ready");
    Worm marks; marks.name="M"; marks.food=marks.water=1000;
    check(feed(marks,126,"Devil Horns",never).bubble=="M is a devilish worm." && (marks.flags&devilish),"devilish");
    check(feed(marks,128,"Golden Halo",never).consumed && (marks.flags&angelic),"angelic");
    Worm gone; gone.name="X"; gone.flags=dead;
    check(feed(gone,196,"Blueberry",never).bubble=="X has gone to a better place.","dead worm");
    check(is_worm_food(4666,-1) && is_worm_food(9999,3) && is_worm_food(9999,10) && !is_worm_food(9999,2),"IsWormFood");
    check(is_water(1634) && is_food(3228) && is_water(3228) && !is_food(822) && !is_food(782),"item classes");
    // Colours.
    std::vector<uint32_t> seeds(200,0);
    seeds[197]=0xcd6427ffu; // Blueberry Seed
    const uint32_t grey=0x808080ffu;
    const auto c=eat_colors(grey,196,seeds);
    check((c>>8&0xff)==0x80-25 && (c>>16&0xff)==0x80-25 && (c>>24)==0x80+25 && (eat_colors(0x6c6c6cffu,196,seeds)>>16&0xff)==0x64,"EatColors steps 25 toward the seed colour");
    check(eat_colors(grey,gruel,seeds)==grey,"gruel is colourless");
    check(silk_color(0x0000ffffu)==3318 && silk_color(0xffffffffu)==3326 && silk_color(0xffff00ffu)==3334 && silk_color(0x000000ffu)==3324
          && silk_color(0x808080ffu)==3328 && silk_color(0x00ffffffu)==3330,"nearest thread colour");
    check(mount_for(3318,leash)==3632 && mount_for(3332,leash)==3644 && mount_for(3330,saddle)==3664 && mount_for(3334,saddle)==3666,"mounts");
    // Harvest.
    Worm h; h.name="Bob"; h.colour=0x0000ffffu; h.silk=day; h.flags=super_now|devilish;
    auto names=[](uint16_t id) { return id==3318?std::string("Silk Thread - Red"):std::string("?"); };
    auto hv=punch(h,names,[](int,int){ return 3; });
    check(hv.item==3318 && hv.amount==10 && hv.bubble=="Bob produced 10 Silk Thread - Red!``" && h.silk==0 && !(h.flags&(super_now|devilish)),"supercharged harvest");
    h.silk=day; h.flags=super_next;
    hv=punch(h,names,[](int,int){ return 3; });
    check(hv.amount==3 && (h.flags&super_now) && !(h.flags&super_next),"next-harvest charge moves forward");
    h.silk=day-1;
    check(!punch(h,names,[](int,int){ return 3; }).item,"not ready");
    // Dialogs.
    Worm d; d.name="Bob"; d.food=d.water=100000; d.age=elderly+1; d.silk=day;
    const auto text=wrench_dialog(d,3,4,[](uint32_t){ return std::string("T"); });
    check(text.find("add_label_with_icon|big|`wBob the Silkworm``|left|3316|")!=std::string::npos
          && text.find("add_textbox|Status: `wElderly`` and `wHealthy.|left|")!=std::string::npos
          && text.find("- ready to produce silk.")!=std::string::npos && text.find("end_dialog|silkworm|Close|Update|")!=std::string::npos,"wrench dialog");
    d.flags=dead;
    check(wrench_dialog(d,3,4,[](uint32_t){ return std::string("T"); }).find("Died at age: T")!=std::string::npos,"dead dialog");
    Worm n; n.name="Bob"; bool changed=false;
    check(rename(n,"`2Al",fixed,changed).empty() && changed && n.name=="Al","rename strips colours");
    check(rename(n,"ABCDEFGHIJKLMNOPQRSTU",fixed,changed)=="That's not a good name for a silkworm!" && !changed,"rename length");
    check(rename(n,"",fixed,changed).empty() && n.name=="DeathDeath","empty name gets a random one");
    const auto leash_text=leash_dialog(h,leash,1,2,[](uint16_t){ return std::string("N"); });
    check(leash_text.find("take your Silkworm for a walk")!=std::string::npos && leash_text.find("end_dialog|leashsaddle|No Way|Absolutely I Do|")!=std::string::npos,"leash dialog");
}
} // namespace silkworm
