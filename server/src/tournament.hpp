// SPDX-License-Identifier: MIT
#pragma once
// Grand Tournament (auto-holiday 4): AH_Tournament, TournamentWorld,
// TournamentBattle, TournamentManager, the Master Peng / Tournament Banner /
// Prize Ladder / Snack Fu dialogs (ClientDialog) and the tournament parts of
// AchievementManager (extra stat 0x83). Source: references/server-binaries
// export (by_class/AH_Tournament.c, TournamentWorld.c, TournamentManager.c,
// ClientDialog.c). The holiday start/end broadcasts and the calendar
// (tournament_day_of_month|7, tournament_length|5) live in auto_holidays.hpp.
//
// The historical rating table was SQL (tourneyID, playerID, rating, battles)
// and the pools were StatsDB ints (TourneyID, LastTourneyID, TourneyPrizePool,
// LastTourneyPrizePool) kept by the master server. Here they are in memory
// only, like the accounts. Pet battles themselves belong to pet_battles.hpp:
// it reports results through pet_battle_finished() and provides the battle
// start and "ready to battle" checks through pet_hooks() below.

#include <array>

namespace tournament {
using V=wire::Variant;
// Item ids, checked by name against the 5.63 catalog.
constexpr uint16_t ticket=4224, punched=4226, token=4212, prize_ladder=4222, peng=4210, snack_fu=4228,
    banner=4238, portcullis=4240, gong=3088, leash=3552, gold_statue=4302, silver_statue=4304, jade_statue=4306;
// Playmod 168 "Dishonorable" (item 4222's playmod, playmods-store.md).
constexpr uint16_t dishonorable=168;
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {ticket,"Tournament Ticket"},{punched,"Punched Tournament Ticket"},{token,"Tourney Token"},
    {prize_ladder,"Prize Ladder"},{peng,"Master Peng"},{snack_fu,"Snack Fu"},{banner,"Tournament Banner"},
    {portcullis,"Jade Portcullis"},{gong,"Musical Gong"},{leash,"Battle Leash"},
    {gold_statue,"Golden Dragon Statue"},{silver_statue,"Silver Dragon Statue"},{jade_statue,"Jade Dragon Statue"},
    {4230,"Ramune"},{4232,"Pow Stones"},{4256,"Popcorn"},{4258,"Wasabi Peas"},{4756,"Can Of Beans"},
    {4194,"Stone Pagoda"},{4196,"Master Peng Stonework"},{4198,"Paper Wall"},{4200,"Stone Pagoda Roof Element"},
    {4202,"Decorative Roof Dragon"},{4204,"Grand Jade Platform"},{4206,"Stone Pagoda Base"},
    {4214,"Wooden Pagoda Wall"},{4216,"Wooden Pagoda Window"},{4218,"Wooden Pagoda Door"},{4220,"Wooden Pagoda Roof"},
    {4242,"Weather Machine - Pagoda"},{4244,"Non La"},{4250,"Penguin Mask"},{4252,"Mini-Peng"},
};

// Config and constants.
constexpr int day_of_month=7, length_days=5;           // tournament_day_of_month|7, tournament_length|5
constexpr bool allow_tournament=true;                  // allow_tournament|1
constexpr int start_rating=2000;                       // AttemptToJoin @008e9380
constexpr unsigned min_battles=10, page_rows=20;       // PopulatePage @008eb140
constexpr int token_limit=20;                          // PetBattleWon @008dc330 (0x14)
constexpr unsigned ticket_price=10000, pool_share=5000;// HandleMasterPeng @006b4270
constexpr uint64_t match_ms=10000, rest_ms=20000;      // TournamentWorld::Update, GetPotentialTournamentBattlers @005963f0
constexpr float door_offset=64, arena_offset=48;       // PetBattleWon (64.0f), Update (48.0f)
constexpr uint32_t ban_bit=0x1000000;                  // settings bit "tourneyban"
inline const char* const holiday_world="TOURNAMENT";   // AH_Tournament::IsHolidayWorld @008db530 (world balance set 13)

// TournamentWorld::TournamentWorld @008ddf00: the 16 hard-coded arena tiles.
inline const std::pair<int,int> arena_tiles[16]={
    {3,45},{3,49},{3,53},{18,49},{18,45},{43,41},{51,41},{50,37},{44,37},{47,33},{47,29},
    {80,49},{80,45},{95,53},{95,49},{95,45}};
// InitPrizeLadder @008e0430: 15 levels, {item A, item B, count A, count B}.
struct LadderStep { uint16_t item[2]; uint8_t count[2]; };
inline const LadderStep ladder[15]={
    {{4194,4206},{1,1}},{{4200,4202},{1,1}},{{4214,4220},{1,1}},{{4216,4218},{1,1}},{{4198,4204},{1,1}},
    {{4196,4240},{1,1}},{{4194,4206},{10,10}},{{4200,4202},{10,10}},{{4214,4220},{10,10}},{{4216,4218},{10,10}},
    {{4244,4238},{1,1}},{{4198,4204},{10,10}},{{4196,4240},{10,10}},{{4250,4238},{1,4}},{{4242,4252},{1,1}}};
constexpr int ladder_height=15;
// InitSnackList @008df3d0: {item, price} pairs; a snack's "num" is its even index.
inline const std::pair<uint16_t,unsigned> snacks[5]={{4230,500},{4232,50},{4256,100},{4258,2000},{4756,10000}};
inline uint16_t snack_item(int num) { return num>=0 && num<10 && num%2==0?snacks[num/2].first:0; }  // SnackFuItemIDByNum @008e0350
inline unsigned snack_price(int num) { return num>=0 && num<10 && num%2==0?snacks[num/2].second:0; } // SnackFuPriceByNum @008e03c0

// ---------------------------------------------------------------- state
struct Row { std::string name; int rating=start_rating; unsigned battles=0; };
struct Arena { bool busy=false; uint32_t a=0,b=0; };   // TournamentBattle @008dbc60
struct State {
    int id=0,last_id=0;                                 // TourneyID, LastTourneyID
    int pool=0,last_pool=0;                             // TourneyPrizePool, LastTourneyPrizePool
    std::map<int,std::map<std::string,Row>> rows;       // tourneyID -> player key -> row
    std::map<uint32_t,uint64_t> rested;                 // GameClient+0x820, last battle/enter tick
    std::map<std::string,int> stat;                     // extra stat 0x83: tokens*100 + level*2 + which
    std::map<std::string,int64_t> stat_day;             // DoPlayerDailyMaintIfNeeded @0052b250
    std::map<std::string,std::array<Arena,16>> arenas;  // world -> slots
    std::map<std::string,uint64_t> next_match;
    std::set<uint32_t> logged_in;
    bool was_active=false;
};
inline State& state() { static State st; return st; }
inline bool active() { return holidays::active(holidays::tournament); }
inline bool banned(const Session& s) { return moderation::bits(s)&ban_bit; }
inline Row* row(int id,const std::string& key) {
    auto t=state().rows.find(id);
    if(t==state().rows.end()) return nullptr;
    auto r=t->second.find(key);
    return r==t->second.end()?nullptr:&r->second;
}

