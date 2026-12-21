// SPDX-License-Identifier: MIT
#pragma once
// Valhowla, the Challenge of Fenrir: PlayMod::InitItemMod @007ed410 (world number),
// OnUseConsumableItem @005cb365..005cb63c, OnJoinRequest @0053c860,
// TouchedValhowlaPrize @008acd70, Terraformer::RandomizeValhowla @006d9a40 and the
// world-exit check of GameClient::Update @0054fd50.
namespace valhowla {
using namespace seasonal;
constexpr uint16_t treasure=4368, challenge_item=4364, totem=2994, checkpoint=410, fenrir=169, totem_mod=132;
constexpr int columns=6, rows=5, room_width=15, room_height=10, left_edge=5, top_edge=4; // 6x5 rooms, @006d9a40
inline bool here(const std::string& world) { return world.rfind("VALHOWLA",0)==0; }
inline bool invited(const Session& s) { return playmod_manager::has(s,fenrir); }

// [S] valhowla.map was an external file: 30 rooms of 15x10 tiles, shuffled by the server.
// This stand-in keeps the grid and draws simple rooms with openings on all sides, a
// checkpoint in each and the four treasures in four different rooms.
inline void build(gameplay::World& g) {
    std::fill(g.foreground.begin(),g.foreground.end(),uint16_t(8));
    std::fill(g.background.begin(),g.background.end(),uint16_t(14));
    g.trees.clear(); g.drops.clear(); g.fixture_tiles.clear(); g.provider_tiles.clear();
    const uint16_t block=10; // Rock
    std::vector<int> order(size_t(columns*rows));
    for(int i=0;i<columns*rows;++i) order[size_t(i)]=i;
    std::shuffle(order.begin(),order.end(),side::rng());
    for(int n=0;n<columns*rows;++n) {
        const int at=order[size_t(n)], x0=left_edge+at%columns*room_width, y0=top_edge+at/columns*room_height;
        const auto put=[&](int x,int y,uint16_t id) { g.foreground[size_t((y0+y)*100+x0+x)]=id; };
        for(int y=0;y<room_height;++y) for(int x=0;x<room_width;++x) put(x,y,y==room_height-1 && (x<5 || x>8)?block:uint16_t(0));
        if(at%columns==0) for(int y=0;y<room_height;++y) put(0,y,block);
        if(at%columns==columns-1) for(int y=0;y<room_height;++y) put(room_width-1,y,block);
        if(at/columns==rows-1) for(int x=5;x<=8;++x) put(x,room_height-1,block);
        for(int x:{5,6}) put(x,6,block);
        for(int x:{8,9}) put(x,3,block);
        if(n==0) { put(2,room_height-2,6); put(2,room_height-1,8); } // the main door replaces one checkpoint
        else if(n<=4) put(11,room_height-2,treasure);
        else put(2,room_height-2,checkpoint);
    }
}
inline void on_load() {
    if(here(travel::world()) && room().players.empty()) build(room().game);
}
// OnJoinRequest @0053c860, balance set 14.
inline bool may_join(ENetPeer* peer,Session& s,const std::string& name) {
    if(!here(name) || invited(s) || moderation::is_mod(s)) return true;
    say(peer,"That world is beyond you at this time.");
    return false;
}
// Using the Challenge of Fenrir; the item is taken when the challenge ends (@007eeaa5).
inline bool use(ENetPeer* peer,Session& s) {
    if(!s.inventory.quantity(challenge_item)) return false;
    if(here(travel::world())) { side::bubble(peer,s.id,"`4I'm already in Valhowla! I should get outta here...``"); return true; }
    if(invited(s)) return true;
    consumable_items::talk(s,"`6I ACCEPT THE CHALLENGE OF FENRIR``");
    mod_of(s,challenge_item,fenrir);
    if(invited(s)) transfer(peer,s,"VALHOWLA_"+std::to_string(side::random_range(1,101)),"");
    return true;
}
inline void removed(ENetPeer* peer,Session& s,uint16_t mod) {
    if(mod!=fenrir) return;
    set_stat(s,valhowla_bits,stat(s,valhowla_bits)&0x3ff);
    s.inventory.remove(challenge_item,1);
    side::send_inventory(peer,s);
}
// TouchedValhowlaPrize @008acd70.
inline void touch(ENetPeer* peer,Session& s,size_t tile) {
    if(!invited(s)) return;
    auto& g=room().game;
    int index=0;
    for(size_t i=0;i<tile;++i) index+=g.foreground[i]==treasure;
    const auto bits=stat(s,valhowla_bits)>>10, bit=1u<<std::min(index,10);
    if(bits&bit) return;
    int nth=1;
    for(int i=0;i<4;++i) nth+=(bits>>i)&1;
    struct Gift { uint16_t id; unsigned n; };
    static const Gift gifts[]={{2992,5},{112,5000},{0x111c,1},{0x110a,1}};
    const auto gift=gifts[std::min(nth,4)-1];
    const auto name=side::item_name(gift.id);
    if(gift.id==112) {
        s.mock_gems=unsigned(std::min<uint64_t>(UINT32_MAX>>1,uint64_t(s.mock_gems)+gift.n));
        call(peer,{V::str("OnSetBux"),V::uint(s.mock_gems)});
    } else if(!s.inventory.add(gift.id,gift.n)) {
        side::bubble(peer,s.id,"You don't have room for "+std::to_string(gift.n)+" "+name+"!"); return;
    }
    side::send_inventory(peer,s);
    side::bubble(peer,s.id,"`9Fenrir graces you with "+(gift.n==1?"a "+name:std::to_string(gift.n)+" "+name+(gift.id==112?"s":""))+"!``");
    consumable_items::all(consumable_items::throw_at_position(s.id,px(tile),py(tile),gift.id));
    playmod_manager::play(s,"audio/snd037.wav");
    // Only this player sees the chest open: flag 0x40 is set, sent and cleared.
    const auto flags=consumable_items::flags_at(tile);
    consumable_items::set_flags(tile,uint16_t(flags|0x40));
    send_bytes(peer,g.lock_update(tile));
    consumable_items::set_flags(tile,flags);
    set_stat(s,valhowla_bits,(bits|bit)<<10|(stat(s,valhowla_bits)&0x3ff));
    if(nth<4) return;
    adventure::countdown(peer,s,false);
    fx(0x2e,px(tile),py(tile));
    playmod_manager::apply(peer,s,playmod_manager::remove(s,fenrir));
    mod_of(s,totem,totem_mod);
    side::bubble(peer,s.id,"`2You have completed the Challenge of Fenrir!!``");
    gain_xp(peer,s,1000);
    quests::epic(peer,s,18);
}
inline bool activate(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    const auto tile=size_t(y*100+x);
    if(room().game.foreground[tile]!=treasure) return false;
    if(!social::near_tile(s,x,y)) { side::bubble(peer,s.id,"You can't reach that item!"); return true; }
    touch(peer,s,tile);
    return true;
}
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t held,int x,int y) {
    if(held==challenge_item) return use(peer,s);
    if(!here(travel::world()) || moderation::is_mod(s) || held==32) return false;
    if(x<0 || y<0 || x>=100 || y>=60) return true;
    send_bytes(peer,room().game.lock_update(size_t(y*100+x))); // nobody builds in a balance world
    return true;
}
inline void on_enter(ENetPeer* peer,Session& s) { // GameWorld::AddClient @005ac159
    if(here(travel::world()) && invited(s))
        adventure::countdown(peer,s,true,playmod_manager::remaining(*playmod_manager::timed(s,fenrir),side::now_ms()));
}
// GameClient::Update: out of the hall once the challenge is over, unless mod 0x84 of the Totem still runs.
inline void expel(ENetPeer* peer,Session& s) {
    if(!here(travel::world()) || invited(s) || playmod_manager::has(s,totem_mod) || moderation::is_mod(s) || s.respawn_at) return;
    transfer(peer,s,"EXIT","");
}
inline const late::Register names({{4368,"Valhowla Treasure"},{4364,"Challenge of Fenrir"},{2994,"Great Wolf Totem"},{2992,"Wolf Whistle"},{4380,"Head Bangin' Steel Wolf"},{4362,"Ghost Wolf Monocle"},{410,"Checkpoint"}});
} // namespace valhowla
