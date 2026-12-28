// SPDX-License-Identifier: MIT
// GameServer::UpdateAutoSave pacing. Every autosave_interval (600 s; the first run is
// GiveOrTake(interval, interval/2) seconds after start) SaveAll queues the loaded worlds
// (push_front) and the players in worlds (push_back), refusing while either queue still
// holds entries. The queues then drain one world and one player every 800 ms. A world
// whose encoded blob matches the last one written is skipped (memcmp against the
// cache); players are always written. Disconnects, world unloads and shutdown still
// save immediately, as before.
#pragma once
#include <deque>
#include <random>
namespace autosave {
constexpr uint64_t interval_ms=600000, drain_ms=800;
struct Pacer {
    uint64_t next=0, next_drain=0;
    std::deque<std::string> worlds;
    std::deque<ENetPeer*> players;
    std::map<std::string,wire::Bytes> written;    // last blob per world (fingerprint, clocks zeroed)
    unsigned skipped=0, saved_worlds=0, saved_players=0;
};
inline Pacer pacer;
// GiveOrTake(interval, interval/2) for the first run.
inline uint64_t first_delay(std::mt19937& rng) {
    const uint64_t half=interval_ms/2;
    return interval_ms-half+uint64_t(rng()%(2*half+1));
}
// SaveAll: returns false when the previous pass has not drained yet.
template<class Sessions>
inline bool queue_all(Pacer& p,WorldRegistry& registry,const Sessions& sessions) {
    if(!p.worlds.empty() || !p.players.empty()) return false;
    for(const auto& [name,room]:registry.rooms) if(name!="TEST") p.worlds.push_front(name);
    for(const auto& [peer,session]:sessions) if(!session.world_name.empty()) p.players.push_back(peer);
    return true;
}
// Writes the world unless its blob is unchanged; returns true when written.
inline bool save_world(Pacer& p,WorldRegistry& registry,const std::string& name) {
    const auto room=registry.rooms.find(name);
    if(room==registry.rooms.end() || room->second.parity) return false;
    auto blob=world_store::encode(room->second.game,room->second.specials,0,0);
    auto& last=p.written[name];
    if(last==blob) { ++p.skipped; room->second.dirty=false; return false; }
    world_store::save(registry.file(name),room->second.game,room->second.specials);
    last=std::move(blob);
    room->second.dirty=false;
    ++p.saved_worlds;
    return true;
}
template<class Sessions>
inline void tick(Pacer& p,uint64_t now,WorldRegistry& registry,const Sessions& sessions) {
    static std::mt19937 rng{std::random_device{}()};
    if(!p.next) p.next=now+first_delay(rng);
    if(now>=p.next) {
        p.next=now+interval_ms;
        if(queue_all(p,registry,sessions))
            log("AUTOSAVE queued worlds="+std::to_string(p.worlds.size())+" players="+std::to_string(p.players.size()));
    }
    if(now<p.next_drain || (p.worlds.empty() && p.players.empty())) return;
    p.next_drain=now+drain_ms;
    if(!p.players.empty()) {
        const auto peer=p.players.front(); p.players.pop_front();
        if(const auto found=sessions.find(peer); found!=sessions.end()) {
            player_store::save(registry.root,found->second);
            ++p.saved_players;
        }
    }
    if(!p.worlds.empty()) {
        const auto name=p.worlds.front(); p.worlds.pop_front();
        save_world(p,registry,name);
    }
}
// A world written elsewhere (unload, shutdown) refreshes its cached blob.
inline void remember(Pacer& p,WorldRegistry& registry,const std::string& name) {
    if(const auto room=registry.rooms.find(name); room!=registry.rooms.end())
        p.written[name]=world_store::encode(room->second.game,room->second.specials,0,0);
}
} // namespace autosave
