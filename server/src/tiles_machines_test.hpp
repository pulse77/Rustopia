// SPDX-License-Identifier: MIT
// Self-test for the machine, cage, hoard and crystal rules that are easy to get wrong.
#pragma once
static int tiles_machines_test() {
    using namespace dialogs_check;
    try {
        test_outbox=&out;
        static wire::Items items;
        items.names.assign(17000,"Thing");
        for(const auto& [id,name]:machines::machine_names) items.names[id]=name;
        dialogs::catalog=&items;
        Room fixture;
        auto& setup=fixture.game;
        setup.item_actions.assign(17000,17); setup.item_flags.assign(17000,0); setup.item_collision.assign(17000,1);
        setup.item_durability.assign(17000,4); setup.item_reset_seconds.assign(17000,8); setup.item_names=items.names;
        setup.item_actions[3194]=66; setup.item_actions[4344]=93; setup.item_actions[3548]=77;
        for(uint16_t id=2242;id<=2250;id=uint16_t(id+2)) setup.item_actions[id]=56;
        worlds.rooms.erase("MACHTEST");
        worlds.rooms.emplace("MACHTEST",std::move(fixture));
        worlds.select("MACHTEST");
        ENetPeer pa{}; pa.state=ENET_PEER_STATE_CONNECTED;
        Session a; a.id=31; a.name="Alice"; a.phase=Phase::world; a.world_name="MACHTEST"; a.inventory.slots=100;
        room().players={{&pa,&a}};
        auto& world=room().game;
        const auto stand=[&](unsigned x,unsigned y) { a.x=float(x*32); a.y=float(y*32); };
        const auto on=[&](unsigned tool,unsigned x,unsigned y) { out.clear(); return tiles_machines::tile(&pa,a,tool,x,y); };
        const auto say_dialog=[&](const char* name,unsigned x,unsigned y,Fields f) {
            f["dialog_name"]=name; f["tilex"]=std::to_string(x); f["tiley"]=std::to_string(y);
            out.clear(); return tiles_machines::reply(&pa,a,f);
        };

        // DNACombo @00696580: order matters, any plant in a mixture wins.
        check(machines::dna_combo({4090,4090,4090})==4098 && machines::dna_combo({4092,4090,4090})==4100 && machines::dna_combo({4092,4092,4092})==4106,"plant DNA");
        check(machines::dna_combo({4082,4082,4082})==3952 && machines::dna_combo({4088,4088,4088})==4078,"dino DNA");
        check(machines::dna_combo({4120,4082,4122})==4112 && !machines::dna_combo({4122,4082,4120}) && machines::dna_combo({4082,4120,4090})==4110,"raptor and mixed DNA");
        check(!machines::dna_combo({4082,4082}),"two strands are not enough");
        // GetBaseItem @00773a20.
        check(machines::base_item(0x24d,0x800)==0x247 && machines::base_item(0x10d6,0x800)==0x4ea && machines::base_item(0x24d,0)==0x24d,"recolours");
        // Server-only item fields: matched by name, unlisted items fall back.
        {
            item_data::Table t; std::vector<std::string> names(3000);
            names[2]="Dirt"; names[16]="Not Grass"; names[2914]="other";
            t.configure(names);
            check(t.known.size()==1 && t.grow(2,false)==5 && t.grow(16,false)==4 && t.grow(16,true)==1 && t.drops.empty(),"item table by name");
            for(const auto& g:item_data::goodies) if(g.source==2 && g.item<names.size()) names[g.item]=g.item_name;
            t.configure(names);
            check(t.drops.count(2)==1 && t.drops.find(2)->second->item==2914,"extra drop of Dirt");
            check(item_data::choose_fruit(100,0,[](int) { return 0; },[] { return 0.f; })==100
                && item_data::choose_fruit(0x246,0x800,[](int) { return 0; },[] { return 99.f; })==0x24e
                && item_data::choose_fruit(0x4ea,0x800,[](int) { return 12; },[] { return 0.f; })==0x10de
                && item_data::choose_fruit(0x268,0x800,[](int) { return 95; },[] { return 0.f; })==0x26a,"random-grow fruit");
            gameplay::World w; w.item_names=names; w.item_table=t; gameplay::Result r; unsigned found=0;
            for(int i=0;i<20000;++i) { w.drops.clear(); w.goodies(r,10,10,2,false); found+=unsigned(w.drops.size()); r.packets.clear(); }
            check(found>2 && found<60,"extra drop rate of 0.1 percent");
        }
        check(machines::and_list({"a","b"})=="a, and b" && machines::and_list({"a"})=="a","crushing list");

        // Food Grinder: 2 grinds of 20.
        world.foreground[1010]=machines::grinder; stand(11,10);
        a.inventory.add(3836,45);
        check(on(3836,10,10) && sent(&pa,"(max 2)"),"grinder offers whole grinds");
        say_dialog("grinder",10,10,{{"itemID","3836"},{"count","2"}});
        check(a.inventory.quantity(3836)==5 && a.inventory.quantity(4572)==2,"grinder result");
        say_dialog("grinder",10,10,{{"itemID","3836"},{"count","1"}});
        check(sent(&pa,"I don't have enough.") && a.inventory.quantity(3836)==5,"grinder needs enough");

        // Autoclave: 20 of one tool for one of each other.
        world.foreground[1010]=machines::autoclave;
        a.inventory.add(1258,21);
        say_dialog("autoclave",10,10,{{"buttonClicked","verify"},{"itemID","1258"}});
        check(a.inventory.quantity(1258)==1 && a.inventory.quantity(1270)==1 && a.inventory.quantity(4318)==1,"autoclave swap");

        // Anvil and Forge: heat, tools and clothing are all needed and the heat is spent.
        const auto real_table=consumables::table;
        uint16_t part=0;
        for(const auto& r:playmods::consumables) consumables::table[r.item]=&r; // the test catalog has no names to match
        for(const auto& [id,row]:consumables::table) if(row->type==8 && row->result!=3244 && row->result!=4544 && row->result!=3614) { part=id; break; }
        check(part,"a forging recipe");
        const auto row=*consumables::table.at(part);
        world.foreground[1010]=machines::anvil; world.foreground[1011]=machines::forge; stand(10,9);
        world.fixture_tiles[1011]={1,0,*world.initial_extra(66,1011)};
        a.inventory.add(part,uint8_t(row.need)); a.inventory.add(machines::smithing_tools,1);
        a.inventory.add(machines::smithing_ring,1); a.inventory.add(machines::smithing_apron,1);
        a.clothing[5]=machines::smithing_ring; a.clothing[8]=machines::smithing_apron;
        check(on(part,10,10) && sent(&pa,"I need more heat") && a.inventory.quantity(part)==row.need,"cold forge");
        world.set_timed(1011,1500,gameplay::World::clock_ms());
        check(on(part,10,10) && a.inventory.quantity(row.result)==1 && !a.inventory.quantity(machines::smithing_tools)
            && world.timed_value(1011,gameplay::World::clock_ms())==0,"forging");
        a.clothing[5]=0; a.clothing[8]=0; consumables::table=real_table;

        // Battle Pet Cage: cage, splice of the same element, leash.
        world.foreground[1010]=pet_cage::cage;
        pet_cage::write(1010,{});
        const pet_battles::Def* first=nullptr; const pet_battles::Def* second=nullptr;
        for(int i=2;i<17000 && !second;i+=2) if(const auto* d=pet_battles::find(i)) { if(!first) first=d; else if(d->element==first->element) second=d; }
        check(first && second,"two pets of one element");
        a.inventory.add(uint16_t(first->item),1); a.inventory.add(uint16_t(second->item),1); a.inventory.add(242,10);
        say_dialog("battlecage",10,10,{{"buttonClicked","docage"},{"critter",std::to_string(first->item)}});
        check(pet_cage::read(1010)->pet[0]==uint32_t(first->item) && !a.inventory.quantity(uint16_t(first->item)),"caged");
        say_dialog("battlecage",10,10,{{"buttonClicked","doreplace"},{"replace1",std::to_string(second->item)}});
        check(pet_cage::read(1010)->pet[1]==uint32_t(second->item) && !a.inventory.quantity(242),"spliced for ten World Locks");
        say_dialog("battlecage",10,10,{{"buttonClicked","pickitup"}});
        check(sent(&pa,"A pet needs 3 powers"),"two powers are not enough");
        const auto turned=pet_cage::resequenced({"x",{1,2,3}});
        check(turned.pet==std::array<uint32_t,3>{2,3,1},"resequencing order");

        // Crystals and machine words survive the world file section.
        world.foreground[2020]=2242;
        crystals::clusters["MACHTEST"][2020]={"11345",{20,40,60,119},true};
        machines::keep(1010,{4082,4120});
        wire::Writer w; machines::write(w,"MACHTEST");
        wire::Reader in(w.data);
        machines::restore("MACHTEST",machines::read(in));
        const auto& c=crystals::clusters["MACHTEST"].at(2020);
        check(c.code=="11345" && c.target[3]==119 && c.challenge && machines::words(1010)->size()==2,"machine section round trip");

        // Deep Iron drops ore only; the hidden staff splice needs its whole surroundings.
        gameplay::Result r;
        check(hoards::drops(world,r,5,5,hoards::deep_iron) && !hoards::drops(world,r,5,5,2),"prize blocks");
        world.foreground[1130]=172;
        for(unsigned i=2;i<7;++i) world.background[1030+i*100]=1322;
        check(hoards::splice(world,r,1030,189,53)==hoards::staff_seed && hoards::splice(world,r,1030,53,189)==hoards::staff_seed,"hidden staff splice");
        world.background[1630]=0;
        check(!hoards::splice(world,r,1030,189,53),"one background short");

        test_outbox=nullptr;
        room().players.clear();
        machines::store.erase("MACHTEST"); crystals::clusters.erase("MACHTEST");
        worlds.select(""); worlds.rooms.erase("MACHTEST");
        balloonomatic::self_test();
        displays::shelf_self_test();
        log("SELF-TEST PASS: tiles and machines (DNA, crushing, grinding, autoclave, forge, pet cage, saved state, prize blocks, hidden splice).");
        return 0;
    } catch(const std::exception& e) {
        test_outbox=nullptr;
        log(std::string("SELF-TEST FAIL: ")+e.what());
        return 1;
    }
}
