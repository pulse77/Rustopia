// SPDX-License-Identifier: MIT
#pragma once
// NPCs of a world: ghosts, ghost jars, neutron beams, blasters, bees, the Ultra
// Pinata and Growganoth's tentacles. NPCList @008fe470-008ff070, NPC::Update
// @008fcbf0 and the callers named below. [S] marks stand-ins, [I] inferences.
#include "side_packets.hpp"
#include "machine_store.hpp"

namespace npcs {
using namespace side_hooks;
using side::Point;
enum Type : uint8_t { none=0, ghost=1, jar=2, bees=3, ancestor=4, tentacle=5, shark=6, winter=7, blast=8, pinata=9 };
enum Event : uint8_t { list=0, removed=1, added=2, moved=3, captured=4, warped=6, died=7, punched=8, hit=9 };
constexpr uint16_t neutron_gun=3716, ghost_jar=3720, ghost_in_jar=3722, mooncake=3870, boots=3718, ectoplasm=3728,
    ghost_charm=3750, beehive=3834, snowball=1368, lucky_hat=1568, unlucky_hat=2594;
constexpr uint8_t blaster_action=93;
constexpr int max_npcs=50, max_ghosts=25, max_blasts=10, max_bees=10, max_tentacles=10, pinata_punches=100;
constexpr float ancient_ratio=0.20f;
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {3716,"Neutron Gun"},{3720,"Ghost Jar"},{3722,"Ghost-In-A-Jar"},{3870,"Ancestor Mooncake"},{3718,"Rubber Boots"},
    {3728,"Ectoplasm Sample"},{3750,"Ghost Charm"},{3834,"Beehive"},{1368,"Snowball"},{1568,"Lucky Pinata Hat"},
    {2594,"Unlucky Pinata Hat"},{4344,"Howler"},{8020,"Trickster"},{1570,"Mariachi Guitar"},{1584,"Mystery Pinata"},
    {714,"Olmec Head"},{720,"Pinata"},{1580,"Burrito"},{1572,"Churro Block"},{712,"Habanero Pepper"},
    {2640,"Swordsman's Mask"},{2638,"Foxy Hat"},{3594,"Maracas"},{4664,"Hotpants"}};

// first and second are the NPC's two integers (+0x20, +0x24), speed +0x28.
struct Npc { uint8_t id=0; Type type=none; Point at, to; int first=0, second=0; float speed=0; };
struct Beam { Point from, to; float length=0; int left=0; uint32_t who=0; };
struct Blaster { bool off=true; int often=10, speed=100; uint64_t fired=0; }; // TileExtra::Init case 0x5d
struct List {
    std::vector<Npc> npcs; std::vector<Beam> beams; Point beam_from;
    uint64_t ticked=0;
    std::map<size_t,Blaster> blasters;                               // saved with the machine data of machines.hpp
};
inline std::map<std::string,List> lists;
inline List& here() { return lists[travel::world()]; }
inline bool is_ghost(Type t) { return t==ghost || t==ancestor || t==shark || t==winter; }
template<class F> inline int count(const List& l,F f) { return int(std::count_if(l.npcs.begin(),l.npcs.end(),[&](const Npc& n) { return f(n.type); })); }
inline int count(const List& l,Type t) { return count(l,[=](Type x) { return x==t; }); }
inline int ghosts(const List& l) { return count(l,is_ghost); }
inline Npc* find(int id) { auto& v=here().npcs; return id>=0 && id<int(v.size()) && v[size_t(id)].type?&v[size_t(id)]:nullptr; }
inline void announce(const Npc& n,Event e) { side::world_packet(side::npc_packet(n.type,n.id,e,n.at,n.to,n.speed,n.first,n.second)); }

