// SPDX-License-Identifier: MIT
#pragma once
// The Trial of the Wolf and the Halls of Valhowla: Wolf Whistle and Challenge
// of Fenrir (GameWorld::OnUseConsumableItem @005bf910, branches at 005c5805
// and 005c5a90), TouchedWolfTotem @008ac670, GiveOutWolfPrize @008ab410,
// TouchedValhowlaPrize @008acd70, RandomizeValhowla @006d9a40 and the eviction
// in GameClient::Update. [S] marks stand-ins, [I] inferences.
#include "side_packets.hpp"
#include "carnival.hpp"
#include "salesman.hpp"

namespace wolfworld {
using namespace side_hooks;
constexpr uint16_t whistle=2992, totem=2994, challenge_item=4364, treasure=4368, ticket=4354, golden_ticket=4356,
    wolf_spirit=3134, steel_wolf=4380, monocle=4362, tree_decorations=3204;
constexpr uint16_t trial_mod=131, done_mod=132, fenrir_mod=169;
constexpr int totem_effect=0x2e;
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {2992,"Wolf Whistle"},{2994,"Great Wolf Totem"},{4364,"Challenge of Fenrir"},{4368,"Valhowla Treasure"},{4354,"Wolf Ticket"},
    {4356,"Enchanted Wolf Ticket"},{3134,"Wolf Spirit"},{4380,"Head Bangin' Steel Wolf"},{4362,"Ghost Wolf Monocle"},
    {8,"Bedrock"},{102,"Wooden Platform"},{4,"Lava"},{162,"Death Spikes"},{3556,"Dark Cave Background"}};

// Extra stat 0x8c: bits 0-6 the Wolfworlds beaten, bits 10-13 the treasures of
// the current Challenge. Saved with the player.
constexpr uint16_t stat_bits=0x8c;
struct Trial { bool wolf=false, fenrir=false; };
inline std::map<uint32_t,Trial> trials;

inline bool prefixed(const std::string& w,const char* p) { return w.rfind(p,0)==0; }
inline bool is_wolfworld(const std::string& w) { return prefixed(w,"WOLFWORLD"); }
inline bool is_valhowla(const std::string& w) { return prefixed(w,"VALHOWLA"); }
inline bool event_world(const std::string& w) { return is_wolfworld(w) || is_valhowla(w); }
inline int number(const std::string& w) {
    const auto at=w.find('_');
    return at==std::string::npos || !side::digits(w.substr(at+1),4)?0:std::stoi(w.substr(at+1));
}
inline bool immune(const Session& s) { return moderation::is_mod(s); }

