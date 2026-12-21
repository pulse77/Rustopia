// SPDX-License-Identifier: MIT
#pragma once
// Balloon Warz / Faction Warz: FactionWars @004cacb0, FactionScoreNode
// @004db210, BalloonWarsUserScoreNode @004e0120, BalloonWarsLeaderboardNode
// @004e4150, FactionAssignNode @00584830, the bounty board (ClientDialog
// @0066f780, @006698c0), the balloon branch of GameWorld::OnUseConsumableItem
// @005ca092 and Tile::FactionJammerUpdate @00792440. FactionDB and
// BalloonWarScoreDB are kept in memory. [S] stand-ins, [I] inferences.
#include "side_packets.hpp"
#include "adventure.hpp"

namespace families { inline void put_out_fire(ENetPeer* peer,Session& s,unsigned index); }
namespace faction_warz {
using namespace side_hooks;
constexpr uint16_t small_balloon=4844, medium_balloon=4846, large_balloon=4848, repellent=4842, fragment=4894, board=4856,
    station=4858, balloon_jammer=4884, consumable_jammer=3616, towel_rack=4882;
constexpr uint16_t wet_mod=195, hit_mod=196, proof_mod=197, cooldown_mod=198, immunity_mod=199;
constexpr int first_bounty=20, second_bounty=40;                     // GameClient ctor 005683e4
constexpr uint8_t splat_effect=0x24;
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {4844,"Small War Balloon"},{4846,"Medium War Balloon"},{4848,"Large War Balloon"},{4842,"Balloon Repellent"},{4894,"Balloon Fragment"},
    {4856,"Balloon Warz Leaderboard"},{4858,"Balloon Filling Station"},{4884,"Balloon Jammer"},{3616,"Guardian Pineapple"},{4882,"Towel Rack Checkpoint"},
    {5324,"Balloon Warz Winter 2017 Gold Trophy - Punch"},{5330,"Balloon Warz Winter 2017 Gold Trophy - Grow"},{5340,"Balloon Warz Winter 2017 Bronze Trophy - Build"}};

// ---------------------------------------------------------------- schedule
// The reference config: faction_war_start 1512454500, a day of preparation,
// four days of war, seven days to claim. The master server (logon RefreshPhase
// @00470780) ran one war per start time set by staff. [S] Here it repeats every 28 days.
enum Status { unavailable=0, prep=2, war=3, ended=4 };               // 004cacb0..004cada0
constexpr int64_t start_time=1512454500, prep_seconds=86400, war_seconds=345600, claim_seconds=604800, cycle_seconds=28*86400;
inline int forced=-1;                                                // --balloon-warz; [S] tests and private servers
struct Phase_ { Status status; int64_t left; int64_t cycle; };
inline Phase_ phase_at(int64_t now) {
    const auto cycle=(now-start_time)/cycle_seconds; auto t=(now-start_time)%cycle_seconds;
    if(now<start_time) return {unavailable,start_time-now,-1};
    if(t<prep_seconds) return {prep,prep_seconds-t,cycle};
    t-=prep_seconds;
    if(t<war_seconds) return {war,war_seconds-t,cycle};
    t-=war_seconds;
    if(t<claim_seconds) return {ended,claim_seconds-t,cycle};
    return {unavailable,claim_seconds,cycle};
}
inline Phase_ phase() {
    if(forced>=0) return {Status(forced),forced==prep?prep_seconds:war_seconds,-2};
    return phase_at(side::wall_seconds());
}
inline bool running() { return phase().status!=unavailable; }        // FactionWars::IsRunning @004cace0
inline bool war_on() { return phase().status==war; }
inline bool force(const std::string& text) {
    if(text=="off") forced=unavailable; else if(text=="prep") forced=prep; else if(text=="war") forced=war; else if(text=="ended") forced=ended; else return false;
    return true;
}