// Hooks owned by pet_battles.hpp. ready: HasFullSetOfPets and not already in a
// battle (GetPotentialTournamentBattlers). start: GameWorld::StartPetBattle.
// Until pet_battles sets them no tournament battle is started.
struct PetHooks {
    std::function<bool(const Session&)> ready;
    std::function<void(ENetPeer*,Session&,ENetPeer*,Session&)> start;
};
inline PetHooks& pet_hooks() { static PetHooks h; return h; }

// FloatToMoney @0049ea00: thousands separated by commas.
inline std::string money(int64_t n) {
    std::string digits=std::to_string(n<0?-n:n), out;
    for(size_t i=0;i<digits.size();++i) { if(i && (digits.size()-i)%3==0) out+=','; out+=digits[i]; }
    return (n<0?"-":"")+out;
}
inline std::string header(uint16_t icon,const std::string& title,int x,int y) {
    return "set_default_color|`o\nadd_label_with_icon|big|`w"+title+"``|left|"+std::to_string(icon)
        +"|\nadd_spacer|small|\nembed_data|tilex|"+std::to_string(x)+"\nembed_data|tiley|"+std::to_string(y)+"\n";
}

// ---------------------------------------------------------------- rules
// TournamentManager::UpdateScoresFromBattle @008edbc0: Elo with base 10, scale
// 400 and K=32, rounded by +0.5 and truncated. A flee scores as a draw; a
// normal loss costs one extra point. A result below 1 keeps both ratings.
inline std::pair<int,int> update_scores(int winner,int loser,bool fled) {
    const float rw=float(winner), rl=float(loser);
    const float qw=float(std::pow(10.0,double(rw/400.f))), ql=float(std::pow(10.0,double(rl/400.f)));
    const float ew=qw/(qw+ql), el=ql/(qw+ql);
    int nw, nl;
    if(!fled) { nw=int((1.f-ew)*32.f+rw+0.5f); nl=int((0.f-el)*32.f+rl+0.5f)-1; }
    else { nw=int((0.5f-ew)*32.f+rw+0.5f); nl=int((0.5f-el)*32.f+rl+0.5f); }
    if(nw<1 || nl<1) return {winner,loser};
    return {nw,nl};
}
// PetBattleWon @008dc330: "<name>'s Tournament Rating is now <n> ([+]<delta>)".
inline std::string rating_line(const std::string& name,int before,int after) {
    return name+"'s Tournament Rating is now "+std::to_string(after)+" ("+(after>before?"+":"")+std::to_string(after-before)+")";
}
// AttemptToAwardPrize @008e70e0.
inline uint16_t trophy(int place) { return place==0?gold_statue:place<=2?silver_statue:jade_statue; }
inline int prize_gems(int last_pool,int place) { const int unit=last_pool/20; return place==0?unit*7:place==1?unit*4:place==2?unit*2:unit; }
inline std::string place_name(int place) { return place==0?"1st":place==1?"2nd":place==2?"3rd":std::to_string(place+1)+"th"; }
// AH_Tournament::TournamentDaysLeft @008db7f0.
inline int days_left(int mday) { return day_of_month+length_days-1-mday; }

// Extra stat 0x83 helpers (AchievementManager @008825e0..@00882820).
inline int tokens_today(int stat) { return stat/100; }
inline int ladder_level(int stat) { const int l=stat%100/2; return l>ladder_height?0:l; }
inline int ladder_which(int stat) { return stat%2; }
inline int ladder_up(int stat,int which) {
    int next=stat%100/2+1;
    if(stat%100/2>ladder_height) { stat=0; next=1; }
    next=std::min(next,ladder_height);
    return stat/100*100+((unsigned)which>1?0:which)+next*2;
}
inline int ladder_clear(int stat) { return stat/100*100; }

// PopulatePage @008eb140 / RankingsString @008ed260: 10+ battles, rating != 0,
// ordered by |rating|, 20 rows per page.
struct Ranked { std::string key; Row row; };
inline std::vector<Ranked> ranked(int id) {
    std::vector<Ranked> out;
    auto t=state().rows.find(id);
    if(t!=state().rows.end())
        for(const auto& [key,r]:t->second) if(r.battles>=min_battles && r.rating!=0) out.push_back({key,r});
    std::stable_sort(out.begin(),out.end(),[](const Ranked& a,const Ranked& b) { return std::abs(a.row.rating)>std::abs(b.row.rating); });
    return out;
}
inline std::string rankings(const std::vector<Ranked>& list,int& page,bool& last) {
    const int count=int(list.size());
    page=std::clamp(page,0,(count-(count>0?1:0))/int(page_rows));
    last=(page+1)*int(page_rows)>=count;
    if(list.empty()) return "add_smalltext|Nobody has battled enough yet! It takes 10 battles to be ranked.|left|\n";
    std::string out;
    for(int i=page*int(page_rows);i<count && i<(page+1)*int(page_rows);++i)
        out+="add_smalltext|"+std::to_string(i+1)+". "+list[size_t(i)].row.name+" . . . "+std::to_string(std::abs(list[size_t(i)].row.rating))+"|left|\n";
    return out;
}

// TournamentWorld::Update @008db8b0 match-making on the potential battlers
// (null = already excluded). The longest-resting player is chosen; every
// earlier "best so far" is dropped too, as in the original loop. With 8 or
// more candidates the n/2 furthest in rating are removed; the opponent is a
// random remaining one (1000 tries) that is not the same person.
struct Candidate { std::string key; int rating; uint64_t rested; bool valid=true; };
template<class Rng> inline std::optional<std::pair<size_t,size_t>> choose(std::vector<Candidate> list,Rng rnd) {
    if(list.size()<2) return std::nullopt;
    std::optional<size_t> first;
    for(size_t i=0;i<list.size();++i) {
        if(!list[i].valid) continue;
        if(!first || list[i].rested<list[*first].rested) { list[i].valid=false; first=i; }
    }
    if(!first) return std::nullopt;
    const size_t n=list.size();
    if(n>7) for(size_t k=0;k<n/2;++k) {
        std::optional<size_t> furthest; int diff=999999;
        for(size_t i=0;i<n;++i) {
            if(!list[i].valid) continue;
            const int d=std::abs(list[i].rating-list[*first].rating);
            if(!furthest || diff<d) { furthest=i; diff=d; }
        }
        if(furthest) list[*furthest].valid=false;
    }
    for(int tries=0;tries<1000;++tries) {
        const size_t pick=size_t(rnd(int(n)));
        if(pick<n && list[pick].valid && list[pick].key!=list[*first].key) return std::make_pair(*first,pick);
    }
    return std::nullopt;
}

