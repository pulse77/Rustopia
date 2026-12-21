// SPDX-License-Identifier: MIT
// Self-test for cooking.hpp and steam.hpp: drives the real handlers in a synthetic
// world and checks the recovered rules (oven extra 55, dialogs, combos, scoring;
// steam packet, puff routing, engines, generators, limits, Nuclear Fuel).
#pragma once
static void steam_cooking_test() {
    std::vector<std::pair<ENetPeer*,std::vector<unsigned char>>> sent;
    auto saw=[&](ENetPeer* p,const std::string& text) {
        for(const auto& [peer,bytes]:sent) if(peer==p && std::string(bytes.begin(),bytes.end()).find(text)!=std::string::npos) return true;
        return false;
    };
    auto* previous_outbox=test_outbox;
    const auto* previous_catalog=dialogs::catalog;
    const auto previous_cook=cooking::cook_time;
    test_outbox=&sent;
    static wire::Items items;
    items.names.assign(12000,"Thing");
    for(const auto& [id,name]:cooking::catalog_names) items.names[id]=name;
    for(const auto& [id,name]:steam::catalog_names) items.names[id]=name;
    dialogs::catalog=&items;
    // Cook times of the 5.63 catalog (items.dat v27) for the items used below.
    cooking::cook_time.assign(12000,-1);
    for(auto [id,cook]:std::initializer_list<std::pair<unsigned,int32_t>>{{962,90},{712,30},{4560,0},{822,0},{4562,0},
        {956,180},{3468,100},{4564,-15},{4568,0},{4570,0},{4572,0},{676,250}})
        cooking::cook_time[id]=cook;
    Room fixture;
    auto& g=fixture.game;
    g.item_actions.assign(12000,0); g.item_flags.assign(12000,0); g.item_collision.assign(12000,0);
    g.item_durability.assign(12000,4); g.item_reset_seconds.assign(12000,8);
    for(auto [id,action]:std::initializer_list<std::pair<unsigned,uint8_t>>{{4618,98},{4620,98},{steam::stomper,17},
        {steam::revolver,17},{steam::launcher,17},{steam::pipe,17},{steam::lamp,17},{steam::valve,69},{steam::collector,69},
        {steam::scrambler,69},{steam::vent,70},{steam::door,31},{steam::engine,79},{steam::spikes,45},{steam::nuclear_fuel,8}})
        g.item_actions[id]=action;
    worlds.rooms.erase("STEAMTEST");
    worlds.rooms.emplace("STEAMTEST",std::move(fixture));
    worlds.select("STEAMTEST");
    ENetPeer pa{}; pa.state=ENET_PEER_STATE_CONNECTED;
    Session a; a.id=31; a.name="Alice"; a.phase=Phase::world; a.world_name="STEAMTEST"; a.inventory.slots=100;
    room().players={{&pa,&a}};
    auto& w=room().game;
    auto at=[](unsigned x,unsigned y) { return y*100+x; };
    auto stand=[&](unsigned x,unsigned y) { a.x=float(x*32+6); a.y=float(y*32+1); };
    try {
        // ---- oven extra 55 (5.63 layout) and the GetGrowth fold
        const auto initial=w.initial_extra(98,0);
        check(initial && cooking::parse(*initial) && cooking::serialize(*cooking::parse(*initial))==*initial,"oven extra round trip");
        {
            cooking::Oven o; o.heat=6; o.list={962,0};
            cooking::Meta m; m.since=1000;
            cooking::fold(o,m,11500);
            check(o.list[1]==60 && o.growth==0 && m.since==11000,"fold adds seconds * heat and keeps the remainder");
            o.heat=0; cooking::fold(o,m,14000);
            check(o.list[1]==60 && o.growth==3,"idle oven only counts seconds");
        }
        // ---- ActivateOven, OnRequestOven, HandleOvenDialog, CookingAddIngredient
        const unsigned ox=20, oy=10, oven=at(ox,oy);
        w.foreground[oven]=4618;
        w.fixture_tiles[oven].extra=*initial;
        stand(ox,oy);
        sent.clear();
        check(cooking::tile(&pa,a,32,ox,oy,100000) && saw(&pa,"To begin cooking, tap your first ingredient on the oven.")
              && saw(&pa,"end_dialog|oven|Exit||"),"wrench opens the oven dialog");
        a.inventory.add(cooking::salt,5); a.inventory.add(962,3); a.inventory.add(712,2); a.inventory.add(676,1);
        sent.clear();
        check(cooking::tile(&pa,a,cooking::salt,ox,oy,100000) && saw(&pa,"Put food in first!"),"spice cannot start a meal");
        sent.clear();
        check(cooking::tile(&pa,a,962,ox,oy,100000) && saw(&pa,"At what temperature do you want to cook your Tomato?")
              && saw(&pa,"embed_data|cookthis|962"),"first ingredient asks for heat");
        check(!cooking::tile(&pa,a,2,ox,oy,100000),"uncookable items are not handled");
        sent.clear();
        cooking::reply(&pa,a,{{"action","dialog_return"},{"dialog_name","oven"},{"tilex","20|"},{"tiley","10|"},
                              {"cookthis","962|"},{"buttonClicked","med"}},100000);
        auto o=cooking::parse(w.fixture_tiles[oven].extra);
        check(o && o->heat==6 && o->list==std::vector<int32_t>({962,0}) && a.inventory.quantity(962)==2
              && saw(&pa,"You toss a `2Tomato`` into the oven!"),"Medium heat lights the oven");
        check(cooking::meta_of("STEAMTEST",oven).owner==int32_t(a.user_id()),"cook owner recorded");
        // Habanero within 40% of Tomato's cook time combines into Salsa at half progress.
        sent.clear();
        check(cooking::tile(&pa,a,712,ox,oy,105000),"second ingredient goes straight in");
        o=cooking::parse(w.fixture_tiles[oven].extra);
        check(o && o->list==std::vector<int32_t>({4560,15}) && saw(&pa,"The `2Habanero Pepper`` combines with the `2Tomato`` to make `3Salsa``!"),
              "combo replaces the partner");
        for(int i=0;i<3;++i) cooking::tile(&pa,a,cooking::salt,ox,oy,106000);
        sent.clear();
        check(!cooking::tile(&pa,a,cooking::salt,ox,oy,106000) && saw(&pa,"Don't go nuts!"),"three spices at most");
        // Punch on a lit oven: no recipe matches Salsa + salt, so Bland Mush.
        sent.clear();
        check(!cooking::tile(&pa,a,18,ox,oy,107000),"punch continues to the damage path");
        o=cooking::parse(w.fixture_tiles[oven].extra);
        check(o && !o->heat && o->list.empty() && a.inventory.quantity(cooking::mush)==1
              && saw(&pa,"Ugh, all you've done is thrown together inedible `2Bland Mush``."),"mush result clears the oven");

        // ---- PunchedActiveOven scoring
        {
            cooking::Oven taco; taco.heat=3;
            taco.list={3468,100,956,180,4564,0,4560,0,cooking::salt,0,cooking::pepper,0};
            auto r=cooking::judge(taco,4618);
            check(r.item==4592 && r.score==100 && r.adjective=="tasty","perfect Homemade Fish Taco");
            taco.list[5]=30;                                // Lettuce cooked to 200%
            r=cooking::judge(taco,4618);
            check(r.item==cooking::mess && r.score==0 && r.recipe==4592,"over-cooked lettuce ruins it");
            taco.list[5]=0; taco.list[1]=145;               // Fish Chunk at 145%: score 55
            check(cooking::judge(taco,4618).item==cooking::mess && cooking::judge(taco,cooking::master_oven).item==4592,
                  "Master Chef's Oven passes at 50");
            taco.list[1]=100; taco.list.push_back(cooking::salt); taco.list.push_back(0);
            r=cooking::judge(taco,4618);
            check(r.item==4592 && r.score==90 && r.adjective=="salty","extra salt costs 10 and makes it salty");
            cooking::Oven apples; apples.list={676,250};
            check(cooking::judge(apples,4618).item==cooking::mush,"no recipe gives Bland Mush");
        }

        // ---- steam packet and rotation flags
        {
            const auto b=steam::packet(12,34,0x12);
            check(b.size()==60 && wire::at32(b.data())==4 && b[4]==0x20 && b[7]==0x12 && wire::at32(b.data()+8)==0xffffffffu
                  && wire::at32(b.data()+48)==12 && wire::at32(b.data()+52)==34 && wire::at32(b.data()+16)==0,"SendSteamPacket layout");
            for(unsigned d=0;d<4;++d) { uint16_t f=0x1000; steam::rotate(f,d); check(steam::rotation(f)==d && (f&0x40) && (f&0x1000),"rotation flags"); }
        }
        std::vector<std::tuple<unsigned,unsigned,uint8_t>> events;
        auto record=[&](unsigned x,unsigned y,uint8_t s) { events.emplace_back(x,y,s); };
        auto first=[](int) { return 0; };
        // ---- a stomper puff runs down a pipe into a Steam Door
        {
            auto& m=steam::managers["STEAMTEST"]; m=steam::Manager{};
            w.foreground[at(10,10)]=steam::stomper;
            for(unsigned y=11;y<=13;++y) w.foreground[at(10,y)]=steam::pipe;
            w.foreground[at(10,14)]=steam::door;
            steam::add_puff(m,10,10,1);
            for(int i=0;i<5;++i) steam::step(w,m,record,first);
            check(events.size()==1 && events[0]==std::make_tuple(10u,14u,uint8_t(4)) && (w.fixture_tiles[at(10,14)].flags&0x40)
                  && !m.puffs[0].life,"puff opens the door (subtype 4)");
            // A dead end kills the puff; a lamp only takes steam from below.
            events.clear();
            w.foreground[at(10,12)]=steam::lamp; w.foreground[at(10,14)]=steam::pipe;
            steam::add_puff(m,10,14,3);
            for(int i=0;i<5;++i) steam::step(w,m,record,first);
            check(events.size()==1 && std::get<2>(events[0])==0x17,"lamp lights (0x17)");
            for(unsigned y=10;y<=14;++y) { w.foreground[at(10,y)]=0; w.fixture_tiles.erase(at(10,y)); }
        }
        // ---- a valve holds the puff one step, reports, then passes it on and flips
        {
            auto& m=steam::managers["STEAMTEST"]; m=steam::Manager{};
            events.clear();
            // A valve turns vertical steam sideways, alternating sides.
            w.foreground[at(31,9)]=steam::pipe; w.foreground[at(31,10)]=steam::valve;
            w.foreground[at(30,10)]=steam::pipe; w.foreground[at(32,10)]=steam::pipe;
            steam::add_puff(m,31,9,1);
            steam::step(w,m,record,first);               // pipe -> valve
            steam::step(w,m,record,first);               // valve: wait, report 1
            check(events.size()==1 && std::get<2>(events[0])==1 && m.puffs[0].wait==30 && (w.fixture_tiles[at(31,10)].flags&0x40),
                  "valve reports and arms");
            steam::step(w,m,record,first);               // released: moves on, valve flips
            check(m.puffs[0].x==32 && !(w.fixture_tiles[at(31,10)].flags&0x40) && (w.fixture_tiles[at(31,10)].flags&0x20),
                  "valve releases the puff and flips");
            for(unsigned i:{at(31,9),at(30,10),at(31,10),at(32,10)}) { w.foreground[i]=0; w.fixture_tiles.erase(i); }
        }
        // ---- engines (UpdateSteamEngines): 500 degrees or more puffs every 3 s
        {
            auto& m=steam::managers["STEAMTEST"]; m=steam::Manager{};
            events.clear();
            a.inventory.add(steam::engine,1);
            w.foreground[at(40,10)]=steam::engine;
            w.fixture_tiles[at(40,10)].extra=*w.initial_extra(79,at(40,10));
            w.set_timed(at(40,10),600,200000);
            steam::engines(w,m,200000,record);
            check(events.size()==1 && std::get<2>(events[0])==0x12 && m.puffs[0].life==steam::puff_life && m.puffs[0].dir==0,
                  "hot engine puffs right");
            steam::engines(w,m,201000,record);
            check(events.size()==1,"engine waits 3 s");
            w.set_timed(at(40,10),100,203000);
            steam::engines(w,m,203000,record);
            check(events.size()==1,"cold engine stays quiet");
            // Nuclear Fuel heats by 100 up to the 1900 limit.
            stand(40,10);
            a.inventory.add(steam::nuclear_fuel,2);
            w.set_timed(at(40,10),1850,204000);
            sent.clear();
            check(steam::tile(&pa,a,steam::nuclear_fuel,40,10,204000) && w.timed_value(at(40,10),204000)==1950
                  && a.inventory.quantity(steam::nuclear_fuel)==1,"Nuclear Fuel adds 100 degrees");
            sent.clear();
            check(steam::tile(&pa,a,steam::nuclear_fuel,40,10,204000) && saw(&pa,"`4Yikes, that is plenty hot already!``")
                  && a.inventory.quantity(steam::nuclear_fuel)==1,"too hot");
            sent.clear();
            check(steam::tile(&pa,a,steam::nuclear_fuel,41,10,204000) && saw(&pa,"`4I can't use Nuclear Fuel there!``"),"wrong tile");
        }
        // ---- generators: tile activation, cooldown, revolver direction
        {
            auto& m=steam::managers["STEAMTEST"]; m=steam::Manager{};
            w.foreground[at(50,20)]=steam::revolver; w.foreground[at(50,19)]=steam::pipe;
            stand(50,20);
            sent.clear();
            check(steam::activate(&pa,a,50,20,300000) && m.puffs[0].life && m.puffs[0].dir==3,"revolver puffs up into a pipe");
            bool up=false;
            for(const auto& [peer,bytes]:sent) if(bytes.size()==60 && bytes[4]==0x20 && bytes[7]==0x10) up=true;
            check(up,"revolver sends 0x10");
            check(steam::activate(&pa,a,50,20,301000) && !m.puffs[1].life,"1500 ms cooldown");
            w.foreground[at(51,20)]=steam::launcher; w.fixture_tiles[at(51,20)].flags|=0x40;
            sent.clear();
            check(steam::activate(&pa,a,51,20,302000) && !(w.fixture_tiles[at(51,20)].flags&0x40),"loaded launcher fires");
        }
        // ---- Steam Code Regulations
        {
            for(unsigned i=0;i<20;++i) w.foreground[at(i,50)]=steam::stomper;
            a.inventory.add(steam::stomper,1);
            stand(5,40);
            sent.clear();
            w.foreground[at(5,40)]=0;
            check(steam::tile(&pa,a,steam::stomper,5,40,0) && saw(&pa,"Steam Code Regulations prohibit more than 20 steam generators in a world."),
                  "generator limit");
            w.foreground[at(0,50)]=0; w.foreground[at(50,20)]=0; w.foreground[at(40,10)]=0;  // 19 generators left
            check(!steam::tile(&pa,a,steam::stomper,5,40,0),"below the limit placement proceeds");
        }
    } catch(...) {
        test_outbox=previous_outbox; dialogs::catalog=previous_catalog; cooking::cook_time=previous_cook;
        room().players.clear(); worlds.select(""); worlds.rooms.erase("STEAMTEST");
        cooking::meta.erase("STEAMTEST"); steam::managers.erase("STEAMTEST"); cooking::last_action.erase(a.id);
        throw;
    }
    test_outbox=previous_outbox; dialogs::catalog=previous_catalog; cooking::cook_time=previous_cook;
    room().players.clear(); worlds.select(""); worlds.rooms.erase("STEAMTEST");
    cooking::meta.erase("STEAMTEST"); steam::managers.erase("STEAMTEST"); cooking::last_action.erase(a.id);
}
