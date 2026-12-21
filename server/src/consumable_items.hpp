// SPDX-License-Identifier: MIT
#pragma once

// The remaining type-0 and type-6 branches of GameWorld::OnUseConsumableItem
// @005bf910: fireworks, door and lock movers, Block Glue, Megaphone, Party
// Screamer, snacks, gifts, fire and water items, toys and event starters. The
// dispatcher did not decompile, so branch addresses are disassembly addresses.
// consumables.hpp calls use() first. Stand-ins are marked [S], inferences [I].
//
// 5.63 packet evidence (static reads of the 5.63 runtime dump, not a live run):
//  17 particle      140567cde: id at +4, or as a float at +0x24 for proto >= 44
//  19 thrown item   140569590: +3 kind, +4 to, +8 from, +0x14 delay, +0x18, +0x2c, +0x30
//  34 NPC, kind 5   140550390: +2c net id, +1 effect (1 pow, 2 popcorn, 3 puke, else burp), +2 amount
namespace consumable_items {
using V=wire::Variant;
using consumable_effects::bubble;
using consumable_effects::effect_packet;

struct Named { uint16_t id; const char* name; };
inline constexpr Named catalog_names[]={
    {834,"Fireworks"},{1406,"Skyrocket"},{1680,"Super Fireworks"},{4754,"Super Exploding Pineapple"},{836,"Summer Surprise"},
    {1404,"Door Mover"},{3560,"Lock Mover"},{1866,"Block Glue"},{2480,"Megaphone"},{4366,"Party Screamer"},
    {1826,"Autumn Bomb"},{2236,"Holiday Cheer Bomb"},{1066,"Sky Lantern"},{1220,"Sigil Of K'Tesh"},
    {386,"Candy Heart"},{616,"Cuddly Bunny"},{618,"Psychotic Bunny"},{1360,"Winter Gift"},{3240,"Hot Chocolate"},
    {4378,"Party Cake"},{4666,"Lemon"},{4574,"Disgusting Mess"},{4230,"Ramune"},{3740,"Root Beer"},{4232,"Pow Stones"},
    {4256,"Popcorn"},{4756,"Can Of Beans"},{4370,"Party Popper"},{2734,"Pineapple"},{4752,"Super Pineapple"},
    {2966,"Enchanted Spatula"},{3062,"Pocket Lighter"},{3102,"Eldritch Flame"},{3064,"Water Balloon"},
    {3400,"Love Potion #8"},{10,"Rock"},{392,"Heartstone"},{3704,"Paper Airplane"},{4284,"Rubber Band Airplane"},
    {3684,"Lock-Bot Remote"},{3682,"Lock-Bot"},{722,"Pinata Whistle"},{2306,"Party-In-A-Box"},{2382,"Crime Wave"},
    {874,"Egg"},{962,"Tomato"},{4672,"Avocado"},{3728,"Ectoplasm Sample"},{3616,"Guardian Pineapple"},{3090,"Highly Combustible Box"},
};
inline constexpr uint16_t guardian_pineapple=3616;

// ---- packets ----
// GameWorld::ThrowItemAtPlayerFromPlayer @005871e0 (kind 3).
inline wire::Bytes throw_at_player(uint32_t from,uint32_t to,uint16_t item,unsigned count=1) {
    auto b=wire::update(19,{},int32_t(to),0);
    b[7]=3; wire::put32(b,12,from); wire::put32(b,48,item); wire::put32(b,52,count);
    return b;
}
// GameWorld::ThrowItemAtPositionFromPlayer @00587300 (kind 4).
inline wire::Bytes throw_at_position(uint32_t from,float x,float y,uint16_t item,unsigned count=1) {
    auto b=wire::update(19,{},0,0);
    b[7]=4; wire::put32(b,12,from);
    wire::put_float(b,28,x); wire::put_float(b,32,y); wire::put32(b,48,item); wire::put32(b,52,count);
    return b;
}
// GameWorld::SendNPCPacket @0058b9b0 with type 5: a snack effect on a player.
enum Snack : uint8_t { burp=0, pow=1, popcorn=2, puke=3 };
inline wire::Bytes snack_packet(uint32_t on,Snack kind,uint8_t amount) {
    auto b=wire::update(34,{},0,0);
    b[7]=5; b[6]=amount; b[5]=kind; wire::put32(b,48,on);
    return b;
}

// ---- small helpers ----
inline gameplay::World& game() { return room().game; }
inline void all(const wire::Bytes& packet) { side::world_packet(packet); }
inline float centre_x(const Session& s) { return s.x+10; }
inline float centre_y(const Session& s) { return s.y+15; }
// Profile settings bit 0x400: the last movement packet faced left.
inline bool faces_left(const Session& s) { return s.movement.size()>=20 && (wire::at32(s.movement.data()+16)&0x10); }
inline uint16_t flags_at(size_t index) {
    const auto t=game().fixture_tiles.find(index);
    return t==game().fixture_tiles.end()?uint16_t(0):t->second.flags;
}
inline void set_flags(size_t index,uint16_t flags) {
    auto& t=game().fixture_tiles[index];
    t.flags=flags;
    if(!t.flags && !t.parent && t.extra.empty()) game().fixture_tiles.erase(index);
}
// Tile::Set with a fresh extra. Water, glue, fire, paint, the flip and the area lock stay.
inline void set_tile(size_t index,uint16_t fg) {
    auto& g=game();
    g.foreground[index]=fg;
    g.trees.erase(index); g.damage.erase(index); g.provider_tiles.erase(index); g.timed.erase(index); g.timed_tiles.erase(index);
    room().specials.erase(unsigned(index));
    if(auto t=g.fixture_tiles.find(index); t!=g.fixture_tiles.end()) {
        t->second.extra.clear();
        set_flags(index,uint16_t(t->second.flags&(0xe000|0x1000|0x800|0x400|0x20)));
    }
    room().dirty=true;
}
inline void publish(size_t index) { all(game().lock_update(index)); room().dirty=true; }
inline void talk(const Session& who,const std::string& text) {
    side::each_player([&](ENetPeer* p,Session&) { side::bubble(p,who.id,text); });
}
// GameWorld::SendActionToConsoleAndBubbleToAll.
inline void talk_and_log(const Session& who,const std::string& text) { side::world_say(text); talk(who,text); }
inline void act(const Session& who,const char* action) {
    side::each_player([&](ENetPeer* p,Session&) { call_target(p,who.id,{V::str("OnAction"),V::str(action)}); });
}
inline void heard(const Session& who,const std::string& file) { playmod_manager::play(who,file); }
inline bool access(const Session& s,size_t index) { return game().can_edit(index,int32_t(s.user_id())); }
inline bool ghost_mod(const Session& s) { return moderation::is_mod(s) && playmod_manager::has(s,3); }
inline bool world_owner(const Session& s) { return game().world_owner()==std::optional<int32_t>(int32_t(s.user_id())); }

// ---- dispatcher gates (005bf93c..005bff0c) ----
// World::ConsumablesAreJammed @0073d5d0: a switched-on Guardian Pineapple (3616).
// Balloons 4844-4848, Balloon Repellent and the Sigil are exempt (005bfcb7).
inline bool jammed(const Session& s,uint16_t item) {
    return session_rules::jammer_active(guardian_pineapple) && !ghost_mod(s)
        && !(item>=4844 && item<=4848) && item!=4842 && item!=1220;
}
// Returns the refusal, or "".
inline std::string gate(const Session& s,uint16_t item) {
    if(jammed(s,item)) return "Can't use consumables here!";
    // Growch weather 12 or 13 allows only Winter Gifts, except for moderators.
    if((game().current_weather==12 || game().current_weather==13) && item!=1360 && !moderation::is_mod(s)) return "The Growch says NO.";
    if(item==1828) return "Ew, it has raisins! I'm not eating that.";
    if(item==3870) return "That's like a hundred years old. No.";
    return "";
}

// ---- snack prizes ----
// GetSnackFuPrize @008e0b60 and g_prizeLadder (InitPrizeLadder @008e0430).
inline int snack_chance(uint16_t item) { // prize when Random(100) < value/50
    switch(item) { case 4230: return 10; case 4232: return 1; case 4256: return 2; case 4258: return 40; case 4756: return 200; default: return 0; }
}
inline constexpr uint16_t prize_ladder[5][2]={{4194,4206},{4200,4202},{4214,4220},{4216,4218},{4198,4204}};
inline uint16_t snack_prize(uint16_t item,int roll,int row,int column) {
    return roll<snack_chance(item)?prize_ladder[row][column]:uint16_t(0);
}
// 005c08dd: the common ending of a branch.
inline void maybe_prize(ENetPeer* peer,Session& s,uint16_t item) {
    if(const auto prize=snack_prize(item,side::random(100),side::random(5),side::random(2))) {
        send_bytes(peer,wire::update(1,wire::variants({V::str("OnTalkBubble"),V::sint(int32_t(s.id)),
            V::str("`9There was a prize inside your snack:`` `2"+side::item_name(prize)+"!``"),V::sint(0),V::sint(1)}),-1,500));
        session_rules::sound(peer,"audio/bell.wav",500);
        side::give(peer,s,prize,1);
    }
}
inline bool finish(ENetPeer* peer,Session& s,uint16_t item) {
    consumable_effects::consume(peer,s,item);
    maybe_prize(peer,s,item);
    side::send_inventory(peer,s);
    log("CONSUMABLE item="+std::to_string(item)+" count=1 holder="+std::to_string(s.id));
    return true;
}
inline bool refuse(ENetPeer* peer,Session& s,const std::string& why) {
    if(!why.empty()) bubble(peer,s,why);
    side::send_inventory(peer,s); // reconcile the predicted inventory
    return true;
}

// ---- free broadcasts ----
inline bool taped(const Session& s) {
    return playmod_manager::has(s,21) || playmod_api::active(side::key_of(s),playmod_api::duct_tape,side::now_ms());
}
inline bool muted(const Session& s) { return moderation::bits(s)&0x41; } // GameClient::IsMuted
inline bool cooling(const Session& s) {
    const auto& mine=session_rules::social_state[s.user_id()];
    return mine.last_broadcast && session_rules::now()<mine.last_broadcast+session_rules::broadcast_cooldown_ms;
}
// GameClient::DoBroadcast @00537840 with super=1, free=1 and an optional label
// that replaces "Super-Broadcast" (BroadcastToAll @00534e40).
inline bool free_broadcast(ENetPeer* peer,Session& s,const std::string& text,const std::string& label="`5Super-Broadcast``") {
    if(session_rules::spam(s,1.0)) { say(peer,session_rules::spam_text); return false; }
    if(playmod_api::active(side::key_of(s),playmod_api::curse,side::now_ms())) {
        say(peer,">> You're `4currently cursed``, no one can hear you."); return false;
    }
    const auto low=side::lower(consumable_effects::strip_colours(text));
    for(const char* fake:{"broadcast from","custom broadcast to","private msg from","private.msg","private message from"})
        if(low.find(fake)!=std::string::npos) {
            say(peer,">> Are you trying to get banned?  Do NOT `4fake broadcasts`` from other people."); return false;
        }
    session_rules::social_state[s.user_id()].last_broadcast=session_rules::now();
    const auto shown=session_rules::jammer_active(226)?std::string("`4JAMMED"):travel::world();
    const auto line="`w** <"+label+"> from `$"+s.name+"`` (in `$"+shown+"``) ** :`` `#"+text;
    for(const auto& o:side::online()) {
        auto& state=session_rules::social_state[o.s->user_id()];
        if(!state.radio) continue;
        say(o.peer,line);
        session_rules::sound(o.peer,"audio/beep.wav");
        state.broadcast_world=travel::world();
    }
    return true;
}
// ClientDialog::OnUseMegaphone @0067dc80 and HandleMegaphone @00669e80.
inline std::string megaphone_problem(const Session& s,const std::string* words) {
    if(!s.inventory.quantity(2480)) return "`5[`2I have no megaphones and I must scream``]``";
    if(words && words->empty()) return "`5[`2I'm not wasting a Megaphone on an empty broadcast!``]``";
    if(muted(s) || taped(s)) return "`5[`2I'm not wasting a Megaphone while taped!``]``";
    if(s.grow_id.empty()) return "`5[`2You need a GrowID to use a Megaphone!``]``";
    if(cooling(s)) return "`5[`2You can't broadcast again so soon!``]``";
    if(words && !moderation::is_mod(s) && moderation::world_bit(travel::world(),"nogo")) return "`5[`2I can't broadcast from here``]``";
    return "";
}
inline const char* megaphone_dialog="set_default_color|`o\nadd_label_with_icon|big|`wMegaphone``|left|2480|\n"
    "add_textbox|Enter a message you want to broadcast to every player in Growtopia! This will use up 1 Megaphone.|left|\n"
    "add_text_input|words|||128|\nend_dialog|megaphone|Nevermind|Broadcast|\n";
inline bool handle_text(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    if(s.phase!=Phase::world || field(f,"action")!="dialog_return" || field(f,"dialog_name")!="megaphone") return false;
    auto words=field(f,"words");
    if(words.size()>128) words.resize(128);
    if(const auto why=megaphone_problem(s,&words); !why.empty()) { bubble(peer,s,why); return true; }
    if(free_broadcast(peer,s,words)) { s.inventory.remove(2480,1); side::send_inventory(peer,s); }
    return true;
}
// Party Screamer texts: jump table 009455a0 (005cb7c0..005cbf8b).
inline std::string party_text(int n,const std::string& world,int year) {
    switch(n) {
        case 0: return "Ain't no party like a GT party cuz a GT party is dissimilar from other parties!";
        case 1: return "Party down in "+world+"!";
        case 2: return "Bring da noise to "+world+" but please, leave the funk at home!";
        case 3: return "PARTY! PARTY! PARTY! PARTY!";
        case 5: return "/dance the night away in "+world+"!";
        case 6: return "Crank it up!!!";
        case 7: return "Peace, love, and party!";
        case 8: return "The fun is here!";
        case 9: return "Don't be tardy for the party!";
        case 11: return "The beats don't stop until the break of dawn!";
        case 12: return "Everybody's invited to the party!";
        case 13: return "Let's ROCK!";
        case 14: return "I'm like a good demon, bringin' the fun in!";
        case 15: return "This party is off the chain!";
        case 16: return "This party is on the chain, but very very loosely connected, so it could come off at any moment. Come watch!";
        case 17: return "We blowin' the roof off up in here!";
        case 18: return "Tonight we gonna party like it's "+std::to_string(year)+"!";
        case 19: return "Everybody just have a good time!";
        default: return "Come join the fun!"; // 4 and 10
    }
}

// ---- fire ----
// Tile::IsFlammable @00790450.
inline bool flammable(const gameplay::World& g,size_t index) {
    const auto fg=g.foreground[index];
    if(!fg && !g.background[index]) return false;
    const auto action=fg<g.item_actions.size()?g.item_actions[fg]:0;
    if(action==13 || action==15 || action==2 || action==26 || action==27 || action==43 || action==52 || action==3 || action==101
        || fg==718 || fg==3760) return false;
    const auto t=g.fixture_tiles.find(index);
    return t==g.fixture_tiles.end() || !(t->second.flags&0x1400);
}
// GameWorld::IgniteTile @0058ac90 refuses a tile below a fire-shy action.
inline bool rude_above(const gameplay::World& g,size_t index) {
    if(index<100) return false;
    const auto fg=g.foreground[index-100];
    const auto action=fg<g.item_actions.size()?g.item_actions[fg]:0;
    return action==0x34 || action==0x1b;
}
// Dropped items a burning Highly Combustible Box turns into others (00942500).
struct Burn { uint16_t from, to; };
inline constexpr Burn burns[]={{98,3070},{3056,3054},{3060,3058},{3048,3046},{1166,3104},{3166,3168},{1646,3170},{3182,3186},
    {3208,3242},{2290,3302},{1706,3420},{3538,3540},{3584,3580},{3610,3612},{866,3688},{1044,3688},{1302,3688},{3090,3128},
    {4176,4178},{1260,4338},{4308,4338},{4314,4338},{4540,4542},{2564,2566},{592,5014},{1018,5014},{2214,5014},{2402,5014},
    {2868,5014},{5012,5014}};
// GameWorld::IgniteTile. Returns false when nothing caught fire.
inline bool ignite(size_t index) {
    auto& g=game();
    if(!flammable(g,index) || world_balance::set_of(travel::world()) || rude_above(g,index)) return false;
    g.set_fire(index,true);
    const float x=float(index%100*32+16), y=float(index/100*32+16);
    if(g.foreground[index]==3090) {
        set_tile(index,3128);
        const float left=float(index%100*32), top=float(index/100*32);
        bool burnt=false;
        for(auto& [uid,d]:g.drops) {
            const float cx=d.x+8, cy=d.y+8; // object centres in the tile rectangle
            if(cx<left || cx>left+32 || cy<top || cy>top+32) continue;
            for(const auto& b:burns) if(b.from==d.item) {
                // Epic Quest 22: a stack of 199+ boxes burnt while the world owner, with
                // 20000 fires put out (stat 0x77), is present.
                if(d.item==3090 && d.amount>=199)
                    side::each_player([&](ENetPeer* p,Session& o) {
                        const auto n=families::fires_put_out.find(o.user_id());
                        if(world_owner(o) && n!=families::fires_put_out.end() && n->second>=20000) quests::epic(p,o,22);
                    });
                d.item=b.to; burnt=true;
                auto packet=wire::update(14,{},-3,int32_t(d.item)); wire::put32(packet,12,uid);
                wire::put_float(packet,20,float(d.amount)); wire::put_float(packet,28,d.x); wire::put_float(packet,32,d.y);
                all(packet);
                break;
            }
        }
        if(burnt) all(effect_packet(0x2c,x,y,0,0));
    }
    all(effect_packet(0x96,x,y,0,0));
    publish(index);
    return true;
}
inline std::string ignite_problem(size_t index) {
    const auto& g=game();
    if(flags_at(index)&0x1000) return "That block can't get any hotter!";
    if(!g.foreground[index] && !g.background[index]) return "There's nothing to burn!";
    if(flags_at(index)&0x400) return "You can't burn water.";
    if(!flammable(g,index)) return "That won't burn!";
    if(rude_above(g,index)) return "That'd just be rude.";
    return "";
}
template<class F> inline void around(size_t index,F f) { // within 5 tiles and 80 px
    const int cx=int(index%100), cy=int(index/100);
    for(int x=cx-5;x<=cx+5;++x) for(int y=cy-5;y<=cy+5;++y) {
        if(x<0 || y<0 || x>=100 || y>=60 || std::hypot(float(x-cx)*32,float(y-cy)*32)>=80.f) continue;
        f(size_t(y*100+x));
    }
}

// ---- movers ----
inline bool bedrock(uint16_t id) { return id==8 || id==3760; }
// Terraformer::MoveDoor @006d96b0.
inline bool move_door(size_t to) {
    auto& g=game();
    if(to>=5900 || g.foreground[to] || g.background[to] || (flags_at(to)&0x1000) || (flags_at(to+100)&0x1000)) return false;
    const auto below=g.foreground[to+100], under=g.background[to+100];
    if((under && under!=14) || !(below==0 || below==8 || below==3760 || below==6)) return false;
    const auto old=g.main_door();
    std::vector<size_t> changed;
    if(g.foreground[old]==6) {
        if(old<5900 && bedrock(g.foreground[old+100])) {
            const auto x=old%100;
            const bool beside=(x>0 && bedrock(g.foreground[old+99])) || (x<99 && bedrock(g.foreground[old+101]));
            if(!beside) { set_tile(old+100,0); changed.push_back(old+100); }
        }
        set_tile(old,0); changed.push_back(old);
    }
    set_tile(to,6); changed.push_back(to); // the EXIT label is written by World::write_tile
    if(!bedrock(g.foreground[to+100])) { set_tile(to+100,8); changed.push_back(to+100); }
    for(auto i:changed) publish(i);
    return true;
}
// Terraformer::MoveLock @006d99c0: the world lock and its data move to an empty tile.
inline bool move_lock(size_t to) {
    auto& g=game();
    if(!to || g.foreground[to] || (flags_at(to)&0x1000)) return false;
    const auto from=g.world_lock();
    if(!from) return false;
    const auto id=g.foreground[*from];
    const auto source=g.fixture_tiles[*from];
    set_tile(*from,0); set_tile(to,id);
    auto& target=g.fixture_tiles[to];
    target.extra=source.extra; target.flags=uint16_t(target.flags|(source.flags&0x81)); target.parent=0;
    publish(*from); publish(to);
    return true;
}
// GameWorld::ForceAllClientsToReconnect @005adec0: everyone enters the world again.
inline void reconnect_all() {
    const auto world=travel::world();
    const std::vector<std::pair<ENetPeer*,Session*>> players(room().players.begin(),room().players.end());
    for(const auto& [peer,player]:players) if(peer->state==ENET_PEER_STATE_CONNECTED) transfer(peer,*player,world,"");
}

// ---- fireworks ----
inline float summer_chance=5.f;  // g_holidayPercentChance default
inline float rare_chance=.1f;    // g_holidayRareItemSpawnChance default
// TryToSpawnSummerSurprise @005ef040 with SpawnRandomBlocks(836,1,false) @0059ee20:
// an empty ground tile no player overlaps, 200 tries, else any empty inner tile.
inline std::optional<size_t> surprise_spot() {
    const auto& g=game();
    auto free=[&](size_t i) {
        if(g.foreground[i]) return false;
        const float x=float(i%100*32), y=float(i/100*32);
        bool clear=true;
        side::each_player([&](ENetPeer*,Session& p) { clear&=!(p.x<x+32 && p.x+20>x && p.y<y+32 && p.y+30>y); });
        return clear;
    };
    for(int pass=0;pass<2;++pass) for(int n=0;n<200;++n) {
        const auto i=size_t(side::random_range(1,59)*100+side::random_range(1,99));
        const auto below=g.foreground[i+100];
        if(free(i) && (pass || (below<g.item_collision.size() && g.item_collision[below]==1))) return i;
    }
    return std::nullopt;
}
inline bool summer_surprise(float roll) {
    if(holidays::legacy!=6 || roll>=summer_chance) return false;
    if(const auto at=surprise_spot()) { set_tile(*at,836); publish(*at); }
    side::each_player([&](ENetPeer* p,Session&) { side::notify(p,"A Summer Surprise has appeared!","audio/double_chance.wav","game/sun.rttex"); });
    side::world_say("A Summer Surprise has appeared!");
    return true;
}
// Super_Firework_Item @005eeb30. [S] The 500-per-server caps on the phoenix items (StatsDB
// "ridingphoenix" and "phoenixcrown") count until the server stops.
inline std::map<uint16_t,unsigned> phoenix_given;
inline uint16_t rocket_prize() {
    const int rare=int(rare_chance*100);
    const gameplay::World::Weighted rows[]={{1664,2000},{1666,1500},{1668,1500},{1670,1000},{1676,1000},{830,500},{1678,2500},
        {2864,2000},{2802,200},{2868,200},{2870,700},{2872,700},{2874,700},{3764,3000},{3696,rare},{4820,rare},{4822,300},
        {4814,1000},{4818,700},{4816,700}};
    auto pick=game().roll(rows,std::size(rows));
    if((pick==3696 || pick==4820) && phoenix_given[pick]>=500)
        do pick=game().roll(rows,std::size(rows)); while(pick==3696 || pick==4820);
    return pick;
}

// ---- people ----
inline const char* const hearts[]={"HUG ME","1 ON 1","SOUL MATE","CALL ME","LOVE YOU","CRAZY 4 U","MISS YOU","BE MINE","HIGH FIVE",
    "HOLD HANDS","TWEET ME","FRIEND ME","BOOGIE","TIME 2 DANCE","CUTIE PIE","JUMP 4 ME","SAY YES","ADORE ME"};
// GetRandomItem(-2,1,10) @005dee80: any valid non-seed item of rarity 1..10.
inline uint16_t gift_item() {
    const auto& c=quests::catalog();
    std::vector<uint16_t> pool;
    for(size_t i=0;i<c.size();++i)
        if(c.actions[i]!=19 && c.rarity[i]>=1 && c.rarity[i]<=10 && !((i&1) && (c.flags[i]&0x800)) && quests::valid_item(c,int(i)))
            pool.push_back(uint16_t(i));
    return pool.empty()?uint16_t(0):pool[size_t(side::random(int(pool.size())))];
}
// Branch 005c93f0. Winter Gifts skip ConsumableConsume (no XP, no achievement).
// A gift used on a tile may reach the Growch (growch.hpp).
} namespace growch { inline bool gift(ENetPeer*,Session&,int,int); } namespace consumable_items {
inline bool winter_gift(ENetPeer* peer,Session& s,Session* target,int x,int y) {
    if(!target && growch::gift(peer,s,x,y)) return true;
    if(!target) return refuse(peer,s,"Use the gift on yourself to open it, or on another player to give it.");
    if(target!=&s) {
        auto next=target->inventory;
        if(!next.add(1360,1)) return refuse(peer,s,target->name+" has no room to carry the gift!");
        s.inventory.remove(1360,1); target->inventory=next;
        auto* other=playmod_manager::peer_of(*target);
        side::send_inventory(peer,s);
        if(other) side::send_inventory(other,*target);
        all(throw_at_player(s.id,target->id,1360));
        bubble(peer,s,"You gave "+target->name+" a Winter Gift!");
        if(other) bubble(other,*target,s.name+" gave you a Winter Gift!");
        return true;
    }
    const auto item=gift_item();
    if(!item) return refuse(peer,s,"You can't seem to get the paper off!");
    auto next=s.inventory;
    if(!next.add(item,1)) return refuse(peer,s,"You need more inventory space!");
    s.inventory.remove(1360,1); s.inventory.add(item,1);
    all(throw_at_player(s.id,s.id,item));
    bubble(peer,s,"There's 1 `2"+side::item_name(item)+"`` in the package!");
    side::send_inventory(peer,s);
    return true;
}
inline bool needs_person(uint16_t item) {
    switch(item) {
        case 386: case 616: case 618: case 3240: case 4378: case 4666: case 4574: case 4230: case 3740: case 4232: case 4256:
        case 4756: case 2734: case 4752: return true;
        default: return false;
    }
}
// Effects on a person: each branch throws the item at them, then reaches 005c08dd.
inline void on_person(Session& s,Session& t,uint16_t item) {
    const auto snack=[&](Snack kind,int amount) { all(snack_packet(t.id,kind,uint8_t(amount))); };
    const auto yum=[&] { heard(t,"audio/eat.wav"); talk_and_log(t,":D`#YUM!``"); };
    bool thrown=true;
    switch(item) {
        case 386: { // ApplyCandyHeart
            const std::string text=hearts[side::random(int(std::size(hearts)))];
            heard(t,"audio/eat.wav"); act(t,"/love");
            side::world_say(t.name+" shouts `4\""+text+"\"`` uncontrollably!"); talk(t,"`4\""+text+"\"``");
            break;
        }
        case 616: // ApplyCuddle @005ec970
            heard(t,"audio/eat.wav"); act(t,"/love");
            side::world_say(t.name+" snuggles a cuddly bunny!"); talk(t,"`4\"Awwwww!\"``");
            break;
        case 618: // ApplyPsychoBunny @005ecc60
            heard(t,"audio/explode.wav");
            side::world_say(t.name+" snuggled the wrong bunny!"); talk(t,"`4\"ARGH!!!\"``");
            break;
        case 3240: { // Hot Chocolate, 005c68a7
            yum();
            auto* p=playmod_manager::peer_of(t);
            if(playmod_manager::has(t,0x58)) playmod_manager::apply(p,t,playmod_manager::remove(t,0x58));
            if(auto* slot=playmod_manager::timed(t,0x5f)) { slot->start_ms=side::now_ms(); slot->duration=1800; }
            break;
        }
        case 4378: yum(); act(t,"/dance"); break;                                  // 005c95c2
        case 4666: heard(t,"audio/splat.wav"); talk_and_log(t,":~( `4AH MY EYES!!!"); break; // 005cb3c9
        case 4574: heard(t,"audio/barf.wav"); snack(puke,side::random_range(5,30)); break;   // 005c868e
        case 4230: case 3740: heard(t,"audio/gulp.wav"); snack(burp,side::random_range(1,50)); break; // 005c875f
        case 4232: yum(); snack(pow,side::random_range(1,50)); break;              // 005c99bc
        case 4256: snack(popcorn,0); thrown=false; break;                          // 005c9f22
        case 4756: { // Can Of Beans, 005c9dbc
            const bool left=faces_left(t);
            all(effect_packet(0xeb,centre_x(t)+(left?16.f:-16.f),centre_y(t)+8,left?0.f:180.f,0));
            act(t,"/troll");
            heard(t,"audio/fr"+std::to_string(side::random(4)+1)+".wav");
            break;
        }
        // PineappleEaten @005f9ee0 outside the Pineapple holiday (12), which this server lacks.
        case 2734: case 4752: yum(); break;
        default: break;
    }
    if(thrown) all(throw_at_player(s.id,t.id,item));
}

// Hook for every consumable used on a tile. Returns false when another module
// handles the item. Range and catalog identity were checked by the caller.
inline bool use(ENetPeer* peer,Session& s,uint16_t item,int x,int y) {
    if(!s.inventory.quantity(item)) return false;
    auto& g=game();
    const auto index=size_t(y*100+x);
    if(modern_trade::sides.count(peer)) modern_trade::finish(peer,"Canceling trade since `w"+s.name+"`` is so busy."); // 005bf96b
    if(const auto why=gate(s,item); !why.empty()) return refuse(peer,s,why);
    const float px=centre_x(s), py=centre_y(s), tx=float(x*32+16), ty=float(y*32+16);
    Session* target=consumables::person_at(x,y,s);
    if(needs_person(item)) {
        if(!target) return refuse(peer,s,"Click on a person to use this.");
        if((item==4232 || item==4256) && target!=&s) return refuse(peer,s,"Too tasty to share!");
        on_person(s,*target,item);
        finish(peer,s,item);
        if(item==618 && !target->respawn_at) begin_death(*target,"Psychotic Bunny");
        return true;
    }
    const auto in_tile=[&](float centre) { return centre-16+g.random_float(0,32); };
    switch(item) {
        case 834: case 1406: // 005c4843
            for(int n=0;n<3;++n)
                all(effect_packet(uint8_t(37+side::random_range(0,4)),px,py,g.random_float(250,290),g.random_float(120,200),n*200));
            if(item==834) summer_surprise(g.random_float(0,100));
            else { // AnniversarySkyrocketCheck @005f0ff0
                const std::set<uint16_t> worn(std::begin(s.clothing),std::end(s.clothing));
                if(worn.count(1412) && worn.count(1416) && (worn.count(1414) || worn.count(1418)) && worn.count(1410) && worn.count(1408))
                    achievements::announce(peer,s,achievements::credit(s.progress,0x37,1,true));
            }
            return finish(peer,s,item);
        case 4754: // 005ca0d2
            for(int n=0;n<3;++n) all(effect_packet(0xe3,px,py,g.random_float(250,290),g.random_float(120,200),n*200));
            return finish(peer,s,item);
        case 1680: { // 005c5e9f
            if(s.inventory.quantity(834)<200) return refuse(peer,s,"Requires 200 Fireworks to launch!");
            const int ax=std::clamp(int(px/32),0,99), ay=int((py-32)/32);
            const auto above=py>=32 && ay<60?size_t(ay*100+ax):size_t(6000);
            if(above<6000 && g.foreground[above]<g.item_collision.size() && g.item_collision[g.foreground[above]]==1)
                return refuse(peer,s,"You need some room above you or you'd blow yourself up!");
            achievements::announce(peer,s,achievements::credit(s.progress,0x41,1,false));
            s.inventory.remove(834,200);
            all(effect_packet(73,px,py,g.random_float(260,280),g.random_float(120,200)));
            if(above<6000 && g.can_spawn(1)) { // TryToSpawnRocketPrize @005ef2e0
                const auto prize=rocket_prize();
                gameplay::Result r; g.spawn_drop(r,ax,ay,prize,1);
                for(const auto& packet:r.packets) all(packet);
                side::world_say("A "+side::item_name(prize)+" fell out!");
                if(prize==3696 || prize==4820) ++phoenix_given[prize];
                room().dirty=true;
            }
            return finish(peer,s,item);
        }
        case 1826: // 005c6238
            all(effect_packet(0x5c,px,py,g.random_float(260,280),g.random_float(120,200)));
            return finish(peer,s,item);
        case 2236: all(effect_packet(0x77,tx,ty,0,0)); return finish(peer,s,item);                    // 005cc848
        case 1066: all(effect_packet(0x32,px,py,tx<px?180.f:0.f,0)); return finish(peer,s,item);      // 005c513f
        case 4370: { // 005c973e
            const bool left=faces_left(s);
            all(effect_packet(0xd6,px+(left?-24.f:24.f),py-24,left?225.f:315.f,100));
            act(s,"/cheer");
            return finish(peer,s,item);
        }
        case 3704: case 4284: { // 005c74af
            float angle=std::atan2(ty-py,tx-px)*180.f/3.14159265f+g.random_float(-10,10);
            if(angle<0) angle+=360; else if(angle>=360) angle-=360;
            const float distance=std::hypot(tx-px,ty-py);
            all(effect_packet(item==3704?0xbf:0xd0,px,py,angle,g.random_float(distance*.9f,distance*1.1f)));
            return finish(peer,s,item);
        }
        case 1220: { // 005c522e, 005ccf0a
            if(g.current_weather!=9) return refuse(peer,s,"The sigil fizzles... try using it near Growganoth!");
            bubble(peer,s,"`5Growganoth pulls you closer!``");
            s.x=100*32*.5f; s.y=60*32*.25f-64;
            session_rules::reset_motion(s);
            side::each_player([&](ENetPeer* p,Session&) { call_target(p,s.id,{V::str("OnSetPos"),V::vec2(s.x,s.y)}); });
            all(effect_packet(1,centre_x(s),centre_y(s),0,1)); // SmokePoof
            heard(s,"audio/object_spawn.wav");
            return finish(peer,s,item);
        }
        case 1404: case 3560: { // 005c4d48, 005c6ae6
            if(!world_owner(s)) return refuse(peer,s,"You can only use this in a world that you have world-locked!");
            const bool door=item==1404;
            if(!(door?move_door(index):move_lock(index)))
                return refuse(peer,s,door?"There's no room to put the door there! You need 2 empty spaces vertically."
                                         :"There's no room to put the world lock there!");
            bubble(peer,s,door?"You've moved the door!":"You've moved the world lock!");
            log(std::string(door?"DOOR":"LOCK")+"_MOVER world="+travel::world()+" user="+std::to_string(s.user_id()));
            finish(peer,s,item);
            reconnect_all();
            return true;
        }
        case 1866: // 005c611e
            if(!access(s,index) && !ghost_mod(s)) return refuse(peer,s,"You can't use this here!");
            set_flags(index,uint16_t(flags_at(index)^0x800));
            publish(index);
            heard(s,flags_at(index)&0x800?"audio/squish.wav":"audio/squish_undo.wav");
            all(throw_at_position(s.id,in_tile(tx),in_tile(ty),item));
            return finish(peer,s,item);
        case 2480: // 005cc8cc
            if(moderation::world_bit(travel::world(),"nogo")) return refuse(peer,s,"Nope, this world is banned.");
            if(const auto why=megaphone_problem(s,nullptr); !why.empty()) return refuse(peer,s,why);
            call(peer,{V::str("OnDialogRequest"),V::str(megaphone_dialog)});
            side::send_inventory(peer,s);
            return true;
        case 4366: { // 005c96e6
            if(muted(s) || taped(s)) return refuse(peer,s,"`5[`2Ain't no party while I'm taped!``]``");
            if(s.grow_id.empty()) return refuse(peer,s,"`5[`2You need a GrowID to use a Party Screamer!``]``");
            if(cooling(s)) return refuse(peer,s,"`5[`2You can't scream again so soon!``]``");
            if(moderation::world_bit(travel::world(),"nogo") || session_rules::jammer_active(226))
                return refuse(peer,s,"`5[`2I can't scream from here``]``");
            const auto text=party_text(side::random_range(0,20),travel::world(),side::random_range(1200,2400));
            if(!free_broadcast(peer,s,"`9"+text+"``","`5PARTY SCREAM``")) return refuse(peer,s,"");
            return finish(peer,s,item);
        }
        case 1360: return winter_gift(peer,s,target,int(index%100),int(index/100));
        case 2966: // 005c59e9, Tile::IsFlippable: item flag 1 on either layer
            if(!((g.flags_of(g.foreground[index])|g.flags_of(g.background[index]))&1)) return refuse(peer,s,"That block isn't flippable.");
            if(!access(s,index)) return refuse(peer,s,"That's not yours to slap!");
            set_flags(index,uint16_t(flags_at(index)^0x20));
            publish(index);
            all(effect_packet(0x61,tx,ty,0,2966));
            return finish(peer,s,item);
        case 3062: case 3102: // 005c5df9, 005c5710
            if(const auto why=ignite_problem(index); !why.empty()) return refuse(peer,s,why);
            if(!ignite(index)) return refuse(peer,s,"");
            if(item==3102) around(index,[&](size_t i) { if(i!=index && side::random(3)) ignite(i); });
            talk_and_log(s,item==3062?"`4MWAHAHAHA!! FIRE FIRE FIRE``":"`4BURN, PUNY MORTALS!``");
            return finish(peer,s,item);
        case 3064: // 005c5544
            all(effect_packet(0x97,tx,ty,0,0));
            around(index,[&](size_t i) { if(flags_at(i)&0x1000) families::put_out_fire(peer,s,unsigned(i)); });
            return finish(peer,s,item);
        case 3400: // 005c6853
            if(g.foreground[index]!=10) return refuse(peer,s,"`4This potion is clearly labeled for use only on rocks.``");
            set_tile(index,392); publish(index);
            all(effect_packet(0x2c,tx,ty,0,0));
            return finish(peer,s,item);
        case 3684: // 005c6c45
            if(g.foreground[index]) return refuse(peer,s,"That space is occupied!");
            if(!access(s,index)) return refuse(peer,s,"Call Lock-Bot to your own world!");
            set_tile(index,holidays::lockbot_tile);
            if(side::random(2)) set_flags(index,uint16_t(flags_at(index)|0x20));
            g.timed_tiles[index]=side::now_ms();
            holidays::locke_state.lockbots[travel::world()][index]=side::now_ms()+holidays::lockbot_ms;
            publish(index);
            heard(s,"audio/keypad_hit.wav");
            all(throw_at_position(s.id,tx,ty,item));
            return finish(peer,s,item);
        case 874: case 962: case 4672: case 3728: { // 005c4dc8: thrown whether or not it hits somebody
            const float hx=in_tile(tx), hy=in_tile(ty);
            all(effect_packet(item==874?0x2a:item==962?0x2d:item==4672?0xe1:0xc3,hx,hy,0,0,300));
            all(throw_at_position(s.id,hx,hy,item));
            // Ectoplasm does not stick to somebody wearing 3718 on body part 3.
            if(target && !(item==3728 && target->clothing[3]==3718))
                playmod_manager::apply(playmod_manager::peer_of(*target),*target,
                    playmod_manager::add(*target,item,consumables::table.at(item)->mod,0,side::now_ms()));
            return finish(peer,s,item);
        }
        case 722: case 2306: case 2382: { // eConsumableType 6, 005c0df0
            if(item==2382 && !side::lock_access(s)) // HasAccessToCurrentWorld
                return refuse(peer,s,"It would be a crime to unleash those guys here! Save it for your own world!");
            const auto before=events::manager.active.size();
            const auto line=side::spawn_event(travel::world(),item==722?9:item==2306?25:28);
            log(line);
            // [S] Events 9 and 28 need NPCs or a layout this server lacks; the item is kept.
            if(events::manager.active.size()==before) return refuse(peer,s,line);
            return finish(peer,s,item);
        }
        default: return false;
    }
}
inline unsigned verify_catalog(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& n:catalog_names)
        if(n.id>=names.size() || names[n.id]!=n.name) { log(std::string("CATALOG consumable id ")+std::to_string(n.id)+" is not "+n.name); ++bad; }
    return bad;
}
} // namespace consumable_items