// ---------------------------------------------------------------- dialogs
// ClientDialog::OnRequestMasterPeng @0069dad0.
struct PengView { bool banned, active, has_ticket, has_punched; int days, level; unsigned gems; };
inline std::string peng_dialog(const PengView& v,int x,int y) {
    std::string d=header(peng,side::item_name(peng),x,y);
    if(v.banned) return d+"add_textbox|Get out of here, you scummy cheater. The Grand Tournament is an honorable battle.|left|\nend_dialog|masterpeng|Bye||\n";
    d+="add_textbox|Welcome to the `9Grand Tournament``! I am Peng Nguyen, Master of the Tournament. This is the greatest gathering of `9Pet Battle`` champions in all of Growtopia!|left|\n";
    const std::string prizes="add_button|prizes|See Current Prizes|noflags|0|0|\n";
    if(!v.active) {
        d+="add_smalltext|The next Grand Tournament will be held on the "+std::to_string(day_of_month)+"th of the month. But we only sell tickets before it starts, so get yours now!|left|\n";
        d+="add_smalltext|Each ticket costs `$"+money(ticket_price)+" Gems`` and is good for unlimited pet battles during one Grand Tournament.|left|\n";
        d+="add_smalltext|You must be Level 20 to buy tickets or enter the tournament.|left|\n";
        d+="add_smalltext|During the tournament, you can battle as many times as you want. If you win, you gain points, but if you lose, you lose points (the amount varies depending on your opponent's skill). Whoever ends with the most points is the Grand Champion!|left|\n";
        d+="add_smalltext|You have `$"+money(v.gems)+"`` Gems.|left|\n"+prizes;
        if(v.gems>=ticket_price && v.level>=20 && allow_tournament) d+="add_button|buytick|Buy Ticket for `3"+money(ticket_price)+" Gems``|noflags|0|0|\n";
    } else {
        if(v.days>=0) d+="add_textbox|The tournament will end "+std::string(v.days==0?"at midnight tonight!":v.days==1?"at midnight tomorrow!":"in "+std::to_string(v.days)+" days.")+"|left|\n";
        if(!v.has_punched) {
            if(v.has_ticket) {
                d+=v.level<20?"add_smalltext|I can't punch Tournament Tickets for you unless you are at least level 20, for safety reasons.|left|\n"
                             :"add_smalltext|I see you have a Tournament Ticket. Would you like me to punch it?|left|\n";
                d+="add_smalltext|Once a ticket is punched, you can participate in the current Tournament, but the ticket will self-destruct when the Tournament ends.|left|\n";
                d+="add_smalltext|If you don't get it punched, you can save it for a future Tournament, or trade it.|left|\n";
                d+="add_smalltext|Only `4ONE`` ticket may be punched per person. If I discover that you are playing on multiple accounts in my Tournament, even if you play fairly on them all, I will ban all of your accounts from the Tournament!|left|\n";
                if(v.level>=20) d+="add_button|punch|Punch My Ticket|noflags|0|0|\n";
                d+=prizes;
            }
        } else {
            d+="add_smalltext|Looks like your ticket is already punched! If you want to participate in battles, just equip your Battle Leash and hang out in this world.|left|\n";
            d+="add_smalltext|You will be placed into battles at random. `4Don't lose your Punched Tournament Ticket!`` If you do, you can't battle again until the next Grand Tournament.|left|\n";
            d+="add_smalltext|To be eligible to win the Tournament, you need to compete in at least "+std::to_string(min_battles)+" battles, but beyond that you can do as many as you like.|left|\n"+prizes;
        }
    }
    return d+"end_dialog|masterpeng|Bye||\n";
}
// HandleMasterPeng @006b4270 "prizes".
inline std::string prizes_dialog(int pool,bool is_active,int x,int y) {
    const int unit=pool/20;
    std::string d=header(peng,"Grand Tournament Prizes",x,y);
    if(!is_active) d+="add_textbox|Prizes will increase as long as people keep buying tickets (50% of each ticket price goes into the prize pool).|left|\nadd_spacer|small|\n";
    d+="add_textbox|The `9Grand Champion`` will receive `$"+money(int64_t(unit)*7)+"`` Gems and a `9Golden Dragon Statue``.|left|\n";
    d+="add_smalltext|2nd place will receive `$"+money(int64_t(unit)*4)+"`` Gems and a `wSilver Dragon Statue``.|left|\n";
    d+="add_smalltext|3rd place will receive `$"+money(int64_t(unit)*2)+"`` Gems and a `wSilver Dragon Statue``.|left|\n";
    d+="add_smalltext|4th through 10th place each receive `$"+money(unit)+"`` Gems and a `3Jade Dragon Statue``.|left|\n";
    d+="add_spacer|small|\nadd_textbox|In addition, every time you win a battle in the Tournament (up to "+std::to_string(token_limit)
      +" wins per day), you will get one `9Tourney Token`` which can be redeemed at the `2Prize Ladder`` for fabulous prizes.|left|\n";
    d+="add_textbox|Lastly, all of the snacks from Snack Fu have a chance of containing hidden prizes!|left|\nadd_spacer|small|\n";
    return d+"add_button|main|I hope I'm in the top 10!|noflags|0|0|\nend_dialog|masterpeng|||\n";
}
inline std::string buy_dialog(bool has_ticket,unsigned gems,int x,int y) {
    std::string d=header(ticket,"Buy Tournament Ticket",x,y);
    if(has_ticket) d+="add_textbox|`9Warning: You already have a ticket. You can buy more if you want to sell them or save for later, but you only need one ticket for the entire tournament.``|left|\n";
    d+="add_textbox|Are you sure you want to spend `3"+money(ticket_price)+" Gems`` to buy a Tournament Ticket?|left|\n";
    d+="add_smalltext|You have "+std::to_string(gems)+" Gems.|left|\n";
    return d+"add_button|yesbuy|Yes please!|noflags|0|0|\nadd_button|main|No thanks|noflags|0|0|\nend_dialog|masterpeng|||\n";
}
// OnRequestTournamentBanner @0069ed00.
inline std::string banner_dialog(bool is_active,bool has_last,int x,int y) {
    std::string d=header(banner,side::item_name(banner),x,y);
    if(!is_active) d+="add_textbox|The Grand Tournament starts on the "+std::to_string(day_of_month)+"th of every month.|left|\n"
        "add_textbox|Be sure to visit `2TOURNAMENT`` to buy a ticket now, because they stop selling tickets when the Tournament begins!|left|\n";
    else d+="add_textbox|The Grand Tournament starts on the "+std::to_string(day_of_month)+"th of every month, and is currently active. Visit the world `2TOURNAMENT`` to join in the festivities!|left|\n"
        "add_button|thistourn|Show rankings in current Tournament|noflags|0|0|\n";
    if(has_last) d+="add_button|prevtourn|Show rankings in last Tournament|noflags|0|0|\n";
    return d+"end_dialog|tbanner|Cool||\n";
}
// GetTournamentPage @0069f5a0 + HandleTournamentBanner @0069fb30.
inline std::string page_dialog(bool current,int page,const std::string& body,bool last,int x,int y) {
    std::string d=header(banner,current?"Current Tournament Rankings":"Last Tournament Rankings",x,y);
    d+="embed_data|tourney|"+std::to_string(current?1:0)+"\nembed_data|page|"+std::to_string(page)+"\nadd_button|exit|Exit|noflags|0|0|\n";
    const std::string nav=std::string(page>0?"add_button|prevpg|Previous|noflags|0|0|\n":"")+(last?"":"add_button|nextpg|Next|noflags|0|0|\n");
    return d+nav+body+nav+"add_button|exit|Exit|noflags|0|0|\nend_dialog|tbanner|||\n";
}
// RequestPrizeLadder @006a0460.
inline std::string ladder_dialog(int stat,unsigned tokens,int x,int y) {
    std::string d=header(prize_ladder,side::item_name(prize_ladder),x,y);
    const std::string have="add_smalltext|You have "+std::to_string(tokens)+" Tourney Token"+(tokens!=1?"s":"")+".|left|\n";
    const std::string insert=tokens?"add_button|token|Insert a Tourney Token|noflags|0|0|\n":"";
    const int level=ladder_level(stat);
    if(!level) return d+"add_textbox|Got `2Tourney Tokens``? Stick them in the Prize Ladder!|left|\n"
        "add_smalltext|When you put in a Tourney Token, there are 3 equally possible outcomes: two different fabulous prizes, or the dreaded third prize of losing all the tokens you've put in.|left|\n"
        "add_smalltext|Each level of the ladder has better prizes than the previous level, but there's always a chance you'll lose all the tokens you put in. How far will you push your luck?|left|\n"
        "add_smalltext|You can quit and collect your prize at any point, or keep putting in tokens. Will you reach the fabled 15th Level?|left|\n"
        +have+insert+"end_dialog|przladder|Exit||\n";
    const auto& step=ladder[level-1];
    const int which=ladder_which(stat), count=step.count[which];
    d+="add_textbox|You are at `9Prize Level "+std::to_string(level)+"``!|left|\n";
    d+="add_textbox|Your current prize is `2"+std::to_string(count)+" "+side::item_name(step.item[which])+(count>1?"s":"")+"``.|left|\n";
    if(level<ladder_height) d+="add_smalltext|You can either take your prize, or put in another `2Tourney Token`` to move up to the next Prize Level, hoping for something better.|left|\n"
        "add_smalltext|There are 2 different prizes you might get at each level, but the real risk is the third option... There's a 1/3 chance that you will lose your current prize and all the Tokens you've put in!|left|\n"
        +have+"add_button|takeprize|Take your prize|noflags|0|0|\n"+insert;
    else d+="add_smalltext|You have reached the top level of the `9Prize Ladder``! Congratulations! Take your prize!|left|\nadd_button|takeprize|Take your prize|noflags|0|0|\n";
    return d+"add_smalltext|(If you walk away, your prize will still be here when you return)|left|\nend_dialog|przladder|Walk away||\n";
}
// OnRequestSnackFu @0069c270 with SnackFuList @008df6d0.
inline std::string snack_dialog(unsigned gems,int x,int y) {
    std::string d=header(snack_fu,side::item_name(snack_fu),x,y);
    d+="add_textbox|Hi, I'm Master Ping, master of Snack Fu. Would you like some fun snacks while you watch the tournament?|left|\n";
    d+="add_smalltext|You have `$"+money(gems)+"`` Gems.|left|\ntext_scaling_string|000000 gems|\n";
    for(int num=0;num<10;num+=2)
        d+="add_button_with_icon|buy"+std::to_string(num)+"|`2"+std::to_string(snack_price(num))+" Gems``|noflags|"+std::to_string(snack_item(num))+"||\n";
    return d+"add_button_with_icon||END_LIST|noflags|0||\nend_dialog|snackfu|Bye||\n";
}