// [S] The reference loads wolfworld_n.map and valhowla.map, which are not in
// its export. These are generated parkours with the same rules: bedrock around,
// deadly floors, jump-through platforms, and the totem at the far end.
inline void build_parkour(gameplay::World& w,int n) {
    std::mt19937 r(unsigned(4242+n));
    auto between=[&](int a,int b) { return a+int(r()%unsigned(b-a+1)); };
    w.foreground.assign(6000,0); w.background.assign(6000,14);
    w.fixture_tiles.clear(); w.trees.clear(); w.drops.clear();
    auto put=[&](int x,int y,uint16_t id) { if(x>=0 && x<100 && y>=0 && y<60) w.foreground[size_t(y*100+x)]=id; };
    for(int x=0;x<100;++x) { put(x,53,4); for(int y=54;y<60;++y) put(x,y,8); }
    int x=2, y=50, dir=1;
    for(int k=0;k<5;++k) put(x+k,y,8);
    put(x+1,y-1,6);
    x+=5;
    while(y>8) {
        x+=dir*between(1,2);                       // a gap of one or two tiles
        y-=between(0,2);
        if(x<4 || x>93) { dir=-dir; x+=dir*3; y-=3; }
        const int width=between(3,4);
        for(int k=0;k<width;++k) put(x+dir*k,y,102);
        if(between(0,9)<std::min(n,6)) put(x+dir*(width/2),y-1,162);
        x+=dir*width;
    }
    for(int k=0;k<4;++k) { put(x+dir*k,y,8); put(x+dir*k,y-1,0); }
    put(x+dir*2,y-1,totem);
}
// [S] valhowla.map was an external file: 30 rooms of 15x10 tiles, shuffled by the server.
// This stand-in keeps the grid and draws simple rooms with openings on all sides, a
// checkpoint in each and the four treasures in four different rooms.
constexpr int columns=6, rows=5, room_width=15, room_height=10, left_edge=5, top_edge=4; // 6x5 rooms, @006d9a40
inline void build_valhowla(gameplay::World& g) {
    std::fill(g.foreground.begin(),g.foreground.end(),uint16_t(8));
    std::fill(g.background.begin(),g.background.end(),uint16_t(14));
    g.trees.clear(); g.drops.clear(); g.fixture_tiles.clear(); g.provider_tiles.clear();
    const uint16_t block=10; // Rock
    std::vector<int> order(size_t(columns*rows));
    for(int i=0;i<columns*rows;++i) order[size_t(i)]=i;
    std::shuffle(order.begin(),order.end(),side::rng());
    for(int n=0;n<columns*rows;++n) {
        const int at=order[size_t(n)], x0=left_edge+at%columns*room_width, y0=top_edge+at/columns*room_height;
        const auto put=[&](int x,int y,uint16_t id) { g.foreground[size_t((y0+y)*100+x0+x)]=id; };
        for(int y=0;y<room_height;++y) for(int x=0;x<room_width;++x) put(x,y,y==room_height-1 && (x<5 || x>8)?block:uint16_t(0));
        if(at%columns==0) for(int y=0;y<room_height;++y) put(0,y,block);
        if(at%columns==columns-1) for(int y=0;y<room_height;++y) put(room_width-1,y,block);
        if(at/columns==rows-1) for(int x=5;x<=8;++x) put(x,room_height-1,block);
        for(int x:{5,6}) put(x,6,block);
        for(int x:{8,9}) put(x,3,block);
        if(n==0) { put(2,room_height-2,6); put(2,room_height-1,8); } // the main door replaces one checkpoint
        else if(n<=4) put(11,room_height-2,treasure);
        else put(2,room_height-2,410);
    }
}
inline void build(const std::string& name) {
    if(!worlds.prepare(name)) return;
    auto& r=worlds.rooms.at(name);
    if(is_wolfworld(name)) build_parkour(r.game,number(name)); else build_valhowla(r.game);
    r.specials.clear(); r.initialized=true;
}

// Entering by name needs the running trial, which also picks the copy.
inline bool join(ENetPeer* peer,Session& s,std::string& name) {
    if(!event_world(name)) return true;
    const bool wolf=is_wolfworld(name);
    if(!immune(s) && !playmod_manager::has(s,wolf?trial_mod:fenrir_mod)) {
        say(peer,"That world is beyond you at this time.");
        call(peer,{V::str("OnFailedToEnterWorld")});
        if(s.phase!=Phase::world) world_menu(peer,s);
        return false;
    }
    if(!number(name)) name=std::string(wolf?"WOLFWORLD_":"VALHOWLA_")+std::to_string(wolf?side::random_range(1,8):side::random_range(1,101));
    if(!worlds.rooms.count(name) || (!wolf && worlds.rooms.at(name).players.empty())) build(name);
    return true;
}
inline uint32_t seconds_left(Session& s,uint16_t mod) {
    const auto* t=playmod_manager::timed(s,mod);
    return t?playmod_manager::remaining(*t,side::now_ms()):0;
}
inline void on_enter(ENetPeer* peer,Session& s) {
    auto& t=trials[s.id];
    t.wolf=playmod_manager::timed(s,trial_mod)!=nullptr; t.fenrir=playmod_manager::timed(s,fenrir_mod)!=nullptr;
    const auto& w=travel::world();
    if(is_wolfworld(w) && t.wolf) carnival::countdown({peer,&s},0,int(seconds_left(s,trial_mod)),-1);
    if(is_valhowla(w) && t.fenrir) {
        s.progress.stats[stat_bits]&=~(0xfu<<10);
        carnival::countdown({peer,&s},0,int(seconds_left(s,fenrir_mod)),-1);
    }
}

