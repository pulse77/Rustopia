// SPDX-License-Identifier: MIT
#pragma once
// Daily Challenge, auto-holiday 3 (AH_Challenge). Sources in the historical
// server export: AH_Challenge::AH_Challenge @008d8630 (the 16 ChallengeDef
// rows), HolidayStarted @008d4f10, WelcomeMessage @008d4340, ScorePoints
// @008d7640, SetPointsForID @008d5290, UpdateAll @008d6720, HolidayEnded
// @008d6970, ChallengeBoardText @008d54a0, ClientDialog::OnRequestChallengeBoard
// @0066f490 and AutoHoliday_ScoreChallenge @008e4fc0.
//
// The master server chose the type (ChooseChallenge @008d5270 and
// FinalResults @008d5280 are empty here) and handed out the prizes, so this
// process picks the type itself and gives no prizes (marked below).
#include "playmod_manager.hpp"

namespace challenge {
// ChallengeDef: name, description, an item id whose use was not recovered,
// required legacy holiday, required auto-holiday (-1 none).
struct Def { const char* name; const char* description; uint16_t icon; int holiday; int auto_holiday; };
inline constexpr int type_count=17; // 0 is the inactive row
inline const Def defs[type_count]={
    {"","not active.",2,0,-1},
    {"Fish Frenzy","catch the most total weight in fish!",3042,0,-1},
    {"Doctor's Duel","complete the most surgeries (50pts each, -1 per item used)!",3130,0,-1},
    {"Card Clash","defeat the most Supervillains (50pts each, -1 per turn it takes)! Only SUPERvillains count.",3132,0,-1},
    {"War of Wolves","complete the most Wolfworlds (earn 1pt per second remaining)!",3134,0,-1},
    {"Carnie Contest","win the most Carnival games! Brutal Bounce doesn't count.",3140,0,0},
    {"Cosmic Crown","collect the most Comet Dust (20pts. for Antimatter Dust)!",3144,0,1},
    {"Crystal Crusher","harmonize and smash the most Harmonic Crystals (5pts + 1 per White Crystal + 4 per Black Crystal)! Crystals placed prior to the challenge don't count.",3146,0,-1},
    {"Growch Games","earn the most Tree Decorations (from Fishing, Surgery, Geiger Counter, Wolfworld, and Villains).",3238,9,-1},
    {"Patrick's Prize","complete Blarney worlds (BLARNEY1=10pts, up to BLARNEY8=17pts).",3430,2,-1},
    {"Bunny Battle","collect the most Bunny Eggs!",3462,3,-1},
    {"Growganoth's Game","reach The Maw the most times (drop any item in for credit, no Sigils allowed!).",4150,8,-1},
    {"Battler's Beatdown","win the most Pet Battles (battling players does not count).",4254,0,-1},
    {"Zombie Stomp","slay the most Zombies (if the Pandemic ends, this challenge will end immediately).",4478,0,-1},
    {"Chef Showdown","cook the most food (more points for higher quality), without assistance.",4620,0,-1},
    {"Chemical Conundrum","create the most Synthetic Chemicals without anyone helping you (100pts each, -2 per tool used, minimum 10pts).",4622,0,-1},
    {"Radiation Race","find the most Uranium Blocks in the GEIGERHILLS.",4656,0,-1},
};
// Types this server can score: Fish Frenzy (fishing), Doctor's Duel (surgery),
// Cosmic Crown (comet dust pickups), Crystal Crusher (crystals), Growch Games
// (Tree Decorations from fishing and surgery during Winterfest), Carnie
// Contest (carnival games), Battler's Beatdown (trainer pet battles),
// Chef Showdown (ovens) and Chemical Conundrum (chemsynth).
inline bool scorable(int type) { return type==1 || type==2 || type==5 || type==6 || type==7 || type==8 || (type>=9 && type<=12) || type==14 || type==15; }

// Config: challenge_duration|7220, challenge_wait|82780.
constexpr int64_t duration_s=7220, wait_s=82780;
// The master server's start time is not recovered. Stand-in: windows counted
// from GetMikeyTime's epoch (2015-12-01 00:00 local), one every duration+wait.
inline int64_t epoch() {
    std::tm t{}; t.tm_year=115; t.tm_mon=11; t.tm_mday=1; t.tm_isdst=-1;
    return int64_t(std::mktime(&t));
}
inline int64_t window_start(int64_t now) { const auto base=epoch(); return base+(now-base)/(duration_s+wait_s)*(duration_s+wait_s); }
inline bool in_window(int64_t now) { return now-window_start(now)<duration_s; }

struct Rank { std::string key, name; int score=0; };
struct State {
    bool active=false, final=false;   // this+0xc, this+0x48
    int type=0;                       // challengeType
    int64_t start=0;                  // challengeStart (wall seconds)
    std::array<Rank,5> top;           // this+0x4c..0x70
    std::map<std::string,int> points; // extra stat 0x78 per player key
    std::string yesterday;            // challengeYesterday board text
};
inline State state;

// SetPointsForID / the ScorePoints insertion: keep the top five, best first.
// Returns the player's index, or 5 when unranked.
inline size_t set_points(State& st,const std::string& key,const std::string& name,int score,bool force) {
    size_t at=5;
    for(size_t i=0;i<5;++i) if(st.top[i].key==key) at=i;
    if(at==5) {
        if(score<=st.top[4].score) return 5;
        at=4; st.top[4]={key,name,score};
    } else if(score>st.top[at].score || force) { st.top[at].score=score; st.top[at].name=name; }
    else return at;
    while(at>0 && st.top[at].score>st.top[at-1].score) { std::swap(st.top[at],st.top[at-1]); --at; }
    return at;
}
// WelcomeMessage: "" when no challenge type is set.
inline std::string welcome(const State& st,int64_t now) {
    if(!st.active || st.type<=0 || st.type>=type_count) return "";
    const auto& d=defs[st.type];
    const int64_t left=st.start+duration_s-9-std::max(now,st.start);
    if(now<st.start+duration_s-10 && left>0)
        return std::string("Today's Daily Challenge is `9")+d.name+"!`` Supporters have "+playmod_manager::time_left(uint32_t(left))
            +" to "+d.description+" Top 3 players win a prize!"; // " to " (0x995585) not recovered; stand-in
    return std::string("Today's Daily Challenge is `9")+d.name+"!`` Time is up and we're tallying the winners now...";
}
struct Score { std::string bubble, console; };
// ScorePoints(client, type, points, force). supporter = IsGameSupporter.
inline Score score(State& st,const std::string& key,const std::string& name,bool supporter,int type,int points,bool force,int64_t now) {
    Score out;
    if(!st.active || (st.type!=type && type!=-1)) return out;
    if(!supporter) { out.bubble="`2Daily Challenge:`` You must be a Supporter to earn points!"; return out; }
    if(now>st.start-10+duration_s) { out.bubble="`2Daily Challenge:`` Too late to score points! Wait a bit for final results..."; return out; }
    if(points>1000) log("CHALLENGEWARNING: "+printable(name)+" got "+std::to_string(points)+" points in one go which seems big");
    auto& total=st.points[key];
    total+=points;
    const auto rank=set_points(st,key,name,total,force);
    const auto mine=std::to_string(total);
    if(rank==0) {
        out.console="`2Daily Challenge:`` You are #1 with "+mine+"pts! Second place has "+std::to_string(st.top[1].score)+" points!";
    } else if(rank<5) {
        // The amount needed to move up is the next score above minus yours
        // (inferred; the decompiler lost which local holds it).
        const auto need=std::to_string(st.top[rank-1].score-total);
        out.console="`2Daily Challenge:`` You are #"+std::to_string(rank+1)+" with "+mine+"pts, you need "+need
            +(rank<3?" to move up!":" to move up! Only the top 3 get a prize!");
    } else {
        // Needed amount: fifth place minus yours (inferred, as above).
        out.console="`2Daily Challenge:`` You have "+mine+"pts, you need "+std::to_string(st.top[4].score-total)+" to be ranked!";
    }
    return out;
}
// Rows: "add_smalltext|" + rank, name and score; the separators (0x99ea40,
// 0x996659) were not recovered, so "#n name - points" is a stand-in.
inline std::string rows(const State& st) {
    std::string out;
    for(size_t i=0;i<5;++i) if(!st.top[i].key.empty())
        out+="add_smalltext|#"+std::to_string(i+1)+" "+st.top[i].name+" - "+std::to_string(st.top[i].score)+"pts|left|\n";
    return out;
}
// HolidayStarted: clear scores, announce with the welcome text.
inline std::string start(State& st,int type,int64_t start_time) {
    st=State{false,false,type,start_time,{},{},st.yesterday};
    st.active=true;
    return "`2The Daily Challenge has begun!`` "+welcome(st,start_time);
}
// HolidayEnded: remember the board text for "yesterday".
inline void end(State& st) {
    if(!st.active) return;
    std::string text;
    if(st.type>=1 && st.type<type_count) {
        text="add_textbox|The last Daily Challenge was `2"+std::string(defs[st.type].name)+"``.|left|\n";
        if(!st.top[0].key.empty()) text+="add_textbox|The top 5 players were:|left|\n"+rows(st);
    }
    st.yesterday=text;
    st.active=false; st.final=false; st.points.clear();
}
// ClientDialog::OnRequestChallengeBoard (tile 3142) + ChallengeBoardText.
inline std::string board(const State& st,int64_t now) {
    std::string out="set_default_color|`o\nadd_label_with_icon|big|`wDaily Challenge``|left|3142|\nadd_spacer|small|\n";
    if(st.active) {
        out+="add_textbox|"+welcome(st,now)+"|left|\n";
        out+="add_textbox|The top players today are:|left|\n"+rows(st)+"add_smalltext|`#(Scores are updated every 20 seconds)``|left|\n";
    } else {
        const auto next=window_start(now)+duration_s+wait_s;
        out+="add_textbox|The next Daily Challenge is in "+playmod_manager::time_left(uint32_t(std::max<int64_t>(1,next-now)))+".|left|\n";
    }
    out+=st.yesterday;
    return out+"end_dialog|challenge|Close||\n";
}
// Type choice (stand-in for the master's ChooseChallenge): a random row whose
// holiday requirements hold and which this server can score.
template<class Active> inline int choose(int legacy,Active auto_active,std::mt19937& r) {
    std::vector<int> pool;
    for(int t=1;t<type_count;++t) {
        if(!scorable(t)) continue;
        if(defs[t].holiday && defs[t].holiday!=legacy) continue;
        if(defs[t].auto_holiday>=0 && !auto_active(defs[t].auto_holiday)) continue;
        pool.push_back(t);
    }
    return pool.empty()?1:pool[r()%pool.size()];
}
} // namespace challenge
