// SPDX-License-Identifier: MIT
#pragma once
// Seasonal ("legacy") holidays of the historical server: SetHoliday @0073bbd0,
// Holiday_Greeting @0073bf30, HolidayLoggedIn @005f87f0, HolidayUpdateWorld
// @005fb120, HolidayTreeHarvested @005ef970 and the play of each week.
// Growganoth is in growganoth.hpp, the Pineapple Festival in
// pineapple_festival.hpp, the Growch in growch.hpp.
namespace seasonal {
using V=wire::Variant;
enum Holiday { none, valentines, stpatricks, easter, apology, cinco, summer, harvest_fest, halloween, winterfest, anniversary, appreciation, pineapple };
// SetHolidayFromString @0073bbd0 with the values of the historical config file
// (holiday effect rate, percent chance, rare item value).
struct Def { const char* name; int rate; float percent, rare; const char* greeting; };
inline const Def defs[]={
    {"none",60,5,.1f,""},
    {"valentines",60,5,.1f,"`4Happy Valentine's Week!``"},
    {"stpatricks",60,5,.1f,"`2Happy St. Patrick's Day!`` Get `425%`` more Gems for your money! And go kiss the `2Blarney Stone`` in the worlds BLARNEY1 - BLARNEY8!"},
    {"easter",600,5,.1f,"`3It's Easter Week!`` Find Magic Eggs hidden in every world, then plant or splice them to make magical springtime items!``"},
    {"apology",60,5,.1f,"`3It's Apology Day!`` Everybody who plays is `2Lucky`` (more gems and seeds from smashing blocks), and you get `425%`` more Gems when you buy gems!``"},
    {"cinco",60,5,.1f,"`3It's Approximately `2Cinco `wDe `4Mayo!`` Party with your friends and smash Pi\xf1" "atas for prizes!``"},
    {"summer",300,1,7,"`3Party down, it's `4Summerfest!`` Collect Fireworks and celebrate!``"},
    {"harvest",60,1,.1f,"`6It's time for the `4Harvest Festival!`` Harvest trees to find goodies that you can mix in a Laboratory or E-Z Cook Oven to make better goodies!``"},
    // The end of this line was not read; "!``" follows the other lines [I].
    {"halloween",20,10,.1f,"`6It's `4Halloween!`` Visit the world `4GROWGANOTH`` to sacrifice your items to Almighty Growganoth!``"},
    {"christmas",100,300,250000,"`6It's `wWinterFest!`` Visit the world `2GROWCH`` to meet the evil Growch, and warm his icy heart!``"},
    {"anniversary",60,.5f,.1f,"`2Growtopia is a year older!`` Get `425%`` more Gems for your money this week, and enjoy special party events!``"},
    {"appreciation",60,5,.1f,"`6It's Player Appreciation Week!`` Seven days of new features and new items suggested by players each day!\n"},
    {"pineapple",5000,200,1,"`9SUPER PINEAPPLE PARTY FUN TIME!  EAT PINEAPPLES!!!!!``"},
};
constexpr int count=int(std::size(defs));
inline int effect_rate=60;
inline float percent=5, rare=.1f;
inline bool is(int id) { return holidays::legacy==id; }

// Old extra stats kept in PlayerProgress::stats (saved from player file version 8).
// Numbers from 1000 are this server's own.
enum Stat : uint16_t { blarney=0x6a, pineapples_today=0x75, pineapples_now=0x76, rarity_given=0x8b, valhowla_bits=0x8c,
                       maintenance_day=1000, first_day=1001, play_seconds=1002, anniversary_gift=1003, played_today=1004 };
inline uint32_t stat(const Session& s,uint16_t id) { const auto f=s.progress.stats.find(id); return f==s.progress.stats.end()?0:f->second; }
inline void set_stat(Session& s,uint16_t id,uint32_t value) { if(value) s.progress.stats[id]=value; else s.progress.stats.erase(id); }

inline void credit(Session& s,uint8_t id,int64_t n,bool max) {
    achievements::announce(playmod_manager::peer_of(s),s,achievements::credit(s.progress,id,n,max));
}
inline void event(Session& s,const std::array<uint8_t,3>& ids,int64_t n) { for(auto id:ids) credit(s,id,n,false); } // AchievementEvent 11, 12, 13
inline float px(size_t tile) { return float(tile%100*32+16); }
inline float py(size_t tile) { return float(tile/100*32+16); }
inline void fx(uint8_t type,float x,float y,float a=0,int delay=0) { consumable_items::all(consumable_effects::effect_packet(type,x,y,a,0,delay)); }
inline std::string item(uint16_t id) { return "`2"+side::item_name(id)+"``"; }
inline const char* article(const std::string& name) { return !name.empty() && std::strchr("AEIOUaeiou",name[0])?"an ":"a "; }
inline void mod_of(Session& s,uint16_t source,uint16_t mod) {
    playmod_manager::apply(playmod_manager::peer_of(s),s,playmod_manager::add(s,source,mod,0,side::now_ms()));
}
struct Choice { uint16_t item; int weight; };
template<size_t N> inline uint16_t pick(const Choice (&rows)[N]) {
    int total=0;
    for(const auto& r:rows) total+=r.weight;
    int roll=side::random(total);
    for(const auto& r:rows) { if(roll<r.weight) return r.item; roll-=r.weight; }
    return rows[N-1].item;
}
inline Session* actor() { return const_cast<Session*>(item_effects::actor); }
// Work that must wait until the edit that caused it is finished.
inline std::vector<std::function<void(ENetPeer*,Session&)>> deferred;

// ---- selection ----
inline void apply(int id) {
    holidays::legacy=id;
    const auto& d=defs[id];
    effect_rate=d.rate; percent=d.percent; rare=d.rare;
    if(id==summer) { consumable_items::summer_chance=percent; consumable_items::rare_chance=rare; }
    if(id==winterfest) growch::batch_size=effect_rate;
}
// "0".."12" or an old config name; returns the list of holidays for anything else.
inline std::string select(const std::string& text) {
    const auto name=side::lower(text);
    for(int i=0;i<count;++i) if(name==defs[i].name || name==std::to_string(i)) { apply(i); return ""; }
    std::string out="Holidays:";
    for(int i=0;i<count;++i) out+=" "+std::to_string(i)+" "+defs[i].name+(i+1<count?",":"");
    return out;
}

// ---- Valentine's: Heartstone_Contents @005ebf10 ----
inline uint16_t heartstone_contents() {
    static const Choice rows[]={{0x186,1400},{0x184,800},{0x182,1000},{0x95c,1000},{0x180,1200},{0x956,500},{0x16c,400},{0x16e,300},
        {0x5be,200},{0x16a,100},{0xd4e,800},{0xd4c,800},{0xd46,300},{0xd48,400},{0xd50,800},{0x1130,800},{0x1140,300},{0x1142,1000},{0x1146,1000},{0x1148,300}};
    const auto got=pick(rows);
    if(got!=0x16a) return got;
    const int r=side::random(100);
    return r<70?0x16a:r<80?0x950:r<85?0xd44:r<95?0x954:r<99?0x113c:0x5b2;
}
// ---- Cinco: Cinco_GivePersonalLoot @005ede80 ----
inline void hat_loot(Session& s) {
    static const Choice rows[]={{0x622,10},{0x630,100},{0x2ca,500},{0x2d0,1000},{0x62c,10},{0x624,3500},{0x2c8,1500},{0xa50,100},{0xa4e,100},{0xe0a,10},{0x1238,2}};
    auto* peer=playmod_manager::peer_of(s);
    if(!peer || s.clothing[0]!=1568) return;
    const auto prize=pick(rows);
    if(!s.inventory.add(prize,1)) { side::bubble(peer,s.id,"I have no room for a Lucky Pinata Hat prize!"); return; }
    side::bubble(peer,s.id,std::string("The Great Burro awards you a")+(prize==0x2ca || prize==0x2cc?"n":"")+" "+item(prize)+", draining the luck out of your hat!");
    s.inventory.remove(1568,1); s.clothing[0]=0;
    if(s.inventory.add(2594,1)) legendary::wear(peer,s,2594);
    side::send_inventory(peer,s);
}
// Smash_Pinata @005ee590: everybody within 320 px of the pinata.
inline void pinata(size_t tile) {
    side::each_player([&](ENetPeer*,Session& s) {
        if(std::hypot(s.x+10-px(tile),s.y+15-py(tile))>=320) return;
        credit(s,63,1,false);
        hat_loot(s);
    });
}

// ---- Easter ----
constexpr uint16_t bunny_egg=610, magic_egg=611, basket=2558, full_basket=2560;
constexpr uint8_t egg_extra=15; // u32 number of Magic Eggs (client world.rs egg_size)
inline uint32_t egg_size(size_t tile) {
    const auto& tiles=consumable_items::game().fixture_tiles;
    const auto f=tiles.find(tile);
    return f==tiles.end() || f->second.extra.size()!=5 || f->second.extra[0]!=egg_extra?0:wire::at32(f->second.extra.data()+1);
}
inline void set_egg(size_t tile,uint32_t size) {
    auto& t=consumable_items::game().fixture_tiles[tile];
    t.extra={egg_extra,uint8_t(size),uint8_t(size>>8),uint8_t(size>>16),uint8_t(size>>24)};
    t.flags=uint16_t((t.flags&~0xe000)|1);
}
// OnTryingToUseASeedOnSomething @005a5400: a Magic Egg starts or grows a Bunny Egg.
inline bool use_egg(ENetPeer* peer,Session& s,size_t tile,uint16_t seed) {
    auto& g=consumable_items::game();
    const auto fg=g.foreground[tile];
    if(fg==bunny_egg && seed!=magic_egg) { side::bubble(peer,s.id,"Only Magic Eggs can be added to a Bunny Egg!"); return true; }
    if(seed!=magic_egg || (fg && fg!=bunny_egg)) return false;
    if(!consumable_items::access(s,tile)) return false; // the ordinary edit reports the lock
    if(fg==bunny_egg) {
        const auto size=egg_size(tile);
        if(size>999) { side::bubble(peer,s.id,"That egg can't get any bigger!"); return true; }
        if(!s.inventory.remove(magic_egg,1)) return true;
        set_egg(tile,size+1);
    } else {
        const auto below=tile/100<59?g.foreground[tile+100]:uint16_t(0);
        if(below>=g.item_collision.size() || !g.item_collision[below]) return false; // the ordinary edit refuses: needs ground
        if(!s.inventory.remove(magic_egg,1)) return true;
        consumable_items::set_tile(tile,bunny_egg); set_egg(tile,0);
    }
    consumable_items::publish(tile);
    side::send_inventory(peer,s);
    fx(fg?0x42:0x43,px(tile),py(tile));
    return true;
}
// BreakBunnyEgg @005ecff0; random_range is RandomRange with an exclusive end.
inline uint16_t egg_prize(uint32_t size) {
    if(size<100) return 0;
    if(size<200) return uint16_t(0x1fe + 2*side::random_range(0,7));
    if(size<300) return 0x1210;
    if(size<400) return side::random(100)<5?0x26a:0x268;
    if(size<500) return 0x60c;
    if(size<600) { static const uint16_t rows[]={0x1f6,500,0x1f2,0x1fc}; return rows[side::random(4)]; }
    if(size<700) { static const uint16_t rows[]={0x20c,0x1f8,0x1fa}; return rows[side::random(3)]; } // equal odds [I]
    if(size<800) return uint16_t(0x612+2*side::random_range(0,7));
    if(size<900) return 0x9fe;
    if(size<1000) return 0x60e;
    return 0x610;
}
inline void break_egg(gameplay::World& g,gameplay::Result& r,int x,int y,uint32_t size) {
    r.packets.push_back(consumable_effects::effect_packet(0x43,float(x*32+16),float(y*32+16),0,0));
    if(const auto prize=egg_prize(size)) {
        g.spawn_scattered(r,x,y,prize,1);
        if(size>=1000) deferred.push_back([](ENetPeer*,Session& s) { credit(s,62,1,true); });
    } else if(const auto* s=actor()) {
        r.packets.push_back(consumable_effects::effect_packet(0x2a,s->x+10,s->y+15,0,0,300));
        deferred.push_back([](ENetPeer*,Session& who) { mod_of(who,874,40); });
    }
}
// EasterGetEggFromBasket @005ed410.
inline void basket_reward(ENetPeer* peer,Session& s) {
    const auto egg=uint16_t(side::random(1000)<2?0x9fa:0x9f0+2*side::random(5));
    const auto name=side::item_name(egg);
    side::give(peer,s,egg,1);
    consumable_items::all(consumable_items::throw_at_player(s.id,s.id,egg));
    std::string line=std::string("There was ")+article(name)+"`2"+name+"``";
    if(s.clothing[0]==3462 && side::random(100)<20) {
        const auto second=uint16_t(0x9f0+2*side::random(5));
        side::give(peer,s,second,1);
        line+=std::string(" and ")+article(side::item_name(second))+item(second);
    }
    side::bubble(peer,s.id,line+" in my Egg Hunting Basket!");
}
// GameWorld::RandomizeRadiationTile @0058a9c0: an air tile above solid or background-type blocks.
inline std::map<std::string,size_t> hidden_eggs;
inline size_t hide_egg() {
    const auto& g=consumable_items::game();
    for(int tries=0;tries<1000;++tries) {
        const auto tile=size_t(side::random_range(1,5400));
        const auto below=g.foreground[tile+100];
        const auto action=side::item_action(below);
        if(!g.foreground[tile] && below && (action==17 || action==14)) return tile;
    }
    return 0;
}
struct Still { float x=-1, y=-1; uint64_t since=0; bool beep=false; int charge=0; };
inline std::map<uint32_t,Still> still;
inline void swap_basket(ENetPeer* peer,Session& s,uint16_t from,uint16_t to) {
    const bool worn=s.clothing[5]==from;
    if(!s.inventory.remove(from,1)) return;
    if(worn) s.clothing[5]=0;
    if(s.inventory.add(to,1) && worn) legendary::wear(peer,s,to);
    side::send_inventory(peer,s);
}
// PlayMod::OnUpdateGeiger @007eb540 with the basket, once per second.
inline void hunt(ENetPeer* peer,Session& s,uint64_t now) {
    if(s.clothing[5]!=basket && s.clothing[5]!=full_basket) { still.erase(s.id); return; }
    auto& st=still[s.id];
    if(st.x!=s.x || st.y!=s.y) { st.x=s.x; st.y=s.y; st.since=now; }
    if(s.clothing[5]==full_basket) { // OnUpdateChargeGeiger @007eed40; its unit is taken as one second [I]
        st.charge+=holidays::active(8)?2:1;
        if(st.charge<=1799) return;
        st.charge=0; swap_basket(peer,s,full_basket,basket); basket_reward(peer,s);
        return;
    }
    st.charge=0;
    if(!is(easter)) return;
    st.beep=!st.beep;
    auto& tile=hidden_eggs[travel::world()];
    if(!tile) tile=hide_egg();
    if(!tile || !st.beep) return;
    const float distance=std::hypot(s.x+10-px(tile),s.y+15-py(tile));
    if(distance>960) return;
    if(distance<=48) {
        if(now-st.since<401) return;
        // EasterFindEasterEgg @005edb40
        send_bytes(peer,consumable_effects::effect_packet(0x72,s.x+10,s.y+15,3,0));
        mod_of(s,2206,88);
        tile=hide_egg();
        swap_basket(peer,s,basket,full_basket);
        credit(s,90,1,false);
        side::bubble(peer,s.id,"`2I found an Easter Egg!`` But now I lost it in my basket!");
        return;
    }
    send_bytes(peer,consumable_effects::effect_packet(0x72,s.x+10,s.y+15,distance>480?0.f:distance>240?1.f:2.f,0)); // beep strengths [I]
}

// ---- ground spawns of HolidayUpdateWorld @005fb120 ----
// Counts the players farther than 96 px from the main door, then the missing objects.
inline void spawn_missing(uint16_t what,bool random_number,int divide) {
    auto& g=consumable_items::game();
    const auto door=g.main_door();
    int wanted=0, have=0;
    side::each_player([&](ENetPeer*,Session& s) { wanted+=std::hypot(s.x+10-px(door),s.y+15-py(door))>96; });
    wanted/=divide;
    for(const auto& [uid,d]:g.drops) have+=d.item==what;
    int n=wanted-have;
    if(n<=0) return;
    if(random_number) n=side::random_range(1,n);
    gameplay::Result r;
    for(;n>0;--n) if(!holidays::spawn_on_ground(g,r,what,1)) break;
    for(const auto& p:r.packets) side::world_packet(p);
    room().dirty=true;
}

// ---- St Patrick ----
constexpr uint16_t blarney_stone=1508, pebble=1510, emerald_shard=2410, horseshoe=2400;
inline uint16_t blarney_bonus() { // StPatrick_BonusItem @005f10b0
    static const Choice rows[]={{0xb0,13},{0x5ea,13},{0x104,13},{0x234,13},{0x21c,13},{0x608,13},{0x60a,13},{0x11a8,10},{0x9a0,7},{0x11b0,3},{0x21e,2},{0x210,1}};
    return pick(rows);
}
inline uint16_t blarney_item() { // BlarneyItem @005f11f0
    static const Choice rows[]={{0xd64,300},{0x11ae,100},{0xd62,100},{0x5ea,100},{0x11b4,40},{0x964,20},{0x966,20},{0x970,20},{0x96e,10},{0x21c,10}};
    return pick(rows);
}
inline int blarney_number(const std::string& world) { const int set=world_balance::set_of(world); return set>=4 && set<=11?set-3:0; }
inline bool blarney_challenge() { return challenge::state.active && challenge::state.type==9; }
// TouchedBlarneyStone @005f1310.
inline void kiss(ENetPeer* peer,Session& s) {
    const int n=blarney_number(travel::world());
    if(!is(stpatricks) || !n) return;
    crafting::score(peer,s,9,n+9);
    adventure::reset_checkpoint(peer,s);
    const auto before=stat(s,blarney), bit=1u<<(n-1);
    if(!(before&bit)) {
        set_stat(s,blarney,before|bit);
        const auto prize=blarney_item();
        side::give(peer,s,pebble,1); side::give(peer,s,prize,1);
        side::bubble(peer,s.id,"You kissed the Blarney Stone and got a `2Blarney Pebble`` and "+item(prize)+"!");
        if(!before) {
            const auto bonus=blarney_bonus();
            side::give(peer,s,bonus,1);
            side::bubble(peer,s.id,"For your first Blarney of the day, you also got a "+item(bonus)+"!");
        }
        if((before|bit)==0xff) {
            side::give(peer,s,horseshoe,1);
            for(int i=0;i<3;++i) consumable_items::all(consumable_effects::effect_packet(uint8_t(0x25+side::random(4)),s.x+10,s.y+15,float(side::random_range(250,290)),float(side::random_range(120,200)),i*200));
            side::bubble(peer,s.id,"Cor blimey! You kissed all 8 Blarney Stones! Here, have a `2Lucky Horseshoe``!");
        }
    }
    if(blarney_challenge()) { // back to the start for another run
        const auto door=room().game.main_door();
        s.x=float(door%100*32); s.y=float(door/100*32); session_rules::reset_motion(s);
        call_target(peer,s.id,{V::str("OnSetPos"),V::vec2(s.x,s.y)});
    }
}
// [S] The BLARNEY maps were external files: a stone on top of a small climb stands in.
inline void blarney_stand_in(gameplay::World& g) {
    const int n=blarney_number(travel::world());
    if(!is(stpatricks) || !n || std::count(g.foreground.begin(),g.foreground.end(),blarney_stone)) return;
    const auto door=g.main_door();
    const int side_step=door%100<50?1:-1, x0=int(door%100)+side_step*8;
    int y=int(door/100)-1, x=x0;
    for(int i=0;i<n+2 && y>4;++i,y-=2,x+=side_step*3) for(int k=0;k<2;++k) g.foreground[size_t(y*100+x+k)]=102; // Wooden Platform
    g.foreground[size_t((y+1)*100+x-side_step*3)]=blarney_stone;
    room().dirty=true;
}
// MaybeSpawnEmeraldShard @005f1c70 (hourly). Its other branch, Paddy O'Malice, is a villain.
inline void shard() {
    if(side::random(4)==0) return;
    auto& g=consumable_items::game();
    std::vector<uint32_t> old;
    for(const auto& [uid,d]:g.drops) if(d.item==emerald_shard) old.push_back(uid);
    for(auto uid:old) { g.drops.erase(uid); side::world_packet(side::object_removal(uid)); }
    gameplay::Result r;
    if(!holidays::spawn_on_ground(g,r,emerald_shard,1)) return;
    for(const auto& p:r.packets) side::world_packet(p);
    side::world_say("An `2Emerald Shard`` has appeared!");
    room().dirty=true;
}

// ---- trees: OnPunchedTreeWithFruit @005a83b0 and HolidayTreeHarvested @005ef970 ----
inline bool fuel_pack(uint16_t id) { return id==0x7a8 || id==0x6d2 || id==0xac6; } // IsFuelPack @00775730
inline void show_clothes(Session& s) { side::each_player([&](ENetPeer* p,Session&) { social::appearance(p,s); }); }
inline void harvested(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t seed,unsigned& fruit) {
    const auto* s=actor();
    const int rarity=int(g.rarity_of(seed));
    const float cx=float(x*32+16), cy=float(y*32+16);
    const auto drop=[&](uint16_t id,unsigned n=1) { g.spawn_scattered(r,x,y,id,n); };
    const auto effect=[&](uint8_t type,float ex,float ey,float a=0) { r.packets.push_back(consumable_effects::effect_packet(type,ex,ey,a,0)); };
    if(is(harvest_fest) && side::random(100000)<10) drop(5124); // Dryad
    if(s && rarity<100 && s->clothing[5]==1068) { // Hand Scythe
        if(side::random(100)<70) deferred.push_back([](ENetPeer* peer,Session& who) {
            who.clothing[5]=0; who.inventory.remove(1068,1); side::send_inventory(peer,who);
            side::bubble(peer,who.id,"Your Hand Scythe broke!");
            playmod_manager::play(who,"audio/punch_glass.wav");
            show_clothes(who);
        });
        if(is(harvest_fest)) {
            const int roll=side::random(100);
            uint16_t got; const char* line; unsigned n=1;
            if(roll<43) { got=0xc0e; line="`2These leaves would make a lovely crown.``"; }
            else if(roll<73) { got=0x13e2; line="`2It makes for a very tasty small salad!``"; }
            else if(roll<79) { got=0x144e; n=2; line="`2It takes FOREVER to pick out the right grains of sand!``"; }
            else if(roll<88) { got=0xc02; line="`2What's this huge leaf!?``"; }
            else if(roll<90) { got=0x1450; line="`2Are you feeling comfy ?``"; }
            else { got=0xc10; line="`2How was there a gong in this tree!?``"; }
            drop(got,n); r.bubbles.push_back(line);
        } else fruit*=2;
        effect(0x2c,cx,cy);
    } else if(s && rarity<100 && (s->clothing[3]==0x726 || s->clothing[3]==0x7ae) && fuel_pack(s->clothing[6]) && side::random(100)<10) {
        const auto pack=s->clothing[6];
        if(is(harvest_fest)) {
            const int roll=side::random(100);
            if(const uint16_t got=roll<10?0xc04:roll<50?0x13f4:roll<60?0x13fc:0) drop(got);
        }
        effect(s->clothing[3]==0x7ae?0x6a:0x31,s->x+10,s->y+15);
        if(pack==0x7a8) drop(side::random(10)<2?0x7b8:0x7ac);
        else if(pack==0xac6) { static const uint16_t rows[]={0xaae,0xaac,0xabc,0xaba,0xabe}; drop(rows[side::random(5)]); }
        else fruit*=2;
        deferred.push_back([pack](ENetPeer* peer,Session& who) {
            who.inventory.remove(pack,1);
            if(!who.inventory.quantity(pack)) { who.clothing[6]=0; show_clothes(who); }
            side::send_inventory(peer,who);
        });
    }
    if(rarity==999) return;
    if(is(harvest_fest)) { // HarvestHarvestedTree @005ef670; its other branch is a ghost
        if(!s || side::random(150)>=rarity) return;
        if(g.random_float(0,100)<percent) {
            drop(1828);
            deferred.push_back([](ENetPeer*,Session& who) { credit(who,45,1,false); });
        } else {
            static const uint16_t rows[]={1058,1094,1096,1098};
            if(g.random_float(0,100)<5*percent) return;
            drop(rows[side::random(4)]);
        }
        effect(0x32,cx,cy,g.random_float(0,360)); r.sounds.push_back("audio/pop.wav");
    } else if(is(anniversary) && g.random_float(0,100)<std::min(float(rarity)*percent,10.f)) { drop(1406); r.sounds.push_back("audio/pop.wav"); }
}

// ---- smashed blocks: SpawnObjectFromDestroyedTile @0059d7e0; true = nothing else drops ----
inline bool broke(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t block,const wire::Bytes& extra) {
    if(block==bunny_egg) { break_egg(g,r,x,y,extra.size()==5 && extra[0]==egg_extra?wire::at32(extra.data()+1):0); return true; }
    if(block==392 || block==3402) {
        g.spawn_scattered(r,x,y,heartstone_contents(),1);
        deferred.push_back([](ENetPeer*,Session& s) { credit(s,57,1,true); });
        return true;
    }
    if(block==718) deferred.push_back([tile=size_t(y*100+x)](ENetPeer*,Session&) { pinata(tile); });
    return false;
}

// ---- providers: OnPunchedProviderWithFruit @0059c9b0; true = the yield was handed out here ----
inline bool provider(gameplay::World&,gameplay::Result& r,int x,int y,uint16_t block,uint16_t& yield,unsigned& amount) {
    const auto* s=actor();
    unsigned counted=amount;
    bool done=false;
    if(block==928) { // Science Station: percent table 40, 25, 7, 13, 0, 16
        static const int table[]={40,25,7,13,0,16};
        int roll=side::random(101), i=0;
        while(i<5 && roll>=table[i]) roll-=table[i++];
        yield=uint16_t(i==4?0x392:0x392+2*i);
    } else if(block==1636) { // Awkward Friendly Unicorn
        static const Choice rows[]={{0x134,1000},{0x132,1000},{0x168,1000},{0x2d8,1000},{0xb96,1000},{0x66e,400},{0x66c,200},{0x66a,200},{0x666,10},{0x668,10},{0xa16,10},{0xc7e,5},{0xdc4,100}};
        yield=pick(rows); amount=counted=1;
        if(yield==0xa16) deferred.push_back([](ENetPeer* peer,Session& who) { quests::epic(peer,who,20); });
    } else if(yield==0xb62) {
        static const Choice rows[]={{0xb62,500},{0xbc4,400},{0xbc6,300},{0xbc8,200},{0xbca,100}};
        yield=pick(rows);
    } else if(yield==0xf32 && s && s->clothing[5]==0xf4a) { amount*=2; counted=amount; r.sounds.push_back("audio/ch_slash.wav"); }
    else if(block==1008) { // ATM Machine: the gems go to the player
        if(side::random(100)==0) {
            amount=100;
            r.packets.push_back(consumable_effects::effect_packet(0x1d,float(x*32+16),float(y*32+16),0,0));
            r.sounds.push_back("audio/cash_register.wav");
        }
        counted=1;
        if(s) { r.gems+=amount; done=true; }
    }
    deferred.push_back([counted](ENetPeer*,Session& who) { event(who,{38,39,40},counted); });
    return done;
}

// ---- Winterfest Calendar: GetAdventCalanderDrop @00587b80, GetAdventItemCount @00588260 ----
constexpr uint16_t calendar=5318, used_calendar=5320;
inline uint16_t advent_drop(int p) {
    static const Choice a[]={{0x41a,1000},{0xeca,1000},{0xe00,1000},{0xe4,1000},{0x78,800},{0xaee,300},{0xa90,300},{0x153a,75},{0x1538,75},{0x1536,75},{0x1534,75},{0x3ae,100},{0x107,70},{0x138a,13},{0x1390,13},{0x138e,13},{0x138c,13}};
    static const Choice b[]={{0x550,1200},{0xa04,1200},{0x568,1200},{0x153a,250},{0x1538,250},{0x1536,250},{0x1534,250},{0x1546,1000},{0xaee,1000},{0x79,800},{0x94e,150},{0x574,150},{0x3d0,80},{0xe5c,50},{0x107,50}};
    static const Choice c[]={{0x41a,3000},{0x7e,3000},{0x6f2,3000},{0x1546,1000},{0x153a,250},{0x1538,250},{0x1536,250},{0x1534,250},{0xa90,1000},{0x106,150},{0x3d0,150},{0xe5c,120},{0xeea,80},{0x664,80}};
    static const Choice d[]={{0x550,1500},{0x80,1500},{0x558,1000},{0x78,1000},{0x3ce,1500},{0x372,800},{0x153a,150},{0x1538,150},{0x1536,150},{0x1534,150},{0x94e,100},{0x106,80},{0xeea,50},{0xde8,20}};
    static const Choice e[]={{0x153a,250},{0x1538,250},{0x1536,250},{0x1534,250},{0x574,4000},{0x107,4000},{0x664,400},{0x3ca,120},{0xde8,120},{0xbb0,120}};
    static const Choice f[]={{0x324,1250},{0x328,1250},{0x326,1250},{0x322,1250},{0x664,5000},{0x138a,500},{0x1390,500},{0x138e,500},{0x138c,500},{0x6de,800},{0x32c,500},{0x139a,500},{0x1530,500}};
    switch(p) {
        case 0: case 4: case 8: case 12: case 17: case 21: return pick(a);
        case 1: case 5: case 9: case 13: case 18: case 22: return pick(b);
        case 2: case 6: case 10: case 15: case 19: case 23: return pick(c);
        case 14: return pick(e);
        case 24: return pick(f);
        default: return pick(d);
    }
}
inline unsigned advent_count(uint16_t id) { return id==0xe00 || id==0xeca || id==0xe4 || id==0xa04?5:id==0x6f2?2:1; }
// The day last opened is the growth value of the provider extra (type 9).
inline bool open_calendar(ENetPeer* peer,Session& s,size_t tile,const std::tm& date) {
    auto& g=consumable_items::game();
    const int today=date.tm_mon==11?std::min(date.tm_mday,25):0; // the old code also required the year 2017
    int last=0;
    if(const auto t=g.fixture_tiles.find(tile); t!=g.fixture_tiles.end() && t->second.extra.size()==5 && t->second.extra[0]==9)
        last=int(wire::at32(t->second.extra.data()+1));
    if(last>=today) return false;
    gameplay::Result r;
    for(;last<today;++last) {
        const auto got=advent_drop(last);
        g.spawn_scattered(r,int(tile%100),int(tile/100),got,advent_count(got));
        event(s,{38,39,40},1);
        life_goals::earn(peer,s,7,1);
    }
    if(today==25) consumable_items::set_tile(tile,used_calendar);
    else { auto& t=g.fixture_tiles[tile]; t.extra={9,uint8_t(last),0,0,0}; t.flags|=1; }
    for(const auto& p:r.packets) side::world_packet(p);
    consumable_items::publish(tile);
    return true;
}

// ---- tiles ----
// Blocks whose action the ordinary placement code refuses.
inline bool place(ENetPeer* peer,Session& s,uint16_t id,size_t tile,const wire::Bytes& extra) {
    auto& g=consumable_items::game();
    if(g.foreground[tile] || !s.inventory.quantity(id) || !consumable_items::access(s,tile)) return false;
    if(const auto why=g.placement_problem(tile,id,int32_t(s.user_id())); !why.empty()) { side::bubble(peer,s.id,why); return true; }
    s.inventory.remove(id,1);
    consumable_items::set_tile(tile,id);
    if(!extra.empty()) { auto& t=g.fixture_tiles[tile]; t.extra=extra; t.flags|=1; }
    consumable_items::publish(tile); side::send_inventory(peer,s);
    return true;
}
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t held,int x,int y) {
    if(x<0 || y<0 || x>=100 || y>=60 || s.respawn_at || !within_reach(s,x,y)) return false;
    const auto tile=size_t(y*100+x);
    const auto fg=room().game.foreground[tile];
    if(held==calendar) return place(peer,s,calendar,tile,{9,0,0,0,0});
    if(held==blarney_stone) return place(peer,s,blarney_stone,tile,{});
    if(held==18 && fg==calendar && consumable_items::access(s,tile)) return open_calendar(peer,s,tile,holidays::local_date());
    if(held<=65535 && side::item_action(uint16_t(held))==19 && s.inventory.quantity(uint16_t(held))) return use_egg(peer,s,tile,uint16_t(held));
    return false;
}
inline bool activate(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    if(!social::near_tile(s,x,y) || room().game.foreground[size_t(y*100+x)]!=blarney_stone) return false;
    kiss(peer,s);
    return true;
}