// ------------------------------------------------------------------ scores
struct Score { int faction=0, kills=0, board_id=0, board_start=0, streak=0; bool claimed=false; };
struct Leader { std::string key, name; int kills=0; };
inline std::map<std::string,Score> scores;                           // FactionDB + BalloonWarScoreDB, by player key
inline std::array<int64_t,4> points{};
inline std::vector<Leader> leaders;                                  // top five of the current leaderboard
inline int leaders_id=0;
inline int64_t scored_cycle=-1;
inline std::map<std::pair<uint32_t,uint16_t>,int> mod_faction;       // PlayMod+8: who caused mods 195 and 196
inline std::set<uint32_t> greeted;

inline void clear() { scores.clear(); points={}; leaders.clear(); leaders_id=0; mod_faction.clear(); }
inline void refresh_cycle() { const auto p=phase(); if(p.cycle!=scored_cycle) { clear(); scored_cycle=p.cycle; } }
inline Score& score(const Session& s) { refresh_cycle(); return scores[side::key_of(s)]; }
inline int faction(const Session& s) { return running()?score(s).faction:0; }
inline std::string team(int f) { return f==1?"`2Grow``":f==2?"`4Punch``":f==3?"`1Build``":"`wNo Team``"; } // FactionToString @00770df0
inline int bounty_level(const Score& s) { return s.streak>=second_bounty?2:s.streak>=first_bounty?1:0; }    // 004e04b0
inline int bounty_score(const Score& s) { return s.streak<first_bounty?0:s.streak<second_bounty?s.streak:s.streak*2; } // 004e0500
// GetFactionWarRanking @004dc9c0
inline std::array<int,3> ranking() {
    std::array<int,3> order{1,2,3};
    std::stable_sort(order.begin(),order.end(),[](int a,int b) { return points[size_t(a)]>points[size_t(b)]; });
    return order;
}
// leaderboard_duration|3600: the first board opens with the war, the next one as each
// ends (logon BalloonWarsLogonLeaderboardNode @004be4e0).
inline int64_t board_time() { return side::wall_seconds()-start_time; }
inline int current_board() { return int(board_time()/3600); }
inline int board_kills(const Session& s) {                           // GetCurrentLeaderboardKills @004e02b0
    auto& m=score(s);
    if(m.board_id!=current_board()) { m.board_id=current_board(); m.board_start=m.kills; }
    return m.kills-m.board_start;
}
inline std::vector<Leader> closed;                                   // the board that just ended, until its winners are announced
inline uint64_t closed_at=0;
inline std::vector<std::pair<std::string,uint16_t>> owed;            // prizes of players who are not in a world, in memory
inline void announce(const std::string& text,const char* sound="") {
    for(const auto& o:side::online()) { say(o.peer,text); if(*sound) side::sfx(o.peer,sound); }
}
inline void close_board() {                                          // SendEndLeaderboardNotice logon @004be190
    if(!leaders_id) return;
    announce("** `$The `2Hourly Balloon Warz Challenge`` has ended! ``\n`9Winners will be calculated shortly.``\n","audio/race_end.wav");
    closed=leaders; closed_at=side::now_ms()+3000;
    leaders.clear(); leaders_id=0;
}
// GivePrizeAndDeclareWinner logon @004be6c0: the top five each get a leaderboard,
// the first Super Squirt Gun Jetpack Pants and the others item 4880.
inline void declare_winners() {
    closed_at=0;
    std::string out="** `$The `2 Winners are!\n";
    for(size_t i=0;i<closed.size();++i) {
        out+="#"+std::to_string(i+1)+". `3"+closed[i].name+"`` with "+std::to_string(closed[i].kills)+" hits\n";
        owed.push_back({closed[i].key,uint16_t(i?4880:4946)}); owed.push_back({closed[i].key,board});
    }
    closed.clear();
    announce(out,"audio/race_end.wav");
}
inline void refresh_leaders() { if(leaders_id!=current_board()) { close_board(); leaders_id=current_board(); } }
inline void add_kill(const Session& s) {                             // AddKills @004e2aa0, AddToLeaderboard @004e4150
    board_kills(s); auto& m=score(s); ++m.kills; ++m.streak;
    refresh_leaders();
    const auto key=side::key_of(s); const int kills=board_kills(s);
    auto at=std::find_if(leaders.begin(),leaders.end(),[&](const Leader& l) { return l.key==key; });
    if(at==leaders.end()) leaders.push_back({key,s.name,kills}); else { at->kills=kills; at->name=s.name; }
    std::stable_sort(leaders.begin(),leaders.end(),[](const Leader& a,const Leader& b) { return a.kills>b.kills; });
    if(leaders.size()>5) leaders.resize(5);
}