inline void use_whistle(ENetPeer* peer,Session& s) {
    if(is_wolfworld(travel::world())) { side::bubble(peer,s.id,"`4I'm already in the Wolfworld! I should get outta here...``"); return; }
    if(!playmod_manager::has(s,trial_mod)) {
        const auto change=playmod_manager::add(s,whistle,trial_mod,600,side::now_ms());
        playmod_manager::apply(peer,s,change);
        if(!change.ok) { side::bubble(peer,s.id,"Nevermind, I'm just not feelin' it. Try again!"); return; }
        side::world_packet(side::throw_between(s.id,s.id,whistle));
        side::positioned(s,"audio/snd037.wav");
        side::bubble(peer,s.id,"`6I SHALL FACE THE WOLF!!!``");
    }
    transfer(peer,s,"WOLFWORLD_"+std::to_string(side::random_range(1,8)),"");
}
inline void use_challenge(ENetPeer* peer,Session& s) {
    if(!holidays::active(holidays::wolf)) { side::bubble(peer,s.id,"`4This challenge only works on All Howl's Eve!``"); return; }
    if(is_valhowla(travel::world())) { side::bubble(peer,s.id,"`4I'm already in Valhowla! I should get outta here...``"); return; }
    if(!playmod_manager::has(s,fenrir_mod)) {
        const auto change=playmod_manager::add(s,challenge_item,fenrir_mod,180,side::now_ms());
        playmod_manager::apply(peer,s,change);
        if(!change.ok) { side::bubble(peer,s.id,"Nevermind, I'm just not feelin' it. Try again!"); return; }
        side::world_packet(side::throw_between(s.id,s.id,challenge_item));
        side::positioned(s,"audio/snd037.wav");
        side::bubble(peer,s.id,"`6I ACCEPT THE CHALLENGE OF FENRIR``");
    }
    transfer(peer,s,"VALHOWLA_"+std::to_string(side::random_range(1,101)),"");
}
// The reference ships these maps locked by an admin: nobody builds in them [S].
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(item==whistle || item==challenge_item) {
        if(!s.inventory.quantity(uint16_t(item))) return true;
        if(size_t(y*100+x)!=side::tile_of(s)) { side::bubble(peer,s.id,"Must be used on a person."); return true; }
        if(item==whistle) use_whistle(peer,s); else use_challenge(peer,s);
        return true;
    }
    if(!event_world(travel::world()) || moderation::is_smod(s)) return false;
    return item==18 || item==32 || side::item_action(uint16_t(item))!=8;
}
// OnDropItem @0054ddb0, the trash branch and HandleGiveItem @006622e0.
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const Fields& f) {
    (void)which;
    auto get=[&](const char* k) { const auto i=f.find(k); return i==f.end()?std::string():i->second; };
    const auto action=get("action"), dialog=get("dialog_name");
    const bool drop=action=="drop" || dialog=="drop_item", trash=action=="trash" || dialog=="trash_item", give=dialog=="give_item";
    if(!drop && !trash && !give) return false;
    auto id=get("itemID"); if(id.empty()) id=get("");
    if(id.rfind("itemID|",0)==0) id=id.substr(7);
    while(!id.empty() && !std::isdigit(static_cast<unsigned char>(id.back()))) id.pop_back();
    const bool held=(id==std::to_string(whistle) && playmod_manager::has(s,trial_mod))
        || (id==std::to_string(challenge_item) && playmod_manager::has(s,fenrir_mod));
    if(!held) return false;
    side::bubble(peer,s.id,give?"You can't give that away while wolfed out!":trash?(id==std::to_string(whistle)?
        "Can't drop whistles while wolfed out!":"Can't drop Challenges while wolfed out!"):"You can't drop that while wolfed out.");
    return true;
}

