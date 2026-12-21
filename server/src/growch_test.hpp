// SPDX-License-Identifier: MIT
// Self-test for world_balance.hpp and growch.hpp.
#pragma once
static void growch_test() {
    // Balance names: base, plain number, or "_" + number for the Blarney and Geiger sets.
    using world_balance::set_of; using world_balance::cant_build;
    check(set_of("GROWCH")==2 && set_of("GROWCH1")==2 && set_of("GROWCH200")==2 && set_of("GROWGANOTH7")==1,"balance names");
    check(!set_of("GROWCH0") && !set_of("GROWCH01") && !set_of("GROWCH201") && !set_of("GROWCHES") && !set_of("MYGROWCH"),"not balance names");
    check(set_of("BLARNEY1")==4 && set_of("BLARNEY1_30")==4 && !set_of("BLARNEY12") && !set_of("BLARNEY1_31") && set_of("GEIGERHILLS")==15,"underscore names");
    check(cant_build("GROWCH999") && !cant_build("GROWCH1000") && !cant_build("START"),"build limit");

    std::vector<std::pair<ENetPeer*,std::vector<unsigned char>>> sent;
    auto saw=[&](ENetPeer* p,const std::string& text) {
        for(const auto& [peer,bytes]:sent) if(peer==p && std::string(bytes.begin(),bytes.end()).find(text)!=std::string::npos) return true;
        return false;
    };
    auto* previous_outbox=test_outbox;
    test_outbox=&sent;
    const auto previous_holiday=holidays::legacy; const auto previous_state=growch::state;
    Room fixture;
    auto& g0=fixture.game;
    g0.foreground.assign(6000,0); g0.background.assign(6000,0);
    g0.item_actions.assign(12000,17); g0.item_flags.assign(12000,0); g0.item_collision.assign(12000,0);
    g0.item_max.assign(12000,200); g0.item_rarity.assign(12000,1); g0.item_durability.assign(12000,1);
    g0.item_actions[3200]=67; g0.item_actions[3202]=68;
    g0.weather=12;
    const std::string lair="GROWCH3";
    worlds.rooms.erase(lair); worlds.rooms.emplace(lair,std::move(fixture)); worlds.select(lair);
    ENetPeer pa{}; pa.state=ENET_PEER_STATE_CONNECTED;
    Session a; a.id=81; a.name="Cindy"; a.phase=Phase::world; a.world_name=lair; a.inventory.slots=200;
    auto& g=room().game;

    // Loading: gifts of the unlocked sizes appear once; outside Winterfest the weather resets.
    holidays::legacy=9; growch::state={}; growch::state.size=1; growch::state.needed=600;
    growch::on_load();
    check(g.drops.size()==6 && g.weather==12,"heart size 0 and 1 items");
    growch::on_load();
    check(g.drops.size()==6,"items are not duplicated");
    room().players={{&pa,&a}};

    growch::on_enter(&pa);
    check(saw(&pa,"The Growch's heart is size 1, and 0% of the way to growing bigger.") && saw(&pa,"audio/mp3/tsirhc.mp3"),"entry message and music");

    // Splicing.
    check(growch::splice_problem(1356).empty() && growch::splice_problem(1375).empty(),"unlocked splices");
    check(growch::splice_problem(1358).rfind("The Growch refuses",0)==0 && growch::splice_problem(2).rfind("This item can't be spliced",0)==0,"locked splices");
    check(growch::splice_problem(3762)=="This item can only be found during Summerfest.","Summerfest splice");
    holidays::legacy=0;
    check(growch::splice_problem(1356)=="This item can only be created during WinterFest!","Winterfest splice");
    holidays::legacy=9;
    {
        gameplay::World field=g; gameplay::Inventory bag; bag.add(5,1);
        field.item_actions[5]=field.item_actions[15]=field.item_actions[1359]=19;
        field.item_flags[1359]=0x4000; field.item_grow_seconds.assign(12000,600);
        field.splice_recipes={{{5,15},1359}};
        field.foreground[1010]=15; field.trees.emplace(1010,field.new_tree(15,1000));
        const auto previous=gameplay::World::holiday_splice;
        gameplay::World::holiday_splice=growch::splice_problem;
        auto r=field.edit(10,10,5,bag,1,2000,1);
        check(r.bubbles.size()==1 && r.bubbles[0].rfind("The Growch refuses",0)==0 && bag.quantity(5)==1 && field.foreground[1010]==15,"holiday splice refused");
        growch::state.size=2;
        r=field.edit(10,10,5,bag,1,2000,1);
        check(field.foreground[1010]==1359 && !bag.quantity(5),"holiday splice allowed");
        gameplay::World::holiday_splice=previous; growch::state.size=1;
    }

    // Gifts: in reach of the Growch at the middle of the world, batched into the total.
    a.inventory.add(1360,70);
    check(!growch::gift(&pa,a,10,10) && a.inventory.quantity(1360)==70,"too far away");
    for(int i=0;i<60;++i) { sent.clear(); growch::gift(&pa,a,50,28); }
    check(a.inventory.quantity(1360)==10 && growch::state.count==60 && saw(&pa,"Thanks to Cindy, the Growch's heart is 10% of the way to getting bigger!"),"gift batch");
    growch::state.count=600;
    sent.clear(); growch::tick_world();
    check(g.weather==13 && saw(&pa,"OnSetBaseWeather"),"happy weather");
    sent.clear(); growch::gift(&pa,a,50,28);
    check(saw(&pa,"happily says no thanks!") && a.inventory.quantity(1360)==10,"happy Growch refuses");
    check(growch::entry_message()=="The Growch's heart is size 1, and he is happy! For now.","happy message");

    // Growth announces the new items and drops them.
    sent.clear();
    check(growch::set_state("2 0 600") && !growch::set_state("2 0") && !growch::set_state("11 0 1"),"state command");
    check(saw(&pa,"heart has grown a size bigger``! New items available: ") && g.drops.size()>=9,"growth");
    growch::tick_world();
    check(g.weather==12,"unhappy weather");

    // The heart gives one Icy Heart.
    g.foreground[1212]=3212;
    sent.clear();
    check(growch::activate(&pa,a,12,12) && a.inventory.quantity(3210)==1 && saw(&pa,"You've found the Growch's `3Icy Heart!``"),"Icy Heart");
    growch::activate(&pa,a,12,12);
    check(a.inventory.quantity(3210)==1,"only one Icy Heart");

    // Lumber Axe, no gift from the tree here, and the stump growing back.
    const unsigned tree=1313;
    g.foreground[tree]=3200; g.fixture_tiles[tree].extra=*g.initial_extra(67,tree);
    g.set_timed(tree,families::giving_tree_seconds,gameplay::World::clock_ms());
    a.x=13*32; a.y=13*32;
    families::punch(&pa,a,tree);
    check(g.foreground[tree]==3200 && g.fixture_tiles[tree].extra[6]==0 && !saw(&pa,"under the tree!"),"no gift in GROWCH worlds");
    a.inventory.add(3206,1); a.clothing[5]=3206;
    sent.clear(); families::punch(&pa,a,tree);
    const int fragments=int(a.inventory.quantity(3208));
    check(g.foreground[tree]==3202 && !a.clothing[5] && !a.inventory.quantity(3206) && a.inventory.quantity(3200)==1 && fragments>=1 && fragments<=4
          && saw(&pa,"You shattered your Lumber Axe into pieces"),"Lumber Axe");
    growch::state.stumps_at=0; growch::gift(&pa,a,1,1);
    check(g.foreground[tree]==3202,"young stump stays");
    growch::cut.clear(); growch::state.stumps_at=0; growch::gift(&pa,a,1,1);
    check(g.foreground[tree]==3200 && g.fixture_tiles[tree].extra.size()==7,"stump grows back");

    // Joining: the emptiest running copy, or a refusal when none exists.
    a.world_name="START"; worlds.select("");
    travel::current="START";
    std::string name="GROWCH";
    check(growch::join(&pa,a,name) && name==lair,"balanced join");
    name="GROWGANOTH5"; sent.clear();
    check(!growch::join(&pa,a,name) && saw(&pa,"Only the developers can create a world with that name.") && saw(&pa,"OnFailedToEnterWorld"),"creation refused");
    name="START"; check(growch::join(&pa,a,name) && name=="START","ordinary worlds");
    // Out of season the lair loses its weather.
    worlds.select(lair); room().players.clear(); holidays::legacy=0;
    growch::on_load(); check(room().game.weather==11,"off-season weather");
    worlds.select(""); worlds.rooms.erase(lair);
    holidays::legacy=previous_holiday; growch::state=previous_state; growch::cut.clear(); test_outbox=previous_outbox;
    log("SELF-TEST PASS: balance worlds (names, Growch gifts, growth, splices, Icy Heart, Lumber Axe, joining).");
}