// ---------------------------------------------------------------- spawning
// NPCList::Add @008fe470: the last free slot is reused. Returns the id or -1.
inline int add(Type type,Point at,Point to,int first=0,int second=0,float speed=0) {
    auto& l=here();
    if(int(l.npcs.size())-count(l,none)>=max_npcs) return -1;
    if(type==ghost) type=holidays::legacy==8?shark:holidays::legacy==9?winter:ghost;
    size_t slot=l.npcs.size();
    for(size_t i=0;i<l.npcs.size();++i) if(l.npcs[i].type==none) slot=i;
    if(slot==l.npcs.size()) l.npcs.push_back({});
    auto& n=l.npcs[slot];
    n.id=uint8_t(slot); n.type=type; n.at=at; n.to=to; n.first=first; n.second=second; n.speed=speed;
    announce(n,added);
    return int(slot);
}
// GameWorld::IsGhostJammed @00589660: an active Ghost Charm.
inline bool jammed() {
    const auto& g=room().game;
    for(const auto& [i,t]:g.fixture_tiles) if((t.flags&0x40) && g.foreground[i]==ghost_charm) return true;
    return false;
}
inline bool add_ghost(size_t tile,Type type=ghost,bool forced=false) {
    if((!forced && jammed()) || ghosts(here())>=max_ghosts) return false;
    return add(type,side::centre(tile),side::centre(tile))>=0;
}
inline bool add_bees(size_t tile) { return count(here(),bees)<max_bees && add(bees,side::centre(tile),side::centre(tile),5000)>=0; }
inline bool add_blast(size_t tile,float angle,int speed) {
    return count(here(),blast)<max_blasts && add(blast,side::centre(tile),side::centre(tile),0,speed,angle)>=0;
}
// Released by an exploding Spirit Storage Unit (HandleSpiritStorage @006ddeb0).
inline int release(size_t tile,int n) { int out=0; while(n-->0) out+=add_ghost(tile); return out; }
inline int release_into(gameplay::World& g,size_t tile,int n) {
    int out=0;
    for(auto& [name,r]:worlds.rooms) if(&r.game==&g) { side::in_room(name,[&] { out=release(tile,n); }); break; }
    return out;
}
inline bool add_tentacle() {
    if(count(here(),tentacle)>=max_tentacles) return false;
    const Point at{float(side::random_range(-10,-1)*32+16),float(side::random_range(0,60)*32+16)};
    return add(tentacle,at,at,0,0,50)>=0;
}
// Event 9: from 192 px outside the map, 10 flights, 100 punches.
inline int add_pinata() {
    const bool sideways=side::random(2);
    const Point at{sideways?(side::random(2)?-192.f:3392.f):float(side::random(3200)),sideways?float(side::random(1600)):-192.f};
    return add(pinata,at,at,10,pinata_punches);
}

// ------------------------------------------------------------------- hits
inline bool untouchable(const Session& s) { return s.respawn_at || (moderation::bits(s)&moderation::invisible_bit); }
inline bool on_main_door(const Session& s) { return room().game.foreground[side::tile_of(s)]==6; }
template<class F> inline void touching(Point c,float half,F f) {     // GetPlayersInRect on a square; f returns true to stop
    std::vector<std::pair<ENetPeer*,Session*>> found;
    side::each_player([&](ENetPeer* p,Session& s) {
        if(!untouchable(s) && s.x<c.x+half && s.x+20>c.x-half && s.y<c.y+half && s.y+30>c.y-half) found.emplace_back(p,&s);
    });
    for(auto& [p,s]:found) if(f(p,*s)) break;
}
inline void shout(const Session& s,const std::string& text) { side::each_player([&](ENetPeer* p,Session&) { side::bubble(p,s.id,text); }); }
inline void slime(const Npc& n) {                                    // NPC::GhostSlime @008fc0d0
    bool splash=false;
    touching(n.at,16,[&](ENetPeer* p,Session& s) {
        if(n.type==shark) {
            if(on_main_door(s)) return false;
            shout(s,side::random(2)?"`2GHOOOOST SHAAAARRRKK!!!``":"`2CHOMP CHOMP``");
            begin_death(s,"ghost shark");
            return splash=true;
        }
        const bool cold=n.type==winter;
        if(!cold && s.clothing[3]==boots) return false;
        const uint16_t mod=cold?56:152;
        if(playmod_manager::has(s,mod)) return false;
        playmod_manager::apply(p,s,playmod_manager::add(s,cold?snowball:ectoplasm,mod,0,side::now_ms()));
        shout(s,cold?(side::random(4)?"`2I feel a chill in the air!``":"`2It's the ghost of Winterfest past!``")
                    :(side::random(2)?"`2I've been slimed!``":"`2AIYEE! A ghost!``"));
        splash=true;
        return false;
    });
    if(splash) side::world_effect(0xc3,n.at);
}
inline bool sting(const Npc& n) {                                    // NPC::BeeSting @008fcaa0
    bool stung=false;
    touching(n.at,24,[&](ENetPeer*,Session& s) { begin_death(s,"bees"); return stung=true; });
    return stung;
}
// GetPlayersThatHitLine @00596620, sampled every 4 px along the flight [I].
inline void blast_hit(Point from,Point to) {
    const int steps=1+int(side::distance(from,to)/4);
    for(int i=0;i<=steps;++i)
        touching({from.x+(to.x-from.x)*i/steps,from.y+(to.y-from.y)*i/steps},1,[&](ENetPeer*,Session& s) {
            if(!on_main_door(s)) begin_death(s,"blaster");
            return false;
        });
}

