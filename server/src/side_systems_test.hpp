// SPDX-License-Identifier: MIT
#pragma once
// Offline tests for side_systems.hpp. Synthetic data only.

static void side_check(bool ok,const char* what) { if(!ok) test_failed(std::string("side self-test: ")+what); }

static gameplay::World side_test_world() {
    gameplay::World world;
    world.item_actions.assign(6000,17);
    world.item_max.assign(6000,200);
    world.item_actions[912]=laboratory::lab_type;
    return world;
}

static void side_test_playmods() {
    const uint64_t t=1000000;
    playmod_api::table().clear();
    playmod_api::apply("g:a",playmod_api::curse,60000,t,"x","mod");
    side_check(playmod_api::active("g:a",playmod_api::curse,t+59999),"curse active");
    side_check(playmod_api::remaining_ms("g:a",playmod_api::curse,t+1000)==59000,"curse remaining");
    side_check(!playmod_api::active("g:a",playmod_api::duct_tape,t),"other type inactive");
    auto gone=playmod_api::expire(t+60000);
    side_check(gone.size()==1 && gone[0].second==playmod_api::curse && playmod_api::table().empty(),"curse expires");
    playmod_api::apply("g:a",playmod_api::ban,1,t);
    side_check(playmod_api::remove("g:a",playmod_api::ban) && !playmod_api::remove("g:a",playmod_api::ban),"remove once");
}

static void side_test_moderation() {
    // ApplyPlayModToPerson durations and caps.
    side_check(moderation::duration_ms(playmod_api::kick,500)==1000,"kick lasts one second");
    side_check(moderation::duration_ms(playmod_api::ban,2)==120000,"minutes to ms");
    side_check(side::duration(3600)=="1 hour" && side::duration(90061)=="1 day, 1 hour, 1 min, 1 secs" && side::duration(5)=="5 secs","durations");
    side_check(swear::nasty("Hacks for free") && swear::nasty("no scam, drop gems") && swear::nasty("10 min bet"),"stealth muted broadcasts");
    side_check(!swear::nasty("no scam here") && !swear::nasty("drop by my world") && !swear::nasty("selling a sexy dress"),"broadcasts that pass");
    const auto taped=moderation::garble("Hello, there!");
    side_check((taped[0]=='M' || taped[0]=='F') && (taped[1]=='m' || taped[1]=='f') && taped[5]==' ' && taped.back()=='!',"tape garble");
    side_check(moderation::transylvanian("We win")=="`4Ve vin``","Transylvanian accent");
    playmod_api::table().clear();
    moderation::Target t{"a:victim","Victim",std::nullopt};
    auto reply=moderation::apply("Mod","a:mod",playmod_api::ban,t,99999999,false,"test");
    side_check(reply.rfind("Mod applied to Victim for 730 days",0)==0,"ban reply and 730-day cap");
    side_check(playmod_api::active("a:victim",playmod_api::ban,side::now_ms()),"offline ban stored");
    side_check(moderation::notes["a:victim"].size()==1 && moderation::notes["a:mod"].size()==1,"notes on target and issuer");
    side_check(moderation::apply("Mod","a:mod",playmod_api::ban,t,0,false,"appeal").rfind("Removed Ban from Victim",0)==0,"zero minutes removes");
    side_check(moderation::apply("Mod","a:mod",playmod_api::ban,t,0,false,"again").rfind("Didn't remove",0)==0,"nothing to remove");
    moderation::notes.clear();
    // Mod flags.
    Session s; s.name="Alice"; s.grow_id="Alice";
    moderation::cli_mods.insert("alice");
    moderation::on_login(s);
    side_check(moderation::is_mod(s) && !moderation::is_smod(s),"--mod grants mod");
    Session guest; guest.name="Alice";
    moderation::on_login(guest);
    side_check(!moderation::is_mod(guest),"guests never get CLI roles");
    moderation::settings.clear(); moderation::cli_mods.clear();
    side_check(moderation::punish_dialog(t).find("end_dialog|punish|")!=std::string::npos,"punish dialog");
}

