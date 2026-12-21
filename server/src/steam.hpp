// SPDX-License-Identifier: MIT
// Steam: generators (Steam Stomper, Steam Revolver, Steam Engine), the per-world
// puff simulation and the steam packet. Rules from the historical server export;
// each cites its function address. Stand-ins are marked [S], inferences [I].
//
// Steam packet, confirmed for 5.63: game update type 32 is dispatched at
// 0x140568313 to GameLogicComponent::HandleSteamEvent 0x140551040, which reads
// the subtype from header byte 3 and the tile from +0x2c/+0x30 (same subtype
// table as the 5.43 PDB GameLogicComponent::HandleSteamEvent 140bb42b0). The
// historical GameWorld::SendSteamPacket @0058b0f0 builds exactly that: type 0x20,
// byte 3 = subtype, netID -1, x at +0x2c, y at +0x30, sent to the whole world.
// Subtypes: 0/0x10/0x12/0x13 puff from a generator (down/up/engine right/left),
// 1/2 valve, 3 vent, 4/5 door, 6-9 scrambler direction, 10-13 collector
// direction, 0x0e/0x0f launcher, 0x11 scrambler kills a puff, 0x14-0x16 Spirit
// Storage, 0x17 lamp, 0x18/0x19 spikes.
#pragma once
namespace steam {
using namespace dialogs;
constexpr uint16_t stomper=3270, revolver=3496, launcher=3498, engine=3558, valve=3280, vent=3284, door=3286;
constexpr uint16_t collector=3412, scrambler=3414, pipe=3592, ssu=3724, funnel=3752, funnel_up=3754, funnel_down=3756;
constexpr uint16_t crossover=3766, crank=3768, lamp=3770, spikes=3772, nuclear_fuel=3196, forge=3194;
constexpr unsigned slots=50, max_generators=20, max_powered=100;
constexpr uint8_t puff_life=100; // AddPuff: 100 when RT_SERVER_PROTOCOL >= 31, else 50 [I: modern protocol]
constexpr int dx[4]={1,0,-1,0}, dy[4]={0,1,0,-1}; // 0 right, 1 down, 2 left, 3 up
constexpr uint16_t on=0x40, flipped=0x20;

inline const std::pair<uint16_t,const char*> catalog_names[]={
    {stomper,"Steam Stomper"},{revolver,"Steam Revolver"},{launcher,"Steam Launcher"},{engine,"Steam Engine"},
    {valve,"Steam Valve"},{vent,"Steam Vent"},{door,"Steam Door"},{collector,"Steam Collector"},{scrambler,"Steam Scrambler"},
    {pipe,"Steam Pipe"},{ssu,"Spirit Storage Unit"},{funnel,"Steam Funnel"},{funnel_up,"Steam Funnel - Up"},
    {funnel_down,"Steam Funnel - Down"},{crossover,"Steam Crossover"},{crank,"Steam Crank"},{lamp,"Steam Lamp"},
    {spikes,"Steam Spikes"},{nuclear_fuel,"Nuclear Fuel"},{forge,"Forge"},{3260,"Steam Tubes"},
};
inline unsigned verify_catalog(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& [id,name]:catalog_names)
        if(id>=names.size() || names[id]!=name) { log(std::string("CATALOG steam id ")+std::to_string(id)+" is not "+name); ++bad; }
    return bad;
}

