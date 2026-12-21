// SPDX-License-Identifier: MIT
// Self-test for tile_families.hpp and the World::edit family rules: drives the real
// handlers in a synthetic world and checks each recovered rule (world-tiles.md
// section 9, dialogs.md) plus the autosave pacing.
#pragma once
static int families_test() {
    using namespace dialogs_check;
    try {
        test_outbox=&out;
        static wire::Items items;
        items.names.assign(12000,"Thing");
        for(const auto& [id,name]:families::catalog_names) items.names[id]=name;
        items.names[242]="World Lock"; items.names[100]="Apple"; items.names[14]="Cave Background";
        dialogs::catalog=&items;
        Room fixture;
        auto& game=fixture.game;
        game.item_actions.assign(12000,0);
        game.item_flags.assign(12000,0);
        game.item_collision.assign(12000,0);
        game.item_durability.assign(12000,4);
        game.item_reset_seconds.assign(12000,8);
        game.item_names=items.names;
        for(auto [id,action]:std::initializer_list<std::pair<unsigned,uint8_t>>{{242,3},{932,41},{934,41},{3694,81},{5000,81},
            {3832,89},{3798,84},{1436,50},{3200,67},{3938,91},{6286,97},{4516,97},{410,27},{3918,90},{10,17},{226,32},{1276,32},
            {718,35},{836,35},{1584,35},{756,17},{1482,17},{100,17},{14,18},{3936,20},{4134,20}})
            game.item_actions[id]=action;
        game.item_flags[4516]=gameplay::World::untradeable;
        game.item_effect_ms.assign(12000,0); game.item_effect_ms[932]=4; game.item_effect_ms[934]=2; game.item_effect_ms[3694]=28;
        game.item_effect_ms[5000]=34; game.item_effect_ms[3832]=29; game.item_durability[932]=50; game.item_durability[226]=50; game.item_durability[756]=50; game.item_durability[1482]=50;
        game.item_durability[718]=1;
        worlds.rooms.erase("FAMTEST");
        worlds.rooms.emplace("FAMTEST",std::move(fixture));
        worlds.select("FAMTEST");
        ENetPeer pa{}, pb{};
        for(auto* p:{&pa,&pb}) p->state=ENET_PEER_STATE_CONNECTED;
        Session a, b;
        a.id=21; a.name="Alice"; b.id=22; b.name="Bob";
        for(auto* s:{&a,&b}) { s->phase=Phase::world; s->world_name="FAMTEST"; }
        room().players={{&pa,&a},{&pb,&b}};
        auto& world=room().game;
        const int32_t alice=int32_t(a.user_id()), bob=int32_t(b.user_id());
        gameplay::Inventory bag;
        auto text=[&](ENetPeer* p,Session& s,Fields f) { out.clear(); return dialogs::handle_text(p,s,items,f); };
        auto tool=[&](ENetPeer* p,Session& s,unsigned id,unsigned x,unsigned y) { out.clear(); return families::tile(p,s,id,x,y); };
        auto at=[](unsigned x,unsigned y) { return y*100+x; };
        auto punch=[&](unsigned x,unsigned y,int32_t user) { return world.edit(int(x),int(y),18,bag,21,gameplay::World::clock_ms(),user); };

        // Weather ids come from the catalog; the Epoch Machine (5958) cycles and is left alone.
        world.item_actions[5958]=41; world.item_effect_ms[5958]=400; world.item_actions[6280]=81; world.item_effect_ms[6280]=41;
        check(world.machine_weather(6280)==41 && world.machine_weather(5958)==0 && world.machine_weather(932)==4 && world.machine_weather(3798)==0,"catalog weather ids");

        // Placement refusals (HandleTileChangeRequest asm 5b5476, 5b12dd, 5b12f8).
        world.foreground[at(1,1)]=226;
        check(world.placement_problem(at(2,1),226,alice)=="This world already has a `$Signal Jammer`` somewhere on it, installing two would be dangerous!",
              "duplicate signal jammer");
        world.foreground[at(1,1)]=3694;
        check(world.placement_problem(at(2,1),3694,alice)=="``You can only have one Weather Machine - Heatwave in a world.","one special weather machine");
        world.foreground[at(1,1)]=0;
        world.set_lock(at(0,0),242,alice);
        check(world.placement_problem(at(2,1),3798,bob)=="Only the world owner can place a VIP Entrance, since only the world owner can destroy one."
              && world.placement_problem(at(2,1),3798,alice).empty(),"VIP placement owner");

        // Initial extras for the 5.63 layouts parsed by client/src/modern_extra.rs.
        bag.add(3798,1); bag.add(1436,1); bag.add(3694,1); bag.add(3832,1); bag.add(6286,1); bag.add(3200,1); bag.add(410,1); bag.add(3938,1);
        auto place=[&](unsigned x,unsigned y,unsigned id) { return world.edit(int(x),int(y),id,bag,21,gameplay::World::clock_ms(),alice); };
        place(5,5,3798);
        check(families::vip(at(5,5)) && families::vip(at(5,5))->owner==alice && families::vip(at(5,5))->list.empty(),"VIP extra owner = world owner");
        place(6,5,1436);
        check(world.fixture_tiles[at(6,5)].extra.size()==8 && world.fixture_tiles[at(6,5)].extra[0]==7,"camera extra 7");
        place(7,5,3694);
        check(world.fixture_tiles[at(7,5)].extra==wire::Bytes({40,0,0xff,0x80,0x40}),"heatwave default colour");
        place(8,5,3832);
        check(world.fixture_tiles[at(8,5)].extra.size()==10 && world.fixture_tiles[at(8,5)].extra[0]==49,"multi-setting weather extra");
        place(9,5,6286);
        check(world.fixture_tiles[at(9,5)].extra==wire::Bytes({54,0,0}),"storage extra 54");
        place(10,5,410);
        check(world.foreground[at(10,5)]==410,"checkpoints can be placed");
        place(11,5,3200);
        check(world.timed.count(at(11,5)) && world.fixture_tiles[at(11,5)].extra.size()==7,"Giving Tree timed extra");

        // Weather machines (asm 5b2111, 5b26dc).
        world.foreground[at(20,5)]=932;
        auto r=punch(20,5,alice);
        check(world.current_weather==4 && r.weather_changed,"undamaged machine sets the weather");
        r=punch(20,5,alice);
        check(world.current_weather==4 && !r.weather_changed,"damaged machine does not toggle");
        world.damage.clear();
        punch(20,5,alice);
        check(world.current_weather==0,"second fresh punch clears the weather");
        world.damage.clear();
        punch(20,5,alice);
        check(world.current_weather==4,"weather back on");
        world.item_durability[932]=1; world.damage.clear();
        r=punch(20,5,alice);
        check(world.current_weather==0 && r.weather_changed && !world.foreground[at(20,5)],"breaking the active machine clears the weather");

        // Signal jammer messages (asm 5b2173).
        world.foreground[at(21,5)]=226;
        r=punch(21,5,alice);
        check(!r.messages.empty() && r.messages[0]=="Signal jammer enabled. This world is now `4hidden`` from the universe.","jammer on");
        families::refresh_jammed();
        check(travel::jammed.count("FAMTEST") && session_rules::jammer_active(226) && session_rules::world_tags()==" `0[```4JAMMED```0]`` ","jammed world");
        world.damage.clear();
        r=punch(21,5,alice);
        check(!r.messages.empty() && r.messages[0]=="Signal jammer disabled.  This world is `2visible`` to the universe.","jammer off");
        families::refresh_jammed();
        check(!travel::jammed.count("FAMTEST"),"jammer off visible");

        // Slots and clocks (ApplyEffectAfterPunchingTile @005a3980, ActivateSpecialTile @005a3fa0).
        world.foreground[at(22,5)]=756;
        r=punch(22,5,alice);
        check(r.broadcasts.size()==1 && (r.broadcasts[0]=="{name} `2wins at slots!``" || r.broadcasts[0]=="{name} `4loses at slots.``")
              && r.sounds.size()==1,"slot machine");
        world.foreground[at(23,5)]=1482;
        r=punch(23,5,alice);
        check(r.bubbles.size()==1 && r.bubbles[0].rfind("It's ",0)==0 && r.bubbles[0].find(" on ")!=std::string::npos,"clock bubble");
        r=punch(23,5,alice);
        check(r.bubbles.empty(),"clock speaks on the first hit only");

        // Pinatas (Smash_Pinata @005ee590, MysteryPinata_Convert @005ee760).
        world.foreground[at(24,5)]=718;
        const auto before=world.drops.size();
        punch(24,5,alice);
        check(world.drops.size()>before,"Ultra Pinata spills prizes");
        check(gameplay::World::mystery_convert(716)==1572 && gameplay::World::mystery_convert(3274)==4660 && !gameplay::World::mystery_convert(2),
              "mystery pinata table");

        // Fossils (asm 5b460b, SpawnObjectFromDestroyedTile @59d7e0).
        world.foreground[at(25,5)]=3918;
        a.clothing[5]=families::rock_hammer;
        a.x=float(25*32); a.y=float(5*32);
        bool found=false;
        for(int n=0;n<400 && !found;++n) { tool(&pa,a,18,25,5); found=sent(&pa,"`2I unearthed a Fossil!``"); }
        check(found && (world.fixture_tiles[at(25,5)].flags&0x40),"rock hammer exposes a fossil");
        a.clothing[5]=0;
        tool(&pa,a,18,25,5);
        check(world.foreground[at(25,5)]==10 && sent(&pa,"`4I smashed a Fossil!``"),"careless punch smashes the fossil");
        world.foreground[at(25,5)]=3918; world.fixture_tiles[at(25,5)].flags|=0x40; world.item_durability[3918]=1;
        a.clothing[5]=families::rock_chisel;
        check(!tool(&pa,a,18,25,5),"chisel punches go through");
        punch(25,5,alice);
        uint32_t fossil_uid=0;
        for(const auto& [uid,d]:world.drops) if(d.item==3936) fossil_uid=uid;
        check(fossil_uid && world.fresh_fossils.count(fossil_uid),"exposed rock drops one fresh fossil");
        a.clothing[5]=0;
        a.inventory.add(families::fossil_brush,1);
        tool(&pa,a,families::fossil_brush,25,5);
        check(world.drops.at(fossil_uid).item==4134 && sent(&pa,"You polished the `2Fossil``, using up 1 `2Fossil Brush``."),"fossil brush");
        a.inventory.add(families::fossil,1);
        place(26,5,3938);
        check(world.fixture_tiles[at(26,5)].extra.size()==5 && world.fixture_tiles[at(26,5)].extra[0]==50,"prep station extra 50");
        tool(&pa,a,families::fossil,26,5);
        check((world.fixture_tiles[at(26,5)].flags&0x40) && !a.inventory.quantity(families::fossil),"fossil loaded into the prep station");
        a.inventory.add(families::fossil,1);
        tool(&pa,a,families::fossil,26,5);
        check(sent(&pa,"That station is in use!"),"station in use");
        tool(&pa,a,18,26,5);
        check(sent(&pa,"There's a fossil being prepared in there."),"cannot break while preparing");
        world.set_timed(at(26,5),0,gameplay::World::clock_ms());
        tool(&pa,a,18,26,5);
        check(sent(&pa,"The fossil turned out to be ") && !(world.fixture_tiles[at(26,5)].flags&0x40),"prepared fossil prize");

        // Fire (GameClient::PutOutFire @00565310).
        world.foreground[at(27,5)]=100; world.set_fire(at(27,5),true);
        a.x=float(27*32);
        check(tool(&pa,a,18,27,5) && (world.fixture_tiles[at(27,5)].flags&gameplay::World::fire),"burning tiles refuse punches");
        a.clothing[5]=families::fire_hose;
        tool(&pa,a,18,27,5);
        check(!world.fixture_tiles.count(at(27,5)) && families::fires_put_out[a.user_id()]==1,"fire hose puts out fire");
        a.clothing[5]=0;

        // Giving Tree (GivingTreePunched @005f0a10).
        check(families::giving_tree_prize(100)==3216 && families::giving_tree_prize(95)==3252 && families::giving_tree_prize(5)==3228
              && families::giving_tree_prize(0)==1360 && families::giving_tree_prize(25)==3218,"giving tree prizes");
        a.x=float(11*32);
        a.inventory.add(families::decorations,2);
        tool(&pa,a,families::decorations,11,5);
        check(world.fixture_tiles[at(11,5)].extra[6]==1 && a.inventory.quantity(families::decorations)==1,"decorate tree");
        world.set_timed(at(11,5),families::giving_tree_seconds,gameplay::World::clock_ms());
        tool(&pa,a,families::decorations,11,5);
        check(sent(&pa,"`4There's a gift! Why are you wasting your time decorating!?``"),"gift waiting");
        tool(&pa,a,18,11,5);
        check(sent(&pa,"under the tree!") && a.inventory.quantity(3228) && world.fixture_tiles[at(11,5)].extra[6]==0,"tree gift");
        tool(&pa,b,families::decorations,11,5);

        // Security camera (RecordVisitOnCamera @0065f5e0, OnRequestDialogCamera @0065a720).
        families_on_enter(&pb,b);
        check(families::camera(at(6,5)).log.size()==1 && families::camera(at(6,5)).log[0].second.rfind("entered at ",0)==0,"camera logs entries");
        families_on_leave(&pb,b);
        check(families::camera(at(6,5)).log.size()==1,"exits are off by default");
        a.x=float(6*32);
        tool(&pa,a,32,6,5);
        check(sent(&pa,"`wBob`w entered at ") && sent(&pa,"add_checkbox|checkbox_showenter|Show People Entering|1")
              && sent(&pa,"end_dialog|camera_edit||OK|"),"camera dialog");
        b.x=a.x; b.y=a.y;
        tool(&pb,b,32,6,5);
        check(sent(&pb,"Camera logs can only be read by their owner!"),"camera private");
        text(&pa,a,tile("camera_edit",6,5,{{"checkbox_showexit","1"},{"buttonClicked","clear"}}));
        check(families::camera(at(6,5)).log.empty() && (families::camera(at(6,5)).settings&1) && sent(&pa,"`2Camera log cleared.``"),"camera clear");
        families_on_enter(&pb,b); families_on_enter(&pb,b);
        check(families::camera(at(6,5)).log.size()==1 && families::camera(at(6,5)).log[0].second.rfind("[x2] entered at ",0)==0,"camera collapses repeats");

        // VIP Entrance (OnRequestVIPDialog @006a49e0, HandleVIPEdit @006a24f0).
        a.x=b.x=float(5*32);
        tool(&pb,b,32,5,5);
        check(sent(&pb,"You're not on the VIP list!"),"VIP visitor view");
        tool(&pa,a,32,5,5);
        check(sent(&pa,"Nobody!") && sent(&pa,"add_player_picker|playerNetID|`wAdd``|") && sent(&pa,"end_dialog|vip_edit|Cancel|OK|"),"VIP owner view");
        text(&pa,a,tile("vip_edit",5,5,{{"playerNetID","22"},{"checkbox_public","0"}}));
        check(families::vip(at(5,5))->list==std::vector<int32_t>{bob} && sent(&pa,"Put `wBob`` on the VIP List.") && sent(&pb,"audio/secret.wav"),"VIP add");
        text(&pa,a,tile("vip_edit",5,5,{{"playerNetID","22"}}));
        check(sent(&pa,"`wBob`` is already on the VIP list."),"VIP duplicate");
        text(&pa,a,tile("vip_edit",5,5,{{"playerNetID","21"}}));
        check(sent(&pa,"I'm already a VIP!"),"VIP self");
        text(&pa,a,tile("vip_edit",5,5,{{"checkbox_public","1"}}));
        check((world.fixture_tiles[at(5,5)].flags&0x80) && sent(&pb,"Alice has set a `$VIP Entrance`` to `$PUBLIC"),"VIP public");
        text(&pa,a,tile("vip_edit",5,5,{{"checkbox_"+std::to_string(bob),"0"},{"checkbox_public","1"}}));
        check(families::vip(at(5,5))->list.empty() && sent(&pb,"`wAlice`` has `4removed`` you from a VIP List in `wFAMTEST``."),"VIP remove");
        tool(&pb,b,18,5,5);
        check(sent(&pb,"Only the owner can smash a VIP Entrance!"),"VIP smash refused");

        // Weather machine dialog (OnWrenchSpecialWeather @00698030, HandleSpecialWeatherDialog @006957c0).
        a.x=float(7*32);
        tool(&pa,a,32,7,5);
        check(sent(&pa,"add_text_input|red|Red|255|3|") && sent(&pa,"add_text_input|green|Green|128|3|") && sent(&pa,"end_dialog|weatherspcl|Cancel|Okay|"),
              "heatwave dialog");
        text(&pa,a,tile("weatherspcl",7,5,{{"red","10"},{"green","20"},{"blue","30"}}));
        check(sent(&pa,"You can't make a heatwave that dark (one of the colors must be 40+)!"),"heatwave too dark");
        text(&pa,a,tile("weatherspcl",7,5,{{"red","200"},{"green","20"},{"blue","30"}}));
        check(world.fixture_tiles[at(7,5)].extra==wire::Bytes({40,0,200,20,30}),"heatwave colour stored");
        a.x=float(8*32); a.inventory.add(100,1);
        text(&pa,a,tile("weatherspcl",8,5,{{"choose","100"},{"gravity","900"},{"spin","1"},{"invert","0"}}));
        check(wire::at32(world.fixture_tiles[at(8,5)].extra.data()+1)==100 && int32_t(wire::at32(world.fixture_tiles[at(8,5)].extra.data()+5))==500
              && world.fixture_tiles[at(8,5)].extra[9]==1,"stuff weather settings");

        // Storage boxes (HandleStorageDialog @006c50b0, IsValidForStorage @006b9810).
        a.x=float(9*32); a.inventory.add(100,10);
        tool(&pa,a,32,9,5);
        check(sent(&pa,"`w0/20`` items stored.") && sent(&pa,"end_dialog|storage|Exit||"),"storage dialog");
        text(&pa,a,tile("storage",9,5,{{"itemid","100"}}));
        check(sent(&pa,"How many to store?"),"storage amount prompt");
        text(&pa,a,tile("storage",9,5,{{"buttonClicked","do_add"},{"itemid","100"},{"itemcount","4"}}));
        check(families::box(at(9,5)).stacks.size()==1 && families::box(at(9,5)).stacks[0].second==4,"storage deposit");
        text(&pa,a,tile("storage",9,5,{{"buttonClicked","do_add"},{"itemid","18"},{"itemcount","1"}}));
        check(sent(&pa,"You don't have that!") || sent(&pa,"No sir."),"storage refuses the fist");
        tool(&pa,a,18,9,5);
        check(sent(&pa,"Empty the box before breaking it!"),"full box cannot break");
        text(&pa,a,tile("storage",9,5,{{"buttonClicked","do_take"},{"itemid","100"},{"itemcount","4"}}));
        check(families::box(at(9,5)).stacks.empty(),"storage withdraw");

        // Races (StartRace @00519350, EndRace @0052d310).
        world.foreground[at(30,5)]=428; world.foreground[at(31,5)]=430;
        a.x=float(30*32);
        out.clear();
        check(families::activate(&pa,a,30,5) && families::races.count(a.id) && sent(&pa,"OnRaceStart"),"race start");
        a.x=float(31*32);
        out.clear(); families::activate(&pa,a,31,5);
        check(sent(&pb,"`2Alice `0finished in`` 0:00.") && sent(&pa,"OnRaceEnd") && !families::races.count(a.id),"race end");
        check(families::race_time(83456)=="1:23.45","race time format");

        // Checkpoint destroyed (GameWorld::CheckpointDestroyed @00589c00).
        b.checkpoint=at(10,5);
        world.item_durability[410]=1;
        r=punch(10,5,alice);
        out.clear(); families::after_edit(&pa,a,r);
        check(b.checkpoint==world.main_door() && sent(&pb,"SetRespawnPos"),"destroyed checkpoint resets holders");

        // Change of Address messages (the Birth Certificate is tested with consumable_effects).
        a.x=float(9*32); a.y=float(5*32);
        a.inventory.add(families::change_of_address,1);
        tool(&pb,b,families::change_of_address,9,5);
        check(!b.inventory.quantity(families::change_of_address),"tool needs the item");
        tool(&pa,a,families::change_of_address,9,5);
        check(sent(&pa,"end_dialog|world_swap|Cancel|Swap 'Em!|"),"world swap dialog");
        text(&pa,a,dialog("world_swap",{{"name_box","FAMTEST"}}));
        check(sent(&pa,"World swap failed - FAMTEST does not exist!") || sent(&pa,"that's the world you're in!"),"world swap refuses its own world");

        // Heart monitors limit.
        world.item_actions[1240]=46;
        for(unsigned i=0;i<32;++i) world.foreground[at(i,40)]=1240;
        a.x=float(50*32); a.y=float(40*32); world.foreground[at(50,40)]=0; a.respawn_at=0;
        check(a.inventory.add(1240,1),"heart monitor in the backpack");
        check(tool(&pa,a,1240,50,40),"heart monitor handled");
        check(sent(&pa,"Due to wiring concerns, you can only place 32 Heart Monitors in a world."),"heart monitor limit");

        // Autosave pacing (GameServer::UpdateAutoSave).
        {
            autosave::Pacer p;
            std::map<ENetPeer*,Session> none;
            check(autosave::queue_all(p,worlds,none) && p.worlds.size()==worlds.rooms.size()-(worlds.rooms.count("TEST")?1:0),"autosave queues worlds");
            check(!autosave::queue_all(p,worlds,none),"autosave waits for the queue to drain");
            std::mt19937 rng{1};
            for(int i=0;i<20;++i) { const auto d=autosave::first_delay(rng); check(d>=300000 && d<=900000,"first autosave window"); }
        }

        test_outbox=nullptr;
        room().players.clear();
        travel::jammed.erase("FAMTEST");
        families::cameras.erase("FAMTEST"); families::storage.erase("FAMTEST");
        worlds.select("");
        worlds.rooms.erase("FAMTEST");
        log("SELF-TEST PASS: tile families (weather, jammers, slots, clocks, pinatas, fossils, fire, Giving Tree, camera, VIP, storage, races, checkpoints, name/world swap, heart monitors, autosave).");
        return 0;
    } catch(const std::exception& e) {
        test_outbox=nullptr;
        log(std::string("SELF-TEST FAIL: ")+e.what());
        return 1;
    }
}
