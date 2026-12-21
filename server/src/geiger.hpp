// SPDX-License-Identifier: MIT
#pragma once
// Geiger Counter hunts: PlayMod::OnUpdateGeiger @007eb540, OnUpdateChargeGeiger
// @007eed40, CrystalSystem::OnFindRadioactive @0079e460,
// GameWorld::RandomizeRadiationTile @0058a9c0, the Geiger Charger tile
// (ClientDialog::OnDropItemOnGeigerCharger @006b9ac0, OnPunchGeigerCharger
// @006b9d30), and the Easter egg baskets that run on the same playmod code
// (EasterFindEasterEgg @005edb40, EasterGetEggFromBasket @005ed410).
// [S] marks stand-ins, [I] inferences.
#include "side_packets.hpp"

namespace progress { inline void on_equip(ENetPeer* peer,Session& s); }
namespace geiger {
using namespace side_hooks;
constexpr uint16_t counter=2204, dead_counter=2286, radioactive=2206, uranium=4658, charger=4654,
    geiger_portrait=4694, tree_decorations=3204, ruby_shard=4426, basket=2558, full_basket=2560, golden_egg=2554, egg_hat=3462;
constexpr uint16_t irradiated_mod=88, necklace_mod=182;
constexpr const char* hills_world="GEIGERHILLS";
constexpr uint8_t villain_geiger=0x12;
constexpr int ping_effect=0x72;
constexpr uint32_t charge_seconds=1800, charger_seconds=3600;

inline const std::pair<uint16_t,const char*> catalog_names[]={
    {2204,"Geiger Counter"},{2286,"Dead Geiger Counter"},{2206,"Radioactive Chemical"},{3196,"Nuclear Fuel"},
    {2242,"Red Crystal"},{2244,"Green Crystal"},{2246,"Blue Crystal"},{2248,"White Crystal"},{2250,"Black Crystal"},
    {3306,"D Battery"},{3792,"Glowstick"},{4654,"Geiger Charger"},{2804,"Green Stuff"},{2806,"Blue Stuff"},
    {1500,"Orange Stuff"},{1498,"Purple Stuff"},{4676,"Green Geiger V-Neck"},{4678,"Blue Geiger V-Neck"},
    {4682,"Orange Geiger V-Neck"},{4680,"Purple Geiger V-Neck"},{4650,"Hazmat Suit"},{4652,"Hazmat Helmet"},
    {4646,"Hazmat Boots"},{4648,"Hazmat Pants"},{4694,"Villain Portrait - H.R. Geiger"},{3204,"Tree Decorations"},
    {4426,"Ruby Shard"},{4658,"Uranium Block"},{2302,"Crime In Progress"},{2558,"Egg-Hunting Basket"},{2560,"Full Egg-Hunting Basket"}};

// ------------------------------------------------------------------ prizes
struct Choice { uint16_t item; int weight; };
// The CMiniWeightRand of OnFindRadioactive, in insertion order.
inline std::vector<Choice> prizes(bool geiger_day,bool bonus,int legacy) {
    std::vector<Choice> list={{2206,800},{3196,150},{2242,66},{2244,66},{2246,66},{2248,20},{2250,2},{3306,1},{3792,1},{4654,2}};
    if(!geiger_day) for(int id:{2804,2806,1500,1498}) list.push_back({uint16_t(id),200});
    else {
        for(int id:{4676,4678,4682,4680}) list.push_back({uint16_t(id),200});
        for(int id:{4650,4652,4646,4648}) list.push_back({uint16_t(id),50});
        if(!bonus) list.push_back({geiger_portrait,100});
    }
    if(legacy==9) { int total=0; for(auto c:list) total+=c.weight; list.push_back({tree_decorations,total}); }
    return list;
}
template<class R> inline uint16_t pick(const std::vector<Choice>& list,R&& random) {
    int total=0; for(auto c:list) total+=c.weight;
    int roll=random(total);
    for(auto c:list) if((roll-=c.weight)<0) return c.item;
    return list.back().item;
}
// RandomizeRadiationTile: hills needs an empty tile above ground, 1000 tries.
template<class R> inline size_t random_tile(const gameplay::World& w,bool hills,R&& range) {
    if(!hills) return size_t(range(1,100*54));
    for(int i=0;i<1000;++i) {
        const auto tile=size_t(range(1,100*54));
        const auto below=w.foreground[tile+100];
        const auto action=below<w.item_actions.size()?w.item_actions[below]:0;
        const bool solid=below<w.item_collision.size() && w.item_collision[below];
        if(!w.foreground[tile] && solid && (action==17 || action==14)) return tile;
    }
    return 0;
}
// AngleBetweenPointsInDegrees: from the player to the radiation.
inline float angle(side::Point to,side::Point from) { return std::atan2(to.y-from.y,to.x-from.x)*180.f/3.14159265f; }

struct Ping { bool send=false, find=false; float strength=0; };
// The distance bands of OnUpdateGeiger. `beat` alternates every second: past
// 128 px the counter only ticks on every other one. `comet` is weather 16/17,
// where every beat reads "strongest" and only pure chance finds anything.
inline Ping ping(float distance,bool beat,bool comet,uint64_t still_ms) {
    if(distance>128 && !beat) return {};
    const bool settled=still_ms>400;
    if(comet) return beat?Ping{true,distance<=48 && settled,2.f}:Ping{};
    if(distance>960) return {};
    if(distance>480) return {true,false,0.f};
    if(distance>240) return {true,false,1.f};
    if(distance>48) return {true,false,2.f};
    return {false,settled,0.f};
}

// ------------------------------------------------------------------- state
struct Player { bool beat=false; float x=0,y=0; uint64_t since=0, next=0; uint32_t charge=0; };
inline std::map<uint32_t,Player> players;
inline std::map<std::string,size_t> radiation;               // GameWorld+0x2a0
inline bool hills(const std::string& world) { return world==hills_world; }
inline void randomize(bool in_hills) { radiation[travel::world()]=random_tile(room().game,in_hills,side::random_range); }
inline size_t tile() {
    auto found=radiation.find(travel::world());
    if(found==radiation.end()) { randomize(hills(travel::world())); found=radiation.find(travel::world()); }
    return found->second;
}

// [S] geigerhills.map is a file of the reference that is not in its export.
// This stand-in keeps the rules it needs: a 100x60 world of rolling ground
// where Uranium can surface on any slope.
inline void build_hills(gameplay::World& w) {
    w.foreground.assign(6000,0); w.background.assign(6000,0);
    w.fixture_tiles.clear(); w.trees.clear(); w.drops.clear();
    for(int x=0;x<100;++x) {
        const int top=30+int(std::lround(7*std::sin(x*0.13)+4*std::sin(x*0.37)));
        for(int y=top;y<54;++y) { w.foreground[size_t(y*100+x)]=10; w.background[size_t(y*100+x)]=14; } // Rock, Cave Background
        for(int y=54;y<60;++y) w.foreground[size_t(y*100+x)]=8;                                         // Bedrock
        if(x%17==8) for(int k=-2;k<=2;++k) if(x+k<100) w.foreground[size_t((top-7)*100+x+k)]=102;        // Wooden Platform
        if(x==50) { w.foreground[size_t((top-1)*100+x)]=6; w.foreground[size_t(top*100+x)]=8; }          // Main Door
    }
}
// Called before the world is joined; the map is rebuilt whenever it loads.
inline void prepare(const std::string& name) {
    if(!hills(name) || worlds.rooms.count(name) || !worlds.prepare(name)) return;
    auto& r=worlds.rooms.at(name);
    build_hills(r.game); r.specials.clear(); r.initialized=true;
}

// ------------------------------------------------------------------- finds
// H.R. Geiger only attacks when the finder's tile is empty.
inline bool villain_attack(Session& s) {
    const auto at=side::tile_of(s);
    if(room().game.foreground[at]) return false;
    side::set_tile(at,side::crime_block,side::crime_extra("`1H.R. Geiger``",villain_geiger));
    side::publish(at);
    side::console_and_bubble(s,s.name+" has been attacked by `1H.R. Geiger``!","I've been attacked by `1H.R. Geiger``!");
    log("[R] "+printable(s.name)+" H.R. Geiger in "+travel::world());
    return true;
}
inline void find(ENetPeer* peer,Session& s,bool chance,bool bonus,bool in_hills) {
    if(bonus?in_hills:!s.inventory.quantity(counter)) return;
    const auto list=prizes(holidays::active(holidays::geiger),bonus,holidays::legacy);
    auto roll=[&] { return pick(list,side::random); };
    uint16_t item=roll();
    if(!bonus && holidays::legacy==1 && side::random(100)<3) item=ruby_shard;
    if(in_hills) { crafting::score(peer,s,0x10,1); item=uranium; }
    const auto at=side::centre(s);
    if(!bonus) {
        if(item==geiger_portrait) {
            if(villain_attack(s)) item=0;
            else while(item==geiger_portrait) item=roll();
        }
        send_bytes(peer,side::particle(ping_effect,at,0,3));
        if(!in_hills) {
            playmod_manager::apply(peer,s,playmod_manager::add(s,radioactive,irradiated_mod,0,side::now_ms()));
            side::exchange(peer,s,counter,dead_counter,true);
            progress::on_equip(peer,s);
            for(uint8_t id:{80,81}) achievements::announce(peer,s,achievements::credit(s.progress,id,1,false)); // event 0xf
        }
        randomize(in_hills);
        gain_xp(peer,s,10);
    }
    const bool dropped=item && side::give_or_drop(peer,s,item);
    if(!in_hills) life_goals::earn(peer,s,12,1);      // EarnQuestProgress(0xc, 1)
    if(bonus) { say(peer,"`8Bonus:`` `2"+side::item_name(item)+"``!"); return; }
    if(item) {
        const std::string end=chance?"`` by pure chance!":"``!";
        side::console_and_bubble(s,s.name+" found a `2"+side::item_name(item)+end,"I found a `2"+side::item_name(item)+end);
        if(!dropped) side::world_packet(side::throw_from_position(s.id,side::centre(side::tile_of(s)),item));
        log("[R] "+printable(s.name)+" geiger "+side::item_name(item)+" in "+travel::world());
    }
    if(chance) achievements::announce(peer,s,achievements::credit(s.progress,82,1,true));  // GetCreditMax(0x52, 1)
    std::vector<std::string> lines;
    if(!in_hills && daily_bonus::earn(s,3,lines)) {
        for(const auto& line:lines) say(peer,line);
        find(peer,s,chance,true,false);
    }
}
inline void find_egg(ENetPeer* peer,Session& s) {
    send_bytes(peer,side::particle(ping_effect,side::centre(s),0,3));
    playmod_manager::apply(peer,s,playmod_manager::add(s,radioactive,irradiated_mod,0,side::now_ms()));
    randomize(false);
    side::exchange(peer,s,basket,full_basket,true);
    achievements::announce(peer,s,achievements::credit(s.progress,90,1,false));             // GetCredit(0x5a, 1)
    side::bubble(peer,s.id,"`2I found an Easter Egg!`` But now I lost it in my basket!");
}
// 0.2% golden egg (0x9fa), else an even id in [0x9f0, 0x9fa).
inline uint16_t egg() { return side::random(1000)<2?golden_egg:uint16_t(2544+2*side::random(5)); }
inline void open_basket(ENetPeer* peer,Session& s) {
    const auto first=egg();
    auto hand_over=[&](uint16_t id) { side::give_or_drop(peer,s,id); side::world_packet(side::throw_between(s.id,s.id,id)); };
    if(s.clothing[0]==egg_hat && side::random_range(0,10)<2) {
        const auto second=egg();
        side::bubble(peer,s.id,"There was an `2"+side::item_name(first)+"`` and an `2"+side::item_name(second)+"`` in my Egg Hunting Basket!");
        hand_over(first); hand_over(second);
        return;
    }
    side::bubble(peer,s.id,"There was a `2"+side::item_name(first)+"`` in my Egg Hunting Basket!");
    hand_over(first);
}

// ---------------------------------------------------------------- playmods
inline void update_counter(ENetPeer* peer,Session& s,Player& p,uint64_t now,bool easter) {
    const auto world=travel::world();
    const bool in_hills=!easter && hills(world);
    if(easter && holidays::legacy!=3) return;
    if(game_battle::running()) return;
    // World flag 8 also turns the holiday weathers off: taken as /setbit noevents [I].
    const bool quiet=moderation::world_bit(world,"noevents");
    if(!in_hills && (quiet || playmod_manager::has(s,irradiated_mod) || playmod_manager::has(s,necklace_mod))) return;
    p.beat=!p.beat;
    const auto spot=tile();
    if(!spot) return;
    const auto me=side::centre(s), target=side::centre(spot);
    const bool comet=!in_hills && ((holidays::active(holidays::comet) && !quiet)
        || room().game.current_weather==16 || room().game.current_weather==17);
    const auto result=ping(side::distance(me,target),p.beat,comet,now-p.since);
    if(result.send) {
        float direction=0;
        if(!comet && holidays::active(holidays::geiger)) { direction=angle(target,me); if(std::fabs(direction)<0.2f) direction=1; }
        send_bytes(peer,side::particle(ping_effect,me,direction,result.strength));
    }
    if(!result.find) return;
    if(easter) find_egg(peer,s); else find(peer,s,comet,false,in_hills);
}
inline void update_charge(ENetPeer* peer,Session& s,Player& p,bool easter) {
    p.charge+=holidays::active(holidays::geiger)?2:1;
    if(p.charge<charge_seconds) return;
    p.charge=0;
    side::exchange(peer,s,easter?full_basket:dead_counter,easter?basket:counter,true);
    progress::on_equip(peer,s);
    if(easter) open_basket(peer,s);
}
inline void tick(uint64_t now) {
    for(const auto& o:side::online()) {
        auto& p=players[o.s->id];
        if(p.x!=o.s->x || p.y!=o.s->y || !p.since) { p.x=o.s->x; p.y=o.s->y; p.since=now; }
        if(now<p.next) continue;
        p.next=now+1000;                                       // PlayModManager::Update @007f0820
        const bool counts=side::wears(*o.s,counter), hunts=side::wears(*o.s,basket);
        const bool charges=side::wears(*o.s,dead_counter), searches=side::wears(*o.s,full_basket);
        if(!charges && !searches) p.charge=0;                  // the count lives in the worn mod
        if(!counts && !hunts && !charges && !searches) continue;
        side::in_room(o.world,[&] {
            if(counts || hunts) update_counter(o.peer,*o.s,p,now,!counts);
            else update_charge(o.peer,*o.s,p,!charges);
        });
    }
}
inline void on_leave(ENetPeer*,Session& s) { players.erase(s.id); }

// ---------------------------------------------------------- Geiger Charger
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(x<0 || y<0 || x>=100 || y>=60) return false;
    const auto at=size_t(y*100+x);
    auto& g=room().game;
    if(g.foreground[at]!=charger || !within_reach(s,x,y)) return false;
    if(item!=counter && item!=dead_counter && item!=18) return false;
    if(!g.can_edit(at,int32_t(s.user_id()))) return false;
    auto& t=g.fixture_tiles[at];
    if(t.extra.size()!=5 || t.extra[0]!=57) { t.flags|=1; t.extra={57,0,0,0,0}; }
    const bool busy=t.flags&0x40;
    if(item==counter) { side::bubble(peer,s.id,"Your Geiger Counter doesn't need charging!"); return true; }
    if(item==dead_counter) {
        if(busy) { side::bubble(peer,s.id,"That charger is already in use!"); return true; }
        if(!s.inventory.remove(dead_counter,1)) return true;
        side::send_inventory(peer,s);
        t.flags|=0x40; g.set_timed(at,0,side::now_ms());
        side::world_packet(side::throw_to_position(s.id,side::centre(at),dead_counter));
        side::sfx(peer,"audio/sungate.wav");
        side::publish(at);
        log("[R] "+printable(s.name)+" put geiger in charger in "+travel::world());
        return true;
    }
    if(!busy) return false;                                     // an idle charger takes the punch
    if(g.timed_value(at,side::now_ms())<charger_seconds) { side::bubble(peer,s.id,"That's not done charging!"); return true; }
    if(!s.inventory.add(counter,1)) { side::bubble(peer,s.id,"No room to pick it up!"); return true; }
    side::send_inventory(peer,s);
    side::world_packet(side::throw_from_position(s.id,side::centre(at),counter));
    side::sfx(peer,"audio/object_collect.wav");
    t.flags&=uint16_t(~0x40); g.set_timed(at,0,side::now_ms());
    side::publish(at);
    log("[R] "+printable(s.name)+" got charged geiger in "+travel::world());
    return true;
}

