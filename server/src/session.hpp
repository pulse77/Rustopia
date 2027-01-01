#pragma once

enum class Phase { hello, blocked, accepted, items_sent, menu, map_sent, inventory_sent, world };
static std::string phase_name(Phase phase) {
    switch(phase) {
        case Phase::hello: return "HELLO";
        case Phase::blocked: return "BLOCKED";
        case Phase::accepted: return "ACCEPTANCE_SENT";
        case Phase::items_sent: return "ITEMS_SENT";
        case Phase::menu: return "WORLD_MENU_SENT";
        case Phase::map_sent: return "MAP_ONLY_SENT";
        case Phase::inventory_sent: return "MAP_AND_INVENTORY_SENT";
        case Phase::world: return "WORLD_AND_SPAWN_SENT";
    }
    return "UNKNOWN";
}
#include <set>
#include "player_progress.hpp"
struct Session {
    uint8_t jump_mods=0;
    uint32_t character_flags=0;
    int edit_door=-1;
    unsigned edit_revision=0;
    unsigned checkpoint=2450;
    bool adventure=false, starter=false;
    uint16_t clothing[9]={0,0,370};
    uint32_t skin=2190853119u;
    std::set<unsigned> ignored, friends;
    unsigned mock_gems=25;
    unsigned level=1, xp=0;
    std::string world_name;
    Phase phase=Phase::hello;
    std::string name="Guest", country="us";
    std::string grow_id;
    uint32_t id=1, account_id=0, transfers=0;
    bool activity=false, edit_warning=false;
    gameplay::Inventory inventory{0,{},16};
    PlayerProgress progress;
    float x=1600,y=768;
    wire::Bytes movement;
    uint64_t respawn_at=0;
    // Guest identity is server assigned. Never derive permissions from packet actor fields.
    uint32_t user_id() const { return account_id ? account_id : id; }
    int lock_edit_index=-1;
};
#include "world_registry.hpp"
#include "world_balance.hpp"
#include "player_store.hpp"
static std::set<uint32_t> online_accounts;
struct GrowAccount { std::string name, password; uint32_t user_id; };
static std::map<std::string,GrowAccount> grow_accounts; // Process-local fixture state; intentionally not saved.

static std::string grow_key(const std::string& name) {
    std::string key=name;
    for(char& c:key) c=char(std::tolower(static_cast<unsigned char>(c)));
    return key;
}
static bool valid_grow_name(const std::string& name) {
    return name.size()>=3 && name.size()<=18
        && std::all_of(name.begin(),name.end(),[](unsigned char c) {
            return (c>='a'&&c<='z')||(c>='A'&&c<='Z')||(c>='0'&&c<='9');
        });
}
static bool valid_grow_password(const std::string& password) {
    return !password.empty() && password.size()<=64
        && std::all_of(password.begin(),password.end(),[](unsigned char c) { return c>=0x20 && c<=0x7e && c!='|'; });
}
static bool register_grow_account(const std::string& name,const std::string& password,uint32_t& user_id) {
    if(!valid_grow_name(name)||!valid_grow_password(password)) return false;
    const auto key=grow_key(name);
    if(grow_accounts.count(key)) return false;
    user_id=worlds.allocate_id();
    grow_accounts.emplace(key,GrowAccount{name,password,user_id});
    return true;
}
static const GrowAccount* authenticate_grow_account(const std::string& name,const std::string& password) {
    if(!valid_grow_name(name)||!valid_grow_password(password)) return nullptr;
    const auto found=grow_accounts.find(grow_key(name));
    return found!=grow_accounts.end() && found->second.password==password ? &found->second : nullptr;
}
static std::vector<uint8_t> clothing_slots;

