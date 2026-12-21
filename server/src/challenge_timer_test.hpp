// SPDX-License-Identifier: MIT
// Self-test for challenge_timer.hpp: dialogs, prize bank, start, win and every failure.
#pragma once
static void challenge_timer_test() {
    namespace ct=challenge_timer;
    std::vector<std::pair<ENetPeer*,std::vector<unsigned char>>> sent;
    auto saw=[&](ENetPeer* p,const std::string& text) {
        for(const auto& [peer,bytes]:sent) if(peer==p && std::string(bytes.begin(),bytes.end()).find(text)!=std::string::npos) return true;
        return false;
    };
    auto* previous_outbox=test_outbox;
    test_outbox=&sent;
    Room fixture;
    auto& g0=fixture.game;
    g0.foreground.assign(6000,0); g0.background.assign(6000,0);
    g0.item_actions.assign(12000,17); g0.item_flags.assign(12000,0); g0.item_collision.assign(12000,0);
    g0.item_max.assign(12000,200); g0.item_rarity.assign(12000,1); g0.item_durability.assign(12000,1);
    g0.item_actions[6]=13; g0.item_actions[8]=15; g0.item_actions[242]=3;
    g0.item_actions[3804]=85; g0.item_actions[3806]=g0.item_actions[3808]=86; g0.item_actions[3000]=64;
    g0.item_flags[102]=gameplay::World::untradeable;
    worlds.rooms.erase("CHALTEST"); worlds.rooms.emplace("CHALTEST",std::move(fixture)); worlds.select("CHALTEST");
    ENetPeer pa{}, pb{}; pa.state=pb.state=ENET_PEER_STATE_CONNECTED;
    Session a, b; a.id=71; a.name="Owner"; b.id=72; b.name="Racer";
    for(auto* s:{&a,&b}) { s->phase=Phase::world; s->world_name="CHALTEST"; s->inventory.slots=200; }
    room().players={{&pa,&a},{&pb,&b}};
    auto stand=[](Session& s,int x,int y) { s.x=float(x*32+6); s.y=float(y*32+1); };
    auto& g=room().game;
    using F=std::map<std::string,std::string>;
    auto reply=[&](ENetPeer* p,Session& s,F f) {
        sent.clear();
        f.insert({"action","dialog_return"}); f.insert({"dialog_name","chal_edit"}); f.insert({"tilex","20"}); f.insert({"tiley","20"});
        check(ct::reply(p,s,f),"chal_edit handled");
    };
    // The full settings form, with one field changed.
    auto form=[](F f={}) {
        f.insert({"chalid","run"}); f.insert({"chaltime","60"}); f.insert({"prizeamt","5"}); f.insert({"chk_death","0"}); f.insert({"chk_disable","0"});
        return f;
    };
    auto wrench=[&](ENetPeer* p,Session& s) { sent.clear(); ct::tile(p,s,32,20,20); };
    const unsigned at=2020, first=2022, last=2025;
    try {
        for(int x=0;x<100;++x) g.foreground[size_t(5900+x)]=8;
        g.foreground[1010]=6; g.set_lock(2525,242,int32_t(a.user_id()));
        check(*g.initial_extra(85,at)==wire::Bytes{45} && *g.initial_extra(86,at)==wire::Bytes{33},"5.63 extras carry no payload");
        g.foreground[at]=3804; g.foreground[first]=3806; g.foreground[last]=3808;
        stand(a,20,20); stand(b,20,20);
        // ---- owner dialog, reasons in order
        wrench(&pa,a); check(saw(&pa,"disabled because you haven't set an ID.") && saw(&pa,"add_checkbox|chk_disable|Disable challenge|1"),"new timer");
        reply(&pa,a,form({{"chalid","WAYTOOLONGID"}})); check(saw(&pa,"That ID is too long!") && ct::timer(at).id.empty(),"id length");
        reply(&pa,a,form({{"chaltime","3"},{"prizeamt","900"}}));
        check(ct::timer(at).id=="RUN" && ct::timer(at).seconds==10 && ct::timer(at).per_win==200,"clamped settings");
        reply(&pa,a,form({{"chaltime","99999"}})); check(ct::timer(at).seconds==7200,"two hour cap");
        reply(&pa,a,form()); wrench(&pa,a);
        check(saw(&pa,"you have no prizes in stock.") && saw(&pa,"Prize Bank is empty."),"empty bank");
        // ---- prizes
        a.inventory.add(100,12); a.inventory.add(102,1); a.inventory.add(1424,1); a.inventory.add(3000,1);
        reply(&pa,a,form({{"putprize","102"}})); check(saw(&pa,"You can't award untradeable items."),"untradeable prize");
        reply(&pa,a,form({{"putprize","3000"}})); check(saw(&pa,"Fish would die in there!"),"fish prize");
        reply(&pa,a,form({{"putprize","1424"}})); check(saw(&pa,"No sir."),"World Key prize");
        reply(&pa,a,form({{"putprize","104"}})); check(saw(&pa,"You don't have that."),"missing prize");
        reply(&pa,a,form({{"putprize","100"}})); check(saw(&pa,"embed_data|addprizenum|12|") && !ct::timer(at).stock,"prize confirmation");
        reply(&pa,a,{{"addprize","100"},{"addprizenum","13"}}); check(!ct::timer(at).stock,"cannot add more than held");
        reply(&pa,a,{{"addprize","102"},{"addprizenum","1"}}); check(!ct::timer(at).stock,"forged confirmation refused");
        reply(&pa,a,{{"addprize","100"},{"addprizenum","12"}});
        check(ct::timer(at).stock==12 && ct::timer(at).prize==100 && !a.inventory.quantity(100) && saw(&pa,"`` as prizes in your Challenge Timer."),"prize added");
        reply(&pa,a,form({{"putprize","1424"}})); check(saw(&pa,"Empty the prize bank before adding new ones!"),"one prize type");
        // ---- flags
        wrench(&pa,a); check(saw(&pa,"you haven't placed a Challenge Start Flag"),"flags missing");
        for(const auto i:{first,last}) {
            stand(a,int(i%100),20); dialogs::wrench_tile_dialog(&pa,a,i);
            check(saw(&pa,"This flag will be connected to the Challenge Timer"),"flag dialog");
            dialogs::finish_sign(&pa,a,{{"tilex",std::to_string(i%100)},{"tiley","20"},{"sign_text","run"}});
        }
        check(room().specials[first].id=="RUN" && g.fixture_tiles[first].extra==wire::Bytes{33} && ct::flags_exist("RUN")==3,"flags linked");
        stand(a,20,20);
        g.foreground[2030]=3808; room().specials[2030].id="RUN"; check(ct::flags_exist("RUN")==-2,"two end flags");
        wrench(&pa,a); check(saw(&pa,"too many Challenge End Flags"),"too many end flags");
        g.foreground[2030]=0; room().specials.erase(2030);
        // ---- visitors
        wrench(&pb,b); check(saw(&pb,"There are enough prizes for 2 players to complete") && saw(&pb,"only Supporters may enter"),"visitor form");
        reply(&pb,b,{}); check(saw(&pb,"Sorry, only Supporters can enter Challenges!") && ct::runs.empty(),"supporters only");
        b.progress.achievements[30]=-2;
        // ---- start
        reply(&pb,b,{});
        check(ct::runs.count(b.id) && saw(&pb,"OnCountdownStart") && saw(&pb,"OnChallengeFlags") && saw(&pb,"`9You have 1 min to reach the Challenge End Flag, to win ```25 ")
            && b.checkpoint==first && b.x==22*32 && saw(&pa,"audio/race_start.wav"),"challenge starts at the start flag");
        reply(&pb,b,{}); check(saw(&pb,"Finish the challenge you're already doing first!"),"one challenge at a time");
        check(ct::entrants(at)==1,"player count");
        // ---- win
        stand(b,25,20); sent.clear();
        check(ct::activate(&pb,b,25,20) && b.inventory.quantity(100)==5 && ct::timer(at).stock==7 && !ct::runs.count(b.id)
            && saw(&pa,"Racer finished a challenge in None!") && saw(&pb,"You won `25 ") && saw(&pb,"OnCountdownEnd") && b.checkpoint==1010,"win");
        // ---- last prize kicks the others; a nearly full stack drops the rest
        reply(&pb,b,{}); reply(&pa,a,{{"buttonClicked","tryself"}}); check(ct::runs.size()==2,"two players");
        b.inventory.add(100,193); stand(b,25,20); sent.clear(); ct::activate(&pb,b,25,20);
        check(ct::runs.empty() && saw(&pb,"but you could only carry 2 of them!") && g.drops.size()==1 && g.drops.begin()->second.amount==3
            && saw(&pa,"The Challenge Timer ran out of prizes!") && saw(&pb,"so all remaining players lose!"),"prizes run out");
        g.drops.clear(); b.inventory.remove(100,b.inventory.quantity(100));
        // ---- failures
        ct::timer(at).stock=10; const auto now=side::now_ms();
        reply(&pb,b,{}); sent.clear(); ct::tick(now+59000); check(ct::runs.size()==1,"still running");
        ct::tick(now+62000); check(ct::runs.empty() && saw(&pb,"You ran out of time!") && b.x==20*32,"time out");
        reply(&pb,b,{}); b.respawn_at=1; ct::tick(side::now_ms()); check(ct::runs.size()==1,"death allowed");
        ct::timer(at).death=true; sent.clear(); ct::tick(side::now_ms()); check(ct::runs.empty() && saw(&pb,"No dying allowed in this challenge!"),"death fails");
        b.respawn_at=0; stand(b,20,20);
        reply(&pb,b,{}); reply(&pa,a,form({{"chk_disable","1"}}));
        check(ct::runs.empty() && saw(&pb,"was modified, ask the owner") && saw(&pb,"Owner modified the Challenge Timer"),"owner disables");
        stand(b,20,20); reply(&pb,b,{}); check(saw(&pb,"This challenge is disabled!"),"disabled");
        reply(&pa,a,form());
        // ---- breaking
        sent.clear(); check(ct::tile(&pa,a,18,20,20) && saw(&pa,"Remove the prizes before smashing!"),"stocked timer cannot break");
        reply(&pb,b,{}); check(!ct::tile(&pa,a,18,25,20),"flag punch proceeds");
        gameplay::Result r; r.broken=3808; r.broken_index=int(last); g.foreground[last]=0; room().specials.erase(last);
        sent.clear(); ct::after_edit(a,r); check(ct::runs.empty() && saw(&pb,"Owner broke a Challenge Flag, so all players"),"broken flag");
        g.foreground[last]=3808; room().specials[last].id="RUN"; stand(b,20,20);
        // ---- storage, withdrawal, destroyed timer
        const auto saved=persistence::write_world("CHALTEST");
        ct::timers.erase("CHALTEST"); persistence::read_world("CHALTEST",saved)();
        check(ct::timer(at).stock==10 && ct::timer(at).id=="RUN" && ct::timer(at).seconds==60 && !ct::timer(at).disabled,"timer saved with the world");
        reply(&pb,b,{}); sent.clear();
        reply(&pa,a,form({{"buttonClicked","emptyprize"}}));
        check(a.inventory.quantity(100)==10 && !ct::timer(at).prize && saw(&pa,"Withdrew 10 ") && ct::runs.empty(),"withdraw");
        reply(&pa,a,form({{"buttonClicked","emptyprize"}})); check(saw(&pa,"Nothing to withdraw!"),"nothing left");
        reply(&pa,a,form({{"buttonClicked","stock"}})); check(saw(&pa,"The prize bank is empty"),"stock needs a prize");
        reply(&pa,a,{{"addprize","100"},{"addprizenum","10"}});
        stand(b,20,20); reply(&pb,b,{}); check(ct::runs.size()==1,"running again");
        g.foreground[at]=0; sent.clear(); ct::tick(side::now_ms()); check(ct::runs.empty() && saw(&pb,"The Challenge Timer was destroyed!"),"destroyed timer");
        g.foreground[at]=3804; g.foreground[2525]=0; g.fixture_tiles.erase(2525); stand(b,20,20);
        a.progress.achievements[30]=-2; sent.clear(); ct::start(&pb,b,at); check(ct::runs.empty() && saw(&pb,"World Locked worlds!"),"world lock needed");
    } catch(...) {
        test_outbox=previous_outbox; ct::runs.clear(); ct::timers.erase("CHALTEST"); room().players.clear(); worlds.select(""); worlds.rooms.erase("CHALTEST"); throw;
    }
    test_outbox=previous_outbox; ct::runs.clear(); ct::timers.erase("CHALTEST");
    room().players.clear(); worlds.select(""); worlds.rooms.erase("CHALTEST");
    log("SELF-TEST PASS: challenge timers (settings, prize bank, flags, start, win, failures, storage).");
}
