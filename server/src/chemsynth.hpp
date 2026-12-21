// SPDX-License-Identifier: MIT
#pragma once
// Chemsynth Processor (4430) and Chemsynth Tanks (4432): the Chemsynth class
// of references/server-binaries/... (by_class/Chemsynth.c). IsValid @006316f0,
// ColorCycle @006317a0, AddInstructions @006317f0, OnWrench @00631ca0,
// Instructions @006326d0, OnUseCentrifuge @00633c10, OnUseCatalyst @00633f00,
// OnUseReplicator @00634200, OnUseStirrer @00634400, OnUseSolvent @00634670,
// Shutdown @006348e0, AttemptToWin @00634ac0, Update @00635810 (called from
// GameWorld's update), OnUseDevice @00635b00, Startup @00636800 and
// HandleDialog @00636a70 (dialog `chemsynth`), GetChemSynthPrizes @00631490.
//
// Tank state lives in the tank's tile extra, which the 5.63 client parses as
// kind 53 (client/src/modern_extra.rs: 8 bytes; tile_visuals.rs reads the
// target colour at +0 and the held colour at +4). The reference keeps the held
// colour in TileExtra+0x34 and the target in the lock-owner field. The
// highlighted tanks and the running processor carry tile flag 0x40. The
// machine itself (one per world) is kept in memory and not saved.

// EarnDailyBonus lives with the progress code, included later; its header
// only needs the generated store table.
#include "../data/store.hpp"
#include "daily_bonus.hpp"

