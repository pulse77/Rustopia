// SPDX-License-Identifier: MIT
#pragma once
// Crimes in Progress and their card battles, the network part:
// ClientDialog::OnPunchBurglar @00667210, NextSuperheroDialog @00667c60,
// HandleCrimeEdit @006688b0, ClientSuperhero::SelectCards @007a9330,
// ClaimTile @007a5770, Cancel @007a5610, AwardPrizes @007b0180 and
// SuperVillainCrime @007bc070. The battle itself is superhero_battle.hpp.
#include "superhero_battle.hpp"

namespace superhero {
using namespace side_hooks;
constexpr uint16_t henchman=2380, blanket_cape=2982, gems=112, edamame=3910, tree_decorations=3204, crown_logo=3132;
constexpr uint16_t mod_reward=178;                                   // +50 gems for a win
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {2292,"Superpower - Heat Vision"},{2304,"Superpower - Death Ray"},{2308,"Superpower - Ice Shards"},{2320,"Superpower - Super Strength"},
    {2332,"Superpower - Shocking Fist"},{2330,"Superpower - g-Virus"},{2446,"Superpower - Lucky Shot"},{2518,"Superpower - Egg Shield"},
    {2628,"Superpower - Atomic Backbreaker"},{2726,"Superpower - Pineapple Spear"},{3148,"Cosmic Power - Comet Strike"},
    {3150,"Cosmic Power - Star Burst"},{3152,"Cosmic Power - Lunar Barrier"},{3154,"Cosmic Power - Nebula Gas"},
    {3842,"Cosmic Power - Life Harvest"},{4696,"Superpower - Alien Egg"},{2344,"Villain Portrait - The Firebug"},
    {2368,"Villain Portrait - Devil Ham"},{4694,"Villain Portrait - H.R. Geiger"},{2982,"Blanket Cape"},{2380,"Henchman"},
    {3182,"Blade Fragment"},{3542,"Hero Portrait - Buddy"},{3818,"Portrait"},{3910,"Code Block: Edamame"},{3132,"Super Logo - Crown"},
    {2376,"Super Logo - RTSoft"},{2374,"Super Logo - Yerfdog"},{2372,"Super Logo - Z"},{2370,"Super Logo - ?"},{2378,"Super Logo - D"},
    {5122,"Cloud Rabbit"}};

// --------------------------------------------------------------- the crime
// GetRandomSuperVillainDef @007a51d0: ordinary villains, or the holiday's own.
inline int random_villain() {
    for(;;) { const int v=side::random(villain_count); if(!villains[v].holiday || villains[v].holiday==holidays::legacy) return v; }
}
template<size_t N> inline std::string pick(std::mt19937& r,const char* const (&list)[N]) { return list[r()%N]; }
inline std::string bank(std::mt19937& r) {                           // BankName @007b7330
    static const char* const first[]={"Federal","Growtopian","Reserve","High-Security","United","Deposit","International","Swiss"};
    static const char* const second[]={"Credit","Bank","Credit Union","Storehouse","Treasury"};
    const auto a=pick(r,first), b=pick(r,second), c=pick(r,first);
    return r()%2?a+" "+b:a+" "+c+" "+b;
}
inline std::string loot(std::mt19937& r) {                           // ThingToSteal @007b8030
    static const char* const amount[]={"millions of","thousands of","hundreds of","a few","one or two","some","tons of"};
    static const char* const what[]={"gems","stocks and bonds","coins","donuts","candy","puppies","kitties","toasters","gold bars","jewelry","documents",
        "personal data","paintings","vases","artifacts","antiques","jewels","Growtokens","seeds","hamburgers"};
    static const char* const kind[]={"valuable","golden","silver","priceless","vital","tasty","expensive","treasured","heirloom","high-end","radioactive"};
    std::string out;
    if(r()%2) out+=pick(r,amount)+" ";
    if(r()%2) out+=pick(r,kind)+" ";
    return out+pick(r,what);
}
inline std::string people(std::mt19937& r) {                         // PersonToRob @007ba030
    static const char* const who[]={"ladies","children","Growtopians","people","woodland creatures","babies","kittens","puppies","boys","dinosaurs",
        "pro wrestlers","game developers","players","CEOs","businesspeople","students","royalty","players"};
    static const char* const kind[]={"old","elderly","helpless","young","innocent","mutant","clueless","unaware","confused","wealthy","rich","well-to-do",
        "furious","indignant","unfortunate","tiny","little","angry","huge"};
    std::string out;
    if(r()%2) out+=pick(r,kind)+" ";
    if(!(r()%4)) out+=pick(r,kind)+" ";
    return out+pick(r,who);
}
inline std::string crime_text(uint32_t seed) {
    std::mt19937 r(seed);
    auto scam=[&] { const auto who=people(r); return " is scamming "+side::item_name(uint16_t(2+2*(r()%1500)))+" from "+who; };
    switch(r()%10) {
        case 0: return " is stealing candy from babies.";
        case 1: return " is robbing the "+bank(r)+".";
        case 2: { const auto b=bank(r); return " is stealing "+loot(r)+" from the "+b+"."; }
        case 3: { const auto p=people(r); return " is stealing "+loot(r)+" from "+p+"."; }
        case 4: return " is hacking Growtopia's servers!";
        case 5: return scam()+".";
        case 6: return scam()+" in drop games.";
        case 7: return " is running drop games.";
        case 8: return " is vandalizing "+people(r)+"' worlds.";
        default: return " is poking fun at "+people(r)+" relentlessly.";
    }
}
inline int villain_at(size_t tile) {
    const auto& g=room().game;
    if(g.foreground[tile]!=side::crime_block) return -1;
    const auto f=g.fixture_tiles.find(tile);
    if(f==g.fixture_tiles.end() || f->second.extra.size()<8 || f->second.extra[0]!=21) return -1;
    const int v=f->second.extra.back();
    return v<villain_count?v:-1;
}
// [I] The reference keeps a seed in the tile; here the place and villain seed it.
inline std::string crime_line(size_t tile) {
    const int v=villain_at(tile);
    return v<0?"":villain_name(v)+crime_text(uint32_t(tile*31+unsigned(v)*7919+std::hash<std::string>{}(travel::world())%65521));
}
inline wire::Bytes crime() { const int v=random_villain(); return side::crime_extra(villain_name(v),uint8_t(v)); }

