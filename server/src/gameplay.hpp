#pragma once
#include "../data/providers.hpp"
#include <cctype>
#include <map>
#include <sstream>
#include <chrono>
#include <algorithm>
#include <optional>
#include <cmath>
#include <random>
#include <set>
#include <ctime>
#include "protocol.hpp"
#include "item_rules.hpp"
#include "../data/splice-recipes.hpp"

// Wire layouts follow the 5.63 client. Gameplay rules (damage, rewards, XP,
// trees, drops) follow the historical server export; function names and
// addresses are in docs/research/server-parity/world-tiles.md.
namespace gameplay {
struct Drop { uint32_t uid; float x,y; uint16_t item=2; uint8_t amount=1; };
struct Inventory {
    uint8_t dirt=0;
    std::map<uint16_t,uint8_t> items;
    // Backpack size including fist and wrench. Sessions start at the
    // historical 16 (store upgrade_backpack adds 10, up to 196).
    unsigned slots=100;
    unsigned quantity(uint16_t id) const {
        if(id==18 || id==32) return 1;
        if(id==2) return dirt;
        auto i=items.find(id); return i==items.end()?0:i->second;
    }
    bool add(uint16_t id,unsigned amount) {
        if(!id || id==18 || id==32 || !amount || amount>200 || quantity(id)+amount>200) return false;
        if(!quantity(id) && items.size()+2+(dirt?1:0)>=slots) return false;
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
        wire::Writer w(7+4*(items.size()+3)); w.u8(1); w.u32(slots); w.u16(uint16_t(items.size()+2+(dirt?1:0)));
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
    unsigned gems=0, xp=0; // Gem pickups and experience earned by the actor.
    // World-wide console lines; the session replaces {name} with the actor's name.
    std::vector<std::string> broadcasts;
    // Lock owner when an edit was refused by a lock ("That area is owned by ...").
    int32_t locked_by=0;
    int planted=-1; // tile of a tree planted or spliced by this edit
    // Tile families (tile_families.hpp after_edit): positioned sounds for the world,
    // private bubbles for the actor, a current-weather change, the broken foreground
    // and a picked-up object (camera log).
    std::vector<std::string> sounds, bubbles;
    bool weather_changed=false;
    uint16_t broken=0; int broken_index=-1, placed_index=-1; // foreground tile broken or placed
    uint16_t picked_item=0; unsigned picked_amount=0;
    // Credits earned by the edit: 'q' Epic Quest, 'a' achievement, 'e' egged (world_effects.hpp).
    std::vector<std::pair<char,int>> credits;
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
    std::vector<uint16_t> item_flags, item_rarity;
    std::vector<std::string> item_names;
    // Providers (extra type 9): setup_provider rows whose name matches the catalog.
    std::map<uint16_t,const providers::Provider*> provider_items;
    item_data::Table item_table; // server-only item fields (item_rules.hpp)
    struct ProviderState { uint64_t planted=0; uint32_t initial_age=0, duration=0; };
    std::map<size_t,ProviderState> provider_tiles;
    void configure_providers() {
        item_table.configure(item_names);
        provider_items.clear();
        for(const auto& row:providers::table)
            if(row.id!=5318 && row.id<item_names.size() && item_names[row.id]==row.name) provider_items[row.id]=&row;
    }
    uint32_t provider_age(const ProviderState& p,uint64_t now) const {
        return uint32_t(std::min<uint64_t>(p.duration,p.initial_age+(now>p.planted?(now-p.planted)/1000:0)));
    }
    // World loads keep provider tiles; their timers restart empty.
    void restore_providers(uint64_t now) {
        for(size_t i=0;i<foreground.size();++i) if(provider_items.count(foreground[i]) && !provider_tiles.count(i))
            provider_tiles[i]={now,0,provider_items.at(foreground[i])->minutes*60};
        restore_timed(now);
    }
    std::vector<uint8_t> item_max;
    // ItemInfo flags (historical server and items.dat agree).
    static constexpr uint16_t seedless=0x04, permanent=0x08, dropless=0x10, world_locked_only=0x80, untradeable=0x8000;
    std::string name_of(uint16_t id) const { return id<item_names.size()?item_names[id]:"item "+std::to_string(id); }
    // Background layer items (World::HandlePacketTileChangeRequest @0073c800; client interaction.rs).
    static bool background_action(uint8_t action) { return action==18 || action==22 || action==23 || action==28; }
    bool untradeable_blocks() const {
        for(size_t i=0;i<foreground.size();++i)
            if((flags_of(foreground[i])&untradeable) || (flags_of(background[i])&untradeable)) return true;
        return false;
    }
    std::optional<int32_t> world_owner() const {
        const auto lock=world_lock();
        if(!lock) return {};
        const auto info=lock_at(*lock);
        if(!info) return {};
        return info->owner;
    }
    // Placement rules from the HandleTileChangeRequest place path (world-tiles.md section 3).
    std::string placement_problem(size_t index,uint16_t item,int32_t user) const {
        const auto flags=flags_of(item);
        const auto action=item<item_actions.size()?item_actions[item]:0;
        if((flags&untradeable) && world_owner()!=std::optional<int32_t>(user)) return "Only the world's owner can place Untradeable items.";
        const auto controller=controlling_lock(index);
        const auto lock=controller?lock_at(*controller):std::nullopt;
        if(flags&world_locked_only) {
            if(!world_lock()) return "This item can only be used in World-Locked worlds!";
            if(lock && lock->public_access) return "This item can't be placed in areas designated as public!";
        }
        static constexpr uint16_t strangers[]={226,1276,1278,3616,3750,4758,4992,4884};
        const bool guarded=std::find(std::begin(strangers),std::end(strangers),item)!=std::end(strangers)
            || action==41 || action==81 || action==89;
        if(guarded && lock && lock->public_access && lock->owner!=user
           && std::find(lock->access.begin(),lock->access.end(),user)==lock->access.end())
            return "This item can't be used by strangers in locked areas that are marked public.";
        // Jammer duplicates (HandleTileChangeRequest asm 5b5476..5b59ba).
        if(item==226 || item==1276 || item==1278 || item==4884) {
            const char* name=item==226?"Signal Jammer":item==1276?"Punch Jammer":item==1278?"Zombie Jammer":"Balloon Jammer";
            if(std::count(foreground.begin(),foreground.end(),item))
                return std::string("This world already has a `$")+name+"`` somewhere on it, installing two would be dangerous!";
        }
        // VIP Entrance (asm 5b12dd): only the actual owner may place one.
        if(action==84 && !actual_owner(index,user))
            return "Only the world owner can place a VIP Entrance, since only the world owner can destroy one.";
        // Special weather machines (asm 5b12f8): one of each item id per world.
        if((action==81 || action==89) && std::count(foreground.begin(),foreground.end(),item))
            return "``You can only have one "+name_of(item)+" in a world.";
        static constexpr std::pair<uint16_t,const char*> one_per_world[]={ // HandleTileChangeRequest asm 5b5476..5b5e00
            {3616,"This world already has a `$Guardian Pineapple`` somewhere on it, installing two would be dangerous!"},
            {4758,"This world already has a `$Mini-Mod`` somewhere on it, two of them would just argue about the rules!"},
            {4992,"This world already has an `$Antigravity Generator``, two of them would launch everybody into space!"},
            {3750,"This world already has a `$Ghost Charm`` somewhere on it, installing two would be dangerous!"},
            {2072,"This world already has a `$Xenonite Crystal`` somewhere on it. Don't irradiate your friends!"},
            {3072,"This world already has a `$Firehouse`` somewhere on it. It's as fire-safe as you can get!"}};
        for(const auto& [id,text]:one_per_world) if(item==id && std::count(foreground.begin(),foreground.end(),item)) return text;
        if(item==1436 && std::count(foreground.begin(),foreground.end(),uint16_t(1436))>=8)
            return "This world already has 8 `$Security Cameras``, that's the limit!";
        return builder_lock_problem(index,user,false);
    }
    // Builder's Lock 4994: build-only (0x40) blocks breaking, otherwise placing; 0x80 limits admins too.
    std::string builder_lock_problem(size_t index,int32_t user,bool punching) const {
        const auto controller=controlling_lock(index);
        if(!controller || foreground[*controller]!=4994) return "";
        const auto lock=lock_at(*controller);
        if(!lock || lock->owner==user) return "";
        const bool admin=std::find(lock->access.begin(),lock->access.end(),user)!=lock->access.end();
        if(admin && !(lock->flags&0x80)) return "";
        if(punching && (lock->flags&0x40)) return "This lock allows building only!";
        if(!punching && !(lock->flags&0x40)) return "This lock allows breaking only!";
        return "";
    }
    static constexpr uint16_t gem_item=112;
    uint16_t flags_of(uint16_t id) const { return id<item_flags.size()?item_flags[id]:0; }
    unsigned rarity_of(uint16_t id) const { return id<item_rarity.size()?item_rarity[id]:1; }
    unsigned max_stack(uint16_t id) const { return id<item_max.size() && item_max[id]?item_max[id]:200; }
    std::mt19937 rng{std::random_device{}()};
    // Random @0049e530, RandomRange @0049e550, RandomRangeFloat @0049e580, GiveOrTake @0049e5d0.
    int random(int n) { return n<=0?0:int(rng()%unsigned(n)); }
    int random_range(int a,int b) { return a>=b?a:a+random(b-a); }
    float random_float(float a,float b) { return a+(b-a)*float(rng()%(1u<<24))/float(1u<<24); }
    int give_or_take(int n) { return n<=0?0:random(2*n)-n; }
    // Explicit unordered seed pairs; items.dat contains no recipe data.
    // Captured modern TX264/RX268-269: Lava + Cave Background -> Lava Rock.
    // Refusal text for a holiday-only splice result (item flag 0x4000); set by growch.hpp.
    inline static std::string (*holiday_splice)(int)=nullptr;
    // Seasonal harvest rules (seasonal_systems.hpp); true when the tree yields nothing more.
    inline static bool (*harvest_special)(World&,Result&,int,int,uint16_t,unsigned&,bool&)=nullptr;
    // Smashed blocks with their own drops (true = nothing else drops), provider yields
    // (true = already handed out) and splices that need more than a recipe (result seed or 0).
    inline static bool (*break_special)(World&,Result&,int,int,uint16_t)=nullptr;
    inline static bool (*provider_special)(World&,Result&,int,int,uint16_t,uint16_t&,unsigned&)=nullptr;
    inline static uint16_t (*splice_special)(World&,Result&,uint16_t,uint16_t,size_t,bool known)=nullptr;
    // What stood on the foreground broken last.
    wire::Bytes broken_extra;
    // Balloon Warz (faction_warz.hpp): jammers that switch after a countdown, and Filling Station yields.
    inline static bool (*delay_toggle)(uint16_t,size_t)=nullptr;
    inline static bool (*provider_yield)(uint16_t,uint16_t&,std::string&)=nullptr;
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
    static constexpr uint16_t water=0x400, fire=0x1000;
    uint64_t next_fire_update=0, next_hourly=0;
    // OnHourlyMaint @00588e30: these tiles vanish 86 400 s after placement.
    static bool timed_tile(uint16_t id) { return id==2302 || id==3554 || id==3682; }
    std::map<size_t,uint64_t> timed_tiles;
    void hourly_maintenance(Result& r,uint64_t now) {
        for(auto it=timed_tiles.begin();it!=timed_tiles.end();) {
            const auto index=it->first;
            if(!timed_tile(foreground[index])) { it=timed_tiles.erase(it); continue; }
            if(now-it->second<86400000ull) { ++it; continue; }
            foreground[index]=0; damage.erase(index);
            if(auto tile=fixture_tiles.find(index); tile!=fixture_tiles.end()) {
                tile->second.extra.clear(); tile->second.flags&=uint16_t(2|water);
                if(!tile->second.flags && !tile->second.parent) fixture_tiles.erase(tile);
            }
            r.packets.push_back(lock_update(index,now));
            it=timed_tiles.erase(it);
        }
    }
    std::vector<size_t> burning() const {
        std::vector<size_t> out;
        for(const auto& [i,tile]:fixture_tiles) if(tile.flags&fire) out.push_back(i);
        return out;
    }
    void set_fire(size_t index,bool on) {
        auto& tile=fixture_tiles[index];
        tile.flags=uint16_t(on?(tile.flags|fire):(tile.flags&~fire));
        if(!tile.flags && !tile.parent && tile.extra.empty()) fixture_tiles.erase(index);
    }
    // GameWorld::UpdateFires @0059fd60, every 8 000 ms.
    void update_fires(Result& r,uint64_t now) {
        auto fires=burning();
        if(fires.empty()) return;
        if(std::count(foreground.begin(),foreground.end(),uint16_t(3072))) {
            // A Firehouse puts out up to 8 fires per pass.
            for(size_t n=0;n<8 && !fires.empty();++n) {
                const auto pick=size_t(random(int(fires.size())));
                set_fire(fires[pick],false); r.packets.push_back(lock_update(fires[pick],now));
                fires.erase(fires.begin()+long(pick));
            }
            return;
        }
        const int picks=std::min(10,random_range(1,std::max(1,int(fires.size())/5)));
        for(int n=0;n<picks && !fires.empty();++n) {
            const auto index=fires[size_t(random(int(fires.size())))];
            if(!(fixture_tiles.count(index) && (fixture_tiles.at(index).flags&fire))) continue;
            if(random(7)==0) { set_fire(index,false); r.packets.push_back(lock_update(index,now)); continue; }
            if(burning().size()>=200) continue;
            for(int attempt=0;attempt<3;++attempt) {
                const int roll=random(10);
                int x=int(index%100), y=int(index/100);
                if(roll<2) --x; else if(roll<4) ++x; else if(roll==4) ++y; else if(roll<8) --y; else continue;
                if(x<0 || x>=100 || y<0 || y>=60) continue;
                const auto target=size_t(y*100+x);
                const auto tile=fixture_tiles.find(target);
                const auto flags=tile==fixture_tiles.end()?0:tile->second.flags;
                if((!foreground[target] && !background[target]) || (flags&(fire|water)) || is_world_lock(foreground[target])
                   || area_lock_power(foreground[target]) || foreground[target]==6 || foreground[target]==8) continue;
                set_fire(target,true); r.packets.push_back(lock_update(target,now));
            }
        }
    }
    struct FixtureTile { uint16_t flags=0,parent=0; wire::Bytes extra; };
    // Weather id of a machine: ItemInfo+0x7c, `anim_ms` in the historical item_definitions
    // (ItemInfoManager::Load @0077b450). The 5.63 catalog carries the same field (5.43
    // m_effectTimeMS, ItemInfo+0x10c; WorldRenderer compares it with the active weather), so
    // newer machines need no table: all 22 historical ids agree with it.
    std::vector<uint32_t> item_effect_ms;
    static constexpr uint16_t epoch_machine=5958; // cycles weathers through tile flag 0x40 in 5.43, not ported
    uint16_t machine_weather(uint16_t id) const {
        if(id==epoch_machine || id>=item_actions.size() || !weather_action(item_actions[id]) || id>=item_effect_ms.size()) return 0;
        return item_effect_ms[id]<256?uint16_t(item_effect_ms[id]):0;
    }
    // HandleTileChangeRequest @005afa70 (asm 5b2111): actions 41, 81 and 89.
    static bool weather_action(uint8_t action) { return action==41 || action==81 || action==89; }
    // Current weather (World+0x78), sent with OnSetCurrentWeather; `weather` is the base.
    uint16_t current_weather=0;
    // Extras whose u32 the client keeps counting (TileExtra::GetGrowth @00796290):
    // Giving Tree 28 counts up at byte 2; Forge 27, Steam Engine 38 and Fossil Prep 50 count down at byte 1.
    struct Timed { uint64_t since=0; uint32_t base=0; };
    std::map<size_t,Timed> timed;
    static std::optional<std::pair<size_t,bool>> timed_layout(const wire::Bytes& e) {
        if(e.size()==7 && e[0]==28) return std::make_pair(size_t(2),false);
        if(e.size()==5 && (e[0]==27 || e[0]==38 || e[0]==50)) return std::make_pair(size_t(1),true);
        if(e.size()==6 && e[0]==26) return std::make_pair(size_t(2),false); // Solar Collector
        if(e.size()==5 && e[0]==57) return std::make_pair(size_t(1),false); // Geiger Charger
        return {};
    }
    uint32_t timed_value(size_t index,uint64_t now) const {
        const auto tile=fixture_tiles.find(index);
        if(tile==fixture_tiles.end()) return 0;
        const auto layout=timed_layout(tile->second.extra);
        if(!layout) return 0;
        const auto stored=wire::at32(tile->second.extra.data()+layout->first);
        const auto t=timed.find(index);
        if(t==timed.end()) return stored;
        const auto seconds=now>t->second.since?(now-t->second.since)/1000:0;
        if(layout->second) return seconds>=t->second.base?0:uint32_t(t->second.base-seconds);
        return uint32_t(std::min<uint64_t>(UINT32_MAX,t->second.base+seconds));
    }
    void set_timed(size_t index,uint32_t value,uint64_t now) {
        auto& tile=fixture_tiles[index];
        const auto layout=timed_layout(tile.extra);
        if(!layout) return;
        wire::put32(tile.extra,layout->first,value);
        timed[index]={now,value};
    }
    // Restart the clocks of loaded tiles; write the running values back before saves.
    void restore_timed(uint64_t now) {
        timed.clear();
        for(const auto& [i,tile]:fixture_tiles) if(timed_layout(tile.extra)) timed[i]={now,wire::at32(tile.extra.data()+timed_layout(tile.extra)->first)};
    }
    void commit_timed(uint64_t now) {
        for(auto it=timed.begin();it!=timed.end();) {
            if(!fixture_tiles.count(it->first) || !timed_layout(fixture_tiles.at(it->first).extra)) { it=timed.erase(it); continue; }
            const auto value=timed_value(it->first,now);
            auto& extra=fixture_tiles.at(it->first).extra;
            wire::put32(extra,timed_layout(extra)->first,value);
            it->second={now,value}; ++it;
        }
    }
    // Default extras for the families placed here (TileExtra::Init @007957d0), written in the
    // 5.63 layouts client/src/modern_extra.rs parses. Server-side contents stay in tile_families.hpp.
    std::optional<wire::Bytes> initial_extra(uint8_t action,size_t index) const {
        wire::Writer e(32);
        switch(action) {
            case 40: e.u8(10); e.u32(0); e.u8(0x7f); break;                           // Achievement Block, blank
            case 54: e.u8(18); e.u8(0); e.u32(0); break;                              // Xenonite Crystal, nothing forced or blocked
            case 63: e.u8(25); e.u8(0); e.u32(0); break;                              // Fish Tank Port
            case 66: e.u8(27); e.u32(0); break;                                       // Forge, degrees
            case 65: e.u8(26); e.u8(0x18); e.u32(0); break;                           // Solar Collector, planting and splicing
            case 76: e.u8(35); e.u32(0); e.str16(""); break;                          // Art Canvas
            case 77: e.u8(36); e.str16(""); e.u32(0); e.u32(0); e.u32(0); break;      // Battle Pet Cage
            case 87: e.u8(47); e.str16(""); e.u32(0); e.u8(0); break;                 // fish mount
            case 88: e.u8(48); e.str16(""); for(int n=0;n<4;++n) e.u32(0); e.u16(0); e.u16(0); e.u16(0); e.u32(0); break; // portrait
            case 93: e.u8(52); break;                                                 // Howler, settings stay here
            case 92: e.u8(51); break;                                                 // DNA Processor, contents stay here
            case 99: e.u8(56); e.str16(""); e.u32(100); break;                        // Audio Gear and Racks
            case 100: e.u8(57); e.u32(0); break;                                      // Geiger Charger
            case 103: case 104: case 105: case 106: e.u8(60); e.u32(0); e.u8(uint8_t(action-103)); break; // Balloon-O-Matic, team
            case 50: e.u8(7); e.str16(""); e.str16(""); e.str16(""); e.u8(0); break;   // security camera
            case 67: e.u8(28); e.u8(0); e.u32(0); e.u8(0); break;                    // Giving Tree
            case 68: e.u8(29); break;                                                 // Giving Tree Stump
            case 71: e.u8(30); e.u8(0); e.u32(0); break;                              // Steam Organ
            case 79: e.u8(38); e.u32(0); break;                                       // Steam Engine
            case 81: e.u8(40); e.u32(0x4080ff00u); break;                             // weather, one setting
            case 82: e.u8(41); e.u32(0); break;                                       // Spirit Storage Unit, ghost count
            case 84: {                                                                // VIP Entrance
                // Owner = the world lock's owner, -1 without one (HandleTileChangeRequest @5b4d75).
                const auto owner=world_owner();
                e.u8(44); e.u8(0); e.u32(uint32_t(owner.value_or(-1))); e.u32(0); break;
            }
            case 83: e.u8(43); for(int n=0;n<4;++n) e.u32(0); break;                  // Display Shelf, four items
            case 85: e.u8(45); break;                                                 // Challenge Timer, no network payload
            case 86: e.u8(33); break;                                                 // Challenge Flag, same
            case 89: e.u8(49); e.u32(2); e.u32(50); e.u8(0); break;                   // weather, several settings
            case 91: e.u8(50); e.u32(0); break;                                       // Fossil Prep Station
            case 97: e.u8(54); e.str16(""); break;                                    // storage box
            case 98: e.u8(55); e.u32(0); e.u32(0); e.u32(0); e.u32(0); e.u32(0); break; // oven: off, empty
            default: return {};
        }
        (void)index;
        return e.data;
    }
    // Tile::PlayerIsActualOwner: true outside any lock, else the governing lock's owner.
    bool actual_owner(size_t index,int32_t user) const {
        const auto controller=controlling_lock(index);
        if(!controller) return true;
        const auto lock=lock_at(*controller);
        return !lock || lock->owner==user;
    }
    // Fossil drops spawned from an exposed rock that nobody has picked up (inventory bit 4).
    std::set<uint32_t> fresh_fossils;
    // FossilVersionOfRock @00775910 / RegularVersionOfFossilRock @007758b0.
    static uint16_t fossil_of(uint16_t rock) {
        switch(rock) { case 10: return 3918; case 944: return 3920; case 1538: return 3922;
                       case 2492: return 3924; case 1134: return 3926; case 3930: return 3928; default: return 0; }
    }
    static uint16_t rock_of(uint16_t fossil) {
        switch(fossil) { case 3918: return 10; case 3920: return 944; case 3922: return 1538;
                         case 3924: return 2492; case 3926: return 1134; case 3928: return 3930; default: return 0; }
    }
    // Authoritative serialized extras/parents; also used by the controlled door fixture.
    std::map<size_t,FixtureTile> fixture_tiles;
    // Lock extra flag byte: 0x01 ignore empty air, 0x10 disable music, 0x20 invisible
    // music, 0x40 build only / silence, 0x80 admins limited / rainbows.
    struct Lock { int32_t owner; std::vector<int32_t> access; bool public_access=false; uint8_t flags=0; };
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
    // Area locks and their power (set_lock_power): Small 10, Big 48, Huge 200, Builder's 200.
    static unsigned area_lock_power(uint16_t id) {
        switch(id) { case 202: return 10; case 204: return 48; case 206: case 4994: return 200; default: return 0; }
    }
    // WorldTileMap::AddTilesThisWouldLock @00742ba0: grow outward one ring at a
    // time, always taking the nearest (Manhattan) tile connected to the area.
    std::vector<size_t> tiles_this_would_lock(size_t lock,unsigned power,bool ignore_air=false) const {
        std::vector<size_t> area;
        std::vector<bool> taken(foreground.size());
        const int lx=int(lock%100), ly=int(lock/100);
        auto parented=[&](size_t i) {
            const auto t=fixture_tiles.find(i);
            return t!=fixture_tiles.end() && t->second.parent;
        };
        for(int r=1;area.size()<power && r<100;++r) {
            bool added=false;
            for(;;) {
                std::optional<size_t> best; int best_d=INT32_MAX;
                for(int x=lx-r;x<=lx+r;++x) for(int y=ly-r;y<=ly+r;++y) {
                    if(x<0 || y<0 || x>=100 || y>=60) continue;
                    const auto i=size_t(y*100+x);
                    if(i==lock || taken[i] || parented(i) || lock_at(i)) continue;
                    if(foreground[i]==6 || foreground[i]==8) continue;
                    if(ignore_air && !foreground[i] && !background[i]) continue;
                    bool connected=false;
                    for(auto [dx,dy]:{std::pair{1,0},{-1,0},{0,1},{0,-1}}) {
                        const int nx=x+dx, ny=y+dy;
                        if(nx<0 || ny<0 || nx>=100 || ny>=60) continue;
                        const auto n=size_t(ny*100+nx);
                        if(n==lock || taken[n]) { connected=true; break; }
                    }
                    if(!connected) continue;
                    const int d=std::abs(x-lx)+std::abs(y-ly);
                    if(d<best_d) { best_d=d; best=i; }
                }
                if(!best) break;
                taken[*best]=true; area.push_back(*best); added=true;
                if(area.size()==power) return area;
            }
            if(!added) break;
        }
        return area;
    }
    // Re-apply an area lock (recalcLock): drop current children, fill again.
    std::vector<size_t> reapply_area_lock(size_t index) {
        const auto lock=lock_at(index);
        if(!lock) return {};
        for(auto& [i,tile]:fixture_tiles) if(tile.parent==index) { tile.parent=0; tile.flags&=uint16_t(~2u); }
        const auto area=tiles_this_would_lock(index,area_lock_power(foreground[index]),(lock->flags&1)!=0);
        for(auto child:area) { auto& tile=fixture_tiles[child]; tile.parent=uint16_t(index); tile.flags|=2; }
        return area;
    }
    // GameWorld::DropEssenceAndDayBlock @0059b6a0: chance 35*min(rarity,100)/100000.
    void essence_and_day_block(Result& r,int x,int y,uint16_t broken) {
        if(flags_of(broken)&permanent) return;
        const auto rarity=std::min(rarity_of(broken),100u);
        if(random(100000)>=int(35*rarity)) return;
        const auto day=unsigned(std::time(nullptr)/86400);
        const int pick=random(17500+7500+1);
        uint16_t item;
        if(pick<17500) item=uint16_t(5032+2*(day%7));
        else if(pick<25000) { static constexpr uint16_t essences[]={5028,5024,5030,5026}; item=essences[random(4)]; } // class field absent [U]
        else item=5018;
        if(item<item_actions.size()) spawn_scattered(r,x,y,item,1);
    }
    std::optional<Lock> lock_at(size_t index) const {
        const auto tile=fixture_tiles.find(index);
        if(index>=foreground.size() || tile==fixture_tiles.end()) return {};
        const auto& bytes=tile->second.extra;
        if(!(tile->second.flags&1) || bytes.size()<10 || bytes[0]!=3) return {};
        const auto count=wire::at32(bytes.data()+6);
        // The trailing two words cannot be consumed as extra player IDs.
        if(count>max_access || bytes.size()!=18+4*size_t(count)) return {};
        Lock lock{int32_t(wire::at32(bytes.data()+2)),{},(tile->second.flags&0x80)!=0,bytes[1]};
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
    void set_lock(size_t index,uint16_t id,int32_t owner,const std::vector<int32_t>& access={},bool public_access=false,
                  uint8_t lock_flags=0) {
        if(index>=foreground.size()) throw std::runtime_error("lock outside world");
        if(access.size()>max_access) throw std::runtime_error("too many lock access entries");
        wire::Writer extra(18+4*max_access); extra.u8(3); extra.u8(lock_flags); extra.u32(uint32_t(owner));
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
        const auto provider=provider_tiles.find(index);
        const bool door=foreground.at(index)==6; // item 6 is only ever the main door
        const uint16_t parent=custom==fixture_tiles.end()?0:custom->second.parent;
        // Water and area-lock links can coexist with computed door and tree extras.
        const bool stored=custom!=fixture_tiles.end() && !custom->second.extra.empty();
        uint16_t flags=custom!=fixture_tiles.end()?uint16_t(custom->second.flags|(parent?2:0)):0;
        if(!stored) flags|=tree!=trees.end()?0x11:((door || provider!=provider_tiles.end())?1:0);
        data.u16(foreground.at(index)); data.u16(background.at(index)); data.u16(0); data.u16(flags);
        if(flags&2) data.u16(parent);
        if(stored && timed.count(index)) {
            auto extra=custom->second.extra;
            wire::put32(extra,timed_layout(extra)->first,timed_value(index,now));
            data.raw(extra);
        } else if(stored) data.raw(custom->second.extra);
        else if(door) {data.u8(1);data.str16("EXIT");data.u8(0);}
        else if(provider!=provider_tiles.end()) {data.u8(9);data.u32(provider_age(provider->second,now));}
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
    struct Tree {
        uint64_t planted; uint32_t duration; uint8_t fruit=3; bool mature_sent=false; uint32_t initial_age=0;
        bool drops_seed=false, spliced=false; uint16_t ingredients[2]={0,0};
    };
    // GetTreeSpawnInfo @008ade10: fruit 1..max_fruit-1 (default max_fruit 5),
    // seed flag when not seedless and Random(rarity/4+3)==0.
    Tree new_tree(uint16_t seed,uint64_t now) {
        Tree tree{now,seed<item_grow_seconds.size()?item_grow_seconds[seed]:0};
        tree.fruit=uint8_t(std::max(1,random_range(1,5)));
        tree.drops_seed=!(flags_of(seed)&seedless) && random(int(rarity_of(seed)>>2)+3)==0;
        return tree;
    }
    // GameClientPlayerProfile::GetXPNeeded @00720360.
    static unsigned xp_needed(unsigned level) { return 50*level*level+100; }
    // Break XP (HandleTileChangeRequest): rarity/5+1, none for permanent or rarity 999.
    unsigned break_xp(uint16_t id) const {
        const auto rarity=rarity_of(id);
        return (flags_of(id)&permanent) || rarity>=999?0:rarity/5+1;
    }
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
        if(now>=next_fire_update) { if(next_fire_update) update_fires(r,now); next_fire_update=now+8000; }
        if(now>=next_hourly) { if(next_hourly) hourly_maintenance(r,now); next_hourly=now+3600000; }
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
    static size_t object_tile(const Drop& d) { return size_t(int(d.y+8)/32*100+int(d.x+8)/32); }
    // SpawnObjectOnTile @005998e0 with the server offset GetOffsetForRandomItemPlacement
    // @00586ea0 (+-12, +-8 px), merged per tile up to the item's max stack
    // (ConsolidateObjectsAtTile @00597b10). Gems are split by SpawnGemsOnTile.
    void spawn_scattered(Result& r,int x,int y,uint16_t item,unsigned amount) {
        const auto tile=size_t(y*100+x);
        while(amount) {
            auto chunk=std::min<unsigned>(amount,max_stack(item));
            Drop* target=nullptr;
            if(item!=gem_item) for(auto& [uid,d]:drops)
                if(d.item==item && object_tile(d)==tile && d.amount+chunk<=max_stack(item)) { target=&d; break; }
            if(target) {
                target->amount=uint8_t(target->amount+chunk);
                auto b=wire::update(14,{},-3,int32_t(item)); wire::put32(b,12,target->uid);
                wire::put_float(b,20,float(target->amount)); wire::put_float(b,28,target->x); wire::put_float(b,32,target->y);
                r.packets.push_back(b);
            } else {
                if(!can_spawn(1)) return;
                const float px=std::clamp(float(x*32+8+give_or_take(12)),0.f,3200.f-9);
                const float py=std::clamp(float(y*32+8+give_or_take(8)),0.f,1920.f-9);
                spawn_at(r,px,py,item,uint8_t(chunk));
            }
            amount-=chunk;
        }
    }
    // SpawnGemsOnTile @0059c5b0: greedy 100/50/10/5/1 objects of item 112.
    void spawn_gems(Result& r,int x,int y,unsigned gems) {
        for(unsigned value:{100u,50u,10u,5u,1u})
            for(;gems>=value && can_spawn(1);gems-=value) {
                const float px=std::clamp(float(x*32+8+give_or_take(12)),0.f,3200.f-9);
                const float py=std::clamp(float(y*32+8+give_or_take(8)),0.f,1920.f-9);
                spawn_at(r,px,py,gem_item,uint8_t(value));
            }
    }
    // Bonuses of the breaking player (item_effects.hpp), applied before the gems drop.
    inline static void (*smash_bonus)(World&,Result&,int,int,uint16_t,unsigned&)=nullptr;
    // Percent of a provider's time the acting player saves (item_effects.hpp).
    inline static unsigned (*provider_bonus)()=nullptr;
    static uint32_t provider_start(int age,uint32_t full) {
        const uint64_t saved=provider_bonus?uint64_t(full)*provider_bonus()/100:0;
        return uint32_t(std::min<uint64_t>(full,uint64_t(age)+saved));
    }
    // LuckyEffectTriggered @008ae0a0 for the acting player (last_features.hpp).
    inline static bool (*lucky_hook)()=nullptr;
    // Drops that depend on the player; ordinary=false for blocks with their own prize.
    inline static void (*smash_extra)(World&,Result&,int,int,uint16_t,bool ordinary)=nullptr;
    std::map<size_t,uint64_t> crystal_deaths; // Demon Crystal -> last death on it, Tile::DeathByMe @007905e0
    // OnBlockSmashSpawnThings @008adee0; luck gives the block, maybe its seed, and five times the gems.
    // An item's extra drops ("goodies", ItemInfo+0xb8): SpawnObjectFromDestroyedTile @0059d7e0
    // skips flag 1, OnPunchedTreeWithFruit @005a83b0 flag 2 and names the find to the player.
    // Holiday items need their holiday; one server run gives at most 1500 Reindeer Bells.
    inline static unsigned reindeer=0;
    void goodies(Result& r,int x,int y,uint16_t item,bool harvest) {
        const auto [from,to]=item_table.drops.equal_range(item);
        for(auto i=from;i!=to;++i) {
            const auto& g=*i->second;
            if((g.flags&(harvest?2:1)) || random_float(0,100)>=g.percent) continue;
            if(holiday_splice && (flags_of(g.item)&0x4000) && !holiday_splice(g.item).empty()) continue;
            if(g.item==2222 && reindeer++>=1500) continue;
            const auto n=unsigned(random_range(g.low,g.high+1));
            spawn_scattered(r,x,y,g.item,n);
            if(harvest) r.bubbles.push_back(n==1?"A `w"+item_names[g.item]+"`` falls out!":std::to_string(n)+" `w"+item_names[g.item]+"s`` fall out!");
        }
    }
    void smash_rewards(Result& r,int x,int y,uint16_t item) {
        const auto flags=flags_of(item);
        if(flags&permanent) { spawn_scattered(r,x,y,item,1); return; }
        const auto rarity=rarity_of(item);
        unsigned gems=0;
        const bool lucky=lucky_hook && lucky_hook();
        if(lucky) {
            const auto seed=uint16_t(item+1);
            if(!(flags&dropless)) spawn_scattered(r,x,y,item,1);
            if(random(4)==0 && !(flags&seedless) && seed<item_actions.size() && item_actions[seed]==19) spawn_scattered(r,x,y,seed,1);
            auto b=wire::update(17,{},0,0); b[7]=0x7d;                     // OnItemKilledSpawnItemsOnTile @0059d2b0
            wire::put_float(b,40,6); wire::put32(b,24,500);
            wire::put_float(b,28,float(x*32+16)); wire::put_float(b,32,float(y*32+16));
            r.packets.push_back(b);
            random(20);
            if(rarity<999 && !(flags&seedless)) {
                gems=1;
                unsigned q=rarity>>2;
                if(q>1) { if(rarity<31) q=(q*3)>>2; gems+=unsigned(random(int(q))); }
                gems*=5;
            }
        } else if(random(3)==0) {
            const auto seed=uint16_t(item+1);
            if(random(4)==0) { if(!(flags&dropless)) spawn_scattered(r,x,y,item,1); }
            else if(!(flags&seedless) && seed<item_actions.size() && item_actions[seed]==19) spawn_scattered(r,x,y,seed,1);
        } else if(rarity<999 && !(flags&seedless)) {
            gems=random(20)==0?1:0;
            unsigned q=rarity>>2;
            if(q>1) { if(rarity<31) q=(q*3)>>2; gems+=unsigned(random(int(q))); }
        }
        if(smash_bonus) smash_bonus(*this,r,x,y,item,gems);
        if(gems) spawn_gems(r,x,y,gems);
    }
    struct Weighted { uint16_t item; int weight; };
    uint16_t roll(const Weighted* rows,size_t n) {
        int total=0; for(size_t i=0;i<n;++i) total+=rows[i].weight;
        int pick=random(total);
        for(size_t i=0;i<n;++i) { if(pick<rows[i].weight) return rows[i].item; pick-=rows[i].weight; }
        return rows[n-1].item;
    }
    // Pinata_Item @005edcd0 (1820 weight): counts from RandomRange (exclusive upper bound).
    std::pair<uint16_t,unsigned> pinata_item() {
        static constexpr Weighted rows[]={{700,70},{702,70},{704,70},{706,70},{708,70},{1568,40},{712,200},{714,40},
            {716,270},{720,100},{2632,100},{2630,100},{2634,70},{3598,100},{4672,200},{4724,40},{4726,70},{4728,70},{4736,70}};
        const auto item=roll(rows,std::size(rows));
        if(item==716 || item==2632 || item==3598) return {item,unsigned(random_range(1,6))};
        if(item==2630) return {item,unsigned(random_range(1,3))};
        return {item,1};
    }
    // Summer_Item @005ee8f0.
    std::pair<uint16_t,unsigned> summer_item() {
        static constexpr Weighted rows[]={{834,1000},{822,1000},{838,1000},{840,1000},{846,1000},{832,1000},{850,1000},
            {442,1800},{848,500},{842,200},{844,200},{1680,100},{2856,1200},{2858,800},{2860,800},{2862,600},{3704,600},
            {3742,600},{3740,600},{3698,300},{3700,300},{3702,300},{4804,1000},{4812,300},{4810,300}};
        const auto item=roll(rows,std::size(rows));
        if(item==846 || item==834) return {item,unsigned(random_range(1,5))};
        if(item==442 || item==832 || item==850) return {item,unsigned(random_range(1,10))};
        return {item,1};
    }
    // MysteryPinata_Convert @005ee760: the 37-pair table at 0x949100.
    static uint16_t mystery_convert(uint16_t item) {
        static constexpr std::pair<uint16_t,uint16_t> pairs[]={{716,1572},{330,1578},{900,1576},{1378,1576},{678,1574},
            {1580,1586},{1568,710},{2632,2596},{1584,3596},{2634,3602},{1166,2642},{1738,2642},{2158,2642},{2160,2642},
            {2162,2642},{2164,2642},{2166,2642},{2168,2642},{2438,2642},{2538,2642},{802,2636},{804,2636},{806,2636},
            {808,2636},{810,2636},{812,2636},{604,2636},{2598,2604},{2600,2604},{2602,2604},{2606,2612},{2608,2612},
            {2610,2612},{2614,2620},{2616,2620},{2618,2620},{3274,4660}};
        for(const auto& [from,to]:pairs) if(from==item) return to;
        return 0;
    }
    // HandleTileChangeRequest break dispatch (asm 5b25bd..5b27fd): Ultra Pinata 718 rolls
    // Smash_Pinata @005ee590 (8 rolls), Summer Surprise 836 Smash_Summer_Surprise @005eef70
    // (3 rolls), Mystery Pinata 1584 re-types the objects lying on its tile. The pinata
    // achievement, Lucky Pinata Hat loot and ScatterItemsOnTile flinging are not implemented.
    void pinata_rewards(Result& r,int x,int y,uint16_t broken) {
        auto known=[&](uint16_t id) { return id<item_actions.size(); };
        if(broken==718) for(int n=0;n<8;++n) { auto [item,count]=pinata_item(); if(known(item)) spawn_scattered(r,x,y,item,count); }
        if(broken==836) for(int n=0;n<3;++n) { auto [item,count]=summer_item(); if(known(item)) spawn_scattered(r,x,y,item,count); }
        if(broken==1584) for(auto& [uid,d]:drops) {
            if(object_tile(d)!=size_t(y*100+x)) continue;
            const auto to=mystery_convert(d.item);
            if(!to || !known(to)) continue;
            d.item=to;
            auto b=wire::update(14,{},-3,int32_t(to)); wire::put32(b,12,uid);
            wire::put_float(b,20,float(d.amount)); wire::put_float(b,28,d.x); wire::put_float(b,32,d.y);
            r.packets.push_back(b);
        }
    }
    struct Damage { uint8_t amount=0; uint64_t expires=0; };
    std::map<size_t,Damage> damage;
    static uint64_t clock_ms() {
        return uint64_t(std::chrono::duration_cast<std::chrono::milliseconds>(
            std::chrono::steady_clock::now().time_since_epoch()).count());
    }
    // Match the revised client's interaction::switches_on_hit. The damage
    // update itself triggers the animation, so never send a second toggle.
    static bool switches(uint8_t action,uint16_t id,bool first,unsigned damage_after_hit,unsigned hit=fist_damage) {
        if(action==12 || action==122) {
            if(id==0x774) return false;
            if(id==0x1314 || id==0xe20) return damage_after_hit<=hit;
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
    uint8_t min_level=1; // world lock "World Level" (5.63 capture modern-351), in memory only
    World() : foreground(6000), background(6000), item_actions(34,255) {
        item_actions[2]=17; item_actions[4]=16; item_actions[10]=17;
        item_actions[14]=18; item_actions[16]=17; item_actions[22]=17;
        for(int y=25;y<60;++y) for(int x=0;x<100;++x) background[y*100+x]=14;
        for(int y=0;y<60;++y) for(int x=0;x<100;++x)
            foreground[y*100+x]=(x==50 && y==24)?6:((y==59 || (x==50 && y==25))?8:(y>=25?2:0));
    }
    // Main door tile: generated worlds place it at a random column.
    size_t main_door() const {
        for(size_t i=0;i<foreground.size();++i) if(foreground[i]==6) return i;
        return 2450;
    }
    // Terraformer::MakeDefault @006d4240 for a 100x60 world, with the
    // reference's rand() call order. Duplicates are not re-rolled.
    void generate_default() {
        constexpr int w=100, h=60, surface=int(h*0.4);
        std::fill(foreground.begin(),foreground.end(),0);
        std::fill(background.begin(),background.end(),0);
        fixture_tiles.clear(); trees.clear(); damage.clear(); drops.clear();
        auto at=[&](int x,int y) { return size_t(y*w+x); };
        for(int y=surface;y<h;++y) for(int x=0;x<w;++x) { foreground[at(x,y)]=2; background[at(x,y)]=14; }
        for(int i=0;i<100;++i) foreground[at(random_range(1,w-1),random_range(surface+1,h-6))]=10;
        for(int y=h-6;y<h;++y) for(int x=0;x<w;++x) foreground[at(x,y)]=8;
        for(int i=0;i<30;++i) foreground[at(random_range(1,w-1),random_range(h-10,h-8))]=4;
        for(int i=0;i<130;++i) foreground[at(random_range(1,w-1),random_range(h-8,h-6))]=4;
        const int door=random_range(3,w-3);
        foreground[at(door,surface-1)]=6;
        foreground[at(door,surface)]=8;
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
        w.u16(current_weather); w.u16(0); // second u16 pair of the footer: current weather
        for(int i=0;i<2;++i) w.u32(0);
        // v28 appends six opaque bytes. Neutral private-world default.
        w.u32(0); w.u16(0);
        return w.data;
    }
    Result edit(int x,int y,uint32_t item,Inventory& inventory,uint32_t actor,uint64_t now=clock_ms(),
                std::optional<int32_t> user_id={},unsigned hit=fist_damage) {
        Result r;
        if(x<0 || x>=100 || y<0 || y>=60) { r.event="REJECT edit coordinates"; return r; }
        const auto index=size_t(y*100+x);
        const auto user=user_id.value_or(int32_t(actor));
        if(!can_edit(index,user)) {
            auto refused=denied("edit"); refused.messages.clear();
            if(const auto controller=controlling_lock(index)) if(const auto lock=lock_at(*controller)) refused.locked_by=lock->owner;
            return refused;
        }
        auto& fg=foreground[y*100+x];
        if(const auto problem=builder_lock_problem(index,user,item==18); !problem.empty()) {
            r.event="REJECT builder lock"; r.messages.push_back(problem); return r;
        }
        if(const auto lock=lock_at(index); item==18 && lock) {
            // Access/public users can build, but only the owner may remove a lock.
            if(lock->owner!=user) return denied("remove lock");
            if(!can_spawn(1)) { r.event="REJECT drop limit"; return r; }
            if(is_world_lock(fg) && untradeable_blocks()) {
                r.event="REJECT lock: untradeable blocks";
                r.messages.push_back("Can't smash the World Lock while Untradeable blocks exist!"); return r;
            }
            if(is_world_lock(fg)) r.broadcasts.push_back("`5[```w"+travel::world()+"`` has had its `$World Lock`` removed!`5]``");
            const auto broken=fg; fg=0;
            if(fixture_tiles.at(index).flags&water) fixture_tiles[index]={water,0,{}};
            else fixture_tiles.erase(index);
            damage.erase(index);
            for(auto& entry:fixture_tiles) if(index && entry.second.parent==index) {
                entry.second.parent=0; entry.second.flags&=uint16_t(~2u);
                r.packets.push_back(lock_update(entry.first));
            }
            r.packets.push_back(tile_change(3,x,y,18)); spawn_scattered(r,x,y,broken,1);
            r.event="BREAK lock="+std::to_string(broken); return r;
        }
        // No reach checks. A punch removes foreground first, then background.
        if(item==18) {
            auto planted=trees.find(size_t(y*100+x));
            if(planted!=trees.end() && tree_age(planted->second,now)>=planted->second.duration) {
                // OnPunchedTreeWithFruit @005a83b0: each fruit unit gives 1..grow-1 items.
                if(!can_spawn(8)) { r.event="REJECT harvest: drop limit"; return r; }
                const auto seed=fg; const auto tree=planted->second;
                fg=0; trees.erase(planted); damage.erase(size_t(y*100+x));
                r.packets.push_back(tree_update(x,y,-1,0));
                unsigned fruit=tree.fruit; bool drops_seed=tree.drops_seed;
                if(harvest_special && harvest_special(*this,r,x,y,seed,fruit,drops_seed)) {
                    r.event="HARVEST seed="+std::to_string(seed)+" fruit=0"; return r;
                }
                const auto grown=uint16_t(seed-1);
                const auto most=int(item_table.grow(grown,grown<item_actions.size() && item_actions[grown]==20));
                unsigned items=0;
                for(unsigned unit=0;unit<fruit;++unit) {
                    const auto n=unsigned(std::max(1,random_range(1,most)));
                    items+=n;
                    spawn_scattered(r,x,y,item_data::choose_fruit(grown,flags_of(grown),
                        [this](int k) { return random(k); },[this] { return random_float(0,100); }),n);
                }
                const auto rarity=rarity_of(seed);
                if(rarity<999 && fruit) {
                    unsigned q=rarity>>2; if(rarity<31) q=(q*3)>>2;
                    spawn_gems(r,x,y,unsigned(random(int(std::max(q,2u)))));
                }
                if(fruit) goodies(r,x,y,grown,true);
                if(drops_seed) {
                    const auto base=item_data::base_item(seed,flags_of(seed));
                    spawn_scattered(r,x,y,base,1);
                    if(base<item_names.size()) r.bubbles.push_back("A `w"+item_names[base]+"`` falls out!");
                }
                if(rarity<=998) r.xp=rarity/5+1;
                r.event="HARVEST seed="+std::to_string(seed)+" fruit="+std::to_string(items); return r;
            }
            if(auto provider=provider_tiles.find(index); provider!=provider_tiles.end() && fg
               && provider_age(provider->second,now)>=provider->second.duration && provider_items.count(fg)) {
                // OnPunchedProviderWithFruit @0059c9b0: 1 XP, RandomRange(min,max) yield, regrow from headstart.
                const auto& row=*provider_items.at(fg);
                auto amount=unsigned(random_range(row.low,row.high+1));
                uint16_t yield=row.item;
                if(std::string why; provider_yield && !provider_yield(fg,yield,why)) {
                    r.event="REJECT punch: provider closed"; r.bubbles.push_back(why); return r;
                }
                if(provider_special && provider_special(*this,r,x,y,fg,yield,amount)) {}
                else if(yield==gem_item) spawn_gems(r,x,y,amount);
                else spawn_scattered(r,x,y,yield,amount);
                provider->second={now,provider_start(random_range(0,int(row.headstart*60)),row.minutes*60),row.minutes*60};
                r.packets.push_back(lock_update(index,now));
                r.xp=1;
                r.event="PROVIDER item="+std::to_string(fg)+" yield="+std::to_string(amount);
                return r;
            }
            auto& layer=fg?fg:background[y*100+x];
            if(!layer || layer==6 || layer==8 || layer==3760) { r.event="REJECT punch: empty or protected tile"; return r; }
            if((flags_of(layer)&untradeable) && world_owner()!=std::optional<int32_t>(user)) {
                r.event="REJECT punch: untradeable"; r.messages.push_back("Only the world owner can break Untradeable blocks!"); return r;
            }
            if(layer==2946 && world_owner() && world_owner()!=std::optional<int32_t>(user)) {
                r.event="REJECT punch: owner block"; r.messages.push_back("Only the block's owner can break it!"); return r;
            }
            if(layer>=item_durability.size() || layer>=item_reset_seconds.size()) {
                r.event="REJECT punch: missing durability metadata"; return r;
            }
            const auto limit=item_durability[layer];
            if(!limit) { r.event="REJECT punch: zero durability"; return r; }
            if(!can_spawn(1)) { r.event="REJECT drop limit"; return r; }
            auto& state=damage[size_t(y*100+x)];
            if(state.expires<now) state={};
            bool first=!state.amount;
            // GetPunchDamage: 6 plus equipment modifiers. Item 718 always takes 1.
            if(layer==718) hit=1;
            if(layer==1618) hit*=2;                          // item 1618 takes double damage
            if(!fg && layer<item_actions.size() && item_actions[layer]==23) {
                fixture_tiles[index].flags^=0x100;           // bg action 23 toggles every hit
                r.packets.push_back(lock_update(index,now));
            }
            if(fg && fg<item_actions.size() && item_actions[fg]==36) {
                // ApplyEffectAfterPunchingTile @005a3980: dice (action 36) roll Random(6) on every hit.
                auto& tile=fixture_tiles[index];
                tile.extra={8,uint8_t(random(6))}; tile.flags|=1;
                r.packets.push_back(lock_update(index,now));
            }
            if(fg==758 && first) {                           // ApplyEffectAfterPunchingTile: roulette
                static constexpr int reds[]={1,3,5,7,9,12,14,16,18,19,21,23,25,27,30,32,34,36};
                const int n=random_range(0,37);
                const auto colour=n==0?"`2":std::find(std::begin(reds),std::end(reds),n)!=std::end(reds)?"`4":"`b";
                r.broadcasts.push_back("{name} spun the wheel and got "+std::string(colour)+std::to_string(n)+"``!");
            }
            if(fg==756 && first) {                           // ApplyEffectAfterPunchingTile: slots, 1 in 10
                const bool win=random(10)==0;
                r.broadcasts.push_back(win?"{name} `2wins at slots!``":"{name} `4loses at slots.``");
                r.sounds.push_back(win?"audio/slot_win.wav":"audio/slot_lose.wav");
            }
            if((fg==1482 || fg==2252) && first) {            // ActivateSpecialTile @005a3fa0: clocks
                // GetGrowtopiaTimeShortWithPM @004ef7f0: local time, hours above 12 lose 12
                // (noon stays "12 ... AM"), unpadded hour, month and day.
                const auto t=std::time(nullptr); std::tm local=platform::local_time(t);
                int hour=local.tm_hour; std::string half="AM";
                if(hour>12) { hour-=12; half="PM"; }
                char minutes[4]; std::snprintf(minutes,sizeof minutes,"%02d",local.tm_min);
                r.bubbles.push_back("It's "+std::to_string(hour)+":"+minutes+" "+half+" on "
                    +std::to_string(local.tm_mon+1)+"/"+std::to_string(local.tm_mday));
            }
            state.amount=uint8_t(std::min(unsigned(limit),unsigned(state.amount)+hit));
            state.expires=now+uint64_t(item_reset_seconds[layer])*1000;
            // Subtype8 carries an increment, including the last hit, before removal.
            r.packets.push_back(tile_change(8,x,y,hit,int32_t(actor)));
            if(state.amount<limit) {
                if(fg && fg<item_actions.size() && switches(item_actions[fg],fg,first,state.amount,hit)
                   && !(delay_toggle && delay_toggle(fg,index))) {
                    auto& flags=fixture_tiles[index].flags;
                    flags^=64;
                    if(fg==598) r.messages.push_back((flags&64)?"Dragon Gate opened.":"Dragon Gate closed.");
                    if(fg==4992) r.broadcasts.push_back((flags&64)?"`2Antigravity enabled!``":"`4Antigravity disabled!``"); // 005b21c5
                    // asm 5b2173: only the Signal Jammer reports its state, to the puncher.
                    if(fg==226) r.messages.push_back((flags&64)?"Signal jammer enabled. This world is now `4hidden`` from the universe."
                                                                :"Signal jammer disabled.  This world is `2visible`` to the universe.");
                }
                // asm 5b2111: an undamaged machine that survives the hit toggles the world's weather.
                if(fg && first && fg<item_actions.size() && weather_action(item_actions[fg]) && machine_weather(fg)) {
                    current_weather=machine_weather(fg)!=current_weather?machine_weather(fg):0;
                    r.weather_changed=true;
                }
                r.event="DAMAGE item="+std::to_string(layer)+" tile="+std::to_string(x)+","+std::to_string(y)
                    +" damage="+std::to_string(state.amount)+"/"+std::to_string(limit);
                return r;
            }
            damage.erase(size_t(y*100+x));
            const uint16_t broken=layer;
            const bool exposed_fossil=&layer==&fg && broken<item_actions.size() && item_actions[broken]==90
                && fixture_tiles.count(index) && (fixture_tiles.at(index).flags&0x40);
            broken_extra.clear();
            if(const auto old=fixture_tiles.find(index); &layer==&fg && old!=fixture_tiles.end()) broken_extra=old->second.extra;
            const bool front=&layer==&fg;
            // asm 5b243a: a smashed Geiger Charger drops the counter it holds, charged after 3600 s.
            uint16_t charging=0;
            if(&layer==&fg && broken==4654 && fixture_tiles.count(index) && (fixture_tiles.at(index).flags&0x40))
                charging=timed_value(index,now)<3600?2286:2204;
            layer=0;
            if(&layer==&fg) { provider_tiles.erase(index); timed.erase(index); r.broken=broken; r.broken_index=int(index); }
            // asm 5b26dc: breaking the machine that set the current weather clears it.
            if(&layer==&fg && broken<item_actions.size() && weather_action(item_actions[broken])
               && machine_weather(broken) && machine_weather(broken)==current_weather) {
                current_weather=0; r.weather_changed=true;
            }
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
            if(const auto tree=trees.find(index); tree!=trees.end() && &layer==&fg) {
                // SpawnItemsOnDestroyedTree @0059ba90: 50 % per seed, per ingredient if spliced.
                const auto info=tree->second; trees.erase(tree);
                if(info.spliced) { for(auto id:info.ingredients) if(id && random(4)>1) spawn_scattered(r,x,y,id,1); }
                else if(random(4)>1) spawn_scattered(r,x,y,broken,1);
            } else if(exposed_fossil) {
                // SpawnObjectFromDestroyedTile @59d7e0: an exposed fossil rock drops one Fossil only.
                spawn_scattered(r,x,y,3936,1);
                fresh_fossils.insert(last_uid);
            } else if(goodies(r,x,y,broken,false); front && break_special && break_special(*this,r,x,y,broken)) {
                if(smash_extra) smash_extra(*this,r,x,y,broken,false);
                r.xp=break_xp(broken);
            } else {
                smash_rewards(r,x,y,broken);
                essence_and_day_block(r,x,y,broken);
                pinata_rewards(r,x,y,broken);
                if(smash_extra) smash_extra(*this,r,x,y,broken,true);
                r.xp=break_xp(broken);
                if(charging) spawn_drop(r,x,y,charging,1);
            }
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
                const bool fire_out=tile.flags&fire;
                if(fire_out) tile.flags&=uint16_t(~fire);   // a bucket on a fire puts it out
                else tile.flags^=water;
                if(!tile.flags && !tile.parent && tile.extra.empty()) fixture_tiles.erase(index);
                r.personal_packets.push_back(wire::inventory_delta(822,1,0));
                r.packets.push_back(lock_update(index,now));
                r.inventory_changed=true;
                r.event="WATER bucket tile="+std::to_string(x)+","+std::to_string(y)+(fire_out?" fire-out":"");
                return r;
            }
            // OnUseConsumableItem @005bf910: 228 +1 h, 1778 +1 day, 1062 +30 days.
            // 10672 is newer than the reference and is treated as full growth.
            if(action==8 && (item==228 || item==1062 || item==1778 || item==10672)) {
                const auto planted=trees.find(index);
                if(planted==trees.end() || (fixture_tiles.count(index) && !fixture_tiles.at(index).extra.empty()) || fg>=item_actions.size() || item_actions[fg]!=19) {
                    r.event="REJECT fertilizer: not an ordinary tree";
                    r.messages.push_back("Tap on a growing tree to use this."); return r;
                }
                auto& tree=planted->second;
                if(tree_age(tree,now)>=tree.duration || tree.duration>uint32_t(INT32_MAX)) {
                    r.event="REJECT fertilizer: mature or unsupported tree";
                    r.messages.push_back("This tree has already bloomed, don't waste your spray on it!"); return r;
                }
                if(!inventory.remove(uint16_t(item),1)) { r.event="REJECT fertilizer: missing inventory"; return r; }
                const uint64_t add=item==228?3600:item==1778?86400:item==1062?2592000:tree.duration;
                tree.initial_age=uint32_t(std::min<uint64_t>(tree.duration,tree_age(tree,now)+add));
                tree.planted=now; tree.mature_sent=tree.initial_age>=tree.duration;
                auto delta=tile_change(13,0,0,item); delta[6]=1;
                r.personal_packets.push_back(delta);
                r.packets.push_back(tree_update(x,y,int32_t(tree.initial_age),tree.fruit));
                r.inventory_changed=true;
                r.event="FERTILIZE item="+std::to_string(item)+" tile="+std::to_string(x)+","+std::to_string(y);
                return r;
            }
            if(const auto power=area_lock_power(uint16_t(item)); power && action==3) {
                // GameWorld::OnTryingToUseALockOnSomething @005ae3a0.
                auto refuse=[&](const std::string& why) {
                    r.event="REJECT area lock: "+why; r.messages.push_back(why); return r;
                };
                if(fg) return refuse("Use a lock on a blank tile next to the things you want to lock.");
                if(!index || user<=0) return refuse("You can't use a lock here.  Don't ask why.");
                if(const auto world=world_lock(); world && lock_at(*world) && lock_at(*world)->owner!=user)
                    return refuse("This world has been locked with a `$World Lock``. Only its owner can add more locks.");
                if(const auto tile=fixture_tiles.find(index); tile!=fixture_tiles.end() && tile->second.parent) {
                    const auto parent=lock_at(tile->second.parent);
                    if(parent && parent->owner!=user) return refuse("This area is owned by someone else, so no locks can go here.");
                }
                if(!inventory.remove(uint16_t(item),1)) { r.event="REJECT area lock: missing inventory"; return r; }
                set_lock(index,uint16_t(item),user);
                const auto area=tiles_this_would_lock(index,power);
                wire::Writer list;
                for(auto child:area) {
                    auto& tile=fixture_tiles[child];
                    tile.parent=uint16_t(index); tile.flags|=2;
                    list.u16(uint16_t(child));
                }
                // Lock update 15: owner as actor, lock item, child tile count and list.
                auto packet=wire::update(15,list.data,user,int32_t(item));
                wire::put32(packet,12,uint32_t(area.size()));
                wire::put32(packet,48,uint32_t(x)); wire::put32(packet,52,uint32_t(y));
                r.personal_packets.push_back(wire::inventory_delta(uint16_t(item),1,0));
                r.packets.push_back(packet); r.inventory_changed=true;
                r.messages.push_back("Area locked.");
                r.event="PLACE area lock tiles="+std::to_string(area.size()); return r;
            }
            if(is_world_lock(uint16_t(item))) {
                // 11072 remains a recognized lock ID but is a placeholder (action 17) in v27.
                if(action!=3 || user<=0) { r.event="REJECT lock: invalid metadata or owner"; return r; }
                if(fg || controlling_lock(index)) { r.event="REJECT lock: occupied tile or world already locked"; return r; }
                for(const auto& [i,tile]:fixture_tiles) if(const auto other=lock_at(i); other && other->owner!=user) {
                    r.messages.push_back("Your `$World Lock`` can't be placed in this world unless everyone else's locks are removed.");
                    r.event="REJECT lock: other players' locks"; return r;
                }
                if(!inventory.remove(uint16_t(item),1)) { r.event="REJECT lock: missing inventory"; return r; }
                set_lock(index,uint16_t(item),user);
                r.personal_packets.push_back(wire::inventory_delta(uint16_t(item),1,0));
                r.packets.push_back(lock_update(index)); r.inventory_changed=true;
                r.broadcasts.push_back("`5[```w"+travel::world()+"`` has been `$World Locked`` by {name}`5]``");
                r.event="PLACE world lock owner="+std::to_string(user); return r;
            }
            if(action==19) {
                if(fg) {
                    const auto planted=trees.find(index);
                    if(planted==trees.end() || (fixture_tiles.count(index) && !fixture_tiles.at(index).extra.empty())) {
                        r.event="REJECT splice: target is not an ordinary tree"; return r;
                    }
                    if(planted->second.spliced) {
                        r.event="REJECT splice: already spliced";
                        r.messages.push_back("It would be too dangerous to try to mix three seeds."); return r;
                    }
                    if(tree_age(planted->second,now)>=planted->second.duration) {
                        r.event="REJECT splice: mature tree";
                        r.messages.push_back("This tree is already too big to splice another seed with."); return r;
                    }
                    const auto key=std::make_pair(std::min(fg,uint16_t(item)),std::max(fg,uint16_t(item)));
                    const auto recipe=splice_recipes.find({key.first,key.second});
                    const uint16_t special=splice_special && inventory.quantity(uint16_t(item))?splice_special(*this,r,fg,uint16_t(item),index,recipe!=splice_recipes.end()):uint16_t(0);
                    if(recipe==splice_recipes.end() && !special) {
                        r.event="REJECT splice: unknown recipe";
                        r.messages.push_back("These seeds do not have a supported splice recipe on this test server."); return r;
                    }
                    const auto result=special?special:recipe->second;
                    if(result>=item_actions.size() || item_actions[result]!=19 || result>=item_grow_seconds.size()) {
                        r.event="REJECT splice: result metadata missing"; return r;
                    }
                    if(holiday_splice && (flags_of(result)&0x4000)) if(const auto why=holiday_splice(result); !why.empty()) {
                        r.event="REJECT splice: holiday item"; r.bubbles.push_back(why); return r;
                    }
                    if(!inventory.remove(uint16_t(item),1)) { r.event="REJECT splice: missing inventory"; return r; }
                    const auto first=fg;
                    fg=result;
                    planted->second=new_tree(result,now);
                    planted->second.spliced=true;
                    planted->second.ingredients[0]=first; planted->second.ingredients[1]=uint16_t(item);
                    damage.erase(index);
                    auto delta=tile_change(13,0,0,item); delta[6]=1;
                    r.personal_packets.push_back(delta);
                    r.packets.push_back(lock_update(index,now));
                    r.inventory_changed=true;
                    r.messages.push_back("The seeds spliced into a new tree!");
                    r.planted=int(index);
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
                fg=uint16_t(item); auto tree=new_tree(uint16_t(item),now);
                trees.emplace(size_t(y*100+x),tree);
                auto planted=tile_change(3,x,y,item,int32_t(actor)); planted[7]=tree.fruit;
                r.packets.push_back(planted); r.inventory_changed=true;
                r.planted=y*100+x;
                r.event="PLANT seed="+std::to_string(item)+" grow-seconds="+std::to_string(item_grow_seconds[item]); return r;
            }
            // Tile types without serialized extra data. Tools, clothing, seeds,
            // doors, signs and locks require their own gameplay/extra handlers.
            // Families added from world-tiles.md section 9: checkpoints 27, pinatas 35,
            // weather machines 41/81/89, steam 69/70/71/79, fossil rocks 90, camera 50,
            // Giving Tree 67/68, VIP 84, prep station 91, storage 97 and ovens 98.
            switch(action) {
                case 6: case 7: case 9: case 11: case 12: case 14: case 16:
                case 17: case 18: case 21: case 22: case 23: case 24: case 25:
                case 28: case 29: case 36: case 136:
                case 27: case 35: case 41: case 50: case 67: case 68: case 69: case 70: case 71:
                case 79: case 81: case 82: case 84: case 89: case 90: case 91: case 97: case 98:
                // display_tiles.hpp and machines.hpp
                case 40: case 54: case 58: case 63: case 65: case 66: case 76: case 77: case 83: case 87: case 88: case 92: case 93: case 99: case 100:
                case 103: case 104: case 105: case 106: break;
                default: r.event="REJECT place: item requires special gameplay"; return r;
            }
            if(const auto problem=placement_problem(index,uint16_t(item),user); !problem.empty()) {
                r.event="REJECT place: "+problem; r.messages.push_back(problem); return r;
            }
            if(const auto provider=provider_items.find(uint16_t(item)); provider!=provider_items.end()) {
                if(fg || !inventory.remove(uint16_t(item),1)) { r.event="REJECT provider: occupied or missing inventory"; return r; }
                fg=uint16_t(item); damage.erase(index);
                const auto full=provider->second->minutes*60;
                provider_tiles[index]={now,provider_start(random_range(0,int(full)),full),full};
                r.packets.push_back(tile_change(3,x,y,item,int32_t(actor)));
                r.packets.push_back(lock_update(index,now));
                r.inventory_changed=true;
                r.event="PLACE provider="+std::to_string(item); return r;
            }
            auto& layer=background_action(action)?background[y*100+x]:fg;
            if(layer || !inventory.remove(uint16_t(item),1)) {
                r.event="REJECT place: occupied layer or missing inventory"; return r;
            }
            layer=uint16_t(item);
            damage.erase(size_t(y*100+x));
            // Actor's client consumes one item when handling subtype 3 placement.
            r.packets.push_back(tile_change(3,x,y,item,int32_t(actor)));
            if(timed_tile(uint16_t(item))) timed_tiles[index]=now;
            if(action==36) {                                 // dice extra type 8: face byte
                auto& tile=fixture_tiles[index]; tile.extra={8,0}; tile.flags|=1;
                r.packets.push_back(lock_update(index,now));
            }
            if(const auto extra=initial_extra(action,index); extra && &layer==&fg) {
                auto& tile=fixture_tiles[index]; tile.extra=*extra; tile.flags|=1;
                if(timed_layout(tile.extra)) timed[index]={now,0};
                r.packets.push_back(lock_update(index,now));
            }
            r.inventory_changed=true;
            if(&layer==&fg) r.placed_index=int(index);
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
        if(drop.item==gem_item) r.gems=drop.amount;
        else if(!inventory.add(i->second.item,i->second.amount)) { r.event="REJECT pickup stack full or inventory full"; return r; }
        // No reach validation. Client subtype 14 adds the removed object's count
        // to the matching local avatar's inventory; don't send an extra delta.
        auto b=wire::update(14,{},int32_t(actor),int32_t(uid)); wire::put32(b,12,UINT32_MAX);
        r.picked_item=i->second.item; r.picked_amount=i->second.amount;
        r.packets.push_back(b); drops.erase(i); fresh_fossils.erase(uid); r.inventory_changed=true;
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