namespace chemsynth {
constexpr uint16_t processor=4430, tank=4432;
constexpr uint16_t centrifuge=4434, replicator=4436, catalyst=4438, solvent=4440, stirrer=4442;
constexpr uint16_t chem_r=916, chem_y=924, chem_g=914, chem_b=920, chem_p=918;
constexpr uint16_t synthetic=4444, goggles=4622;
constexpr int conundrum=15;          // Daily Challenge type "Chemical Conundrum"
constexpr unsigned bonus_index=9;    // Daily "Synth Bonus"
constexpr uint8_t extra_kind=53;
constexpr uint16_t highlight=0x40;
constexpr uint64_t step_ms=2000;
// Stand-in: the manual says an abandoned Chemsynth drains "if you leave the
// world for more than a couple of minutes". The reference loses it when the
// world unloads; this server shuts it down after two empty minutes.
constexpr uint64_t drain_ms=120000;

inline const std::pair<uint16_t,const char*> catalog_names[]={
    {processor,"Chemsynth Processor"},{tank,"Chemsynth Tank"},{centrifuge,"Chemsynth Centrifuge"},
    {replicator,"Chemsynth Replicator"},{catalyst,"Chemsynth Catalyst"},{solvent,"Chemsynth Solvent"},
    {stirrer,"Chemsynth Stirrer"},{chem_r,"Chemical R"},{chem_y,"Chemical Y"},{chem_g,"Chemical G"},
    {chem_b,"Chemical B"},{chem_p,"Chemical P"},{synthetic,"Synthetic Chemical"},{goggles,"Chemist's Goggles"},
    {4492,"Chainlink Fence"},{4494,"Z.D.F. Fence"},{4482,"Objective Marker"},{4466,"Barricaded Door"},
    {4472,"Retinal Scan Data Repository"},{4460,"Zombie Defense Force Pants"},{4456,"Zombie Defense Force Helmet"},
    {4458,"Zombie Defense Force Uniform"},{4462,"Camouflage Facepaint"},{4538,"Bridle Design"},{4464,"AK-8087"},
    {4478,"Zombie Hound"}};

// ColorCycle @006317a0: R -> Y -> G -> B -> P -> R; anything else -> 0.
inline uint32_t cycle(uint32_t c) {
    switch(c) { case chem_r: return chem_y; case chem_y: return chem_g; case chem_g: return chem_b;
                case chem_b: return chem_p; case chem_p: return chem_r; default: return 0; }
}
inline bool is_tool(uint32_t id) { return id==centrifuge || id==replicator || id==catalyst || id==solvent || id==stirrer; }
// Startup's colour table (local_68): R, Y, G, B, P.
inline const uint16_t colours[5]={chem_r,chem_y,chem_g,chem_b,chem_p};

// GetChemSynthPrizes @00631490 (only drawn while the g-Virus Pandemic is on,
// see AttemptToWin): item and weight.
inline const std::pair<uint16_t,int> zombie_prizes[]={
    {4492,1000},{4494,800},{4482,500},{4466,400},{4472,400},{4460,300},{4456,200},{4458,200},
    {4462,100},{4538,100},{4464,50},{4478,10}};
template<class R> inline uint16_t weighted(R&& random) {
    int total=0; for(const auto& p:zombie_prizes) total+=p.second;
    int roll=random(total);
    for(const auto& p:zombie_prizes) if((roll-=p.second)<0) return p.first;
    return zombie_prizes[0].first;
}
// AttemptToWin: Synthetic Chemical normally; the weighted table during the
// zombie auto-holiday (AutoHoliday_ZombieEffectsActive).
template<class R> inline uint16_t prize(bool zombies,R&& random) { return zombies?weighted(random):synthetic; }
// AttemptToWin: AutoHoliday_ScoreChallenge(client, 15, max(10, (50-uses)*2)).
inline int challenge_points(unsigned uses) { return std::max(10,(50-int(uses))*2); }

// ---------------------------------------------------------------- tanks
// The ten tanks as the pure rules see them: index 0 is the tank next to the
// processor. Effects carry the tank index and the delay (ms) of effect 215.
struct Tanks {
    std::array<uint32_t,10> held{}, target{};
    std::array<bool,10> lit{};
};
struct Effect { int tank; int delay; };
struct ToolResult { bool ok=false; std::string error; std::vector<int> changed; std::vector<Effect> effects; };

// OnUseCentrifuge @00633c10: swap the tanks k to the left and right of the
// target for k = 1..(tanks on its left), while both exist.
inline ToolResult centrifuge_on(Tanks& t,int i) {
    ToolResult r;
    if(i==0) { r.error="Need tanks to the left to spin!"; return r; }
    if(i==9) { r.error="Need tanks to the right to spin!"; return r; }
    for(int k=1;k<=i && i+k<=9;++k) {
        std::swap(t.held[size_t(i-k)],t.held[size_t(i+k)]);
        r.changed.push_back(i-k); r.changed.push_back(i+k);
        r.effects.push_back({i-k,50*k}); r.effects.push_back({i+k,50*k});
    }
    r.ok=true; return r;
}
// OnUseCatalyst @00633f00: the target and every touching tank of its colour
// move one step along ColorCycle.
inline ToolResult catalyst_on(Tanks& t,int i) {
    ToolResult r;
    const auto c=t.held[size_t(i)];
    for(int j=i;j>=0 && t.held[size_t(j)]==c;--j) {
        t.held[size_t(j)]=cycle(c); r.changed.push_back(j); r.effects.push_back({j,(i-j)*50});
    }
    for(int j=i+1;j<=9 && t.held[size_t(j)]==c;++j) {
        t.held[size_t(j)]=cycle(c); r.changed.push_back(j); r.effects.push_back({j,(j-i)*50});
    }
    r.ok=true; return r;
}
// OnUseReplicator @00634200: copy the target into the tank on its right,
// shifting the rest right; the last tank's chemical is dumped.
inline ToolResult replicator_on(Tanks& t,int i) {
    ToolResult r;
    if(i==9) { r.error="No room to replicate!"; return r; }
    for(int j=9;j>i;--j) { t.held[size_t(j)]=t.held[size_t(j-1)]; r.changed.push_back(j); r.effects.push_back({j,(j-i-1)*50}); }
    r.ok=true; return r;
}
// OnUseStirrer @00634400: swap the left and right neighbours.
inline ToolResult stirrer_on(Tanks& t,int i) {
    ToolResult r;
    if(i==0) { r.error="No tank to the left to stir!"; return r; }
    if(i==9) { r.error="No tank to the right to stir!"; return r; }
    std::swap(t.held[size_t(i-1)],t.held[size_t(i+1)]);
    r.changed={i-1,i+1}; r.effects={{i-1,0},{i+1,0}};
    r.ok=true; return r;
}
// OnUseSolvent @00634670: remove the target, shift the tanks on its right
// left, and fill the last tank with Random(5)*2+914 (922 becomes 924).
inline uint32_t solvent_colour(int roll) { const int c=roll*2+914; return uint32_t(c==922?924:c); }
template<class R> inline ToolResult solvent_on(Tanks& t,int i,R&& random) {
    ToolResult r;
    for(int j=i;j<9;++j) { t.held[size_t(j)]=t.held[size_t(j+1)]; r.changed.push_back(j); r.effects.push_back({j,(j-i)*50}); }
    t.held[9]=solvent_colour(random(5)); r.changed.push_back(9); r.effects.push_back({9,(9-i)*50});
    r.ok=true; return r;
}
template<class R> inline ToolResult use_tool(uint32_t tool,Tanks& t,int i,R&& random) {
    switch(tool) {
        case centrifuge: return centrifuge_on(t,i);
        case replicator: return replicator_on(t,i);
        case catalyst: return catalyst_on(t,i);
        case solvent: return solvent_on(t,i,random);
        case stirrer: return stirrer_on(t,i);
        default: return {};
    }
}
// Startup @00636800: tanks 0 and 5 lit; each tank gets RandomRange(0,5) as its
// colour and a different non-empty colour as its target.
template<class R> inline Tanks startup(R&& random_range) {
    Tanks t;
    for(size_t k=0;k<10;++k) {
        t.lit[k]=k==0 || k==5;
        t.held[k]=colours[random_range(0,5)];
        uint32_t want;
        do want=colours[random_range(0,5)]; while(want==t.held[k]);
        t.target[k]=want;
    }
    return t;
}
// Update @00635810: each lit tank (at most two) hands its light to the next
// tank, wrapping; the reverse direction (this+0x10) is never set in the
// recovered code but is kept. Returns the tanks whose flag changed.
inline std::vector<int> step(Tanks& t,bool reverse=false) {
    std::vector<int> changed;
    int just_lit=-1, moved=0;
    for(int k=0;k<10;++k) {
        if(!t.lit[size_t(k)] || k==just_lit || moved>=2) continue;
        t.lit[size_t(k)]=false; changed.push_back(k);
        const int next=reverse?(k==0?9:k-1):(k==9?0:k+1);
        t.lit[size_t(next)]=true; changed.push_back(next);
        just_lit=next; ++moved;
    }
    return changed;
}
inline bool solved(const Tanks& t) {
    for(size_t k=0;k<10;++k) if(t.held[k]!=t.target[k]) return false;
    return true;
}
// "Synthesis in progress: N% complete." The loop in OnWrench that computes N
// was lost by the decompiler; ten per matching tank is inferred.
inline int percent(const Tanks& t) {
    int n=0; for(size_t k=0;k<10;++k) n+=t.held[k]==t.target[k];
    return n*10;
}

// ---------------------------------------------------------------- dialogs
inline std::string header(int x,int y,bool manual) {
    return std::string("set_default_color|`o\nadd_label_with_icon|big|`9GrowTech Chemsynth")+(manual?" Instructions":"")
        +"``|left|"+std::to_string(processor)+"|\nadd_spacer|small|\nembed_data|tilex|"+std::to_string(x)
        +"\nembed_data|tiley|"+std::to_string(y)+"\n";
}
// AddInstructions @006317f0 (icon) and its constprop clone @00631bc0.
inline std::string instruction(const std::string& text,uint16_t icon=0) {
    if(!icon) return "add_smalltext|"+text+"|left|\nadd_spacer|small|\n";
    return "add_label_with_icon|small|"+text+"|left|"+std::to_string(icon)+"|\nadd_spacer|small|\n";
}
// Instructions @006326d0: five pages. The page is embedded 1-based (inferred:
// HandleDialog subtracts one from the value it reads).
inline std::string manual(int x,int y,int page) {
    page=std::clamp(page,0,4);
    std::string d=header(x,y,true);
    d.pop_back(); d+="\nembed_data|page|"+std::to_string(page+1)+"\n";
    switch(page) {
        case 0:
            d+=instruction("Welcome to GrowTech's fabulous new Chemsynth technology! Our incredible new user interface with simplified ChipSlot Control Technology (patent pending) allows even the simplest of simpletons to manufacture chemicals like a champ!");
            d+=instruction("`9Note:`` You will need a significant number of all 5 base Chemicals (R, Y, G, B, and P) in order to perform the synthesis process. We recommend at least 50 of each chemical, though you can begin with fewer and come back if needed.");
            d+=instruction("`9Note 2:`` However, if you leave the world for more than a couple of minutes, your Chemsynth will drain out and reset! So stay focused.");
            break;
        case 1:
            d+=instruction("Press START after wrenching the Chemsynth to begin processing. This will cost you 5 each of all 5 base Chemicals, and will fill all 10 Chemsynth Tanks with random chemicals.");
            d+=instruction("Once the processing has begun, you will see that two Chemsynth Tanks are highlighted. These highlights move right every few seconds. You can only use Chemsynth tools on highlighted tanks.");
            d+=instruction("The small box at the bottom of a Chemsynth Tank displays the target color for that tank. Your goal is to get all 10 Chemsynth Tanks to the correct color at the same time to synthesize a new chemical.");
            break;
        case 2:
            d+=instruction("Each Chemsynth tool has a different purpose. But they all cost the same to use: 1 chemical that matches the tank you are using them on. If you have trouble remembering how a tool works, look closely at the item icon!");
            d+=instruction("`9Chemsynth Centrifuge``: This tool rotates all other chemicals around the target. It will only rotate as many as there are to its left. So if you use it on the 3rd tank, the first 2 tanks will rotate with the 4th and 5th tanks. You will have to try this a few times to understand it!",centrifuge);
            d+=instruction("`9Chemsynth Stirrer``: Like a mini-centrifuge, this tool will swap just the chemicals to the left and right of the selected tank.",stirrer);
            break;
        case 3:
            d+=instruction("`9Chemsynth Catalyst``: This tool will shift the color of the selected tank up the color spectrum by one (R,Y,G,B,P,R) - For example, a green tank will become blue. This also affects all touching tanks of the same color.",catalyst);
            d+=instruction("`9Chemsynth Solvent``: This tool will dissolve the selected chemical, shifting all chemicals left to close up the gap, and leaving a random chemical in the last tank.",solvent);
            break;
        default:
            d+=instruction("`9Chemsynth Replicator``: This tool will duplicate the color of the current tank in the tank to its right. All tanks to the right are shifted over to make room. The rightmost tank is dumped.",replicator);
    }
    if(page<4) d+="add_button|next|> > >|noflags|0|0|\n";
    if(page>=1) d+="add_button|prev|< < <|noflags|0|0|\n";
    return d+"end_dialog|chemsynth|Exit||\n";
}
// OnWrench @00631ca0. running: -1 none, 0 another processor, 1 this one.
inline std::string wrench_dialog(int x,int y,int running,int progress) {
    std::string d=header(x,y,false);
    if(running<0)
        return d+"add_textbox|Chemical Synthesis System online. Press Start to begin synthesis.|left|\n"
                 "add_button|help|Instruction Manual|noflags|0|0|\nend_dialog|chemsynth|Exit|Start|\n";
    if(running>0)
        d+="add_textbox|Chemical Synthesis System online. Synthesis in progress: "+std::to_string(progress)+"% complete.|left|\n"
           "add_button|help|Instruction Manual|noflags|0|0|\nadd_button|shutdown|Shutdown|noflags|0|0|\n";
    else d+="add_textbox|A different Chemsynth is currently running in this world. You need to shut it down before using this one!|left|\n";
    return d+"end_dialog|chemsynth|Exit||\n";
}
// HandleDialog without buttonClicked (the Start button): counts R, Y, G, B, P
// and the missing tools. The ", " joiner (0x970eb7) is inferred from its size.
inline std::string start_dialog(int x,int y,const std::array<unsigned,5>& have,const std::vector<std::string>& missing) {
    std::string d=header(x,y,false);
    d+="add_smalltext|You have "+std::to_string(have[0])+" Chemical R, "+std::to_string(have[1])+" Chemical Y, "
       +std::to_string(have[2])+" Chemical G, "+std::to_string(have[3])+" Chemical B, and "+std::to_string(have[4])+" Chemical P.|left|\n";
    unsigned least=1000;
    for(auto n:have) least=std::min(least,n);
    if(least<5) d+="add_smalltext|`4Error: You need 5 of each Chemical to start, and we recommend at least 30 of each, as every Chemsynth tool uses up 1 chemical of the selected color.``|left|\n";
    else if(least<30) d+="add_smalltext|`9Warning: We recommend at least 30 of each chemical, as every Chemsynth tool uses up 1 chemical of the selected color.``|left|\n";
    if(!missing.empty()) {
        std::string list;
        for(const auto& name:missing) list+=(list.empty()?"":", ")+name;
        d+="add_smalltext|`9Warning: You don't have all the Chemsynth tools. You are lacking: "+list
           +" - we recommend a full set, or you may find synthesis impossible.``|left|\n";
    }
    if(least>=5) d+="add_textbox|Are you sure you want to spend `25 of each Chemical`` to begin Chemical Synthesis?|left|\n"
                    "add_button|start2|Really Start|noflags|0|0|\n";
    return d+"end_dialog|chemsynth|Exit||\n";
}
inline std::string shutdown_dialog(int x,int y) {
    return header(x,y,false)+"add_textbox|Are you sure want to shutdown synthesis? This will reset the machine and all progress will be lost.|left|\n"
        "add_button|shutdown2|Yes, shutdown!|noflags|0|0|\nend_dialog|chemsynth|No||\n";
}
// OnUseDevice success bubble: "Used `2<tool>`` (" (0x951c0c inferred from its
// size) then "No cost)" or "used up 1 <chem>, N remaining)".
inline std::string used_text(const std::string& tool,const std::string& chem,int remaining,bool free) {
    return "Used `2"+tool+"`` ("+(free?std::string("No cost)"):"used up 1 "+chem+", "+std::to_string(remaining)+" remaining)");
}
inline std::string win_text(const std::string& item,bool zombies) {
    return std::string(zombies?"`2Chemical Synthesis complete!``\nFor helping to cure this plague, I was awarded the `9"
                              :"`2Chemical Synthesis complete!``\nI created a `9")+item+"``!";
}
// The bonus prefix sits at 0x951ba8, one byte before the listed "`8Bonus:"
// string; that byte is taken to be a newline (inferred).
inline std::string bonus_text(const std::string& item) { return "\n`8Bonus:`` `w"+item+"``!"; }

// ---------------------------------------------------------------- world glue
struct Machine {
    size_t processor=0;
    uint64_t moved_at=0, empty_since=0;
    bool reverse=false;         // this+0x10
    uint32_t challenger=0;      // this+0x20: user scoring Chemical Conundrum
    unsigned uses=0;            // this+0x24
};
inline std::map<std::string,Machine> running;   // world -> the one running Chemsynth

inline bool is_tank(const gameplay::World& g,int x,int y) {
    return x>=0 && x<100 && y>=0 && y<60 && g.foreground[size_t(y*100+x)]==tank;
}
// IsValid @006316f0: processor with exactly ten tanks to its right.
inline bool valid(const gameplay::World& g,size_t at) {
    if(at>=g.foreground.size() || g.foreground[at]!=processor) return false;
    const int x=int(at%100), y=int(at/100);
    for(int k=1;k<=10;++k) if(!is_tank(g,x+k,y)) return false;
    return !is_tank(g,x+11,y);
}
inline std::pair<uint32_t,uint32_t> read_tank(const gameplay::World& g,size_t at) {
    const auto f=g.fixture_tiles.find(at);
    if(f==g.fixture_tiles.end() || f->second.extra.size()<9 || f->second.extra[0]!=extra_kind) return {0,0};
    return {wire::at32(f->second.extra.data()+1),wire::at32(f->second.extra.data()+5)};  // target, held
}
inline void write_tank(gameplay::World& g,size_t at,uint32_t target,uint32_t held,bool lit) {
    auto& t=g.fixture_tiles[at];
    wire::Bytes extra(9,0); extra[0]=extra_kind;
    wire::put32(extra,1,target); wire::put32(extra,5,held);
    t.extra=extra;
    t.flags=uint16_t((t.flags&~highlight)|1|(lit?highlight:0));
}
inline void set_flag(gameplay::World& g,size_t at,bool on) {
    auto& t=g.fixture_tiles[at];
    t.flags=uint16_t(on?(t.flags|highlight):(t.flags&~highlight));
    if(!t.flags && !t.parent && t.extra.empty()) g.fixture_tiles.erase(at);
}
inline Tanks load(const gameplay::World& g,size_t at) {
    Tanks t;
    for(size_t k=0;k<10;++k) {
        const auto tile=at+1+k;
        std::tie(t.target[k],t.held[k])=read_tank(g,tile);
        const auto f=g.fixture_tiles.find(tile);
        t.lit[k]=f!=g.fixture_tiles.end() && (f->second.flags&highlight);
    }
    return t;
}
inline void store(gameplay::World& g,size_t at,const Tanks& t,const std::vector<int>& which) {
    for(int k:which) write_tank(g,at+1+size_t(k),t.target[size_t(k)],t.held[size_t(k)],t.lit[size_t(k)]);
}
inline void send_tiles(size_t at,const std::vector<int>& which) {
    std::set<int> seen;
    for(int k:which) if(seen.insert(k).second) side::world_packet(room().game.lock_update(at+1+size_t(k)));
}
inline void send_effects(size_t at,const std::vector<Effect>& effects) {
    for(const auto& e:effects) {
        const auto tile=at+1+size_t(e.tank);
        const auto packet=wire::update(1,wire::variants({side::V::str("OnParticleEffect"),side::V::sint(215),
            side::V::vec2(float(tile%100*32+16),float(tile/100*32+16))}),-1,e.delay);
        side::world_packet(packet);
    }
}
// Shutdown @006348e0: clear the processor flag and every tank's colours and flag.
inline void shutdown(const std::string& world) {
    auto m=running.find(world);
    if(m==running.end()) return;
    const auto at=m->second.processor;
    running.erase(m);
    auto& g=room().game;
    if(at<g.foreground.size() && g.foreground[at]==processor) { set_flag(g,at,false); side::world_packet(g.lock_update(at)); }
    for(size_t k=1;k<=10;++k) {
        const auto tile=at+k;
        if(tile%100<at%100 || tile>=g.foreground.size() || g.foreground[tile]!=tank) continue;
        const auto f=g.fixture_tiles.find(tile);
        if(f==g.fixture_tiles.end() || f->second.extra.empty()) continue;
        write_tank(g,tile,0,0,false);
        side::world_packet(g.lock_update(tile));
    }
    room().dirty=true;
}
// Startup @00636800. Tanks without an extra get one (the reference requires
// it to exist; this server does not create tank extras on placement).
inline bool start(const std::string& world,size_t at) {
    if(running.count(world)) return false;
    auto& g=room().game;
    if(!valid(g,at)) return false;
    const auto t=startup([](int a,int b) { return side::random_range(a,b); });
    set_flag(g,at,true);  // processor lit
    side::world_packet(g.lock_update(at));
    store(g,at,t,{0,1,2,3,4,5,6,7,8,9});
    send_tiles(at,{0,1,2,3,4,5,6,7,8,9});
    Machine m; m.processor=at; m.moved_at=side::now_ms();
    running[world]=m;
    room().dirty=true;
    return true;
}
inline int current_challenge() { return challenge::state.active?challenge::state.type:0; }

// GiveItemOrDropIfCant plus the "%s chemsynth %s in %s" log.
inline void give_prize(ENetPeer* peer,Session& s,uint16_t item,const char* what) {
    const auto name=side::item_name(item);
    if(s.inventory.add(item,1)) { side::send_inventory(peer,s); log(printable(s.name)+" "+what+" "+name+" in "+travel::world()); }
    else { side::give(peer,s,item,1); log(printable(s.name)+" "+what+" "+name+" in "+travel::world()+" (dropped)"); }
}
// AttemptToWin @00634ac0. Not sent: ThrowItemAtPlayerFromPosition (no known
// 5.63 packet), quest progress type 24. The win counts as 40 zombie kills during
// the Pandemic (chemsynth_zombie_kills, AH_Zombie::KillOccurred).
inline void pandemic_kills(int n);                                   // zombies.hpp
inline bool attempt_to_win(ENetPeer* peer,Session& s,const std::string& world) {
    auto& m=running.at(world);
    if(!solved(load(room().game,m.processor))) return false;
    const bool zombies=holidays::active(holidays::zombie);
    auto rnd=[](int n) { return side::random(n); };
    if(zombies) pandemic_kills(40);
    const auto item=prize(zombies,rnd);
    give_prize(peer,s,item,"chemsynth");
    side::bubble(peer,s.id,win_text(side::item_name(item),zombies));
    life_goals::earn(peer,s,24,1); // Chemsynth::AttemptToWin: EarnQuestProgress(0x18, 1)
    std::vector<std::string> lines;
    if(daily_bonus::earn(s,bonus_index,lines)) {
        for(const auto& line:lines) say(peer,line);
        const auto bonus=prize(holidays::active(holidays::zombie),rnd);
        give_prize(peer,s,bonus,"chemsynth bonus");
        side::bubble(peer,s.id,bonus_text(side::item_name(bonus)));
    }
    side::sfx(peer,"audio/piano_nice.wav");
    if(m.challenger && m.challenger==s.user_id()) crafting::score(peer,s,conundrum,challenge_points(m.uses));
    shutdown(world);
    return true;
}

inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(x<0 || x>=100 || y<0 || y>=60) return false;
    const auto world=travel::world();
    auto& g=room().game;
    const auto tile=size_t(y*100+x);
    // OnWrench @00631ca0 (ClientDialog dispatches tile 0x114e here).
    if(item==32 && g.foreground[tile]==processor) {
        if(!g.can_edit(tile,int32_t(s.user_id()))) return true;
        int row=0;
        for(int k=1;k<=11 && is_tank(g,x+k,y);++k) ++row;
        if(row!=10) { side::bubble(peer,s.id,"The Chemsynth can't function without exactly 10 Chemsynth Tanks connected in a straight line to its right."); return true; }
        const auto m=running.find(world);
        const int state=m==running.end()?-1:(m->second.processor==tile?1:0);
        social::dialog(peer,wrench_dialog(x,y,state,state>0?percent(load(g,tile)):0));
        return true;
    }
    // OnUseDevice @00635b00.
    if(!is_tool(item) || !s.inventory.quantity(uint16_t(item))) return false;
    auto m=running.find(world);
    if(m==running.end()) { side::bubble(peer,s.id,"There's no Chemsynth running!"); return true; }
    if(!g.can_edit(tile,int32_t(s.user_id()))) { side::bubble(peer,s.id,"That's not your Chemsynth!"); return true; }
    const auto at=m->second.processor;
    if(!valid(g,at)) { shutdown(world); return true; }
    if(g.foreground[tile]!=tank) { side::bubble(peer,s.id,"Use that on a Chemsynth Tank!"); return true; }
    const int index=x-int(at%100)-1;
    const auto f=g.fixture_tiles.find(tile);
    if(y!=int(at/100) || index<0 || index>9 || f==g.fixture_tiles.end() || !(f->second.flags&highlight)) {
        side::bubble(peer,s.id,"Only usable on the selected Chemsynth Tank!"); return true;
    }
    auto t=load(g,at);
    const auto chem=uint16_t(t.held[size_t(index)]);
    if(chem && !s.inventory.quantity(chem)) { side::bubble(peer,s.id,"You need 1 "+side::item_name(chem)+" to do that!"); return true; }
    auto r=use_tool(item,t,index,[](int n) { return side::random(n); });
    if(!r.ok) { side::bubble(peer,s.id,r.error); return true; }
    send_effects(at,r.effects);
    store(g,at,t,r.changed);
    send_tiles(at,r.changed);
    auto& machine=m->second;
    if(s.user_id()!=machine.challenger || current_challenge()!=conundrum) machine.challenger=0;
    const bool free=s.clothing[4]==goggles && side::random(10)==0;   // Chemist's Goggles on the face
    if(!free && chem) { s.inventory.remove(chem,1); side::send_inventory(peer,s); }
    side::bubble(peer,s.id,used_text(side::item_name(uint16_t(item)),side::item_name(chem),int(s.inventory.quantity(chem)),free || !chem));
    ++machine.uses;
    room().dirty=true;
    attempt_to_win(peer,s,world);
    return true;
}