// --------------------------------------------------------------- fighting
struct Fight { std::string world; size_t tile=SIZE_MAX; Battle battle; };
inline std::map<uint32_t,Fight> fights;                              // GameClient+0x688, by connection
inline void stop_music(ENetPeer* peer) { send_text(peer,3,"action|play_music\nfile|stop\nDelayMS|0"); } // GameClient::StopMusic @00516c90
inline void cancel(ENetPeer* peer,Session& s) {                      // Cancel
    const auto i=fights.find(s.id);
    if(i==fights.end()) return;
    const auto f=i->second; fights.erase(i);
    if(f.battle.phase!=Stage::choosing) stop_music(peer);
    if(f.battle.combo!=5 || f.world!=travel::world()) return;
    side::bubble(peer,s.id,"You accidentally bumped the villain as you ran away, and they dropped something!");
    gameplay::Result r; room().game.spawn_scattered(r,int(f.tile%100),int(f.tile/100),edamame,1);
    for(const auto& p:r.packets) side::world_packet(p);
}
inline Session* owner_of(size_t tile,const Session& except) {
    Session* out=nullptr;
    side::each_player([&](ENetPeer*,Session& o) {
        const auto f=fights.find(o.id);
        if(&o!=&except && f!=fights.end() && f->second.tile==tile && f->second.world==travel::world()) out=&o;
    });
    return out;
}
inline std::string head(const char* title,uint16_t icon,size_t tile,int state) {
    return std::string("set_default_color|`o\nadd_label_with_icon|big|`w")+title+"``|left|"+n(icon)+"|\nembed_data|tilex|"+n(int(tile%100))
        +"\nembed_data|tiley|"+n(int(tile/100))+"\nembed_data|state|"+n(state)+"|\n";
}
inline std::string card_select(const Session& s) {                   // GenerateCardSelect @007a8510
    std::string out, widest; int kinds=0;
    for(const auto& c:cards) if(c.item && s.inventory.quantity(c.item)) {
        ++kinds;
        if(std::string(c.name).size()>widest.size()) widest=c.name;
        // The 5.63 fields: name, label, style, icon, count, checked.
        out+="add_checkicon|c"+n(c.item)+"|"+Battle::card_name(c)+"||"+n(c.item)+"||0|\n";
    }
    if(kinds<5) return "";
    return "text_scaling_string|"+widest+"|\n"+out+"max_checks|5|\nadd_button_with_icon||END_LIST|noflags|0||\nadd_spacer|small|\n";
}
inline bool punch_crime(ENetPeer* peer,Session& s,size_t tile) {     // OnPunchBurglar
    const int v=villain_at(tile);
    if(v<0) return false;
    auto text=head("Crime in Progress",villains[v].item,tile,0)+"add_textbox|"+crime_line(tile)+"|left|\nadd_smalltext|Threat Level: "+rank(v)+"|left|\n";
    if(const auto* other=owner_of(tile,s)) {
        social::dialog(peer,text+"add_textbox|But `w"+other->name+"`` has this criminal under control!|left|\nend_dialog|crime_edit|Away!||\n");
        return true;
    }
    cancel(peer,s);
    Fight f; f.world=travel::world(); f.tile=tile; fights[s.id]=f;
    const auto select=card_select(s);
    const std::string rules="add_button|rules|`8Game Rules``|noflags|0|0|\n";
    text+=select.empty()?"add_textbox|You need at least 5 different Superpower Cards to fight crime! Looks like this perp is gonna walk.|left|\n"+rules+"end_dialog|crime_edit|Run away!||\n"
        :"add_textbox|Select 5 Superpowers you will use to defeat this villain! Whether you win or lose, you will lose all 5 cards.|left|\n"+select+rules+"end_dialog|crime_edit|Run away!|Battle!|\n";
    social::dialog(peer,text);
    return true;
}
inline std::string rules_dialog(size_t tile) {                       // RenderRules @007abc90
    return head("Crimefighting Rules",henchman,tile,99)
        +line("Select 5 Superpower Cards to begin the game. Each villain has their own hand of 5 cards (though unlike you, they may have multiple copies of the same card!). Learn what each villain uses, so you know the best cards to counter theirs!")
        +line("Each turn, you simply choose one of your cards to play. You'll have to read the `wINFO`` on the card items to know what each card does. You can't check it during the game! Cards can never be played twice in a row, so they will be disabled for 1 turn after use. Your card and your opponent's card take effect simultaneously.  However, if you play the right type of card, you will cancel out your opponent's card! Remember this chart:")
        +"add_image_button||interface/large/super_elements.rttex|center|||\n"
        +line("It's like Rock, Paper, Scissors, but with a fourth item. A lemur perhaps. If you play a `2Muscle`` card, and your opponent plays a `9Lightning`` card, your card is the only one that has any effect this turn! If you play `9Lightning`` and your opponent plays `4Fire``, both cards take effect, because those two elements do not directly interact. So always try to play the element that will beat what your opponent plays. It'll be like they never even get a turn!")
        +line("The goal is to reduce your opponent's Life to zero.  Do that, and you'll win a prize!  But whether you win or lose, or even if you run away mid-fight, the 5 cards you played the game with will be used up. So go out, find some cards, and fight some crime!")
        +"end_dialog|crime_edit||Back|\n";
}
using Prizes=std::vector<std::pair<uint16_t,int>>;
inline Prizes prize_list(const Battle& b) {                          // the CWeightRand of AwardPrizes
    Prizes out={{villains[b.villain].item,100}};
    for(const auto& c:b.foe.hand) out.emplace_back(c.item,20);
    for(auto p:{std::pair<uint16_t,int>{3182,5},{3542,5},{3818,20}}) out.push_back(p);
    auto range=[&](int from,int to,int weight,int step=2) { for(int i=from;i<=to;i+=step) out.emplace_back(uint16_t(i),weight); };
    switch(b.villain) {
        case 13: range(2424,2442,20); out.insert(out.end(),{{2444,50},{2482,50}}); break;
        case 14: range(2524,2542,20); out.insert(out.end(),{{2522,50},{2510,50}}); break;
        case 15: for(int i:{2598,2600,2602,2606,2608,2610,2614,2616,2618,2622,2624}) out.emplace_back(uint16_t(i),20); out.emplace_back(4730,15); break;
        case 16: range(2764,2782,20); out.insert(out.end(),{{2784,50},{2736,50},{4754,50}}); break;
        case 17: range(3844,3862,20); out.insert(out.end(),{{3864,50},{3866,50},{5120,20},{5122,10},{5094,30}}); break;
        case 18: out.insert(out.end(),{{4686,20},{4684,20},{4690,20},{4688,10},{4692,20},{4676,80},{4678,80},{4682,80},{4680,80}}); break;
        default: for(int i=2082;i<=2192;i+=12) { out.emplace_back(uint16_t(i),10); out.emplace_back(uint16_t(i+2),10); }
    }
    if(b.villain>=8) out.emplace_back(blanket_cape,1);               // rank "Supervillain", AwardPrizes @007b04c9
    out.emplace_back(gems,50);
    static const std::map<int,uint16_t> logos={{11,2376},{12,2374},{10,2372},{8,2370},{9,2378}};
    if(const auto l=logos.find(b.villain);l!=logos.end()) out.emplace_back(l->second,50);
    return out;
}
inline uint16_t draw(const Prizes& list) {
    int total=0; for(const auto& p:list) total+=p.second;
    int roll=side::random(total);
    for(const auto& [item,weight]:list) if((roll-=weight)<0) return item;
    return list[0].first;
}
inline std::string award(ENetPeer* peer,Session& s,const Battle& b,size_t tile) { // AwardPrizes; returns the dialog line
    auto got=[&](uint8_t id,int64_t value,bool max) { achievements::announce(peer,s,achievements::credit(s.progress,id,value,max)); };
    for(uint8_t id:{85,86}) got(id,1,false);                         // AchievementEvent 0x10
    if(b.villain==11 || b.villain==12) {                             // GetCreditBitwise(87): both needed
        const auto have=s.progress.achievements.at(87); const int bit=b.villain==11?1:2;
        if(have>=0 && !(have&bit)) got(87,bit,false);
    }
    static const std::map<int,uint8_t> holiday_wins={{13,88},{14,89},{15,93},{16,95}};
    if(const auto h=holiday_wins.find(b.villain);h!=holiday_wins.end()) got(h->second,1,true);
    if(b.villain>=8) crafting::score(peer,s,3,std::max(1,50-b.turns));
    const auto list=prize_list(b);
    const int size=b.villain<4?0:b.villain<8?1:2, amount=size==0?100:size==1?200:500;
    life_goals::earn(peer,s,11,1);                                   // EarnQuestProgress(0xb, 1)
    gain_xp(peer,s,unsigned(amount));
    std::string earned="You earned "+n(amount)+" XP";
    if(holidays::legacy==9) {
        crafting::score(peer,s,8,size+1);
        side::give_or_drop(peer,s,tree_decorations,unsigned(size+1));
        earned+=size?" and "+n(size+1)+" `2Tree Decorations``":" and a `2Tree Decoration``";
    }
    say(peer,earned+".");
    auto take=[&](uint16_t item) {
        if(item==gems) { side::add_gems(peer,s,unsigned(amount)); return; }
        side::give_or_drop(peer,s,item);
        if(item==blanket_cape) quests::epic(peer,s,13);
    };
    const auto prize=draw(list); take(prize);
    std::string text=prize==gems?"The Mayor of Growtopia has awarded you a bounty of "+n(amount)+" Gems!":"You collected a `w"+side::item_name(prize)+"``!";
    std::string console=prize==gems?"You received a reward of "+n(amount)+" Gems for taking down "+b.foe.name+"!":text;
    std::vector<std::string> lines;
    if(daily_bonus::earn(s,4,lines)) {
        for(const auto& l:lines) say(peer,l);
        const auto more=draw(list); take(more);
        const auto bonus=more==gems?" `8Bonus: ``"+n(amount)+" Gems!":" `8Bonus:`` `w"+side::item_name(more)+"``!";
        text+=bonus; console+=bonus;
    }
    if(playmod_manager::has(s,mod_reward)) {
        side::add_gems(peer,s,50); text+=" (+50 Gems)"; console+=" (+50 Gems)";
        side::world_packet(side::throw_from_position(s.id,side::centre(tile),gems,1,500));
    }
    say(peer,console);
    log("CRIME "+printable(s.name)+" beat "+villains[b.villain].name+" in "+travel::world()+", won "+n(prize));
    return text;
}
inline void shout(const Session& s,const std::string& text) { side::console_and_bubble(s,text,text); }
inline void next_screen(ENetPeer* peer,Session& s) {                 // NextSuperheroDialog
    auto& f=fights.at(s.id); auto& b=f.battle; const auto tile=f.tile;
    auto text=head("Fighting Crime",villains[b.villain].item,tile,b.phase==Stage::won?2:b.phase==Stage::lost?3:1)+b.news()
        +Battle::status_text(b.me)+Battle::status_text(b.foe)+"add_spacer|small|\n";
    if(b.phase==Stage::won) {
        text+="end_dialog|crime_edit|Victory!||\n";
        side::clear_tile(tile); side::publish(tile); { const auto at=side::centre(tile); side::smoke_poof(at.x,at.y); }
    } else if(b.phase==Stage::lost) text+="end_dialog|crime_edit|You are defeated.||\n";
    else text+=b.options()+"end_dialog|crime_edit|Run away!||\n";
    social::dialog(peer,text);
    if(b.phase!=Stage::fighting) { stop_music(peer); fights.erase(s.id); }
}
inline void play(ENetPeer* peer,Session& s,int card) {               // one turn and what follows it
    auto& f=fights.at(s.id); auto& b=f.battle;
    int index=-1;
    if(card) { for(int i=0;i<5;++i) if(b.me.hand[size_t(i)].item==card) index=i; if(index<0) return; }
    if(!b.turn(index)) return;
    if(b.phase==Stage::lost) shout(s,b.foe.life<1?"`8"+b.me.name+" and "+b.foe.name+" knocked each other out!``":"`8"+b.foe.name+" crushed "+b.me.name+"!``");
    if(b.phase==Stage::won) {
        b.results+="add_textbox|`8"+award(peer,s,b,f.tile)+"``|left|\n";
        if(!side::random(4)) {
            b.results+="add_textbox|`8You also captured a `wHenchman``!|left|\n";
            side::give_or_drop(peer,s,henchman); say(peer,"You captured a `wHenchman``!");
        }
        shout(s,"`8"+b.me.name+" defeated "+b.foe.name+"!``");
    }
    next_screen(peer,s);
}