// GameClient::BroadcastFactionData @0052fb00: faction, who splashed them, who
// soaked them, the bounty text, and whether the event runs.
inline wire::Bytes faction_data(const Session& s) {
    const auto from=[&](uint16_t mod) { const auto f=mod_faction.find({s.id,mod}); return playmod_manager::has(s,mod) && f!=mod_faction.end()?f->second:0; };
    const auto& m=score(s); const bool on=running();
    return wire::update(1,wire::variants({V::str("OnFactionDataChanged"),V::sint(on?m.faction:0),V::sint(from(hit_mod)),V::sint(from(wet_mod)),
        V::str("bountyLevel|"+std::to_string(on?bounty_level(m):0)+"\nbountyScore|"+std::to_string(on?bounty_score(m):0)+"\n"),V::sint(on)}),int32_t(s.id),0);
}
inline void broadcast(const Session& s) { const auto b=faction_data(s); side::each_player([&](ENetPeer* p,Session&) { send_bytes(p,b); }); }

inline std::string money(int64_t n) {
    auto digits=std::to_string(n);
    for(int at=int(digits.size())-3;at>0;at-=3) digits.insert(size_t(at),",");
    return digits;
}
inline std::string dhms(int64_t t,bool days) {
    std::string out;
    if(days) out=std::to_string(t/86400)+" days "+std::to_string(t%86400/3600)+" hours ";
    return out+std::to_string(t%3600/60)+" minutes "+std::to_string(t%60)+" seconds";
}
// BalloonWarBroadcastNode::OnPlayerLoggedIn @004e77a0
inline std::string login_text(const Session& s) {
    const auto st=phase().status; const int f=score(s).faction;
    const std::string mine=f?"You are in Team "+team(f):"You need to be at least `9Level 10`` or a `9Supporter`` to be a part of Balloon Warz";
    if(st==prep) return "The `2Balloon Warz`` are coming! Start building your world and creating ammo for the war.\n"+mine;
    std::string out=st==war?"The `2Balloon Warz`` are here! Go splat some fools!\n":"The `2Balloon Warz`` are over! The winners are:\n";
    const auto r=ranking(); static const char* place[]={"1st: Team ","2nd: Team ","3rd: Team "};
    for(size_t i=0;i<3;++i) out+=place[i]+team(r[i])+(i?", with ":", leading with ")+money(points[size_t(r[i])])+" points.\n";
    return st==war?out+mine:out;
}
// ClientDialog::OnRequestFactionWarzBountyBoard @0066f780
inline std::string board_dialog(const Session& s) {
    std::string out="set_default_color|`o\nadd_label_with_icon|big|`wBalloon Warz``|left|"+std::to_string(board)+"|\nadd_spacer|small|\n";
    const auto text=[&](const std::string& line) { out+="add_textbox|`w"+line+"``|left|\n"; };
    const std::string close="end_dialog|bounty|Close||\n", spacer="add_spacer|small|\n";
    const auto p=phase(); const auto r=ranking();
    static const char* place[]={"1st","2nd","3rd"};
    const auto standings=[&] { for(size_t i=0;i<3;++i) text(std::string(place[i])+": "+team(r[i])+": "+money(points[size_t(r[i])])+" team points"); };
    if(p.status==unavailable) { text("The Balloon Warz are over... for now."); text("Check back again later!"); return out+spacer+close; }
    if(p.status==prep) {
        text("The war is starting soon, get out your `5Balloon-O-Matics`` and prepare those balloons!");
        text("Time left before the war begins: "+dhms(p.left,true));
        return out+spacer+close;
    }
    if(p.status==ended) {
        text("The Balloon Warz are over... for now."); text("Team Scores:"); standings(); out+=spacer;
        const auto& m=score(s);
        if(!m.faction) text("You didn't participate in the war.");
        else {
            const auto rank=size_t(std::find(r.begin(),r.end(),m.faction)-r.begin());
            text("You were on team: "+team(m.faction)); text(std::string("Congratulations you came in ")+place[rank]+"!");
            if(!m.claimed) out+=spacer+"add_button|bwtrophy|`wClaim Trophy``|noflags|0|0|\n"; // [I] hidden once claimed
        }
        return out+spacer+close;
    }
    text("Current Standings:"); standings(); out+=spacer;
    text("Time remaining for current leaderboard challenge: "+dhms(3600-board_time()%3600,false));
    text("Current leaderboard positions");
    refresh_leaders();
    if(leaders.empty()) text("Nobody has scored a hit yet!");
    for(size_t i=0;i<leaders.size();++i) text("#"+std::to_string(i+1)+" "+leaders[i].name+" with "+std::to_string(leaders[i].kills)+" hits");
    text("You have "+std::to_string(board_kills(s))+" hits"); out+=spacer;
    text("Time left in war: "+dhms(p.left,true));
    return out+spacer+close;
}
// GiveEndPrize @004e0120: the error code, 0 when the trophy was given.
inline int give_trophy(ENetPeer* peer,Session& s) {
    auto& m=score(s);
    if(m.claimed) return -2;
    if(!m.faction) return -4;
    if(phase().status!=ended) return -5;
    const auto r=ranking(); const int rank=int(std::find(r.begin(),r.end(),m.faction)-r.begin());
    // The reference table lists Punch, Grow, Build while faction 1 is Grow; the
    // number is kept as it was.
    side::give(peer,s,uint16_t((rank+m.faction*3+0xa63)*2),1);
    m.claimed=true;
    return 0;
}