// ---------------------------------------------------------------- actions
inline ENetPeer* peer_of(const Session& s) {
    for(const auto& o:side::online()) if(o.s==&s) return o.peer;
    return nullptr;
}
inline void set_pos(Session& s,float x,float y) {
    s.x=x; s.y=y; s.movement.clear();
    broadcast_target(s.id,{V::str("OnSetPos"),V::vec2(x,y)});
}
// DoPlayerDailyMaintIfNeeded @0052b250 -> ClearTourneyTokensEarned @00882760.
inline int& stat_of(const Session& s) {
    const auto key=side::key_of(s);
    auto& st=state().stat[key];
    if(state().stat_day[key]!=side::wall_day()) { state().stat_day[key]=side::wall_day(); st%=100; }
    return st;
}
inline bool has_room(const Session& s,uint16_t id,unsigned n) { auto bag=s.inventory; return bag.add(id,n); }
inline void take(ENetPeer* peer,Session& s,uint16_t id,unsigned n) { if(s.inventory.remove(id,n)) side::send_inventory(peer,s); }
inline void spend(ENetPeer* peer,Session& s,unsigned gems) { s.mock_gems-=std::min(s.mock_gems,gems); side::add_gems(peer,s,0); }
inline std::string purchase_line(uint16_t item,unsigned price,unsigned gems) {
    return "You've purchased "+side::item_name(item)+" for `$"+money(price)+"`` Gems.\nYou have `$"+money(gems)+"`` Gems left.";
}