// ------------------------------------------------------------------ hooks
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if((item!=18 && item!=32) || x<0 || y<0 || x>=100 || y>=60 || !within_reach(s,x,y)) return false;
    return punch_crime(peer,s,size_t(y*100+x));
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const Fields& f) { // HandleCrimeEdit
    if(which!="crime_edit") return false;
    auto get=[&](const std::string& k) { const auto i=f.find(k); return i==f.end()?std::string():i->second; };
    auto num=[&](const std::string& k) { const auto v=get(k); return !v.empty() && v.size()<6 && v.find_first_not_of("0123456789")==std::string::npos?std::stoi(v):-1; };
    const int x=num("tilex"), y=num("tiley"), state=num("state");
    if(x<0 || y<0 || x>=100 || y>=60 || state<0 || state==2 || state==3) return true;
    const auto tile=size_t(y*100+x); const auto button=get("buttonClicked");
    if(villain_at(tile)<0) { if(state) side::bubble(peer,s.id,"Huh? The criminal has escaped!"); return true; }
    const auto i=fights.find(s.id);
    if(i==fights.end() || i->second.tile!=tile || i->second.world!=travel::world()) {
        if(state) side::bubble(peer,s.id,"Someone else is fighting that criminal!");
        return true;
    }
    auto& b=i->second.battle;
    if(button=="rules") { social::dialog(peer,rules_dialog(tile)); return true; }
    if(button=="button_cancel" || button=="cancel") { cancel(peer,s); return true; }
    if(b.phase==Stage::fighting) {
        const bool card=button.size()>1 && button.size()<6 && button[0]=='c' && button.find_first_not_of("0123456789",1)==std::string::npos;
        if(!card && button!="passturn") cancel(peer,s);              // Run away!
        else play(peer,s,card?std::stoi(button.substr(1)):0);
        return true;
    }
    if(state==99) { punch_crime(peer,s,tile); return true; }
    if(state) return true;
    std::array<int,5> picks{}; size_t count=0;                       // SelectCards
    for(int c=1;c<card_count && count<5;++c) if(num("c"+n(cards[c].item))==1 && s.inventory.quantity(cards[c].item)) picks[count++]=c;
    if(count<5) { call(peer,{V::str("OnTextOverlay"),V::str("You need to select 5 Superpower Cards!")}); punch_crime(peer,s,tile); return true; }
    std::string spent="You spent 5 cards: ";
    for(size_t c=0;c<5;++c) { s.inventory.remove(cards[picks[c]].item,1); spent+=(c==4?"and ":"")+Battle::card_name(cards[picks[c]])+(c<4?", ":""); }
    side::send_inventory(peer,s); say(peer,spent);
    b.begin(villain_at(tile),"`w"+s.name+"``",picks,s.clothing[8]==crown_logo?10:8);
    b.combo=tile==99?1:0;                                            // the crime in the top right corner
    send_text(peer,3,"action|play_music\nfile|audio/mp3/get_ready.mp3\ndelayMS|0");
    next_screen(peer,s);
    return true;
}
inline void on_leave(ENetPeer* peer,Session& s) { if(fights.count(s.id)) cancel(peer,s); }

