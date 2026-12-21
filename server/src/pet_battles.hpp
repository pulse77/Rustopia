// SPDX-License-Identifier: MIT
#pragma once
// Pet battles: PetBattle, PetBattlePlayer, BattleStatus, BattlePetDef and
// BattlePetDefList (references/server-binaries/..., Linux server build).
// Hook contract (called from side_more.hpp): return true from a bool hook
// when the action was consumed.
//
// The engine (pet_battle_engine.hpp) runs on the server. The battle state, its
// events and the players' actions travel as game packet 0x21, which the 5.63
// client reads and writes with the reference layout.
// Battle pets live in memory per player (the reference keeps them in
// achievement extra stats 0x7b..0x80, which this server does not store), and
// are only given by the mod command /randompets until Battle Pet Cage
// splicing exists.
#include "pet_battle_engine.hpp"
#include "../data/store.hpp"
#include "daily_bonus.hpp"

namespace pet_battles {
constexpr uint16_t cage_id=3548, leash_id=3552, trainer_id=3554, medal_id=3672, whistle_id=3676;
constexpr uint8_t trainer_action=78;  // item action 0x4e

struct Trainer { std::string label; std::array<int,6> ids{}; };
// GetPetTrainerItems @008d06c0: g_petTrainerItems, 9 rows {item, cost in
// medals (currency 3672), description}.
struct ShopItem { uint16_t item; int cost; const char* description; };
inline const ShopItem shop[]={
    {3674,1,"This whale isn't much of a pet, since it's a solid block of concrete. But it's pretty cute."},
    {3626,5,"I'll give you my hat for 5 medals!"},
    {3670,10,"This brand-new technology will re-arrange a fully spliced Battle Pet's DNA, changing the order of its abilities. Why? So you can make it look different! Or change the element. Wrench a Battle Pet Cage with your pet inside it to use this. Only works once."},
    {3690,15,"This is a handy little blueprint for forging Iron Buckles out of Deep Iron. If you're into forging, you might want this information!"},
    {3668,20,"This cutting-edge scientific technique allows you to splice unrelated DNA strands together. You'll need one in order to splice pets of different elements together in your Battle Pet Cage. This is consumed when used."},
    {3678,50,"You'll be beside yourself with this hat on! Or at least your brain will be. Summons a floating brain that shoots laser beams with enhanced range."},
    {4998,75,"Life moves fast. Move slow on your own riding turtle."},
    {3680,100,"This lantern contains the very essence of living flame. Summons a living flame pet with enhanced range."},
    {3800,100,"This mighty horn makes you look so much like a rhinoceros that a baby rhino will follow you around!"},
};
constexpr int shop_count=int(sizeof(shop)/sizeof(shop[0]));

struct State {
    std::map<std::string,bool> back_leads;                 // GameClient +0x7f8: pet B leads
    std::map<uint32_t,bool> leashed;                       // leash worn at the last tick (connection id)
    uint32_t next_id=0;                                    // gNextPetBattleID
    std::map<uint32_t,uint32_t> requests;                  // GameClient +0x800: requested net id
    std::map<std::string,std::map<size_t,Trainer>> trainers;
    std::vector<Battle> battles;
};
inline State& state() { static State st; return st; }

// ------------------------------------------------------------ pure helpers
// BattlePetDefList::SetupPetTrainer @00846820: label from two GetRandomPart
// calls, then three distinct weighted pets for each of the trainer's pets.
template<class R> inline Trainer setup_trainer(R&& random) {
    Trainer t;
    t.label=std::string(name_parts[random(50)])+name_parts[random(50)];
    for(size_t p=0;p<2;++p) {
        const int a=choose_random(-1,-1,-1,random), b=choose_random(-1,a,-1,random), c=choose_random(-1,a,b,random);
        t.ids[p*3]=a; t.ids[p*3+1]=b; t.ids[p*3+2]=c;
    }
    return t;
}
inline bool full_set(const std::array<int,6>& ids) { for(int id:ids) if(!id) return false; return true; }
inline bool pet_complete(const std::array<int,6>& ids,size_t p) { return ids[p*3] && ids[p*3+1] && ids[p*3+2]; }
inline std::string trainer_name(const Trainer& t) { return "`1#"+t.label+"``"; }   // PetBattle::Init

// PetBattleWrenchDialog @0067fc20 (dialog petwrench).
inline std::string wrench_dialog(const std::string& name,uint32_t net_id,const std::array<int,6>& ids,bool self,
                                 bool both_ready,bool challenged) {
    std::string out="set_default_color|`o\nadd_label_with_icon|big|`w"+name+"'s Battle Leash``|left|"+std::to_string(leash_id)+
        "|\nadd_spacer|small|\nembed_data|netID|"+std::to_string(net_id)+"\n";
    for(size_t p=0;p<2;++p) {
        if(!pet_complete(ids,p)) continue;
        const auto* first=find(ids[p*3]);
        out+="add_textbox|"+element_color(first?first->element:-1)+full_name(ids[p*3],ids[p*3+1],ids[p*3+2])+"``'s abilities:|left|\n";
        for(size_t i=0;i<3;++i) out+="add_smalltext|"+describe_power(ids[p*3+i])+"|left|\n";
        out+="add_spacer|small|\n";
    }
    if(!full_set(ids)) out+=self?"add_textbox|You don't have a full set of Battle Pets! Splice some together and get to battling!|left|\n"
                                :"add_textbox|"+name+" doesn't have a full set of Battle Pets!|left|\n";
    if(self || !both_ready) return out+"end_dialog|petwrench|Okay||\n";
    if(challenged) return out+"add_textbox|They have challenged you to a Pet Battle. Do you accept?|left|\nend_dialog|petwrench|I'm Scared|Let's Fight!!|\n";
    return out+"end_dialog|petwrench|Nevermind|Request Pet Battle|\n";
}
inline std::string trainer_header(const Trainer& t,int x,int y) {
    return "set_default_color|`o\nadd_label_with_icon|big|`w"+t.label+" the Pet Trainer``|left|"+std::to_string(trainer_id)+
        "|\nadd_spacer|small|\nembed_data|tilex|"+std::to_string(x)+"\nembed_data|tiley|"+std::to_string(y)+"\n";
}
inline const char* step_aside="add_textbox|Step aside, I'm in the middle of a battle!|left|\n";
// ClientDialog::OnPunchPetTrainer @00675dd0 (dialog pettrainer).
inline std::string punch_dialog(const Trainer& t,int x,int y,bool smod,bool busy,bool leash,bool full,unsigned medals,
                                const std::function<std::string(uint16_t)>& name) {
    std::string out=trainer_header(t,x,y);
    if(smod) {
        out+="add_textbox|`4SMOD ONLY:`` This guy has the following pets:|left|\n";
        for(size_t p=0;p<2;++p)
            out+="add_textbox|"+name(uint16_t(t.ids[p*3]))+"+"+name(uint16_t(t.ids[p*3+1]))+"+"+name(uint16_t(t.ids[p*3+2]))+"|left|\n";
        static const char* labels[]={"A1","A2","A3","B1","B2","B3"};
        for(size_t i=0;i<6;++i) out+="add_text_input|mons"+std::to_string(i)+"|Change "+labels[i]+"|"+std::to_string(t.ids[i])+"|5|\n";
        out+="add_button|update|`8Update monsters``|noflags|0|0|\n";
    }
    const std::string medal_button=medals?"add_button|medals|I just wanna trade in medals|noflags|0|0|\n":"";
    const std::string instruct="add_button|instruct|How do Pet Battles work?|noflags|0|0|\n";
    if(busy) return out+step_aside+"end_dialog|pettrainer|Whatever||\n";
    if(!leash) return out+"add_textbox|You think you're tough!? Come back here with a Battle Leash and my pets will eat your pets alive!|left|\n"
                        +medal_button+instruct+"end_dialog|pettrainer|Whatever||\n";
    if(!full) return out+"add_textbox|You think you're tough!? Come back here with two Battle Pets and my pets will eat your pets alive!|left|\n"
                        +medal_button+instruct+"end_dialog|pettrainer|Whatever||\n";
    return out+"add_textbox|Why you punching me?! I challenge you to a Pet Battle! Beat my amazing pets and I'll give you my most prized possession: my Pet Trainer Medal!|left|\n"
        +medal_button+instruct+"end_dialog|pettrainer|No, Thanks|Bring it on!|\n";
}
// ClientDialog::OnRequestTrainerInstructions @006773d0 (dialog petinstruct).
inline std::string instructions(const Trainer& t,int x,int y,int page,bool busy) {
    std::string out=trainer_header(t,x,y)+"embed_data|page|"+std::to_string(page)+"\n";
    if(busy) return out+step_aside+"end_dialog|petinstruct|Whatever||\n";
    if(page==0) return out+
        "add_smalltext|Pet Battling is a tricky hobby to get into. You need to be dedicated! To get started you'll need a `#Battle Pet Cage``, a `#Battle Leash``, 40 `#World Locks``, and at least 6 pets that can become Battle Pets (use `2Info`` on a pet item to see if it can).|left|\n"
        "add_smalltext|Put a pet into your `#Battle Pet Cage``. Then you need to splice it with 2 other pets, which costs 10 `#World Locks`` each. Without special items, you can only combine pets of the same element. Use your Wrench on the Cage to do these things.|left|\n"
        "add_smalltext|Now you have a fully-spliced `9Battle Pet``! All Battle Pets have to have 3 kinds of DNA in them to be usable in battle. Put your new Battle Pet in your `#Battle Leash``. Now your `#Battle Pet Cage`` is empty so you can use it to splice together a second Battle Pet. Put that one in your `#Battle Leash`` too.|left|\n"
        "add_smalltext|Now you have a fully loaded `#Battle Leash`` and you're ready to take on anybody! Equip it and either Wrench a fellow player who has one, or punch a `9Pet Trainer`` like me. Either way, you're in for a fight.|left|\n"
        "end_dialog|petinstruct|Thank you!|More Info|\n";
    return out+
        "add_smalltext|Fighting is simple: your action bar contains your current pet's 3 powers, and a `#Swap Out`` button. Tap on a power to use it, or tap on `#Swap Out`` to switch to your other pet.|left|\n"
        "add_smalltext|Every action you do has a cooldown which means you can't use it again until it lights up. Also, no matter which action you do, all the buttons go on a short cooldown every time so you can't just spam all your attacks.|left|\n"
        "add_smalltext|You'll have to remember how your powers work. Outside of battle, you can Wrench yourself to check your current pets' powers (when you have a `#Battle Leash`` equipped), or you can see them on a pet that's in a `#Battle Pet Cage``.|left|\n"
        "add_smalltext|The goal is simple: keep your pets alive longer than your opponent's! Be smart about when you swap your pets out and combine your skills in smart ways. Just be smart, basically.|left|\n"
        "add_smalltext|If you respawn or disconnect, you'll forfeit the match. Watch out for battling in somebody else's world, where they could use /kick to ruin your match. People are horrible.|left|\n"
        "add_image_button||interface/large/super_elements.rttex|center|||\n"
        "add_smalltext|The elements matter - if your ability's element beats your opponent's element according to the chart above (such as `4Fire`` beats `2Earth``), it will do 25% more damage. If their element beats your ability's (like using a `1Water`` ability against an `9Air`` enemy), it will do 25% less damage.|left|\n"
        "add_smalltext|Many abilities will place an `#Effect`` on you or your opponent, like setting them on fire, or putting a shield on yourself to block attacks. Effects last for a set time. If you are under an Effect you don't like (perhaps you don't like being on fire?), you can usually `#Swap Out``, which removes all Effects (good and bad!). There are also some abilites that can remove Effects. Of course there are also Effects that make you unable to `#Swap Out``...|left|\n"
        "add_spacer|small|\n"
        "add_smalltext|You're going to be confused at first. There are 70+ different abilities out there, but you'll start to learn what they are and what is best used to counter each one. It doesn't cost anything to battle (well, once you have the Battle Pets!), so why not give it a try and see what you learn? Maybe you'll create a whole zoo of pets for every occasion!|left|\n"
        "end_dialog|petinstruct|Thank you!||\n";
}
inline std::string medals_text(int n) { return std::to_string(n)+" Medal"+(n!=1?"s":""); }
// ClientDialog::OnRequestTrainerMedalsDialog @0067aa10.
inline std::string medals_dialog(const Trainer& t,int x,int y,unsigned medals,bool busy,const std::function<std::string(uint16_t)>& name) {
    std::string out=trainer_header(t,x,y);
    if(busy) return out+step_aside+"end_dialog|pettrainer|Whatever||\n";
    out+="add_textbox|Oh, so you're a pro yourself! I have some things I'd be happy to trade for more medals. You have "+std::to_string(medals)+" Medals.|left|\n";
    for(int i=0;i<shop_count;++i)
        out+="add_button|buy"+std::to_string(i)+"|Buy "+name(shop[i].item)+" for "+medals_text(shop[i].cost)+"|noflags|0|0|\n";
    return out+"end_dialog|pettrainer|Nevermind||\n";
}
// HandlePetTrainerDialog @0067b980, "buy<n>" confirmation.
inline std::string buy_dialog(int x,int y,int index,unsigned medals,bool room,const std::function<std::string(uint16_t)>& name) {
    const auto& it=shop[index];
    std::string out="set_default_color|`o\nadd_label_with_icon|big|`9Buy "+name(it.item)+"?``|left|"+std::to_string(it.item)+
        "|\nembed_data|tilex|"+std::to_string(x)+"\nembed_data|tiley|"+std::to_string(y)+"\nembed_data|item|"+std::to_string(index)+"\n"
        "add_textbox|"+it.description+"|left|\nadd_spacer|small|\nadd_smalltext|You have "+medals_text(int(medals))+".|left|\n";
    if(int(medals)<it.cost) out+="add_textbox|You can't afford this!|left|\n";
    else if(!room) out+="add_textbox|You don't have enough inventory space!|left|\n";
    if(int(medals)>=it.cost && room) out+="add_button|purchase|`9Purchase for "+medals_text(it.cost)+"``|noflags|0|0|\nadd_button|medals|No thanks|noflags|0|0|\n";
    else out+="add_button|medals|See other items|noflags|0|0|\n";
    return out+"end_dialog|pettrainer|||\n";
}
// PetBattle::Init @00895c90 placement checks on centre positions.
inline std::string placement_error(float x0,float y0,float x1,float y1) {
    const float dx=std::fabs(x0-x1), dy=std::fabs(y0-y1);
    if(dx>160) return "`4You're too far apart to battle!``";
    if(dx<64) return "`4You're too close to battle!``";
    if(dy>48) return "`4Battle on level ground!``";
    return "";
}

// ------------------------------------------------------------ server glue
inline bool has_leash(const Session& s) { return std::find(std::begin(s.clothing),std::end(s.clothing),leash_id)!=std::end(s.clothing); }
inline std::array<int,6> pets_of(const Session& s) {
    std::array<int,6> ids{}; // AchievementManager extra stats 0x7b-0x80: two pets of three strands
    for(size_t i=0;i<6;++i) if(const auto f=s.progress.stats.find(uint8_t(0x7b+i)); f!=s.progress.stats.end()) ids[i]=f->second;
    return ids;
}
inline void set_pets(Session& s,const std::array<int,6>& ids) {
    for(size_t i=0;i<6;++i) if(ids[i]) s.progress.stats[uint8_t(0x7b+i)]=ids[i]; else s.progress.stats.erase(uint8_t(0x7b+i));
}
inline Battle* battle_of(uint32_t id) {
    for(auto& b:state().battles) if(b.active) for(const auto& sd:b.side) if(sd.client==id) return &b;
    return nullptr;
}
inline Battle* battle_at(const std::string& world,size_t tile) {
    for(auto& b:state().battles) if(b.active && b.world==world) for(const auto& sd:b.side) if(!sd.client && sd.trainer_tile==int(tile)) return &b;
    return nullptr;
}
// Players of the selected room by session id.
inline std::pair<ENetPeer*,Session*> player(uint32_t id) {
    for(auto& [peer,s]:room().players) if(s->id==id && peer->state==ENET_PEER_STATE_CONNECTED) return {peer,s};
    return {nullptr,nullptr};
}
inline Trainer& trainer_at(const std::string& world,size_t tile) {
    auto& map=state().trainers[world];
    auto f=map.find(tile);
    if(f==map.end()) f=map.emplace(tile,setup_trainer([](int n){ return side::random(n); })).first; // set up on first use (inferred: the reference does it in TileExtra::Init)
    return f->second;
}
// SendPetBattlePacket(0, 0, net id, -1, pet, 0, 0): the pet shown on the leash.
// The second pet leads only when its first strand exists (extra stat 0x7e).
inline int lead_pet(const Session& s) {
    const auto ids=pets_of(s);
    bool& back=state().back_leads[side::key_of(s)];
    if(back && !ids[3]) back=false;
    return ids[back?3:0];
}
inline void show_pet(const Session& s) { side::world_packet(packet(0,{ev_avatar,int(s.id),-1,lead_pet(s),0,0.f})); }
inline void freeze(uint32_t id,bool on) { broadcast_target(id,{wire::Variant::str("OnSetFreezeState"),wire::Variant::sint(on?1:0)}); }

// GameWorld::StartPetBattle @005a0cd0 + PetBattle::Init @00895c90. b==nullptr
// means the Pet Trainer tile at tile.
inline bool start(ENetPeer* pa,Session& a,ENetPeer* pb,Session* b,size_t tile) {
    const auto world=travel::world();
    auto bubble_all=[&](const std::string& text) { side::bubble(pa,a.id,text); if(pb && b) side::bubble(pb,b->id,text); };
    const float ax=a.x+10, ay=a.y+15;
    const float bx=b?b->x+10:float(tile%100*32+16), by=b?b->y+15:float(tile/100*32+16);
    if(const auto err=placement_error(ax,ay,bx,by);!err.empty()) { bubble_all(err); return false; }
    std::array<int,6> ida=pets_of(a), idb;
    Trainer* t=nullptr;
    if(b) idb=pets_of(*b); else { t=&trainer_at(world,tile); idb=t->ids; }
    if(!full_set(ida) || !full_set(idb)) { bubble_all("You both need full sets of Battle Pets to battle!"); return false; }
    for(int id:ida) if(disabled(id)) { bubble_all("You can't use one of your pets in Pet Battles. It will be enabled again in an upcoming update."); return false; }
    for(int id:idb) if(disabled(id)) { bubble_all("You can't use one of your pets in Pet Battles. It will be enabled again in an upcoming update."); return false; }
    Battle battle;
    battle.world=world;
    battle.random=[](int n){ return side::random(n); };
    const bool a_left=ax<=bx;
    Side& sa=battle.side[a_left?0:1];
    Side& sb=battle.side[a_left?1:0];
    sa.name=a.name; sa.client=a.id;
    if(b) { sb.name=b->name; sb.client=b->id; }
    else { sb.name=trainer_name(*t); sb.client=0; sb.trainer_tile=int(tile); }
    // Init: the pet chosen with the leash (+0x7f8) goes first.
    auto lead=[](const Session& s,std::array<int,6>& v) {
        const auto f=state().back_leads.find(side::key_of(s));
        if(f!=state().back_leads.end() && f->second) std::swap_ranges(v.begin(),v.begin()+3,v.begin()+3);
    };
    lead(a,ida); if(b) lead(*b,idb);
    battle.id=state().next_id++;
    std::array<std::array<int,6>,2> ids;
    ids[a_left?0:1]=ida; ids[a_left?1:0]=idb;
    battle.init(ids,side::now_ms());
    for(const auto& sd:battle.side) if(sd.client) {
        freeze(sd.client,true);
        broadcast_target(sd.client,{wire::Variant::str("OnAction"),wire::Variant::str("/yes")});
    }
    side::world_say("`9*** "+battle.side[0].name+" and "+battle.side[1].name+" started a Pet Battle!``");
    battle.events.clear();                          // the state packet already holds the passives
    side::world_packet(battle.state_packet());      // SendBattleState(NULL)
    log("PETBAT> start "+printable(battle.side[0].name)+" vs "+printable(battle.side[1].name)+" in "+world);
    state().requests.erase(a.id);
    if(b) state().requests.erase(b->id);
    state().battles.push_back(std::move(battle));
    return true;
}

// PetBattle::Win @0088f6f0 (winner -1 = tie). Runs with the battle's room selected.
inline void finish(Battle& b,const Outcome& o) {
    b.active=false;
    side::world_packet(packet(b.id,{ev_cancel,0,0,0,0,0.f}));
    for(const auto& sd:b.side) if(sd.client && player(sd.client).first) freeze(sd.client,false);
    const int w=o.winner, l=w<0?-1:1-w;
    const auto& names=b.side;
    if(w<0) {
        side::world_say("`9*** "+names[0].name+" and "+names[1].name+" tied in a Pet Battle!``");
        for(const auto& sd:names) if(auto [peer,s]=player(sd.client);peer) side::sfx(peer,"audio/loser.wav");
        log("PETBAT> tie "+printable(names[0].name)+" and "+printable(names[1].name));
        return;
    }
    const auto& win=b.side[size_t(w)];
    const auto& lose=b.side[size_t(l)];
    auto [wpeer,ws]=player(win.client);
    auto [lpeer,ls]=player(lose.client);
    if(o.forfeit) {
        side::world_say("`9*** "+lose.name+" forfeited a Pet Battle, so "+win.name+" won!``");
        if(!lose.client && wpeer) side::bubble(wpeer,ws->id,"The trainer had better things to do. This battle is a draw!");
    } else side::world_say("`9*** "+win.name+" defeated "+lose.name+" in a Pet Battle!``");
    log("PETBAT> "+printable(win.name)+" beat "+printable(lose.name)+(o.forfeit?" (forfeit)":""));
    auto& game=room().game;
    if(!o.forfeit && wpeer && !lose.client && lose.trainer_tile>=0 && game.foreground[size_t(lose.trainer_tile)]==trainer_id) {
        const size_t tile=size_t(lose.trainer_tile);
        const auto label=trainer_at(b.world,tile).label;
        if(ws->inventory.add(medal_id,1)) {   // CanFit + ThrowItem; the medal goes straight to the backpack here
            side::world_packet(side::throw_from_position(ws->id,side::centre(tile),medal_id));
            side::bubble(wpeer,ws->id,label+" gave you her `9Pet Trainer Medal`` out of respect to your skills!");
            say(wpeer,"You won 1 `9Pet Trainer Medal``.");
        } else {
            side::bubble(wpeer,ws->id,label+" wanted to give you her `9Pet Trainer Medal``, but you don't have room for it, so she left with it!");
            say(wpeer,"You didn't have room to collect a Medal.");
        }
        std::vector<std::string> lines;
        if(daily_bonus::earn(*ws,8,lines)) {                   // EarnDailyBonus(8)
            for(const auto& line:lines) say(wpeer,line);
            const bool fits=ws->inventory.add(medal_id,1);
            if(fits) side::world_packet(side::throw_from_position(ws->id,side::centre(tile),medal_id));
            say(wpeer,fits?"`8Bonus:`` `9Pet Trainer Medal``.":"`8Bonus:`` `4You didn't have room! It's gone!``");
        }
        side::send_inventory(wpeer,*ws);
        crafting::score(wpeer,*ws,12,1);                       // AutoHoliday_ScoreChallenge: Battler's Beatdown
        life_goals::earn(wpeer,*ws,17,1);                      // PetBattle::Win: EarnQuestProgress(0x11, 1)
        game.foreground[tile]=0; game.fixture_tiles.erase(tile); game.timed_tiles.erase(tile);
        side::world_packet(game.lock_update(tile));
        side::smoke_poof(float(tile%100*32+16),float(tile/100*32+16));
        state().trainers[b.world].erase(tile);
        room().dirty=true;
        if(playmod_manager::has(*ws,184)) { side::add_gems(wpeer,*ws,50); side::world_packet(side::throw_from_position(ws->id,side::centre(tile),112)); say(wpeer,"You also got 50 Gems!"); } // Food: Pet Gems
    }
    if(wpeer) side::sfx(wpeer,"audio/success.wav");
    if(lpeer) side::sfx(lpeer,"audio/loser.wav");
    if(ws && ls) tournament::pet_battle_finished(b.world,*ws,*ls,o.forfeit); // AH_Tournament::PetBattleComplete
}
// PetBattle::ForceForfeit @00891840 (OnPlayerLeftPetBattles @0058b8e0).
inline void forfeit(const Session& s) {
    auto* b=battle_of(s.id);
    if(!b) return;
    const int loser=b->side[0].client==s.id?0:1;
    side::in_room(b->world,[&] { finish(*b,{true,1-loser,true}); });
}
inline void flush(Battle& b) {
    for(const auto& e:b.events) side::world_packet(packet(b.id,e));
    b.events.clear();
    for(const auto& line:b.lines) for(const auto& sd:b.side) if(auto [peer,s]=player(sd.client);peer) say(peer,line);
    for(const auto& [i,line]:b.secret_lines) if(auto [peer,s]=player(b.side[size_t(i)].client);peer) say(peer,line);
    b.lines.clear(); b.secret_lines.clear();
}

// PetBattleRequest @0088be80.
inline void request(ENetPeer* peer,Session& me,ENetPeer* their_peer,Session& them) {
    if(!has_leash(me) || !has_leash(them)) { side::bubble(peer,me.id,"You must both be using Battle Leashes to battle!"); return; }
    auto& req=state().requests;
    if(req.count(me.id) && req[me.id]==them.id) { side::bubble(peer,me.id,"You've already requested a battle with them."); return; }
    if(!full_set(pets_of(me)) || !full_set(pets_of(them))) { side::bubble(peer,me.id,"You both need full sets of Battle Pets to battle!"); return; }
    if(battle_of(me.id) || battle_of(them.id)) { side::bubble(peer,me.id,"Wait until the current battle is over!"); return; }
    if(req.count(them.id) && req[them.id]==me.id) { start(their_peer,them,peer,&me,0); return; }
    say(their_peer,"`#BATTLE ALERT:`` `w"+me.name+"`` wants to battle your pets! To start, use the `wWrench`` on that person's wrench icon, or type `w/pb "+me.name);
    side::sfx(their_peer,"audio/quack.wav");
    req[me.id]=them.id;
    side::bubble(peer,me.id,"Requesting Pet Battle with "+them.name+"...");
}
inline void show_wrench(ENetPeer* peer,Session& me,Session& other) {
    const bool self=&me==&other;
    const auto ids=pets_of(other);
    const bool ready=has_leash(me) && has_leash(other) && full_set(ids) && full_set(pets_of(me));
    const bool challenged=state().requests.count(other.id) && state().requests[other.id]==me.id;
    social::dialog(peer,wrench_dialog(other.name,other.id,ids,self,ready,challenged));
}

inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(x<0 || x>=100 || y<0 || y>=60 || !within_reach(s,x,y)) return false;   // out of reach: the ordinary edit path refuses it
    const auto tile=size_t(y*100+x);
    auto& game=room().game;
    const auto world=travel::world();
    // GameWorld::OnUseConsumableItem @005bf910, Pet Trainer Whistle (3676).
    if(item==whistle_id && s.inventory.quantity(whistle_id)) {
        if(game.foreground[tile]) { side::bubble(peer,s.id,"That space is occupied!"); return true; }
        if(!game.can_edit(tile,int32_t(s.user_id())) && !moderation::is_mod(s)) { side::bubble(peer,s.id,"Start a brawl on your own turf, bucko!"); return true; }
        game.foreground[tile]=trainer_id;
        auto& fx=game.fixture_tiles[tile];
        if(side::random(2)==0) fx.flags|=0x20; else fx.flags&=uint16_t(~0x20u);
        if(!fx.flags && !fx.parent && fx.extra.empty()) game.fixture_tiles.erase(tile);
        game.timed_tiles[tile]=side::now_ms();                 // OnHourlyMaint removes it after 24 h
        state().trainers[world][tile]=setup_trainer([](int n){ return side::random(n); });
        side::world_packet(game.lock_update(tile));
        side::world_sfx("audio/race_start.wav");
        s.inventory.remove(whistle_id,1);
        side::send_inventory(peer,s);
        room().dirty=true;
        return true;
    }
    if(item==18 && game.foreground[tile]==trainer_id) {
        auto& t=trainer_at(world,tile);
        social::dialog(peer,punch_dialog(t,x,y,moderation::is_smod(s),battle_at(world,tile)!=nullptr,has_leash(s),full_set(pets_of(s)),
                                         s.inventory.quantity(medal_id),side::item_name));
        return true;
    }
    return false;
}
inline int number(const std::map<std::string,std::string>& f,const std::string& key,int fallback=-1) {
    const auto v=field(f,key);
    return side::digits(v)?std::stoi(v):fallback;
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    const auto button=field(f,"buttonClicked");
    if(which=="popup" && button=="pets") {
        const int id=number(f,"netID");
        if(id<0 || uint32_t(id)==s.id) { show_wrench(peer,s,s); return true; }
        auto [p,o]=player(uint32_t(id));
        if(!o) { say(peer,"Player left the world."); return true; }
        show_wrench(peer,s,*o);
        return true;
    }
    if(which=="petwrench") {   // HandlePetBattleWrenchDialog @006671c0
        const int id=number(f,"netID");
        if(id<0 || uint32_t(id)==s.id) return true;
        auto [p,o]=player(uint32_t(id));
        if(o) request(peer,s,p,*o);
        return true;
    }
    if(which!="pettrainer" && which!="petinstruct") return false;
    const int x=number(f,"tilex"), y=number(f,"tiley");
    if(x<0 || x>=100 || y<0 || y>=60) return true;
    const auto tile=size_t(y*100+x);
    const auto world=travel::world();
    if(room().game.foreground[tile]!=trainer_id) return true;
    auto& t=trainer_at(world,tile);
    const bool busy=battle_at(world,tile)!=nullptr;
    if(which=="petinstruct") {
        if(number(f,"page",0)==0) social::dialog(peer,instructions(t,x,y,1,busy));
        return true;
    }
    // HandlePetTrainerDialog @0067b980.
    if(button=="update") {
        if(!moderation::is_smod(s)) return true;
        for(size_t i=0;i<6;++i) {
            const int id=number(f,"mons"+std::to_string(i));
            if(id<0) continue;
            if(!find(id)) { side::bubble(peer,s.id,"Invalid monster #"+std::to_string(id)); return true; }
            t.ids[i]=id;
        }
        side::bubble(peer,s.id,"Updated monsters");
        return true;
    }
    if(button=="medals") { social::dialog(peer,medals_dialog(t,x,y,s.inventory.quantity(medal_id),busy,side::item_name)); return true; }
    if(button=="instruct") { social::dialog(peer,instructions(t,x,y,0,busy)); return true; }
    if(button.rfind("buy",0)==0 && side::digits(button.substr(3),2)) {
        const int i=std::stoi(button.substr(3));
        if(i<0 || i>=shop_count) return true;
        const bool room_ok=s.inventory.quantity(shop[i].item)<200 && (s.inventory.quantity(shop[i].item) || s.inventory.items.size()+3<=s.inventory.slots);
        social::dialog(peer,buy_dialog(x,y,i,s.inventory.quantity(medal_id),room_ok,side::item_name));
        return true;
    }
    if(button=="purchase") {
        const int i=number(f,"item");
        if(i<0 || i>=shop_count) return true;
        const auto& it=shop[i];
        const int have=int(s.inventory.quantity(medal_id));
        if(have<it.cost || !s.inventory.add(it.item,1)) return true;
        s.inventory.remove(medal_id,unsigned(it.cost));
        if(it.item==3680) quests::epic(peer,s,17); // HandlePetTrainerDialog: Phlogiston
        say(peer,"You've purchased "+side::item_name(it.item)+" for `$"+std::to_string(it.cost)+" Pet Trainer Medals.\nYou have `$"+
                 std::to_string(have-it.cost)+" Pet Trainer Medals left.");
        log("PETBUY>"+printable(s.name)+" bought "+side::item_name(it.item)+" for "+std::to_string(it.cost)+" medals");
        side::sfx(peer,"audio/cash_register.wav");
        side::send_inventory(peer,s);
        return true;
    }
    if(!button.empty()) return true;
    // "Bring it on!"
    if(!has_leash(s) || !full_set(pets_of(s))) return true;
    if(busy) { side::bubble(peer,s.id,trainer_name(t)+" is already battling someone!"); return true; }
    if(battle_of(s.id)) { side::bubble(peer,s.id,"Wait until the current battle is over!"); return true; }
    start(peer,s,nullptr,nullptr,tile);
    return true;
}
// GameWorld::ReceivePetBattlePacket @0058b790: event 10 stores the action bar
// slot (1..3 a power, 4 Swap Out). The reference trusts the packet's net id;
// here it must be the sender's own (server guard).
inline void input(Session& s,uint8_t event,uint32_t battle,uint32_t net_id,uint32_t action) {
    if(event!=ev_input || net_id!=s.id || action<1 || action>4) return;
    for(auto& b:state().battles) {
        if(!b.active || b.id!=battle || b.world!=travel::world()) continue;
        for(auto& sd:b.side) if(sd.client==s.id) sd.action=int(action);
    }
}
// BattlePetDefList::GetPetBattleSecret @00847ac0. pick draws a rarity-weighted
// def, roll is RandomRange(0,100).
inline std::string secret_text(const Def& d,const std::string& item,int roll) {
    const auto ability="The Pet Battle ability "+element_color(d.element)+d.power;
    if(roll<30) return item+" can be trained as a"+(d.element==0 || d.element==2?"n ":" ")+element_name(d.element)+" Battle Pet.";
    if(roll<60) return "The "+item+" has the ability "+element_color(d.element)+d.power+"``.";
    if(roll<75) {
        if(d.amount<1 || d.type==special) return ability+"`` doesn't do direct damage.";
        return ability+"`` inflicts "+std::to_string(d.amount)+" "+element_name(d.element)+" damage.";
    }
    if(roll<90) return ability+"`` has this effect: "+d.description;
    return ability+"`` can only be used once every "+std::to_string(d.cooldown)+" seconds.";
}
inline const bool secret_hook=[] {
    secrets::pet_battle_secret=[] {
        const int id=choose_random(-1,-1,-1,[](int n){ return side::random(n); });
        return secret_text(*find(id),side::item_name(uint16_t(id)),side::random(100));
    };
    return true;
}();
inline bool command(ENetPeer* peer,Session& s,const std::string& text) {
    std::istringstream in(text);
    std::string cmd, arg; in>>cmd; std::getline(in,arg);
    cmd=side::lower(cmd);
    while(!arg.empty() && arg.front()==' ') arg.erase(arg.begin());
    if(cmd=="/randompets") {   // GameClient::ProcessMODCommands @0053fa60
        if(!moderation::is_mod(s)) return false;
        auto r=[](int n){ return side::random(n); };
        std::array<int,6> ids{};
        for(size_t p=0;p<2;++p) {
            ids[p*3]=choose_random(-1,-1,-1,r);
            ids[p*3+1]=choose_random(-1,ids[p*3],-1,r);
            ids[p*3+2]=choose_random(-1,ids[p*3],ids[p*3+1],r);
        }
        set_pets(s,ids);
        for(auto& name:s.progress.pet_names) name=std::string(name_parts[r(50)])+name_parts[r(50)];
        say(peer,"Gave you random battle pets: "+full_name(ids[0],ids[1],ids[2])+" and "+full_name(ids[3],ids[4],ids[5]));
        return true;
    }
    if(cmd!="/pb") return false;
    if(!has_leash(s)) { say(peer,"You don't have a Battle Leash equipped!"); return true; }
    if(arg.empty()) { say(peer,"To battle a specific person in this world, do `2/pb <``full or partial name`2>``"); return true; }
    // GameWorld::GetClientByPartialName @0058f800, with the moderator check on.
    const auto needle=side::lower(arg);
    if(needle.size()<3) { say(peer,"You'll need to enter at least the first three characters of the person's name."); return true; }
    std::pair<ENetPeer*,Session*> match{nullptr,nullptr};
    int found=0;
    for(auto& [p,o]:room().players) {
        const auto name=side::lower(o->name);
        if(name==needle) { match={p,o}; found=1; break; }
        if(name.rfind(needle,0)==0) { match={p,o}; ++found; }
    }
    if(found>1) { say(peer,"Error, more than one person's name in this world starts with `w"+needle+"``.  Be more specific."); return true; }
    if(!found) { say(peer,"`4Oops:`` There is nobody currently in this world with a name starting with `w"+needle+"``."); return true; }
    if(moderation::is_mod(*match.second)) { say(peer,"You somehow doubt that would be a good idea."); return true; }
    if(match.second==&s) { say(peer,"You did it, you defeated yourself in a Pet Battle!"); return true; }
    request(peer,s,match.first,*match.second);
    return true;
}
inline bool use_door(ENetPeer*,Session&,unsigned) { return false; }
// OnRequestPlayerPopUpDialog @0062bc70: the Battle Pets row and the trade note.
inline std::string wrench_extra(const Session& me,const Session& other) {
    std::string out;
    if(&me!=&other && has_leash(other)) out+="add_button|pets|`wBattle Pets!``|noflags|0|0|\n";
    if(battle_of(other.id)) out+="add_textbox|You can trade with this player when their Pet Battle is done!|left|\n";
    return out;
}
// Tournament arena battles (AH_Tournament): GetPotentialTournamentBattlers
// takes players with a full pet set who are not battling; the match starts
// through GameWorld::StartPetBattle like a player challenge.
inline const bool tournament_hooks=[] {
    tournament::pet_hooks().ready=[](const Session& s) { return full_set(pets_of(s)) && !battle_of(s.id); };
    tournament::pet_hooks().start=[](ENetPeer* pa,Session& a,ENetPeer* pb,Session& b) { start(pa,a,pb,&b,0); };
    return true;
}();
// GameWorld::AddClient @005a9f00 sends every running battle to the newcomer;
// SetWorldByWorldID @0053b570 shows the newcomer's leashed pet to the world.
inline void on_enter(ENetPeer* peer,Session& s) {
    for(const auto& b:state().battles) if(b.active && b.world==travel::world()) send_bytes(peer,b.state_packet());
    state().leashed[s.id]=has_leash(s);
    if(has_leash(s)) show_pet(s);
}
inline void on_leave(ENetPeer*,Session& s) {
    forfeit(s);
    state().leashed.erase(s.id);
    auto& req=state().requests;
    req.erase(s.id);
    for(auto it=req.begin();it!=req.end();) it=it->second==s.id?req.erase(it):std::next(it);
}
inline void on_death(Session& s) { forfeit(s); }   // respawning forfeits (trainer instructions)
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}
// GameClient::ToggleClothing @005667d0: putting the leash on switches to the
// other pet. Seen here as a change of the worn items between ticks.
inline void leash_changes() {
    for(auto& [peer,s]:room().players) {
        const auto f=state().leashed.find(s->id);
        if(f==state().leashed.end()) continue;
        const bool on=has_leash(*s);
        if(on && !f->second) { bool& back=state().back_leads[side::key_of(*s)]; back=!back; show_pet(*s); }
        f->second=on;
    }
}
inline void tick(uint64_t now) {
    if(!state().leashed.empty()) for(auto& [name,r]:worlds.rooms) side::in_room(name,[] { leash_changes(); });
    auto& list=state().battles;
    for(size_t i=0;i<list.size();++i) {
        auto& b=list[i];
        if(!b.active) continue;
        if(!worlds.rooms.count(b.world)) { b.active=false; continue; }
        side::in_room(b.world,[&] {
            for(auto& sd:b.side) if(!sd.client) sd.trainer_present=room().game.foreground[size_t(sd.trainer_tile)]==trainer_id;
            const auto out=b.update(now);
            flush(b);
            if(out.done) finish(b,out);
        });
    }
    list.erase(std::remove_if(list.begin(),list.end(),[](const Battle& b){ return !b.active; }),list.end());
}

