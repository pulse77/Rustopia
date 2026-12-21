// SPDX-License-Identifier: MIT
#pragma once

namespace social {
struct Special {
    std::string label, id, target;
    unsigned owner=0, revision=0;
    bool built_in=false;
};
static unsigned revision=0;
}
#include "world_store.hpp"

// Only the ENet thread touches this registry. A dispatch selects the sender's
// room before calling any gameplay, timer, trade or disconnect handler.
struct Room {
    gameplay::World game;
    std::map<ENetPeer*,Session*> players;
    world_store::Specials specials;
    bool initialized=false, dirty=false;
    wire::Bytes saved_extension; // last extension written; a change marks the room dirty
    // IPManager world bans: user id -> expiry (steady ms). Not persisted.
    std::map<int32_t,uint64_t> bans;
    uint64_t kickall_at=0, kickall_ready=0, empty_since=0;
};
struct WorldRegistry {
    gameplay::World base;
    std::map<std::string,Room> rooms;
    Room lobby;
    Room* active=&lobby;
    std::filesystem::path root;
    HANDLE lease=INVALID_HANDLE_VALUE;
    uint32_t next_id=200000, reserved=200000;
    bool generate=true; // --flat-worlds keeps the fixed fixture layout
    ~WorldRegistry() { if(lease!=INVALID_HANDLE_VALUE) CloseHandle(lease); }

    void configure(const wire::Items& items) {
        base.item_actions=items.actions;
        base.item_durability=items.durability;
        base.item_reset_seconds=items.reset_seconds;
        base.item_grow_seconds=items.grow_seconds;
        base.item_effect_ms=items.effect_ms;
        base.item_collision=items.collision;
        base.item_flags=items.flags;
        base.item_rarity=items.rarity;
        base.item_max=items.max_amount;
        base.item_names=items.names;
        base.configure_providers();
        base.load_wiki_splice_recipes(items.names);
    }
    void open(const std::filesystem::path& directory) {
        if(directory.empty()) throw std::runtime_error("Provide --data <directory>");
        root=std::filesystem::absolute(directory);
        std::filesystem::create_directories(root);
        lease=CreateFileW((root/"server.lock").c_str(),GENERIC_WRITE,0,nullptr,
                          OPEN_ALWAYS,FILE_ATTRIBUTE_NORMAL,nullptr);
        if(lease==INVALID_HANDLE_VALUE) throw std::runtime_error("Server data directory is busy or unwritable");
        for(auto& entry:std::filesystem::directory_iterator(root)) {
            auto path=entry.path();
            if(path.extension()!=".gtw" || path.stem().string().rfind("world-",0)!=0) continue;
            auto name=path.stem().string().substr(6);
            if(travel::valid(name)) {
                if(!std::filesystem::exists(root/"next-id")) throw std::runtime_error("Missing player ID sequence");
                travel::population.emplace(name,0);
            }
        }
        if(std::filesystem::exists(root/"next-id")) {
            std::ifstream in(root/"next-id");
            if(!(in>>next_id) || next_id<200000 || next_id>INT32_MAX)
                throw std::runtime_error("Invalid player ID sequence");
            reserved=next_id;
        }
        log("World storage "+root.string());
    }
    // Reserve IDs before handing them out. A restart must never give a new
    // guest the owner or access rights of an earlier guest.
    uint32_t allocate_id() {
        if(next_id==reserved) {
            if(reserved>INT32_MAX-1024) throw std::runtime_error("Player ID range exhausted");
            auto tmp=root/"next-id.tmp";
            std::ofstream out(tmp);
            out.exceptions(std::ios::failbit|std::ios::badbit);
            out<<reserved+1024;
            out.close();
            if(!MoveFileExW(tmp.c_str(),(root/"next-id").c_str(),MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH))
                throw std::runtime_error("Cannot reserve player IDs");
            reserved+=1024;
        }
        return next_id++;
    }
    std::filesystem::path file(const std::string& name) const { return root/("world-"+name+".gtw"); }
    bool prepare(const std::string& name) {
        if(!travel::valid(name) || travel::minimum_level(name)) return false;
        if(rooms.count(name)) return true;
        if(!travel::population.count(name) && travel::population.size()>=128) return false;
        Room room;
        room.game=base;
        if(name!="TEST") room.initialized=world_store::load(file(name),room.game,room.specials,name);
        if(name!="TEST" && !room.initialized && generate) { room.game.generate_default(); room.dirty=true; }
        if(room.initialized && world_store::extension_writer) room.saved_extension=world_store::extension_writer(name);
        room.game.restore_providers(gameplay::World::clock_ms());
        rooms.emplace(name,std::move(room));
        travel::population.emplace(name,0);
        return true;
    }
    void select(const std::string& name) {
        active=name.empty()?&lobby:&rooms.at(name);
        travel::current=name;
    }
    void save() {
        for(auto& [name,room]:rooms) {
            if(name=="TEST") continue;
            auto extension=world_store::extension_writer?world_store::extension_writer(name):wire::Bytes{};
            if(!room.dirty && extension==room.saved_extension) continue;
            world_store::save(file(name),room.game,room.specials,name);
            room.saved_extension=std::move(extension);
            room.dirty=false;
        }
    }
};
static WorldRegistry worlds;
static Room& room() { return *worlds.active; }
