#pragma once
static void check(bool ok,const char* message) { if(!ok) throw std::runtime_error(message); }
template<class F> static void rejects(F f) {
    bool rejected=false; try { f(); } catch(const std::runtime_error&) { rejected=true; }
    check(rejected,"malformed input was accepted");
}
static void check_catalog() {
    wire::Writer w;
    w.u16(27);
    w.u32(33);
    for (uint32_t id = 0; id < 33; ++id) {
        w.u32(id);
        w.u16(0);
        w.u8(id == 1 ? 20 : 17);
        w.u8(0);
        w.str16(id == 0 ? "1" : ""); // 'a' encoded for ID 0
        w.str16("atlas.rttex");
        w.raw(wire::Bytes(13));
        w.u8(1); w.u8(18); w.u32(8); w.u8(3);
        w.raw(wire::Bytes(3));
        w.str16("");
        w.raw(wire::Bytes(8 + 8 + 16));
        w.u32(3600);
        w.raw(wire::Bytes(4 + 6 + 80 + 2 + 46 + 4 + 19 + 2 + 5 + 2 + 5));
        w.str16("extension");
    }
    auto db = wire::Items::decode(w.data);
    check(db.bytes == w.data && db.checksum == wire::hash(w.data), "catalog wire identity");
    check(db.count == 33 && db.names.at(0) == "a" && db.actions.at(0) == 17 &&
          db.clothing.at(0) == 255 && db.clothing.at(1) == 3, "catalog name and clothing");
    check(db.reset_seconds.at(32) == 8 && db.grow_seconds.at(32) == 3600 &&
          db.durability.at(32) == 18 && db.collision.at(32) == 1, "catalog gameplay fields");
    auto invalid = w.data;
    invalid[0] = 26;
    rejects([&]{ wire::Items::decode(invalid); });
    invalid = w.data;
    invalid[6] = 1;
    rejects([&]{ wire::Items::decode(invalid); });
    invalid = w.data;
    invalid.push_back(0);
    rejects([&]{ wire::Items::decode(invalid); });
    w.data.pop_back();
    rejects([&]{ wire::Items::decode(w.data); });
}

static void check_locks_and_drop_limits() {
    gameplay::World world;
    gameplay::Inventory bag;
    world.item_actions.resize(16015, 255);
    for (uint16_t id : {242,1796,7188,2408,2950,4428,4802,5260,5814,5980,8470,9640,
                        10410,11550,11586,14296,14536,14538,11902,12654,13200,13636,16014}) {
        world.item_actions[id] = 3;
        check(bag.add(id, 2), "seed lock inventory");
        const auto placed = world.edit(49,24,id,bag,7,1000,701);
        check(placed.inventory_changed && placed.packets.at(0)[4]==5 && bag.quantity(id)==1 &&
              world.world_lock()==2449 && world.lock_at(2449)->owner==701, "place world lock");
        check(!world.edit(48,24,id,bag,7,1000,701).inventory_changed && bag.quantity(id)==1,
              "duplicate world lock rejected");
        check(!world.can_edit(0,702), "private world lock excludes guests");
        world.set_lock(2449,id,701,{702});
        check(world.can_edit(0,702) && world.edit(49,24,18,bag,701,1000,702).packets.empty(),
              "access user cannot remove a lock by borrowing owner net ID");
        world.set_lock(2449,id,701,{},true);
        check(world.can_edit(0,703) && world.edit(49,24,18,bag,701,1000,703).packets.empty(),
              "public access excludes lock removal");
        check(!world.edit(49,24,18,bag,7,1000,701).packets.empty() && !world.world_lock() &&
              world.drops.at(world.last_uid).item==id, "owner recovers world lock as drop");
    }
    world.item_actions[11072] = 17;
    check(world.is_world_lock(11072) && bag.add(11072,1) &&
          !world.edit(49,24,11072,bag,7,1000,701).inventory_changed && !world.world_lock(),
          "catalog placeholder cannot create a lock without an owner");

    std::vector<int32_t> access;
    for (int i=1; i<=128; ++i) access.push_back(i);
    world.set_lock(0,242,701,access);
    auto update = world.lock_update(0);
    check(update.size()==60+8+18+4*128 && world.lock_at(0)->access==access &&
          world.can_edit(22,128), "maximum access list survives serialization");
    access.push_back(129);
    rejects([&]{ world.set_lock(0,242,701,access); });
    check(world.lock_update(0)==update, "oversized access leaves previous lock intact");
    world.fixture_tiles[0].extra.pop_back();
    check(!world.can_edit(22,701), "missing modern lock tail fails closed");

    gameplay::World full;
    full.item_durability.assign(34,6);
    full.item_reset_seconds.assign(34,8);
    full.item_flags.assign(34,gameplay::World::permanent); // Deterministic: the block drops itself.
    full.foreground[2449]=3;
    full.trees[2449]={0,1,3,false};
    full.last_uid=INT32_MAX-1;
    check(full.edit(49,24,18,bag,7,1000).packets.empty() && full.trees.count(2449) &&
          full.drops.empty(), "harvest needs space for both drop IDs");
    check(full.edit(48,25,18,bag,7,1000).packets.size()==3 && full.last_uid==INT32_MAX,
          "last valid drop ID");
    check(full.edit(47,25,18,bag,7,1000).packets.empty() && full.foreground[2547]==2 &&
          full.damage.empty(), "no damage on exhausted UID space");
    full.drops.clear();
    for (uint32_t i=1; i<=6000; ++i) full.drops.emplace(i,gameplay::Drop{i,0,0});
    full.last_uid=6000;
    check(bag.add(2,1) && !full.command("/drop 2 1",bag,34,0,0).inventory_changed &&
          bag.quantity(2)==1, "world object cap preserves inventory");
    check(full.collect(1,bag,7).inventory_changed &&
          !full.command("/drop 2 1",bag,34,-1,0).inventory_changed &&
          full.command("/drop 2 1",bag,34,0,0).inventory_changed &&
          full.drops.count(6001), "valid drop after collection gets fresh ID");
}