// HandleDialog @00636a70. Buttons: help, prev, next, start2, shutdown,
// shutdown2; none (the Start button) opens the confirmation page.
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    if(which!="chemsynth") return false;
    const auto xs=field(f,"tilex"), ys=field(f,"tiley");
    if(!side::digits(xs,3) || !side::digits(ys,3)) return true;
    const int x=std::stoi(xs), y=std::stoi(ys);
    if(x>=100 || y>=60) return true;
    const auto tile=size_t(y*100+x);
    auto& g=room().game;
    if(g.foreground[tile]!=processor) return true;
    const auto world=travel::world();
    const auto page_text=field(f,"page");
    const int page=(side::digits(page_text,2)?std::stoi(page_text):0)-1;
    if(!f.count("buttonClicked")) {
        std::array<unsigned,5> have{};
        for(size_t i=0;i<5;++i) have[i]=s.inventory.quantity(colours[i]);
        std::vector<std::string> missing;
        for(uint16_t id=centrifuge;id<synthetic;id+=2) if(!s.inventory.quantity(id)) missing.push_back(side::item_name(id));
        social::dialog(peer,start_dialog(x,y,have,missing));
        return true;
    }
    const auto button=field(f,"buttonClicked");
    if(button=="help") social::dialog(peer,manual(x,y,0));
    else if(button=="prev") social::dialog(peer,manual(x,y,std::max(0,page-1)));
    else if(button=="next") social::dialog(peer,manual(x,y,std::min(4,page+1)));
    else if(button=="start2") {
        if(running.count(world)) return true;
        for(auto id:colours) if(s.inventory.quantity(id)<5) { side::bubble(peer,s.id,"You don't have enough chemicals!"); return true; }
        for(auto id:colours) s.inventory.remove(id,5);
        side::send_inventory(peer,s);
        say(peer,"You used up `w5 Chemical R, 5 Chemical Y, 5 Chemical G, 5 Chemical B, and 5 Chemical P`` to begin Chemical Synthesis!");
        // As in the reference, the chemicals are spent even if Startup refuses.
        if(start(world,tile)) running[world].challenger=current_challenge()==conundrum?s.user_id():0;
    }
    else if(button=="shutdown") social::dialog(peer,shutdown_dialog(x,y));
    else if(button=="shutdown2") { shutdown(world); side::bubble(peer,s.id,"`4Chemical Synthesis shutdown!``"); }
    return true;
}
inline bool command(ENetPeer*,Session&,const std::string&) { return false; }
inline bool use_door(ENetPeer*,Session&,unsigned) { return false; }
inline std::string wrench_extra(const Session&,const Session&) { return ""; }
inline void on_enter(ENetPeer*,Session&) {}
inline void on_leave(ENetPeer*,Session&) {}
inline void on_death(Session&) {}
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}
// Update @00635810 every 2000 ms; an invalid layout shuts the machine down.
inline void tick(uint64_t now) {
    std::vector<std::string> worlds_now;
    for(const auto& [world,m]:running) worlds_now.push_back(world);
    for(const auto& world:worlds_now) {
        if(!worlds.rooms.count(world)) { running.erase(world); continue; }
        side::in_room(world,[&] {
            auto& m=running.at(world);
            bool empty=true;
            side::each_player([&](ENetPeer*,Session&) { empty=false; });
            if(!empty) m.empty_since=0;
            else if(!m.empty_since) m.empty_since=now;
            else if(now-m.empty_since>=drain_ms) { shutdown(world); return; }
            if(now<=m.moved_at+step_ms) return;
            auto& g=room().game;
            if(!valid(g,m.processor)) { shutdown(world); return; }
            m.moved_at=now;
            auto t=load(g,m.processor);
            const auto changed=step(t,m.reverse);
            for(int k:changed) set_flag(g,m.processor+1+size_t(k),t.lit[size_t(k)]);
            send_tiles(m.processor,changed);
        });
    }
}