// ------------------------------------------------------------ self-test
inline void self_test() {
    auto check=[](bool ok,const char* what) { if(!ok) throw std::runtime_error(std::string("pet_battles: ")+what); };
    check(tournament_hooks && tournament::pet_hooks().ready && tournament::pet_hooks().start,"tournament arena hooks set");
    // Tables.
    check(def_count==168,"168 battle pet defs");
    std::set<int> ids;
    for(const auto& d:defs) ids.insert(d.item);
    check(ids.size()==def_count,"def ids unique");
    check(std::end(catalog_names)-std::begin(catalog_names)==168+11,"catalog covers pets and shop items");
    check(find(870) && find(870)->cooldown==7 && std::string(find(870)->power)=="Trample","GetPetByItemID");
    check(!find(2) && disabled(2) && !disabled(870),"PetIsDisabled");
    check(std::string(name_parts[0])=="Death" && std::string(name_parts[34])=="Tor" && std::string(name_parts[49])=="Cake","GetRandomPart table");
    check(shop_count==9 && shop[0].item==3674 && shop[8].cost==100,"GetPetTrainerItems");
    // Names and descriptions.
    check(full_name(870,876,878)=="Cheepiggicalf","FullPetName order");
    check(full_name(870,876,1180)=="Cheeyectocalf","FullPetName vowel joint");
    check(full_name(870,876,1)=="???","FullPetName unknown");
    check(describe_power(870)=="`2Trample``: Ram the enemy, forcing them to swap out. Inflicts 10 `2Earth`` damage. Cooldown: 7s","DescribePower attack");
    check(describe_power(876).find(" Can't be blocked.")!=std::string::npos,"DescribePower flag 1");
    check(describe_power(878).find(" Heals 20 life.")!=std::string::npos,"DescribePower heal");
    check(describe_power(1868).find("`5Weather Effect``. ")!=std::string::npos && describe_power(1868).find("Replaces any other active Weather Effect.")!=std::string::npos,"DescribePower weather");
    check(describe_power(2484).find(" Restores 30% life.")!=std::string::npos,"DescribePower revive");
    check(status_name(3)=="Burning" && status_name(0x15)=="Thorns" && status_name(1)=="Force Swap" && status_name(0x40)=="???","status names");
    check(status_positive(2) && status_positive(10) && !status_positive(3) && status_passive(0x28) && status_weather(0x2b),"status sets");
    // ChooseRandomPet honours exclusions and element.
    {
        int calls=0;
        auto r=[&](int n){ return (calls++*7919)%n; };
        for(int i=0;i<20;++i) {
            const int a=choose_random(1,-1,-1,r), b=choose_random(-1,a,-1,r);
            check(find(a)->element==1 && b!=a,"ChooseRandomPet");
        }
        auto t=setup_trainer(r);
        check(full_set(t.ids) && t.ids[0]!=t.ids[1] && t.ids[1]!=t.ids[2] && t.ids[0]!=t.ids[2] && !t.label.empty(),"SetupPetTrainer");
    }
    check(placement_error(0,0,200,0)=="`4You're too far apart to battle!``","too far");
    check(placement_error(0,0,32,0)=="`4You're too close to battle!``","too close");
    check(placement_error(0,0,100,64)=="`4Battle on level ground!``","level ground");
    check(placement_error(0,0,100,0).empty(),"placement ok");
    // Dialogs.
    {
        const std::array<int,6> full{870,876,878,870,876,878}, half{870,876,878,0,0,0};
        const auto self=wrench_dialog("Me",1,full,true,true,false);
        check(self.find("`wMe's Battle Leash``|left|3552|")!=std::string::npos,"wrench label");
        check(self.find("end_dialog|petwrench|Okay||")!=std::string::npos,"wrench self");
        check(wrench_dialog("Bo",2,full,false,true,false).find("end_dialog|petwrench|Nevermind|Request Pet Battle|")!=std::string::npos,"wrench request");
        check(wrench_dialog("Bo",2,full,false,true,true).find("I'm Scared|Let's Fight!!")!=std::string::npos,"wrench accept");
        check(wrench_dialog("Bo",2,half,false,false,false).find("Bo doesn't have a full set of Battle Pets!")!=std::string::npos,"wrench incomplete");
        Trainer t; t.label="DeathGar"; t.ids=full;
        auto nm=[](uint16_t id){ return "#"+std::to_string(id); };
        check(punch_dialog(t,1,2,false,false,true,true,0,nm).find("end_dialog|pettrainer|No, Thanks|Bring it on!|")!=std::string::npos,"punch challenge");
        check(punch_dialog(t,1,2,false,false,false,false,0,nm).find("with a Battle Leash")!=std::string::npos,"punch no leash");
        check(punch_dialog(t,1,2,false,true,true,true,0,nm).find("Step aside")!=std::string::npos,"punch busy");
        check(punch_dialog(t,1,2,true,false,true,true,3,nm).find("add_text_input|mons5|Change B3|878|5|")!=std::string::npos,"punch smod");
        check(medals_dialog(t,1,2,1,false,nm).find("add_button|buy0|Buy #3674 for 1 Medal|")!=std::string::npos,"medal shop");
        check(buy_dialog(1,2,1,2,true,nm).find("You can't afford this!")!=std::string::npos,"buy afford");
        check(buy_dialog(1,2,1,5,true,nm).find("add_button|purchase|`9Purchase for 5 Medals``")!=std::string::npos,"buy ok");
        check(instructions(t,1,2,0,false).find("More Info")!=std::string::npos && instructions(t,1,2,1,false).find("super_elements")!=std::string::npos,"instructions");
    }
    // GetPetBattleSecret.
    check(secret_hook && bool(secrets::pet_battle_secret),"secret hook set");
    check(secret_text(*find(870),"Calf",0)=="Calf can be trained as an `2Earth`` Battle Pet.","secret element");
    check(secret_text(*find(870),"Calf",59)=="The Calf has the ability `2Trample``.","secret ability");
    check(secret_text(*find(870),"Calf",74)=="The Pet Battle ability `2Trample`` inflicts 10 `2Earth`` damage.","secret damage");
    check(secret_text(*find(870),"Calf",89)=="The Pet Battle ability `2Trample`` has this effect: Ram the enemy, forcing them to swap out.","secret effect");
    check(secret_text(*find(870),"Calf",90)=="The Pet Battle ability `2Trample`` can only be used once every 7 seconds.","secret cooldown");
    // Battle engine with a scripted random source.
    auto make=[](std::array<int,6> a,std::array<int,6> b,std::function<int(int)> r) {
        Battle bt; bt.random=std::move(r);
        bt.side[0].name="A"; bt.side[0].client=1; bt.side[1].name="B"; bt.side[1].client=2;
        bt.init({a,b},1000);
        return bt;
    };
    auto zero=[](int){ return 0; };
    auto high=[](int n){ return n>0?n-1:0; };
    {
        auto bt=make({870,876,878,870,876,878},{870,876,878,870,876,878},high);
        check(bt.active_pet(0).life==150 && bt.active_pet(0).max==150,"Init life 150");
        check(bt.active_pet(0).cd[0]==3500 && bt.active_pet(0).cd[1]==2500 && bt.active_pet(0).cd[2]==5000,"Init cooldown clamp(cd*500,2000,12000)");
        check(bt.side[0].pet[0].name==full_name(870,876,878),"Init pet name");
        // Earth (870) vs Earth: no element change, 10 damage.
        bt.active_pet(0).cd[0]=0;
        bt.use_power(0,0);
        // Trample applies Force Swap (status 1) before its damage, so the
        // incoming pet takes the hit (UsePower order).
        check(bt.active_pet(1).life==150-10 && bt.back_pet(1).life==150,"attack damage after force swap");
        check(bt.active_pet(0).cd[0]==7000 && bt.active_pet(0).cd[1]>=2000 && bt.side[0].swap_lock>=2000,"UsePower cooldowns");
        check(!bt.lines.empty() && bt.lines[0].find("A's "+bt.active_pet(0).name+" used `2Trample`` on B's")==0,"UsePower text");
        check(bt.queued.size()==1 && bt.queued[0].find(" leaps into action!``")!=std::string::npos,"swap text queued");
        // Game packet 0x21 events of that turn, in reference order: the swap, the
        // power (target 1, item 870, hit 1, its cooldown), then the damage.
        std::vector<Event> ev;
        for(const auto& e:bt.events) if(e.event!=ev_status) ev.push_back(e);
        check(ev.size()==3 && ev[0].event==ev_swap && ev[0].a==1 && ev[0].c==870 && ev[0].d==1000 && ev[0].f==3000.f,"swap event");
        check(ev[1].event==ev_power && ev[1].a==0 && ev[1].b==1 && ev[1].c==870 && ev[1].d==1 && ev[1].f==7000.f,"power event");
        check(ev[2].event==ev_damage && ev[2].a==1 && ev[2].c==10 && ev[2].d==140 && ev[2].f==0.f,"damage event");
        // Header positions read by the 5.63 client (after the 4-byte message type).
        const auto raw=packet(9,{ev_power,1,2,3,4,5.f});
        float fx; std::memcpy(&fx,raw.data()+4+0x28,4);
        check(raw.size()==60 && raw[4]==0x21 && raw[7]==4 && wire::at32(raw.data()+8)==1 && wire::at32(raw.data()+12)==2
              && wire::at32(raw.data()+24)==4 && fx==5.f && wire::at32(raw.data()+48)==9 && wire::at32(raw.data()+52)==3,"0x21 header");
        // Serialize: 4 + per side 14 bytes and 32+32 per pet and 90 for the
        // statuses, plus the string lengths.
        auto fresh=make({870,876,878,870,876,878},{870,876,878,870,876,878},high);
        fresh.id=77; fresh.side[1].client=0; fresh.side[1].trainer_tile=203; fresh.apply_status(0,3,1,5,3,2);
        const auto st=fresh.state_packet();
        const size_t names=2+4*full_name(870,876,878).size();
        check(st.size()==60+344+names && st[7]==ev_state && st[16]==8 && wire::at32(st.data()+48)==77 && wire::at32(st.data()+56)==344+names,"state packet size");
        wire::Reader rd(st.data()+60,st.size()-60);
        check(rd.u32()==0 && rd.str16()=="A" && rd.u32()==1 && rd.u8()==0xff && rd.u8()==0xff && rd.u32()==0,"state side A");
        for(int p=0;p<2;++p) {
            check(rd.str16()==full_name(870,876,878) && rd.u32()==150 && rd.u32()==150 && rd.u32()==870 && rd.u32()==3500,"state pet");
            for(int k=0;k<4;++k) rd.u32();
        }
        check(rd.u32()==3 && rd.u8()==2 && rd.u32()==3000,"state status slot");
        for(int k=1;k<10;++k) { rd.u32(); rd.u8(); rd.u32(); }
        check(rd.str16()=="B" && rd.u32()==UINT32_MAX && rd.u8()==3 && rd.u8()==2,"state trainer tile");
        // Frozen ends Burning and locks swapping (OnStatusApply).
        fresh.events.clear(); fresh.apply_status(0,0xd,3,0,4,1);
        check(!fresh.has(0,3) && fresh.side[0].swap_lock==4000 && fresh.events.back().b==3 && fresh.events.back().c==-1,"Frozen ends Burning");
        // Dodge and block.
        bt.lines.clear();
        bt.apply_status(1,2,0,0,5,1);
        bt.active_pet(0).cd[0]=0;
        const int before=bt.active_pet(1).life;
        bt.use_power(0,0);
        check(bt.active_pet(1).life==before && bt.lines[0].find("`wDODGED!``")!=std::string::npos,"dodge");
        bt.remove_type(1,2);
        bt.apply_status(1,0xe,0,0,5,1);
        bt.active_pet(0).cd[1]=0;
        bt.use_power(0,1);  // Chirp: can't be blocked
        check(bt.active_pet(1).life==before-7,"no-block flag, Earth resists Air");
        // Heal and Trauma.
        bt.active_pet(0).life=100; bt.events.clear();
        bt.heal(0,20,"");
        check(bt.active_pet(0).life==120,"Heal");
        check(bt.events.size()==1 && bt.events[0].event==ev_heal && bt.events[0].c==20 && bt.events[0].d==120,"heal event");
        bt.apply_status(0,0x30,1,0,4,1);
        bt.heal(0,20,"");
        check(bt.active_pet(0).life==120 && bt.lines.back().rfind("Trauma prevented",0)==0,"Trauma");
    }
    {
        // Action bar input: only the sender's own side of the named battle.
        auto bt=make({870,876,878,870,876,878},{870,876,878,870,876,878},high);
        bt.id=0x7ffffff0; bt.world=travel::world(); bt.side[0].client=0x7fff0001; bt.side[1].client=0x7fff0002;
        const auto kept=state().battles;
        state().battles={bt};
        Session me; me.id=0x7fff0001;
        input(me,ev_input,bt.id,0x7fff0002,2); input(me,ev_input,bt.id+1,me.id,2); input(me,ev_input,bt.id,me.id,5); input(me,ev_power,bt.id,me.id,2);
        const bool refused=!state().battles[0].side[0].action && !state().battles[0].side[1].action;
        input(me,ev_input,bt.id,me.id,4);
        const bool taken=state().battles[0].side[0].action==4 && !state().battles[0].side[1].action;
        state().battles=kept;
        check(refused && taken,"action bar input");
    }
    {
        // Elements: Fire Breath (900, Fire) against an Earth pet: +25%.
        auto bt=make({900,900,900,900,900,900},{870,870,870,870,870,870},high);
        check(bt.adjust(100,1,0,1,false,900)==125,"Fire beats Earth");
        check(bt.adjust(100,0,1,0,false,870)==75,"Earth vs Fire is weaker");
        bt.apply_status(1,0x27,0,25,-1,1);
        check(bt.adjust(100,-1,0,1,false,-1)==75,"Armor");
        bt.weather=0x29; bt.weather_value=25;
        check(bt.adjust(100,1,0,1,false,-1)==125,"Haze boosts Fire");
        // Burning ticks once per second.
        bt.weather=0;
        bt.apply_status(1,3,1,5,3,1);
        const int before=bt.active_pet(1).life;
        bt.player_update(1,1000,false);
        check(bt.active_pet(1).life==before-5 && bt.lines.back().find(" suffers 5 damage")!=std::string::npos,"Burning tick");
    }
    {
        // Boredom and the end of the battle.
        auto bt=make({870,876,878,870,876,878},{870,876,878,870,876,878},high);
        for(auto& sd:bt.side) for(auto& p:sd.pet) p.cd={60000,60000,60000};
        bt.side[0].client=1; bt.side[1].client=2;
        bt.total=124000; bt.background=4900; bt.last=1000;
        bt.update(1200);
        check(bt.active_pet(0).life==150-4 && bt.lines.back().find("boredom")!=std::string::npos,"boredom after 120 s");
        bt.active_pet(1).life=0; bt.back_pet(1).life=0;
        const auto out=bt.update(1400);
        check(out.done && out.winner==0 && !out.forfeit && !bt.active,"Win");
    }
    {
        // Trainer AI uses a ready power; a vanished trainer forfeits.
        auto bt=make({870,876,878,870,876,878},{870,876,878,870,876,878},zero);
        bt.side[1].client=0;
        bt.side[1].ai_timer=0;
        for(auto& c:bt.active_pet(1).cd) c=0;
        bt.player_update(1,100,false);
        check(bt.active_pet(1).cd[0]>0 || bt.active_pet(1).cd[1]>0 || bt.active_pet(1).cd[2]>0,"trainer AI acts");
        bt.side[1].trainer_present=false;
        const auto out=bt.update(5000);
        check(out.done && out.winner==0 && out.forfeit,"trainer left");
    }
    {
        // Passives: Mammoth Heart (1350) raises max life by 30%.
        auto bt=make({1350,870,876,870,876,878},{870,876,878,870,876,878},high);
        check(bt.active_pet(0).max==195 && bt.active_pet(0).life==195,"Extra Life passive");
        check(bt.has(0,0x25),"ApplyPassives");
        // Weather: Toxic Cloud ticks every 5 s.
        bt.weather=0x2b; bt.weather_value=4; bt.weather_element=0; bt.weather_left=60000; bt.weather_tick=0;
        bt.update_weather(5001);
        check(bt.active_pet(1).life<150,"Toxic Gas");
    }
}
} // namespace pet_battles

// Game packet 0x21 from the client (session.hpp hook).
static void side_pet_input(Session& s,uint8_t event,uint32_t battle,uint32_t net_id,uint32_t action) {
    pet_battles::input(s,event,battle,net_id,action);
}