// ------------------------------------------------------------------- prizes
inline uint16_t roll_prize() {
    int total=0; for(const auto& o:salesman::wolf_prizes) total+=o.second;
    int r=side::random(total);
    for(const auto& o:salesman::wolf_prizes) if((r-=o.second)<0) return o.first;
    return totem;
}
// GiveOutWolfPrize. A prize with odds above 1 in 20 also grants a ticket.
inline void give_prize(ENetPeer* peer,Session& s,bool daily) {
    uint16_t item=roll_prize();
    while((s.clothing[6]==wolf_spirit && (item==1188 || item==124)) || (item==3250 && holidays::legacy!=9)) item=roll_prize();
    const unsigned count=item==3136 || item==whistle?3:1;
    const bool wants_ticket=salesman::total_odds(salesman::defs[1])/std::max(1u,salesman::odds_of(salesman::defs[1],item))<20;
    side::give_or_drop(peer,s,item,count);
    std::string text=daily?"`9Daily Bonus: ``":"`9You have been granted ";
    text+=count==1?"a "+side::item_name(item):std::to_string(count)+" "+side::item_name(item)+"s";
    if(wants_ticket) {
        const bool fits=s.inventory.add(ticket,1);
        if(fits && s.inventory.quantity(ticket)>=100) { s.inventory.remove(ticket,100); s.inventory.add(golden_ticket,1); }
        if(fits) side::send_inventory(peer,s);
        if(fits) text+=daily?" and a Wolf Ticket!``":" and a Wolf Ticket by the Wolf Spirit!``";
        else text+=daily?", and you would get a Wolf Ticket, but you don't have room!``":" by the Wolf Spirit. It would also give you a Wolf Ticket but you don't have room!``";
    } else if(!daily) text+=" by the Wolf Spirit!``";
    say(peer,text); side::bubble(peer,s.id,text);
    if(!daily && holidays::legacy==9) if(const int n=side::random(20)) {
        side::give_or_drop(peer,s,tree_decorations,unsigned(n));
        crafting::score(peer,s,8,n);
        say(peer,"You also got "+std::to_string(n)+" `2Tree Decorations``!");
    }
    log("[R] "+printable(s.name)+" wolf prize "+side::item_name(item));
}
inline void finish_trial(ENetPeer* peer,Session& s,uint16_t mod,uint16_t item) {
    playmod_manager::apply(peer,s,playmod_manager::remove(s,mod));
    // RemoveMod @007ee140 takes the whistle or challenge with the mod.
    if(s.inventory.remove(item,1)) side::send_inventory(peer,s);
    auto& t=trials[s.id]; (mod==trial_mod?t.wolf:t.fenrir)=false;
}
inline bool touch_totem(ENetPeer* peer,Session& s,size_t tile) {
    const int n=number(travel::world());
    if(!is_wolfworld(travel::world()) || n<1 || n>10 || !playmod_manager::has(s,trial_mod)) return false;
    const auto left=seconds_left(s,trial_mod);
    carnival::countdown({peer,&s},1);
    give_prize(peer,s,false);
    std::vector<std::string> lines;
    if(daily_bonus::earn(s,7,lines)) { for(const auto& l:lines) say(peer,l); give_prize(peer,s,true); }
    auto& bits=s.progress.stats[stat_bits];
    bits|=1u<<(n-1);
    if((bits&0x7f)==0x7f) {
        if(s.inventory.add(challenge_item,1)) {
            side::send_inventory(peer,s); bits&=~0x7fu;
            say(peer,"`4You have completed The Trial Of The Wolf!`` You get a `9Challenge of Fenrir``.");
        } else say(peer,"`4You have completed The Trial Of The Wolf!`` But you don't have any backpack space, so you'll need to complete any Wolfworld one more time to get your reward.");
    }
    side::world_effect(totem_effect,side::centre(tile));
    crafting::score(peer,s,4,int(left));
    finish_trial(peer,s,trial_mod,whistle);
    playmod_manager::apply(peer,s,playmod_manager::add(s,totem,done_mod,10,side::now_ms()));
    side::positioned(s,"audio/snd037.wav");
    life_goals::earn(peer,s,18,1);                                    // EarnQuestProgress(0x12, 1)
    gain_xp(peer,s,50);
    return true;
}
inline bool clear_line(const Session& s,size_t tile) {
    const auto a=side::centre(s), b=side::centre(tile);
    for(int i=1;i<16;++i) {
        const auto x=int((a.x+(b.x-a.x)*i/16)/32), y=int((a.y+(b.y-a.y)*i/16)/32);
        if(x<0 || y<0 || x>99 || y>59) return false;
        const auto id=room().game.foreground[size_t(y*100+x)];
        if(size_t(y*100+x)!=tile && id<worlds.base.item_collision.size() && worlds.base.item_collision[id]==1) return false;
    }
    return true;
}
inline bool touch_treasure(ENetPeer* peer,Session& s,size_t tile) {
    if(!playmod_manager::has(s,fenrir_mod)) return true;
    if(!clear_line(s,tile)) { side::bubble(peer,s.id,"You can't reach that item!"); return true; }
    auto& g=room().game;
    unsigned index=0;
    for(size_t i=0;i<tile;++i) index+=g.foreground[i]==treasure;
    auto& bits=s.progress.stats[stat_bits];
    if(index>3 || bits&(1u<<(10+index))) return true;
    unsigned found=0; for(unsigned i=0;i<4;++i) found+=(bits>>(10+i))&1;
    struct Reward { uint16_t item; unsigned count; };
    const Reward rewards[]={{whistle,5},{112,5000},{steel_wolf,1},{monocle,1}};
    const auto reward=rewards[found];
    const std::string what=found==1?"5000 gems":std::to_string(reward.count)+" "+side::item_name(reward.item);
    if(found==1) side::add_gems(peer,s,5000);
    else if(!s.inventory.add(reward.item,reward.count)) { side::bubble(peer,s.id,"You don't have room for "+what+"!"); return true; }
    else side::send_inventory(peer,s);
    bits|=1u<<(10+index);
    const auto text="`9Fenrir graces you with "+what+"!``";
    say(peer,text); side::bubble(peer,s.id,text);
    side::world_packet(side::throw_from_position(s.id,side::centre(tile),reward.item));
    side::positioned(s,"audio/snd037.wav");
    auto& t=g.fixture_tiles[tile];                                    // opened for this player only
    t.flags|=0x40; send_bytes(peer,g.lock_update(tile)); t.flags&=uint16_t(~0x40);
    if(!t.flags && !t.parent && t.extra.empty()) g.fixture_tiles.erase(tile);
    log("[R] "+printable(s.name)+" Valhowla prize "+std::to_string(found+1));
    if(found<3) return true;
    carnival::countdown({peer,&s},1);
    side::world_effect(totem_effect,side::centre(tile));
    finish_trial(peer,s,fenrir_mod,challenge_item);
    playmod_manager::apply(peer,s,playmod_manager::add(s,totem,done_mod,10,side::now_ms()));
    say(peer,"`2You have completed the Challenge of Fenrir!!``");
    gain_xp(peer,s,1000);
    quests::epic(peer,s,18);
    return true;
}
inline bool use_door(ENetPeer* peer,Session& s,unsigned index) {
    const auto item=room().game.foreground[index];
    if(item==totem) return touch_totem(peer,s,index);
    return item==treasure && touch_treasure(peer,s,index);
}
// GameClient::Update: the trial over, back to the world menu.
inline void tick(uint64_t) {
    for(const auto& o:side::online()) {
        const auto t=trials.find(o.s->id);
        if(t==trials.end()) continue;
        side::in_room(o.world,[&] {
            if(t->second.wolf && !playmod_manager::has(*o.s,trial_mod)) finish_trial(o.peer,*o.s,trial_mod,whistle);
            if(t->second.fenrir && !playmod_manager::has(*o.s,fenrir_mod)) finish_trial(o.peer,*o.s,fenrir_mod,challenge_item);
        });
        if(!event_world(o.world) || immune(*o.s) || playmod_manager::has(*o.s,done_mod)
            || playmod_manager::has(*o.s,is_wolfworld(o.world)?trial_mod:fenrir_mod)) continue;
        side::in_room(o.world,[&] { transfer(o.peer,*o.s,"EXIT",""); });
    }
}

