// SPDX-License-Identifier: MIT
#pragma once
// Pineapple Festival (holiday 12): PineappleSetup @005f7c20, GetPineapplePrize
// @005f8c40, PineappleEaten @005f9ee0, PineappleUpgrade @007ef5c0 and the
// holiday splice of OnTryingToUseASeedOnSomething @005a5400.
namespace pineapples {
using namespace seasonal;
constexpr uint16_t fruit=2734, super_fruit=4752, seed=2735, super_seed=4753;
constexpr float super_spawn=2.5f; // config super_pineapple_spawn_chance
inline uint64_t total=0;          // StatsDB "pineapples", in memory [S]
inline unsigned batch=0;
struct Prize { uint16_t item; uint64_t needed; int weight; };
inline const Prize prizes[]={ // PineappleSetup; `needed` is multiplied by max(1, rare value)
    {0xaae,0,10000},{0xaac,50000,5000},{0xe26,250000,2000},{0xaba,500000,4500},{0xab6,1000000,3000},{0xabe,5000000,4000},{0xe28,10000000,1000},
    {0xab4,15000000,2500},{0xabc,20000000,3500},{0xac8,25000000,2000},{0x126c,30000000,2000},{0x12a4,35000000,2000},{0xab2,40000000,1000},
    {0xac6,45000000,1500},{0xaca,55000000,250},{0xe22,65000000,2000},{0xaaa,75000000,400},{0xac0,85000000,300},{0x12a2,90000000,100},{0xe20,95000000,100},{0xab8,100000000,10}};
inline unsigned unlocked(uint64_t eaten) {
    const auto scale=uint64_t(std::max(1.f,rare));
    unsigned n=0;
    for(const auto& p:prizes) n+=eaten>=p.needed*scale;
    return n;
}
// Rolls luck+1 times and keeps the prize with the lowest weight.
inline uint16_t draw(int luck) {
    const auto open=unlocked(total);
    int sum=0;
    for(unsigned i=0;i<open;++i) sum+=prizes[i].weight;
    const Prize* best=nullptr;
    for(int n=0;n<=luck;++n) {
        int roll=side::random(sum);
        for(unsigned i=0;i<open;++i) { if(roll<prizes[i].weight) { if(!best || prizes[i].weight<best->weight) best=&prizes[i]; break; } roll-=prizes[i].weight; }
    }
    return best?best->item:fruit;
}
inline void prize(ENetPeer* peer,Session& s,int luck,bool super) {
    const auto named=[](uint16_t id) { const auto name=side::item_name(id); return dialogs::article(name)+("`2"+name+"``"); };
    const auto first=draw(luck);
    std::string line=std::string(super?"`9SUPER PINEAPPLE MAGIC!`` ":"`9PINEAPPLE MAGIC!`` ")+safe_name(s.name)+" got "+named(first);
    side::give(peer,s,first,1);
    if(super) { const auto second=draw(luck); line+=" and "+named(second); side::give(peer,s,second,1); }
    side::world_say(line+(super?"!!":"!"));
}
// PlayMod::RemoveItemEffect @007eead0: the magic pays out when it ends.
inline void removed(ENetPeer* peer,Session& s,uint16_t mod) {
    if(mod>=112 && mod<=115) prize(peer,s,mod-112,false);
    else if(mod>=186 && mod<=189) prize(peer,s,mod-186,true);
}
inline int level(const Session& s) { return playmod_manager::has(s,111)?3:playmod_manager::has(s,110)?2:playmod_manager::has(s,109)?1:0; }
inline void count_eaten(unsigned n) {
    batch+=n;
    if(batch<unsigned(std::max(1,effect_rate))) return;
    const auto before=unlocked(total);
    total+=batch; batch=0;
    side::global_say("Growtopians have collectively eaten `2"+std::to_string(total)+"`` `9Pineapples!``");
    if(unlocked(total)>before)
        side::global_say("`9The Pineapple Magic in the air grows stronger...`` Another perfectly precious `2Pineapple Prize`` percolates into pleasant probability!");
}
// PineappleEaten @005f9ee0; false = the fruit is not used up.
inline bool eaten(Session& thrower,Session& t,uint16_t id) {
    const auto throw_fruit=[&] { consumable_items::all(consumable_items::throw_at_player(thrower.id,t.id,id)); };
    if(!is(pineapple)) { playmod_manager::play(t,"audio/eat.wav"); consumable_items::talk_and_log(t,":D`#YUM!``"); throw_fruit(); return true; }
    const bool super=id==super_fruit;
    auto now=get_stat(t,pineapples_now);
    const auto have=level(t);
    const auto add=[&](uint32_t n) { now+=n; set_stat(t,pineapples_today,get_stat(t,pineapples_today)+n); set_stat(t,pineapples_now,now); count_eaten(n); };
    if(have==3) {
        if(&t==&thrower) { side::bubble(playmod_manager::peer_of(t),t.id,"`2I can't stomach another one...``"); return false; }
        add(super?(now<20?20-now:0):1);
        playmod_manager::play(t,"audio/gulp.wav"); throw_fruit();
        // Pineapple Magic for the thrower, stronger with the thrower's own level.
        static const uint16_t blocks[2][4]={{0xaac,0xaba,0xabc,0xabe},{0x12b0,0x12b2,0x12b4,0x12b6}};
        const int luck=level(thrower);
        mod_of(thrower,blocks[super][luck],uint16_t((super?186:112)+luck));
        if(now%2==0) { // the order of the lines comes from the string order [I]
            static const char* lines[]={"Uh oh.","URP!","Bluhhhh...","Oog.","No more!!","I can't eat another bite!","I don't feel so good...",
                "Please stop, I'm going to explode!","Please stop, I'm going to explode!","Seriously, I AM GOING TO `4EXXPPPPLLLOOOODEEE``!!!"};
            std::string line="I exploded.";
            if(now/2<10) line=lines[now/2];
            else { fx(0x88,t.x+10,t.y+15); set_stat(t,pineapples_now,0); }
            consumable_items::talk_and_log(t,":P `9"+line+"``");
        }
        return true;
    }
    const auto full=uint32_t(percent);
    add(super?(now<full?full-now:0):1);
    consumable_items::talk_and_log(t,super?":D`#SUPER YUM!``":":D`#YUM!``");
    throw_fruit();
    if(now<full) { playmod_manager::play(t,"audio/eat.wav"); return true; }
    auto* peer=playmod_manager::peer_of(t);
    if(have) playmod_manager::apply(peer,t,playmod_manager::remove(t,uint16_t(108+have)));
    mod_of(t,fruit,uint16_t(109+have));
    fx(0x2c,t.x+10,t.y+15);
    credit(t,94,have+1,true);
    set_stat(t,pineapples_now,0);
    static const char* lines[]={"`9That's a lot of pineapples!`` `2[Pineapple Luck Increased]``",
        "`9The pineapples are beginning to affect your body in strange ways!`` `2[Pineapple Luck Increased]``","`9You are what you eat!`` `2[Pineapple Luck at maximum!]``"};
    side::bubble(peer,t.id,lines[have]);
    return true;
}
// Unknown seed pairs of rarity 4-50 in all grow a pineapple tree. Returns the tree's seed or 0.
inline uint16_t splice(gameplay::World& g,gameplay::Result& r,uint16_t first,uint16_t second,size_t tile) {
    if(!is(pineapple) || first==second) return 0;
    const auto rarity=g.rarity_of(first)+g.rarity_of(second);
    if(rarity<4 || rarity>50) return 0;
    const bool super=rarity>=40 && g.random_float(0,100)<super_spawn;
    r.bubbles.push_back("`w"+side::item_name(first)+"`` and `w"+side::item_name(second)+"`` are infused with "+(super?"Super Pineapple Magic to grow a `9Super Pineapple Tree``!":"Pineapple Magic to grow a `9Pineapple Tree``!"));
    r.sounds.push_back(super?"audio/choir.wav":"audio/success.wav");
    if(super) r.packets.push_back(consumable_effects::effect_packet(0xe4,px(tile),py(tile),0,0));
    return super?super_seed:seed;
}
// PlayMod::Update @007eeea0 drops the three belly mods once the holiday is over.
inline void second(ENetPeer* peer,Session& s) {
    if(is(pineapple)) return;
    for(uint16_t mod=109;mod<=111;++mod) if(playmod_manager::timed(s,mod)) playmod_manager::apply(peer,s,playmod_manager::remove(s,mod));
}
inline std::string wrench_line(const Session& s) {
    return is(pineapple)?"add_textbox|`9Pineapples consumed: `2"+std::to_string(get_stat(s,pineapples_today))+"``|left|\n":"";
}
inline const late::Register names({{2734,"Pineapple"},{2735,"Pineapple Seed"},{4752,"Super Pineapple"},{4753,"Super Pineapple Seed"},{2732,"Pineapple Block"},{2738,"Fruity Hat"}});
} // namespace pineapples