inline void self_test() {
    auto check=[](bool ok,const char* what) { if(!ok) throw std::runtime_error(std::string("chemsynth: ")+what); };
    check(cycle(chem_r)==chem_y && cycle(chem_y)==chem_g && cycle(chem_g)==chem_b && cycle(chem_b)==chem_p
          && cycle(chem_p)==chem_r && cycle(1)==0,"ColorCycle");
    check(solvent_colour(0)==914 && solvent_colour(1)==916 && solvent_colour(4)==924,"solvent colours");
    check(challenge_points(0)==100 && challenge_points(45)==10 && challenge_points(60)==10 && challenge_points(10)==80,"challenge points");
    // Prize table: the first roll wins Chainlink Fence, the last the Zombie Hound.
    check(weighted([](int){ return 0; })==4492 && weighted([](int n){ return n-1; })==4478,"prize weights");
    check(prize(false,[](int){ return 0; })==synthetic,"normal prize");
    // Startup: lights on 0 and 5, target differs from held.
    int calls=0;
    auto t=startup([&](int,int){ return (calls++)%3; });
    check(t.lit[0] && t.lit[5] && std::count(t.lit.begin(),t.lit.end(),true)==2,"startup lights");
    for(size_t k=0;k<10;++k) check(t.held[k] && t.target[k] && t.held[k]!=t.target[k],"startup colours");
    // Update: lights move right and wrap.
    Tanks lights; lights.lit[4]=lights.lit[9]=true;
    step(lights);
    check(lights.lit[5] && lights.lit[0] && !lights.lit[4] && !lights.lit[9],"highlight step");
    step(lights,true);
    check(lights.lit[4] && lights.lit[9],"reverse step");
    auto row=[](std::array<uint32_t,10> v) { Tanks x; x.held=v; return x; };
    const uint32_t R=chem_r,Y=chem_y,G=chem_g,B=chem_b,P=chem_p;
    // Centrifuge on index 2 swaps (1,3) and (0,4).
    auto c=row({R,Y,G,B,P,R,Y,G,B,P});
    auto r=centrifuge_on(c,2);
    check(r.ok && c.held[0]==P && c.held[4]==R && c.held[1]==B && c.held[3]==Y && c.held[2]==G,"centrifuge");
    check(!centrifuge_on(c,0).ok && centrifuge_on(c,0).error=="Need tanks to the left to spin!"
          && centrifuge_on(c,9).error=="Need tanks to the right to spin!","centrifuge limits");
    // Centrifuge on 7 swaps only the pairs that exist on the right.
    c=row({R,R,R,R,R,Y,G,B,P,G}); r=centrifuge_on(c,7);
    check(c.held[6]==P && c.held[8]==G && c.held[5]==G && c.held[9]==Y && r.effects.size()==4,"centrifuge right edge");
    // Catalyst on a run of three greens turns them blue.
    c=row({R,G,G,G,Y,R,R,R,R,R}); r=catalyst_on(c,2);
    check(c.held[1]==B && c.held[2]==B && c.held[3]==B && c.held[0]==R && c.held[4]==Y && r.changed.size()==3,"catalyst flood");
    c=row({P,Y,Y,Y,Y,Y,Y,Y,Y,Y}); catalyst_on(c,0);
    check(c.held[0]==R && c.held[1]==Y,"catalyst wraps P to R");
    // Replicator copies right and dumps the last tank.
    c=row({R,Y,G,B,P,R,Y,G,B,P}); replicator_on(c,3);
    check(c.held[3]==B && c.held[4]==B && c.held[5]==P && c.held[9]==B,"replicator");
    check(replicator_on(c,9).error=="No room to replicate!","replicator limit");
    // Stirrer swaps the neighbours.
    c=row({R,Y,G,B,P,R,Y,G,B,P}); stirrer_on(c,1);
    check(c.held[0]==G && c.held[2]==R && c.held[1]==Y,"stirrer");
    check(stirrer_on(c,0).error=="No tank to the left to stir!" && stirrer_on(c,9).error=="No tank to the right to stir!","stirrer limits");
    // Solvent closes the gap and fills the last tank.
    c=row({R,Y,G,B,P,R,Y,G,B,P}); solvent_on(c,2,[](int){ return 4; });
    check(c.held[2]==B && c.held[8]==P && c.held[9]==Y && c.held[1]==Y,"solvent");
    // Win and progress.
    Tanks w; w.held={R,R,R,R,R,R,R,R,R,R}; w.target=w.held;
    check(solved(w) && percent(w)==100,"solved");
    w.target[3]=Y; check(!solved(w) && percent(w)==90,"progress");
    // Dialog text.
    check(wrench_dialog(5,6,-1,0).find("end_dialog|chemsynth|Exit|Start|")!=std::string::npos
          && wrench_dialog(5,6,1,40).find("40% complete.")!=std::string::npos
          && wrench_dialog(5,6,0,0).find("A different Chemsynth")!=std::string::npos,"wrench dialog");
    check(manual(1,2,0).find("embed_data|page|1")!=std::string::npos && manual(1,2,0).find("prev")==std::string::npos
          && manual(1,2,4).find("next|")==std::string::npos && manual(1,2,2).find("|left|4434|")!=std::string::npos,"manual pages");
    const auto confirm=start_dialog(1,2,{4,50,50,50,50},{"Chemsynth Stirrer"});
    check(confirm.find("`4Error")!=std::string::npos && confirm.find("start2")==std::string::npos
          && confirm.find("lacking: Chemsynth Stirrer -")!=std::string::npos,"start dialog error");
    check(start_dialog(1,2,{20,50,50,50,50},{}).find("`9Warning: We recommend")!=std::string::npos,"start dialog warning");
    check(used_text("Chemsynth Catalyst","Chemical R",9,false)=="Used `2Chemsynth Catalyst`` (used up 1 Chemical R, 9 remaining)"
          && used_text("Chemsynth Catalyst","",0,true)=="Used `2Chemsynth Catalyst`` (No cost)","used text");
    // Tile extra layout: kind 53, target then held.
    gameplay::World g;
    g.foreground.assign(6000,0); g.background.assign(6000,0);
    const size_t at=size_t(10*100+20);
    g.foreground[at]=processor;
    for(size_t k=1;k<=10;++k) g.foreground[at+k]=tank;
    check(valid(g,at),"valid layout");
    g.foreground[at+11]=tank; check(!valid(g,at),"eleventh tank");
    g.foreground[at+11]=0; g.foreground[at+4]=0; check(!valid(g,at),"gap");
    g.foreground[at+4]=tank;
    write_tank(g,at+1,Y,R,true);
    const auto& e=g.fixture_tiles.at(at+1);
    check(e.extra.size()==9 && e.extra[0]==53 && wire::at32(e.extra.data()+1)==Y && wire::at32(e.extra.data()+5)==R
          && (e.flags&0x41)==0x41,"tank extra");
    check(read_tank(g,at+1)==std::make_pair(uint32_t(Y),uint32_t(R)) && load(g,at).lit[0],"tank read back");
}
} // namespace chemsynth