// GameWorld::SendSteamPacket @0058b0f0.
inline wire::Bytes packet(unsigned x,unsigned y,uint8_t subtype) {
    auto b=wire::update(0x20,{},-1,0);
    b[7]=subtype;
    wire::put32(b,48,x); wire::put32(b,52,y);
    return b;
}
inline uint8_t action_of(const gameplay::World& g,uint16_t id) { return id<g.item_actions.size()?g.item_actions[id]:0; }
// IsSteamGenerator @00775ba0, IsSteamPowered @00775b50.
inline bool generator(uint16_t id) { return id==stomper || id==revolver || id==engine; }
inline bool powered(uint16_t id) {
    return id==valve || id==vent || id==door || id==collector || id==scrambler || id==launcher || id==lamp || id==spikes;
}
// Tile::AcceptsSteam @00790510.
inline bool accepts(const gameplay::World& g,uint16_t id) {
    const auto a=action_of(g,id);
    return a==69 || a==70 || a==71 || id==door || id==launcher || id==pipe || id==ssu || id==spikes || id==lamp;
}
// Direction kept in the tile flags (scrambler, collector):
// RemoveFlag(0x220); SetFlag(((dir>>1)+2+((dir&1)<<4))<<5). The value always includes 0x40.
inline void rotate(uint16_t& flags,unsigned dir) {
    flags=uint16_t((flags&~0x220u)|((((dir>>1)&0x7f)+2+((dir&1)<<4))<<5));
}
inline unsigned rotation(uint16_t flags) { return ((flags>>9)&1)+((flags>>5)&1)*2; }

struct Puff { int x=0,y=0; uint8_t dir=0, life=0, wait=0; };
struct Manager {
    std::array<Puff,slots> puffs{};
    uint64_t clock=0, engines=0;
    std::vector<wire::Bytes> out;             // Spirit Storage object and tile packets, sent by tick()
    std::vector<std::string> messages;
    std::set<uint32_t> prizes;                // Ghost Charms from a storage unit (object flag 4)
    std::set<unsigned> kill;                  // SteamManager::KillPuff tile flag 4, kept server-side [S]
    std::map<unsigned,uint64_t> ready;        // generator tile cooldown (Tile +0x34)
};
inline std::map<std::string,Manager> managers;

// SteamManager::AddPuff @0090a520: a free slot, else the one with the least life.
inline void add_puff(Manager& m,int x,int y,uint8_t dir) {
    size_t at=0;
    for(size_t i=0;i<slots;++i) {
        if(!m.puffs[i].life) { at=i; break; }
        if(m.puffs[i].life<m.puffs[at].life) at=i;
    }
    m.puffs[at]={x,y,dir,puff_life,0};
}

