// SPDX-License-Identifier: MIT
#pragma once
#include <deque>

// Player-session rules from the historical server, specified in
// docs/research/server-parity/player-session.md sections 2, 5, 6 and 7.
// Values marked [S] are not in the shipped config and were chosen here.
namespace side { inline std::string duration(uint64_t seconds); }
namespace moderation { inline bool is_mod(const Session& s); inline bool world_bit(const std::string& world,const std::string& bit); }
namespace session_rules {
using V=wire::Variant;
constexpr size_t max_clients_per_world=65;      // config max_clients_per_world
constexpr unsigned worlds_per_day=20;           // WorldCreatedToday cap @0053e34a
constexpr uint64_t broadcast_cooldown_ms=60000; // config broadcast_cooldown_ms
constexpr double broadcast_cost=0.60;           // config broadcast_cost, gems per recipient
constexpr unsigned weak_broadcast_cost=300;     // config weak_broadcast_cost
constexpr size_t weak_broadcast_range=1000;     // config weak_broadcast_range
constexpr unsigned broadcast_level=20;              // GameServer +0x64 @004f8452
constexpr double spam_max=10, spam_decay=1;     // [S] spam_filter_max_level_allowed / _decay_per_second: no default found, not in config.txt
constexpr float health_pool=5.f;                // GetHealthPercent: 1 - damage/5
constexpr float lava_damage=1.f;                // GameClientPlayerProfile +0x29c @00512532

inline uint64_t now() { return gameplay::World::clock_ms(); }
inline size_t online() {
    size_t total=0;
    for(const auto& [name,room]:worlds.rooms) total+=room.players.size();
    return total;
}
inline std::string lower(std::string text) {
    for(char& c:text) c=char(std::tolower(static_cast<unsigned char>(c)));
    return text;
}
inline void bubble_to(ENetPeer* peer,uint32_t speaker,const std::string& text) {
    call(peer,{V::str("OnTalkBubble"),V::sint(speaker),V::str(text),V::sint(0),V::sint(1)});
}
inline void sound(ENetPeer* peer,const std::string& file,int delay=0) {
    send_bytes(peer,wire::update(1,wire::variants({V::str("OnPlayPositioned"),V::str(file)}),-1,delay));
}

// --- 5.1 OnJoinRequest @0053c860 name checks -----------------------------------
inline std::string name_problem(const std::string& name) {
    if(name.size()>24) return "`4World name too long, try again.";
    if(name.empty() || name.find_first_not_of("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789")!=std::string::npos)
        return "Sorry, spaces and special characters are not allowed in world or door names. Try again.";
    const auto low=lower(name);
    if(!swear::name_allowed(low) || !swear::clean(name) || swear::bad_world_name(low))
        return "`4To reduce confusion, that is not a valid world name.`` Try another?";
    if(name=="HELL") return "That world is beyond you at this time.";
    if(name=="LEGENDARYMOUNTAIN") return "You're not legendary enough for that mountain.";
    return "";
}
struct Created { uint64_t day=0; unsigned count=0; };
inline std::map<uint32_t,Created> created; // per user, in memory
inline uint64_t today() { return uint64_t(std::time(nullptr))/86400; }
// Returns an error for the joiner, or "" when entry may proceed.
inline std::string entry_problem(const Session& s,const std::string& name) {
    if(auto problem=name_problem(name); !problem.empty()) return problem;
    const bool exists=travel::population.count(name) || worlds.rooms.count(name);
    if(!exists) {
        auto& c=created[s.user_id()];
        if(c.day!=today()) c={today(),0};
        if(c.count>=worlds_per_day) return "Oops, you've created too many worlds today.  Try again tomorrow!";
    }
    if(const auto found=worlds.rooms.find(name); found!=worlds.rooms.end()
       && found->second.players.size()>=max_clients_per_world) {
        const auto lock=found->second.game.world_lock();
        const auto info=lock?found->second.game.lock_at(*lock):std::nullopt;
        if(!info || info->owner!=int32_t(s.user_id()))
            return "Oops, `5"+name+"`` already has `4"+std::to_string(found->second.players.size())+"`` people in it. Try again later.";
    }
    return "";
}
inline void count_creation(const Session& s,const std::string& name,bool existed) {
    if(existed) return;
    auto& c=created[s.user_id()];
    if(c.day!=today()) c={today(),0};
    ++c.count;
    (void)name;
}

// --- 5.2 AddClient @005a9f00 and RemoveClient @005a1630 lines -------------------
// An enabled jammer (tile flag 0x40) anywhere in the current world.
inline bool jammer_active(uint16_t item) {
    const auto& g=room().game;
    for(const auto& [index,tile]:g.fixture_tiles) if(g.foreground[index]==item && (tile.flags&0x40)) return true;
    return false;
}
// Set by side_more.hpp: the rating category, whether ghosts are here, and the honors.
inline std::function<std::string()> category_tag, honors_text;
inline std::function<bool()> haunted;
// AddClient world tags in the reference order (005aaabe..005aadde).
inline std::string world_tags() {
    std::vector<std::string> tags;
    if(category_tag) if(const auto tag=category_tag(); !tag.empty()) tags.push_back(tag);
    if(jammer_active(1276)) tags.push_back("`2NOPUNCH``");
    if(moderation::world_bit(travel::world(),"immune") || jammer_active(1278)) tags.push_back("`2IMMUNE``");       // Zombie Jammer
    if(jammer_active(226)) tags.push_back("`4JAMMED``");
    if(jammer_active(3616) || jammer_active(4884)) tags.push_back("`2NOWAR``"); // Guardian Pineapple, Balloon Jammer
    if(jammer_active(4992)) tags.push_back("`2ANTIGRAVITY``");
    if(haunted && haunted()) tags.push_back("`2Haunted!``");
    if(moderation::world_bit(travel::world(),"nogo")) tags.push_back("`4World is banned, can't be reached by users (except owner)``");
    if(tags.empty()) return "";
    std::string text=" `0[``";
    for(size_t i=0;i<tags.size();++i) text+=(i?", ":"")+tags[i];
    return text+"`0]`` ";
}
inline void entered(ENetPeer* peer,Session& s) {
    const auto others=room().players.size()-1;
    if(travel::world()!="BUYWINGS")
        say(peer,"World `w"+travel::world()+world_tags()+"``"+(honors_text?honors_text():"")+" entered.  There are `w"+std::to_string(others)
            +"`` other people here, `w"+std::to_string(online())+"`` online.");
    if(const auto lock=room().game.world_lock()) if(const auto info=room().game.lock_at(*lock)) {
        const auto me=int32_t(s.user_id());
        const bool access=info->owner==me || std::find(info->access.begin(),info->access.end(),me)!=info->access.end();
        std::string line="`5[```w"+travel::world()+"`` `$World Locked`` by "+lock_access::user_name(info->owner);
        if(access) line+=" (`2ACCESS GRANTED``)";
        else if(info->public_access) line+=" (`$PUBLIC``)";
        say(peer,line+"`5]``");
    }
    if(travel::world()=="START")
        say(peer,"Use `$WASD`` or the `$arrow keys`` to move.  Click on things with the `$mouse`` to `$punch``/`$edit``.");
    const auto text="`5<"+s.name+" entered, `w"+std::to_string(others)+"`` others here>``";
    for(const auto& [other,player]:room().players) {
        if(other==peer || other->state!=ENET_PEER_STATE_CONNECTED) continue;
        say(other,text); bubble_to(other,s.id,text); sound(other,"audio/door_open.wav");
    }
}
inline void left(const Session& s) {
    const auto text="`5<"+s.name+" left, `w"+std::to_string(room().players.size()>0?room().players.size()-1:0)+"`` others here>``";
    for(const auto& [other,player]:room().players) {
        if(other->state!=ENET_PEER_STATE_CONNECTED) continue;
        say(other,text); bubble_to(other,s.id,text); sound(other,"audio/door_shut.wav");
    }
}

// --- 6.1 ProcessTextCommand @00563450 chat -----------------------------------
struct ChatState { double spam=0; uint64_t spam_tick=0; std::string last; };
inline std::map<const Session*,ChatState> chat_state;
inline std::string clean(std::string text) {
    if(text.size()>128) text.resize(128);
    std::string out;                                   // RemoveExtraSpaces
    for(char c:text) { if(c==' ' && (out.empty() || out.back()==' ')) continue; out+=c; }
    while(!out.empty() && out.back()==' ') out.pop_back();
    return out;
}
inline bool looks_like_bot(const std::string& text) {      // LooksLikeBotSpam @00513650
    const auto low=lower(text);
    for(const char* bad:{"weebly","hack.co","fordeon",".tk","minbet"}) if(low.find(bad)!=std::string::npos) return true;
    const auto has=[&](const char* word) { return low.find(word)!=std::string::npos; };
    if(has("free") && has("gem") && (has("hack") || has("hax"))) return true;
    return low.find(std::string(30,'e'))!=std::string::npos;
}
// TriggeredSpamFilter @00513a30 with GetSpamRatingFromString @00513b60.
inline bool spam(const Session& s,double rating) {
    auto& c=chat_state[&s];
    const auto t=now();
    if(c.spam_tick) c.spam=std::max(0.0,c.spam-spam_decay*double(t-c.spam_tick)/1000.0);
    c.spam_tick=t;
    c.spam+=rating;
    return c.spam>spam_max;
}
inline double rating(const std::string& text) { return std::clamp(double(text.size()/10),2.0,5.0); }
inline const char* spam_text="`6>>`4Spam detected! ``Please wait a bit before typing anything else.  Please note, any form of bot/macro/auto-paste will get all your accounts banned, so don't do it!";
// Peasants rule of the Royal Lock (4802, flag 0x40), for chat and slash commands.
inline bool peasant(ENetPeer* peer,const Session& s) {
    const auto lock=room().game.world_lock();
    const auto info=lock?room().game.lock_at(*lock):std::nullopt;
    if(!info || room().game.foreground[*lock]!=4802 || !(info->flags&0x40) || room().game.can_edit(*lock,int32_t(s.user_id()))) return false;
    bubble_to(peer,s.id,"`1(Peasants must not speak)``");
    return true;
}
inline void chat(ENetPeer* peer,Session& s,std::string text) {
    text=clean(text);
    if(text.empty() || text==" ") return;
    if(peasant(peer,s)) return;
    if(spam(s,rating(text))) { say(peer,spam_text); return; }
    auto& c=chat_state[&s];
    const bool shadow=text==c.last || looks_like_bot(text);
    c.last=text;
    for(const auto& [other,player]:room().players) {
        if(other->state!=ENET_PEER_STATE_CONNECTED) continue;
        if(shadow && other!=peer) continue;                          // SendTalkBubbleToMe
        if(player->ignored.count(s.id)) continue;
        call(other,{V::str("OnTalkBubble"),V::sint(s.id),V::str(text),V::sint(0)});
        call(other,{V::str("OnConsoleMessage"),V::str("<`w"+s.name+"``> "+text)});
    }
}

// --- 6.2 /msg, /r, /go, /rgo and 6.3 broadcasts --------------------------------
struct Social { uint32_t last_from=0; std::string from_world, broadcast_world; uint64_t last_broadcast=0, last_friendcast=0; bool radio=true; };
inline std::map<uint32_t,Social> social_state; // keyed by user id
struct Found { ENetPeer* peer=nullptr; Session* s=nullptr; size_t extra=0; std::string world; };
inline Found find_online(const std::string& query,const Session& self) {
    Found best; const auto key=grow_key(query);
    for(auto& [name,room]:worlds.rooms) for(auto& [peer,player]:room.players) {
        if(peer->state!=ENET_PEER_STATE_CONNECTED || player==&self) continue;
        const auto candidate=grow_key(player->name);
        if(candidate.rfind(key,0)!=0) continue;
        if(candidate==key) { const auto extra=best.s?best.extra+1:best.extra; best={peer,player,extra,name}; continue; }
        if(best.s) { ++best.extra; continue; }
        best={peer,player,0,name};
    }
    return best;
}
// Set by last_features.hpp: a banned world (IsNoGo), and the notes SendPrivateMsg
// @004f63a0 adds for messages to moderators; `blocked` keeps the message back.
inline bool (*banned_world)(const Session&)=nullptr;
inline std::string (*mod_message)(const Session& from,const Session& to,bool& blocked)=nullptr;
inline void private_msg(ENetPeer* peer,Session& s,std::string target,const std::string& body) {
    for(char bad:{'%','\'','"','@'}) target.erase(std::remove(target.begin(),target.end(),bad),target.end());
    if(std::count(target.begin(),target.end(),'_')>1) { say(peer,"`4Oops:`` You can't have more than a single underscore in a name!"); return; }
    if(target.size()<3) { say(peer,"`4Oops:`` Enter at least the `#first three characters`` of the persons name.``"); return; }
    const auto found=find_online(target,s);
    if(body.empty()) {
        say(peer,found.s?found.s->name+" is online now.":target+" is not online right now."); return;
    }
    if(!found.s) { say(peer,target+" is not online right now."); return; }
    if(banned_world && banned_world(s)) { say(peer,"`6>> `4Oops:`` You can't /msg from this world, it's banned.``"); return; }
    if(s.ignored.count(found.s->id)) { say(peer,"(`4Note: ``You can't send messages to people you are currently ignoring)"); return; }
    if(spam(s,rating(body))) { say(peer,spam_text); return; }
    auto& state=chat_state[&s];
    const bool shadow=body==state.last || looks_like_bot(body);
    state.last=body;
    bool blocked=false;
    const auto note=mod_message?mod_message(s,*found.s,blocked):std::string();
    if(!shadow && !blocked && !found.s->ignored.count(s.id)) {
        // OnMessage: a Signal Jammer hides the sender's world.
        const auto where=jammer_active(226)?std::string("`4JAMMED!``"):"`$in "+travel::world()+"``";
        say(found.peer,"`6>> Private msg from `$"+s.name+"`` ("+where+") : "+body);
        auto& theirs=social_state[found.s->user_id()];
        theirs.last_from=s.user_id(); theirs.from_world=travel::world();
    }
    std::string sent="`6>> (Sent to `$"+found.s->name+"``)";
    if(found.extra) sent+=" (Note: be more specific, another "+std::to_string(found.extra)+" player(s) matched that name as well)";
    say(peer,sent+note);
}
inline void reply(ENetPeer* peer,Session& s,const std::string& body) {
    const auto& mine=social_state[s.user_id()];
    for(auto& [name,room]:worlds.rooms) for(auto& [other,player]:room.players)
        if(player->user_id()==mine.last_from) { private_msg(peer,s,player->name,body); return; }
    say(peer,"`6>>`` Nobody has sent you a private message yet, or they went offline.");
}
// DoBroadcast @00537840 -> BroadcastToAll @00534e40. /broadcast costs 300 Gems and
// reaches 1000 random players; /sb and /cb cost 0.6 Gems a player, never below 300.
inline bool (*punished)(const Session&,uint16_t)=nullptr; // the player has this playmod; set in side_more.hpp
inline void broadcast(ENetPeer* peer,Session& s,const std::string& kind,const std::string& text,size_t limit=0) {
    auto& mine=social_state[s.user_id()];
    const auto everyone=online();
    size_t reached=kind=="BC"?std::min(everyone,weak_broadcast_range):limit?std::min(limit,everyone):everyone;
    auto cost=unsigned(std::max(double(weak_broadcast_cost),broadcast_cost*double(reached)));
    if(reached<=weak_broadcast_range) cost=weak_broadcast_cost;
    const bool staff=moderation::is_mod(s);
    if(staff) cost=0;
    const auto people=std::to_string(reached), gems=std::to_string(cost);
    std::string wait;
    if(!staff && mine.last_broadcast && now()+999<mine.last_broadcast+broadcast_cooldown_ms)
        wait=" ("+side::duration((mine.last_broadcast+broadcast_cooldown_ms-now())/1000)+" before you can broadcast again)";
    // DoBroadcast @00537a47: Duct Tape (21), then Curse (13).
    if(punished && punished(s,21)) { say(peer,"`6>> That's sort of hard to do while duct-taped.``"); return; }
    if(punished && punished(s,13)) { say(peer,">> You're `4currently cursed``, no one can hear you."); return; }
    if(spam(s,1.0)) { say(peer,spam_text); return; }
    const auto low=lower(text);
    for(const char* fake:{"broadcast from","custom broadcast to","private msg from","private.msg","private message from"})
        if(low.find(fake)!=std::string::npos) { say(peer,">> Are you trying to get banned?  Do NOT `4fake broadcasts`` from other people."); return; }
    if(text.empty()) {
        if(kind=="BC") say(peer,">> This lets you send a message to `5"+people+"`` random users online.  Costs `$"+gems+" Gems`` to use.  Example:`` `w/broadcast Hey guys, come to my world!"+wait);
        else if(kind=="CB") say(peer,">> Sending a custom broadcast to `5"+people+"`` random users online will cost `$"+gems+" Gems`` to use. Example:`` `w/cb "+people+" Hey guys, come to my world!"+wait);
        else say(peer,">> This lets you send a message to `5"+people+"`` random users online and make an annoying beep noise.  Costs `$"+gems+" Gems`` to use. Example:`` `w/sb Hey guys, come to my world!"+wait);
        return;
    }
    if(s.progress.achievements[30]!=-2 && s.level<broadcast_level && !staff) { // IsGameSupporter
        say(peer,">> `4OOPS:`` To cut down on `4spam`` the broadcast features are only available to `5Supporters``. To become a `5Supporter``, purchase Gems (or earn `57,000`` Gems through `5Tapjoy`` offers) - you'll get new skin colors, the `5Recycle`` tool, and more!"
            " We'll also allow anyone level `5"+std::to_string(broadcast_level)+"`` or higher use the broadcast features.");
        return;
    }
    if(!s.account_id && !staff) {
        say(peer,">> `4OOPS:`` To use the broadcast features you need to upgrade this account to a `5GrowID``, which lets you logon with a name and password.  It's free and easy, just click the Menu button and choose `5Get GrowID``!");
        return;
    }
    if(s.mock_gems<cost) { say(peer,">> You don't have `$"+gems+" Gems``, you can't broadcast a message!"); return; }
    if(!staff && banned_world && banned_world(s)) { say(peer,">> You are not allowed to broadcast or SB from this location."); return; }
    if(!wait.empty()) { say(peer,">>"+wait); return; }
    s.mock_gems-=cost; mine.last_broadcast=now();
    send_gems(peer,s);
    std::vector<std::pair<ENetPeer*,Session*>> receivers;
    for(auto& [name,r]:worlds.rooms) for(auto& [other,player]:r.players)
        if(other->state==ENET_PEER_STATE_CONNECTED && social_state[player->user_id()].radio) receivers.push_back({other,player});
    if(receivers.size()>reached) {
        std::shuffle(receivers.begin(),receivers.end(),room().game.rng);
        receivers.resize(reached);
    }
    const std::string label=kind=="SB"?"`5Super-Broadcast``":kind=="CB"?"`#Custom Broadcast to "+people+"``":"Broadcast";
    const auto shown=jammer_active(226)?std::string("`4JAMMED!``"):travel::world();
    // DoBroadcast @00535e98: a stealth muted broadcast costs the same but only its sender sees it.
    const bool muted=(!staff && swear::nasty(text)) || looks_like_bot(text);
    if(muted) receivers.assign(1,{peer,&s});
    const auto line="`w** "+label+" from `$"+s.name+"`` (in `$"+shown+"``) ** :`` `#"+(muted?text:swear::filter(text))+"``";
    for(auto& [other,player]:receivers) {
        say(other,line);
        if(kind!="BC") sound(other,"audio/beep.wav");
        if(!muted) social_state[player->user_id()].broadcast_world=travel::world();
    }
    say(peer,">> "+label+" sent. Used `$"+gems+" Gems``. (`$"+std::to_string(s.mock_gems)+"`` left)``");
}

// --- 7 health, death and respawn ----------------------------------------------
struct Health { float damage=0; uint64_t last=0; uint64_t busy_until=0; unsigned deaths=0; };
inline std::map<const Session*,Health> health;
inline bool busy(const Session& s) { const auto h=health.find(&s); return h!=health.end() && now()<h->second.busy_until; }
// OnDamage @0052e670: returns true when the hit kills.
inline bool damage(Session& s,float amount) {
    auto& h=health[&s];
    const auto t=now();
    if(h.last+3000<t) h.damage=0;
    h.damage+=amount; h.last=t;
    return 1.f-h.damage/health_pool<=0.f;
}
inline float health_left(const Session& s) { return 1.f-health[&s].damage/health_pool; } // GetHealthPercent
inline void died(Session& s) {
    auto& h=health[&s];
    h.busy_until=now()+2600; h.damage=0; ++h.deaths;
}
// GetRespawnPos @0051a5b0: the checkpoint must still be a checkpoint.
inline unsigned respawn_tile(const Session& s) {
    const auto& game=room().game;
    if(s.checkpoint<game.foreground.size()) {
        const auto id=game.foreground[s.checkpoint];
        const bool checkpoint=id==1912 || id==3806 || (id<game.item_actions.size() && game.item_actions[id]==27);
        if(checkpoint || id==6) return s.checkpoint;
    }
    return unsigned(game.main_door());
}

// --- 2 movement checks (HandleClientPacket @005b9050) ----------------------------
struct Motion { float x=-1, y=-1; };
inline std::map<const Session*,Motion> motion;
// Returns "" to accept, or the reason for rejecting the packet.
inline std::string check_move(const Session& s,float x,float y,float vx,float vy) {
    if(std::isnan(vx) || std::isnan(vy) || std::isnan(x) || std::isnan(y)) return "NAN";
    if(std::abs(vx)>9000 || std::abs(vy)>9000) return "Illegal speed";            // ban_movement_speeds_this_high
    auto& m=motion[&s];
    if(m.x>=0 && std::hypot(x-m.x,y-m.y)>700) return "moved too far";               // max_world_pixels_per_movement_to_punish
    m.x=x; m.y=y;
    return "";
}
inline void reset_motion(const Session& s) { motion.erase(&s); }
inline void forget(const Session& s);

// CanPunchAgain @00518db0 / ResetLastPunchTimeToNow(150): one punch per 150 ms.
inline std::map<const Session*,uint64_t> next_punch;
inline bool can_punch_again(const Session& s,bool fist) {
    if(!fist) return true;
    auto& next=next_punch[&s];
    const auto t=now();
    if(t<=next) return false;
    next=t+150;
    return true;
}
// HandleObjectActivateRequest: pickups within max_distance_to_use_tile (10 tiles).
inline bool pickup_in_reach(const Session& s,const gameplay::World& game,uint32_t uid) {
    const auto drop=game.drops.find(uid);
    if(drop==game.drops.end()) return true; // the world reports the unknown UID itself
    const float dx=(drop->second.x+8)-(s.x+10), dy=(drop->second.y+8)-(s.y+15);
    return std::hypot(dx,dy)/32.f<=10.5f;
}
// --- 5.3 SendExitMenuRequest @00594ab0 -------------------------------------
inline std::map<uint32_t,std::deque<std::string>> recent;
inline void forget(const Session& s) { chat_state.erase(&s); health.erase(&s); motion.erase(&s); next_punch.erase(&s); }
inline void visited(const Session& s,const std::string& name) {
    auto& list=recent[s.user_id()];
    list.erase(std::remove(list.begin(),list.end(),name),list.end());
    list.push_front(name);
    while(list.size()>7) list.pop_back();
}
}
