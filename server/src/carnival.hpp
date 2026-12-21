// SPDX-License-Identifier: MIT
#pragma once
// Carnival mini-games: AH_Carnival, CarnivalGame and CarnivalGameDef
// (references/server-binaries/.../by_class/AH_Carnival.c, CarnivalGame.c).
// Auto-holiday 0; its start/welcome/end lines live in auto_holidays.hpp.
//
// The reference does not build the CARNIVAL world in code: the world balancer
// imports carnival.map (side-systems.md "World balancer"), and SetupCarnival
// only edits a few tiles of that map. carnival.map is not among the reference
// files, so the games run in any world that contains the doors named in the
// game table (queue/start/exit door ids) while the Carnival holiday is active.
//
// The timer and score use GameClient::CountdownEvent @00530120:
// OnCountdownStart(uint seconds, int score) / OnCountdownEnd() (5.63
// NetAvatar::OnCountdownStart 0x14050d330) and game packet 0x1c event 7 for a
// score change (5.63 HandleBattleEvent 0x14054e5f0).
// DispatchGameComplete @008f3fc0 is telemetry only.

namespace achievements {
inline std::vector<uint8_t> credit(PlayerProgress& p,uint8_t id,int64_t n,bool max);
inline void announce(ENetPeer* peer,Session& s,const std::vector<uint8_t>& ids);
}