// --------------------------------------------------------------- movement
inline float angle_to(Point from,Point to) { return std::atan2(to.y-from.y,to.x-from.x); }
inline float spread(float a,float b) { return a+(b-a)*float(side::random(10001))/10000.f; }
inline void clamp(Point& p) { p.x=std::min(std::max(p.x,32.f),99*32.f); p.y=std::min(std::max(p.y,32.f),59*32.f); }
inline bool step(Npc& n,float seconds) {                             // true once the target is reached
    const float go=n.speed*seconds;
    if(go<side::distance(n.at,n.to)) { const float a=angle_to(n.at,n.to); n.at.x+=std::cos(a)*go; n.at.y+=std::sin(a)*go; return false; }
    n.at=n.to; return true;
}
inline Point away(Point threat,Point from,Point base) {
    const float a=angle_to(threat,from);
    Point p{base.x+std::cos(a)*64+spread(-32,32),base.y+std::sin(a)*64+spread(-32,32)};
    clamp(p); return p;
}
inline void choose_destination(Npc& n) {                             // ChooseGhostDestination @008fbe00
    n.speed=spread(20,50);
    n.to={n.at.x+spread(-128,128),n.at.y+spread(-128,128)};
    for(const auto& other:here().npcs) if(other.type==jar && side::distance(n.to,other.at)<128) {
        n.to=away(other.at,n.at,n.at); n.speed=50;                   // it shies away from a jar
    }
    clamp(n.to);
}
inline bool hits_beam(const Npc& n) {                                // GhostHitsBeams @008fb660
    auto& l=here();
    for(const auto& b:l.beams) if(b.left>0) {
        const int steps=int(b.length/16);
        for(int i=0;i<steps;++i) {
            const Point p{b.from.x+(b.to.x-b.from.x)*i/steps,b.from.y+(b.to.y-b.from.y)*i/steps};
            if(std::fabs(p.x-n.at.x)<=16 && std::fabs(p.y-n.at.y)<=16) { l.beam_from=b.from; return true; }
        }
    }
    return false;
}
inline void trapped(Npc& n,Npc& holder) {
    // The captured packet carries the ghost's id and the jar's id in the type byte.
    side::world_packet(side::npc_packet(holder.id,n.id,captured,n.at,n.at));
    const bool cake=n.type==ancestor;
    const auto prize=cake?mooncake:ghost_in_jar;
    side::each_player([&](ENetPeer* p,Session& s) {
        if(int(s.id)!=holder.second) return;
        side::bubble(p,s.id,cake?"`9The ghost became an Ancestor Mooncake!``":"`3I caught a ghost!``");
        // [I] What does not fit goes to the player's feet; the reference drops it at the jar.
        side::give_or_drop(p,s,prize);
        life_goals::earn(p,s,15,1);                                  // EarnQuestProgress(0xf, 1)
        side::world_packet(side::throw_from_position(s.id,holder.at,prize));
    });
    holder.type=none; n.type=none;
}
inline void move_ghost(Npc& n,int ms) {
    slime(n);
    if(n.first==0) { if(n.second>0) n.second-=ms; }
    else {                                                           // being pulled into jar n.second
        const auto* j=find(n.second);
        if(!j || j->type!=jar || side::distance(j->at,n.to)>2) { n.first=n.second=0; choose_destination(n); announce(n,moved); }
    }
    const auto before=n.at;
    const bool arrived=step(n,ms/1000.f);
    if((n.first || n.second<=0) && hits_beam(n)) {                   // a neutron beam pushes it back
        n.first=0; n.second=500;
        n.at=before; n.to=away(here().beam_from,before,before); n.speed=30;
        announce(n,moved);
        return;
    }
    if(!arrived) return;
    if(n.first==1) { trapped(n,*find(n.second)); return; }
    choose_destination(n);
    announce(n,moved);
}
inline void suck_up(const Npc& j) {                                  // SuckUpGhosts @008fbae0: a cone 96 px high
    for(auto& n:here().npcs) if(is_ghost(n.type) && n.first!=1 && n.at.y<j.at.y && j.at.y-96<n.at.y
                                && std::fabs(j.at.x-n.at.x)<(j.at.y-n.at.y)*64/96*0.5f) {
        n.to=j.at; n.first=1; n.second=j.id; n.speed=100;
        announce(n,moved);
    }
}
inline void move_bees(Npc& n,int ms) {
    if(sting(n) || (n.first-=ms)<=0) { announce(n,removed); n.type=none; return; }
    if(!step(n,ms/1000.f)) return;
    n.speed=spread(50,100);
    const Session* close=nullptr; float best=1e9f;
    side::each_player([&](ENetPeer*,Session& s) { const auto d=side::distance(side::centre(s),n.at); if(!s.respawn_at && d<best) { best=d; close=&s; } });
    n.to=close?side::centre(*close):Point{n.at.x+spread(-128,128),n.at.y+spread(-128,128)};
    announce(n,moved);
}
inline void move_blast(Npc& n,int ms) {
    const float go=float(std::min(288,std::max(10,n.second)))*ms/1000.f, a=n.speed*3.14159265f/180;
    const auto before=n.at;
    n.at={before.x+std::cos(a)*go,before.y+std::sin(a)*go};
    const int x=int(std::floor(n.at.x/32)), y=int(std::floor(n.at.y/32));
    if(x>=0 && y>=0 && x<100 && y<60) {
        const auto id=room().game.foreground[size_t(y*100+x)];
        const auto& collision=worlds.base.item_collision;
        const auto c=id<collision.size()?collision[id]:0;
        if(!c || c==2 || c==7 || side::item_action(id)==blaster_action) { blast_hit(before,n.at); return; }
    }
    announce(n,died); n.type=none;
}
inline void move_tentacle(Npc& n,int ms) {
    if(room().game.current_weather!=9) { announce(n,removed); n.type=none; return; }
    if(!step(n,ms/1000.f)) return;
    if(n.at.x>3200) { n.at.x=-32; n.to={96,n.at.y}; announce(n,warped); return; }
    const bool down=n.at.y<64 || (side::random(2) && n.at.y<58*32);
    n.to={n.at.x+128,n.at.y+(down?64.f:-64.f)};
    announce(n,moved);
}
void pinata_done(int id,bool smashed);                               // Event::OnNPCKilled, event_extras.hpp
inline void move_pinata(Npc& n,int ms) {                             // speed holds the wait in seconds
    const float a=angle_to(n.at,n.to), go=384*ms/1000.f;
    if(side::distance(n.at,n.to)<=go) n.at=n.to; else { n.at.x+=std::cos(a)*go; n.at.y+=std::sin(a)*go; }
    n.speed-=ms/1000.f;
    if(n.speed>0 || side::distance(n.at,n.to)>=3) return;
    if(n.first<=0) { pinata_done(n.id,false); announce(n,removed); n.type=none; return; }
    n.speed=10;
    if(--n.first==0) { n.to={50*32.f,-192}; n.speed=1; }
    else n.to={spread(128,96*32),spread(128,50*32)};
    side::world_packet(side::npc_packet(n.type,n.id,moved,n.at,n.to,384));
}

