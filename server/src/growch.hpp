// SPDX-License-Identifier: MIT
// The Growch (Winterfest balance worlds), the Lumber Axe and the balance-world join rules.
// Include after consumable_items.hpp and challenge_timer.hpp.
#pragma once
#include "world_balance.hpp"
namespace growch {
using namespace dialogs;
constexpr int winterfest=9;
constexpr uint16_t giving_tree=3200, stump=3202, axe=3206, axe_fragment=3208, icy_heart=3210, heart=3212, gift_item=1360;
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {giving_tree,"Giving Tree"},{stump,"Giving Tree Stump"},{axe,"Lumber Axe"},{axe_fragment,"Axe Fragment"},{icy_heart,"Icy Heart Of Winter"},
    {heart,"Icy Heart Pickup"},{gift_item,"Winter Gift"},
};
// GrowchHeartSizeNeeded table 0x949300: item -> heart size.
inline constexpr std::pair<uint16_t,int> needed_heart[]={
    {1356,0},{1360,0},{1364,0},{1374,1},{1380,1},{2226,1},{1358,2},{2222,2},{3206,2},{1368,3},{1370,3},{2234,3},
    {1372,4},{1392,4},{2214,4},{1362,5},{1388,5},{2240,5},{1386,6},{1382,6},{2230,6},{1384,7},{2232,7},{3256,7},
    {1378,8},{2228,8},{2236,8},{1376,9},{2224,9},{3250,9},{1390,10},{1394,10},{2218,10},
};
// SetupGrowchItems @005efba0 display positions.
inline constexpr std::pair<int,int> places[]={
    {49,34},{47,35},{51,35},{45,36},{49,36},{53,36},{47,37},{51,37},{45,38},{49,38},{53,38},{47,39},{51,39},{45,40},{49,40},{53,40},
    {47,41},{51,41},{49,42},{47,43},{51,43},{49,44},{38,40},{36,41},{40,41},{38,42},{59,42},{57,43},{61,43},{59,44},{46,45},{43,37},{62,45},
};
inline unsigned verify_catalog(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& [id,name]:catalog_names) if(id>=names.size() || names[id]!=name) {
        log("CATALOG Growch id "+std::to_string(id)+" is not "+name); ++bad;
    }
    return bad;
}
// StatsDB growch_needed / growch_count / growch_heart. [S] Kept in memory: the reference
// reads them from a shared database (all 0 when it is empty, so he starts out happy) and
// its operators set the amount needed for each size. Here --growch and /growch set them.
struct State { int needed=0, count=0, size=0, batch=0, announced=0; uint64_t stumps_at=0; };
inline State state;
inline int batch_size=60; // g_holidayEffectRateSeconds default, 0073bcc0
inline bool happy() { return state.count>=state.needed; }
inline int needed(int item) {
    for(const auto& [id,size]:needed_heart) if(id==item) return size;
    return -1;
}
inline uint16_t active_weather(const gameplay::World& g) { return g.current_weather?g.current_weather:g.weather; }
inline bool lair(const gameplay::World& g) { const auto w=active_weather(g); return w==12 || w==13; }
inline int percent() { return state.needed>0?std::min(100,int(int64_t(state.count)*100/state.needed)):0; }