#include "character_state_test.hpp"
#include "session_rules_test.hpp"
#include "progress_test.hpp"
#include "life_goals_test.hpp"
#include "quests_test.hpp"
#include "steam_cooking_test.hpp"
#include "consumable_items_test.hpp"
#include "challenge_timer_test.hpp"
#include "growch_test.hpp"
#include "item_effects_test.hpp"
#include "seasonal_test.hpp"
static int self_test() {
    try {
        character_state_test();
        session_rules_test();
        progress_test();
        life_goals_test();
        quests_test();
        steam_cooking_test();
        consumable_items_test();
        challenge_timer_test();
        growch_test();
        item_effects_test();
        seasonal_test();
        {
            const auto map=wire::map_packet({1,2},123456);
            check(wire::at32(map.data()+24)==0 && wire::at32(map.data()+48)==123456 &&
                  wire::at32(map.data()+56)==2,"map timestamp and invite settings");
            auto door=wire::use_door(42,32,64,true);
            check(door.size()==60 && door[4]==29 && wire::at32(door.data()+8)==42 &&
                  wire::at32(door.data()+24)==1 && wire::at32(door.data()+28)==0x42000000 &&
                  wire::at32(door.data()+32)==0x42800000,"teleport actor, sound and coordinates");
            check(wire::at32(wire::use_door(42,32,64,false).data()+24)==0,"normal door sound");
            auto delta=wire::inventory_delta(242,1,0);
            check(delta[4]==13 && delta[6]==1 && delta[7]==0 &&
                  wire::at32(delta.data()+24)==242,"actor-only removal");
            modern_trade::Side offer;
            offer.slots={{2,4},{5,2}};
            check(modern_trade::matches_offer(offer,{"2|4","5|2"}) &&
                  !modern_trade::matches_offer(offer,{"5|2"}) &&
                  !modern_trade::matches_offer(offer,{"2|4","2|4"}) &&
                  !modern_trade::matches_offer(offer,{"5|2","2|4"}) &&
                  !modern_trade::matches_offer(offer,{"2|4","5|3"}),"trade must acknowledge complete ordered snapshot");
        }
        check(wire::hash({})==0x55555555,"empty hash vector");
        check(wire::hash({'a','b','c'})==0xaaac3b4d,"abc hash vector");
        const wire::Bytes golden={2,0,2,1,0,0,0,'X',1,5,0x78,0x56,0x34,0x12};
        auto encoded=wire::variants({wire::Variant::str("X"),wire::Variant::uint(0x12345678)});
        check(encoded==golden,"variant golden bytes");
        auto v=wire::parse_variants(golden.data(),golden.size());
        check(v.size()==2 && v[0].text=="X" && v[1].number==0x12345678,"variant fixture parse");
        for(size_t n=0;n<golden.size();++n) rejects([&]{wire::parse_variants(golden.data(),n);});
        auto bad=golden; bad[8]=0; rejects([&]{wire::parse_variants(bad.data(),bad.size());});
        rejects([]{wire::Writer w(3); w.u32(0);});
        rejects([]{wire::variants(std::vector<wire::Variant>(7,wire::Variant::str("x")));});
        rejects([]{wire::variants({wire::Variant::str(std::string(65537,'x'))});});
        auto packet=wire::update(1,golden);
        check(packet.size()==74 && packet[0]==4 && packet[4]==1
            && wire::at32(packet.data()+8)==UINT32_MAX && wire::at32(packet.data()+16)==8
            && wire::at32(packet.data()+24)==UINT32_MAX && wire::at32(packet.data()+56)==14,"update offsets");
        wire::validate_update(packet.data(),packet.size());
        for(size_t n=0;n<packet.size();++n) rejects([&]{wire::validate_update(packet.data(),n);});
        auto padded=packet; padded.push_back(0);
        check(wire::validate_update(padded.data(),padded.size(),true)==packet.size(),"incoming extended packet padding");
        rejects([&]{wire::validate_update(padded.data(),padded.size());});
        rejects([&]{wire::validate_update(packet.data(),packet.size()-1,true);});
        auto client=wire::update(0,{}); client.push_back(0);
        check(client.size()==61 && wire::validate_update(client.data(),client.size(),true)==60,"Windows 61-byte update");
        client.back()=0xab;
        check(wire::validate_update(client.data(),client.size(),true)==60,"incoming padding need not be NUL");
        wire::put32(client,56,UINT32_MAX);
        check(wire::validate_update(client.data(),client.size(),true)==60,"unflagged length ignored");
        wire::put32(client,16,8);
        rejects([&]{wire::validate_update(client.data(),client.size(),true);});
        wire::put32(packet,56,UINT32_MAX); rejects([&]{wire::validate_update(packet.data(),packet.size());});
        check_catalog();
        check_locks_and_drop_limits();
        const wire::Bytes invgold={1,100,0,0,0,2,0,18,0,1,0,32,0,1,0};
        gameplay::World game; gameplay::Inventory bag;
        check(bag.serialize()==invgold,"inventory uses u16 count and permanent tools");
        auto world=game.serialize(); wire::Reader r(world);
        check(r.u16()==28 && r.u32()==64 && r.str16()==travel::world(),"world prefix");
        check(r.u32()==100 && r.u32()==60 && r.u32()==6000,"world dimensions");
        check(r.u32()==0 && r.u8()==0,"world tile header");
        const auto tiles_start=r.pos;
        for(int y=0;y<60;++y) for(int x=0;x<100;++x) {
            auto fg=r.u16(), bg=r.u16(), parent=r.u16(), flags=r.u16();
            bool door=x==50 && y==24;
            check(parent==0 && flags==(door?1:0),"world tile flags");
            check(bg==(y>=25?14:0),"world background");
            check(fg==(door?6:(y==59 || (x==50 && y==25)?8:(y>=25?2:0))),"world foreground");
            if(door) check(r.u8()==1 && r.str16()=="EXIT" && r.u8()==0,"door extra fixture");
        }
        for(int i=0;i<3;++i) check(r.u32()==0,"object map prefix");
        const auto objects_start=r.pos;
        check(r.u32()==0 && r.u32()==0,"empty object map");
        for(int i=0;i<4;++i) check(r.u32()==0,"world trailer");
        check(r.u32()==0 && r.u16()==0,"v28 suffix");
        r.end();
        // Synthetic one-hit catalog for existing drop/inventory checks.
        game.item_durability.assign(834,6); game.item_flags.assign(834,gameplay::World::permanent); game.item_reset_seconds.assign(834,8);
        check(game.serialize()==world,"initial mutable map matches verified fixture");
        {
            gameplay::World switches;
            switches.item_actions.resize(1277);
            switches.item_actions[1276]=12;
            switches.item_durability.assign(1277,180);
            switches.item_reset_seconds.assign(1277,30);
            switches.foreground[2349]=1276;
            for(bool on:{true,false}) {
                auto hit=switches.edit(49,23,18,bag,7);
                check(hit.packets.size()==1 && hit.packets[0][4]==8 &&
                      bool(switches.fixture_tiles[2349].flags&64)==on,"one switch per hit");
            }
            check(!gameplay::World::switches(12,0x1314,false,12) &&
                  gameplay::World::switches(12,0x1314,true,6) &&
                  !gameplay::World::switches(31,0x69e,true,6),"switch exceptions");
        }
        {
            gameplay::World wet; gameplay::Inventory buckets;
            wet.item_actions.resize(823); wet.item_actions[822]=8;
            check(buckets.add(822,4),"water inventory");
            wet.set_lock(2449,242,71);
            wet.fixture_tiles[2450]={2,2449,{}};
            check(!wet.edit(50,24,822,buckets,72).inventory_changed && buckets.quantity(822)==4,
                  "locked water edit rejected before debit");
            auto splash=wet.edit(50,24,822,buckets,71);
            check(splash.personal_packets.at(0)[4]==13 && splash.packets.at(0)[4]==5 &&
                  buckets.quantity(822)==3,"water delta and tile update");
            auto& tile=splash.packets.at(0);
            wire::Reader tr(tile.data()+60,tile.size()-60);
            check(tr.u16()==6 && tr.u16()==0 && tr.u16()==0 && tr.u16()==0x403 &&
                  tr.u16()==2449 && tr.u8()==1 && tr.str16()=="EXIT" && tr.u8()==0,
                  "water preserves main door extra and parent");
            tr.end();
            wet.edit(50,24,822,buckets,71);
            check(wet.fixture_tiles.at(2450).flags==2,"bucket clears only water");
            wet.foreground[2448]=5;
            wet.trees[2448]={1000,100,3,false};
            wet.edit(48,24,822,buckets,71,2000);
            auto packet=wet.lock_update(2448,3000);
            check(packet[66]==0x11 && packet[67]==4 && packet[68]==4 &&
                  wire::at32(packet.data()+69)==2,"water preserves growing tree");
        }
        {
            // OnBlockSmashSpawnThings @008adee0: 1/12 block, 1/4 seed, 2/3 gems-only.
            gameplay::World odds; odds.rng.seed(1);
            odds.item_actions.resize(10,255); odds.item_actions[3]=19;
            odds.item_rarity.assign(10,40); odds.item_flags.assign(10,0);
            unsigned blocks=0,seeds=0,gems=0; const unsigned trials=12000;
            for(unsigned i=0;i<trials;++i) {
                gameplay::Result r; odds.drops.clear(); odds.smash_rewards(r,10,10,2);
                for(auto& [uid,d]:odds.drops) { blocks+=d.item==2; seeds+=d.item==3; gems+=d.item==112?d.amount:0; }
            }
            check(blocks>trials/12-200 && blocks<trials/12+200 && seeds>trials/4-300 && seeds<trials/4+300,"break drop odds");
            // q=10 -> Random(10): mean 4.5 per gem roll plus 1/20.
            check(gems>trials*2/3*4 && gems<trials*2/3*5,"break gem amounts");
            gameplay::Result split; odds.drops.clear(); odds.spawn_gems(split,10,10,167);
            std::vector<unsigned> values; for(auto& [uid,d]:odds.drops) values.push_back(d.amount);
            check(values==std::vector<unsigned>{100,50,10,5,1,1},"gems split greedily 100/50/10/5/1");
            check(odds.collect(odds.drops.begin()->first,bag,7).gems==100,"gem pickup credits the balance");
            odds.item_flags[2]=gameplay::World::permanent;
            check(odds.break_xp(2)==0 && (odds.item_flags[2]=0,odds.break_xp(2))==9 && gameplay::World::xp_needed(1)==150,"break XP and level curve");
            gameplay::Result merged; odds.drops.clear();
            odds.spawn_scattered(merged,10,10,2,3); odds.spawn_scattered(merged,10,10,2,4);
            check(odds.drops.size()==1 && odds.drops.begin()->second.amount==7 && merged.packets.back()[8]==0xfd,"same-tile drops merge with -3 updates");
        }
        {
            gameplay::World area; gameplay::Inventory locks;
            area.item_actions.resize(243,255); area.item_actions[202]=3; area.item_actions[242]=3;
            check(locks.add(202,2) && locks.add(242,1),"lock inventory");
            const auto placed=area.edit(30,20,202,locks,7,1000,71);
            check(placed.inventory_changed && placed.packets.at(0)[4]==15 && wire::at32(placed.packets[0].data()+12)==10
                  && locks.quantity(202)==1,"small lock covers ten tiles");
            check(area.fixture_tiles.at(2031).parent==2030 && area.can_edit(2031,71) && !area.can_edit(2031,72)
                  && area.can_edit(2050,72),"area lock children follow the lock");
            check(!area.edit(31,20,202,locks,8,1000,72).inventory_changed,"no locks inside someone else's area");
            check(!area.edit(10,10,242,locks,8,1000,72).inventory_changed,"world lock refused while others own locks");
            auto ring=area.tiles_this_would_lock(1000,4);
            {
                // Placement rules (world-tiles.md section 3) and Builder's Lock modes.
                gameplay::World rules; rules.item_actions.assign(5000,17); rules.item_flags.assign(5000,0);
                rules.item_names.assign(5000,"?"); rules.item_names[226]="Signal Jammer";
                rules.item_flags[300]=gameplay::World::untradeable; rules.item_flags[301]=gameplay::World::world_locked_only;
                check(rules.placement_problem(1000,300,7)=="Only the world's owner can place Untradeable items.","untradeable placement");
                check(rules.placement_problem(1000,301,7)=="This item can only be used in World-Locked worlds!","world lock only item");
                rules.foreground[10]=226;
                // Jammer duplicates use the HandleTileChangeRequest jammer line (asm 5b5476).
                check(rules.placement_problem(1000,226,7)=="This world already has a `$Signal Jammer`` somewhere on it, installing two would be dangerous!","one jammer per world");
                rules.set_lock(2000,4994,7,{8},false,0x40);
                rules.fixture_tiles[2001].parent=2000;
                check(rules.builder_lock_problem(2001,9,true)=="This lock allows building only!" && rules.builder_lock_problem(2001,9,false).empty()
                      && rules.builder_lock_problem(2001,8,true).empty() && rules.builder_lock_problem(2001,7,true).empty(),"builder lock modes");
                rules.set_lock(2000,4994,7,{8},false,0xc0);
                check(rules.builder_lock_problem(2001,8,true)=="This lock allows building only!","admins are limited");
                check(gameplay::World::background_action(22) && gameplay::World::background_action(28) && !gameplay::World::background_action(17),"background layer actions");
                // Providers: Cow 866 yields 1-3 milk 868 when ready, 1 XP, extra type 9.
                rules.item_names[866]="Cow"; rules.item_durability.assign(5000,30); rules.item_reset_seconds.assign(5000,5);
                rules.configure_providers();
                gameplay::Inventory cows; check(cows.add(866,1),"cow inventory");
                const auto placed=rules.edit(10,20,866,cows,7,1000,7);
                check(placed.inventory_changed && rules.provider_tiles.count(2010),"provider placed");
                rules.provider_tiles[2010].initial_age=rules.provider_tiles[2010].duration;
                wire::Writer tile; rules.write_tile(tile,2010,1000);
                check(tile.data[6]&1 && tile.data[8]==9,"provider extra type 9");
                const auto milked=rules.edit(10,20,18,cows,7,1000,7);
                unsigned milk=0; for(const auto& [uid,d]:rules.drops) if(d.item==868) milk+=d.amount;
                check(milked.xp==1 && milk>=1 && milk<=3 && rules.provider_tiles[2010].initial_age<14400,"provider yield and regrowth");
                // Dice (action 36): extra type 8 on placement, a new face 0-5 on each hit.
                rules.item_actions[456]=36; check(cows.add(456,1),"dice inventory");
                rules.edit(12,20,456,cows,7,1000,7);
                check(rules.fixture_tiles.at(2012).extra==wire::Bytes{8,0},"dice placed with extra 8");
                rules.edit(12,20,18,cows,7,1200,7);
                check(rules.fixture_tiles.at(2012).extra.size()==2 && rules.fixture_tiles.at(2012).extra[1]<6,"dice roll");
                // Fires: spread to blocks only, a Firehouse puts them out.
                {
                    gameplay::World burn; burn.item_actions.assign(5000,17); burn.item_flags.assign(5000,0);
                    for(int x=40;x<60;++x) for(int y=20;y<30;++y) burn.foreground[size_t(y*100+x)]=2;
                    burn.set_fire(2550,true);
                    gameplay::Result spread;
                    for(int i=0;i<60;++i) burn.update_fires(spread,1000);
                    bool only_blocks=true;
                    for(auto i:burn.burning()) only_blocks&=burn.foreground[i]==2;
                    check(only_blocks,"fire stays on blocks");
                    burn.set_fire(2550,true); burn.foreground[0]=3072;
                    for(int i=0;i<40;++i) burn.update_fires(spread,1000);
                    check(burn.burning().empty(),"firehouse puts fires out");
                    burn.foreground[3000]=2302; burn.timed_tiles[3000]=1000;
                    gameplay::Result maint; burn.hourly_maintenance(maint,1000+86399999ull);
                    check(burn.foreground[3000]==2302,"timed tile kept for a day");
                    burn.hourly_maintenance(maint,1000+86400000ull);
                    check(burn.foreground[3000]==0 && burn.timed_tiles.empty(),"timed tile removed after a day");
                }
            }
            area.set_lock(2030,202,71,{72,-140},false,0x01);
            check(area.lock_at(2030)->flags==0x01 && area.lock_at(2030)->access.back()==-140,"lock flags and negative BPM entry");
            area.background[2031]=0; area.foreground[2031]=0;
            const auto again=area.reapply_area_lock(2030);
            check(again.empty() && area.fixture_tiles.at(2031).parent!=2030,"ignore empty air skips sky tiles");
            check(ring==std::vector<size_t>{900,1100,1001,901},"nearest connected tiles first, x outer then y");
        }
        {
            gameplay::World made; made.rng.seed(5); made.generate_default();
            const auto door=made.main_door();
            check(door/100==23 && door%100>=3 && door%100<97 && made.foreground[door+100]==8,"generated main door");
            unsigned rocks=0, lava=0;
            for(size_t i=0;i<6000;++i) {
                const auto y=i/100;
                if(y<23) check(!made.foreground[i] && !made.background[i],"generated sky");
                if(y>=54) check(made.foreground[i]==8,"generated bedrock");
                if(y>=24) check(made.background[i]==14,"generated cave background");
                if(made.foreground[i]==10) { ++rocks; check(y>=25 && y<54,"rock rows"); }
                if(made.foreground[i]==4) { ++lava; check(y>=50 && y<54,"lava rows"); }
            }
            check(rocks>50 && rocks<=100 && lava>80 && lava<=160,"rock and lava counts");
        }
        game.weather=19;
        const auto weather_map=game.serialize();
        check(wire::at32(weather_map.data()+weather_map.size()-22)==19,"base weather saved for rejoin");
        game.weather=0;
        check(game.edit(-1,25,18,bag,7).packets.empty(),"negative coordinate rejected");
        check(game.edit(100,25,18,bag,7).packets.empty(),"out of bounds coordinate rejected");
        check(game.edit(50,25,18,bag,7).packets.empty(),"bedrock protected");
        check(game.edit(50,24,18,bag,7).packets.empty(),"door protected");
        check(game.edit(49,24,2,bag,7).packets.empty(),"placement without inventory rejected");
        auto broken=game.edit(49,25,18,bag,7);
        check(broken.packets.size()==3 && game.foreground[2549]==0 && game.drops.count(1),"break creates exactly one drop");
        check(broken.packets[0][4]==8 && wire::at32(broken.packets[0].data()+24)==6,"final damage precedes removal");
        check(wire::at32(broken.packets[1].data()+24)==18 && wire::at32(broken.packets[1].data()+48)==49,"break packet fields");
        auto drop=broken.packets[2];
        check(drop[4]==14 && wire::at32(drop.data()+8)==UINT32_MAX && wire::at32(drop.data()+24)==2
            && wire::at32(drop.data()+20)==0x3f800000,"drop create golden fields");
        auto snapshot=game.serialize();
        wire::Reader objects(snapshot.data()+objects_start,snapshot.size()-(objects_start));
        check(objects.u32()==1 && objects.u32()==1 && objects.u16()==2,"snapshot object count/counter/item");
        objects.skip(8); check(objects.u8()==1 && objects.u8()==0 && objects.u32()==1,"object record count/flags/UID");
        check(game.edit(49,24,18,bag,7).packets.empty(),"empty tile cannot create drop");
        auto pickup=game.collect(1,bag,7);
        check(bag.dirt==1 && game.drops.empty() && pickup.packets.size()==1
            && wire::at32(pickup.packets[0].data()+8)==7 && wire::at32(pickup.packets[0].data()+24)==1,"pickup actor/UID and inventory");
        check(game.collect(1,bag,7).packets.empty() && bag.dirt==1,"duplicate pickup rejected");
        check(game.edit(49,25,2,bag,7).packets.size()==1 && bag.dirt==0 && game.foreground[2549]==2,"place consumes dirt and restores tile");
        game.edit(99,58,18,bag,7); bag.dirt=200;
        check(game.collect(2,bag,7).packets.empty() && game.drops.count(2),"full stack leaves drop intact");
        bag.dirt=0; check(!game.collect(2,bag,7).packets.empty(),"pickup has no reach dependency");
        gameplay::World blocks; gameplay::Inventory blocks_bag;
        blocks.item_durability.assign(834,6); blocks.item_flags.assign(834,gameplay::World::permanent); blocks.item_reset_seconds.assign(834,8);
        blocks.item_actions.resize(834,255);
        blocks.item_actions[100]=17; blocks.item_actions[52]=18;
        blocks.item_actions[34]=20; blocks.item_actions[3]=19; blocks.item_actions[20]=10;
        for(uint16_t id:{uint16_t(4),uint16_t(10),uint16_t(100)}) {
            check(blocks_bag.add(id,2),"give block for placement");
            auto placed_block=blocks.edit(49,24,id,blocks_bag,7);
            check(placed_block.packets.size()==1 && blocks.foreground[2449]==id && blocks_bag.quantity(id)==1
                && wire::at32(placed_block.packets[0].data()+24)==id,"generic block placement consumes correct item");
            check(blocks.edit(49,24,id,blocks_bag,7).packets.empty() && blocks_bag.quantity(id)==1,"occupied block placement is atomic");
            auto broken_block=blocks.edit(49,24,18,blocks_bag,7);
            check(broken_block.packets.size()==3 && blocks.foreground[2449]==0
                && blocks.drops.at(blocks.last_uid).item==id && wire::at32(broken_block.packets[2].data()+24)==id,"breaking drops actual block item");
            check(blocks.edit(49,24,18,blocks_bag,7).packets.empty(),"repeat break on empty layers rejected");
            check(blocks.collect(blocks.last_uid,blocks_bag,7).inventory_changed && blocks_bag.quantity(id)==2,"block pickup restores correct inventory");
        }
        check(blocks_bag.add(52,1),"give background");
        check(blocks.edit(49,24,52,blocks_bag,7).inventory_changed && blocks.background[2449]==52 && !blocks.foreground[2449],"background placed in correct layer");
        check(blocks.edit(49,24,10,blocks_bag,7).inventory_changed,"foreground may coexist with background");
        blocks.edit(49,24,18,blocks_bag,7);
        check(blocks.background[2449]==52 && blocks.drops.at(blocks.last_uid).item==10,"punch prioritizes foreground");
        auto background_break=blocks.edit(49,24,18,blocks_bag,7);
        check(background_break.packets.size()==3 && !blocks.background[2449] && blocks.drops.at(blocks.last_uid).item==52,"punch breaks exposed background");
        gameplay::World progressive; gameplay::Inventory punch_bag;
        progressive.item_durability.assign(263,0); progressive.item_reset_seconds.assign(263,0); progressive.item_flags.assign(263,gameplay::World::permanent);
        progressive.item_durability[2]=18; progressive.item_reset_seconds[2]=8;
        progressive.item_durability[10]=60; progressive.item_reset_seconds[10]=5;
        progressive.item_durability[262]=90; progressive.item_reset_seconds[262]=4;
        progressive.item_durability[14]=6; progressive.item_reset_seconds[14]=8;
        for(auto spec: {std::pair<uint16_t,unsigned>{2,3},{10,10},{262,15}}) {
            progressive.foreground[2449]=spec.first;
            for(unsigned hit=1;hit<=spec.second;++hit) {
                auto reply=progressive.edit(49,24,18,punch_bag,7,hit*200);
                check(reply.packets[0][4]==8 && wire::at32(reply.packets[0].data()+24)==6,"damage is an increment");
                check(reply.packets.size()==(hit==spec.second?3:1),"drop/removal only at durability threshold");
                check(progressive.foreground[2449]==(hit==spec.second?0:spec.first),"solid remains during partial damage");
            }
            check(progressive.drops.at(progressive.last_uid).item==spec.first && !progressive.damage.count(2449),"final hit drops matching item and clears damage");
        }
        progressive.foreground[2449]=2;
        progressive.edit(49,24,18,punch_bag,7,10000);
        progressive.edit(49,24,18,punch_bag,7,10200);
        progressive.edit(49,24,18,punch_bag,7,18201);
        check(progressive.damage.at(2449).amount==6 && progressive.foreground[2449]==2,"inactivity starts a new damage sequence");
        progressive.edit(49,24,18,punch_bag,7,26201);
        check(progressive.damage.at(2449).amount==12,"expiry equality preserves damage and refreshes deadline");
        progressive.edit(49,24,18,punch_bag,7,26401);
        check(!progressive.foreground[2449] && !progressive.damage.count(2449),"final hit after deadline refresh removes foreground");
        progressive.background[2449]=14;
        progressive.edit(49,24,18,punch_bag,7,26601);
        check(!progressive.background[2449],"background starts undamaged after foreground removal");
        auto changed_map=blocks.serialize(); wire::Reader map_reader(changed_map); map_reader.skip(tiles_start+2449*8);
        check(map_reader.u16()==0 && map_reader.u16()==0,"world snapshot preserves edited background");
        for(uint16_t id:{uint16_t(34),uint16_t(3),uint16_t(20),uint16_t(6),uint16_t(8)}) {
            check(blocks_bag.add(id,1),"give unsupported item");
            check(blocks.edit(49,24,id,blocks_bag,7).packets.empty() && blocks_bag.quantity(id)==1,"unsupported/protected placement preserves inventory");
        }
        check(blocks.edit(49,24,834,blocks_bag,7).packets.empty() && blocks.edit(49,24,65538,blocks_bag,7).packets.empty(),"unloaded and oversized placement rejected");
        gameplay::World commands; gameplay::Inventory admin;
        check(commands.command("/give 4 150",admin,834,1600,768).inventory_changed && admin.quantity(4)==150,"give arbitrary loaded item");
        check(!commands.command("/give 4 51",admin,834,1600,768).inventory_changed && admin.quantity(4)==150,"give rejects stack overflow atomically");
        for(const auto& text:{"/give 834 1","/give -1 1","/give 4 0","/give 4 201","/give 4 1 extra","/give 4 1x","/give 18 1","/give 999999999999 1"})
            check(!commands.command(text,admin,834,1600,768).inventory_changed,"malformed/unloaded item rejected");
        auto created=commands.command("/drop 4 50",admin,834,1600,768);
        check(created.packets.size()==1 && admin.quantity(4)==100 && commands.drops.at(1).item==4 && commands.drops.at(1).amount==50,"drop removes requested quantity and records item");
        check(wire::at32(created.packets[0].data()+24)==4 && wire::at32(created.packets[0].data()+20)==0x42480000,"drop packet item and amount");
        check(commands.collect(1,admin,7).inventory_changed && admin.quantity(4)==150,"pickup arbitrary item quantity");
        check(commands.command("/trash 4 150",admin,834,0,0).inventory_changed && !admin.quantity(4),"trash removes empty stack");
        for(uint16_t id=100;id<198;++id) check(admin.add(id,1),"fill available inventory slots");
        check(!admin.add(2,1) && !admin.add(198,1) && admin.add(100,1),"capacity rejects new stacks but permits existing stack");
        commands.drops.emplace(2,gameplay::Drop{2,0,0,4,1});
        check(!commands.collect(2,admin,7).inventory_changed && commands.drops.count(2),"full bag pickup preserves drop");
        check(admin.serialize().size()==407,"full inventory serializes all 100 entries");
        gameplay::World crops; gameplay::Inventory seeds;
        crops.item_actions[3]=19; crops.item_grow_seconds.assign(34,2);
        crops.item_collision.assign(34,0); crops.item_collision[2]=1;
        check(seeds.add(3,3),"seed fixture inventory");
        check(crops.edit(49,23,3,seeds,7,1000).packets.empty() && seeds.quantity(3)==3,"seed needs support atomically");
        const auto planting=crops.edit(49,24,3,seeds,7,1000);
        const auto fruit=crops.trees.at(2449).fruit;
        check(fruit>=1 && fruit<=4 && planting.packets.size()==1 && planting.packets[0][7]==fruit && seeds.quantity(3)==2 && crops.foreground[2449]==3,"plant response has fruit byte and inventory debit");
        check(crops.edit(49,24,3,seeds,7,1000).packets.empty() && seeds.quantity(3)==2,"occupied seed cannot consume stack");
        check(crops.edit(49,24,18,seeds,7,2999).packets.empty() && crops.trees.size()==1,"immature harvest leaves tree intact");
        check(crops.tick(2999).packets.empty(),"not mature before exact boundary");
        const auto maturity=crops.tick(3000);
        check(maturity.packets.size()==1 && maturity.packets[0][4]==12 && wire::at32(maturity.packets[0].data()+12)==2 && maturity.packets[0][24]==fruit,"maturity update uses recovered fields");
        check(crops.tick(3001).packets.empty(),"maturity broadcasts once");
        auto crop_map=crops.serialize(3000); wire::Reader crop_reader(crop_map); crop_reader.skip(tiles_start+2449*8);
        check(crop_reader.u16()==3 && crop_reader.u16()==0 && crop_reader.u16()==0 && crop_reader.u16()==0x11 && crop_reader.u8()==4 && crop_reader.u32()==2 && crop_reader.u8()==fruit,"rejoin serializes elapsed age and tree flags");
        const bool seed_back=crops.trees.at(2449).drops_seed;
        const auto harvest=crops.edit(49,24,18,seeds,7,3000);
        check(harvest.packets.size()>=2 && harvest.xp==1 && harvest.packets[0][4]==12 && wire::at32(harvest.packets[0].data()+12)==UINT32_MAX && crops.trees.empty() && !crops.foreground[2449],"harvest removes once via subtype12");
        const auto harvested=crops.drops.size();
        check(crops.drops.at(1).item==2 && crops.drops.at(1).amount==fruit,"harvest drops one fruit per unit");
        check(crops.edit(49,24,18,seeds,7,4000).packets.empty() && crops.drops.size()==harvested,"repeat harvest cannot duplicate drops");
        unsigned gems=0;
        for(auto uid:std::vector<uint32_t>{1,2,3,4,5,6}) if(crops.drops.count(uid)) gems+=crops.collect(uid,seeds,7).gems;
        check(seeds.quantity(2)==fruit && seeds.quantity(3)==2u+(seed_back?1u:0u) && gems<=1,"collect fruit, seed roll and gems");
        for(auto spray:{228,1062,1778,10672}) {
            gameplay::World garden; gameplay::Inventory bag;
            garden.item_actions.resize(10673,255); garden.item_actions[3]=19; garden.item_actions[spray]=8;
            garden.foreground[2449]=3; garden.trees[2449]={1000,3600,4,false};
            check(garden.edit(49,24,spray,bag,7,1001).packets.empty(),"fertilizer requires inventory");
            check(bag.add(uint16_t(spray),2),"fertilizer inventory");
            check(garden.edit(48,24,spray,bag,7,1001).packets.empty() && bag.quantity(spray)==2,"fertilizer rejects empty tile");
            check(garden.edit(49,25,spray,bag,7,1001).packets.empty() && bag.quantity(spray)==2,"fertilizer rejects blocks");
            garden.set_lock(2448,242,99);
            check(garden.edit(49,24,spray,bag,7,1001).packets.empty() && bag.quantity(spray)==2,"fertilizer respects locks");
            garden.fixture_tiles.erase(2448); garden.foreground[2448]=0;
            const auto fertilized=garden.edit(49,24,spray,bag,7,1001);
            check(fertilized.inventory_changed && bag.quantity(spray)==1 && garden.foreground[2449]==3,"fertilizer consumes one without replacing tree");
            check(fertilized.packets.size()==1 && fertilized.packets[0][4]==12
                && wire::at32(fertilized.packets[0].data()+12)==3600 && fertilized.packets[0][24]==4,"fertilizer broadcasts mature age and unchanged fruit");
            check(fertilized.personal_packets.size()==1 && fertilized.personal_packets[0][4]==13
                && fertilized.personal_packets[0][6]==1 && wire::at32(fertilized.personal_packets[0].data()+24)==uint32_t(spray),"fertilizer debit is actor only");
            check(garden.tick(1001).packets.empty(),"fertilizer suppresses duplicate maturity broadcast");
            check(garden.edit(49,24,spray,bag,7,1002).packets.empty() && bag.quantity(spray)==1,"fertilizer rejects already mature tree");
            auto rejoined=garden.serialize(2001); wire::Reader map(rejoined); map.skip(tiles_start+2449*8+9);
            check(map.u32()==3601 && map.u8()==4,"fertilized age survives rejoin even near clock origin");
            check(garden.edit(49,24,18,bag,7,1002).packets.size()>=2 && garden.trees.empty(),"fertilized tree harvests immediately");
        }
        for(bool reversed:{false,true}) {
            gameplay::World splices; gameplay::Inventory bag;
            splices.item_actions.resize(382,255); splices.item_grow_seconds.assign(382,68);
            splices.item_collision.assign(382,0); splices.item_collision[2]=1;
            for(auto id:{5,15,381}) splices.item_actions[id]=19;
            const uint16_t first=reversed?15:5, second=reversed?5:15;
            check(bag.add(first,1) && bag.add(second,2),"splice seeds inventory");
            check(splices.edit(49,24,first,bag,7,1000).inventory_changed,"plant splice parent");
            splices.damage[2449]={6,99999};
            const auto result=splices.edit(49,24,second,bag,7,2000);
            check(result.inventory_changed && bag.quantity(second)==1 && !bag.quantity(first),"splice consumes only second seed");
            check(result.personal_packets.size()==1 && result.personal_packets[0][4]==13 && result.personal_packets[0][6]==1
                && wire::at32(result.personal_packets[0].data()+24)==second,"splice inventory delta only to actor");
            check(result.packets.size()==1 && result.packets[0][4]==5 && splices.foreground[2449]==381
                && splices.trees.at(2449).planted==2000 && splices.trees.at(2449).duration==68
                && splices.trees.at(2449).fruit>=1 && splices.trees.at(2449).fruit<=4 && splices.trees.at(2449).spliced
                && !splices.damage.count(2449),"splice replaces tree and resets growth/damage");
            const auto spliced_fruit=splices.trees.at(2449).fruit;
            wire::Reader tile(result.packets[0].data()+60,result.packets[0].size()-60);
            check(tile.u16()==381 && tile.u16()==0 && tile.u16()==0 && tile.u16()==0x11
                && tile.u8()==4 && tile.u32()==0 && tile.u8()==spliced_fruit,"splice tile serialization");
            check(splices.edit(49,24,second,bag,7,2001).packets.empty() && bag.quantity(second)==1,"repeated splice cannot duplicate result");
            auto joined=splices.serialize(5000); wire::Reader map(joined); map.skip(tiles_start+2449*8);
            check(map.u16()==381 && map.u16()==0 && map.u16()==0 && map.u16()==0x11
                && map.u8()==4 && map.u32()==3 && map.u8()==spliced_fruit,"spliced age preserved on rejoin");
            check(splices.tick(69999).packets.empty() && splices.tick(70000).packets.size()==1,"spliced tree uses result grow duration");
        }
        {
            gameplay::World splices; gameplay::Inventory bag;
            splices.item_actions.resize(382,255); splices.item_grow_seconds.assign(382,68);
            for(auto id:{5,15,381}) splices.item_actions[id]=19;
            splices.foreground[2449]=5; splices.trees[2449]={1000,68,3,false};
            check(splices.edit(49,24,15,bag,7,2000).packets.empty() && splices.foreground[2449]==5,"missing seed splice rejected");
            check(bag.add(15,2),"rejection seed inventory");
            splices.set_lock(2448,242,99);
            check(splices.edit(49,24,15,bag,7,2000).packets.empty() && bag.quantity(15)==2,"locked splice rejected");
            splices.fixture_tiles.erase(2448); splices.foreground[2448]=0;
            check(splices.edit(49,24,15,bag,7,69000).packets.empty() && bag.quantity(15)==2,"mature splice rejected");
            splices.item_actions[381]=255;
            check(splices.edit(49,24,15,bag,7,2000).packets.empty() && bag.quantity(15)==2,"missing result metadata rejected");
            splices.item_actions[381]=19; splices.trees.clear();
            check(splices.edit(49,24,15,bag,7,2000).packets.empty() && bag.quantity(15)==2,"seed-looking non-tree rejected");
        }
        {
            gameplay::World wiki;
            std::vector<std::string> names(32768);
            wiki.item_actions.assign(32768,255); wiki.item_grow_seconds.assign(32768,68);
            for(const auto& recipe:wiki_splicing::recipes) {
                for(const auto& item:{std::make_pair(recipe.first,recipe.first_name),
                    std::make_pair(recipe.second,recipe.second_name),std::make_pair(recipe.result,recipe.result_name)}) {
                    names[item.first]=item.second; wiki.item_actions[item.first]=19;
                }
            }
            wiki.load_wiki_splice_recipes(names);
            check(wiki.splice_recipes.size()==sizeof(wiki_splicing::recipes)/sizeof(wiki_splicing::recipes[0]),"all wiki recipes loaded");
            for(const auto& recipe:wiki_splicing::recipes) for(bool reverse:{false,true}) {
                const auto first=reverse?recipe.second:recipe.first, second=reverse?recipe.first:recipe.second;
                gameplay::Inventory bag; check(bag.add(second,1),"wiki seed available");
                wiki.foreground[2449]=first; wiki.trees[2449]={1000,68,3,false};
                const auto result=wiki.edit(49,24,second,bag,7,2000);
                check(result.inventory_changed && !bag.quantity(second) && wiki.foreground[2449]==recipe.result
                    && result.personal_packets.size()==1 && result.packets.size()==1 && result.packets[0][4]==5,"wiki recipe in both orders");
            }
            const auto count=wiki.splice_recipes.size();
            names[wiki_splicing::recipes[0].first]="wrong catalog item";
            wiki.load_wiki_splice_recipes(names);
            check(wiki.splice_recipes.size()<count && !wiki.splice_recipes.empty(),"mismatched recipes filtered individually");
        }

        log("SELF-TEST PASS: v27 catalog, wire packets, world, inventory, edits, drops, farming and splicing."); return 0;
    } catch(const std::exception& e) { log(std::string("SELF-TEST FAIL: ")+e.what()); return 1; }
}