// ----------------------------------------------------------------- pinata
// Cinco_GivePersonalLoot @005ede80: the Lucky Pinata Hat pays once.
inline void hat_loot(ENetPeer* peer,Session& s) {
    static const std::pair<uint16_t,int> loot[]={{1570,10},{1584,100},{714,500},{720,1000},{1580,10},{1572,3500},{712,1500},
        {2640,100},{2638,100},{3594,10},{4664,2}};
    int total=0; for(auto [id,w]:loot) total+=w;
    int r=side::random(total); uint16_t item=0;
    for(auto [id,w]:loot) if((r-=w)<0) { item=id; break; }
    side::exchange(peer,s,lucky_hat,unlucky_hat,true);
    side::give_or_drop(peer,s,item);
    side::bubble(peer,s.id,"I got `2"+side::item_name(item)+"`` from my Lucky Pinata Hat!"); // [S] text
}
inline void smash_pinata(Point at) {                                 // Smash_Pinata_New @005f24a0
    for(int i=0;i<8;++i) {
        std::vector<std::pair<ENetPeer*,Session*>> here_now;
        side::each_player([&](ENetPeer* p,Session& s) { here_now.emplace_back(p,&s); });
        if(here_now.empty()) return;
        const auto [item,amount]=room().game.pinata_item();
        auto [peer,s]=here_now[size_t(side::random(int(here_now.size())))];
        const bool dropped=side::give_or_drop(peer,*s,item,amount);
        side::world_packet(side::throw_from_position(s->id,at,item,int(amount)));
        side::bubble(peer,s->id,std::string(dropped?"I had no room for ":"I got ")+std::to_string(amount)+" `2"+side::item_name(item)+"`` from the Ultra Pinata!");
    }
    side::each_player([&](ENetPeer* p,Session& s) {
        achievements::announce(p,s,achievements::credit(s.progress,63,-2,0)); // achievement 0x3f
        if(s.clothing[0]==lucky_hat) hat_loot(p,s);
    });
}
// ReceiveNPCPacket @008fe270, NPC::GotPunched @008fe000. at is the point the
// client says it hit, from where it stood.
inline void punch(Session& s,uint8_t id,Point at,Point from) {
    auto* n=find(id);
    if(!n || n->type!=pinata || s.respawn_at || side::distance(at,n->at)>96
       || side::distance(side::centre(s),from)>128 || side::distance(at,from)>160) return;
    if(--n->second>0) { side::world_packet(side::npc_packet(n->type,n->id,hit,n->at,n->to)); return; }
    side::world_packet(side::npc_packet(n->type,n->id,died,n->at,n->to));
    const auto where=n->at;
    n->type=none;
    pinata_done(id,true);
    smash_pinata(where);
}