// HolidaySpliceCheck @005f0640 and HolidaySpliceInfo @005f06a0; empty when allowed.
inline std::string splice_problem(int item) {
    const int even=item&~1;
    if(even==3762) return holidays::legacy==6?"":"This item can only be found during Summerfest.";
    const int size=needed(even);
    if(size<0) return "This item can't be spliced by mortal man.";
    if(holidays::legacy!=winterfest) return "This item can only be created during WinterFest!";
    return size<=state.size?"":"The Growch refuses to let you make this. He needs a bigger heart!";
}
// SetupGrowchItems: everything the current heart size unlocks, by size then id.
// [S] An item still lying on its place is not added again, so reloads do not pile up.
inline void setup_items(gameplay::Result& r) {
    auto& g=room().game;
    size_t place=0;
    for(int size=0;size<=state.size;++size) for(int id=1356;id<=3256;id+=2) {
        if(needed(id)!=size || place>=std::size(places)) continue;
        const auto [x,y]=places[place++];
        const auto tile=size_t(y*100+x);
        bool there=false;
        for(const auto& [uid,d]:g.drops) there|=d.item==id && gameplay::World::object_tile(d)==tile;
        if(!there) { g.spawn_at(r,float(x*32+8),float(y*32+8),uint16_t(id),1); room().dirty=true; }
    }
}
// HolidayLoadWorld @005f0120, before the map is sent to the first visitor.
inline void on_load() {
    auto& g=room().game;
    if(!room().players.empty() || !lair(g)) return;
    if(holidays::legacy!=winterfest) { g.weather=11; room().dirty=true; return; }
    gameplay::Result r; setup_items(r);
}
inline void send_base_weather() {
    side::each_player([&](ENetPeer* p,Session&) { call(p,{V::str("OnSetBaseWeather"),V::uint(room().game.weather)}); });
}
// HolidayUpdateWorld @005fb120: his mood sets the weather.
inline void tick_world() {
    auto& g=room().game;
    if(holidays::legacy!=winterfest || !lair(g)) return;
    const uint16_t wanted=happy()?13:12;
    if(active_weather(g)==wanted || g.weather==wanted) return;
    g.weather=wanted; room().dirty=true;
    send_base_weather();
}
// MessageForEnteringGrowchWorld @005efea0.
inline std::string entry_message() {
    const auto start="The Growch's heart is size "+std::to_string(state.size)+", and ";
    return start+(happy()?"he is happy! For now.":std::to_string(percent())+"% of the way to growing bigger.");
}
// HolidayJoinedWorld @005f7390, and the balance-set music of GameWorld::AddClient @005a9f00.
inline void on_enter(ENetPeer* peer) {
    if(holidays::legacy==winterfest && lair(room().game)) say(peer,"`2"+entry_message()+"``");
    const int set=world_balance::set_of(travel::world());
    const char* music=set==1 && holidays::legacy==8?"unspeakable":set==2 && holidays::legacy==winterfest?"tsirhc":set==15?"campfire":nullptr;
    if(music) send_text(peer,3,std::string("action|play_music\nfile|audio/mp3/")+music+".mp3\ndelayMS|0\n"); // GameClient::PlayMusic
}
// GrowchHappy @005f0190: the heart has grown.
inline void grown() {
    state.batch=state.announced=0;
    std::string line="`w*** `2The Growch's heart has grown a size bigger``! New items available: ";
    bool first=true;
    for(int id=1356;id<=3256;id+=2) if(needed(id)==state.size) {
        if(!first) line+=", ";
        line+="`#"+item_name(uint16_t(id))+"``"; first=false;
    }
    line+=" ***``";
    for(const auto& o:side::online()) { say(o.peer,line); side::in_room(o.world,[&] { sfx(o.peer,"audio/love_in.wav"); }); }
    std::vector<std::string> lairs;
    for(const auto& [name,r]:worlds.rooms) if(lair(r.game) && !r.players.empty()) lairs.push_back(name);
    for(const auto& name:lairs) {
        side::in_room(name,[&] { gameplay::Result r; setup_items(r); for(const auto& p:r.packets) side::world_packet(p); });
        log(side::spawn_event(name,21));
    }
}
// GrowchGifted @005f61b0. Gifts reach the shared total in batches; the announcement is
// BroadcastGrowchHeartProgress. [S] One process stands in for the server group.
inline void gifted(const Session& s) {
    if(++state.batch<batch_size) return;
    state.batch-=batch_size;
    state.count=std::min(state.needed,state.count+batch_size);
    if(happy() || percent()<=state.announced) return;
    state.announced=percent();
    side::global_say("Thanks to "+s.name+", the Growch's heart is "+std::to_string(percent())+"% of the way to getting bigger!");
}
inline std::map<std::pair<std::string,unsigned>,uint64_t> cut; // stump ages (TileExtra growth); older after a restart
// PresentHitsGrowch @005fb300: a gift used on a tile. True when he handled it.
inline bool gift(ENetPeer* peer,Session& s,int x,int y) {
    if(holidays::legacy!=winterfest) return false;
    auto& g=room().game;
    const auto now=now_ms();
    if(now>=state.stumps_at+60000) {
        state.stumps_at=now;
        for(unsigned i=0;i<g.foreground.size();++i) if(g.foreground[i]==stump) {
            const auto c=cut.find({travel::world(),i});
            if(c!=cut.end() && (now-c->second)/1000<=59) continue;
            if(c!=cut.end()) cut.erase(c);
            consumable_items::set_tile(i,giving_tree);
            if(const auto e=g.initial_extra(67,i)) { g.fixture_tiles[i].extra=*e; g.set_timed(i,0,now); }
            consumable_items::publish(i);
        }
    }
    if(!lair(g)) return false;
    const float gx=100*32*.5f, gy=60*32*.5f-80;
    if(std::hypot(x*32+16-gx,y*32+16-gy)>=192) return false;
    if(active_weather(g)==13) { bubble(peer,s,"The `2Growch`` happily says no thanks!"); side::send_inventory(peer,s); return true; }
    if(!s.inventory.remove(gift_item,1)) return true;
    side::send_inventory(peer,s);
    side::world_packet(consumable_items::throw_at_position(s.id,gx,gy,gift_item));
    bubble(peer,s,"You gave the `2Growch`` a Winter Gift, making his heart ever-so-slightly larger!");
    gifted(s);
    achievements::announce(peer,s,achievements::credit(s.progress,0x34,1,false));
    return true;
}
// GrowchTouchedHeart @005f0890 (HandleTileActivateRequest 0059927a).
inline bool activate(ENetPeer* peer,Session& s,uint32_t x,uint32_t y) {
    if(x>=100 || y>=60 || room().game.foreground[y*100+x]!=heart) return false;
    if(holidays::legacy!=winterfest || s.inventory.quantity(icy_heart)) return true;
    if(!s.inventory.add(icy_heart,1)) { bubble(peer,s,"You have no room for this item."); return true; }
    side::send_inventory(peer,s);
    bubble(peer,s,"You've found the Growch's `3Icy Heart!``");
    log("[R] "+printable(s.name)+" got Icy Heart");
    return true;
}
// HandleTileChangeRequest asm 5b000f..5b01f8: the Lumber Axe on a Giving Tree in a GROWCH world.
inline bool lumber_axe(ENetPeer* peer,Session& s,unsigned index) {
    auto& g=room().game;
    if(s.clothing[5]!=axe || g.foreground[index]!=giving_tree || holidays::legacy!=winterfest
       || world_balance::set_of(travel::world())!=2 || !s.inventory.remove(axe,1)) return false;
    consumable_items::set_tile(index,stump);
    if(const auto e=g.initial_extra(68,index)) g.fixture_tiles[index].extra=*e;
    cut[{travel::world(),index}]=now_ms();
    const int n=side::random_range(1,5);
    refresh_equipment(s);
    side::send_inventory(peer,s);
    families::give(peer,s,axe_fragment,unsigned(n));
    families::give(peer,s,giving_tree,1);
    side::world_packet(consumable_items::effect_packet(0x61,float(index%100*32+16),float(index/100*32+16),0,axe));
    bubble(peer,s,n==1?"You shattered your Lumber Axe into pieces, but you got a `2Giving Tree`` and recovered an Axe Fragment!"
        :"You shattered your Lumber Axe into pieces, but you got a `2Giving Tree`` and recovered "+std::to_string(n)+" Axe Fragments!");
    consumable_items::publish(index);
    return true;
}
// GameClient::OnJoinRequest @0053c860 and WorldBalancer::LocalBalance @009033e0: joining a
// balance name goes to the emptiest running copy below the cap. [S] The reference then
// creates a random numbered copy from a template map; those files are not available, so an
// existing saved copy is used, else the name as typed. False refuses the join
// (CantBuildHere: ordinary players cannot create these names).
inline bool join(ENetPeer* peer,Session& s,std::string& name) {
    if(!world_balance::cant_build(name) || moderation::is_mod(s)) return true;
    const auto* set=world_balance::match(name);
    if(set && travel::world()!=name) {
        std::string best; size_t people=SIZE_MAX;
        for(const auto& [other,r]:worlds.rooms) {
            const auto* same=world_balance::match(other);
            if(same!=set || r.players.size()>=size_t(set->cap) || r.players.size()>=people) continue;
            best=other; people=r.players.size();
        }
        if(best.empty() && !worlds.rooms.count(name) && !std::filesystem::exists(worlds.file(name)))
            for(int n=1;n<=set->max && best.empty() && !world_balance::underscored(*set);++n) {
                const auto candidate=set->name+std::to_string(n);
                if(std::filesystem::exists(worlds.file(candidate))) best=candidate;
            }
        if(!best.empty()) name=best;
    }
    if(worlds.rooms.count(name) || std::filesystem::exists(worlds.file(name))) return true;
    if(set && set->id!=2 && set->holiday && set->holiday==holidays::legacy) return true; // [S] late::on_load draws a stand-in map
    say(peer,"Only the developers can create a world with that name.");
    call(peer,{V::str("OnFailedToEnterWorld")});
    if(s.phase!=Phase::world) world_menu(peer,s);
    return false;
}
// [S] /growch <size> <gifts so far> <gifts needed>: stands in for the reference's admin
// request (GrowchSetup/GrowchHappy) and its database. A larger size announces the growth.
inline bool set_state(const std::string& text) {
    std::istringstream in(text); int size=-1, count=-1, need=-1; std::string rest;
    if(!(in>>size>>count>>need) || (in>>rest) || size<0 || size>10 || count<0 || need<0) return false;
    const bool bigger=size>state.size;
    state.size=size; state.count=std::min(count,need); state.needed=need; state.batch=state.announced=0;
    if(bigger) grown();
    return true;
}
inline bool command(ENetPeer* peer,Session& s,const std::string& text) {
    if(text!="/growch" && text.rfind("/growch ",0)!=0) return false;
    if(!moderation::is_smod(s)) return false;
    say(peer,text.size()>8 && set_state(text.substr(8))?entry_message():"Usage: /growch <size 0-10> <gifts so far> <gifts needed>");
    return true;
}
}
static bool growch_join(ENetPeer* peer,Session& s,std::string& name) { return growch::join(peer,s,name); }
static bool growch_command(ENetPeer* peer,Session& s,const std::string& text) { return growch::command(peer,s,text); }
static void growch_on_load() { growch::on_load(); late::on_load(); }
static void growch_on_enter(ENetPeer* peer) { growch::on_enter(peer); }