inline void self_test() {
    using side::expect;
    for(int n=1;n<8;++n) {
        gameplay::World w=worlds.base; build_parkour(w,n);
        expect(std::count(w.foreground.begin(),w.foreground.end(),totem)==1 && std::count(w.foreground.begin(),w.foreground.end(),6)==1,"wolfworld parkour");
    }
    { gameplay::World w=worlds.base; build_valhowla(w); expect(std::count(w.foreground.begin(),w.foreground.end(),treasure)==4,"valhowla treasures"); }
    const bool kept=holidays::active_flag[holidays::wolf]; const auto legacy=holidays::legacy;
    holidays::active_flag[holidays::wolf]=true; holidays::legacy=0;
    {
        side::TestWorld t("WOLFWORLD_3",{{whistle,8},{challenge_item,8}});
        Session s; auto* p=t.add(s,601,"Akela",50,20);
        std::string name="WOLFWORLD";
        expect(!join(p,s,name) && t.sent("That world is beyond you at this time."),"wolfworld gate");
        s.inventory.add(whistle,2);
        playmod_manager::add(s,whistle,trial_mod,600,side::now_ms());
        on_enter(p,s); expect(t.sent("OnCountdownStart"),"trial countdown");
        expect(handle_text(p,s,"",{{"action","drop"},{"itemID","2992"}}) && t.sent("while wolfed out"),"whistle drop guard");
        s.progress.stats[stat_bits]=0x7b;
        const size_t at=20*100+50; room().game.foreground[at]=totem;
        expect(use_door(p,s,unsigned(at)) && s.inventory.quantity(challenge_item)==1 && !(s.progress.stats[stat_bits]&0x7f),"seventh trial pays");
        expect(!playmod_manager::has(s,trial_mod) && playmod_manager::has(s,done_mod) && t.sent("OnCountdownEnd") && t.sent("by the Wolf Spirit"),"totem ends the trial");
        expect(!use_door(p,s,unsigned(at)),"totem pays once");
        trials.clear();
    }
    {
        side::TestWorld t("VALHOWLA_9");
        Session s; auto* p=t.add(s,602,"Geri",50,20);
        s.inventory.add(challenge_item,1); playmod_manager::add(s,challenge_item,fenrir_mod,180,side::now_ms());
        on_enter(p,s);
        const auto gems=s.mock_gems;
        for(unsigned i=0;i<4;++i) room().game.foreground[20*100+49+i]=treasure;
        for(unsigned i=0;i<4;++i) { use_door(p,s,20*100+49+i); use_door(p,s,20*100+49+i); }
        expect(s.inventory.quantity(whistle)==5 && s.mock_gems>=gems+5000 && s.inventory.quantity(steel_wolf)==1 && s.inventory.quantity(monocle)==1,"four treasures");
        expect(!playmod_manager::has(s,fenrir_mod) && !s.inventory.quantity(challenge_item) && t.sent("completed the Challenge of Fenrir"),"challenge complete");
        trials.clear();
    }
    holidays::active_flag[holidays::wolf]=kept; holidays::legacy=legacy;
}
} // namespace wolfworld
