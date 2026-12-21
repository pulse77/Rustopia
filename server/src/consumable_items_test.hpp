// SPDX-License-Identifier: MIT
// Self-test for consumable_items.hpp: drives consumables::handle in a synthetic
// world and checks the recovered branches of OnUseConsumableItem.
#pragma once
static void consumable_items_test() {
    using namespace consumable_items;
    std::vector<std::pair<ENetPeer*,std::vector<unsigned char>>> sent;
    auto saw=[&](ENetPeer* p,const std::string& text) {
        for(const auto& [peer,bytes]:sent) if(peer==p && std::string(bytes.begin(),bytes.end()).find(text)!=std::string::npos) return true;
        return false;
    };
    // Game updates of one subtype, and of one value at byte 7 (kind or particle).
    auto count=[&](unsigned subtype,int kind=-1) {
        int n=0;
        for(const auto& [peer,b]:sent) n+=b.size()>=60 && b[0]==4 && b[4]==subtype && (kind<0 || b[7]==kind);
        return n;
    };
    auto* previous_outbox=test_outbox;
    const auto previous_legacy=holidays::legacy;
    const auto previous_catalog=quests::catalog();
    const auto previous_chance=summer_chance;
    test_outbox=&sent;
    std::vector<std::string> names(17000,"Thing");
    for(const auto& row:playmods::consumables) names[row.item]=row.name;
    consumables::configure(names);
    Room fixture;
    auto& f=fixture.game;
    f.foreground.assign(6000,0); f.background.assign(6000,0);
    f.item_actions.assign(17000,17); f.item_flags.assign(17000,0); f.item_collision.assign(17000,0);
    f.item_max.assign(17000,200); f.item_rarity.assign(17000,1);
    f.item_actions[6]=13; f.item_actions[8]=15; f.item_actions[242]=3; f.item_actions[12]=26; f.item_actions[1912]=27;
    for(auto solid:{2,8,10}) f.item_collision[size_t(solid)]=1;
    worlds.rooms.erase("CONSUMETEST"); worlds.rooms.emplace("CONSUMETEST",std::move(fixture)); worlds.select("CONSUMETEST");
    ENetPeer pa{}, pb{}; pa.state=pb.state=ENET_PEER_STATE_CONNECTED;
    Session a, b; a.id=61; a.name="Alice"; b.id=62; b.name="Bob";
    for(auto* s:{&a,&b}) { s->phase=Phase::world; s->world_name="CONSUMETEST"; s->inventory.slots=200; s->starter=true; }
    room().players={{&pa,&a},{&pb,&b}};
    auto stand=[](Session& s,int x,int y) { s.x=float(x*32+6); s.y=float(y*32+1); };
    stand(a,20,20); stand(b,22,20);
    auto have=[&](uint16_t id,unsigned n=1) { a.inventory.remove(id,a.inventory.quantity(id)); check(a.inventory.add(id,n),"test item fits"); };
    auto use_at=[&](uint16_t id,int x,int y) { sent.clear(); return consumables::handle(&pa,a,id,x,y); };
    auto spent=[&](uint16_t id) { return a.inventory.quantity(id)==0; };
    try {
        auto& g=game();
        for(int x=0;x<100;++x) g.foreground[size_t(5900+x)]=8;
        // ---- packets (5.63 readers 140567cde, 140569590 and 140550390)
        {
            const auto e=effect_packet(0xbf,1,2,3,4,5);
            float id=0; std::memcpy(&id,e.data()+0x28,4);
            check(wire::at32(e.data()+8)==0xbf && id==float(0xbf) && wire::at32(e.data()+0x18)==5,"5.63 particle id fields");
            const auto t=throw_at_player(7,8,834,2);
            check(t[4]==19 && t[7]==3 && wire::at32(t.data()+8)==8 && wire::at32(t.data()+12)==7 && wire::at32(t.data()+48)==834
                && wire::at32(t.data()+52)==2,"thrown item packet");
            const auto n=snack_packet(9,puke,20);
            check(n[4]==34 && n[7]==5 && n[6]==20 && n[5]==3 && wire::at32(n.data()+48)==9,"snack packet");
        }
        // ---- gates
        g.foreground[100]=guardian_pineapple; g.fixture_tiles[100]={0x40,0,{}};
        have(834); check(use_at(834,20,20) && !spent(834) && saw(&pa,"Can't use consumables here!"),"jammed consumables");
        check(!jammed(a,4844) && !jammed(a,1220) && jammed(a,834),"jammer exemptions");
        g.foreground[100]=0; g.fixture_tiles.erase(100);
        g.current_weather=12; check(use_at(834,20,20) && !spent(834) && saw(&pa,"The Growch says NO."),"Growch refusal");
        g.current_weather=0;
        have(1828); check(use_at(1828,20,20) && !spent(1828) && saw(&pa,"Ew, it has raisins!"),"Balance Mooncake");
        // ---- fireworks
        holidays::legacy=6; summer_chance=101;
        check(use_at(834,20,20) && spent(834) && count(17)==6 && saw(&pb,"A Summer Surprise has appeared!")
            && std::count(g.foreground.begin(),g.foreground.end(),uint16_t(836))==1,"fireworks and Summer Surprise");
        holidays::legacy=0; have(834);
        check(use_at(834,20,20) && !saw(&pb,"Summer Surprise"),"no surprise outside summer");
        std::replace(g.foreground.begin(),g.foreground.end(),uint16_t(836),uint16_t(0));
        have(1680); have(834,150);
        check(use_at(1680,20,20) && !spent(1680) && saw(&pa,"Requires 200 Fireworks"),"Super Fireworks cost");
        have(834,200); g.foreground[1920]=2;
        check(use_at(1680,20,20) && !spent(1680) && saw(&pa,"room above you"),"Super Fireworks room");
        g.foreground[1920]=0; const auto drops=g.drops.size();
        check(use_at(1680,20,20) && spent(1680) && spent(834) && g.drops.size()==drops+1 && saw(&pb," fell out!"),"Super Fireworks prize");
        g.drops.clear();
        // ---- movers
        g.foreground[1010]=6; g.foreground[1110]=8;
        have(1404); check(use_at(1404,20,21) && !spent(1404) && saw(&pa,"world-locked!"),"movers need the world owner");
        g.set_lock(2525,242,int32_t(a.user_id()),{77},true);
        g.foreground[2220]=2;
        check(use_at(1404,20,21) && !spent(1404) && saw(&pa,"There's no room to put the door there!"),"door needs two spaces");
        g.foreground[2220]=0;
        check(use_at(1404,20,21) && spent(1404) && g.foreground[2120]==6 && g.foreground[2220]==8 && !g.foreground[1010] && !g.foreground[1110],
            "Door Mover");
        check(count(4)==2 && a.x==20*32 && b.y==21*32 && room().players.size()==2,"everyone re-enters at the new door");
        have(3560); check(use_at(3560,20,20) && spent(3560) && g.world_lock()==std::optional<size_t>(2020) && !g.foreground[2525]
            && g.lock_at(2020) && g.lock_at(2020)->owner==int32_t(a.user_id()) && g.lock_at(2020)->access.size()==1
            && g.lock_at(2020)->public_access,"Lock Mover keeps the lock data");
        // ---- tile tools
        stand(a,20,18); stand(b,22,18);
        g.foreground[1820]=2; g.item_flags[2]=1;
        have(1866,2); use_at(1866,20,18); check((flags_at(1820)&0x800) && count(19,4)==2 && saw(&pb,"audio/squish.wav"),"Block Glue on");
        use_at(1866,20,18); check(!(flags_at(1820)&0x800) && spent(1866) && saw(&pb,"audio/squish_undo.wav"),"Block Glue off");
        have(2966); use_at(2966,20,18); check((flags_at(1820)&0x20) && spent(2966),"Enchanted Spatula");
        g.item_flags[2]=0; have(2966); use_at(2966,20,18); check(!spent(2966) && saw(&pa,"isn't flippable"),"unflippable block");
        have(3400); use_at(3400,20,18); check(!spent(3400) && saw(&pa,"only on rocks"),"Love Potion refusal");
        g.foreground[1820]=10; use_at(3400,20,18); check(spent(3400) && g.foreground[1820]==392,"Love Potion");
        // ---- fire and water
        have(3062); use_at(3062,21,18); check(!spent(3062) && saw(&pa,"nothing to burn"),"empty tile");
        use_at(3062,20,20); check(!spent(3062) && saw(&pa,"That won't burn!"),"locks do not burn");
        g.foreground[1821]=2; g.foreground[1721]=1912; use_at(3062,21,18); check(!spent(3062) && saw(&pa,"just be rude"),"below a checkpoint");
        g.foreground[1721]=0; use_at(3062,21,18); check(spent(3062) && (flags_at(1821)&0x1000) && saw(&pb,"MWAHAHAHA"),"Pocket Lighter");
        have(3062); use_at(3062,21,18); check(!spent(3062) && saw(&pa,"any hotter"),"already burning");
        for(int y=16;y<=20;++y) for(int x=26;x<=30;++x) g.foreground[size_t(y*100+x)]=2;
        have(3102); use_at(3102,28,18); check(spent(3102) && g.burning().size()>2 && !(flags_at(1626)&0x1000),"Eldritch Flame spreads within 80 px");
        have(3064); use_at(3064,28,18); check(spent(3064) && g.burning().size()==1,"Water Balloon puts out the fires in range");
        g.foreground[1823]=3090; g.drops.clear();
        gameplay::Result r; g.spawn_drop(r,23,18,98,30); g.spawn_drop(r,23,18,2,5);
        check(ignite(1823) && g.foreground[1823]==3128 && g.drops.begin()->second.item==3070 && g.drops.begin()->second.amount==30
            && g.drops.rbegin()->second.item==2,"burning box turns drops");
        // ---- people
        have(386); use_at(386,22,18); check(spent(386) && count(19,3)==2 && saw(&pa,"uncontrollably!") && saw(&pa,"/love"),"Candy Heart");
        have(616); use_at(616,25,18); check(!spent(616) && saw(&pa,"Click on a person"),"needs a person");
        have(4232); use_at(4232,22,18); check(!spent(4232) && saw(&pa,"Too tasty to share!"),"Pow Stones are not shared");
        use_at(4232,20,18); check(spent(4232) && count(34,5)==2,"Pow Stones");
        have(4756); use_at(4756,22,18); check(spent(4756) && saw(&pa,"There was a prize inside your snack") && saw(&pb,"audio/fr"),"Can Of Beans prize");
        check(snack_prize(4230,9,0,0)==4194 && !snack_prize(4230,10,0,0) && snack_prize(4258,39,4,1)==4204 && !snack_prize(2,0,0,0),"prize ladder");
        have(874); use_at(874,25,18); check(spent(874) && count(17,0x2a)==2,"Egg misses");
        have(874); use_at(874,22,18); check(spent(874) && playmod_manager::has(b,40),"Egg hits");
        have(618); use_at(618,22,18); check(spent(618) && b.respawn_at,"Psychotic Bunny kills");
        b.respawn_at=0;
        // ---- gifts
        have(1360,2); use_at(1360,25,18); check(a.inventory.quantity(1360)==2 && saw(&pa,"Use the gift on yourself"),"gift needs a person");
        use_at(1360,22,18); check(a.inventory.quantity(1360)==1 && b.inventory.quantity(1360)==1 && saw(&pb,"gave you a Winter Gift!"),"gift given");
        auto& c=quests::catalog(); c={};
        c.flags.assign(40,0); c.rarity.assign(40,999); c.actions.assign(40,17); c.names.assign(40,"Thing"); c.ingredients.assign(40,{2,3});
        c.rarity[14]=5; c.rarity[24]=11; c.rarity[25]=5; c.actions[25]=19;
        for(int n=0;n<8;++n) check(gift_item()==14,"gift pool: rarity 1-10, no seeds");
        a.inventory.remove(14,a.inventory.quantity(14));
        use_at(1360,20,18); check(spent(1360) && a.inventory.quantity(14)==1 && saw(&pa,"in the package!"),"gift opened");
        // ---- Lock-Bot Remote
        have(3684); use_at(3684,21,17); check(spent(3684) && g.foreground[1721]==3682 && g.timed_tiles.count(1721),"Lock-Bot Remote");
        // ---- broadcasts
        have(2480); use_at(2480,20,18); check(!spent(2480) && saw(&pa,"You need a GrowID to use a Megaphone!"),"Megaphone needs a GrowID");
        a.grow_id="Alice"; use_at(2480,20,18); check(!spent(2480) && saw(&pa,"end_dialog|megaphone|"),"Megaphone dialog");
        sent.clear(); handle_text(&pa,a,{{"action","dialog_return"},{"dialog_name","megaphone"},{"words",""}});
        check(!spent(2480) && saw(&pa,"empty broadcast"),"empty Megaphone message");
        const auto gems=a.mock_gems;
        sent.clear(); handle_text(&pa,a,{{"action","dialog_return"},{"dialog_name","megaphone"},{"words","hello all"}});
        check(spent(2480) && a.mock_gems==gems && saw(&pb,"`5Super-Broadcast``> from `$Alice``") && saw(&pb,"hello all"),"free Megaphone broadcast");
        have(4366); use_at(4366,20,18); check(!spent(4366) && saw(&pa,"scream again so soon"),"Party Screamer cooldown");
        session_rules::social_state[a.user_id()].last_broadcast=0;
        use_at(4366,20,18); check(spent(4366) && saw(&pb,"`5PARTY SCREAM``"),"Party Screamer");
        check(party_text(1,"FUN",0)=="Party down in FUN!" && party_text(18,"",1999)=="Tonight we gonna party like it's 1999!"
            && party_text(4,"",0)==party_text(10,"",0),"Party Screamer texts");
        // ---- events
        have(722); use_at(722,20,18); check(spent(722) && events::manager.active.back().id==9,"Pinata Whistle starts the bash"); events::manager.active.pop_back();
        have(1220); use_at(1220,20,18); check(!spent(1220) && saw(&pa,"The sigil fizzles"),"Sigil away from Growganoth");
        g.current_weather=9; use_at(1220,20,18); check(spent(1220) && a.x==1600 && a.y==416,"Sigil near Growganoth");
    } catch(...) {
        test_outbox=previous_outbox; room().players.clear(); worlds.rooms.erase("CONSUMETEST"); worlds.select(""); throw;
    }
    test_outbox=previous_outbox; holidays::legacy=previous_legacy; quests::catalog()=previous_catalog; summer_chance=previous_chance;
    session_rules::social_state.erase(a.user_id());
    consumables::table.clear(); phoenix_given.clear();
    room().players.clear(); worlds.rooms.erase("CONSUMETEST"); worlds.select("");
    log("SELF-TEST PASS: consumable items (gates, fireworks, movers, tools, fire, snacks, gifts, broadcasts).");
}