namespace carnival {
using V=wire::Variant;
using Rnd=std::function<int(int)>; // Random(n): [0,n)

constexpr uint16_t golden_ticket=1898, tent=1910, bullseye=1908, card_back=1916, spikeball=2568;
constexpr uint16_t evil_eye=1226, creepstone=1222, disabled_platform=1224;
constexpr uint16_t sign_tile=1906, forcefield=1162, calliope=1942, death_spikes=162, lava=4;
constexpr uint16_t bonus_prize=3532, pinwheel=3158, globe=3802, jesters_cap=2980, licorice_rod=3010;
constexpr uint16_t up_flag=0x40; // Tile flag the games toggle (target up, platform/maze cell open).

inline const std::pair<uint16_t,const char*> catalog_names[]={
    {golden_ticket,"Golden Ticket"},{tent,"Carnival Tent"},{bullseye,"Bullseye"},{card_back,"Card Block - Back"},
    {spikeball,"Carnival Spikeball"},{evil_eye,"Evil Eye"},{creepstone,"Creepstone Platform"},
    {disabled_platform,"Disabled Platform"},{sign_tile,"Carnival Sign"},{forcefield,"Forcefield"},
    {calliope,"Calliope"},{death_spikes,"Death Spikes"},{lava,"Lava"},{bonus_prize,"Funtime Block"},
    {pinwheel,"Carnival Pinwheel"},{globe,"Globe"},{jesters_cap,"Jester's Cap"},{licorice_rod,"Licorice Rod"},
    {742,"Card Block - Spade"},{744,"Card Block - Club"},{746,"Card Block - Heart"},{748,"Card Block - Diamond"},
    {1918,"Card Block - Pentagon"},{1920,"Card Block - Star"},{1922,"Card Block - Sizzle"},{1924,"Card Block - Plus"},
    {1890,"Yellow Pennant"},{1894,"Lion Block"},{1892,"Lion Taming Whip"},{1886,"Blue Pennant"},
    {1896,"Elephant Block"},{1934,"Orbs Of Elixir"},{1884,"Red Pennant"},{1880,"Carnival Awning"},
    {1936,"Blazing Electro Wings"},{1878,"Carnival Wallpaper"},{1930,"Ringmaster Suit"},
    {1940,"Diamond Rocket Shoes"},{1888,"Green Pennant"},{1928,"Ringmaster Hat"},{1944,"Diamond Diaper"},
    {1914,"Carnival Platform"},{1938,"Diamond Wings"},{1882,"Carnival Block"},{1872,"Funhouse Mirror"},
    {2238,"Carnival Pipe"},{2220,"Tiny Tank"},{2216,"Edvoid's Fire-Nado"},{2570,"Carny Vest"},{2572,"Flame Scythe"}};

// CarnivalGameDef (0x50 bytes): type, play rect, queue/start/exit door ids,
// seconds, common/uncommon/rare prize, target score, interval ms.
enum Type : uint8_t { gallery=0, growganoth=1, lion=2, concentration=3, maze=4, race=5, bounce=6 };
struct Def {
    Type type; int x,y,w,h;
    const char *queue,*start,*exit;
    int seconds; uint16_t common,uncommon,rare; int target,interval;
};
// AH_Carnival::AH_Carnival @008ca290 (door strings at 0x99a17e..0x99a240).
// Type 2 (UpdateLion @008f3cf0, tile 1894 pacing a row) has no row here, so
// no game runs it and it is not implemented.
inline const Def defs[9]={
    {gallery,37,45,7,9,"135HGAMM","136HGAMM","137HGAMM",30,1890,1894,1892,30,4000},
    {gallery,69,45,7,9,"984GFTAS","985GFTAS","986GFTAS",30,1886,1896,1934,30,4000},
    {growganoth,1,22,5,32,"GLG723","GLG724","GLG725",40,1884,1880,1936,0,3000},
    {growganoth,94,22,5,32,"GLG721","GLG722","GLG720",40,1878,1930,1940,0,3000},
    {concentration,37,27,9,9,"DGF623","DGF624","DGF625",60,1888,1928,1944,0,0},
    {concentration,62,27,9,9,"JKF915","JKF914","JKF913",60,1914,1906,1938,0,0},
    {maze,14,24,11,9,"ZDJ803","ZDJ804","ZDJ805",40,1882,1872,1942,0,0},
    {race,3,9,29,7,"RFI762","RFI763","RFI764",60,2238,2220,2216,0,0},
    {bounce,77,19,10,17,"MJ472F","MJ473F","MJ475F",60,2568,2570,2572,0,0}};
constexpr const char* bounce_second_start="MJ474F"; // ResetBounceGame @008f0cf0 (0x99ef10)
// AH_Carnival::ClientUsedDoor @008c9b00 compares (operands at 0x8c9c34,
// 0x8c9e05, 0x8c9ee8 in the binary): WASTE987, FJA982, PKW092.
constexpr const char* waste_door="WASTE987";
constexpr const char* waste_target="WASTE986";
constexpr const char* paid_doors[]={"FJA982","PKW092"};

// CarnivalTarget (12 bytes): x, y, state (0 down, 1 up, 2 going down this
// update), points/card value/owner net id at +4, timer at +8.
struct Target { int x=0,y=0; uint8_t state=0; int value=0; int timer=0; };
// CarnivalGame::CarnivalGame @008f0240: shooting gallery targets (rect-relative).
inline const Target gallery_targets[10]={{0,7,0,1},{2,7,0,1},{4,7,0,1},{6,7,0,1},{5,5,0,2},{3,5,0,2},{1,5,0,2},
                                         {2,3,0,3},{4,3,0,3},{3,1,0,5}};
// ResetConcentration @008f3300: card values at 0x99f5b0.
inline const uint16_t card_values[8]={746,742,744,748,1918,1920,1922,1924};
// RandomDeathRaceChallenge @008f21a0: 3x3 obstacles (0x99ef17..0x99efdf), row-major.
inline const char* const race_patterns[21]={".........","....*....","......***","......LLL","LLL......","L.......L",
    "*.......*","..L...L..","..*...*..","....L..L.","L..L.L..L","......*.*",".....LL..","*........","..*......",
    "...L..L..",".*.......",".....*...","...*.....","...L.....",".....L..."};

struct Game {
    const Def* def=nullptr;
    bool active=false, died=false;   // this+0, this+1
    uint32_t player=0, queued=0;     // this+0x20, this+0x28 (connection ids)
    std::vector<Target> targets;     // this+0x30
    std::vector<uint32_t> players;   // this+0x48 (types 5/6; 0 = removed)
    int score=0;                     // this+0x60 (100 = finished for timed games)
    uint32_t id=0;                   // this+0x64
    int64_t remaining=0;             // this+0x68 ms
    uint64_t last=0;                 // this+0x6c tick
    int timer=0;                     // this+0x70
};
inline Game make_game(const Def& d) {
    Game g; g.def=&d;
    if(d.type==gallery) g.targets.assign(std::begin(gallery_targets),std::end(gallery_targets));
    if(d.type==concentration) for(int i=0;i<16;++i) g.targets.push_back({(i&3)*2+1,(i>>2)*2+1,0,0,0});
    return g;
}
inline bool multi(const Def& d) { return d.type==race || d.type==bounce; }
inline bool in_rect(const Def& d,int x,int y) { return x>=d.x && x<d.x+d.w && y>=d.y && y<d.y+d.h; } // IsInMyRect @008f01a0

// ------------------------------------------------------------ tiles
using Changes=std::vector<size_t>;
inline size_t at(int x,int y) { return size_t(y*100+x); }
inline bool has_flag(const gameplay::World& w,size_t i,uint16_t f) {
    const auto t=w.fixture_tiles.find(i); return t!=w.fixture_tiles.end() && (t->second.flags&f);
}
inline void note(Changes& c,size_t i) { if(std::find(c.begin(),c.end(),i)==c.end()) c.push_back(i); }
// CarnivalGame::ForceTileFlag @008f0bf0.
inline void force_flag(gameplay::World& w,size_t i,uint16_t f,bool on,Changes& c) {
    if(has_flag(w,i,f)==on) return;
    auto& flags=w.fixture_tiles[i].flags;
    flags=on?uint16_t(flags|f):uint16_t(flags&~f);
    note(c,i);
}
// Tile::Set (ForceTile @008f0c70): new item, flags and extra cleared (water and lock link kept).
inline void force_tile(gameplay::World& w,size_t i,uint16_t id,Changes& c) {
    if(w.foreground[i]==id) return;
    w.foreground[i]=id; w.damage.erase(i);
    if(auto t=w.fixture_tiles.find(i); t!=w.fixture_tiles.end()) { t->second.flags&=uint16_t(2|gameplay::World::water); t->second.extra.clear(); }
    note(c,i);
}
// Tile::SetItemID: new item, flags kept.
inline void set_item(gameplay::World& w,size_t i,uint16_t id,Changes& c) { w.foreground[i]=id; note(c,i); }

// AH_Carnival::SetupCarnival @008cc4c0 / WorldLoadedOutsideHoliday @008cd2c0:
// entrance forcefields 0x80, calliopes 0x40 on while the holiday runs.
inline void setup_tiles(gameplay::World& w,bool on,Changes& c) {
    for(auto i:{at(53,53),at(59,53)}) if(w.foreground[i]==forcefield) force_flag(w,i,0x80,on,c);
    for(auto i:{at(62,53),at(50,53),at(62,53),at(55,45),at(57,45)}) if(w.foreground[i]==calliope) force_flag(w,i,up_flag,on,c);
}
inline size_t sign_index() { return at(55,53); }
inline const char* sign_text(bool on) { return on?"Welcome to the `8Carnival!``":"See you next time!"; }

// ------------------------------------------------------------ shooting gallery
// ResetShootingGallery @008f0a70.
inline void gallery_reset(Game& g,gameplay::World& w,Changes& c) {
    for(auto& t:g.targets) { t.state=0; force_flag(w,at(g.def->x+t.x,g.def->y+t.y),up_flag,false,c); }
}
// PickRandomOffTarget @008f00f0.
inline size_t pick_off_target(const Game& g,const Rnd& rnd) {
    int up=0; for(const auto& t:g.targets) up+=t.state!=0;
    if(up>=int(g.targets.size())-1) return 0;
    for(;;) { const auto i=size_t(rnd(int(g.targets.size()))); if(!g.targets[i].state) return i; }
}
// UpdateShootingGallery @008f2f30: up targets count down; when none is left
// up, three more pop up for interval + 500 - 500 * points ms.
inline void gallery_update(Game& g,gameplay::World& w,unsigned dt,const Rnd& rnd,Changes& c) {
    int still_up=0;
    for(auto& t:g.targets) {
        if(!t.state) continue;
        if(unsigned(t.timer)>dt) { ++still_up; t.timer-=int(dt); continue; }
        t.state=2; force_flag(w,at(g.def->x+t.x,g.def->y+t.y),up_flag,false,c);
    }
    if(!still_up) for(int n=0;n<3;++n) {
        auto& t=g.targets[pick_off_target(g,rnd)];
        force_flag(w,at(g.def->x+t.x,g.def->y+t.y),up_flag,true,c);
        t.state=1; t.timer=g.def->interval+500-500*t.value;
    }
    for(auto& t:g.targets) if(t.state==2) t.state=0;
}
// PlayerPunched @008f77c0, type 0: a Bullseye that is up scores its points
// and drops on the next update; a Bullseye that is down costs its points (floor 0).
inline bool gallery_punch(Game& g,int x,int y) {
    for(auto& t:g.targets) {
        if(t.x!=x-g.def->x || t.y!=y-g.def->y) continue;
        if(!t.state) g.score=std::max(0,g.score-t.value);
        else { g.score+=t.value; t.timer=0; }
        return true;
    }
    return false;
}

// ------------------------------------------------------------ Growganoth climb
// ResetGrowganoth @008f19a0.
inline void growganoth_reset(Game& g,gameplay::World& w,const Rnd& rnd,Changes& c) {
    const auto& d=*g.def;
    for(int x=d.x;x<d.x+d.w;++x) for(int y=d.y;y<d.y+d.h;++y) {
        const auto i=at(x,y); const auto fg=w.foreground[i];
        if(fg==evil_eye) force_flag(w,i,up_flag,rnd(2)==0,c);
        else if(fg==creepstone || fg==disabled_platform) force_tile(w,i,rnd(2)==0?creepstone:disabled_platform,c);
        else if(fg==bullseye) force_flag(w,i,up_flag,true,c);
    }
}
// UpdateGrowganoth @008f3b30: every interval, up to 6 random tiles change
// (Evil Eye toggles 0x40, Creepstone <-> Disabled Platform), 500 tries at most.
inline void growganoth_update(Game& g,gameplay::World& w,unsigned dt,const Rnd& rnd,Changes& c) {
    const auto& d=*g.def;
    dt=std::min(dt,unsigned(d.interval));
    if(dt<unsigned(g.timer)) { g.timer-=int(dt); return; }
    g.timer=d.interval+g.timer-int(dt);
    size_t changed=0;
    for(int tries=500;tries>0 && changed<6;--tries) {
        const int y=d.y+rnd(d.h), x=d.x+rnd(d.w);
        const auto i=at(x,y); const auto fg=w.foreground[i];
        if(fg==evil_eye) { auto& f=w.fixture_tiles[i].flags; f^=up_flag; }
        else if(fg==creepstone) w.foreground[i]=disabled_platform;
        else if(fg==disabled_platform) w.foreground[i]=creepstone;
        else continue;
        ++changed; c.push_back(i);
    }
}

// ------------------------------------------------------------ concentration
// ResetConcentration @008f3300: all cards face down, each value on two random cards.
inline void concentration_reset(Game& g,gameplay::World& w,const Rnd& rnd,Changes& c) {
    for(auto& t:g.targets) { t.state=0; t.value=0; force_tile(w,at(g.def->x+t.x,g.def->y+t.y),card_back,c); }
    for(auto value:card_values) for(int n=0;n<2;++n) {
        Target* t=nullptr;
        do t=&g.targets[size_t(rnd(16))]; while(t->value);
        t->value=value;
    }
}
// ConcentrationPunched @008f73f0. Returns true when every pair is found.
inline bool concentration_punch(Game& g,gameplay::World& w,int x,int y,Changes& c) {
    int revealed=0, matched=0, open_value=0;
    for(const auto& t:g.targets) { if(t.state==2) { ++revealed; open_value=t.value; } else matched+=t.state==1; }
    const int all=int(g.targets.size());
    if(matched==all) return true;
    if(w.foreground[at(x,y)]!=card_back) return false;
    if(revealed==2) {
        for(auto& t:g.targets) if(t.state==2) { set_item(w,at(g.def->x+t.x,g.def->y+t.y),card_back,c); t.state=0; }
        revealed=0;
    }
    const int index=(x-g.def->x-1)/2+((y-g.def->y-1)/2)*4;
    if(index<0 || index>=all) return false;
    auto& card=g.targets[size_t(index)];
    set_item(w,at(x,y),uint16_t(card.value),c);
    card.state=2;
    if(revealed==1 && open_value==card.value) {
        ++g.score;
        for(auto& t:g.targets) if(t.value==open_value) { t.state=1; matched+=1; }
    }
    return matched>=all;
}

// ------------------------------------------------------------ mirror maze
// KnockdownMirrorWall @008efef0: joins the cell at (x,y) with the cell two
// steps in direction d (0 right, 1 down, 2 left, 3 up) when their sets differ.
// Returns 0xff when nothing was joined, else the cells still outside the
// start set (0xff); walls are 0xfe.
inline int knockdown(std::vector<uint8_t>& m,int w,int h,int x,int y,int d) {
    int tx=x, ty=y, wx=x, wy=y;
    if(d==0) { tx=x+2; wx=x+1; } else if(d==2) { tx=x-2; wx=x-1; }
    else if(d==1) { ty=y+2; wy=y+1; } else if(d==3) { ty=y-2; wy=y-1; }
    if(tx<0 || ty<0 || tx>=w || ty>=h) return 0xff;
    const uint8_t target=m[size_t(ty*w+tx)], source=m[size_t(y*w+x)];
    if(target==source) return 0xff;
    m[size_t(wy*w+wx)]=source;
    const uint8_t from=target!=0xff?target:source, to=target!=0xff?source:uint8_t(0xff);
    int left=0;
    for(auto& v:m) { if(v==from) v=to; left+=v<0xfe; }
    return left;
}
// ResetMirrorMaze @008f1c60: cells on even (x,y), start set at the bottom-left
// cell, random wall knockdowns until every cell joined the start set (the loop
// exit test is cut off in the decompile; inferred from KnockdownMirrorWall's
// return value), then vertical corridors longer than two get a side opening.
inline std::vector<uint8_t> maze_cells(int w,int h,const Rnd& rnd) {
    std::vector<uint8_t> m(size_t(w*h));
    for(int x=0;x<w;++x) for(int y=0;y<h;++y) {
        uint8_t v;
        if(x==0) v=(y&1)?uint8_t(0xfe):(y==h-1?uint8_t(0xff):uint8_t(w*y));
        else v=((x|y)&1)?uint8_t(0xfe):uint8_t(w*y+x);
        m[size_t(y*w+x)]=v;
    }
    for(int left=1;left!=0;) {
        const int rx=rnd(w), ry=rnd(h);
        const int r=knockdown(m,w,h,rx-1+((rx&1)==0),ry-1+((ry&1)==0),rnd(4));
        if(r!=0xff) left=r;
    }
    for(int cx=0;cx<w;cx+=2) {
        int run=0;
        for(int y=0;y<h;++y) {
            const bool left_closed=cx==0 || m[size_t(y*w+cx-1)]==0xfe;
            const bool right_closed=cx==w-1 || m[size_t(y*w+cx+1)]==0xfe;
            if(!(left_closed && right_closed && m[size_t(y*w+cx)]==0xff)) { run=0; continue; }
            if(++run<=2) continue;
            const int row=std::clamp((y-run+1)+rnd(run-1),0,h-1); // RandomRange(y-run+1, y)
            int dir=cx?rnd(2)*2-1:1;
            if(cx==w-1) dir=-1;
            m[size_t(row*w+cx+dir)]=0xff;
            run=(y-1)-row;
        }
    }
    return m;
}
// Maze cells to tiles: walls (0xfe) lose 0x40, open cells gain it; the start
// (bottom-left) cell is untouched and the exit (top-right) cell is opened.
inline void maze_apply(const Def& d,gameplay::World& w,const std::vector<uint8_t>& m,Changes& c) {
    for(int x=0;x<d.w;++x) for(int y=0;y<d.h;++y) {
        if((x==0 && y==d.h-1) || (x==d.w-1 && y==0)) continue;
        force_flag(w,at(d.x+x,d.y+y),up_flag,m[size_t(y*d.w+x)]!=0xfe,c);
    }
    force_flag(w,at(d.x+d.w-1,d.y),up_flag,true,c);
}

// ------------------------------------------------------------ death race
// RandomDeathRaceChallenge @008f21a0: '*' Death Spikes, 'L' Lava, '.' empty.
inline void race_obstacle(const Def& d,gameplay::World& w,int ox,int oy,const char* pattern,Changes& c) {
    for(int dx=0;dx<3;++dx) for(int dy=0;dy<3;++dy) {
        const char ch=pattern[dy*3+dx];
        force_tile(w,at(d.x+ox+dx,d.y+oy+dy),ch=='*'?death_spikes:ch=='L'?lava:uint16_t(0),c);
    }
}
// ResetDeathRace @008f25e0: six obstacles on the top lane, seven on the bottom.
inline void race_obstacles(const Def& d,gameplay::World& w,const Rnd& rnd,Changes& c) {
    for(int x=2;x!=26;x+=4) race_obstacle(d,w,x,0,race_patterns[rnd(21)],c);
    for(int x=1;x!=29;x+=4) race_obstacle(d,w,x,4,race_patterns[rnd(21)],c);
}

// ------------------------------------------------------------ spikeball brawl
// BouncePunched @008f06e0: punching an empty, unoccupied tile in the rect
// places the player's Spikeball and removes their previous one.
inline bool bounce_punch(Game& g,gameplay::World& w,uint32_t player,int x,int y,bool occupied,Changes& c) {
    const auto i=at(x,y);
    if(w.foreground[i] || occupied || !in_rect(*g.def,x,y)) return false;
    const uint32_t owner=std::find(g.players.begin(),g.players.end(),player)!=g.players.end()?player:0;
    Target* mine=nullptr;
    for(auto& t:g.targets) if(uint32_t(t.value)==owner) mine=&t;
    if(mine) {
        const auto old=at(mine->x,mine->y);
        if(w.foreground[old]==spikeball) force_tile(w,old,0,c);
        mine->x=x; mine->y=y;
    } else g.targets.push_back({x,y,0,int(owner),0});
    force_tile(w,i,spikeball,c);
    return true;
}
inline void bounce_clear(const Def& d,gameplay::World& w,Changes& c) {
    for(int x=d.x;x<d.x+d.w;++x) for(int y=d.y;y<d.y+d.h;++y) if(w.foreground[at(x,y)]==spikeball) force_tile(w,at(x,y),0,c);
}

// ------------------------------------------------------------ prizes and texts
// End @008f5460: common; 1/10 uncommon, 1/10 of those rare; then independent
// overrides 1/100 Carnival Pinwheel, 1/200 Globe, 1/1000 Jester's Cap or
// Licorice Rod. The tier is also the number of win effects.
struct Prize { uint16_t item; int tier; };
inline Prize roll_prize(const Def& d,const Rnd& rnd) {
    Prize p{d.common,1};
    if(rnd(10)==0) { p={d.uncommon,2}; if(rnd(10)==0) p={d.rare,3}; }
    if(rnd(100)==0) p={pinwheel,2};
    if(rnd(200)==0) p={globe,2};
    if(rnd(1000)==0) p={rnd(2)==0?jesters_cap:licorice_rod,4};
    return p;
}
// FloatToMoney(ms / 1000, 2).
inline std::string seconds_text(int64_t remaining_ms) {
    char buf[32]; std::snprintf(buf,sizeof buf,"%.2f",double(float(remaining_ms)/1000.f)); return buf;
}
// End @008f5460 result bubble; won tells whether the prize is given.
inline std::string result_text(const Def& d,int score,int64_t remaining_ms,const std::string& item,bool& won) {
    won=false;
    if(!d.target) {
        if(score!=100) return "`8You didn't make it in time!`` No prize for you!";
        won=true;
        return std::string(d.type==bounce?"`8You beat everybody with ":"`8You finished with ")+seconds_text(remaining_ms)
            +" seconds left. You win a `2"+item+"``!";
    }
    if(score<d.target) return "`8You only scored "+std::to_string(score)+" points!`` No prize for you!";
    won=true;
    return "`8You scored "+std::to_string(score)+" points!`` You win a `2"+item+"``!";
}
inline std::string bonus_text(int wins,const std::string& item) {
    return "`8For your "+std::to_string(wins)+"th Carnival win, you get a bonus `2"+item+"``!";
}
inline std::string start_text(const Def& d) {
    switch(d.type) {
        case gallery: return "`8Good luck!`` Score "+std::to_string(d.target)+" to win a prize!";
        case growganoth: return "`8Good luck!`` Punch the target at the top to win a prize!";
        case concentration: return "`8Good luck!`` Find all the pairs to win a prize!";
        case maze: return "`8Good luck!`` Get to the end to win a prize!";
        case race: return "`8Good luck!`` Get to the end first to win a prize! If you're not first, you're last!";
        case bounce: return "`8Good luck!`` Punch to create Spikeballs, and slay your foes!";
        default: return "";
    }
}
// Achievements from End: Crack Shot 71, Disciple of Growganoth 72,
// Concentrated Power of Will 73, Seven Years Good Luck 74 (half the time left).
inline std::vector<uint8_t> win_achievements(const Game& g) {
    std::vector<uint8_t> out;
    const auto& d=*g.def;
    if(g.remaining>=int64_t(unsigned(d.seconds*1000)>>1)) { if(d.type==maze) out.push_back(74); if(d.type==concentration) out.push_back(73); }
    if(d.type==growganoth && !g.died) out.push_back(72);
    if(d.type==gallery && g.score>=d.target*2) out.push_back(71);
    return out;
}
enum class DoorKind { waste, paid, queue };
inline DoorKind door_kind(const std::string& dest) {
    if(dest==waste_door) return DoorKind::waste;
    for(auto id:paid_doors) if(dest==id) return DoorKind::paid;
    return DoorKind::queue;
}

// ------------------------------------------------------------ server state
struct WorldState { std::vector<Game> games; std::optional<bool> setup; };
inline std::map<std::string,WorldState> state;
inline std::map<uint32_t,unsigned> respawn;    // GameClient::SetRespawnPosition (connection id -> tile)
inline std::map<uint32_t,uint64_t> line;       // GameWorld::ShiftClientToEndOfList order
inline uint64_t line_counter=0;
inline std::map<std::string,int> wins;         // AchievementManager extra stat 0x7a (in memory)
inline std::map<uint32_t,uint64_t> punch_ready;// ResetLastPunchTimeToNow(1000)
inline uint64_t next_tick=0;
inline Rnd rnd=[](int n) { return side::random(n); };

struct Who { ENetPeer* peer=nullptr; Session* s=nullptr; explicit operator bool() const { return s; } };
inline Who who(uint32_t id) {
    if(!id) return {};
    for(auto& [peer,s]:room().players) if(s->id==id && peer->state==ENET_PEER_STATE_CONNECTED) return {peer,s};
    return {};
}
inline int door_tile(const std::string& id) {
    for(const auto& [i,sp]:room().specials) if(sp.id==id && social::door_item(room().game.foreground[i])) return int(i);
    return -1;
}
inline bool carnival_world() {
    for(const auto& d:defs) if(door_tile(d.queue)>=0) return true;
    return false;
}
inline void publish(const Changes& c) { for(auto i:c) side::world_packet(room().game.lock_update(i)); }
inline void bubble(const Who& w,const std::string& text) { if(w) side::bubble(w.peer,w.s->id,text); }
inline void positioned(const Session& s,const char* file) { broadcast_target(s.id,{V::str("OnPlayPositioned"),V::str(file)}); }
// CountdownEvent @00530120, sent to the player only; the sound is broadcast.
// The shooting gallery starts with score 0, the other games with -1 (no score).
inline void countdown(const Who& w,int kind,int seconds=0,int score=-1) {
    if(!w) return;
    if(kind==0) {
        call_target(w.peer,w.s->id,{V::str("OnCountdownStart"),V::uint(uint32_t(seconds)),V::sint(score)});
        positioned(*w.s,"audio/race_start.wav");
    }
    if(kind==1) { call_target(w.peer,w.s->id,{V::str("OnCountdownEnd")}); positioned(*w.s,"audio/race_end.wav"); }
}
inline wire::Bytes score_packet(uint32_t net_id,int score) {   // CountdownEvent(2, 0, score)
    auto b=wire::update(0x1c,{},int32_t(net_id),0);
    wire::put32(b,48,7); wire::put32(b,52,uint32_t(score));
    return b;
}
inline void warp_to(const Who& w,const char* door) {
    const int t=door_tile(door);
    if(w && t>=0) social::warp(*w.s,t%100,t/100);
}
inline void set_respawn(const Who& w,const char* door) { const int t=door_tile(door); if(w && t>=0) respawn[w.s->id]=unsigned(t); }
// ResetCheckpointToWhiteDoor.
inline void white_door(const Who& w) { if(!w) return; respawn.erase(w.s->id); w.s->checkpoint=unsigned(room().game.main_door()); }
inline void credit(const Who& w,uint8_t id) { if(w) achievements::announce(w.peer,*w.s,achievements::credit(w.s->progress,id,1,true)); }
inline bool take_ticket(const Who& w) {
    if(!w.s->inventory.remove(golden_ticket,1)) return false;
    side::send_inventory(w.peer,*w.s);
    return true;
}
inline bool has_free_slot(const Session& s) { return s.inventory.items.size()+2+(s.inventory.dirt?1:0)<s.inventory.slots; }
// GameWorld::GetPlayersInRect over the door's tile, oldest in line first.
inline std::vector<uint32_t> players_on(int tile) {
    std::vector<std::pair<uint64_t,uint32_t>> found;
    for(auto& [peer,s]:room().players)
        if(peer->state==ENET_PEER_STATE_CONNECTED && tile>=0 && side::tile_of(*s)==size_t(tile)) found.emplace_back(line[s->id],s->id);
    std::sort(found.begin(),found.end());
    std::vector<uint32_t> out; for(auto& f:found) out.push_back(f.second);
    return out;
}
inline bool in_play(const Def& d,const Session& s) { const auto t=side::tile_of(s); return in_rect(d,int(t%100),int(t/100)); }
inline bool playing(const Game& g,uint32_t id) { // IsPlayingThisGame @008f01e0
    if(multi(*g.def) && id && std::find(g.players.begin(),g.players.end(),id)!=g.players.end()) return true;
    return g.player==id;
}
inline void begin(Game& g);

// Collect up to four ticket holders from the queue door (ResetDeathRace
// @008f25e0, ResetBounceGame @008f0cf0); players left in the play rect go to the exit.
inline void clear_rect(Game& g) {
    const auto& d=*g.def;
    g.players.clear();
    for(auto& [peer,s]:room().players) if(in_play(d,*s)) { Who w{peer,s}; white_door(w); warp_to(w,d.exit); }
}
inline std::vector<Who> gather(Game& g,bool bounce_doors) {
    const auto& d=*g.def;
    std::vector<Who> ready;
    bool alternate=false;
    for(auto id:players_on(door_tile(d.queue))) {
        auto w=who(id); if(!w) continue;
        if(!w.s->inventory.quantity(golden_ticket)) {
            bubble(w,"You seem to have lost your `8Golden Ticket``!"); begin_death(*w.s,"carnival"); continue;
        }
        take_ticket(w); say(w.peer,"You spent 1 `8Golden Ticket``.");
        if(bounce_doors) { warp_to(w,alternate?bounce_second_start:d.start); alternate=!alternate; set_respawn(w,d.exit); }
        else { set_respawn(w,d.start); warp_to(w,d.start); }
        g.players.push_back(id); ready.push_back(w);
        if(ready.size()>3) break;
    }
    return ready;
}
inline void start_multi(Game& g,const std::vector<Who>& ready) {
    for(const auto& w:ready) { g.player=w.s->id; bubble(w,start_text(*g.def)); countdown(w,0,g.def->seconds); }
}

// Begin @008f3520.
inline void begin(Game& g) {
    if(g.active || !g.queued) return;
    const auto& d=*g.def;
    auto q=who(g.queued);
    if(!q) { g.queued=0; return; }
    if(!q.s->inventory.quantity(golden_ticket)) {
        bubble(q,"You seem to have lost your `8Golden Ticket``!");
        begin_death(*q.s,"carnival"); g.queued=0; return;
    }
    g.timer=0; g.died=false;
    if(!multi(d)) {
        g.player=g.queued;
        take_ticket(q); say(q.peer,"You spent 1 `8Golden Ticket``.");
        set_respawn(q,d.start); warp_to(q,d.start);
    }
    g.queued=0; g.active=true; g.score=0; g.remaining=int64_t(d.seconds)*1000;
    g.last=side::now_ms(); g.id=uint32_t(rnd(0x7ffffffe));
    Changes c; auto& w=room().game;
    switch(d.type) {
        case gallery: gallery_reset(g,w,c); break;
        case growganoth: growganoth_reset(g,w,rnd,c); break;
        case concentration: concentration_reset(g,w,rnd,c); break;
        case maze: maze_apply(d,w,maze_cells(d.w,d.h,rnd),c); break;
        case race: {
            clear_rect(g);
            const auto ready=gather(g,false);
            start_multi(g,ready);
            race_obstacles(d,w,rnd,c); publish(c);
            return;
        }
        case bounce: {
            clear_rect(g);
            const auto ready_ids=players_on(door_tile(d.queue));
            if(ready_ids.size()<2) {
                if(ready_ids.size()==1) if(auto lone=who(ready_ids[0])) side::overlay(lone.peer,"You need an opponent for the game to start!");
                g.active=false; return;
            }
            g.targets.clear(); // stale owner positions; not cleared in the reference
            start_multi(g,gather(g,true));
            bounce_clear(d,w,c); publish(c);
            return;
        }
        default: return;
    }
    publish(c);
    bubble(q,start_text(d));
    countdown(q,0,d.seconds,d.type==gallery?0:-1);
}

// End @008f5460: prize flow for the winner (or the solo player).
inline void finish(Game& g,const Who& p) {
    const auto& d=*g.def;
    white_door(p); warp_to(p,d.exit); countdown(p,1);
    const auto prize=roll_prize(d,rnd);
    bool won=false;
    bubble(p,result_text(d,g.score,g.remaining,side::item_name(prize.item),won));
    if(!won) return;
    for(auto id:win_achievements(g)) credit(p,id);
    if(d.type!=bounce) crafting::score(p.peer,*p.s,5,1); // AutoHoliday_ScoreChallenge(5, 1)
    life_goals::earn(p.peer,*p.s,10,1); // CarnivalGame::End: EarnQuestProgress(10, 1)
    auto give=[&](uint16_t item,const char* full,const char* tag) {
        if(p.s->inventory.add(item,1)) { side::send_inventory(p.peer,*p.s); log(printable(p.s->name)+" "+tag+" "+side::item_name(item)); return; }
        say(p.peer,full);
        gameplay::Result r; const auto t=side::tile_of(*p.s);
        room().game.spawn_scattered(r,int(t%100),int(t/100),item,1);
        for(const auto& packet:r.packets) side::world_packet(packet);
        log(printable(p.s->name)+" "+tag+" dropped "+side::item_name(item));
    };
    give(prize.item,"`4You didn't have room, so your prize fell on the floor!","carn-prize");
    gain_xp(p.peer,*p.s,5);
    const int n=++wins[side::key_of(*p.s)];
    if(n>199) quests::epic(p.peer,*p.s,26); // CarnivalGame::End: 200 Carnival wins
    if(n%50==0) {
        bubble(p,bonus_text(n,side::item_name(bonus_prize)));
        give(bonus_prize,"`4You didn't have room, so your bonus prize fell on the floor!","carn-bonus");
    }
    // BroadcastEffect 37..40 once per prize tier (200 ms apart and the random
    // 120-200 / 250-290 parameters are not carried by OnParticleEffect).
    for(int k=0;k<prize.tier;++k) {
        const int id=37+side::random_range(0,4);
        side::each_player([&](ENetPeer* peer,Session&) { side::effect(peer,id,p.s->x+10,p.s->y+15); });
    }
    positioned(*p.s,"audio/achievement.wav");
}
inline void reset_idle(Game& g) {
    const auto& d=*g.def; Changes c; auto& w=room().game;
    switch(d.type) {
        case gallery: gallery_reset(g,w,c); break;
        case growganoth: force_flag(w,at(d.x+2,d.y+1),up_flag,false,c); break;
        case concentration: concentration_reset(g,w,rnd,c); break;
        case maze: force_flag(w,at(d.x+d.w-1,d.y),up_flag,false,c); break;
        case bounce: bounce_clear(d,w,c); break;
        default: break;
    }
    publish(c);
}
inline void loser(Game& g,const Who& w,const std::string& text) {
    bubble(w,text); white_door(w); warp_to(w,g.def->exit); countdown(w,1);
}
inline void end(Game& g) {
    if(!g.active) return;
    g.active=false;
    const auto& d=*g.def;
    if(d.type==race) {
        const auto winner=who(g.player);
        int count=0;
        for(auto id:g.players) {
            if(!id) continue;
            ++count;
            if(id==g.player) continue;
            auto w=who(id); if(!w) continue;
            // GetClientFormattedName: the winner's name (inferred; the call's object is not visible).
            loser(g,w,g.score==100?"`8Sorry, "+(winner?winner.s->name:std::string())+" beat you!``":"`8You didn't make it in time!`` No prize for you!");
        }
        if(g.score==100 && count==4) credit(winner,83);
    } else if(d.type==bounce) {
        if(g.score<100) {
            for(auto id:g.players) if(auto w=who(id)) loser(g,w,"`8Nobody won!`` No prize for you!");
            return;
        }
        if(g.player && g.players.size()>=4) credit(who(g.player),91);
    }
    if(auto p=who(g.player)) finish(g,p);
    g.player=0;
    g.timer=0;
    if(g.queued) { begin(g); return; }
    reset_idle(g);
}
// PlayerLeft @008f5310.
inline void player_left(Game& g,uint32_t id) {
    bool stop=false;
    if(multi(*g.def)) {
        g.player=0; int remaining=0;
        for(auto& slot:g.players) { if(slot==id) slot=0; else if(slot) { ++remaining; g.player=slot; } }
        stop=!remaining;
    } else stop=g.player==id;
    if(stop) { g.active=false; g.player=0; }
    if(g.queued==id) g.queued=0;
}
// Update @008f78e0.
inline void update(Game& g,uint64_t now) {
    const auto& d=*g.def;
    auto p=who(g.player);
    if(!p) g.active=false;
    else if(g.active) {
        const int64_t settle=int64_t(d.seconds-1)*1000; // no rect checks during the first second
        if(g.remaining<settle && !in_play(d,*p.s)) { warp_to(p,d.start); return; }
        if(p.s->respawn_at) g.died=true;
        if(multi(d)) for(auto& id:g.players) {
            auto w=who(id); if(!w) continue;
            if(g.remaining<settle && !in_play(d,*w.s)) { warp_to(w,d.start); return; }
            if(d.type==bounce && w.s->respawn_at) {
                white_door(w); warp_to(w,d.exit);
                set_respawn(w,d.exit); // the server-driven respawn lands where the reference's correction put them
                bubble(w,"`4You got beaten!``"); countdown(w,1);
                id=0;
            }
        }
        const uint64_t dt=now>=g.last?now-g.last:1;
        g.last=now;
        if(int64_t(dt)<g.remaining) {
            g.remaining-=int64_t(dt);
            Changes c; auto& w=room().game;
            switch(d.type) {
                case gallery: gallery_update(g,w,unsigned(dt),rnd,c); publish(c); return;
                case growganoth: growganoth_update(g,w,unsigned(dt),rnd,c); publish(c); return;
                case maze: {
                    const auto t=side::tile_of(*p.s);
                    if(int(t%100)!=d.x+d.w-1 || (int(t/100)!=d.y && int(t/100)!=d.y+1)) return;
                    g.score=100; break;
                }
                case race: {
                    bool done=false;
                    for(auto id:g.players) {
                        auto r=who(id); if(!r) continue;
                        const auto t=side::tile_of(*r.s);
                        if(int(t/100)>d.y+2) continue;
                        if(int(t%100)==d.x+d.w-1) { g.score=100; g.player=id; done=true; break; }
                        // Checkpoint: reaching the top lane moves the respawn to (x, y+2).
                        if(respawn_tile_of(*r.s)/100>t/100) respawn[id]=unsigned(at(d.x,d.y+2));
                    }
                    if(!done) return;
                    break;
                }
                case bounce: {
                    int alive=0;
                    for(auto id:g.players) if(id) { ++alive; g.player=id; }
                    if(alive>1) return;
                    g.score=alive==1?100:0;
                    break;
                }
                default: return;
            }
        }
        end(g);
        return;
    }
    // Idle: every 2000 ms the oldest player on the queue door starts the game.
    if(now<g.last) g.last=now;
    if(now-g.last<2000) return;
    g.last=now;
    const auto queue=players_on(door_tile(d.queue));
    if(queue.empty()) return;
    g.queued=queue.front();
    begin(g);
}

// AH_Carnival::SetupCarnival @008cc4c0 + KillEverybody when the state changes.
inline void setup(WorldState& ws,bool on) {
    const bool transition=ws.setup.has_value();
    ws.setup=on;
    Changes c; auto& w=room().game;
    setup_tiles(w,on,c);
    const auto sign=sign_index();
    if(w.foreground[sign]==sign_tile && room().specials.count(unsigned(sign))) {
        auto& sp=room().specials[unsigned(sign)];
        if(sp.label!=sign_text(on)) { sp.label=sign_text(on); social::write_special(unsigned(sign)); }
    }
    publish(c);
    if(transition) side::each_player([](ENetPeer*,Session& s) { begin_death(s,"carnival setup"); });
}
inline void drop_world(WorldState& ws) {
    for(auto& g:ws.games) {
        for(auto id:g.players) respawn.erase(id);
        respawn.erase(g.player);
    }
    ws.games.clear();
}

// ------------------------------------------------------------ hooks
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(item!=18 || !holidays::active(holidays::carnival)) return false;
    auto found=state.find(travel::world());
    if(found==state.end()) return false;
    bool consumed=false;
    for(auto& g:found->second.games) {
        if(!g.active || !in_rect(*g.def,x,y)) continue;
        consumed=true; // NoClangWhenPunched @008c9730
        if(!playing(g,s.id)) continue;
        // ClientPunchedTile @008c9780 -> PlayerPunched @008f77c0.
        auto& w=room().game; Changes c;
        const auto fg=w.foreground[at(x,y)];
        switch(g.def->type) {
            case gallery: if(fg==bullseye && gallery_punch(g,x,y)) send_bytes(peer,score_packet(s.id,g.score)); break;
            case growganoth: if(fg==bullseye) { g.score=100; end(g); } break;
            case concentration: {
                if(!fg) break;
                const int pairs=g.score;
                const bool done=concentration_punch(g,w,x,y,c);
                if(g.score>pairs) send_bytes(peer,score_packet(s.id,-1)); // ConcentrationPunched sends -1
                if(done) { g.score=100; end(g); }
                else publish(c);
                break;
            }
            case bounce: {
                const auto now=side::now_ms();
                if(punch_ready[s.id]>now) break;
                bool occupied=false;
                for(auto& [other,o]:room().players) if(side::tile_of(*o)==at(x,y)) occupied=true;
                std::optional<size_t> old;                       // BouncePunched @008f06e0: a poof on both tiles
                for(const auto& t:g.targets) if(uint32_t(t.value)==s.id && w.foreground[at(t.x,t.y)]==spikeball) old=at(t.x,t.y);
                if(bounce_punch(g,w,s.id,x,y,occupied,c)) {
                    if(old) side::smoke_poof(float(*old%100*32+16),float(*old/100*32+16));
                    side::smoke_poof(float(x*32+16),float(y*32+16));
                    punch_ready[s.id]=now+1000; publish(c);
                }
                break;
            }
            default: break;
        }
    }
    return consumed;
}
inline bool handle_text(ENetPeer*,Session&,const std::string&,const std::map<std::string,std::string>&) { return false; }
inline bool command(ENetPeer*,Session&,const std::string&) { return false; }
// AH_Carnival::ClientUsedDoor @008c9b00. Returning false lets the ordinary
// door logic warp the player to the ':' destination door.
inline bool use_door(ENetPeer* peer,Session& s,unsigned index) {
    auto& game=room().game;
    if(!holidays::active(holidays::carnival) || game.foreground[index]!=tent || !room().specials.count(index)) return false;
    const auto& target=room().specials[index].target;
    if(target.size()<2 || target[0]!=':' || !carnival_world()) return false;
    Who me{peer,&s};
    if(!s.inventory.quantity(golden_ticket)) { bubble(me,"This game costs 1 `8Golden Ticket``!"); return true; }
    const auto dest=target.substr(1);
    // Server guard (not in the reference): charge nothing when the ordinary
    // door logic would refuse the trip.
    const auto fixture=game.fixture_tiles.find(index);
    const bool open=fixture!=game.fixture_tiles.end() && (fixture->second.flags&128);
    if(door_tile(dest)<0 || (!open && !game.can_edit(index,int32_t(s.user_id())))) return false;
    switch(door_kind(dest)) {
        case DoorKind::waste: {
            const int there=door_tile(dest);
            for(auto id:players_on(there)) warp_to(who(id),waste_target);
            bubble(me,"Wow, what a waste of a ticket!");
            take_ticket(me);
            credit(me,76);
            break;
        }
        case DoorKind::paid: bubble(me,"You spent 1 `8Golden Ticket!"); take_ticket(me); break;
        case DoorKind::queue:
            if(auto found=state.find(travel::world()); found!=state.end()) for(auto& g:found->second.games) {
                if(dest!=g.def->queue) continue;
                // PlayerGotInLine @008efe20.
                line[s.id]=++line_counter;
                if(!has_free_slot(s)) bubble(me,"`4WARNING: You don't have inventory space to collect your prize if you win!``");
            }
            break;
    }
    return false;
}
inline std::string wrench_extra(const Session&,const Session&) { return ""; }
inline void on_enter(ENetPeer*,Session& s) { respawn.erase(s.id); }
// AH_Carnival::ClientLeftWorld @008c9690.
inline void on_leave(ENetPeer*,Session& s) {
    if(auto found=state.find(travel::world()); found!=state.end())
        for(auto& g:found->second.games) if(playing(g,s.id) || g.queued==s.id) player_left(g,s.id);
    respawn.erase(s.id); line.erase(s.id); punch_ready.erase(s.id);
}
inline void on_death(Session& s) {
    if(auto found=state.find(travel::world()); found!=state.end())
        for(auto& g:found->second.games) if(g.active && g.player==s.id && g.def->type==growganoth) g.died=true;
}
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}
// AH_Carnival::UpdateWorld @008c96f0 / WorldLoaded @008ccf40 / HolidayEnded @008ccd80.
inline void tick(uint64_t now) {
    if(now<next_tick) return;
    next_tick=now+50;
    const bool on=holidays::active(holidays::carnival);
    for(auto it=state.begin();it!=state.end();) it=worlds.rooms.count(it->first)?std::next(it):state.erase(it);
    for(auto& [name,r]:worlds.rooms) {
        side::in_room(name,[&] {
            if(!state.count(name) && !carnival_world()) return;
            auto& ws=state[name];
            if(!ws.setup.has_value() || *ws.setup!=on) {
                if(!on) drop_world(ws);
                setup(ws,on);
            }
            if(!on) return;
            if(ws.games.empty()) for(const auto& d:defs) ws.games.push_back(make_game(d));
            for(auto& g:ws.games) update(g,now);
            // Drop respawn points of players no longer in a game once they are alive.
            for(auto it=respawn.begin();it!=respawn.end();) {
                const auto w=who(it->first);
                bool in_game=false;
                for(const auto& g:ws.games) in_game=in_game || (g.active && playing(g,it->first));
                if(w && !in_game && !w.s->respawn_at) it=respawn.erase(it); else ++it;
            }
        });
    }
}