// ----------------------------------------------------------- neutron beams
inline bool cross(const Beam& a,const Beam& b) {                     // TwoBeamsIntersect @008fb4e0
    auto turn=[](Point p,Point q,Point r) { return (q.x-p.x)*(r.y-p.y)-(q.y-p.y)*(r.x-p.x); };
    return turn(a.from,a.to,b.from)*turn(a.from,a.to,b.to)<0 && turn(b.from,b.to,a.from)*turn(b.from,b.to,a.to)<0;
}
inline void fire_beam(ENetPeer* peer,Session& s,Point to) {          // AddNeutronBeam @008fb7d0
    auto& l=here();
    l.beams.erase(std::remove_if(l.beams.begin(),l.beams.end(),[](const Beam& b) { return b.left<=0; }),l.beams.end());
    if(l.beams.size()>=50) return;
    const Beam mine{side::centre(s),to,side::distance(side::centre(s),to),500,s.id};
    for(const auto& other:l.beams) if(other.who!=s.id && cross(mine,other)) {
        begin_death(s,"crossed beams"); side::bubble(peer,s.id,"`4We crossed our beams!``");
        side::each_player([&](ENetPeer* p,Session& o) {
            if(o.id!=other.who) return;
            if(!o.respawn_at) begin_death(o,"crossed beams");
            side::bubble(p,o.id,"`4We crossed our beams!``");
        });
        break;
    }
    l.beams.push_back(mine);
}