// ---------------------------------------------------------------- jammers
struct Jammer { float timer=5; int shown=5; uint64_t at=0; bool counting=false, pending=false; };
inline std::map<std::pair<std::string,size_t>,Jammer> jammers;
// Tile::ApplyDamage @0078dfc0: while the event runs a hit asks for a five second switch.
inline bool delay_toggle(uint16_t item,size_t tile) {
    if((item!=balloon_jammer && item!=consumable_jammer) || !running()) return false;
    auto& j=jammers[{travel::world(),tile}];
    j.pending=!j.pending; j.shown=99; j.at=side::now_ms();
    j.timer=5;                                                       // reference counts -5..0 for an active one
    return true;
}
inline void everybody(const std::string& text) { side::each_player([&](ENetPeer* p,Session& s) { say(p,text); side::bubble(p,s.id,text); }); }
inline void note(const std::string& text) { side::each_player([&](ENetPeer* p,Session&) { side::notify(p,text,"",""); }); }
inline void update_jammers(uint64_t now) {
    for(auto it=jammers.begin();it!=jammers.end();) {
        auto& [where,j]=*it;
        if(!worlds.rooms.count(where.first)) { it=jammers.erase(it); continue; }
        bool gone=false;
        side::in_room(where.first,[&] {
            auto& g=room().game; const auto item=g.foreground[where.second];
            if(item!=balloon_jammer && item!=consumable_jammer) { gone=true; return; }
            const bool on=g.fixture_tiles.count(where.second) && (g.fixture_tiles.at(where.second).flags&0x40);
            // The other jammer already covering the world keeps this one quiet.
            const bool quiet=session_rules::jammer_active(item==balloon_jammer?consumable_jammer:balloon_jammer);
            const auto name=side::item_name(item);
            const auto clocks=[&](bool start) { side::each_player([&](ENetPeer* p,Session& s) { adventure::countdown(p,s,start,5); }); };
            if(!j.pending) {
                if(j.counting && !quiet) { note("Countdown cancelled!"); clocks(false); }
                gone=true; return;
            }
            if(!j.counting) {
                j.counting=true; j.at=now;
                if(!quiet) { note(on?"Warning! "+name+" about to de-activate!":name+" activation sequence initiating!"); clocks(true); }
            }
            const float left=5-float(now-j.at)/1000;
            if(left>0) {
                const int shown=int(left)+1;
                if(shown<j.shown) { j.shown=shown; if(!quiet) everybody(name+(on?" de-activating in ":" activating in ")+std::to_string(shown)); }
                return;
            }
            g.fixture_tiles[where.second].flags^=0x40;
            side::publish(where.second);
            if(!quiet) {
                everybody(name+(on?" is de-activated, commence the carnage!":" is active!"));
                note(name+(on?" is de-activated! Commence the carnage!":" is active!"));
            }
            gone=true;
        });
        if(gone) it=jammers.erase(it); else ++it;
    }
}
inline bool jammed() { return session_rules::jammer_active(balloon_jammer) || session_rules::jammer_active(consumable_jammer); } // IsBalloonJammed @00589690