static void side_test_events() {
    auto world=side_test_world();
    holidays::legacy=0;
    for(int id=0;id<events::row_count;++id) {
        const auto& r=events::table[id];
        if(events::Manager::eligible(id)) side_check(!r.holiday && r.auto_holiday<0 && !r.not_random && r.action!=events::Action::unsupported,"pool without holidays");
    }
    side_check(events::Manager::eligible(0) && events::Manager::eligible(8) && !events::Manager::eligible(7) && !events::Manager::eligible(10),"no-holiday pool");
    holidays::legacy=3; side_check(events::Manager::eligible(7),"Easter adds Egg Hunt"); holidays::legacy=0;
    for(int i=0;i<50;++i) { auto id=events::Manager::choose(); side_check(id>=0 && events::Manager::eligible(id),"choose eligible"); }
    events::Manager m; m.reset(1000,10);
    side_check(m.next>=1000+2399000 && m.next<1000+4167000,"interval 2400..4166 s below 150 players");
    m.reset(0,300);
    side_check(m.next>=1199000 && m.next<2084000,"interval halves at 300 players");
    // Magical Seeds: four tracked objects.
    events::Event e; e.world="X"; e.id=0;
    auto r=events::init(world,e,{});
    side_check(e.total==4 && e.tracked.size()==4 && world.drops.size()==4 && r.packets.size()==4 && e.duration==60000,"magical seeds spawn");
    side_check(events::start_line(e).find("`2Magical Seeds:`` `oFour")==0,"start line");
    bool finished=false;
    auto line=events::pickup(e,e.tracked[0],"Bob",finished);
    side_check(!finished && line.find("Bob found a `p")!=std::string::npos && line.find("(1/4)")!=std::string::npos,"found line");
    side_check(events::end_text(e).first.find("Time's up! 1 of 4 items found.")!=std::string::npos && events::end_text(e).second=="audio/loser.wav","partial end");
    while(!e.tracked.empty()) line=events::pickup(e,e.tracked[0],"Bob",finished);
    side_check(finished && e.finder=="Bob" && line.find("found the last")!=std::string::npos,"last pickup ends");
    side_check(events::end_text(e).first.find("Success! All items found.")!=std::string::npos,"success end");
    // Chemical Spill places 50 Toxic Waste blocks.
    auto spill=side_test_world();
    events::Event c; c.id=14;
    std::vector<std::pair<size_t,uint16_t>> placed;
    events::init(spill,c,{},&placed);
    side_check(placed.size()==50 && std::all_of(placed.begin(),placed.end(),[&](auto p){ return spill.foreground[p.first]==778; }),"chemical spill");
    // Share the Love gives every player item 3402.
    Session a, b; events::Event share; share.id=38;
    events::init(world,share,{&a,&b});
    side_check(a.inventory.quantity(3402)==1 && b.inventory.quantity(3402)==1,"share the love");
}