// ------------------------------------------------------------ self-test
inline void check(bool ok,const char* what) { if(!ok) throw std::runtime_error(std::string("carnival self-test: ")+what); }
struct Scripted { // test RNG: replays the given values
    std::vector<int> values; size_t pos=0;
    int operator()(int n) { const int v=values[pos++%values.size()]; return n<=0?0:v%n; }
};
inline Rnd scripted(std::vector<int> values) { return Scripted{std::move(values)}; }
inline void self_test() {
    // Game table.
    check(defs[0].type==gallery && defs[2].type==growganoth && defs[4].type==concentration && defs[6].type==maze
          && defs[7].type==race && defs[8].type==bounce,"game types");
    check(std::string(defs[8].queue)=="MJ472F" && defs[8].common==2568 && defs[8].rare==2572,"bounce row");
    check(defs[1].uncommon==1896 && defs[5].uncommon==1906 && defs[3].interval==3000 && defs[0].target==30,"table values");
    check(door_kind("WASTE987")==DoorKind::waste && door_kind("PKW092")==DoorKind::paid && door_kind("135HGAMM")==DoorKind::queue,"door kinds");

    gameplay::World w; Changes c;
    std::fill(w.foreground.begin(),w.foreground.end(),uint16_t(0));
    // Shooting gallery: three targets pop up with interval+500-500*points.
    Game g=make_game(defs[0]);
    gallery_update(g,w,50,scripted({9,0,4}),c);
    check(g.targets[9].state==1 && g.targets[9].timer==2000 && g.targets[0].timer==4000 && g.targets[4].timer==3500,"gallery pop-up timers");
    check(has_flag(w,at(37+3,45+1),up_flag) && c.size()==3,"gallery target flags");
    check(gallery_punch(g,37+3,45+1) && g.score==5 && g.targets[9].timer==0,"up target scores");
    check(gallery_punch(g,37+2,45+7) && g.score==4,"down target costs its points");
    g.score=0; gallery_punch(g,37+2,45+3); check(g.score==0,"score floor 0");
    c.clear(); gallery_update(g,w,100,scripted({1,2,3}),c);
    check(!has_flag(w,at(40,46),up_flag) && g.targets[9].state==0,"punched target drops");
    check(g.targets[0].state==1 && g.targets[4].state==1 && g.targets[5].state==0,"targets still up block new ones");
    c.clear(); gallery_update(g,w,5000,scripted({5,6,7}),c);
    check(g.targets[5].state==1 && g.targets[6].state==1 && g.targets[7].state==1 && g.targets[0].state==0,"expired targets replaced");

    // Growganoth: reset randomises, update changes at most six tiles per interval.
    Game gg=make_game(defs[2]);
    for(int y=22;y<54;++y) { w.foreground[at(1,y)]=evil_eye; w.foreground[at(2,y)]=creepstone; }
    w.foreground[at(3,23)]=bullseye;
    c.clear(); growganoth_reset(gg,w,scripted({0,1}),c);
    check(has_flag(w,at(1,22),up_flag) && w.foreground[at(2,22)]==creepstone && w.foreground[at(2,23)]==disabled_platform && has_flag(w,at(3,23),up_flag),"growganoth reset");
    c.clear(); gg.timer=3000; growganoth_update(gg,w,100,rnd,c);
    check(c.empty() && gg.timer==2900,"growganoth waits");
    c.clear(); growganoth_update(gg,w,5000,scripted({0,0,1,1,2,0,3,1,4,0,5,1,6,0}),c);
    check(c.size()==6 && gg.timer==2900,"growganoth six changes");

    // Concentration.
    Game cg=make_game(defs[4]);
    c.clear(); concentration_reset(cg,w,rnd,c);
    std::map<int,int> counts; for(const auto& t:cg.targets) ++counts[t.value];
    check(counts.size()==8 && std::all_of(counts.begin(),counts.end(),[](auto& e){ return e.second==2; }),"pairs dealt");
    check(w.foreground[at(38,28)]==card_back && w.foreground[at(44,34)]==card_back,"cards face down");
    auto pos=[&](size_t i) { return std::pair<int,int>{37+cg.targets[i].x,27+cg.targets[i].y}; };
    size_t a=0,b=1; while(cg.targets[b].value!=cg.targets[a].value) ++b;
    size_t other=1; while(cg.targets[other].value==cg.targets[a].value) ++other;
    c.clear(); check(!concentration_punch(cg,w,pos(a).first,pos(a).second,c),"first card");
    check(w.foreground[at(pos(a).first,pos(a).second)]==cg.targets[a].value && cg.targets[a].state==2,"card revealed");
    concentration_punch(cg,w,pos(other).first,pos(other).second,c);
    check(cg.score==0 && cg.targets[other].state==2,"mismatch stays up");
    concentration_punch(cg,w,pos(b).first,pos(b).second,c);
    check(cg.targets[a].state==0 && w.foreground[at(pos(a).first,pos(a).second)]==card_back,"mismatch flips back");
    concentration_punch(cg,w,pos(a).first,pos(a).second,c);
    check(cg.score==1 && cg.targets[a].state==1 && cg.targets[b].state==1,"pair matched");
    bool done=false;
    for(auto value:card_values) {
        if(value==cg.targets[a].value) continue;
        for(size_t i=0;i<16;++i) if(cg.targets[i].value==value) done=concentration_punch(cg,w,pos(i).first,pos(i).second,c);
    }
    check(done && cg.score==8,"all pairs end the game");

    // Mirror maze: every open cell joins the start set; walls stay 0xfe.
    const auto m=maze_cells(11,9,rnd);
    check(std::all_of(m.begin(),m.end(),[](uint8_t v){ return v==0xfe || v==0xff; }),"maze connected");
    for(int y=0;y<9;y+=2) for(int x=0;x<11;x+=2) check(m[size_t(y*11+x)]==0xff,"maze cells open");
    std::vector<uint8_t> k={0,0xfe,2, 0xfe,0xfe,0xfe, 0xff,0xfe,8};
    check(knockdown(k,3,3,0,2,0)==2 && k[7]==0xff && k[8]==0xff,"knockdown joins start set");
    check(knockdown(k,3,3,0,2,0)==0xff && knockdown(k,3,3,2,0,0)==0xff,"knockdown refusals");
    std::vector<uint8_t> walls(99,0xfe); walls[2*11+2]=0xff;
    c.clear(); maze_apply(defs[6],w,walls,c);
    check(has_flag(w,at(24,24),up_flag) && has_flag(w,at(16,26),up_flag) && !has_flag(w,at(15,25),up_flag),"maze tiles");

    // Death race obstacles.
    c.clear(); race_obstacles(defs[7],w,scripted({8,3}),c);
    check(w.foreground[at(3+2+2,9)]==death_spikes && w.foreground[at(3+2,9+2)]==death_spikes && w.foreground[at(3+2,9)]==0,"spike pattern");
    check(w.foreground[at(3+5,9+4+2)]==lava && w.foreground[at(3+25,9+6)]==death_spikes,"top and bottom lanes");

    // Spikeball brawl: one Spikeball per player.
    Game bg=make_game(defs[8]); bg.players={7,8};
    c.clear(); check(bounce_punch(bg,w,7,80,30,false,c) && w.foreground[at(80,30)]==spikeball,"spikeball placed");
    check(bounce_punch(bg,w,7,81,30,false,c) && w.foreground[at(80,30)]==0 && w.foreground[at(81,30)]==spikeball,"previous spikeball removed");
    check(!bounce_punch(bg,w,8,81,30,false,c) && !bounce_punch(bg,w,8,82,30,true,c) && !bounce_punch(bg,w,8,10,10,false,c),"spikeball refusals");
    bounce_clear(defs[8],w,c); check(w.foreground[at(81,30)]==0,"spikeballs cleared");

    // Prizes, texts and achievements.
    check(roll_prize(defs[0],scripted({1,1,1,1})).item==1890,"common prize");
    { auto p=roll_prize(defs[0],scripted({0,0,1,1,1})); check(p.item==1892 && p.tier==3,"rare prize"); }
    { auto p=roll_prize(defs[0],scripted({0,1,0,1,1})); check(p.item==pinwheel && p.tier==2,"pinwheel override"); }
    { auto p=roll_prize(defs[0],scripted({1,1,1,0,1})); check(p.item==licorice_rod && p.tier==4,"rarest override"); }
    bool won=false;
    check(result_text(defs[0],31,0,"X",won)=="`8You scored 31 points!`` You win a `2X``!" && won,"gallery win text");
    check(result_text(defs[0],12,0,"X",won)=="`8You only scored 12 points!`` No prize for you!" && !won,"gallery loss text");
    check(result_text(defs[8],100,12345,"X",won)=="`8You beat everybody with 12.35 seconds left. You win a `2X``!","bounce text");
    check(result_text(defs[6],100,3000,"X",won)=="`8You finished with 3.00 seconds left. You win a `2X``!" && won,"timed win");
    check(result_text(defs[6],0,3000,"X",won)=="`8You didn't make it in time!`` No prize for you!" && !won,"timed loss");
    check(bonus_text(50,"Funtime Block")=="`8For your 50th Carnival win, you get a bonus `2Funtime Block``!","bonus text");
    Game mg=make_game(defs[6]); mg.remaining=20000;
    check(win_achievements(mg)==std::vector<uint8_t>{74},"maze half time");
    mg.remaining=19999; check(win_achievements(mg).empty(),"maze slow");
    Game sg=make_game(defs[0]); sg.score=60; check(win_achievements(sg)==std::vector<uint8_t>{71},"crack shot");
    Game gw=make_game(defs[3]); check(win_achievements(gw)==std::vector<uint8_t>{72},"no deaths");
    gw.died=true; check(win_achievements(gw).empty(),"died");
    check(start_text(defs[0])=="`8Good luck!`` Score 30 to win a prize!","gallery start text");

    {
        const auto b=score_packet(9,12);
        check(b.size()==60 && b[4]==0x1c && wire::at32(b.data()+8)==9 && wire::at32(b.data()+48)==7 && wire::at32(b.data()+52)==12,"score packet");
        const auto p=side::smoke_packet(48,80); float x,y,k;
        std::memcpy(&x,p.data()+28,4); std::memcpy(&y,p.data()+32,4); std::memcpy(&k,p.data()+36,4);
        check(p.size()==60 && p[4]==17 && p[7]==1 && x==48 && y==80 && k==1,"smoke packet");
    }
    // Player left: multi games keep running while someone remains.
    Game lg=make_game(defs[7]); lg.active=true; lg.players={1,2}; lg.player=2; lg.queued=3;
    player_left(lg,2); check(lg.active && lg.player==1 && lg.players[1]==0,"race continues");
    player_left(lg,1); check(!lg.active && !lg.player,"race stops");
    player_left(lg,3); check(!lg.queued,"queue cleared");
    Game solo=make_game(defs[0]); solo.active=true; solo.player=5;
    player_left(solo,6); check(solo.active,"other leaver ignored");
    player_left(solo,5); check(!solo.active,"solo stops");

    // Setup tiles.
    gameplay::World s;
    std::fill(s.foreground.begin(),s.foreground.end(),uint16_t(0));
    s.foreground[at(53,53)]=forcefield; s.foreground[at(55,45)]=calliope;
    c.clear(); setup_tiles(s,true,c);
    check(has_flag(s,at(53,53),0x80) && has_flag(s,at(55,45),up_flag) && c.size()==2,"setup on");
    c.clear(); setup_tiles(s,false,c); check(!has_flag(s,at(53,53),0x80) && c.size()==2,"setup off");
}
} // namespace carnival

// SetRespawnPosition for carnival players (session.hpp respawn_tile_of hook);
// -1 keeps the ordinary checkpoint rule.
static int side_respawn_tile(const Session& s) {
    const auto found=carnival::respawn.find(s.id);
    return found==carnival::respawn.end()?-1:int(found->second);
}