// ----------------------------------------------------------------- throws
inline bool is_balloon(uint32_t item) { return item==small_balloon || item==medium_balloon || item==large_balloon; }
inline int balloon_points(uint16_t item) { return item==small_balloon?1:item==medium_balloon?2:item==large_balloon?5:0; }
// GameWorld::BroadcastEffectV2 @00589410
inline wire::Bytes effect_v2(uint8_t id,side::Point at,float angle,float main,int delay) {
    auto b=wire::update(splat_effect,{},0,0);
    b[7]=id; wire::put32(b,24,uint32_t(delay)); wire::put_float(b,28,at.x); wire::put_float(b,32,at.y);
    wire::put_float(b,36,main); wire::put_float(b,44,angle);
    return b;
}
// BalloonWarsUserScoreNode::OnHitEnemy @004e2ef0
inline void hit_enemy(ENetPeer* peer,Session& s,const Session& target,uint16_t item) {
    int won=balloon_points(item);
    say(peer,"You have hit an enemy! Your team is awarded "+std::to_string(won)+" points!");
    std::string text="A hit!";
    if(const int bonus=bounty_score(score(target))) {
        won+=bonus; text="BOUNTY CLAIMED! : "+std::to_string(bonus)+" bonus team points";
        say(peer,text);
    }
    side::bubble(peer,s.id,text);
    points[size_t(faction(s))]+=won;
    if(!side::random(4)) { side::give(peer,s,fragment,1); say(peer,"A Balloon Fragment Dropped"); }     // GiveToken @004e03a0
    const int before=bounty_level(score(s));
    add_kill(s);
    const int after=bounty_level(score(s));
    if(before!=after) {
        const std::string line=after==1?"SPLAT ATTACK! You now have a Bounty.":"DRENCHENATOR! Your Bounty increases.";
        side::each_player([&](ENetPeer* p,Session&) { side::bubble(p,s.id,line); });
    }
    if(after) broadcast(s);
}
// OnHit @004e09e0
inline void was_hit(ENetPeer* peer,Session& s,uint16_t item,int by) {
    const auto now=side::now_ms();
    for(const auto [mod,source]:{std::pair<uint16_t,uint16_t>{hit_mod,0},{wet_mod,item}}) if(!playmod_manager::has(s,mod)) {
        playmod_manager::apply(peer,s,playmod_manager::add(s,source,mod,0,now));
        mod_faction[{s.id,mod}]=by;
    }
    score(s).streak=0;                                               // a claimed bounty restarts the streak
    broadcast(s);
}
inline bool throw_balloon(ENetPeer* peer,Session& s,uint16_t item,int x,int y) {
    if(!s.inventory.quantity(item)) return true;
    const auto refuse=[&](const std::string& text) { side::bubble(peer,s.id,text); side::send_inventory(peer,s); return true; };
    if(jammed()) { side::send_inventory(peer,s); return true; }             // the reference says nothing here
    if(playmod_manager::has(s,wet_mod)) return refuse("You can't throw those while wet, go find a towel to dry off first!");
    if(playmod_manager::has(s,immunity_mod)) return refuse("You're immune to balloons, that includes throwing them!");
    // HandleTileChangeRequest @005b0700: the first enemy on the tile, else whoever stands there.
    ENetPeer* tp=nullptr; Session* target=nullptr;
    side::each_player([&](ENetPeer* p,Session& o) {
        if(&o==&s || o.respawn_at || side::tile_of(o)!=size_t(y*100+x)) return;
        const bool enemy=faction(o) && faction(o)!=faction(s) && !playmod_manager::has(o,hit_mod);
        if(!target || enemy) { target=&o; tp=p; }
    });
    s.inventory.remove(item,1); side::send_inventory(peer,s);
    side::positioned(s,"audio/swoosh.wav");
    const side::Point at{x*32+8.f+side::random(17),y*32+8.f+side::random(17)};
    side::world_packet(side::throw_to_position(s.id,at,item));
    const int mine=faction(s), colour=mine?mine:side::random_range(1,4);
    const float angle=float(std::atan2(at.y-(s.y+15),at.x-(s.x+10))*180/3.14159265358979);
    for(int i=0,n=item==medium_balloon?2:item==large_balloon?5:1;i<n;++i)
        side::world_packet(effect_v2(uint8_t(colour),i?side::Point{at.x+side::random(33)-16,at.y+side::random(33)-16}:at,angle,i?0.f:1.f,300));
    const auto& tiles=room().game.fixture_tiles;
    if(const auto t=tiles.find(size_t(y*100+x)); t!=tiles.end() && (t->second.flags&gameplay::World::fire)) families::put_out_fire(peer,s,unsigned(y*100+x));
    if(!target) return true;
    if(!mine && war_on()) side::bubble(peer,s.id,"You don't have a `2Balloon Warz`` team! Your balloons won't count!");
    if(!mine || !faction(*target) || faction(*target)==mine || !war_on()) return true;
    if(playmod_manager::has(*target,immunity_mod) || playmod_manager::has(*target,proof_mod)) return true;
    if(!playmod_manager::has(*target,hit_mod)) { hit_enemy(peer,s,*target,item); was_hit(tp,*target,item,mine); }
    else if(!playmod_manager::has(*target,wet_mod)) was_hit(tp,*target,item,mine);
    return true;
}
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(x<0 || y<0 || x>99 || y>59) return false;
    const auto fg=room().game.foreground[size_t(y*100+x)];
    if(item==32 && fg==board) { social::dialog(peer,board_dialog(s)); return true; }
    const float dx=(s.x+10)-(x*32+16), dy=(s.y+15)-(y*32+16);
    if(is_balloon(item)) return std::sqrt(dx*dx+dy*dy)/32>10.5f || throw_balloon(peer,s,uint16_t(item),x,y);
    if(item==repellent) {                                            // 005c3900; the rest is an ordinary consumable
        const auto refuse=[&](const std::string& text) { side::bubble(peer,s.id,text); side::send_inventory(peer,s); return true; };
        if(!war_on()) return refuse("This is useless right now, wait for the next war to begin.");
        if(playmod_manager::has(s,cooldown_mod) || playmod_manager::has(s,proof_mod)) return refuse("You recently used your repellent, you need to wait a bit.");
    }
    return false;
}
// The Towel Rack Checkpoint dries players off (HandleTileActivateRequest @00598450).
inline void touched_checkpoint(ENetPeer* peer,Session& s,uint16_t item) {
    if(item==towel_rack && war_on() && playmod_manager::has(s,wet_mod)) playmod_manager::apply(peer,s,playmod_manager::remove(s,wet_mod));
}
// OnPunchedProviderWithFruit @0059c9b0: 80/15/5 percent.
inline bool station_yield(uint16_t fg,uint16_t& item,std::string& refusal) {
    if(fg!=station) return true;
    if(!running()) { refusal="`5[`2This only works during Balloon Warz``]``"; return false; }
    const int roll=side::random(100);
    item=roll<80?small_balloon:roll<95?medium_balloon:large_balloon;
    return true;
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string&,const std::map<std::string,std::string>& f) { // HandleFWBounty @006698c0
    const auto get=[&](const char* k) { auto i=f.find(k); return i==f.end()?std::string():i->second; };
    if(get("dialog_name")!="bounty") return false;
    if(get("buttonClicked")=="bwtrophy" && !give_trophy(peer,s)) say(peer,"Congratulations you have received your trophy!");
    return true;
}
inline void on_enter(ENetPeer* peer,Session& s) {
    if(!running()) return;
    auto& m=score(s);
    // OnFactionAssigned @00584830: level 10 or a supporter gets a random team.
    if(!m.faction && phase().status!=ended && (s.level>=10 || crafting::supporter(s))) m.faction=side::random_range(1,4);
    if(greeted.insert(s.id).second) say(peer,login_text(s));
    if(war_on() && !playmod_manager::has(s,immunity_mod)) playmod_manager::apply(peer,s,playmod_manager::add(s,0,immunity_mod,0,side::now_ms())); // AddClient 005aa4fa
    broadcast(s);
    side::each_player([&](ENetPeer*,Session& o) { if(&o!=&s) send_bytes(peer,faction_data(o)); }); // SendAllNetObjects @00591984
}
inline void on_leave(ENetPeer*,Session&) {}
inline void tick(uint64_t now) {
    static uint64_t last=0;
    update_jammers(now);
    if(now<last+1000) return;
    last=now;
    refresh_cycle();
    static bool was_running=false; const bool on=running();
    // The phase messages: StartPrep logon @004713b0, StartWar @00471670, EndWar
    // @00471930, and three seconds later DeclareWinners @00474cc0.
    static int last_status=-1; static uint64_t winners_at=0; const int status=phase().status;
    if(last_status>=0 && status!=last_status) {
        if(status==prep) announce("The `2Balloon Warz`` are coming. Get your `5Balloon-O-Matics`` and start building your worlds.");
        if(status==war) announce("Let the `2Balloon Warz`` begin!");
        if(status==ended) { close_board(); announce("The `2Balloon Warz`` have ended, Winners will be announced shortly."); winners_at=now+3000; }
    }
    last_status=status;
    if(status==war) refresh_leaders();
    if(closed_at && now>closed_at) declare_winners();
    if(winners_at && now>winners_at) {
        winners_at=0;
        static constexpr std::pair<size_t,size_t> pairs[]={{1,2},{2,3},{1,3}};
        for(const auto& [a,b]:pairs) if(points[a]==points[b]) ++points[side::random(2)?a:b]; // CheckForEqualityAndAdd
        const auto r=ranking(); const auto of=[&](int i) { return std::to_string(points[size_t(r[size_t(i)])]); };
        announce("Congratulations! Team "+team(r[0])+" has won the war with "+of(0)+" points.\nRunner Up is Team "+team(r[1])+" with "+of(1)
            +" points.\nIn Last place is Team "+team(r[2])+" with "+of(2)+" points.");
    }
    for(auto it=owed.begin();it!=owed.end();) {
        const auto o=side::online_by_key(it->first);
        if(!o || o->world.empty()) { ++it; continue; }
        const auto item=it->second; it=owed.erase(it);
        side::in_room(o->world,[&] { side::give(o->peer,*o->s,item,1); });
    }
    // OnPlaymodEnded @004e06f0: tell the world when a splash wears off.
    for(auto it=mod_faction.begin();it!=mod_faction.end();) {
        bool keep=false;
        for(const auto& o:side::online()) if(o.s->id==it->first.first) {
            keep=playmod_manager::has(*o.s,it->first.second);
            if(!keep) side::in_room(o.world,[&] { broadcast(*o.s); });
        }
        if(keep) ++it; else it=mod_faction.erase(it);
    }
    if(on!=was_running) for(const auto& o:side::online()) side::in_room(o.world,[&] { if(on) on_enter(o.peer,*o.s); else broadcast(*o.s); });
    was_running=on;
}
inline void self_test() {
    using side::expect;
    expect(phase_at(start_time).status==prep && phase_at(start_time+86400).status==war && phase_at(start_time+5*86400).status==ended
        && phase_at(start_time+12*86400).status==unavailable && phase_at(start_time+28*86400).status==prep,"warz schedule");
    const int kept=forced; forced=war; clear();
    {
        side::TestWorld t("WARZTEST",{{balloon_jammer,12},{board,17}});
        Session a,b; auto* pa=t.add(a,801,"Wade",20,20); auto* pb=t.add(b,802,"Wes",23,20);
        a.level=b.level=10;
        on_enter(pa,a); on_enter(pb,b);
        expect(faction(a) && playmod_manager::has(a,immunity_mod) && t.sent("OnFactionDataChanged") && t.sent("Go splat some fools"),"warz entry");
        score(a).faction=1; score(b).faction=3;
        a.inventory.add(small_balloon,5); a.inventory.add(large_balloon,5);
        tile_action(pa,a,small_balloon,23,20);
        expect(t.sent("You're immune to balloons") && a.inventory.quantity(small_balloon)==5,"immune thrower");
        playmod_manager::remove(a,immunity_mod); playmod_manager::remove(b,immunity_mod);
        score(b).streak=40; score(a).streak=19;
        tile_action(pa,a,large_balloon,23,20);
        expect(points[1]==85 && score(b).streak==0 && score(a).kills==1 && playmod_manager::has(b,wet_mod) && playmod_manager::has(b,hit_mod)
            && t.sent("80 bonus team points") && t.sent("SPLAT ATTACK"),"hit with a doubled bounty");
        tile_action(pa,a,small_balloon,23,20);
        expect(points[1]==85,"a splashed player is safe");
        touched_checkpoint(pb,b,towel_rack); expect(!playmod_manager::has(b,wet_mod),"towel");
        expect(board_dialog(a).find("#1 Wade with 1 hits")!=std::string::npos,"leaderboard");
        expect(give_trophy(pa,a)==-5,"no trophy during the war");
        close_board(); declare_winners();
        expect(t.sent("#1. `3Wade`` with 1 hits") && owed.size()==2 && owed[0].second==4946 && owed[1].second==board && leaders.empty(),"hourly winners");
        owed.clear();
        room().game.foreground[100]=balloon_jammer;
        expect(delay_toggle(balloon_jammer,100) && !jammed(),"jammer waits");
        const auto now=side::now_ms();
        update_jammers(now); update_jammers(now+4900); expect(!jammed(),"jammer still counting"); update_jammers(now+5001); expect(jammed(),"jammer on");
        forced=ended;
        expect(!give_trophy(pa,a) && a.inventory.quantity(5324)==1 && give_trophy(pa,a)==-2,"trophy once");
    }
    clear(); jammers.clear(); greeted.clear(); forced=kept;
}
} // namespace faction_warz