static void transition(ENetPeer* peer, Session& s, Phase next, const std::string& reason) {
    log("STATE " + endpoint(peer) + " " + phase_name(s.phase) + " -> " + phase_name(next) + " " + reason);
    s.phase=next;
}
static void say(ENetPeer* peer,const std::string& text) {
    if(!send_text(peer,3,"action|log\nmsg|"+text+"\n")) throw std::runtime_error("text send failed");
    log("TX type=3 action|log msg="+printable(text));
}
static void call(ENetPeer* peer,const std::vector<wire::Variant>& args) {
    auto packet=wire::update(1,wire::variants(args)); send_bytes(peer,packet);
    log("TX type=4 subtype=1 callback="+printable(args[0].text)+" variants="+std::to_string(args.size())
        +" bytes="+std::to_string(packet.size())+"");
}
static void call_target(ENetPeer* peer,uint32_t id,const std::vector<wire::Variant>& args) {
    send_bytes(peer,wire::update(1,wire::variants(args),int32_t(id),0));
}
static void broadcast_target(uint32_t id,const std::vector<wire::Variant>& args) {
    for(const auto& player:room().players) if(player.first->state==ENET_PEER_STATE_CONNECTED) call_target(player.first,id,args);
}
constexpr uint16_t super_supporter_stat=1008; // PlayerProgress::stats, see supporter.hpp
static bool is_supporter(const Session& s) { return s.progress.achievements[30]==-2; }                          // GameClient::IsGameSupporter @00517010
static bool super_supporter(const Session& s) { return s.progress.stats.count(super_supporter_stat)!=0; } // IsSGameSupporter @00517020
// SendGemsAmountToClient @00534540: balance, no animation, supporter, (second of the day, super supporter, 0).
static void send_gems(ENetPeer* peer,const Session& s) {
    const auto now=std::time(nullptr);
    const auto* t=std::localtime(&now);
    call(peer,{wire::Variant::str("OnSetBux"),wire::Variant::uint(s.mock_gems),wire::Variant::sint(0),wire::Variant::sint(is_supporter(s)),
        wire::Variant::vec3(float(t->tm_hour*3600+t->tm_min*60+t->tm_sec),super_supporter(s)?1.f:0.f,0)});
}
static void on_death(Session& s);
static unsigned respawn_tile_of(const Session& s);
// OnDeath @0052e140 -> OnDeathSpike @0052de60: position and unfreeze after
// 2000 ms, teleport sound at 2020 ms, busy for 2600 ms.
static void begin_death(Session& s,const std::string& reason,uint64_t now=gameplay::World::clock_ms()) {
    if(s.respawn_at) return;
    s.respawn_at=now+2000;
    on_death(s);
    broadcast_target(s.id,{wire::Variant::str("OnSetFreezeState"),wire::Variant::sint(2)});
    broadcast_target(s.id,{wire::Variant::str("OnKilled")});
    log("DEATH id="+std::to_string(s.id)+" reason="+reason);
}
static void tick_respawns(uint64_t now=gameplay::World::clock_ms()) {
    if(room().kickall_at && now>=room().kickall_at) {
        room().kickall_at=0;
        const auto door=room().game.main_door();
        const auto lock=room().game.world_lock();
        for(const auto& [other,player]:room().players) {
            if(other->state!=ENET_PEER_STATE_CONNECTED) continue;
            say(other,"`4(KICKALL ACTIVATED!)``");
            if(lock && room().game.can_edit(*lock,player->user_id())) continue;
            player->x=float(door%100*32); player->y=float(door/100*32); player->movement.clear();
            broadcast_target(player->id,{wire::Variant::str("OnSetPos"),wire::Variant::vec2(player->x,player->y)});
        }
    }
    for(const auto& player:room().players) {
        auto& s=*player.second;
        if(s.respawn_at && now>=s.respawn_at) {
            const auto tile=respawn_tile_of(s);
            s.x=float(tile%100*32); s.y=float(tile/100*32); s.movement.clear();
            broadcast_target(s.id,{wire::Variant::str("OnSetPos"),wire::Variant::vec2(s.x,s.y)});
            for(const auto& other:room().players) if(other.first->state==ENET_PEER_STATE_CONNECTED)
                send_bytes(other.first,wire::update(1,wire::variants({wire::Variant::str("OnPlayPositioned"),
                    wire::Variant::str("audio/teleport.wav")}),int32_t(s.id),20));
            broadcast_target(s.id,{wire::Variant::str("OnSetFreezeState"),wire::Variant::sint(0)});
            s.respawn_at=0;
            log("RESPAWN id="+std::to_string(s.id));
        }
    }
}
static std::string safe_name(const std::string& input) {
    std::string out;
    for(unsigned char c:input) if((c>='a'&&c<='z')||(c>='A'&&c<='Z')||(c>='0'&&c<='9')) {
        if(out.size()==18) break;
        out+=char(c);
    }
    return out.empty()?"Guest":out;
}
static std::string field(const std::map<std::string,std::string>& f,const std::string& key) {
    auto i=f.find(key); return i==f.end()?"":i->second;
}
static void refresh_equipment(Session& s);
static std::string lock_offer_button(const Session& s);
static void announce_leave(const Session& s);
static std::vector<std::string> session_rules_recent(const Session& s);
namespace progress { inline void on_join(ENetPeer* peer,Session& s); }
// Side-system hooks (side_systems.hpp).
static bool side_join_filter(ENetPeer*,Session&,std::string&);
static bool growch_join(ENetPeer*,Session&,std::string&);
static void growch_on_load();
static bool growch_command(ENetPeer*,Session&,const std::string&);
static void growch_on_enter(ENetPeer*);
static bool side_forced_world(const Session&,const std::string&);
static void side_on_enter(ENetPeer*,Session&);
static void side_on_leave(ENetPeer*,Session&);
// Tile-family hooks (tile_families.hpp).
static void families_on_enter(ENetPeer*,Session&);
static void families_on_leave(ENetPeer*,Session&);
namespace challenge_timer { inline void left(const Session&); }
static void displays_on_leave(Session&);
static void machines_on_enter(ENetPeer*,Session&);
static void machines_on_leave(Session&);
static void families_camera_drop(const Session&,unsigned,unsigned);
static void side_on_death(Session&);
static bool side_use_door(ENetPeer*,Session&,unsigned);
static void side_npc_input(Session&,uint8_t,uint8_t,float,float,float,float);
static void side_harvested(size_t);
static void side_emoted(const Session&,const std::string&);
static void side_player_hit(ENetPeer*,Session&,uint32_t attacker);      // game packet 0x17
static int side_respawn_tile(const Session&);
static void side_pet_input(Session&,uint8_t event,uint32_t battle,uint32_t net_id,uint32_t action); // game packet 0x21
static std::string side_wrench_extra(const Session&,const Session&);
static int side_active_holiday();                                       // ActiveHoliday @0073be80
static std::string side_self_buttons(const Session&);                   // own wrench menu, OnRequestPlayerPopUpDialog @0062bc70
static std::string side_self_lines(const Session&);
static void side_world_select(ENetPeer*,Session&);
static void side_play_music(ENetPeer*,Session&,int x,int y);             // punching with an instrument
static bool side_blocked(ENetPeer*,Session&,uint32_t item,int x,int y);  // no line of sight, or a banned pickup
static bool side_quiet_punch(size_t);
static std::string side_chat_filter(const Session&,const std::string&);
#include "modern_trade.hpp"
static void transfer(ENetPeer*,Session&,std::string,std::string);
#include "character_state.hpp"
#include "modern_social.hpp"
#include "lock_access.hpp"
static std::string lock_offer_button(const Session& s) { return lock_access::accept_button(s); }
#include "swear_filter.hpp"
#include "session_rules.hpp"
static void announce_leave(const Session& s) { session_rules::left(s); }
static std::vector<std::string> session_rules_recent(const Session& s) {
    const auto& list=session_rules::recent[s.user_id()];
    return {list.begin(),list.end()};
}
static void on_death(Session& s) {
    session_rules::died(s);
    side_on_death(s);
    for(const auto& [other,player]:room().players) if(player==&s) modern_trade::finish(other,"Can't trade with a corpse!");
}
static unsigned respawn_tile_of(const Session& s) { const int o=side_respawn_tile(s); return o>=0?unsigned(o):session_rules::respawn_tile(s); }
static void refresh_equipment(Session& s) {
    bool changed=false;
    for(auto& id:s.clothing) if(id && !s.inventory.quantity(id)) { id=0; changed=true; }
    if(s.progress.artifact && !s.inventory.quantity(s.progress.artifact)) { s.progress.artifact=0; changed=true; } // ModItemNetworked @0054d1b0
    if(changed) for(auto& entry:room().players) social::appearance(entry.first,s);
}
static void leave_players(ENetPeer* peer) {
    modern_trade::finish(peer,"Trade canceled. Player left.",true);
    auto found=room().players.find(peer);
    if(found==room().players.end()) return;
    side_on_leave(peer,*found->second);
    families_on_leave(peer,*found->second);
    displays_on_leave(*found->second);
    machines_on_leave(*found->second);
    challenge_timer::left(*found->second);
    auto id=found->second->id;
    found->second->world_name.clear();
    const auto* leaving=found->second;
    room().players.erase(found);
    travel::population[travel::world()]=room().players.size();
    announce_leave(*leaving);
    social::refresh_monitors(); // Remove before broadcasting; session may be destroyed next.
    for(const auto& player:room().players)
        if(player.first->state==ENET_PEER_STATE_CONNECTED)
            call(player.first,{wire::Variant::str("OnRemove"),wire::Variant::str("netID|"+std::to_string(id)+"\n")});
    log("PLAYER_LEAVE id="+std::to_string(id)+" remaining="+std::to_string(room().players.size()));
}
namespace legendary { inline std::string shown_name(const Session& s); }
static std::string spawn_record(const Session& s,const std::string& type) {
    return "spawn|avatar\nnetID|"+std::to_string(s.id)+"\nuserID|"+std::to_string(s.user_id())
        +"\nname|"+legendary::shown_name(s)+"\ncountry|"+s.country
        +"\nposXY|"+std::to_string(s.x)+"|"+std::to_string(s.y)+"\ntype|"+type
        +"\ninvis|0\nmstate|0\nsmstate|0\ncolrect|0|0|20|30\n";
}
static wire::Bytes player_snapshot(const Session& s) {
    auto b=s.movement.empty()?wire::update(0,{},int32_t(s.id),0):s.movement;
    wire::put32(b,8,s.id);
    // Initial state at the current location; do not replay transient actions to late joiners.
    wire::put32(b,16,(wire::at32(b.data()+16)&0x30u)|4u);
    wire::put_float(b,28,s.x); wire::put_float(b,32,s.y);
    return b;
}
static void world_menu(ENetPeer* peer,Session& s) {
    s.lock_edit_index=-1;
    leave_players(peer);
    call(peer,{wire::Variant::str("OnRequestWorldSelectMenu"),
        wire::Variant::str(travel::menu("",session_rules_recent(s)))});
    transition(peer,s,Phase::menu,"world selector");
    s.activity=false; s.edit_warning=false;
    side_world_select(peer,s);
}
// Features the 5.63 client may use: base64 of a count byte, then that many ids. Ids it is not
// told about stay locked. Without id 6 it refuses Exit World (0x140789ef0) and every door
// (OnUseDoor 0x1405165d0) with "You must complete the tutorial first!". Live servers send the
// list once per login, after the world menu; captured lists hold 15 to 17 of the ids 1..17.
constexpr const char* feature_flags="EQECAwQFBgcICQoLDA0ODxAR"; // 17 ids: 1..17
static void send_feature_flags(ENetPeer* peer) {
    call(peer,{wire::Variant::str("OnSetFeatureEnableFlags"),wire::Variant::str(feature_flags)});
}
static void transfer(ENetPeer* peer,Session& s,std::string name,std::string door) {
    if(name=="EXIT") { world_menu(peer,s); return; }
    if(!growch_join(peer,s,name)) return;
    const auto requested=name;
    if(!side_join_filter(peer,s,name)) return;
    // A curse sends the player to HELL (EnterLocalWorld): no player entry checks.
    const bool redirected=name!=requested || side_forced_world(s,name);
    const bool existed=travel::population.count(name) || worlds.rooms.count(name);
    if(!redirected && !travel::minimum_level(name)) if(const auto problem=session_rules::entry_problem(s,name); !problem.empty()) {
        say(peer,problem);
        call(peer,{wire::Variant::str("OnFailedToEnterWorld")});
        if(s.phase!=Phase::world) world_menu(peer,s);
        return;
    }
    if(!worlds.prepare(name)) {
        auto level=travel::minimum_level(name);
        say(peer,level?"Requires level "+std::to_string(level):"Invalid world name or server world limit reached.");
        call(peer,{wire::Variant::str("OnFailedToEnterWorld")});
        world_menu(peer,s);
        return;
    }
    if(auto& bans=worlds.rooms.at(name).bans; bans.count(int32_t(s.user_id()))) {
        if(bans[int32_t(s.user_id())]>gameplay::World::clock_ms()) {
            say(peer,"`4Oh no!`` You've been banned from that world by its owner!  Try again later after the world ban wears off.");
            call(peer,{wire::Variant::str("OnFailedToEnterWorld")});
            world_menu(peer,s);
            return;
        }
        bans.erase(int32_t(s.user_id()));
    }
    if(s.level<worlds.rooms.at(name).game.min_level) {
        say(peer,"Requires level "+std::to_string(worlds.rooms.at(name).game.min_level));
        call(peer,{wire::Variant::str("OnFailedToEnterWorld")});
        world_menu(peer,s);
        return;
    }
    leave_players(peer);
    worlds.select(name);
    growch_on_load();
    session_rules::count_creation(s,name,existed);
    session_rules::visited(s,name);
    session_rules::reset_motion(s);
    s.world_name=name;
    s.edit_door=s.lock_edit_index=-1;
    room().dirty=true;
    s.respawn_at=0;
    s.checkpoint=unsigned(room().game.main_door()); s.adventure=false;
    if(!s.starter) {
        s.starter=true;
        s.inventory.add(2,20); s.inventory.add(5,4); s.inventory.add(15,4); s.inventory.add(370,1); s.inventory.add(3,4); s.inventory.add(11,4);
    }
    if(!room().initialized && name=="TEST") {
        room().specials={{2446,{"Portal","","",0,0,true}}, {2452,{"modern559 fixture sign","",""}}};
        for(int idx:{2446,2454}) {
            wire::Writer door(64); door.u8(1); door.str16(idx==2446?"Portal":"Adventure"); door.u8(0);
            room().game.foreground[idx]=idx==2446?12:1682;
            room().game.fixture_tiles[idx]={1,0,door.data};
        }
        room().game.foreground[2455]=410;
        room().game.foreground[2456]=4722;
        room().game.fixture_tiles[2456]={1,0,{58}};
        room().game.foreground[2453]=696;
        room().game.fixture_tiles[2453]={0x60,0,{}};
        room().game.set_lock(2449,9640,int32_t(s.user_id()));
        wire::Writer sign(64); sign.u8(2); sign.str16("modern559 fixture sign"); sign.u32(UINT32_MAX);
        room().game.foreground[2452]=20; room().game.fixture_tiles[2452]={0x11,0,sign.data};
    }
    s.movement.clear();
    room().initialized=true;
    s.x=float(s.checkpoint%100*32); s.y=float(s.checkpoint/100*32);
    if(!door.empty()) {
        for(const auto& [index,info]:room().specials) {
            if(info.id==door && social::door_item(room().game.foreground[index])) {
                s.x=float(index%100*32); s.y=float(index/100*32); break;
            }
        }
    }
    send_bytes(peer,wire::map_packet(room().game.serialize(),uint32_t(gameplay::World::clock_ms())));
    if(name=="TEST") {
        // Synthetic subtype-34 snapshot followed by a new endpoint pair for track 0.
        wire::Writer track(64); track.u8(1); track.u8(1); track.u8(0);
        for(float v:{1500.f,650.f,1550.f,660.f,0.f,0.f,30.f}) track.f32(v);
        send_bytes(peer,wire::update(34,track.data,0,0));
        auto segment=wire::update(34,{},0,0); segment[5]=1; segment[7]=3;
        wire::Writer points(32);
        for(float v:{1550.f,660.f,1500.f,650.f,30.f}) points.f32(v);
        std::copy(points.data.begin(),points.data.end(),segment.begin()+28);
        send_bytes(peer,segment);
    }
    send_gems(peer,s);
    auto inv=wire::update(9,s.inventory.serialize()); send_bytes(peer,inv);
    call(peer,{wire::Variant::str("OnSpawn"),wire::Variant::str(spawn_record(s,"local"))});
    for(const auto& player:room().players) {
        if(player.first==peer || player.first->state!=ENET_PEER_STATE_CONNECTED) continue;
        call(peer,{wire::Variant::str("OnSpawn"),wire::Variant::str(spawn_record(*player.second,"remote"))});
        send_bytes(peer,player_snapshot(*player.second)); social::appearance(peer,*player.second);
        if(player.second->respawn_at) {
            call_target(peer,player.second->id,{wire::Variant::str("OnSetFreezeState"),wire::Variant::sint(2)});
            call_target(peer,player.second->id,{wire::Variant::str("OnKilled")});
        }
        call(player.first,{wire::Variant::str("OnSpawn"),wire::Variant::str(spawn_record(s,"remote"))});
        send_bytes(player.first,player_snapshot(s)); social::appearance(player.first,s);
    }
    transition(peer,s,Phase::world,"queued map, inventory and local avatar; client rendering unconfirmed");
    room().players[peer]=&s;
    travel::population[name]=room().players.size();
    social::appearance(peer,s);
    social::refresh_monitors();
    session_rules::entered(peer,s);
    if(travel::world()=="BUYWINGS") call(peer,{wire::Variant::str("OnConsoleMessage"),
        wire::Variant::str("World `wBUYWINGS `0[```9Trade``, `2NOPUNCH``, `2IMMUNE``, `2NOWAR``, `2ANTIGRAVITY```0]`` `` entered.")});
    progress::on_join(peer,s);
    side_on_enter(peer,s);
    growch_on_enter(peer);
    families_on_enter(peer,s);
    machines_on_enter(peer,s);
    log("PLAYER_JOIN id="+std::to_string(s.id)+" players="+std::to_string(room().players.size()));
}
static bool lock_reach(const Session& s,int x,int y) {
    return x*32.+32.>s.x-64. && x*32.<s.x+20.+64.
        && y*32.+32.>s.y-64. && y*32.<s.y+30.+64.;
}
static bool lock_wrench(ENetPeer* peer,Session& s,int x,int y) {
    s.lock_edit_index=-1;
    if(x<0 || x>=100 || y<0 || y>=60 || !lock_reach(s,x,y)) return false;
    return lock_access::wrench(peer,s,size_t(y*100+x));
}
static bool lock_dialog(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& fields) {
    if(s.phase!=Phase::world || field(fields,"action")!="dialog_return" || field(fields,"dialog_name")!="world_lock_edit") return false;
    const auto index=s.lock_edit_index; s.lock_edit_index=-1;
    const auto lock=index>=0?room().game.lock_at(size_t(index)):std::optional<gameplay::World::Lock>{};
    auto matches=[](const std::string& value,int n) {const auto text=std::to_string(n); return value==text || value==text+"|";};
    const auto public_value=field(fields,"public"),input=field(fields,"access");
    if(s.phase!=Phase::world || s.respawn_at || !lock || lock->owner!=int32_t(s.user_id())
        || !matches(field(fields,"tilex"),index%100) || !matches(field(fields,"tiley"),index/100)
        || !lock_reach(s,index%100,index/100) || (public_value!="0" && public_value!="1") || input.size()>1408
        || (!input.empty() && input.back()==',')) {
        say(peer,"Lock change rejected."); return true;
    }
    std::vector<int32_t> access;
    std::istringstream stream(input); std::string part;
    while(std::getline(stream,part,',')) {
        if(part.empty() || part.size()>10 || access.size()>=128
            || !std::all_of(part.begin(),part.end(),[](unsigned char c){return c>='0' && c<='9';})) {
            say(peer,"Enter valid positive user IDs separated by commas.");return true;
        }
        uint64_t number=0; for(const auto c:part) number=number*10+unsigned(c-'0');
        if(number==0 || number>INT32_MAX) {say(peer,"Invalid access user ID.");return true;}
        const auto user=int32_t(number);
        if(std::find(access.begin(),access.end(),user)==access.end()) access.push_back(user);
    }
    room().game.set_lock(size_t(index),room().game.foreground[index],lock->owner,access,public_value=="1");
    const auto update=room().game.lock_update(size_t(index));
    for(const auto& player:room().players) if(player.first->state==ENET_PEER_STATE_CONNECTED) send_bytes(player.first,update);
    say(peer,"World permissions updated."); log("WORLD_PERMISSIONS saved owner="+std::to_string(lock->owner));
    return true;
}
static void set_grow_id(ENetPeer* peer,Session& s,const GrowAccount& account) {
    s.grow_id=account.name;
    s.name=account.name;
    s.account_id=account.user_id;
    call(peer,{wire::Variant::str("SetHasGrowID"),wire::Variant::sint(1),
        wire::Variant::str(account.name)});
    // The user is already in-world when creating an account. Update every
    // connected view, including this player's own avatar, with the account name.
    for(const auto& player:room().players) if(player.first->state==ENET_PEER_STATE_CONNECTED)
        call_target(player.first,s.id,{wire::Variant::str("OnNameChanged"),wire::Variant::str(legendary::shown_name(s))});
}
static void grow_id_form(ENetPeer* peer) {
    call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str(
        "set_default_color|`o\nadd_label|big|Create a GrowID|center|\n"
        "add_textbox|Choose a GrowID and password for this local test server. Accounts stay in memory until the server stops.|left|\n"
        "add_text_input|logon|GrowID||18|\n"
        "add_text_input_password|password|Password||64|\n"
        "add_text_input_password|verify|Verify password||64|\n"
        "add_quick_exit|\nend_dialog|growid_create|Cancel|Create|\n")});
}
static bool grow_id_dialog(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& fields) {
    if(field(fields,"action")!="dialog_return" || field(fields,"dialog_name")!="growid_create") return false;
    if(s.account_id || s.phase!=Phase::world || (!field(fields,"buttonClicked").empty() && field(fields,"buttonClicked")!="Create")) {
        say(peer,"GrowID creation was cancelled."); return true;
    }
    const auto name=field(fields,"logon"),password=field(fields,"password"),verify=field(fields,"verify");
    if(!valid_grow_name(name)) { say(peer,"GrowID must use 3 to 18 letters or numbers."); return true; }
    if(!valid_grow_password(password)) { say(peer,"Password must use 1 to 64 printable characters."); return true; }
    if(password!=verify) { say(peer,"The passwords do not match."); return true; }
    uint32_t user_id=0;
    if(!register_grow_account(name,password,user_id)) { say(peer,"That GrowID is already taken."); return true; }
    const auto& account=grow_accounts.at(grow_key(name));
    set_grow_id(peer,s,account);
    say(peer,"GrowID created. It is stored in memory until this server stops.");
    log("GROWID_CREATE name="+printable(account.name)+" user_id="+std::to_string(account.user_id)+" storage=in-memory");
    return true;
}
namespace life_goals {
inline void earn(ENetPeer*,Session&,unsigned,int64_t);
inline bool jim_call(int);
inline void open_number(ENetPeer*,Session&,int,int,int);
}
namespace quests { inline void epic(ENetPeer*,Session&,int); inline void bought(ENetPeer*,Session&,const std::string&); }
#include "side_systems.hpp"
#include "commands.hpp"
#include "progress.hpp"
#include "dialogs.hpp"
#include "consumable_items.hpp"
#include "challenge_timer.hpp"
#include "growch.hpp"
#include "item_effects.hpp"
#include "seasonal_systems.hpp"
#include "persistence.hpp"
static void handle_text(ENetPeer* peer,Session& s,const Options& options,const wire::Items& items,
                        uint32_t type,const std::map<std::string,std::string>& f,
                        const std::vector<std::string>& trade_items) {
    if(progress::handle_text(peer,s,f)) return;
    if(dialogs::handle_text(peer,s,items,f)) return;
    if(modern_trade::handle(peer,s,f,trade_items)) return;
    if(lock_access::handle(peer,s,f)) return;
    if(side::handle_text(peer,s,f)) return;
    if(social::handle(peer,s,f)) return;
    // OnDeathSpike busy window blocks drop and trash (OnDropItem @0054ddb0).
    if(s.phase==Phase::world && (field(f,"action")=="trash" || field(f,"action")=="drop") && session_rules::busy(s)) {
        say(peer,"You can't drop items right now."); return;
    }
    if(s.phase==Phase::world && (field(f,"action")=="trash" || field(f,"action")=="drop")) {
        auto id=field(f,"itemID"); if(id.empty() && field(f,"").rfind("itemID|",0)==0) id=field(f,"").substr(7);
        const auto action=field(f,"action");
        call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str("add_label|big|Synthetic "+action+"|left|\nadd_text_input|count|Count|1|5|\nembed_data|itemID|"+id+"\nend_dialog|"+action+"_item|Cancel|OK|\n")}); return;
    }
    if(s.phase==Phase::world && field(f,"action")=="dialog_return" && (field(f,"dialog_name")=="drop_item" || field(f,"dialog_name")=="trash_item")) {
        auto id=field(f,"itemID"); if(!id.empty() && id.back()=='|') id.pop_back();
        auto cmd=field(f,"dialog_name")=="drop_item"?"/drop ":"/trash ";
        auto result=room().game.command(cmd+id+" "+field(f,"count"),s.inventory,items.count,s.x+8,s.y+8,items.names,int32_t(s.user_id()));
        for(const auto& packet:result.packets) for(auto& player:room().players) send_bytes(player.first,packet);
        if(result.inventory_changed) { refresh_equipment(s); send_bytes(peer,wire::update(9,s.inventory.serialize())); }
        say(peer,result.event); progress::after_result(peer,s,result); return;
    }
    if(s.phase==Phase::world && field(f,"action")=="wrench") {
        social::self_menu(peer,s); return;
    }
    { const auto action=field(f,"action");
    if(s.phase==Phase::world && action=="dialog_return" && field(f,"dialog_name")=="boombox_edit") {
        if(room().game.foreground[2453]!=696 || !room().game.can_edit(2453,s.user_id()) || !lock_reach(s,53,24)) return;
        // Only the both-off response is confirmed. Other bit assignments are mock policy.
        const bool pub=field(f,"checkbox_public")=="1", quiet=field(f,"checkbox_silence")=="1";
        room().game.fixture_tiles[2453].flags=uint16_t(0x60|(pub?0x80:0)|(quiet?0x200:0));
        for(auto& player:room().players) send_bytes(player.first,room().game.lock_update(2453));
        return;
    }
    if(action=="killstore") return;
    if(s.phase==Phase::world && action=="dialog_return" && field(f,"dialog_name")=="popup"
       && field(f,"buttonClicked")=="seed_diary_customization") {
        call(peer,{wire::Variant::str("OnDialogRequestRML"),wire::Variant::str("show_seed_diary_ui")}); return;
    }
    if(s.phase==Phase::world && action=="complete_seeddiary_tutorial") {
        say(peer,"Fixture seed diary tutorial completed."); return;
    }
    if(s.phase==Phase::world && action=="friends") {
        call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str("add_button|showfriend|Friends|noflags|0|0|\nend_dialog|socialportal|Close||\n")}); return;
    }
    if(s.phase==Phase::world && action=="dialog_return" && field(f,"dialog_name")=="socialportal") {
        std::string list;
        for(const auto& [name,other]:worlds.rooms) for(const auto& entry:other.players) if(s.friends.count(entry.second->id))
            list+="add_textbox|"+safe_name(entry.second->name)+"|left|\n";
        social::dialog(peer,(list.empty()?"add_label|big|No fixture friends|left|\n":list)+"end_dialog|friends|Close||\n"); return;
    }
    }
    if(lock_dialog(peer,s,f)) return;
    if(grow_id_dialog(peer,s,f)) return;
    bool login=f.count("requestedName") || f.count("tankIDName") || f.count("ltoken");
    if(login) {
        if(s.phase!=Phase::hello) { log("UNEXPECTED duplicate login state="+phase_name(s.phase)); return; }
        log("LOGIN candidate detected; game_version="+printable(field(f,"game_version"))
            +" client_protocol="+printable(field(f,"protocol")));
        // Token-only login omits game_version on the revised client.
        const auto version=field(f,"game_version");
        const bool known_version=version=="5.63" || (f.count("ltoken") && version.empty());
        // The original 5.63 Windows client says protocol 230. Its web token comes from the
        // local mock page and names no account, so it is always a guest here.
        const bool native=field(f,"protocol")=="230" && known_version;
        if(native && f.count("ltoken")) {
            // lmode must stay below 2: ConnectOnLogonAccepted (5.63 0x140b04aa0) loads items.dat
            // only then, and a freshly started client crashes on its first tile without it.
            call(peer,{wire::Variant::str("OnSendToServer"),wire::Variant::sint(options.port),
                wire::Variant::sint(0),wire::Variant::sint(1),wire::Variant::str("127.0.0.1||-1"),
                wire::Variant::sint(1),wire::Variant::str("Guest")});
            transition(peer,s,Phase::blocked,"native token login redirected");
            return;
        }
        if(!native && (field(f,"protocol")!="228" || !known_version)) {
            say(peer,"Select the 5.63 private client profile (protocol 228).");
            send_text(peer,3,"action|logon_fail\n");
            transition(peer,s,Phase::blocked,"unsupported protocol"); return;
        }
        const auto requested_id=native?std::string():field(f,"tankIDName");
        const auto password=native?std::string():field(f,"tankIDPass");
        const bool token_login=f.count("ltoken")!=0;
        std::string mock_account, mock_code, mock_message;
        if(token_login && !mock_auth_validate(field(f,"ltoken"), mock_account, mock_code, mock_message)) {
            say(peer, mock_message);
            send_text(peer,3,"action|logon_fail\n");
            transition(peer,s,Phase::blocked,"mock auth rejected: "+mock_code);
            return;
        }
        const GrowAccount* account=nullptr;
        if(!requested_id.empty()) {
            account=authenticate_grow_account(requested_id,password);
            if(!account) {
                say(peer,"GrowID or password is incorrect. Create an account on this server first.");
                transition(peer,s,Phase::blocked,"GrowID authentication failed"); return;
            }
        } else if(!password.empty()) {
            say(peer,"Choose a GrowID before entering a password.");
            transition(peer,s,Phase::blocked,"password without GrowID"); return;
        }
        if(items.bytes.empty()) {
            say(peer,"Login received. Missing compatible items.dat: start server with --items <path>.");
            transition(peer,s,Phase::blocked,"missing item data; acceptance not sent"); return;
        }
        if(token_login) {
            MockAuthAccount identity{};
            if(!mock_auth_account_by_name(mock_account,identity)) {
                send_text(peer,3,"action|logon_fail\n");
                transition(peer,s,Phase::blocked,"Unknown local account"); return;
            }
            if(online_accounts.count(identity.id)) {
                say(peer,"Already signed in on this server.");
                send_text(peer,3,"action|logon_fail\n");
                transition(peer,s,Phase::blocked,"duplicate account"); return;
            }
            s.account_id=identity.id;
            try { player_store::load(worlds.root,s,items.count); }
            catch(...) { s.account_id=0; throw; }
            online_accounts.insert(identity.id);
            s.name=s.grow_id=identity.name;
            consumable_effects::apply_rename(s);
        } else if(account) set_grow_id(peer,s,*account);
        else s.name=safe_name(field(f,"requestedName")); // empty (native) becomes Guest
        if(!side::login_allowed(peer,s)) {
            send_text(peer,3,"action|logon_fail\n");
            transition(peer,s,Phase::blocked,"banned"); return;
        }
        auto country=field(f,"country");
        if(country.size()==2 && std::all_of(country.begin(),country.end(),[](unsigned char c){return c>='a'&&c<='z';})) s.country=country;
        std::string cdn="127.0.0.1";
        if(options.http_port && options.http_port!=80) cdn+=":"+std::to_string(options.http_port);
        call(peer,{wire::Variant::str("OnSuperMainStartAcceptLogonHrdxs47254722215a"),wire::Variant::uint(items.checksum),
            wire::Variant::str(cdn),wire::Variant::str("/"),wire::Variant::str(""),
            // 5.63 140688050 reads the u16 item count of gameplay::Inventory::serialize only with bigBackpack=1.
            wire::Variant::str("proto="+std::to_string(options.server_protocol)+"|trade_price=1|bigBackpack=1|active_holiday="+std::to_string(side_active_holiday())+"|")});
        if(token_login) call(peer,{wire::Variant::str("SetHasGrowID"),wire::Variant::sint(1),wire::Variant::str(s.name)});
        transition(peer,s,Phase::accepted,std::string(s.account_id?"account":"guest")+" item-hash="+std::to_string(items.checksum));
        return;
    }
    const auto action=field(f,"action");
    if(action=="growid") {
        if(s.phase!=Phase::world) { say(peer,"Enter a world before creating a GrowID."); return; }
        if(!s.grow_id.empty()) { say(peer,"This player already has a GrowID."); return; }
        grow_id_form(peer); return;
    }
    if((action=="respawn" || action=="respawn_spike") && s.phase==Phase::world) {
        if(action=="respawn_spike") {
            const auto sx=field(f,"tileX"),sy=field(f,"tileY");
            auto digit=[](const std::string& value){return !value.empty() && value.size()<=3 && std::all_of(value.begin(),value.end(),[](unsigned char c){return c>='0'&&c<='9';});};
            if(!digit(sx)||!digit(sy)) {log("REJECT lethal coordinates");return;}
            const auto x=std::stoi(sx),y=std::stoi(sy);
            if(x>=100||y>=60) {log("REJECT lethal bounds");return;}
            const auto id=room().game.foreground[size_t(y*100+x)];
            if(id>=room().game.item_actions.size() || room().game.item_actions[id]!=6
                || x*32.+32.<=s.x-64. || x*32.>=s.x+20.+64. || y*32.+32.<=s.y-64. || y*32.>=s.y+30.+64.) {
                log("REJECT lethal tile/reach");return;
            }
            if(id==5274) room().game.crystal_deaths[size_t(y*100+x)]=gameplay::World::clock_ms();
        }
        begin_death(s,action); return;
    }
    if(action=="input") {
        if(s.phase!=Phase::world) { say(peer,"Enter a world before using chat commands."); return; }
        std::string text=field(f,"text");
        // Chat can encode its key as |text|message.
        if(text.empty() && field(f,"").rfind("text|",0)==0) text=field(f,"").substr(5);
        if(text.empty()) return;
        if(text.find('|')!=std::string::npos ||
           std::any_of(text.begin(),text.end(),[](unsigned char c){return c<32 || c==127;})) {
            say(peer,"Chat message contains invalid characters."); return;
        }
        if(text[0]!='/') text=side_chat_filter(s,text);
        if(text[0]=='/') {
            // Guest names are not credentials. Admin access is restricted to the
            // loopback peer; the listener itself is also bound to loopback.
            if(player_command(peer,s,text)) return;
            if(peer->address.host!=inet_addr("127.0.0.1")) { say(peer,"`4Unknown command.``  Enter `$/?`` for a list of valid commands."); return; }
            if(server_command(peer,s,text)) return;
            auto result=room().game.command(text,s.inventory,items.count,s.x+8,s.y+8,items.names,int32_t(s.user_id()));
            for(const auto& packet:result.packets) for(const auto& player:room().players)
                if(player.first->state==ENET_PEER_STATE_CONNECTED) send_bytes(player.first,packet);
            if(result.inventory_changed) { refresh_equipment(s); send_bytes(peer,wire::update(9,s.inventory.serialize())); }
            if(result.messages.empty()) say(peer,result.event);
            else for(const auto& message:result.messages) say(peer,message);
            progress::after_result(peer,s,result);
            log("COMMAND "+endpoint(peer)+" "+result.event);
        } else if(!mod_theater::chat(peer,s,text)) session_rules::chat(peer,s,text);
        return;
    }
    if(action=="quit") {
        leave_players(peer);
        transition(peer,s,Phase::blocked,"disconnecting");
        enet_peer_disconnect_later(peer,0); return;
    }
    if(s.phase==Phase::hello || s.phase==Phase::blocked) {
        log("UNEXPECTED pre-acceptance text type="+std::to_string(type)+" action="+printable(action)); return;
    }
    if(action=="refresh_item_data") {
        if(s.phase!=Phase::accepted && s.phase!=Phase::items_sent) {
            log("UNEXPECTED item refresh state="+phase_name(s.phase)); return;
        }
        if(++s.transfers>3) { say(peer,"Repeated item refresh: database compatibility failed. Check server log."); enet_peer_disconnect_later(peer,0); return; }
        send_bytes(peer,wire::update(16,items.bytes));
        log("TX type=4 subtype=16 raw-items bytes="+std::to_string(items.bytes.size())+" hash="+std::to_string(items.checksum)+"");
        transition(peer,s,Phase::items_sent,"refresh_item_data requested"); return;
    }
    if(action=="enter_game") {
        if(s.phase==Phase::accepted || s.phase==Phase::items_sent || s.phase==Phase::menu) {
            world_menu(peer,s); send_feature_flags(peer); return;
        }
    }
    if(action=="world_button" && s.phase==Phase::menu) {
        call(peer,{wire::Variant::str("OnRequestWorldSelectMenu"),
                   wire::Variant::str(travel::menu(field(f,"name")))});
        return;
    }
    if(action=="validate_world" && s.phase==Phase::menu) {
        const auto original=field(f,"name");
        auto name=original;
        for(char& c:name)c=char(std::toupper(static_cast<unsigned char>(c)));
        bool known=travel::population.count(name) || travel::minimum_level(name);
        send_text(peer,3,"action|world_validated\navailable|"+std::string(known?"0":(travel::valid(name)?"1":"-1"))+"\nworld_name|"+original);
        return;
    }
    if(action=="join_request") {
        if(s.phase==Phase::world || s.phase==Phase::menu)
            transfer(peer,s,social::upper(field(f,"name")),"");
        return;
    }
    if(action=="quit_to_exit" && (s.phase==Phase::world || s.phase==Phase::map_sent || s.phase==Phase::inventory_sent)) { world_menu(peer,s); return; }
    log("UNEXPECTED text state="+phase_name(s.phase)+" action="+printable(action));
}
// GetDistToTileInTiles @00519220: max_distance_to_use_tile|10 from the
// player's reported position. Path and punch-rate checks are not implemented.
static bool within_reach(const Session& s,int x,int y) {
    const float dx=(s.x+10)-(x*32+16), dy=(s.y+15)-(y*32+16);
    return x>=0 && y>=0 && std::sqrt(dx*dx+dy*dy)/32<=10.5f;
}
// GainXP @0054ca60 and GetXPNeeded @00720360 (50*L^2+100), level cap 100.
// The reference also plays particle effect 0x2e on level-up.
static void gain_xp(ENetPeer* peer,Session& s,unsigned amount) {
    amount=item_effects::xp(s,amount);
    s.xp+=amount;
    while(s.level<100 && s.xp>=gameplay::World::xp_needed(s.level)) {
        s.xp-=gameplay::World::xp_needed(s.level);
        ++s.level;
        for(const auto& [other,player]:room().players)
            if(other->state==ENET_PEER_STATE_CONNECTED) say(other,safe_name(s.name)+" is now level "+std::to_string(s.level)+"!");
        if(s.level==100) quests::epic(peer,s,30); // GainXP @0054cf9e: Epic Quest 30
    }
    life_goals::earn(peer,s,life_goals::xp,amount); // GainXP @0054ca60: EarnQuestProgress(8, amount)
}
static void handle_update(ENetPeer* peer,Session& s,const unsigned char* p,size_t n) {
    const size_t frame=wire::validate_update(p,n,true);
    uint8_t subtype=p[4];
    log("  game-update subtype="+std::to_string(subtype)+" flags="+std::to_string(wire::at32(p+16))
        +" declared-extended-size="+std::to_string(wire::at32(p+56))+" payload-size="+std::to_string(frame-60));
    if(n>frame) {
        std::ostringstream trailer;
        for(size_t i=frame;i<n && i<frame+16;++i) trailer << std::hex << std::setfill('0') << std::setw(2) << unsigned(p[i]) << ' ';
        log("  ignored-framing-bytes="+std::to_string(n-frame)+" prefix="+trailer.str());
    }
    n=frame;
    dialogs::poll_friend_alerts();
    if(subtype==24 && (s.phase==Phase::accepted || s.phase==Phase::items_sent)) return;
    if(subtype==18 && s.phase==Phase::world && n==60) {
        auto icon=wire::update(18,{},int32_t(s.id),0);
        wire::put32(icon,48,wire::at32(p+48));
        for(const auto& [target,player]:room().players)
            if(target->state==ENET_PEER_STATE_CONNECTED) send_bytes(target,icon);
        return;
    }
    if(subtype==0 && s.phase==Phase::world && n==60) {
        if(s.respawn_at) return;
        float x,y,vx,vy; std::memcpy(&x,p+28,4); std::memcpy(&y,p+32,4);
        std::memcpy(&vx,p+36,4); std::memcpy(&vy,p+40,4);
        if(!std::isfinite(x) || !std::isfinite(y) || x<0 || x>=3200 || y<0 || y>=1920
            || !std::isfinite(vx) || !std::isfinite(vy) || std::abs(vx)>1000000 || std::abs(vy)>1000000) {
            log("REJECT movement floats id="+std::to_string(s.id)); return;
        }
        if(const auto why=session_rules::check_move(s,x,y,vx,vy); !why.empty()) {
            log("REJECT movement id="+std::to_string(s.id)+" "+why);
            // SendPositionCorrection to the last accepted position.
            call_target(peer,s.id,{wire::Variant::str("OnSetPos"),wire::Variant::vec2(s.x,s.y)});
            session_rules::motion[&s]={s.x,s.y};
            return;
        }
        s.x=x; s.y=y;
        // Damage flags: 0x40 lava/fire, 0x10000 (1.0). Pool 5, healed after 3 s.
        const auto state_flags=wire::at32(p+16);
        if(state_flags&(0x40|0x10000)) adventure::on_damage(peer,s);
        if(((state_flags&0x40) && session_rules::damage(s,session_rules::lava_damage))
           || ((state_flags&0x10000) && session_rules::damage(s,1.f))) {
            begin_death(s,"lava");
            return;
        }
        s.movement=wire::Bytes(p,p+n);
        // Bind sender identity to the connection, never to a client-provided netID.
        wire::put32(s.movement,8,s.id);
        for(const auto& player:room().players)
            if(player.first!=peer && player.first->state==ENET_PEER_STATE_CONNECTED)
                send_bytes(player.first,s.movement);
        if((state_flags&0xa00)==0x200) side_play_music(peer,s,int32_t(wire::at32(p+48)),int32_t(wire::at32(p+52)));
        if(!s.activity) { log("CLIENT_ACTIVITY after world/spawn (rendering still requires game confirmation)"); s.activity=true; }
        return; // Sender simulates locally; other clients consume the relayed receiver state.
    }
    if((subtype==3 || subtype==11) && n==60 && s.phase==Phase::world && side_blocked(peer,s,subtype==11?0:wire::at32(p+24),subtype==11?-1:int32_t(wire::at32(p+48)),int32_t(wire::at32(p+52)))) return;
    if(subtype==3 && n==60 && s.phase==Phase::world && wire::at32(p+24)==32 && adventure::wrench(peer,s,int32_t(wire::at32(p+48)),int32_t(wire::at32(p+52)))) return;
    if(subtype==3 && n==60 && s.phase==Phase::world && dialogs::handle_tile(peer,s,wire::at32(p+24),wire::at32(p+48),wire::at32(p+52))) return;
    if(subtype==3 && n==60 && s.phase==Phase::world && wire::at32(p+24)==32 && wire::at32(p+48)==53 && wire::at32(p+52)==24 && room().game.foreground[2453]==696) {
        const auto flags=room().game.fixture_tiles[2453].flags;
        const auto script=std::string("add_checkbox|checkbox_public|Public|")+((flags&0x80)?"1":"0")+"|\nadd_checkbox|checkbox_silence|Silence|"+((flags&0x200)?"1":"0")+"|\nembed_data|tilex|53\nembed_data|tiley|24\nend_dialog|boombox_edit|Cancel|OK|\n";
        call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str(script)}); return;
    }
    if(subtype==33 && s.phase==Phase::world && n==60) { side_pet_input(s,p[7],wire::at32(p+48),wire::at32(p+8),wire::at32(p+52)); return; }
    if(subtype==34 && s.phase==Phase::world && n==60) { side_npc_input(s,p[7],p[6],wire::at_float(p+28),wire::at_float(p+32),wire::at_float(p+36),wire::at_float(p+40)); return; }
    if(subtype==23 && s.phase==Phase::world && n==60) { side_player_hit(peer,s,wire::at32(p+12)); return; }
    if(subtype==7 && s.phase==Phase::world && n==60) {
        const auto x=wire::at32(p+48),y=wire::at32(p+52);
        if(social::near_tile(s,x,y)) faction_warz::touched_checkpoint(peer,s,room().game.foreground[size_t(y*100+x)]);
        if(room().game.foreground[size_t(y*100+x)]==6 && social::near_tile(s,x,y)) world_menu(peer,s);
        else if(!hoards::activate(peer,s,x,y) && !dialogs::activate(peer,s,x,y) && !families::activate(peer,s,x,y) && !adventure::activate(peer,s,int(x),int(y)) && !challenge_timer::activate(peer,s,x,y) && !steam::activate(peer,s,x,y) && !growch::activate(peer,s,x,y) && !late::activate(peer,s,x,y)) social::activate(peer,s,x,y);
        return;
    }
    if(subtype==10 && s.phase==Phase::world && n==60) {
        auto id=wire::at32(p+24);
        if(item_effects::toggle_artifact(peer,s,id) || late::activate_item(peer,s,id)) return;
        if(id<=65535 && id<clothing_slots.size() && clothing_slots[id]<9 && s.inventory.quantity(uint16_t(id))) {
            auto& equipped=s.clothing[clothing_slots[id]];
            const auto before=character_state::active(s);
            equipped=equipped==id?0:uint16_t(id);
            item_effects::announce(peer,before,character_state::active(s));
            if(equipped) item_effects::worn_with_artifact(peer,s,equipped);
            progress::on_equip(peer,s);
            late::on_equip(peer,s,uint16_t(id));
            for(auto& player:room().players) social::appearance(player.first,s);
        }
        return;
    }
    if(subtype==3 && s.phase==Phase::world && n==60 && travel::world()=="BUYWINGS" && wire::at32(p+24)==18) {
        say(peer,"This fixture world has NOPUNCH enabled."); return;
    }
    if(subtype==3 && n==60 && s.phase==Phase::world && challenge_timer::tile(peer,s,wire::at32(p+24),wire::at32(p+48),wire::at32(p+52))) return;
    if(subtype==3 && n==60 && s.phase==Phase::world && (tiles_machines::tile(peer,s,wire::at32(p+24),wire::at32(p+48),wire::at32(p+52)) || displays::tile(peer,s,wire::at32(p+24),wire::at32(p+48),wire::at32(p+52)) || cooking::tile(peer,s,wire::at32(p+24),wire::at32(p+48),wire::at32(p+52))
        || steam::tile(peer,s,wire::at32(p+24),wire::at32(p+48),wire::at32(p+52)) || families::tile(peer,s,wire::at32(p+24),wire::at32(p+48),wire::at32(p+52)))) return;
    if(subtype==3 && n==60 && s.phase==Phase::world && side::tile_action(peer,s,wire::at32(p+24),int32_t(wire::at32(p+48)),int32_t(wire::at32(p+52)))) return;
    if(subtype==3 && n==60 && s.phase==Phase::world && social::tile_tool(peer,s,wire::at32(p+24),wire::at32(p+48),wire::at32(p+52),wire::at32(p+16)&16)) return;
    if((subtype==3 || subtype==11) && s.phase==Phase::world && n==60) {
        if(s.respawn_at) return;
        if(subtype==3 && wire::at32(p+24)==32
            && lock_wrench(peer,s,int32_t(wire::at32(p+48)),int32_t(wire::at32(p+52)))) return;
        if(subtype==3 && wire::at32(p+24)==18) {
            const auto x=int32_t(wire::at32(p+48)),y=int32_t(wire::at32(p+52));
            if(x>=0 && x<100 && y>=0 && y<60 && lock_access::punched(peer,s,size_t(y*100+x))) {
                send_bytes(peer,room().game.lock_update(size_t(y*100+x)));
                return;
            }
        }
        if(subtype==3 && consumables::handle(peer,s,wire::at32(p+24),int32_t(wire::at32(p+48)),int32_t(wire::at32(p+52)))) return;
        gameplay::Result result;
        if(subtype==3 && !within_reach(s,int32_t(wire::at32(p+48)),int32_t(wire::at32(p+52)))) {
            result.event="REJECT edit: out of reach";
        } else if(subtype==3 && !session_rules::can_punch_again(s,wire::at32(p+24)==18)) {
            result.event="REJECT edit: punch rate";
        } else if(subtype==11 && !session_rules::pickup_in_reach(s,room().game,wire::at32(p+24))) {
            result.event="REJECT pickup: out of reach";
        } else if(const item_effects::Acting acting(s); subtype==3) {
            const auto x=int32_t(wire::at32(p+48)),y=int32_t(wire::at32(p+52));
            auto& game=room().game;
            const bool digs=wire::at32(p+24)==18 && item_effects::digs(s,game,x,y);
            const uint16_t block=!digs?0:game.foreground[size_t(y*100+x)]?2:14;
            result=game.edit(x,y,wire::at32(p+24),s.inventory,s.id,gameplay::World::clock_ms(),int32_t(s.user_id()),digs?50:character_state::punch_damage(s));
            if(digs) item_effects::dug(result,x,y,block);
        } else {
            result=room().game.collect(wire::at32(p+24),s.inventory,s.id,int32_t(s.user_id()));
            if(result.event.rfind("PICKUP",0)==0) side::on_pickup(peer,s,wire::at32(p+24));
        }
        if(subtype==3 && result.event.rfind("REJECT ",0)==0) {
            const auto x=int32_t(wire::at32(p+48)),y=int32_t(wire::at32(p+52));
            if(x>=0 && x<100 && y>=0 && y<60) {
                // Reconcile a native client's prediction without changing protected state.
                send_bytes(peer,room().game.lock_update(size_t(y*100+x)));
                send_bytes(peer,wire::update(9,s.inventory.serialize()));
                log("EDIT_RECONCILE unchanged tile="+std::to_string(x)+","+std::to_string(y));
            }
        }
        if(subtype==3) {
            auto x=wire::at32(p+48), y=wire::at32(p+52);
            if(x<100 && y<60 && !room().game.foreground[y*100+x]) room().specials.erase(y*100+x);
        }
        item_effects::after_plant(peer,s,result);
        if(result.event.rfind("HARVEST ",0)==0) side_harvested(size_t(wire::at32(p+52)*100+wire::at32(p+48)));
        for(const auto& message:result.messages) say(peer,message);
        if(result.locked_by) {
            session_rules::bubble_to(peer,s.id,"That area is owned by `w"+lock_access::user_name(result.locked_by)+"``");
            const auto x=wire::at32(p+48),y=wire::at32(p+52);
            if(subtype!=3 || x>=100 || y>=60 || !side_quiet_punch(size_t(y*100+x))) session_rules::sound(peer,"audio/punch_locked.wav");
        }
        for(auto line:result.broadcasts) {
            for(auto at=line.find("{name}");at!=std::string::npos;at=line.find("{name}")) line.replace(at,6,s.name);
            for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED) say(other,line);
        }
        log("GAMEPLAY "+endpoint(peer)+" "+result.event+" dirt="+std::to_string(s.inventory.dirt));
        for(const auto& packet:result.personal_packets) send_bytes(peer,packet);
        for(const auto& packet:result.packets) for(const auto& player:room().players)
            if(player.first->state==ENET_PEER_STATE_CONNECTED) send_bytes(player.first,packet);
        // Local subtype 3 placement and 14 pickup already mutate the inventory.
        // Subtype 5 replacements carry explicit actor-only subtype 13 deltas.
        if(result.inventory_changed) refresh_equipment(s);
        if(result.gems) {
            s.mock_gems=unsigned(std::min<uint64_t>(UINT32_MAX>>1,uint64_t(s.mock_gems)+result.gems));
            send_gems(peer,s);
        }
        if(result.xp) gain_xp(peer,s,result.xp);
        families::after_edit(peer,s,result);
        displays::after_edit(peer,s,result);
        tiles_machines::after_edit(peer,s,result);
        challenge_timer::after_edit(s,result);
        late::after_edit(peer,s,result);
        progress::after_result(peer,s,result);
        return;
    }
    log("UNEXPECTED binary subtype="+std::to_string(subtype)+" state="+phase_name(s.phase));
}
