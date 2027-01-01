// SPDX-License-Identifier: MIT
// `--parity-control`: POST /parity/control puts a world into an exact scene while
// clients are inside. The commands are listed in tools/parity-563/FORMAT.md.
// The HTTP thread only hands the body over and waits; the game thread runs it.
#pragma once
#include <condition_variable>
#include <memory>
namespace parity_control {
using V=wire::Variant;
constexpr size_t max_body=256*1024;
[[noreturn]] inline void fail(const std::string& why) { throw std::runtime_error(why); }
inline std::string failure(unsigned line,const std::string& why) {
    return "{\"ok\":false,\"line\":"+std::to_string(line)+",\"error\":"+traffic::quote(why)+"}";
}

// ---------------------------------------------------------------- arguments
inline unsigned whole(const std::string& text,unsigned limit,const char* what) { // 0..limit
    if(text.empty() || text.size()>9 || text.find_first_not_of("0123456789")!=std::string::npos || std::stoul(text)>limit)
        fail(std::string(what)+" must be a whole number from 0 to "+std::to_string(limit));
    return unsigned(std::stoul(text));
}
inline float pixel(const std::string& text,float limit,const char* what) {
    char* end=nullptr;
    const float value=std::strtof(text.c_str(),&end);
    if(text.empty() || *end || !(value>=0 && value<=limit)) fail(std::string(what)+" is outside the world");
    return value;
}
inline uint16_t item(const std::string& text,const char* what) {
    const auto id=whole(text,65535,what);
    if(id>=room().game.item_actions.size()) fail(std::string(what)+" is not in the item catalog");
    return uint16_t(id);
}
inline wire::Bytes hex(const std::string& text) {
    if(text.empty() || text.size()%2 || text.find_first_not_of("0123456789abcdefABCDEF")!=std::string::npos)
        fail("hex data needs an even number of hex digits");
    wire::Bytes out;
    for(size_t i=0;i<text.size();i+=2) out.push_back(uint8_t(std::stoul(text.substr(i,2),nullptr,16)));
    return out;
}

// ----------------------------------------------------------------- commands
// Nothing but the tile itself may survive in the server's own records.
inline void forget_tile(size_t index) {
    auto& g=room().game;
    g.fixture_tiles.erase(index); g.trees.erase(index); g.provider_tiles.erase(index); g.timed.erase(index);
    g.timed_tiles.erase(index); g.damage.erase(index); g.crystal_deaths.erase(index);
    const auto i=unsigned(index); const auto& name=travel::world();
    room().specials.erase(i);
    containers::boxes[name].erase(i); dialogs::door_passwords[name].erase(i); dialogs::race_options[name].erase(i);
    challenge_timer::timers[name].erase(i); families::storage[name].erase(i); families::cameras[name].erase(i);
    cooking::meta[name].erase(i);
}
// Everybody wears exactly these items, one of them an ancestral item or other artifact. They leave the inventory with the next outfit.
inline void wear(const std::vector<uint16_t>& items) {
    uint16_t outfit[9]={}, artifact=0;
    for(auto id:items) {
        if(room().game.item_actions[id]==107) {
            if(artifact) fail("two artifacts");
            artifact=id; continue;
        }
        const auto slot=id<clothing_slots.size()?clothing_slots[id]:255;
        if(room().game.item_actions[id]!=20 || slot>=9) fail("item "+std::to_string(id)+" is not clothing");
        if(outfit[slot]) fail("two items for the same body part");
        outfit[slot]=id;
    }
    side::each_player([&](ENetPeer* peer,Session& s) {
        if(std::equal(std::begin(outfit),std::end(outfit),std::begin(s.clothing)) && s.progress.artifact==artifact && !s.jump_mods && !s.character_flags) return;
        for(auto& id:s.clothing) if(id) { s.inventory.remove(id,1); id=0; }
        for(size_t i=0;i<9;++i) if(outfit[i]) {
            if(!s.inventory.add(outfit[i],1)) fail("the inventory of "+s.name+" is full");
            s.clothing[i]=outfit[i];
        }
        if(s.progress.artifact && s.progress.artifact!=artifact) s.inventory.remove(s.progress.artifact,1);
        if(artifact && s.progress.artifact!=artifact && !s.inventory.add(artifact,1)) fail("the inventory of "+s.name+" is full");
        s.progress.artifact=artifact;
        s.jump_mods=0; s.character_flags=0;
        side::send_inventory(peer,s);
        side::each_player([&](ENetPeer* other,Session&) { social::appearance(other,s); });
    });
}
// The three jump powers of packet 45: 1 charged jump, 2 double-tap dash, 4 drop jump.
inline void jumps(unsigned flags) {
    side::each_player([&](ENetPeer*,Session& s) {
        s.jump_mods=uint8_t(flags);
        side::each_player([&](ENetPeer* other,Session&) { character_state::send(other,s); });
    });
}
// A second player that exists only on the screens of those who are here now. `raw` moves it.
constexpr uint32_t puppet_id=900000;
inline std::set<std::string> puppets;
inline void remove_puppet() {
    if(!puppets.erase(travel::world())) return;
    side::each_player([&](ENetPeer* peer,Session&) {
        call(peer,{V::str("OnRemove"),V::str("netID|"+std::to_string(puppet_id)+"\n")});
    });
}
inline void puppet(float x,float y) {
    remove_puppet();
    puppets.insert(travel::world());
    side::each_player([&](ENetPeer* peer,Session&) {
        call(peer,{V::str("OnSpawn"),V::str("spawn|avatar\nnetID|"+std::to_string(puppet_id)+"\nuserID|"+std::to_string(puppet_id)
            +"\nname|Puppet\ncountry|us\nposXY|"+std::to_string(x)+"|"+std::to_string(y)
            +"\ntype|remote\ninvis|0\nmstate|0\nsmstate|0\ncolrect|0|0|20|30\n")});
    });
}
inline void clear() {
    remove_puppet();
    wear({});
    auto& g=room().game;
    const auto& name=travel::world();
    const auto now=gameplay::World::clock_ms();
    auto record=[&](size_t i) { wire::Writer w; g.write_tile(w,i,now); return w.data; };
    std::vector<wire::Bytes> before;
    for(size_t i=0;i<g.foreground.size();++i) before.push_back(record(i));
    const auto damaged=g.damage; // cracks are not part of the tile record
    for(size_t i=0;i<g.foreground.size();++i) {
        forget_tile(i);
        g.foreground[i]=i==2450?6:(i>=2500?2:0); g.background[i]=0;
    }
    for(const auto& [uid,drop]:g.drops) side::world_packet(side::object_removal(uid));
    g.drops.clear(); g.fresh_fossils.clear();
    if(room().players.empty()) g.last_uid=0; // clients inside count object IDs themselves
    for(const auto& n:npcs::here().npcs) if(n.type!=npcs::none) npcs::announce(n,npcs::removed);
    npcs::lists.erase(name); steam::managers.erase(name); chemsynth::running.erase(name);
    auto& active=events::manager.active;
    active.erase(std::remove_if(active.begin(),active.end(),[&](const events::Event& e) { return e.world==name; }),active.end());
    if(holidays::locke_state.world==name) holidays::locke_state.world.clear();
    holidays::locke_state.lockbots.erase(name);
    families::refresh_jammed();
    g.weather=g.current_weather=0; g.min_level=1;
    // Only tiles that differ: a second map packet would need every avatar spawned again.
    for(size_t i=0;i<g.foreground.size();++i) if(damaged.count(i) || record(i)!=before[i]) side::publish(i);
    side::each_player([&](ENetPeer* peer,Session& s) {
        s.checkpoint=2450; s.edit_door=s.lock_edit_index=-1;
        call(peer,{V::str("OnSetBaseWeather"),V::sint(0)});
    });
    families::send_weather();
}
inline void open_world(const std::string& name) {
    if(!travel::valid(name)) fail("invalid world name");
    const bool known=worlds.rooms.count(name) || (!worlds.root.empty() && std::filesystem::exists(worlds.file(name)));
    if(!worlds.prepare(name)) fail("this world cannot be opened");
    worlds.select(name);
    auto& r=room();
    if(r.parity) return;
    // Last save: keeps what players built before the world became a test scene.
    if(known && r.dirty && name!="TEST" && !worlds.root.empty()) world_store::save(worlds.file(name),r.game,r.specials,name);
    r.parity=r.initialized=true;
    moderation::world_bits[name].insert("noevents");
    if(!known) clear();
}
inline void tile(const std::vector<std::string>& a) {
    const size_t index=whole(a[2],59,"Y")*100+whole(a[1],99,"X");
    const auto fg=item(a[3],"FG"), bg=item(a[4],"BG");
    const auto flags=uint16_t(whole(a[5],65535,"FLAGS"));
    const auto extra=a.size()>6?hex(a[6]):wire::Bytes{};
    if(extra.size()>UINT16_MAX) fail("extra data is too long");
    // Clients read extra data exactly when flag 1 is set. The main door has a default.
    if(!extra.empty() && !(flags&1)) fail("extra data needs flag 1");
    if(extra.empty() && (flags&1) && fg!=6) fail("flag 1 needs extra data");
    forget_tile(index);
    auto& g=room().game;
    g.foreground[index]=fg; g.background[index]=bg;
    if(flags) { auto& t=g.fixture_tiles[index]; t.flags=flags; t.extra=extra; }
    side::publish(index);
}
// A lock of a user who is not here. The server refuses edits by everyone else.
inline void lock(const std::vector<std::string>& a) {
    const size_t index=whole(a[2],59,"Y")*100+whole(a[1],99,"X");
    const auto id=item(a[3],"ITEM");
    if(room().game.item_actions[id]!=3) fail("this item is not a lock");
    const auto owner=whole(a[4],999999999,"OWNER");
    if(!owner) fail("OWNER must not be 0");
    forget_tile(index);
    room().game.set_lock(index,id,int32_t(owner));
    side::publish(index);
}
// Gives a placed door or portal an ID and, optionally, the ID of the door it leads to.
inline void door(const std::vector<std::string>& a) {
    const auto index=unsigned(whole(a[2],59,"Y")*100+whole(a[1],99,"X"));
    if(!social::door_item(room().game.foreground[index])) fail("there is no door on this tile");
    const auto target=a.size()>4?a[4]:std::string();
    if(!social::valid_code(a[3]) || !social::valid_code(target)) fail("invalid door ID");
    room().specials[index]={"",a[3],target.empty()?"":":"+target,0,++social::revision};
    social::write_special(index);
}
inline void move_players(float x,float y) {
    side::each_player([&](ENetPeer*,Session& s) {
        s.x=x; s.y=y; s.movement.clear();
        session_rules::reset_motion(s);
        broadcast_target(s.id,{V::str("OnSetPos"),V::vec2(x,y)});
        s.respawn_at=0; // a pending respawn would move the player again
        // Dead, or still waiting for an answer from a door of the previous scene.
        broadcast_target(s.id,{V::str("OnSetFreezeState"),V::sint(0)});
    });
}
// Adds up to a full stack of 200, so a script can repeat the same scene.
// A backpack that is too small grows as it does in the store: ten slots at a time, up to 246.
inline void give(uint16_t id,unsigned amount) {
    if(!id || id==18 || id==32 || !amount) fail("this item or amount cannot be given");
    side::each_player([&](ENetPeer* peer,Session& s) {
        const auto add=std::min(amount,200-s.inventory.quantity(id));
        while(add && !s.inventory.add(id,add)) {
            if(s.inventory.slots>=246) fail("the inventory of "+s.name+" is full");
            s.inventory.slots=std::min(246u,s.inventory.slots+10);
        }
        side::send_inventory(peer,s);
    });
}
inline void raw(const wire::Bytes& packet) {
    if(packet.size()<4) fail("a packet starts with its four-byte type");
    const bool update=wire::at32(packet.data())==4;
    if(update) wire::validate_update(packet.data(),packet.size());
    side::each_player([&](ENetPeer* peer,Session& s) {
        auto own=packet;
        if(update && wire::at32(own.data()+8)==UINT32_MAX) wire::put32(own,8,s.id);
        send_bytes(peer,own);
    });
}
inline void command(const std::string& line,bool& chosen) {
    std::istringstream in(line);
    std::vector<std::string> a;
    for(std::string word;in>>word;) a.push_back(word);
    if(a.empty()) return;
    const auto& op=a[0];
    auto words=[&](size_t low,size_t high) { if(a.size()<low+1 || a.size()>high+1) fail("wrong number of values for "+op); };
    if(op=="world") { words(1,1); open_world(a[1]); chosen=true; return; }
    if(op!="clear" && op!="tile" && op!="wear" && op!="jumps" && op!="puppet" && op!="lock" && op!="door" && op!="weather" && op!="pos" && op!="give" && op!="raw") fail("unknown command "+op);
    if(!chosen) fail("start with a world line");
    if(op=="clear") { words(0,0); clear(); }
    else if(op=="tile") { words(5,6); tile(a); }
    else if(op=="wear") {
        words(0,9);
        std::vector<uint16_t> items;
        for(size_t i=1;i<a.size();++i) items.push_back(item(a[i],"ITEM"));
        wear(items);
    }
    else if(op=="jumps") { words(1,1); jumps(whole(a[1],7,"FLAGS")); }
    else if(op=="puppet") { words(2,2); const float x=pixel(a[1],3200-20,"X"), y=pixel(a[2],1920-30,"Y"); puppet(x,y); }
    else if(op=="lock") { words(4,4); lock(a); }
    else if(op=="door") { words(3,4); door(a); }
    else if(op=="weather") { words(1,1); room().game.current_weather=uint16_t(whole(a[1],255,"weather")); families::send_weather(); }
    else if(op=="pos") { words(2,2); const float x=pixel(a[1],3200-20,"X"), y=pixel(a[2],1920-30,"Y"); move_players(x,y); }
    else if(op=="give") { words(2,2); const auto id=item(a[1],"ITEM"); give(id,whole(a[2],200,"AMOUNT")); }
    else { words(1,1); raw(hex(a[1])); }
}
// Game thread only. Returns the JSON reply.
inline std::string run(const std::string& body) {
    auto* active=worlds.active; const auto current=travel::current;
    std::string reply="{\"ok\":true}", line;
    std::istringstream in(body);
    bool chosen=false;
    for(unsigned n=1;std::getline(in,line);++n) {
        try { command(line,chosen); }
        catch(const std::exception& e) { reply=failure(n,e.what()); break; }
    }
    worlds.active=active; travel::current=current;
    log("PARITY_CONTROL "+reply);
    return reply;
}

// ------------------------------------------------------------ thread handoff
struct Job { std::string body, reply; bool done=false; };
inline std::mutex guard; // waiting, Job::reply and Job::done
inline std::condition_variable finished;
inline std::shared_ptr<Job> waiting;
inline std::chrono::milliseconds patience{5000};
// Game thread, once per loop.
inline void pump() {
    std::shared_ptr<Job> job;
    { std::lock_guard<std::mutex> lock(guard); job.swap(waiting); }
    if(!job) return;
    auto reply=run(job->body);
    { std::lock_guard<std::mutex> lock(guard); job->reply=std::move(reply); job->done=true; }
    finished.notify_all();
}
inline std::string submit(const std::string& body) {
    if(body.size()>max_body) return failure(0,"request is too large");
    auto job=std::make_shared<Job>();
    job->body=body;
    std::unique_lock<std::mutex> lock(guard);
    if(waiting) return failure(0,"another request is waiting");
    waiting=job;
    if(finished.wait_for(lock,patience,[&] { return job->done; })) return job->reply;
    if(waiting!=job) return failure(0,"timed out while the commands were running");
    waiting.reset(); // it must not run later
    return failure(0,"timed out before the commands ran");
}
// HTTP thread. False = treat the request like any unknown path.
inline bool handle(bool enabled,const std::string& method,const std::string& path,bool loopback,const std::string& body,std::string& reply) {
    if(!enabled || !loopback || method!="POST" || path!="/parity/control") return false;
    reply=submit(body);
    return true;
}
} // namespace parity_control
