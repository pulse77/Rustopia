#include <iostream>
#ifdef MODERN_FIXTURE
#include "modern_travel.hpp"
#endif
#include "gameplay.hpp"

static void check(bool value,const char* label) {
    if(!value) throw std::runtime_error(label);
}
int main() {
    try {
        gameplay::World world; gameplay::Inventory bag;
        world.item_actions.resize(1405,255);
        world.item_actions[2]=17; world.item_actions[3]=19;
        world.item_actions[14]=18; world.item_actions[242]=3;
        world.item_durability.assign(1405,6); world.item_reset_seconds.assign(1405,8);
        world.item_grow_seconds.assign(1405,1); world.item_collision.assign(1405,0);
        world.item_collision[2]=1;
        bag.add(2,5); bag.add(3,5); bag.add(14,5); bag.add(242,2);
        world.set_lock(2349,242,701);
        check(!world.can_edit(2449,1) && world.can_edit(2449,701),"user identity distinct from packet actor");
        const auto baseline=world.serialize(1000),inventory=bag.serialize();
        for(auto item:{18u,2u,3u,14u,242u,1404u}) {
            auto reply=world.edit(49,24,item,bag,701,1000,702); // Spoofed owner actor has no authority.
            check(reply.packets.empty() && !reply.inventory_changed && !reply.messages.empty(),"denied edit is atomic");
            check(world.serialize(1000)==baseline && bag.serialize()==inventory && world.damage.empty(),"denied edit preserves all state");
        }
        check(world.edit(49,25,18,bag,1,1000,702).packets.empty() && world.damage.empty(),"denied punch cannot accumulate damage");
        world.foreground[2449]=0; world.background[2449]=14;
        check(world.edit(49,24,18,bag,1,1000,702).packets.empty() && world.background[2449]==14,"background protected");
        world.background[2449]=0;
        world.trees[2449]={0,1,3,false}; world.foreground[2449]=3;
        check(world.edit(49,24,18,bag,1,2000,702).packets.empty() && world.trees.count(2449),"mature tree protected");
        world.trees.clear(); world.foreground[2449]=0;
        world.drops.emplace(1,gameplay::Drop{1,1600,768,2,3}); world.last_uid=1;
#ifdef MODERN_FIXTURE
        check(world.collect(1,bag,701,702).inventory_changed && bag.quantity(2)==8,"guest pickup");
        check(world.command("/drop 2 1",bag,1405,1608,776,{},702).inventory_changed
            && bag.quantity(2)==7 && world.drops.size()==1,"guest drop");
#else
        check(world.collect(1,bag,701,702).packets.empty() && world.drops.count(1),"pickup cannot borrow packet actor");
        const auto old_bag=bag.serialize();
        check(!world.command("/drop 2 1",bag,1405,1608,776,{},702).inventory_changed
            && bag.serialize()==old_bag && world.drops.size()==1,"drop command cannot bypass lock");
#endif
        world.set_lock(2349,242,701,{702});
        check(world.edit(49,24,2,bag,1,1000,702).inventory_changed && world.foreground[2449]==2,"access user can place");
        check(!world.edit(49,24,18,bag,1,1000,702).packets.empty() && world.foreground[2449]==0,"access user can break");
        check(world.collect(world.last_uid,bag,1,702).inventory_changed,"access user can collect");
        check(world.edit(49,23,18,bag,1,1000,702).packets.empty() && world.world_lock(),"access user cannot remove lock");
        world.set_lock(2349,242,701,{},true);
        check(world.can_edit(2449,702),"public lock permits building");
        check(world.edit(49,23,18,bag,1,1000,702).packets.empty(),"public user cannot remove lock");
        world.fixture_tiles[2449].flags=0x80;
        world.set_lock(2349,242,701);
        check(!world.can_edit(2449,702),"public target is not public world access");
        world.set_lock(2348,202,702);
        world.fixture_tiles[2449].parent=2348;
        check(world.can_edit(2449,702) && !world.can_edit(2449,701),"parent lock overrides world lock");
        world.fixture_tiles[2449].parent=60000;
        check(!world.can_edit(2449,701),"bad parent fails closed");
        world.fixture_tiles[2449].parent=2348;
        world.fixture_tiles[2348].extra.resize(9);
        check(!world.can_edit(2449,701),"malformed lock fails closed");
        world.fixture_tiles[2449].parent=0;
        check(!world.edit(49,23,18,bag,1,1000,701).packets.empty() && !world.world_lock(),"owner can remove world lock");
        check(world.can_edit(2449,702),"world unlock applies immediately");
        world.foreground[2348]=0; world.fixture_tiles.erase(2348);
        const auto placed=world.edit(49,23,242,bag,1,1000,701);
        check(placed.inventory_changed && placed.packets[0][4]==5 && world.lock_at(2349)->owner==701,"placement sends full lock state");
        const auto before=bag.quantity(242);
        check(world.edit(48,23,242,bag,1,1000,701).packets.empty() && bag.quantity(242)==before,"no duplicate world lock");
        std::cout << "WORLD-PERMISSIONS PASS owner/access/public/denied, actor spoofing, layers/seeds/harvest/pickup, malformed parents and lock lifecycle\n";
        return 0;
    } catch(const std::exception& error) {std::cerr << error.what() << '\n'; return 1;}
}
