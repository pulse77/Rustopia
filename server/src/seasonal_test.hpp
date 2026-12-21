// SPDX-License-Identifier: MIT
#pragma once
// Self-test for the seasonal holidays, Growganoth, the Pineapple Festival and Valhowla.
static void seasonal_test() {
    using namespace seasonal;
    std::vector<std::pair<ENetPeer*,std::vector<unsigned char>>> sent;
    auto saw=[&](const std::string& text) {
        for(const auto& [peer,bytes]:sent) if(std::string(bytes.begin(),bytes.end()).find(text)!=std::string::npos) return true;
        return false;
    };
    auto* previous_outbox=test_outbox; test_outbox=&sent;
    const auto previous_holiday=holidays::legacy;
    const auto chances=std::make_tuple(effect_rate,percent,rare,consumable_items::summer_chance,consumable_items::rare_chance,growch::batch_size);
    Room fixture;
    auto& f=fixture.game;
    f.foreground.assign(6000,0); f.background.assign(6000,0);
    f.item_actions.assign(12000,17); f.item_flags.assign(12000,0); f.item_collision.assign(12000,1);
    f.item_max.assign(12000,200); f.item_rarity.assign(12000,10); f.item_durability.assign(12000,1); f.item_grow_seconds.assign(12000,1000); f.item_reset_seconds.assign(12000,8);
    f.item_actions[611]=f.item_actions[pineapples::seed]=f.item_actions[pineapples::super_seed]=f.item_actions[3]=f.item_actions[5]=19;
    f.foreground[2450]=6;
    const auto base_actions=worlds.base.item_actions;
    worlds.base.item_actions=f.item_actions;
    for(const char* name:{"SEASONTEST","VALHOWLA_7"}) { worlds.rooms.erase(name); worlds.rooms.emplace(name,fixture); }
    worlds.select("SEASONTEST");
    ENetPeer pa{}, pb{}; pa.state=pb.state=ENET_PEER_STATE_CONNECTED;
    Session a, b; a.id=95; b.id=96; a.name="Vesta"; b.name="Orin"; a.phase=b.phase=Phase::world; a.world_name=b.world_name="SEASONTEST"; a.inventory.slots=b.inventory.slots=100;
    room().players={{&pa,&a},{&pb,&b}};

    check(select("Easter").empty() && is(easter) && effect_rate==600 && select("12").empty() && is(pineapple) && !select("13").empty() && !select("x").empty(),"holiday names");

    // Bunny Egg: grown one by one or by a drop, broken by size.
    a.x=10*32; a.y=20*32-14;
    room().game.foreground[2111]=2;
    a.inventory.add(611,200);
    const auto eggs=[] { const auto& e=room().game.fixture_tiles[2011].extra; return e.size()==5 && e[0]==15?int(wire::at32(e.data()+1)):-1; };
    check(world_effects::tile(&pa,a,611,11,20) && room().game.foreground[2011]==610 && eggs()==0 && world_effects::tile(&pa,a,611,11,20) && eggs()==1,"growing egg");
    const auto prize=[](uint32_t n) { return world_effects::egg_prize(n,[](int k) { return side::random(k); }); };
    check(prize(99)==0 && prize(250)==0x1210 && prize(999)==0x60e && prize(1000)==0x610,"egg prizes");
    { gameplay::Result r; auto& g=room().game; g.broken_extra={15,0xe8,3,0,0};
      check(world_effects::egg_drops(g,r,11,20,610) && r.credits.size()==1 && g.drops.size()==1,"full egg"); g.drops.clear(); }

    // Growganoth: a fixed swap, an ordinary offering and a refusal.
    check(growganoth::judge(0x726,1,250).gifts[0].first==0x7ae && !growganoth::judge(0x7ae,1,250).taken && !growganoth::judge(0x7aa,1,5).taken
          && growganoth::judge(0x1222,3,40).gifts[0].second==1 && growganoth::judge(0x392,3,10).gifts[0].second==3,"offerings");

    // Pineapples: the 200th fills the belly; only others can feed a full player.
    apply(pineapple);
    set_stat(b,pineapples_now,199);
    check(pineapples::eaten(a,b,pineapples::fruit) && pineapples::level(b)==1 && !stat(b,pineapples_now) && stat(b,pineapples_today)==1,"first level");
    pineapples::eaten(b,b,pineapples::super_fruit); pineapples::eaten(b,b,pineapples::super_fruit);
    check(pineapples::level(b)==3 && !pineapples::eaten(b,b,pineapples::fruit),"full");
    check(pineapples::eaten(a,b,pineapples::fruit) && playmod_manager::has(a,112) && stat(b,pineapples_now)==1,"magic for the thrower");
    const auto had=a.inventory.items;
    playmod_manager::apply(&pa,a,playmod_manager::remove(a,112));
    check(a.inventory.items!=had && saw("PINEAPPLE MAGIC!``"),"prize when the magic ends");
    { gameplay::Result r; check(features::splice(room().game,r,3,5,100,false)==pineapples::seed && !features::splice(room().game,r,3,3,100,false),"pineapple splice"); }

    // The Wizard's Staff needs an Orange Block and five rows of Cliffside below the tree.
    { gameplay::Result r; auto& g=room().game; g.foreground[1130]=172;
      check(features::splice(g,r,189,53,1030,true)==0,"no shaft");
      for(size_t i=2;i<7;++i) g.background[1030+i*100]=1322;
      check(features::splice(g,r,53,189,1030,true)==2867,"Wizard's Staff splice"); }

    // Achievement Blocks show only designs their owner earned; lists hide later steps.
    b.progress.achievements[0]=achievements::earned; b.progress.achievements[1]=250;
    { const auto list=features::achievement_list(b);
      check(list.find("add_achieve|Builder|Earned for placing 100 blocks of any type.|left|0|")!=std::string::npos
            && list.find("add_achieve|Pro Builder|Progress: 25%|left|127|")!=std::string::npos && list.find("Expert Builder")==std::string::npos,"achievement list"); }

    // A new day clears the counters; seconds played decide the moderators' bonus.
    set_stat(b,maintenance_day,1); set_stat(b,blarney,255); set_stat(b,played_today,50);
    features::maintenance(&pb,b);
    check(!stat(b,blarney) && !stat(b,played_today) && stat(b,maintenance_day)==uint32_t(side::wall_day()),"daily maintenance");

    // Deathmatch: two hits kill, the puncher gets the gems.
    events::Event fight; fight.id=2; fight.world="SEASONTEST"; events::manager.active.push_back(fight);
    b.x=30*32; b.y=30*32; b.mock_gems=100; const auto before=a.mock_gems;
    features::got_punched(&pb,b,a.id); check(b.mock_gems==100,"one hit is not enough");
    features::got_punched(&pb,b,a.id); check(b.mock_gems<100 && a.mock_gems>before && b.respawn_at,"deathmatch");
    events::manager.active.pop_back(); b.respawn_at=0;

    // Blarney: one kiss per world and day.
    apply(stpatricks);
    set_stat(a,blarney,1);
    check(!late::join_filter(&pa,a,"BLARNEY1") && late::join_filter(&pa,a,"BLARNEY2") && late::join_filter(&pa,a,"START"),"kissed stones");

    // Valhowla: by invitation, four treasures in any order.
    check(!late::join_filter(&pa,a,"VALHOWLA_7"),"uninvited");
    room().players.clear(); worlds.select("VALHOWLA_7"); a.world_name="VALHOWLA_7";
    valhowla::on_load();
    auto& v=room().game;
    check(std::count(v.foreground.begin(),v.foreground.end(),valhowla::treasure)==4 && std::count(v.foreground.begin(),v.foreground.end(),uint16_t(6))==1,"stand-in hall");
    room().players={{&pa,&a}};
    a.inventory.items.clear(); a.inventory.add(valhowla::challenge_item,1);
    mod_of(a,valhowla::challenge_item,valhowla::fenrir);
    std::vector<size_t> chests;
    for(size_t i=0;i<6000;++i) if(v.foreground[i]==valhowla::treasure) chests.push_back(i);
    for(auto i:{2,2,0,3}) valhowla::touch(&pa,a,chests[size_t(i)]);
    check(a.inventory.quantity(2992)==5 && valhowla::invited(a) && a.inventory.quantity(0x111c)==1 && !a.inventory.quantity(0x110a),"three treasures");
    valhowla::touch(&pa,a,chests[1]);
    check(a.inventory.quantity(0x110a)==1 && !valhowla::invited(a) && !a.inventory.quantity(valhowla::challenge_item) && !stat(a,valhowla_bits),"challenge completed");

    deferred.clear(); hidden_eggs.clear(); still.clear();
    worlds.select(""); worlds.rooms.erase("SEASONTEST"); worlds.rooms.erase("VALHOWLA_7");
    holidays::legacy=previous_holiday; worlds.base.item_actions=base_actions;
    std::tie(effect_rate,percent,rare,consumable_items::summer_chance,consumable_items::rare_chance,growch::batch_size)=chances;
    test_outbox=previous_outbox;
    log("SELF-TEST PASS: seasonal holidays (names, Bunny Egg, Growganoth, pineapples, Blarney Stones, Valhowla).");
}