// ---------------------------------------------------------------- blasters
inline std::string blaster_dialog(uint16_t item,size_t tile,const Blaster& b) { // OnRequestBlaster @006a1b40
    return "set_default_color|`o\nadd_label_with_icon|big|`9"+side::item_name(item)+"``|left|"+std::to_string(item)
        +"|\nadd_spacer|small|\nembed_data|tilex|"+std::to_string(tile%100)+"\nembed_data|tiley|"+std::to_string(tile/100)
        +"\nadd_textbox|Rate of fire? (2-20 seconds)|left|\nadd_text_input|often|Seconds:|"+std::to_string(b.often)
        +"|3|\nadd_textbox|Speed of projectiles? (10-250 pixels/second)|left|\nadd_text_input|speed|Speed:|"+std::to_string(b.speed)
        +"|3|\nadd_checkbox|disable|Disable|"+(b.off?"1":"0")+"\nend_dialog|blaster|Cancel|OK|\n";
}
inline void load_blasters() {
    auto& l=here(); const auto saved=machines::store.find(travel::world());
    if(saved==machines::store.end()) return;
    for(const auto& [tile,v]:saved->second)
        if(v.size()>=3 && side::item_action(room().game.foreground[tile])==blaster_action) l.blasters.emplace(tile,Blaster{v[2]!=0,int(v[0]),int(v[1])});
}
inline void run_blasters(uint64_t now) {                             // UpdateHowlerTiles @0059f7d0
    load_blasters();
    auto& l=here(); const auto& g=room().game;
    for(auto it=l.blasters.begin();it!=l.blasters.end();) {
        if(side::item_action(g.foreground[it->first])!=blaster_action) { it=l.blasters.erase(it); continue; }
        auto& b=it->second;
        if(!b.off && (now/1000)%uint64_t(b.often)==0 && now>b.fired+1500) {
            const auto t=g.fixture_tiles.find(it->first);
            add_blast(it->first,t!=g.fixture_tiles.end() && (t->second.flags&0x20)?180.f:0.f,b.speed);
            b.fired=now;
        }
        ++it;
    }
}