// SetupTournament @008de610 / WorldLoaded @008deaf0 / WorldLoadedOutsideHoliday
// @008df3c0: Jade Portcullis tiles at y=46, x 38-40 and 54-56 open (flag 0x80)
// and the Musical Gong at (47,45) rings (flag 0x40) while the tournament runs;
// on any change everybody in the world is killed and the arenas are reset.
inline bool sync_world(gameplay::World& game,bool on,std::vector<size_t>& changed) {
    auto force=[&](size_t index,uint16_t item,uint16_t flag) {
        if(game.foreground[index]!=item) return;
        auto found=game.fixture_tiles.find(index);
        const bool has=found!=game.fixture_tiles.end() && (found->second.flags&flag);
        if(has==on) return;
        auto& tile=game.fixture_tiles[index];
        tile.flags=on?uint16_t(tile.flags|flag):uint16_t(tile.flags&~flag);
        changed.push_back(index);
    };
    for(int x=38;x<41;++x) { force(size_t(46*100+x),portcullis,0x80); force(size_t(46*100+x+16),portcullis,0x80); }
    force(size_t(45*100+47),gong,0x40);
    return !changed.empty();
}
inline void setup_world(const std::string& world,bool on) {
    std::vector<size_t> changed;
    auto& game=worlds.rooms.at(world).game;
    if(!sync_world(game,on,changed) && (state().arenas.count(world)!=0)==on) return;
    for(auto index:changed) side::world_packet(game.lock_update(index));
    if(!changed.empty()) { worlds.rooms.at(world).dirty=true; side::each_player([&](ENetPeer*,Session& s) { begin_death(s,"tournament setup"); }); }
    if(on) state().arenas[world]={}; else state().arenas.erase(world);
}

// TournamentManager::AttemptToJoin @008e9380.
inline bool attempt_to_join(Session& s) {
    if(!active() || banned(s) || !state().id) return false;
    auto& table=state().rows[state().id];
    const auto key=side::key_of(s);
    if(!table.count(key)) table[key]=Row{s.name,start_rating,0};
    return true;
}
// TournamentManager::AttemptToAwardPrize @008e70e0.
inline bool award(ENetPeer* peer,Session& s,int place,Row& r) {
    if(!allow_tournament) return false;
    const auto item=trophy(place);
    if(!has_room(s,item,1)) {
        side::bubble(peer,s.id,"`9Master Peng wants to give you your Tournament prize... clear some inventory space!``");
        return false;
    }
    s.inventory.add(item,1); side::send_inventory(peer,s);
    const int gems=prize_gems(state().last_pool,place);
    side::add_gems(peer,s,unsigned(std::max(gems,0)));
    say(peer,"You won `$"+std::to_string(gems)+"`` gems and a "+side::item_name(item)+" for coming in "+place_name(place)+" in the `2Grand Tournament!``");
    side::each_player([&](ENetPeer* p,Session&) { side::effect(p,48,s.x+10,s.y+15); });
    side::sfx(peer,"audio/achievement.wav");
    log("TOURNEY: "+printable(s.name)+" got tourney prize "+std::to_string(gems)+" gem and "+side::item_name(item));
    moderation::add_note(side::key_of(s),s.name+" got "+place_name(place)+" in Tournament: "+std::to_string(gems)+" Gems and "+side::item_name(item));
    r.rating=-r.rating; // SET rating=-rating marks the prize as paid
    return true;
}
// PopulatePage(page,last): building the last tournament's first page pays the
// top 10 who are online (the original did this on each 60 s page refresh).
inline std::string page_body(bool current,int& page,bool& last) {
    const int id=current?state().id:state().last_id;
    auto list=ranked(id);
    if(!current)
        for(size_t i=0;i<list.size() && i<10;++i) {
            if(list[i].row.rating<=0) continue;
            auto o=side::online_by_key(list[i].key);
            Row* r=row(id,list[i].key);
            if(o && r) side::in_room(o->world,[&] { award(o->peer,*o->s,int(i),*r); });
        }
    return rankings(list,page,last);
}

// TournamentWorld::Update @008db8b0 for one arena world.
inline void update_world(const std::string& world,uint64_t now) {
    auto& slots=state().arenas[world];
    const int start=side::random(16);
    int free_slot=-1;
    for(int i=0;i<16;++i) if(!slots[size_t((start+i)%16)].busy) { free_slot=(start+i)%16; break; }
    if(free_slot<0 || !pet_hooks().ready || !pet_hooks().start) return;
    // GameWorld::GetPotentialTournamentBattlers @005963f0.
    std::vector<Candidate> list; std::vector<std::pair<ENetPeer*,Session*>> who;
    side::each_player([&](ENetPeer* p,Session& s) {
        const Row* r=row(state().id,side::key_of(s));
        if(!r || r->rating<=0 || banned(s) || !s.inventory.quantity(punched) || s.clothing[5]!=leash) return;
        const auto rested=state().rested.count(s.id)?state().rested[s.id]:0;
        if(!pet_hooks().ready(s) || rested+rest_ms>=now || playmod_manager::has(s,dishonorable)) return;
        list.push_back({side::key_of(s),r->rating,rested}); who.emplace_back(p,&s);
    });
    const auto pair=choose(list,[](int n) { return side::random(n); });
    if(!pair) return;
    auto [pa,a]=who[pair->first]; auto [pb,b]=who[pair->second];
    auto& slot=slots[size_t(free_slot)];
    slot={true,a->id,b->id};
    const auto [tx,ty]=arena_tiles[free_slot];
    set_pos(*a,float(tx)*32-arena_offset,float(ty)*32);
    set_pos(*b,float(tx)*32+arena_offset,float(ty)*32);
    pet_hooks().start(pa,*a,pb,*b);
}