// ---- players ----
inline std::set<uint32_t> greeted;
inline void greet(ENetPeer* peer,Session& s) { // HolidayLoggedIn @005f87f0
    if(!holidays::legacy || !greeted.insert(s.id).second) return;
    say(peer,defs[holidays::legacy].greeting);
    if(is(winterfest)) say(peer,"`2"+growch::entry_message()+"``");
    if(is(anniversary)) credit(s,54,1,true);
}
// Pickup rewards (decompile line 126958): Magic Eggs and Comet Dust.
inline void picked(ENetPeer* peer,Session& s,uint16_t what) {
    if(what==magic_egg) {
        if(hidden_eggs.count(travel::world()) || is(easter)) crafting::score(peer,s,10,1); // the old code tests a flag of server-spawned eggs [S]
        credit(s,61,s.inventory.quantity(magic_egg),true);
    }
    if(what==2034 || what==2036) credit(s,77,1,true);
}

// ---- per world, HolidayUpdateWorld @005fb120 ----
struct Timer { uint64_t spawn=0, hourly=0; };
inline std::map<std::string,Timer> timers;
inline uint64_t next_second=0;
inline uint64_t interval() { return std::max<uint64_t>(1,uint64_t(is(winterfest)?percent:float(effect_rate)))*1000; }
inline void tick(uint64_t now) {
    if(now<next_second) return;
    next_second=now+1000;
    for(auto it=timers.begin();it!=timers.end();) it=worlds.rooms.count(it->first)?std::next(it):timers.erase(it);
    std::vector<std::string> names;
    for(const auto& [name,r]:worlds.rooms) if(!r.players.empty()) names.push_back(name);
    for(const auto& name:names) side::in_room(name,[&] {
        side::each_player([&](ENetPeer* peer,Session& s) { hunt(peer,s,now); });
        if(!holidays::legacy || moderation::world_bit(name,"noevents")) return;
        auto& t=timers[name];
        if(!t.spawn) t={now+interval(),now+3600000};
        if(is(stpatricks) && now>=t.hourly) { t.hourly=now+3600000; shard(); }
        if(now<t.spawn) return;
        t.spawn=now+interval();
        if(is(easter)) spawn_missing(magic_egg,false,1);       // SpawnEasterEggs @005eced0
        else if(is(summer)) spawn_missing(834,true,1);         // SpawnFireworks @005eee40
        else if(is(winterfest)) spawn_missing(1360,false,2);   // SpawnWinterGifts @005f0750
    });
}
inline const late::Register names({{392,"Heartstone"},{3402,"Golden Booty Chest"},{610,"Bunny Egg"},{611,"Magic Egg"},{2558,"Egg-Hunting Basket"},
    {2560,"Full Egg-Hunting Basket"},{3462,"Brainflower"},{1508,"Blarney Stone"},{1510,"Blarney Pebble"},{2400,"Lucky Horseshoe"},{2410,"Emerald Shard"},
    {1568,"Lucky Pinata Hat"},{2594,"Unlucky Pinata Hat"},{718,"Ultra Pinata"},{1828,"Balance Mooncake"},{1058,"Harmony Mooncake"},{1094,"Peace Mooncake"},
    {1096,"Longevity Mooncake"},{1098,"Prosperity Mooncake"},{1406,"Skyrocket"},{5124,"Dryad"},{1068,"Hand Scythe"},{5318,"Winterfest Calendar - 2017"},
    {5320,"Used Winterfest Calendar - 2017"},{834,"Fireworks"},{1360,"Winter Gift"},{928,"Science Station"},{1008,"ATM Machine"},{1636,"Awkward Friendly Unicorn"}});
} // namespace seasonal