static void side_test_ratings() {
    ratings::worlds_info.clear();
    const int64_t now=100*86400;
    side_check(ratings::rate("W","g:a",9,false,9999,now)==ratings::help,"rate help");
    side_check(!ratings::rate("W","g:a",5,false,9999,now).empty(),"category None can't be rated");
    ratings::change_category("W",3);
    side_check(!ratings::rate("W","g:a",5,true,9999,now).empty(),"lock access can't rate");
    side_check(!ratings::rate("W","g:a",5,false,ratings::min_seconds-1,now).empty(),"minimum time in world");
    for(int i=0;i<9;++i) side_check(ratings::rate("W","g:"+std::to_string(i),4,false,9999,now).empty(),"rate stored");
    ratings::worlds_info["W"].last_visit=now;
    side_check(ratings::score(ratings::worlds_info["W"],now)==0,"fewer than 10 votes scores 0");
    ratings::rate("W","g:9",5,false,9999,now);
    ratings::rate("W","g:9",4,false,9999,now); // re-rating replaces
    side_check(std::abs(ratings::score(ratings::worlds_info["W"],now)-4.0)<1e-9,"average of 10 votes");
    side_check(ratings::top(3,now).size()==1 && ratings::top(3,now+11*86400).empty(),"top list needs a visit in 10 days");
    side_check(ratings::score(ratings::worlds_info["W"],now+31*86400)==0,"votes expire after 30 days");
    ratings::report("W","g:r",false,false,now);
    side_check(ratings::reports(ratings::worlds_info["W"])==1 && ratings::reports_dialog().find("W (1 rpts)")!=std::string::npos,"report listed");
    side_check(ratings::change_category("W",8).find("'Shop' category")!=std::string::npos && ratings::worlds_info["W"].votes.empty(),"category change clears votes");
    // Rankings.
    ratings::worlds_info.clear();
    ratings::visit("A","g:1",now); ratings::visit("A","g:2",now); ratings::visit("A","g:2",now); ratings::visit("B","g:1",now);
    side_check(ratings::worlds_info["A"].today==2 && ratings::worlds_info["A"].total==2,"unique daily visitors");
    side_check(ratings::honors("A",{},now/86400)==" (`3Honors:`` `8#1 today``, `w#1 overall``)","honors line");
    side_check(ratings::honors("B",{},now/86400).find("#2 today")!=std::string::npos,"second place");
    side_check(ratings::honors("A",{},now/86400+1).find("#1 yesterday")!=std::string::npos,"daily rollover");
    side_check(ratings::honors("A",{"A"},now/86400).empty(),"norank");
    ratings::worlds_info.clear();
}

static void side_test_holidays() {
    std::tm day{}; day.tm_mday=28;
    for(auto& f:holidays::forced) f=0;
    holidays::forced[holidays::comet]=-1;
    auto lines=holidays::update_states(day);
    side_check(holidays::active(holidays::comet) && lines.size()==1 && lines[0].find("Comet is blazing")!=std::string::npos,"comet starts on day 28");
    side_check(holidays::welcome().size()==1,"comet welcome");
    day.tm_mday=1;
    lines=holidays::update_states(day);
    side_check(!holidays::active(holidays::comet) && lines.size()==1 && lines[0].find("passed us by")!=std::string::npos,"comet ends");
    holidays::forced[holidays::surgery_day]=1;
    lines=holidays::update_states(day);
    side_check(holidays::active(holidays::surgery_day) && lines[0].find("Surgery Day")!=std::string::npos,"forced surgery day");
    holidays::forced[holidays::surgery_day]=0; holidays::update_states(day);
    // The monthly dates of the master server: three Carnival days, two Locke days, one each for the others.
    for(int month=0;month<12;++month) {
        int days[holidays::auto_count]={};
        for(int d=1;d<=28;++d) { std::tm t{}; t.tm_year=126; t.tm_mon=month; t.tm_mday=d; for(int id:{0,2,5,6,8}) days[id]+=holidays::calendar(id,t); }
        side_check(days[0]==3 && days[2]==2 && days[5]==1 && days[6]==1 && days[8]==1,"monthly holiday dates");
    }
    auto world=side_test_world();
    const auto door=world.main_door();
    const float dx=float(door%100*32), dy=float(door/100*32);
    side_check(holidays::comet_target(world,{{dx,dy},{dx+1000,dy},{dx-1000,dy},{dx,dy+900}})==1,"comet target is half the far players");
    gameplay::Result r;
    side_check(holidays::spawn_comet_dust(world,r,3)==3 && holidays::comet_dust_count(world)==3 && holidays::spawn_comet_dust(world,r,3)==0,"comet top-up");
    gameplay::Inventory bag;
    side_check(holidays::buy(bag,0,1).find("You don't have 5")==0,"Locke refuses without locks");
    bag.add(202,12);
    side_check(holidays::buy(bag,0,2).empty() && bag.quantity(204)==2 && bag.quantity(202)==2,"Locke converts small to big locks");
    side_check(!holidays::buy(bag,4,1,true).empty() && holidays::buy(bag,4,2).find("You don't have 2")==0,"Lock-Bot does not sell every row");
    const auto bot=holidays::shop_dialog(bag,true,2*3600000,5);
    side_check(bot.find("recharge in 2 hours.")!=std::string::npos && bot.find("|buy4|")==std::string::npos
        && bot.find("`9(Sensors detect 2 Small Locks, and 2 Big Locks)``")!=std::string::npos,"Lock-Bot dialog");
}