// ---------------------------------------------------------------- hooks
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if((item!=18 && item!=32) || x<0 || x>=100 || y<0 || y>=60) return false;
    const auto tile=size_t(y*100+x);
    auto& game=room().game;
    const auto fg=game.foreground[tile];
    // GameWorld::ActivateSpecialTile @005a3fa0 (punch, full health) and
    // ClientDialog::OnRequestEditTile @00624d50 (wrench; not Master Peng).
    if(item==18 && game.damage.count(tile)) return false;
    if(fg==peng && item==18) {
        const auto mday=holidays::local_date().tm_mday;
        social::dialog(peer,peng_dialog({banned(s),active(),s.inventory.quantity(ticket)>0,s.inventory.quantity(punched)>0,
            days_left(mday),int(s.level),s.mock_gems},x,y));
        return true;
    }
    if(fg==banner) { social::dialog(peer,banner_dialog(active(),state().last_id!=0,x,y)); return true; }
    if(fg==prize_ladder) { social::dialog(peer,ladder_dialog(stat_of(s),s.inventory.quantity(token),x,y)); return true; }
    if(fg==snack_fu) {
        if(!active()) side::bubble(peer,s.id,"Sorry, snacks are only available during the Tournament!");
        else social::dialog(peer,snack_dialog(s.mock_gems,x,y));
        return true;
    }
    return false;
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    if(which!="masterpeng" && which!="tbanner" && which!="przladder" && which!="snackfu") return false;
    const auto tx=field(f,"tilex"), ty=field(f,"tiley"), button=field(f,"buttonClicked");
    if(!side::digits(tx,2) || !side::digits(ty,2) || std::stoi(tx)>=100 || std::stoi(ty)>=60) return true;
    const int x=std::stoi(tx), y=std::stoi(ty);
    const auto fg=room().game.foreground[size_t(y*100+x)];
    if(which=="masterpeng") {
        if(fg!=peng) return true;
        // ClientDialog::HandleMasterPeng @006b4270.
        if(button=="main") return tile_action(peer,s,18,x,y) || true;
        if(button=="punch") {
            if(s.level<20 || !s.inventory.quantity(ticket) || s.inventory.quantity(punched)) return true;
            if(!attempt_to_join(s)) { side::bubble(peer,s.id,"Unable to add you to tournament!"); return true; }
            s.inventory.remove(ticket,1); s.inventory.add(punched,1); side::send_inventory(peer,s);
            log("TOURNEY: "+printable(s.name)+" punched ticket");
            side::bubble(peer,s.id,"Your `2Tournament Ticket`` has been punched! Go battle people to raise your ranking! Good luck!");
            return true;
        }
        if(button=="prizes") { social::dialog(peer,prizes_dialog(state().pool,active(),x,y)); return true; }
        if(active() || s.level<20 || !allow_tournament) return true;
        if(button=="buytick") { social::dialog(peer,buy_dialog(s.inventory.quantity(ticket)>0,s.mock_gems,x,y)); return true; }
        if(button=="yesbuy") {
            if(s.mock_gems<ticket_price) side::bubble(peer,s.id,"`4You can't afford that!``");
            else if(!has_room(s,ticket,1)) side::bubble(peer,s.id,"`4You don't have room to carry that!``");
            else {
                spend(peer,s,ticket_price);
                s.inventory.add(ticket,1); side::send_inventory(peer,s);
                state().pool+=int(pool_share); // GameServer::ModIntStat("TourneyPrizePool",5000)
                log("TOURNEY: "+printable(s.name)+" bought Tournament Ticket for 10000");
                side::bubble(peer,s.id,purchase_line(ticket,ticket_price,s.mock_gems));
            }
        }
        return true;
    }
    if(which=="tbanner") {
        if(fg!=banner || button.empty() || button=="exit") return true;
        int tourney=field(f,"tourney")=="1"?1:0;
        const auto page_text=field(f,"page");
        int page=side::digits(page_text,4)?std::stoi(page_text):-1;
        if(button=="thistourn") { tourney=1; page=0; }
        else if(button=="prevtourn") { tourney=0; page=0; }
        else if(button=="prevpg") page=std::max(0,page-1);
        else if(button=="nextpg") page=std::max(0,page+1);
        else return true;
        bool last=false;
        const auto body=page_body(tourney==1,page,last);
        social::dialog(peer,page_dialog(tourney==1,page,body,last,x,y));
        return true;
    }
    if(which=="przladder") {
        // ClientDialog::HandlePrizeLadder @006a11a0.
        if(fg!=prize_ladder) return true;
        int& stat=stat_of(s);
        const int level=ladder_level(stat), pick=ladder_which(stat);
        if(button=="takeprize" && level>0) {
            const auto& step=ladder[level-1];
            const uint16_t item=step.item[pick]; const unsigned count=step.count[pick];
            if(!has_room(s,item,count)) { side::bubble(peer,s.id,"You don't have room to pick up your prize!"); return true; }
            side::bubble(peer,s.id,"`9You collected your Prize Ladder prize:`` `2"+std::to_string(count)+" "+side::item_name(item)+(count>1?"s":"")+"!``");
            s.inventory.add(item,count); side::send_inventory(peer,s);
            side::sfx(peer,"audio/gong.wav");
            stat=ladder_clear(stat);
            log("TOURNEY: "+printable(s.name)+" przladder take "+side::item_name(item)+" in "+travel::world());
        } else if(button=="token" && level<ladder_height && s.inventory.quantity(token)) {
            take(peer,s,token,1);
            const int roll=side::random(3);
            if(roll==2) {
                side::bubble(peer,s.id,"`4BAD LUCK!`` Your Token was lost and you fell to the bottom of the `9Prize Ladder``. :(");
                side::sfx(peer,"audio/loser.wav");
                stat=ladder_clear(stat);
                log("TOURNEY: "+printable(s.name)+" przladder fail "+travel::world());
            } else {
                stat=ladder_up(stat,roll);
                side::sfx(peer,"audio/gong.wav");
                social::dialog(peer,ladder_dialog(stat,s.inventory.quantity(token),x,y));
                log("TOURNEY: "+printable(s.name)+" przladder L"+std::to_string(level+1)+" "+travel::world());
            }
        }
        return true;
    }
    // ClientDialog::HandleSnackFu @0069ca70: a buy<n> button asks, the Yes
    // reply (no button) buys snack <wants>.
    if(fg!=snack_fu) return true;
    if(button.empty()) {
        const auto wants=field(f,"wants");
        const int num=side::digits(wants,2)?std::stoi(wants):-1;
        const auto item=snack_item(num); const auto price=snack_price(num);
        if(!item || !price) return true;
        if(s.mock_gems<price) side::bubble(peer,s.id,"`4You can't afford that!``");
        else if(!has_room(s,item,1)) side::bubble(peer,s.id,"`4You don't have room to carry that!``");
        else {
            spend(peer,s,price);
            s.inventory.add(item,1); side::send_inventory(peer,s);
            log("TOURNEY: "+printable(s.name)+" bought "+side::item_name(item)+" for "+std::to_string(price));
            side::bubble(peer,s.id,purchase_line(item,price,s.mock_gems));
        }
        return true;
    }
    if(button.rfind("buy",0)!=0 || button.size()<4 || !side::digits(button.substr(3),2)) return true;
    const int num=std::stoi(button.substr(3));
    const auto item=snack_item(num); const auto price=snack_price(num);
    if(!item || !price) return true;
    if(s.mock_gems<price) { side::bubble(peer,s.id,"`4You can't afford that!``"); return true; }
    const auto name=side::item_name(item);
    social::dialog(peer,"set_default_color|`o\nadd_label_with_icon|big|`wPurchase "+name+"?``|left|"+std::to_string(item)
        +"|\nadd_spacer|small|\nembed_data|tilex|"+tx+"\nembed_data|tiley|"+ty+"\nembed_data|wants|"+std::to_string(num)+"\n"
        "add_textbox|Are you sure you want to buy "+name+" for "+std::to_string(price)+" Gems?|left|\n"
        "add_smalltext|You have `$"+money(s.mock_gems)+"`` Gems.|left|\nend_dialog|snackfu|No|Yes|\n");
    return true;
}
// GameClient /tourneyboot (mod) -> LogonListener "tourneyboot" handler
// @0060a960 -> TourneyBoot @008e6a90 / TourneyBootOffline @008e9c50 and
// SetSettingsBit(0x1000000) @00528fc0; /tourno shows the caller's own row.
inline bool command(ENetPeer* peer,Session& s,const std::string& text) {
    std::istringstream in(text);
    std::string cmd; in>>cmd;
    cmd=side::lower(cmd);
    if(cmd!="/tourneyboot" && cmd!="/tourno") return false;
    if(!moderation::is_mod(s)) return false;
    if(cmd=="/tourno") {
        const Row* r=row(state().id,side::key_of(s));
        say(peer,"Tournament rating "+std::to_string(r?r->rating:0)+" battles "+std::to_string(r?r->battles:0));
        return true;
    }
    std::string name; std::getline(in,name);
    name.erase(0,name.find_first_not_of(' '));
    if(name.empty()) { say(peer,"Usage: \"/tourneyboot <name>\" to ban the user from the tournament."); return true; }
    say(peer,"Tourneybooting...");
    if(!state().id) { say(peer,"Tournament's not live."); return true; }
    std::string error;
    auto t=moderation::resolve(name,error);
    if(!t) { say(peer,error); return true; }
    log("MOD: "+printable(s.name)+" TOURNEYBOOTED "+printable(t->name));
    auto& r=state().rows[state().id][t->key];
    moderation::add_note(side::key_of(s),"Tourneybooted "+t->name+" ("+t->key+")"); // HandleSystemVirtualFunctionPacket @0060d286
    moderation::add_note(t->key,"Tourneybooted by "+s.name+" (score was "+std::to_string(r.rating)+", battles "+std::to_string(r.battles)+")");
    if(r.name.empty()) r.name=t->name;
    r.rating=1; r.battles=0;
    moderation::settings[t->key]|=ban_bit;
    side::global_say(t->name+" `5has been `4banned`` from the Grand Tournament.``");
    if(t->online) side::notify(t->online->peer,"`4YOU'VE BEEN REMOVED FROM THE TOURNAMENT``","audio/hub_open.wav","interface/atomic_button.rttex");
    return true;
}
inline bool use_door(ENetPeer*,Session&,unsigned) { return false; }
inline std::string wrench_extra(const Session&,const Session&) { return ""; }
// AH_Tournament::ClientLoggedIn @008dbc70 (first world entry stands in for the
// login): a punched ticket from an earlier tournament self-destructs. The
// original compared the last login date with this tournament's start date;
// here "not in the current tournament table" stands in for that.
// AH_Tournament::ClientEnteredWorld @008db4b0: the rest timer starts.
inline void on_enter(ENetPeer* peer,Session& s) {
    if(state().logged_in.insert(s.id).second) {
        const auto n=s.inventory.quantity(punched);
        if(n && (!active() || !row(state().id,side::key_of(s)))) {
            log("TOURNEY: "+printable(s.name)+" punched ticket--");
            take(peer,s,punched,n);
        }
    }
    if(active()) state().rested[s.id]=side::now_ms();
}
// Free any arena slot of a player who leaves (stand-in: the original only
// freed it from PetBattleWon or SetupTournament).
inline void on_leave(ENetPeer*,Session& s) {
    for(auto& [world,slots]:state().arenas)
        for(auto& slot:slots) if(slot.busy && (slot.a==s.id || slot.b==s.id)) slot={};
}
inline void on_death(Session&) {}
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}

