// SPDX-License-Identifier: MIT
// Spirit Storage Unit: steam pushes Ghost-In-A-Jar objects lying on the unit into it.
// Laboratory::HandleSpiritStorage @006ddeb0, SpiritStoragePrize @005f2320. Tile extra 41
// is one u32, the ghost count (TileExtra::Init @007957d0 case 0x52).
#pragma once
namespace spirit_storage {
constexpr uint16_t jar=3722, unit=3724, destroyed=3726;
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {jar,"Ghost-In-A-Jar"},{unit,"Spirit Storage Unit"},{destroyed,"Destroyed Spirit Storage Unit"},
    {3734,"Warning Background"},{3732,"Warning Block"},{3748,"Bone Spikes"},{3706,"B.O.O. Shirt"},{3712,"B.O.O. Helmet"},
    {3708,"B.O.O. Pants"},{3718,"Rubber Boots"},{3728,"Ectoplasm Sample"},{3730,"Crystallized Ghost"},{3788,"Riding Broomstick"},
    {3750,"Ghost Charm"},{3738,"Haunted Pants"},{3736,"Demon Control Cap"},
};
inline unsigned verify_catalog(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& [id,name]:catalog_names)
        if(id>=names.size() || names[id]!=name) { log("CATALOG spirit id "+std::to_string(id)+" is not "+name); ++bad; }
    return bad;
}
// `over` is the ghost count above 20.
template<class Random> inline uint16_t prize(int over,Random random) {
    if(over<5) return 3734;
    if(over<7) return 3732;
    if(over<9) return 3748;
    if(over<16) { static constexpr uint16_t clothes[4]={3708,3706,3712,3718}; return clothes[random(4)]; }
    if(over<20) return 3728;
    if(over<25) return 3730;
    if(over==25) return 3788;
    if(over<29) return 3750;
    return over<35?3738:3736;
}
// Returns whether any ghost was stored.
template<class Random> inline bool store(gameplay::World& g,size_t index,std::vector<wire::Bytes>& out,
                                         std::vector<std::string>& messages,std::set<uint32_t>& prizes,Random random) {
    const auto tile=g.fixture_tiles.find(index);
    if(tile==g.fixture_tiles.end() || tile->second.extra.size()!=5 || tile->second.extra[0]!=41) return false;
    unsigned ghosts=0;
    for(auto d=g.drops.begin();d!=g.drops.end();) {
        if(d->second.item!=jar || gameplay::World::object_tile(d->second)!=index) { ++d; continue; }
        ghosts+=d->second.amount;
        out.push_back(side::object_removal(d->first));
        d=g.drops.erase(d);
    }
    if(!ghosts) return false;
    auto& extra=tile->second.extra;
    uint32_t count=wire::at32(extra.data()+1);
    while(ghosts--) {
        ++count;
        // RandomRangeFloat(0,100) < count-20: one more percent per ghost above 20.
        if(count<=20 || random(100000)>=int(count-20)*1000) continue;
        const auto won=prize(int(count)-20,random);
        g.foreground[index]=destroyed; g.fixture_tiles.erase(index); g.damage.erase(index);
        // [S] The ghosts still to be stored are released by NPCList::AddGhost in the
        // reference. This server has no ghost NPCs, so none appear and the message
        // leaves them out, as the reference does when AddGhost fails.
        gameplay::Result r;
        g.spawn_scattered(r,int(index%100),int(index/100),won,1);
        for(const auto& b:r.packets) out.push_back(b);
        if(won==3750) for(const auto& [uid,d]:g.drops) if(d.item==won && gameplay::World::object_tile(d)==index) prizes.insert(uid);
        const auto name=dialogs::item_name(won);
        const bool vowel=!name.empty() && std::string("aeiouAEIOU").find(name[0])!=std::string::npos;
        messages.push_back("`#[A `9Spirit Storage Unit`` exploded, bringing forth a"+std::string(vowel?"n":"")+" `9"+name+"`` from The Other Side!]``");
        return true;
    }
    wire::put32(extra,1,count);
    out.push_back(g.lock_update(index));
    return true;
}
}