// ------------------------------------------------------------------- hooks
inline bool spend(ENetPeer* peer,Session& s,uint16_t item) { s.inventory.remove(item,1); side::send_inventory(peer,s); return true; }
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(x<0 || y<0 || x>=100 || y>=60 || s.respawn_at) return false;
    const auto tile=size_t(y*100+x);
    auto& g=room().game;
    const auto fg=g.foreground[tile];
    if(item==18 && s.clothing[5]==neutron_gun) { fire_beam(peer,s,side::centre(tile)); return false; }
    if(!within_reach(s,x,y)) return false;
    if(item==32 && side::item_action(fg)==blaster_action) {
        load_blasters();
        if(g.can_edit(tile,int32_t(s.user_id())) || moderation::is_mod(s)) social::dialog(peer,blaster_dialog(fg,tile,here().blasters[tile]));
        return true;
    }
    if(item==18 && fg==beehive) { add_bees(tile); return false; }
    auto no=[&](const char* text) { side::bubble(peer,s.id,text); return true; };
    if(item==ghost_jar && s.inventory.quantity(ghost_jar)) {
        if(fg) return no("There's no room for a jar there.");
        const auto below=y<59?g.foreground[tile+100]:uint16_t(0);
        if(!below || below>=g.item_collision.size() || !g.item_collision[below]) return no("Put the jar on the ground!");
        // AddGhostJar @008ff070: the trapper's net id is the second integer.
        if(add(jar,side::centre(tile),{},0,int(s.id))<0) return no("This world is too busy to place a Ghost Jar! Wait for a calm moment.");
        side::world_packet(side::throw_to_position(s.id,side::centre(tile),ghost_jar));
        return spend(peer,s,ghost_jar);
    }
    if(item==ghost_in_jar && s.inventory.quantity(ghost_in_jar)) {
        if(jammed()) return no("Ghosts are too scared to appear in this world!");
        if(world_balance::set_of(travel::world())) return no("No haunting this place!");
        if(!add_ghost(tile)) return no("This world is haunted enough already!");
        side::positioned(s,"audio/punch_glass.wav");
        return spend(peer,s,ghost_in_jar);
    }
    return false;
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string&,const Fields& f) { // HandleBlasterDialog @00697d80
    auto get=[&](const char* k) { const auto i=f.find(k); return i==f.end()?std::string():i->second; };
    if(get("dialog_name")!="blaster") return false;
    auto num=[&](const char* k,int fallback) { const auto v=get(k); return !v.empty() && v.size()<5 && v.find_first_not_of("0123456789")==std::string::npos?std::stoi(v):fallback; };
    const int x=num("tilex",-1), y=num("tiley",-1);
    if(x<0 || y<0 || x>=100 || y>=60) return true;
    const auto tile=size_t(y*100+x);
    if(side::item_action(room().game.foreground[tile])!=blaster_action
       || (!room().game.can_edit(tile,int32_t(s.user_id())) && !moderation::is_mod(s))) return true;
    load_blasters();
    auto& b=here().blasters[tile];
    const auto old=std::make_tuple(b.off,b.often,b.speed);
    b.often=std::min(20,std::max(2,num("often",b.often)));
    b.speed=std::min(250,std::max(10,num("speed",b.speed)));
    b.off=num("disable",b.off)!=0;
    if(old!=std::make_tuple(b.off,b.often,b.speed)) {
        machines::keep(unsigned(tile),{uint32_t(b.often),uint32_t(b.speed),uint32_t(b.off)});
        side::bubble(peer,s.id,"Settings updated!");
    }
    return true;
}
// SendCurrentState @008fb300: every NPC in one packet, 30 bytes each.
inline wire::Bytes current_state() {
    const auto& l=here();
    wire::Writer w(1+30*l.npcs.size());
    w.u8(uint8_t(int(l.npcs.size())-count(l,none)));
    for(const auto& n:l.npcs) if(n.type) {
        w.u8(n.type); w.u8(n.id);
        for(float v:{n.at.x,n.at.y,n.to.x,n.to.y}) w.f32(v);
        w.u32(uint32_t(n.first)); w.u32(uint32_t(n.second)); w.f32(n.speed);
    }
    return wire::update(34,w.data);
}
// InitWorld @005ad130: a world nobody visited for over ten days may be haunted.
inline int ancient_ghosts(int64_t days) { return days<=10?0:(int(std::min<int64_t>(days,60))-10)/4+1; }
inline std::map<std::string,int64_t> visited;                        // [S] the last visit, kept in memory only
inline void on_enter(ENetPeer* peer,Session&) {
    const auto day=side::wall_day();
    const auto world=travel::world();
    if(const auto v=visited.find(world);v!=visited.end() && !jammed() && spread(0,1)<ancient_ratio)
        for(int i=ancient_ghosts(day-v->second);i>0;--i) add_ghost(size_t(side::random_range(1,58)*100+side::random_range(1,98)),ghost,true);
    visited[world]=day;
    if(int(here().npcs.size())>count(here(),none)) send_bytes(peer,current_state());
}
// HarvestHarvestedTree @005ef670: an ancestor ghost, at five times the Harvest
// Festival's chance. [S] The master server sets that chance; 1% is assumed.
constexpr float festival_chance=1;
inline void on_harvest(size_t tile) {
    if(holidays::legacy!=7 || spread(0,100)>=festival_chance*5 || !add_ghost(tile,ancestor)) return;
    for(int delay:{0,200,400}) side::world_effect(0x5b,side::centre(tile),0,0,delay);
    side::world_sfx("audio/skel.wav");
}
inline void update(uint64_t now) {                                   // NPCList::Update @008fed90
    auto& l=here();
    if(now<l.ticked+100) return;
    const int ms=int(std::min<uint64_t>(2000,l.ticked?now-l.ticked:100));
    l.ticked=now;
    run_blasters(now);
    for(size_t i=0;i<l.npcs.size();++i) {
        auto& n=l.npcs[i];
        switch(n.type) {
            case ghost: case ancestor: case shark: case winter: move_ghost(n,ms); break;
            case jar:                                                // closed for 2 s, then open until 5 s
                n.speed+=ms/1000.f;
                if(n.speed>=5) n.type=none; else if(n.speed>=2) suck_up(n);
                break;
            case bees: move_bees(n,ms); break;
            case tentacle: move_tentacle(n,ms); break;
            case blast: move_blast(n,ms); break;
            case pinata: move_pinata(n,ms); break;
            default: break;
        }
    }
    for(auto& b:l.beams) b.left-=ms;
}
// UpdateMawWorld @005faeb0, every g_holidayEffectRateSeconds in worlds with
// Growganoth's weather: some 1226 tiles toggle, 1222 and 1224 trade places away
// from the middle, and a tentacle appears. [S] The master server sets the rate
// and the count of changes; 5 s and 3 are assumed.
constexpr int maw_seconds=5, maw_changes=3;
inline void update_maw() {
    auto& g=room().game;
    for(int tries=300, moved_tiles=0, toggled=0;tries>0 && (moved_tiles<maw_changes || toggled<maw_changes);--tries) {
        const int x=side::random(100), y=side::random(55);
        if(y>=14 && y<=16 && x>=47 && x<=52) continue;
        const auto tile=size_t(y*100+x);
        auto& fg=g.foreground[tile];
        if(fg==1226 && toggled<maw_changes) { g.fixture_tiles[tile].flags^=0x40; ++toggled; }
        else if((fg==1222 || fg==1224) && moved_tiles<maw_changes) { fg=fg==1222?1224:1222; ++moved_tiles; }
        else continue;
        side::publish(tile);
    }
    add_tentacle();
}
inline uint64_t next_maw=0;
inline void tick(uint64_t now) {
    std::set<std::string> live;
    for(const auto& o:side::online()) live.insert(o.world);
    const bool maw=holidays::legacy==8 && now>=next_maw;
    if(maw) next_maw=now+maw_seconds*1000;
    for(const auto& w:live) if(worlds.rooms.count(w)) side::in_room(w,[&] {
        if(maw && room().game.current_weather==9) update_maw();
        update(now);
    });
}
inline void self_test() {
    using side::expect;
    const auto legacy=holidays::legacy; holidays::legacy=0;
    {
        side::TestWorld t("NPCTEST",{{4344,93}});
        lists.erase(t.name);
        Session s; auto* p=t.add(s,701,"Ray",20,20);
        auto& g=room().game;
        for(int x=0;x<100;++x) g.foreground[size_t(21*100+x)]=2;
        g.item_collision[2]=worlds.base.item_collision[2]=1;
        s.inventory.add(ghost_jar,1);
        expect(tile_action(p,s,ghost_jar,22,20) && !s.inventory.quantity(ghost_jar) && here().npcs.size()==1,"ghost jar placed");
        auto packets=t.updates(34);
        expect(packets.size()==1 && packets[0][5]==jar && packets[0][7]==added && wire::at32(packets[0].data()+52)==s.id,"jar packet");
        add_ghost(1922); suck_up(here().npcs[0]);
        expect(here().npcs[1].first==1,"jar pulls the ghost");
        for(uint64_t at=100000;at<102000;at+=100) update(at);
        expect(s.inventory.quantity(ghost_in_jar)==1 && t.sent("I caught a ghost!") && !ghosts(here()),"ghost caught");
        add_ghost(2020); slime(*find(ghosts(here())?int(here().npcs.size())-1:0));
        expect(playmod_manager::has(s,152),"slimed");
        lists.erase(t.name);
        g.foreground[300]=ghost_charm; g.fixture_tiles[300].flags=0x40;
        expect(!add_ghost(505) && add_ghost(505,ghost,true),"ghost charm");
        lists.erase(t.name);
        g.foreground[2015]=4344;
        handle_text(p,s,"",{{"dialog_name","blaster"},{"tilex","15"},{"tiley","20"},{"often","1"},{"speed","900"},{"disable","0"}});
        expect(here().blasters[2015].often==2 && here().blasters[2015].speed==250 && !here().blasters[2015].off,"blaster settings clamp");
        add_blast(2015,0,250);
        for(int i=0;i<20 && !s.respawn_at;++i) move_blast(here().npcs[0],100);
        expect(s.respawn_at,"blaster kills"); s.respawn_at=0;
        lists.erase(t.name);
        const int id=add_pinata(); auto* n=find(id); n->at=side::centre(s); n->second=2;
        punch(s,uint8_t(id),{n->at.x+500,n->at.y},n->at); expect(n->second==2,"pinata range");
        punch(s,uint8_t(id),n->at,n->at); expect(n->second==1 && t.updates(34).back()[7]==hit,"pinata hit");
        punch(s,uint8_t(id),n->at,n->at); expect(!find(id) && t.sent("from the Ultra Pinata!"),"pinata smashed");
        expect(ancient_ghosts(10)==0 && ancient_ghosts(11)==1 && ancient_ghosts(500)==13,"ancient worlds");
        lists.erase(t.name);
    }
    holidays::legacy=legacy;
}
} // namespace npcs