// TournamentWorld::PetBattleWon @008dc330 via AH_Tournament::PetBattleComplete
// @008dddf0. Only battles placed in an arena slot count. The Dishonorable mod
// (PlayModManager::AddItemMod with item 4222) is given to a loser who fled:
// the separate "disconnected" flag of the original is folded into fled.
inline void pet_battle_finished(const std::string& world,Session& winner,Session& loser,bool fled) {
    if(!active() || world!=holiday_world) return;
    auto found=state().arenas.find(world);
    if(found==state().arenas.end()) return;
    Arena* slot=nullptr;
    for(auto& a:found->second)
        if(a.busy && (a.a==winner.id || a.b==winner.id) && (a.a==loser.id || a.b==loser.id)) slot=&a;
    if(!slot) return;
    *slot={};
    ENetPeer* wp=peer_of(winner); ENetPeer* lp=peer_of(loser);
    side::in_room(world,[&] {
        const auto now=side::now_ms();
        if(fled && lp) playmod_manager::apply(lp,loser,playmod_manager::add(loser,prize_ladder,dishonorable,0,now));
        const auto door=room().game.main_door();
        const float dx=float(door%100*32), dy=float(door/100*32);
        set_pos(winner,dx-door_offset,dy);
        set_pos(loser,dx+door_offset,dy);
        state().rested[winner.id]=now; state().rested[loser.id]=now;
        Row* rw=row(state().id,side::key_of(winner));
        Row* rl=row(state().id,side::key_of(loser));
        const int ow=rw?rw->rating:0, ol=rl?rl->rating:0;
        if(rw && rl) {
            const auto [nw,nl]=update_scores(ow,ol,fled);
            rw->rating=nw; rl->rating=nl; ++rw->battles; ++rl->battles;
        }
        side::world_say(rating_line(winner.name,ow,rw?rw->rating:0)+"\n"+rating_line(loser.name,ol,rl?rl->rating:0));
        if(!fled) {
            if(!wp) return;
            int& stat=stat_of(winner);
            if(tokens_today(stat)<token_limit) {
                if(!has_room(winner,token,1)) side::bubble(wp,winner.id,"I don't have room for a `2Tourney Token`` :(");
                else {
                    winner.inventory.add(token,1); side::send_inventory(wp,winner);
                    say(wp,"Got 1 `2Tourney Token``.");
                    stat+=100;
                }
            } else side::bubble(wp,winner.id,"I've reached the `2Tourney Token`` limit for one day ("+std::to_string(token_limit)+").");
        } else if(lp) say(lp,"`4You flee in shame!``");
    });
}