static void side_test_surgery() {
    std::mt19937 rng(7);
    for(int i=0;i<200;++i) {
        auto s=surgery::start(rng);
        side_check(s.illness>=1 && s.illness<=18 && s.blood==200-s.info().blood_loss && s.last=="The patient is prepped for surgery.","init sickness");
        if(s.illness<=3) side_check(s.fix_stage==2,"flus need no fix");
        if(s.illness==2) side_check(s.modifier!=surgery::resistant,"monkey flu never resistant");
    }
    surgery::State s; s.illness=13; s.blood=200; s.dirt=10;
    side_check(!surgery::can_use(s,surgery::fix_it) && !surgery::can_use(s,surgery::antibiotics) && !surgery::can_use(s,surgery::clamp) && !surgery::can_use(s,surgery::splint) && !surgery::can_use(s,surgery::defibrillator),"tool availability");
    { auto awake=s; surgery::use(awake,surgery::scalpel,rng,false,99);
      side_check(awake.outcome==surgery::Outcome::died && awake.last.find("fully awake")!=std::string::npos,"stabbing an awake patient is fatal"); }
    { auto deep=s; deep.sleep=10; surgery::use(deep,surgery::anesthetic,rng,false,99);
      side_check(deep.outcome==surgery::Outcome::died,"anesthetic overdose"); }
    { auto blind=s; blind.vis=-20; side_check(surgery::can_use(blind,surgery::sponge) && !surgery::can_use(blind,surgery::scalpel),"only sponge when blind"); }
    { auto fail=s; fail.vis=-10; side_check(surgery::fail_chance(fail,surgery::scalpel,false)==35 && surgery::fail_chance(fail,surgery::sponge,true)==15,"skill fail chance"); }
    // Nose job: anesthetic, scalpel, Fix It, stitches.
    bool cured=false;
    for(uint32_t seed=1;seed<50 && !cured;++seed) {
        std::mt19937 r(seed);
        auto p=s;
        for(auto tool:{surgery::anesthetic,surgery::scalpel,surgery::fix_it,surgery::stitches}) {
            if(p.outcome!=surgery::Outcome::ongoing) break;
            surgery::use(p,tool,r,false,99);
        }
        cured=p.outcome==surgery::Outcome::cured && p.fix_stage==2 && p.incisions==0;
    }
    side_check(cured,"nose job can be cured");
    { auto u=s; u.illness=11; surgery::use(u,surgery::ultrasound,rng,false,99);
      side_check(u.scan && u.diagnosed() && u.last.find("serious trauma")!=std::string::npos,"ultrasound diagnosis"); }
    { auto h=s; h.heart_stop=3; surgery::update(h,rng); side_check(h.outcome==surgery::Outcome::died,"heart stopped too long"); }
    { auto b=s; b.blood=5; b.bleed=10; surgery::update(b,rng); side_check(b.outcome==surgery::Outcome::died && b.last.find("bled out")!=std::string::npos,"bleed out"); }
    { auto f=s; f.fever=-30; surgery::update(f,rng); side_check(f.fever==-15,"negative fever halves"); }
    gameplay::Inventory bag; bag.add(surgery::sponge,3);
    const auto d=surgery::dialog(s,"Surg-E",bag);
    side_check(d.find("add_button_with_icon|tool1258|Sponge|noflags|1258|3|")!=std::string::npos && d.find("end_dialog|surgery|||")!=std::string::npos
               && d.find("tool1296")==std::string::npos,"surgery dialog");
    int total=0; for(const auto& p:surgery::prizes) total+=p.second;
    side_check(total==25349,"prize weights total 25349");
    gameplay::Inventory cad; cad.add(surgery::caduceus,200);
    side_check(surgery::add_caduceus(cad) && cad.quantity(surgery::caduceus)==101 && cad.quantity(surgery::golden_caduceus)==1,"caduceus compaction");
}