inline void self_test() {
    using side::expect;
    const auto keep=fights;
    {
        expect(compare(muscle,lightning)==1 && compare(fire,muscle)==1 && compare(lightning,ice)==1 && compare(ice,fire)==1
            && compare(fire,lightning)==0 && compare(muscle,fire)==-1 && compare(cosmic,fire)==0,"element circle");
        auto fresh=[&](std::array<int,5> mine,int foe_card) {
            Battle b; b.begin(2,"Me",mine,8); b.foe.hand[0]=Battle::held(foe_card); b.planned=0; return b;
        };
        auto b=fresh({1,2,3,4,5},11);                                // Heat Vision counters Super Strength
        expect(b.turn(0) && b.me.life==8 && b.foe.life==7 && !b.usable(b.me,0) && b.usable(b.me,1),"counter and one turn of rest");
        b=fresh({2,1,3,4,5},11); b.turn(0); expect(b.foe.life==6,"Incinerate hits harder on a counter");
        b=fresh({7,1,2,4,5},1); b.turn(0); expect(b.foe.find(frozen) && b.foe.life==8 && b.me.life==8,"Frost Breath freezes for the next turn");
        b.planned=-1; expect(b.choose(-1)<0 || b.foe.hand[size_t(b.choose(-1))].element==fire,"frozen foes play only fire");
        b=fresh({14,1,2,4,5},1); b.turn(0); expect(b.foe.life==8,"Crush needs a counter");
        b=fresh({8,1,2,4,5},11); b.turn(0); expect(b.me.life==8 && !b.me.find(barrier),"Ice Barrier blocks once");
        b=fresh({8,1,2,4,5},16); b.me.life=1; b.turn(0); expect(b.foe.life==8 && b.me.life==0 && b.phase==Stage::lost,"lightning goes through ice");
        b=fresh({22,1,2,4,5},16); b.turn(0); b.planned=1; b.foe.hand[1]=Battle::held(16); b.turn(-1);
        expect(b.me.life==8 && b.foe.life<8,"zombies guard and bite");
        b=fresh({10,1,2,4,5},21); b.turn(0); expect(b.foe.life==4 && b.me.life==8,"Frozen Mirror returns a fire card");
        b=fresh({24,1,2,4,5},7); for(int i=0;i<6 && b.phase==Stage::fighting;++i) { b.planned=1; b.foe.hand[1]=Battle::held(13); b.turn(i%2?-1:0); }
        expect(b.phase==Stage::won,"three warnings are a ban");
        for(int round=0;round<300;++round) {                         // no battle runs into an invalid state
            Battle r; r.begin(side::random(villain_count),"Me",{1+side::random(34),1+side::random(34),1+side::random(34),1+side::random(34),1+side::random(34)},8);
            for(int t=0;t<200 && r.phase==Stage::fighting;++t) { r.options(); int p=side::random(6)-1; if(p>=0 && !r.usable(r.me,p)) p=-1; r.turn(p); }
            expect(r.me.life>=0 && r.foe.life>=0 && r.me.life<=8,"life stays in range");
        }
    }
    {
        side::TestWorld t("CRIMETEST");
        Session s,o; auto* p=t.add(s,731,"Hero",20,20); auto* q=t.add(o,732,"Late",21,20);
        const size_t tile=20*100+21;
        side::set_tile(tile,side::crime_block,side::crime_extra(villain_name(0),0));
        tile_action(p,s,18,21,20); expect(t.sent("You need at least 5 different Superpower Cards"),"cards needed");
        tile_action(q,o,18,21,20); expect(t.sent("has this criminal under control!"),"one hero at a time");
        Fields f{{"tilex","21"},{"tiley","20"},{"state","0"},{"buttonClicked",""}};
        for(int i:{1,6,11,16,21}) { s.inventory.add(cards[i].item,1); f["c"+n(cards[i].item)]="1"; }
        tile_action(p,s,18,21,20); handle_text(p,s,"crime_edit",f);
        expect(fights.count(s.id) && fights[s.id].battle.phase==Stage::fighting && !s.inventory.quantity(2292),"battle starts and takes the cards");
        fights[s.id].battle.foe.life=1; fights[s.id].battle.foe.hand[0]=Battle::held(11); fights[s.id].battle.planned=0;
        handle_text(p,s,"crime_edit",{{"tilex","21"},{"tiley","20"},{"state","1"},{"buttonClicked","c2292"}});
        expect(t.sent("You have defeated") && !room().game.foreground[tile] && !fights.count(s.id),"victory clears the crime");
    }
    fights=keep;
}
} // namespace superhero