inline void self_test() {
    using side::expect;
    int sum=0; for(auto c:prizes(false,false,0)) sum+=c.weight;
    expect(sum==1174+800 && prizes(true,false,0).back().item==geiger_portrait && prizes(true,true,0).back().item==4648,"geiger prize table");
    expect(prizes(false,false,9).back().weight==sum && pick(prizes(false,false,0),[](int){return 0;})==2206
        && pick(prizes(false,false,0),[](int n){return n-1;})==1498,"geiger prize pick");
    expect(!ping(200,false,false,900).send && ping(200,true,false,900).strength==2 && ping(300,true,false,900).strength==1
        && ping(500,true,false,900).strength==0 && !ping(961,true,false,900).send && ping(100,false,false,0).send,"geiger bands");
    expect(ping(40,false,false,401).find && !ping(40,false,false,400).find && ping(40,true,true,401).find && !ping(60,true,true,900).find,"geiger find distance");
    std::vector<bool> kept_flags(std::begin(holidays::active_flag),std::end(holidays::active_flag));
    const auto kept_legacy=holidays::legacy;
    for(size_t i=0;i<kept_flags.size();++i) holidays::active_flag[i]=false;
    holidays::legacy=0;
    {
        side::TestWorld t("GEIGERTEST",{{charger,100}});
        clothing_slots[counter]=clothing_slots[dead_counter]=5;
        Session s; auto* p=t.add(s,501,"Marie",20,20);
        s.inventory.add(counter,1); s.clothing[5]=counter;
        radiation[t.name]=side::tile_of(s);
        tick(100000); expect(s.inventory.quantity(counter)==1,"geiger needs you to stand still");
        t.out.clear(); tick(101000);
        expect(!s.inventory.quantity(counter) && s.inventory.quantity(dead_counter)==1 && s.clothing[5]==dead_counter,"counter dies on a find");
        expect(t.sent("Marie found a `2") && t.sent("I found a `2") && t.updates(17).size()==1 && t.updates(19).size()==1,"find messages and packets");
        expect(side::TestWorld::float_at(t.updates(17)[0],36)==3.f && t.updates(17)[0][8]==ping_effect && t.updates(19)[0][7]==5,"find packets");
        expect(playmod_manager::timed(s,irradiated_mod) && s.progress.achievements[80]==-2 && s.progress.achievements[81]==1,"irradiated and credited");
        for(uint64_t i=0;i<1799;++i) tick(102000+i*1000);
        expect(s.clothing[5]==dead_counter,"charging takes 1800 s");
        tick(102000+1799*1000); expect(s.clothing[5]==counter && s.inventory.quantity(counter)==1,"counter charged");
        t.out.clear(); radiation[t.name]=side::tile_of(s); tick(102000+1801*1000);
        expect(t.updates(17).empty() && s.inventory.quantity(counter)==1,"irradiated players hear nothing");
        const size_t at=20*100+21; room().game.foreground[at]=charger;
        expect(tile_action(p,s,counter,21,20) && t.sent("doesn't need charging!"),"charged counter refused");
        s.inventory.add(dead_counter,1); t.out.clear();
        expect(tile_action(p,s,dead_counter,21,20) && !s.inventory.quantity(dead_counter) && t.sent("audio/sungate.wav") && t.updates(19)[0][7]==4,"charger takes it");
        expect(tile_action(p,s,18,21,20) && t.sent("That's not done charging!"),"not done charging");
        room().game.timed[at].base=charger_seconds;
        expect(tile_action(p,s,18,21,20) && s.inventory.quantity(counter)==2 && t.sent("audio/object_collect.wav"),"charger returns it");
        expect(!tile_action(p,s,18,21,20),"an idle charger can be broken");
        expect(villain_attack(s) && room().game.foreground[side::tile_of(s)]==side::crime_block && !villain_attack(s)
            && t.sent("Marie has been attacked by `1H.R. Geiger``!"),"H.R. Geiger attack");
        players.clear(); radiation.erase(t.name);
    }
    {
        side::TestWorld t(hills_world);
        auto& g=room().game;
        g.item_collision[8]=g.item_collision[10]=1;
        g.item_actions[10]=17; g.item_actions[102]=14; g.item_actions[8]=15;
        build_hills(g);
        const auto spot=random_tile(g,true,side::random_range);
        expect(spot && !g.foreground[spot] && g.foreground[spot+100]==10,"uranium surfaces above ground");
        clothing_slots[counter]=5;
        Session s; t.add(s,502,"Pierre",int(spot%100),int(spot/100));
        s.inventory.add(counter,1); s.clothing[5]=counter;
        radiation[t.name]=spot;
        tick(100000); tick(101000);
        expect(s.inventory.quantity(uranium)==1 && s.inventory.quantity(counter)==1 && !playmod_manager::timed(s,irradiated_mod),"GEIGERHILLS uranium");
        players.clear(); radiation.erase(t.name);
    }
    for(size_t i=0;i<kept_flags.size();++i) holidays::active_flag[i]=kept_flags[i];
    holidays::legacy=kept_legacy;
}
} // namespace geiger