static void side_test_fishing() {
    std::mt19937 rng(3);
    for(int i=0;i<200;++i) {
        auto c=fishing::choose(2914,2912,rng,1);
        const auto* f=fishing::fish(c.item);
        side_check(f && (f->mask&1) && f->min<=10,"worm catches only mask 0x01");
        side_check(c.weight>=1 && c.weight<=10,"worm max weight 10");
    }
    side_check(fishing::choose(1,2912,rng,1).item==846,"invalid bait falls back to 846");
    side_check(fishing::choose(3432,2912,rng,5).item==fishing::choose(3432,2912,rng,5).item,"catch of the day fixed per day");
    fishing::State f; f.bite=10000; f.rod=2912;
    side_check(fishing::in_window(f,11500) && !fishing::in_window(f,11501) && !fishing::in_window(f,9999),"bite window 1500 ms");
    f.rod=3008; side_check(fishing::in_window(f,13000),"E-Z Rod doubles the window");
    for(int i=0;i<100;++i) {
        const auto t=fishing::bite_time(0,3010,rng);
        side_check(t>=1500 && t<15000,"Licorice Rod halves the wait");
    }
}

static void side_test_laboratory() {
    auto world=side_test_world();
    world.foreground[2410]=912;
    std::tm clock{}; clock.tm_hour=12;
    gameplay::Result r;
    side_check(laboratory::matches(-1,1742) && laboratory::matches(-1,2702) && !laboratory::matches(-1,2684)
               && laboratory::matches(-2,2684) && laboratory::matches(-2,2694) && !laboratory::matches(-2,2685) && !laboratory::matches(-2,1742),
               "X* and CHEM* wildcards (LabRecipe::Matches)");
    auto mix=laboratory::process(world,r,10,24,clock);
    side_check(mix.bubble=="I need 3 ingredients!","needs three stacks");
    world.spawn_at(r,320,768,914,20); world.spawn_at(r,324,770,920,5); world.spawn_at(r,326,772,922,2);
    mix=laboratory::process(world,r,10,24,clock);
    // 1746x5 <- 914x10 + 920x2 + 922x1, multiplier 2.
    side_check(mix.output==1746 && mix.count==10 && mix.bubble=="SCIENCE!","fuel pack recipe");
    unsigned left920=0, out=0;
    for(const auto& [uid,d]:world.drops) { if(d.item==920) left920+=d.amount; if(d.item==1746) out+=d.amount; }
    side_check(left920==1 && out==10 && !std::any_of(world.drops.begin(),world.drops.end(),[](auto& d){ return d.second.item==914 || d.second.item==922; }),"ingredients consumed");
    world.spawn_at(r,330,770,2,1); world.spawn_at(r,331,770,4,1); world.spawn_at(r,332,770,10,1);
    world.drops.erase(std::find_if(world.drops.begin(),world.drops.end(),[](auto& d){ return d.second.item==920; }));
    world.drops.erase(std::find_if(world.drops.begin(),world.drops.end(),[](auto& d){ return d.second.item==1746; }));
    side_check(laboratory::process(world,r,10,24,clock).bubble=="Those items don't seem to combine!","no recipe");
}

#include "side_crafting_test.hpp"
static void side_self_test() {
    side_test_playmods();
    side_test_moderation();
    side_test_events();
    side_test_ratings();
    side_test_holidays();
    side_test_surgery();
    side_test_fishing();
    side_test_laboratory();
    crafting_self_test();
    more::self_test();
    std::cout<<"side-system self-test passed\n";
}