// Start/end edges of auto-holiday 4 (AH_Tournament::HolidayStarted @008db600,
// HolidayEnded @008df200, TournamentManager::TournamentStartedServers
// @008e6450 / TournamentEndedServers @008e6720 with
// GameServer::ClearEverybodyFromTournament @004ee660). The master server
// (logon StartNewTournament @004d14e0, EndTournament @004d1830) numbers a
// tournament by its month and keeps the last one as number 13.
constexpr int last_tournament=13;
inline void holiday_changed(bool on) {
    auto& st=state();
    if(on) {
        const auto t=std::time(nullptr); std::tm local{}; localtime_s(&local,&t);
        st.id=local.tm_mon+1;
        return;
    }
    if(st.id) {
        st.rows[last_tournament]=std::move(st.rows[st.id]); st.rows.erase(st.id);
        st.last_id=last_tournament; st.last_pool=st.pool; st.pool=0; st.id=0;
    }
    for(const auto& o:side::online()) {
        if(!o.s->inventory.quantity(punched)) continue;
        side::in_room(o.world,[&] { take(o.peer,*o.s,punched,1); });
    }
}
inline void tick(uint64_t now) {
    auto& st=state();
    const bool on=active();
    if(on!=st.was_active) { st.was_active=on; holiday_changed(on); }
    for(const auto& entry:worlds.rooms) {
        const auto& name=entry.first;
        if(name!=holiday_world) continue;
        side::in_room(name,[&] {
            setup_world(name,on);
            if(!on || now<st.next_match[name]) return;
            st.next_match[name]=now+match_ms;
            update_world(name,now);
        });
    }
}

inline void self_test() {
    auto check=[](bool ok,const char* what) { if(!ok) throw std::runtime_error(std::string("tournament: ")+what); };
    // UpdateScoresFromBattle @008edbc0.
    check(update_scores(2000,2000,false)==std::make_pair(2016,1983),"equal win");
    check(update_scores(2000,2000,true)==std::make_pair(2000,2000),"equal flee is a draw");
    const auto upset=update_scores(1800,2200,false);
    check(upset.first==1829 && upset.second==2170,"upset win");
    check(update_scores(5,1,false)==std::make_pair(5,1),"result below 1 keeps ratings");
    check(rating_line("Bob",2000,2016)=="Bob's Tournament Rating is now 2016 (+16)","rating line +");
    check(rating_line("Al",2000,1983)=="Al's Tournament Rating is now 1983 (-17)","rating line -");
    // AttemptToAwardPrize @008e70e0.
    check(trophy(0)==4302 && trophy(1)==4304 && trophy(2)==4304 && trophy(3)==4306 && trophy(9)==4306,"trophies");
    check(prize_gems(100000,0)==35000 && prize_gems(100000,1)==20000 && prize_gems(100000,2)==10000 && prize_gems(100000,7)==5000,"prize gems");
    check(place_name(0)=="1st" && place_name(2)=="3rd" && place_name(3)=="4th","places");
    check(days_left(7)==4 && days_left(11)==0,"days left");
    check(money(10000)=="10,000" && money(500)=="500","money");
    // Extra stat 0x83.
    int stat=0;
    stat=ladder_up(stat,1); check(ladder_level(stat)==1 && ladder_which(stat)==1,"ladder up");
    stat+=100; stat=ladder_up(stat,0);
    check(ladder_level(stat)==2 && ladder_which(stat)==0 && tokens_today(stat)==1,"ladder keeps tokens");
    check(ladder_clear(stat)==100,"ladder clear");
    int top=0; for(int i=0;i<20;++i) top=ladder_up(top,0);
    check(ladder_level(top)==15,"ladder capped at 15");
    check(ladder[14].item[1]==4252 && ladder[13].count[1]==4,"ladder table");
    check(snack_item(0)==4230 && snack_price(6)==2000 && !snack_item(1) && !snack_item(10),"snacks");
    // Rankings.
    auto& st=state();
    const auto saved=st.rows;
    st.rows[99]={{"a:x",{"X",2100,12}},{"a:y",{"Y",-2300,15}},{"a:z",{"Z",2500,9}}};
    int page=5; bool last=false;
    const auto text=rankings(ranked(99),page,last);
    check(page==0 && last,"page clamp");
    check(text=="add_smalltext|1. Y . . . 2300|left|\nadd_smalltext|2. X . . . 2100|left|\n","ranking rows");
    page=0;
    check(rankings(ranked(98),page,last).find("It takes 10 battles")!=std::string::npos,"nobody ranked");
    st.rows=saved;
    // Match-making.
    std::vector<Candidate> list={{"a",2000,500},{"b",2000,100},{"c",2000,300}};
    auto pick=choose(list,[](int n) { return n-1; });
    check(pick && pick->first==1 && pick->second==2,"longest-resting first");
    std::vector<Candidate> big;
    for(int i=0;i<8;++i) big.push_back({std::string(1,char('a'+i)),2000+i*100,uint64_t(i==0?0:1000)});
    int calls=0;
    auto pick2=choose(big,[&](int) { return calls++; });
    check(pick2 && pick2->first==0 && pick2->second==1,"furthest half removed");
    check(!choose(std::vector<Candidate>{{"a",1,1},{"a",1,2}},[](int n) { return n-1; }),"same person refused");
    // Dialogs.
    const auto d=peng_dialog({false,true,true,false,4,25,0},10,20);
    check(d.find("add_button|punch|Punch My Ticket")!=std::string::npos && d.find("in 4 days.")!=std::string::npos,"peng punch");
    check(peng_dialog({true,true,true,false,4,25,0},1,1).find("scummy cheater")!=std::string::npos,"peng banned");
    check(peng_dialog({false,false,false,false,0,25,20000},1,1).find("add_button|buytick|Buy Ticket for `310,000 Gems``")!=std::string::npos,"peng buy");
    check(prizes_dialog(100000,true,1,1).find("`$35,000`` Gems and a `9Golden")!=std::string::npos,"prizes dialog");
    check(ladder_dialog(ladder_up(0,1),2,1,1).find("Your current prize is `21 "+side::item_name(4206)+"``.")!=std::string::npos,"ladder dialog");
    check(snack_dialog(0,1,1).find("add_button_with_icon|buy8|`210000 Gems``|noflags|4756||")!=std::string::npos,"snack list");
    std::vector<size_t> changed;
    gameplay::World w;
    w.foreground[46*100+38]=portcullis; w.foreground[46*100+55]=portcullis; w.foreground[45*100+47]=gong;
    check(sync_world(w,true,changed) && changed.size()==3 && (w.fixture_tiles[46*100+55].flags&0x80) && (w.fixture_tiles[45*100+47].flags&0x40),"setup on");
    changed.clear(); check(!sync_world(w,true,changed),"setup idempotent");
    changed.clear(); check(sync_world(w,false,changed) && !(w.fixture_tiles[46*100+38].flags&0x80),"setup off");
}
} // namespace tournament