// One 100 ms step of SteamManager::Update @00909a90. `send(x,y,subtype)` reaches
// every player in the world; `random(n)` is Random @0049e530.
template<class Send,class Random> inline void step(gameplay::World& g,Manager& m,Send send,Random random) {
    auto inside=[](int x,int y) { return x>=0 && x<100 && y>=0 && y<60; };
    for(auto& p:m.puffs) {
        if(!p.life) continue;
        const bool here=inside(p.x,p.y);
        const unsigned index=here?unsigned(p.y*100+p.x):0;
        auto flags_at=[&](unsigned i) -> uint16_t { const auto t=g.fixture_tiles.find(i); return t==g.fixture_tiles.end()?0:t->second.flags; };
        if(p.wait) {
            bool released=false;
            if(here) {
                if(m.kill.count(index)) { p.wait=0; p.life=0; m.kill.erase(index); continue; }
                const auto fg=g.foreground[index];
                if((fg==valve || fg==collector || fg==scrambler) && (flags_at(index)&on)) { p.wait=0; released=true; }
            }
            if(!released) { if(--p.wait==0) p.life=0; continue; }
        }
        // Neighbour scan: which directions may the puff take.
        bool open[4]={}; unsigned count=0;
        for(unsigned d=0;d<4;++d) {
            const int nx=p.x+dx[d], ny=p.y+dy[d];
            if(!inside(nx,ny)) continue;
            const auto n=g.foreground[size_t(ny*100+nx)];
            if(!accepts(g,n)) continue;
            const auto nflags=flags_at(unsigned(ny*100+nx));
            bool ok=true;
            if(n==lamp || n==spikes) ok=d==3;
            else if(n==crank) ok=(nflags&on)?!(d&1):(d&1);
            else if(n==valve) ok=d==0?(nflags&flipped)!=0:!(d==2 && (nflags&flipped));
            else if((d==0 || d==2) && n==vent) ok=false;
            else if(d==1 && n==ssu) ok=false;
            open[d]=ok; count+=ok;
        }
        unsigned dir=p.dir;
        const unsigned back=dir+2>3?dir-2:dir+2;
        if(here) {
            auto& tile=g.fixture_tiles[index];
            const auto fg=g.foreground[index];
            const auto x=unsigned(p.x), y=unsigned(p.y);
            if(fg==vent) send(x,y,3);
            if(fg==lamp) { p.life=0; send(x,y,0x17); }
            if(fg==spikes) { p.life=0; tile.flags^=on; send(x,y,(tile.flags&on)?0x18:0x19); }
            if(fg==door) { p.life=0; tile.flags^=on; send(x,y,uint8_t(5-((tile.flags>>6)&1))); continue; }
            if(fg==launcher) { p.life=0; tile.flags|=on; send(x,y,0x0e); continue; }
            if(fg==ssu) { // 0x14 nothing stored, 0x15 stored, 0x16 exploded
                p.life=0;
                const bool stored=spirit_storage::store(g,index,m.out,m.messages,m.prizes,random);
                send(x,y,uint8_t(!stored?0x14:g.foreground[index]==spirit_storage::destroyed?0x16:0x15));
                continue;
            }
            if(fg==crossover) {
                static constexpr unsigned straight[4]={1,0,3,2}, turned[4]={3,2,1,0};
                const unsigned next=(tile.flags&flipped)?turned[p.dir&3]:straight[p.dir&3];
                const bool keep=open[next];
                for(auto& o:open) o=false;
                open[next]=keep; dir=next;
            } else if(fg==crank) {
                if(!(tile.flags&on)) open[0]=open[2]=false; else open[1]=open[3]=false;
            } else if(fg==funnel) {
                open[1]=open[3]=false;
                if(!(tile.flags&flipped)) { open[2]=false; dir=0; } else { open[0]=false; dir=2; }
            } else if(fg==funnel_up) { open[0]=open[1]=open[2]=false; dir=3; }
            else if(fg==funnel_down) { open[0]=open[2]=open[3]=false; dir=1; }
            else if(fg==valve) {
                if(!(tile.flags&on)) {
                    p.wait=30;
                    send(x,y,uint8_t(((tile.flags>>5)&1)+1));
                    tile.flags^=on;
                    continue;
                }
                tile.flags&=uint16_t(~on);
                if(!(tile.flags&flipped)) open[2]=false; else open[0]=false;
                if((p.dir&0xfd)==1) { if(open[0]) dir=0; else if(open[2]) dir=2; }
                tile.flags^=flipped;
            }
            if(fg==scrambler) {
                if(!(tile.flags&on)) {
                    p.wait=30;
                    if(count<2) { send(x,y,0x11); m.kill.insert(index); }
                    else {
                        unsigned r=0;
                        do r=unsigned(random(4)); while(r==back || !open[r]);
                        send(x,y,uint8_t(r+6));
                        rotate(tile.flags,r);
                    }
                    continue;
                }
                dir=rotation(tile.flags);
                tile.flags&=uint16_t(~on);
            }
            if(fg==collector) {
                p.wait=200;
                // SteamManager::SteamPuffsWaitingHere @0090a5f0.
                int waiting=0;
                for(const auto& q:m.puffs) if(q.life && q.x==p.x && q.y==p.y && q.wait) ++waiting;
                if(int(count+(open[back]?0:1))<=waiting+1) {
                    const auto before=tile.flags;
                    if(!(before&on)) { send(x,y,uint8_t(back+10)); rotate(tile.flags,back); }
                    else {
                        tile.flags&=uint16_t(~on);
                        const unsigned held=rotation(before);
                        unsigned next=0;
                        for(auto& q:m.puffs) {
                            if(!q.life || q.x!=p.x || q.y!=p.y || !q.wait) continue;
                            bool sent=false;
                            while(next<4) {
                                const unsigned d=next++;
                                if(d==held || !open[d]) continue;
                                q.wait=0; q.dir=uint8_t(d); q.x+=dx[d]; q.y+=dy[d]; --q.life;
                                sent=true; break;
                            }
                            if(!sent) { q.wait=0; q.life=0; }
                        }
                    }
                }
                continue;
            }
        }
        // Movement: ahead, then a right turn, then the other side; never back.
        unsigned d=dir&3;
        if(!open[d]) {
            d=(d+1)&3;
            if(!open[d]) { d=(d+2)&3; if(!open[d]) { p.life=0; continue; } }
        }
        p.dir=uint8_t(d); p.x+=dx[d]; p.y+=dy[d];
        if(p.life) --p.life;
    }
}
// SteamManager::UpdateSteamEngines @00909870: every 3000 ms each Steam Engine
// (action 79) at 500 degrees or more puffs right (left when flipped).
template<class Send> inline void engines(gameplay::World& g,Manager& m,uint64_t now,Send send) {
    if(now<m.engines+3000) {
        if(now+9000<m.engines) m.engines=now-3000;
        return;
    }
    m.engines=now;
    for(unsigned i=0;i<g.foreground.size();++i) {
        if(action_of(g,g.foreground[i])!=79 || g.timed_value(i,now)<500) continue;
        const auto t=g.fixture_tiles.find(i);
        const bool left=t!=g.fixture_tiles.end() && (t->second.flags&flipped);
        add_puff(m,int(i%100),int(i/100),left?2:0);
        send(i%100,i/100,left?0x13:0x12);
    }
}
// SteamManager::Update @00909a90: clock catch-up, engines, then 100 ms steps.
template<class Send,class Random> inline void update(gameplay::World& g,Manager& m,uint64_t now,Send send,Random random) {
    if(now>m.clock+1000) m.clock=now-1000;
    engines(g,m,now,send);
    while(now>=m.clock+101) { m.clock+=100; step(g,m,send,random); }
}
inline auto world_sender(Room& r) {
    return [&r](unsigned x,unsigned y,uint8_t subtype) {
        const auto b=packet(x,y,subtype);
        for(const auto& [peer,player]:r.players) if(peer->state==ENET_PEER_STATE_CONNECTED) send_bytes(peer,b);
    };
}
// Every world with players runs its own SteamManager; an empty world drops it [I].
inline void tick(uint64_t now) {
    for(auto& [name,r]:worlds.rooms) {
        if(r.players.empty()) { managers.erase(name); continue; }
        auto& m=managers[name];
        auto to_world=world_sender(r);
        // Steam events change tile flags (doors, valves, spikes...), so the world needs saving.
        update(r.game,m,now,[&](unsigned x,unsigned y,uint8_t subtype) { to_world(x,y,subtype); r.dirty=true; },
               [&r](int n) { return r.game.random(n); });
        for(const auto& [peer,player]:r.players) if(peer->state==ENET_PEER_STATE_CONNECTED) {
            for(const auto& b:m.out) send_bytes(peer,b);
            for(const auto& text:m.messages) say(peer,text);
        }
        m.out.clear(); m.messages.clear();
    }
}

