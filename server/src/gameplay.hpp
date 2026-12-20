#pragma once
#include <cctype>
#include <map>
#include <sstream>
#include <chrono>
#include <algorithm>
#include <optional>
#include <cmath>
#include "protocol.hpp"
#include "../data/splice-recipes.hpp"

// Android 2.37 readers provide the initial wire evidence; gameplay policy is
// deliberately small and deterministic. Damage packet/reset semantics recovered
// from Windows2.994; fist strength6 is private-fixture policy, not server parity.
namespace gameplay {
struct Drop { uint32_t uid; float x,y; uint16_t item=2; uint8_t amount=1; };
struct Inventory {
    uint8_t dirt=0;
    std::map<uint16_t,uint8_t> items;
    unsigned quantity(uint16_t id) const {
        if(id==18 || id==32) return 1;
        if(id==2) return dirt;
        auto i=items.find(id); return i==items.end()?0:i->second;
    }
    bool add(uint16_t id,unsigned amount) {
        if(!id || id==18 || id==32 || !amount || amount>200 || quantity(id)+amount>200) return false;
        if(!quantity(id) && items.size()+2+(dirt?1:0)>=100) return false;
        if(id==2) dirt=uint8_t(dirt+amount);
        else items[id]=uint8_t(quantity(id)+amount);
        return true;
    }
    bool remove(uint16_t id,unsigned amount) {
        if(id==18 || id==32 || !amount || amount>quantity(id)) return false;
        if(id==2) dirt=uint8_t(dirt-amount);
        else if(amount==quantity(id)) items.erase(id);
        else items[id]=uint8_t(quantity(id)-amount);
        return true;
    }
    wire::Bytes serialize() const {
        wire::Writer w(407); w.u8(1); w.u32(100); w.u16(uint16_t(items.size()+2+(dirt?1:0)));
        for(uint16_t id:{uint16_t(18),uint16_t(32)}) { w.u16(id); w.u8(1); w.u8(0); }
        if(dirt) { w.u16(2); w.u8(dirt); w.u8(0); }
        for(const auto& entry:items) { w.u16(entry.first); w.u8(entry.second); w.u8(0); }
        return w.data;
    }
};
struct Result {
    std::vector<wire::Bytes> packets;
    std::vector<wire::Bytes> personal_packets; // Inventory deltas belong only to the actor.
    std::vector<std::string> messages;
    std::string event;
    bool inventory_changed=false;
};
inline wire::Bytes tile_change(uint8_t subtype,int x,int y,uint32_t value,int32_t actor=-1) {
    auto b=wire::update(subtype,{},actor,0);
    wire::put32(b,24,value); wire::put32(b,48,uint32_t(x)); wire::put32(b,52,uint32_t(y));
    return b;
}
struct World {
    std::vector<uint16_t> foreground, background;
    std::vector<uint8_t> item_actions;
    std::vector<uint8_t> item_durability;
    std::vector<uint32_t> item_reset_seconds;
    std::vector<uint32_t> item_grow_seconds;
    std::vector<uint8_t> item_collision;
    // Explicit unordered seed pairs; items.dat contains no recipe data.
    // Captured modern TX264/RX268-269: Lava + Cave Background -> Lava Rock.
    std::map<std::pair<uint16_t,uint16_t>,uint16_t> splice_recipes{{{5,15},381}};
    void load_wiki_splice_recipes(const std::vector<std::string>& names) {
        decltype(splice_recipes) loaded;
        for(const auto& recipe:wiki_splicing::recipes) {
            bool compatible=true;
            for(const auto& expected:{std::make_pair(recipe.first,recipe.first_name),
                                     std::make_pair(recipe.second,recipe.second_name),
                                     std::make_pair(recipe.result,recipe.result_name)}) {
                const auto id=expected.first;
                if(id>=names.size() || id>=item_actions.size() || item_actions[id]!=19
                    || names[id]!=expected.second || id>=item_grow_seconds.size())
                    { compatible=false; break; }
            }
            if(!compatible) continue;
            const auto key=std::minmax(recipe.first,recipe.second);
            if(!loaded.emplace(std::make_pair(key.first,key.second),recipe.result).second)
                throw std::runtime_error("Duplicate wiki splice seed pair");
        }
        splice_recipes=std::move(loaded); // Commit only after the complete table validates.
    }
    static constexpr uint16_t water=0x400;
    struct FixtureTile { uint16_t flags=0,parent=0; wire::Bytes extra; };
    // Authoritative serialized extras/parents; also used by the controlled door fixture.
    std::map<size_t,FixtureTile> fixture_tiles;
    struct Lock { int32_t owner; std::vector<int32_t> access; bool public_access=false; };
    static constexpr size_t max_access = 128;
    // client/src/world.rs IsWorldLock, Windows 5.63 14066a950.
    static bool is_world_lock(uint16_t id) {
        switch(id) {
            case 9640: case 242: case 1796: case 7188: case 2408: case 2950: case 4428:
            case 4802: case 5260: case 5814: case 5980: case 8470:
            case 10410: case 11072: case 11550: case 11586: case 14296: case 14536:
            case 14538: case 11902: case 12654: case 13200: case 13636: case 16014: return true;
            default: return false;
        }
    }
    std::optional<Lock> lock_at(size_t index) const {
        const auto tile=fixture_tiles.find(index);
        if(index>=foreground.size() || tile==fixture_tiles.end()) return {};
        const auto& bytes=tile->second.extra;
        if(!(tile->second.flags&1) || bytes.size()<10 || bytes[0]!=3) return {};
        const auto count=wire::at32(bytes.data()+6);
        // The trailing two words cannot be consumed as extra player IDs.
        if(count>max_access || bytes.size()!=18+4*size_t(count)) return {};
        Lock lock{int32_t(wire::at32(bytes.data()+2)),{},(tile->second.flags&0x80)!=0};
        for(uint32_t n=0;n<count;++n) lock.access.push_back(int32_t(wire::at32(bytes.data()+10+size_t(n)*4)));
        return lock;
    }
    std::optional<size_t> world_lock() const {
        for(size_t i=foreground.size();i>0;--i) if(is_world_lock(foreground[i-1])) return i-1;
        return {};
    }
    std::optional<size_t> controlling_lock(size_t index) const {
        if(index>=foreground.size()) return index;
        const auto tile=fixture_tiles.find(index);
        if(tile!=fixture_tiles.end()) {
            if(!tile->second.extra.empty() && tile->second.extra[0]==3) return index;
            if(tile->second.parent) return tile->second.parent;
        }
        return world_lock();
    }
    bool can_edit(size_t index,int32_t user) const {
        if(index>=foreground.size()) return false;
        const auto controller=controlling_lock(index);
        if(!controller) return true;
        const auto lock=lock_at(*controller);
        return lock && (lock->public_access || lock->owner==user
            || std::find(lock->access.begin(),lock->access.end(),user)!=lock->access.end());
    }
    void set_lock(size_t index,uint16_t id,int32_t owner,const std::vector<int32_t>& access={},bool public_access=false) {
        if(index>=foreground.size()) throw std::runtime_error("lock outside world");
        if(access.size()>max_access) throw std::runtime_error("too many lock access entries");
        wire::Writer extra(18+4*max_access); extra.u8(3); extra.u8(0); extra.u32(uint32_t(owner));
        extra.u32(uint32_t(access.size()));
        for(const auto user:access) extra.u32(uint32_t(user));
        extra.u32(1); extra.u32(0); // modern559 opaque captured lock tail
        foreground[index]=id;
        auto& tile=fixture_tiles[index];
        tile={uint16_t((tile.flags&water)|1|(public_access?0x80:0)),0,extra.data};
        damage.erase(index);
    }
    void write_tile(wire::Writer& data,size_t index,uint64_t now) const {
        const auto custom=fixture_tiles.find(index);
        const auto tree=trees.find(index);
        const bool door=index==2450 && foreground.at(index)==6;
        const uint16_t parent=custom==fixture_tiles.end()?0:custom->second.parent;
        // Water and area-lock links can coexist with computed door and tree extras.
        const bool stored=custom!=fixture_tiles.end() && !custom->second.extra.empty();
        uint16_t flags=custom!=fixture_tiles.end()?uint16_t(custom->second.flags|(parent?2:0)):0;
        if(!stored) flags|=tree!=trees.end()?0x11:(door?1:0);
        data.u16(foreground.at(index)); data.u16(background.at(index)); data.u16(0); data.u16(flags);
        if(flags&2) data.u16(parent);
        if(stored) data.raw(custom->second.extra);
        else if(door) {data.u8(1);data.str16("EXIT");data.u8(0);}
        else if(tree!=trees.end()) {data.u8(4);data.u32(tree_age(tree->second,now));data.u8(tree->second.fruit);}
    }
    wire::Bytes lock_update(size_t index,uint64_t now=clock_ms()) const {
        wire::Writer data; write_tile(data,index,now);
        auto packet=wire::update(5,data.data);
        wire::put32(packet,48,uint32_t(index%100)); wire::put32(packet,52,uint32_t(index/100));
        return packet;
    }
    static Result denied(const std::string& action) {
        Result r; r.event="REJECT "+action+": locked tile";
        r.messages.push_back("This tile is locked: you do not have access."); return r;
    }
    struct Tree { uint64_t planted; uint32_t duration; uint8_t fruit=3; bool mature_sent=false; uint32_t initial_age=0; };
    std::map<size_t,Tree> trees;
    static uint32_t tree_age(const Tree& tree,uint64_t now) {
        return uint32_t(std::min<uint64_t>(UINT32_MAX,uint64_t(tree.initial_age)+(now>=tree.planted?(now-tree.planted)/1000:0)));
    }
    static wire::Bytes tree_update(int x,int y,int32_t age,uint8_t fruit) {
        auto b=tile_change(12,x,y,fruit);
        wire::put32(b,12,uint32_t(age)); b[7]=1; // headerbyte3 -> growth-scaling flag0x10
        return b;
    }
    Result tick(uint64_t now=clock_ms()) {
        Result r;
        for(auto& entry:trees) {
            auto& tree=entry.second;
            if(!tree.mature_sent && tree_age(tree,now)>=tree.duration) {
                tree.mature_sent=true;
                r.packets.push_back(tree_update(int(entry.first%100),int(entry.first/100),int32_t(tree_age(tree,now)),tree.fruit));
                r.event="TREE_MATURE tile="+std::to_string(entry.first%100)+","+std::to_string(entry.first/100);
            }
        }
        return r;
    }
    // Check both capacities before changing the source tile or inventory.
    bool can_spawn(size_t count) const {
        return count<=6000 && drops.size()<=6000-count && last_uid<=size_t(INT32_MAX)-count;
    }
    static bool valid_drop_position(float x,float y) {
        return std::isfinite(x) && std::isfinite(y) && x>=0 && y>=0 && x+8<3200 && y+8<1920;
    }
    void spawn_at(Result& r,float x,float y,uint16_t item,uint8_t amount) {
        Drop d{++last_uid,x,y,item,amount}; drops.emplace(d.uid,d);
        auto b=wire::update(14,{},-1,int32_t(item)); wire::put32(b,12,UINT32_MAX);
        wire::put_float(b,20,float(amount)); wire::put_float(b,28,d.x); wire::put_float(b,32,d.y);
        r.packets.push_back(b);
    }
    void spawn_drop(Result& r,int x,int y,uint16_t item,uint8_t amount) {
        spawn_at(r,float(x*32+8),float(y*32+8),item,amount);
    }
    struct Damage { uint8_t amount=0; uint64_t expires=0; };
    std::map<size_t,Damage> damage;
    static uint64_t clock_ms() {
        return uint64_t(std::chrono::duration_cast<std::chrono::milliseconds>(
            std::chrono::steady_clock::now().time_since_epoch()).count());
    }
    // Match the revised client's interaction::switches_on_hit. The damage
    // update itself triggers the animation, so never send a second toggle.
    static bool switches(uint8_t action,uint16_t id,bool first,unsigned damage_after_hit) {
        if(action==12 || action==122) {
            if(id==0x774) return false;
            if(id==0x1314 || id==0xe20) return damage_after_hit<=fist_damage;
            if(id==0x1380) return first;
            return true;
        }
        if(action==31 || action==32 || action==39 || action==45) {
            if((id>=0x69e && id<=0x6a6 && id%2==0) || id==0x126c || id==0x1282) return false;
            return action!=45 || (id!=0xebc && id!=0x1268);
        }
        return id==0xeb8 || action==138;
    }
    static constexpr uint8_t fist_damage=6; // Fits wiki counts; official formula unresolved.
    std::map<uint32_t,Drop> drops;
    uint32_t last_uid=0;
    uint16_t weather=0;
    World() : foreground(6000), background(6000), item_actions(34,255) {
        item_actions[2]=17; item_actions[4]=16; item_actions[10]=17;
        item_actions[14]=18; item_actions[16]=17; item_actions[22]=17;
        for(int y=25;y<60;++y) for(int x=0;x<100;++x) background[y*100+x]=14;
        for(int y=0;y<60;++y) for(int x=0;x<100;++x)
            foreground[y*100+x]=(x==50 && y==24)?6:((y==59 || (x==50 && y==25))?8:(y>=25?2:0));
    }
    wire::Bytes serialize(uint64_t now=clock_ms()) const {
        wire::Writer w; w.u16(28); w.u32(64); w.str16(travel::world());
        w.u32(100); w.u32(60); w.u32(6000); w.u32(0); w.u8(0); // opaque modern559 prefix
        for(size_t index=0;index<foreground.size();++index) write_tile(w,index,now);
        for(int i=0;i<3;++i) w.u32(0);
        w.u32(uint32_t(drops.size())); w.u32(last_uid);
        for(const auto& entry:drops) {
            const auto& d=entry.second; w.u16(d.item); w.f32(d.x); w.f32(d.y); w.u8(d.amount); w.u8(0); w.u32(d.uid);
        }
        w.u32(weather);
        for(int i=0;i<3;++i) w.u32(0);
        // v28 appends six opaque bytes. Neutral private-world default.
        w.u32(0); w.u16(0);
        return w.data;
    }
    Result edit(int x,int y,uint32_t item,Inventory& inventory,uint32_t actor,uint64_t now=clock_ms(),std::optional<int32_t> user_id={}) {
        Result r;
        if(x<0 || x>=100 || y<0 || y>=60) { r.event="REJECT edit coordinates"; return r; }
        const auto index=size_t(y*100+x);
        const auto user=user_id.value_or(int32_t(actor));
        if(!can_edit(index,user)) return denied("edit");
        auto& fg=foreground[y*100+x];
        if(const auto lock=lock_at(index); item==18 && lock) {
            // Access/public users can build, but only the owner may remove a lock.
            if(lock->owner!=user) return denied("remove lock");
            if(!can_spawn(1)) { r.event="REJECT drop limit"; return r; }
            const auto broken=fg; fg=0;
            if(fixture_tiles.at(index).flags&water) fixture_tiles[index]={water,0,{}};
            else fixture_tiles.erase(index);
            damage.erase(index);
            for(auto& entry:fixture_tiles) if(index && entry.second.parent==index) {
                entry.second.parent=0; entry.second.flags&=uint16_t(~2u);
                r.packets.push_back(lock_update(entry.first));
            }
            r.packets.push_back(tile_change(3,x,y,18)); spawn_drop(r,x,y,broken,1);
            r.event="BREAK lock="+std::to_string(broken); return r;
        }
        // No reach checks. A punch removes foreground first, then background.
        if(item==18) {
            auto planted=trees.find(size_t(y*100+x));
            if(planted!=trees.end()) {
                if(tree_age(planted->second,now)<planted->second.duration) { r.event="REJECT harvest: tree still growing"; return r; }
                if(!can_spawn(2)) { r.event="REJECT harvest: drop limit"; return r; }
                const auto seed=fg; const auto fruit=planted->second.fruit;
                fg=0; trees.erase(planted); damage.erase(size_t(y*100+x));
                r.packets.push_back(tree_update(x,y,-1,0));
                // Deterministic private fixture rewards, not recovered official RNG.
                spawn_drop(r,x,y,uint16_t(seed-1),fruit); spawn_drop(r,x,y,seed,1);
                r.event="HARVEST seed="+std::to_string(seed); return r;
            }
            auto& layer=fg?fg:background[y*100+x];
            if(!layer || layer==6 || layer==8) { r.event="REJECT punch: empty or protected tile"; return r; }
            if(layer>=item_durability.size() || layer>=item_reset_seconds.size()) {
                r.event="REJECT punch: missing durability metadata"; return r;
            }
            const auto limit=item_durability[layer];
            if(!limit) { r.event="REJECT punch: zero durability"; return r; }
            if(!can_spawn(1)) { r.event="REJECT drop limit"; return r; }
            auto& state=damage[size_t(y*100+x)];
            if(state.expires<now) state={};
            bool first=!state.amount;
            state.amount=uint8_t(std::min(unsigned(limit),unsigned(state.amount)+fist_damage));
            state.expires=now+uint64_t(item_reset_seconds[layer])*1000;
            // Subtype8 carries an increment, including the last hit, before removal.
            r.packets.push_back(tile_change(8,x,y,fist_damage,int32_t(actor)));
            if(state.amount<limit) {
                if(fg && fg<item_actions.size() && switches(item_actions[fg],fg,first,state.amount)) {
                    auto& flags=fixture_tiles[index].flags;
                    flags^=64;
                    if(fg==598) r.messages.push_back((flags&64)?"Dragon Gate opened.":"Dragon Gate closed.");
                    if(fg==1276) r.messages.push_back((flags&64)?"Punch Jammer activated.":"Punch Jammer disabled.");
                }
                r.event="DAMAGE item="+std::to_string(layer)+" tile="+std::to_string(x)+","+std::to_string(y)
                    +" damage="+std::to_string(state.amount)+"/"+std::to_string(limit);
                return r;
            }
            damage.erase(size_t(y*100+x));
            const uint16_t broken=layer; layer=0;
            if(&layer==&fg) {
                // Keep area-lock parent metadata; discard the removed foreground's extra.
                auto tile=fixture_tiles.find(index);
                if(tile!=fixture_tiles.end()) {
                    if(!tile->second.parent && !(tile->second.flags&water)) fixture_tiles.erase(tile);
                    else {
                        tile->second.extra.clear();
                        tile->second.flags=uint16_t((tile->second.parent?2:0)|(tile->second.flags&water));
                    }
                }
            }
            r.packets.push_back(tile_change(3,x,y,18));
            spawn_drop(r,x,y,broken,1);
            r.event="BREAK item="+std::to_string(broken)+" tile="+std::to_string(x)+","+std::to_string(y)+" drop="+std::to_string(last_uid);
        } else {
            if(!item || item>=item_actions.size() || item>65535 || item==6 || item==8) {
                r.event="REJECT place: invalid or protected item"; return r;
            }
            const auto action=item_actions[item];
            // 5.63 accepts item 822 over occupied tiles, while a subtype 3 echo
            // would place 822. Toggle water by sending the full resulting tile.
            if(item==822 && action==8) {
                if(!inventory.remove(822,1)) { r.event="REJECT bucket: missing inventory"; return r; }
                auto& tile=fixture_tiles[index];
                tile.flags^=water;
                if(!tile.flags && !tile.parent && tile.extra.empty()) fixture_tiles.erase(index);
                r.personal_packets.push_back(wire::inventory_delta(822,1,0));
                r.packets.push_back(lock_update(index,now));
                r.inventory_changed=true;
                r.event="WATER bucket tile="+std::to_string(x)+","+std::to_string(y);
                return r;
            }
            // Deliberately simplified private fixture: all four grow sprays mature instantly.
            // IDs/actions come from the selected modern catalog, not native behavior recovery.
            if(action==8 && (item==228 || item==1062 || item==1778 || item==10672)) {
                const auto planted=trees.find(index);
                if(planted==trees.end() || (fixture_tiles.count(index) && !fixture_tiles.at(index).extra.empty()) || fg>=item_actions.size() || item_actions[fg]!=19) {
                    r.event="REJECT fertilizer: not an ordinary tree";
                    r.messages.push_back("Use fertilizer on a growing tree."); return r;
                }
                auto& tree=planted->second;
                if(tree_age(tree,now)>=tree.duration || tree.duration>uint32_t(INT32_MAX)) {
                    r.event="REJECT fertilizer: mature or unsupported tree";
                    r.messages.push_back("This tree is already mature or cannot be fertilized."); return r;
                }
                if(!inventory.remove(uint16_t(item),1)) { r.event="REJECT fertilizer: missing inventory"; return r; }
                tree.initial_age=tree.duration; tree.planted=now; tree.mature_sent=true;
                auto delta=tile_change(13,0,0,item); delta[6]=1;
                r.personal_packets.push_back(delta);
                r.packets.push_back(tree_update(x,y,int32_t(tree.duration),tree.fruit));
                r.inventory_changed=true;
                r.event="FERTILIZE item="+std::to_string(item)+" tile="+std::to_string(x)+","+std::to_string(y);
                return r;
            }
            if(is_world_lock(uint16_t(item))) {
                // 11072 remains a recognized lock ID but is a placeholder (action 17) in v27.
                if(action!=3 || user<=0) { r.event="REJECT lock: invalid metadata or owner"; return r; }
                if(fg || controlling_lock(index)) { r.event="REJECT lock: occupied tile or world already locked"; return r; }
                if(!inventory.remove(uint16_t(item),1)) { r.event="REJECT lock: missing inventory"; return r; }
                set_lock(index,uint16_t(item),user);
                r.personal_packets.push_back(wire::inventory_delta(uint16_t(item),1,0));
                r.packets.push_back(lock_update(index)); r.inventory_changed=true;
                r.event="PLACE world lock owner="+std::to_string(user); return r;
            }
            if(action==19) {
                if(fg) {
                    const auto planted=trees.find(index);
                    if(planted==trees.end() || (fixture_tiles.count(index) && !fixture_tiles.at(index).extra.empty())) {
                        r.event="REJECT splice: target is not an ordinary tree"; return r;
                    }
                    if(tree_age(planted->second,now)>=planted->second.duration) {
                        r.event="REJECT splice: mature tree";
                        r.messages.push_back("This tree is already mature; harvest it first."); return r;
                    }
                    const auto key=std::make_pair(std::min(fg,uint16_t(item)),std::max(fg,uint16_t(item)));
                    const auto recipe=splice_recipes.find({key.first,key.second});
                    if(recipe==splice_recipes.end()) {
                        r.event="REJECT splice: unknown recipe";
                        r.messages.push_back("These seeds do not have a supported splice recipe on this test server."); return r;
                    }
                    const auto result=recipe->second;
                    if(result>=item_actions.size() || item_actions[result]!=19 || result>=item_grow_seconds.size()) {
                        r.event="REJECT splice: result metadata missing"; return r;
                    }
                    if(!inventory.remove(uint16_t(item),1)) { r.event="REJECT splice: missing inventory"; return r; }
                    const auto first=fg;
                    fg=result;
                    planted->second=Tree{now,item_grow_seconds[result],4,false};
                    damage.erase(index);
                    auto delta=tile_change(13,0,0,item); delta[6]=1;
                    r.personal_packets.push_back(delta);
                    r.packets.push_back(lock_update(index,now));
                    r.inventory_changed=true;
                    r.messages.push_back("The seeds spliced into a new tree!");
                    r.event="SPLICE seeds="+std::to_string(first)+","+std::to_string(item)+" result="+std::to_string(result);
                    return r;
                }
                if(fg || y>=59 || item>=item_grow_seconds.size() || item>=item_collision.size()) {
                    r.event="REJECT seed: occupied tile or missing metadata"; return r;
                }
                const auto below=foreground[(y+1)*100+x];
                // Limited fixture support policy: solid, platform or closed-door terrain.
                if(below>=item_collision.size() || (item_collision[below]!=1 && item_collision[below]!=2 && item_collision[below]!=4)) {
                    r.event="REJECT seed: needs ground below"; return r;
                }
                if(!inventory.remove(uint16_t(item),1)) { r.event="REJECT seed: missing inventory"; return r; }
                fg=uint16_t(item); trees.emplace(size_t(y*100+x),Tree{now,item_grow_seconds[item],3,false});
                auto planted=tile_change(3,x,y,item,int32_t(actor)); planted[7]=3;
                r.packets.push_back(planted); r.inventory_changed=true;
                r.event="PLANT seed="+std::to_string(item)+" grow-seconds="+std::to_string(item_grow_seconds[item]); return r;
            }
            // Tile types without serialized extra data. Tools, clothing, seeds,
            // doors, signs and locks require their own gameplay/extra handlers.
            switch(action) {
                case 6: case 7: case 9: case 11: case 12: case 14: case 16:
                case 17: case 18: case 21: case 22: case 24: case 25:
                case 28: case 29: case 136: break;
                default: r.event="REJECT place: item requires special gameplay"; return r;
            }
            auto& layer=action==18?background[y*100+x]:fg;
            if(layer || !inventory.remove(uint16_t(item),1)) {
                r.event="REJECT place: occupied layer or missing inventory"; return r;
            }
            layer=uint16_t(item);
            damage.erase(size_t(y*100+x));
            // Actor's client consumes one item when handling subtype 3 placement.
            r.packets.push_back(tile_change(3,x,y,item,int32_t(actor)));
            r.inventory_changed=true;
            r.event="PLACE item="+std::to_string(item)+" tile="+std::to_string(x)+","+std::to_string(y);
        }
        return r;
    }
    Result collect(uint32_t uid,Inventory& inventory,uint32_t actor,std::optional<int32_t> /*user_id*/={}) {
        Result r; auto i=drops.find(uid);
        if(i==drops.end()) { r.event="REJECT pickup unknown/already collected UID="+std::to_string(uid); return r; }
        const auto& drop=i->second;
        // World locks govern edits. Guests may collect and drop objects.
        if(!valid_drop_position(drop.x,drop.y)) return denied("pickup coordinates");
        if(!inventory.add(i->second.item,i->second.amount)) { r.event="REJECT pickup stack full or inventory full"; return r; }
        // No reach validation. Client subtype 14 adds the removed object's count
        // to the matching local avatar's inventory; don't send an extra delta.
        auto b=wire::update(14,{},int32_t(actor),int32_t(uid)); wire::put32(b,12,UINT32_MAX);
        r.packets.push_back(b); drops.erase(i); r.inventory_changed=true;
        r.event="PICKUP UID="+std::to_string(uid); return r;
    }
    Result command(const std::string& text,Inventory& inventory,uint32_t item_count,float x,float y,
                   const std::vector<std::string>& item_names={},std::optional<int32_t> /*user_id*/={}) {
        Result r; std::istringstream input(text); std::string name,id_text,amount_text,extra;
        input>>name;
        if(name=="/help" || name=="/commands") {
            r.event="Commands: /find name, /give id amount, /drop id amount, /trash id amount, /inventory, /help. Stack limit: 200; inventory: 100 slots. Fist/wrench are permanent."; return r;
        }
        if(name=="/inventory" || name=="/inv") {
            r.event="Inventory: 18 x1, 32 x1";
            if(inventory.dirt) r.event+=", 2 x"+std::to_string(inventory.dirt);
            for(const auto& entry:inventory.items) r.event+=", "+std::to_string(entry.first)+" x"+std::to_string(entry.second);
            return r;
        }
        if(name=="/find") {
            std::string query;
            input>>std::ws;
            std::getline(input,query);
            while(!query.empty() && std::isspace(static_cast<unsigned char>(query.back()))) query.pop_back();
            if(query.empty()) { r.event="Usage: /find name."; return r; }
            auto lower=[](const std::string& value) {
                std::string result=value;
                for(char& c:result) c=static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
                return result;
            };
            const auto needle=lower(query);
            unsigned matches=0;
            for(size_t id=0;id<item_names.size();++id) {
                if(lower(item_names[id]).find(needle)==std::string::npos) continue;
                r.messages.push_back(std::to_string(id)+" - "+item_names[id]);
                ++matches;
            }
            r.event=matches?"find query="+query+" matches="+std::to_string(matches):"No items found for '"+query+"'.";
            if(!matches) r.messages.push_back(r.event);
            return r;
        }
        if(name!="/give" && name!="/drop" && name!="/trash") { r.event="Unknown command. Type /help."; return r; }
        auto number=[](const std::string& value,unsigned& out) {
            if(value.empty() || value.size()>5) return false;
            out=0;
            for(char c:value) { if(c<'0'||c>'9') return false; out=out*10+unsigned(c-'0'); }
            return true;
        };
        unsigned id=0,amount=0; input>>id_text>>amount_text;
        if(input>>extra || !number(id_text,id) || !number(amount_text,amount) || !amount || amount>200) {
            r.event="Usage: "+name+" id amount (amount 1..200)."; return r;
        }
        if(!id || id>=item_count || id>65535 || id==18 || id==32) {
            r.event="Invalid item ID or permanent tool. Loaded IDs: 1.."+std::to_string(item_count?item_count-1:0)+"."; return r;
        }
        if(name=="/give") {
            if(!inventory.add(uint16_t(id),amount)) { r.event="Cannot give: stack would exceed 200 or inventory is full."; return r; }
        } else {
            if(name=="/drop" && !valid_drop_position(x,y)) return denied("drop");
            if(name=="/drop" && !can_spawn(1)) { r.event="Cannot drop: world object limit reached."; return r; }
            if(!inventory.remove(uint16_t(id),amount)) { r.event="You do not have that amount."; return r; }
            if(name=="/drop") spawn_at(r,x,y,uint16_t(id),uint8_t(amount));
        }
        r.inventory_changed=true;
        r.event=name.substr(1)+": item "+std::to_string(id)+" x"+std::to_string(amount)+".";
        return r;
    }
};
} // namespace gameplay