// HandleObjectActivateRequest @0059a530: picking up a unit's Ghost Charm is Epic Quest 19.
inline bool took_prize(uint32_t uid) {
    const auto m=managers.find(travel::world());
    return m!=managers.end() && m->second.prizes.erase(uid);
}

// --- player hooks -----------------------------------------------------------------
inline bool full_health(const Session& s) {
    const auto h=session_rules::health.find(&s);
    return h==session_rules::health.end() || h->second.damage<=0 || h->second.last+3000<session_rules::now();
}
// HandleTileActivateRequest @00598450, steam branch: Stomper and Revolver puff
// (cooldown 1500 ms per tile, full health only); Steam Launcher fires when loaded
// and needs no reach check.
inline bool activate(ENetPeer*,Session& s,unsigned x,unsigned y,uint64_t now=now_ms()) {
    if(x>=100 || y>=60 || s.respawn_at) return false;
    auto& g=room().game;
    const auto index=y*100+x;
    const auto fg=g.foreground[index];
    if(fg!=stomper && fg!=revolver && fg!=launcher) return false;
    if(fg!=launcher && !within_reach(s,int(x),int(y))) return false;
    auto& m=managers[travel::world()];
    auto send=world_sender(room());
    if(fg==launcher) {
        auto& flags=g.fixture_tiles[index].flags;
        if(flags&on) { send(x,y,0x0f); flags&=uint16_t(~on); }
        return true;
    }
    if(!full_health(s)) return true;
    auto& ready=m.ready[index];
    if(now<ready) return true;
    ready=now+1500;
    if(fg==stomper) { send(x,y,0); add_puff(m,int(x),int(y),1); return true; }
    if(y>0 && accepts(g,g.foreground[index-100])) { send(x,y,0x10); add_puff(m,int(x),int(y),3); }
    else if(y<59 && accepts(g,g.foreground[index+100])) { send(x,y,0); add_puff(m,int(x),int(y),1); }
    return true;
}
// Subtype 3 hook: placement limits (HandleTileChangeRequest asm 5b1a03/5b1a22, Super
// Mods exempt, asm 5b83ee) and Nuclear Fuel (OnUseConsumableItem asm 5c53da).
inline bool tile(ENetPeer* peer,Session& s,uint32_t tool,uint32_t x,uint32_t y,uint64_t now=now_ms()) {
    if(x>=100 || y>=60 || tool>65535 || s.respawn_at || !within_reach(s,int(x),int(y))) return false;
    const auto index=y*100+x;
    auto& g=room().game;
    const auto fg=g.foreground[index];
    if(tool==nuclear_fuel) {
        if(!s.inventory.quantity(nuclear_fuel)) return false;
        const auto t=g.fixture_tiles.find(index);
        const bool heated=(fg==forge || fg==engine) && t!=g.fixture_tiles.end() && t->second.extra.size()==5 && (t->second.extra[0]==27 || t->second.extra[0]==38);
        if(!heated) { bubble(peer,s,"`4I can't use Nuclear Fuel there!``"); return true; }
        const auto degrees=g.timed_value(index,now);
        if(degrees>1900) { bubble(peer,s,"`4Yikes, that is plenty hot already!``"); return true; }
        // TileExtra::ModGrowth @00796e90 (-100, cap 2000): the countdown gains 100.
        g.set_timed(index,std::min<uint32_t>(degrees+100,2000),now);
        throws::to_tile(s,index,nuclear_fuel);
        social::publish(index);
        room().dirty=true;
        s.inventory.remove(nuclear_fuel,1);             // GameWorld::ConsumableConsume @005bf600 [I]
        send_inventory(peer,s);
        return true;
    }
    if(fg || !s.inventory.quantity(uint16_t(tool)) || moderation::is_smod(s)) return false;
    const auto counted=[&](auto pred) { return std::count_if(g.foreground.begin(),g.foreground.end(),pred); };
    if(generator(uint16_t(tool)) && counted([](uint16_t id) { return generator(id); })>=max_generators) {
        bubble(peer,s,"``Steam Code Regulations prohibit more than 20 steam generators in a world.");
        families::reconcile(peer,s,index); return true;
    }
    if(powered(uint16_t(tool)) && counted([](uint16_t id) { return powered(id); })>=max_powered) {
        bubble(peer,s,"``Steam Code Regulations prohibit more than 100 steam-powered items in a world.");
        families::reconcile(peer,s,index); return true;
    }
    return false;
}
} // namespace steam
