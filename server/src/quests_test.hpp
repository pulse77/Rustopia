// SPDX-License-Identifier: MIT
#pragma once

// Offline checks for Crazy Jim's Daily, Epic and Biweekly quests (quests.hpp)
// and their version-5 player persistence.
inline void check_quest(bool ok,const char* what) {
    if(!ok) throw std::runtime_error(std::string("quests: ")+what);
}
inline quests::Catalog quest_catalog() {
    // 40 synthetic items: even ids blocks, odd ids their seeds (action 19);
    // every seed has a splice recipe so its block is a valid pick.
    quests::Catalog c;
    const size_t n=40;
    c.flags.assign(n,0); c.rarity.assign(n,0); c.actions.assign(n,0); c.ingredients.assign(n,{0,0}); c.names.assign(n,"");
    for(size_t i=0;i<n;++i) {
        c.names[i]="Item"+std::to_string(i);
        if(i%2) { c.actions[i]=19; c.ingredients[i]={2,4}; c.rarity[i]=c.rarity[i-1]; }
        else c.rarity[i]=uint16_t(i<20?10:60);
    }
    return c;
}
inline void quest_random_test() {
    using namespace quests;
    // CRandom is MT19937 with 69069 seeding: 4357 is the classic default seed.
    CRandom r; r.seed(4357);
    check_quest(r.next()==3510405877u && r.next()==4290933890u,"MT19937 4357");
    CRandom unseeded;
    check_quest(unseeded.next()==3510405877u,"unseeded CRandom uses 4357");
    r.seed(12*49+21+2026*381);
    check_quest(r.next()==1763125328u && r.next()==2502917419u && r.next()==3574931368u,"date seed");
    CRandom same; same.seed(1);
    check_quest(same.range(3,3)==3,"empty range");
    for(int i=0;i<200;++i) { const int v=same.range(-5,5); check_quest(v>=-5 && v<5,"RandomRange [a,b)"); }
}
inline void quest_daily_test() {
    using namespace quests;
    auto c=quest_catalog();
    // IsValidItem: fixed exclusions, seeds, rarity 999, missing recipe, flags.
    check_quest(!valid_item(c,0) && !valid_item(c,1) && !valid_item(c,6) && !valid_item(c,18) && !valid_item(c,32)
        && valid_item(c,2) && valid_item(c,3) && valid_item(c,10) && valid_item(c,11),"id exclusions");
    auto d=c; d.rarity[10]=999;
    check_quest(!valid_item(d,10),"rarity 999");
    d=c; d.ingredients[11]={0,4};
    check_quest(!valid_item(d,10),"block whose seed has no recipe");
    d=c; d.ingredients[11]={611,4};
    check_quest(!valid_item(d,10) && !valid_item(d,11),"recipe with an excluded ingredient");
    d=c; d.flags[10]=0x4;
    check_quest(!valid_item(d,11) && valid_item(d,10),"seedless block refuses its seed");
    d=c; d.actions[10]=20;
    check_quest(!valid_item(d,11),"clothing seed");
    for(uint16_t f:{uint16_t(0x4000),uint16_t(0x100),uint16_t(0x400)}) {
        d=c; d.flags[12]=f;
        check_quest(!valid_item(d,12) && !valid_item(d,13),"refused flags (seed checks its block)");
    }
    // GetRandomItemInRarityRange: within the band or 16.
    CRandom r; r.seed(9);
    for(int i=0;i<50;++i) { const int id=random_item(c,2,30,r); check_quest(id>=2 && id<20 && valid_item(c,id),"low band"); }
    for(int i=0;i<50;++i) { const int id=random_item(c,31,100,r); check_quest(id>=20 && id<39 && valid_item(c,id),"high band"); }
    check_quest(random_item(c,500,600,r)==16,"nothing fits");
    // DailyQuestInfo: deterministic per date; count (100-60)*32/70 + [-5,5) clamped to 1..40.
    const auto a=daily_info(12,21,2026,c), b=daily_info(12,21,2026,c);
    check_quest(a.first==b.first && a.second==b.second && a.count==b.count,"same day, same quest");
    check_quest(c.rarity[size_t(a.first)]==10 && c.rarity[size_t(a.second)]==60 && a.count>=13 && a.count<=22,"daily rows");
    bool differs=false;
    for(int day=1;day<=28 && !differs;++day) {
        const auto o=daily_info(12,day,2026,c);
        differs=o.first!=a.first || o.second!=a.second || o.count!=a.count;
    }
    check_quest(differs,"the quest changes with the date");

    // Page text and the turn-in (GenerateDailyQuestPage, HandleCallClick).
    catalog()=c; renamed().clear();
    Daily q; q.first=4; q.second=24; q.count=7;
    Session s;
    auto page=daily_text(s,q,false);
    check_quest(page.body.find("add_label_with_icon|small|`2200 Item4|left|4|\nadd_smalltext|and|left|\n"
        "add_label_with_icon|small|`27 Item24|left|24|\n")!=std::string::npos
        && page.body.find("add_smalltext|`6(You have 0 Item4 and 0 Item24)``|left|\n")!=std::string::npos
        && page.body.find("turnin")==std::string::npos
        && page.console=="The Daily Quest requires 200 Item4 and 7 Item24.","daily page");
    check_quest(daily_text(s,q,true).body=="add_textbox|You've already completed my Daily Quest for today! Call me back after midnight to hear about my next cravings.|left|\n"
        && daily_text(s,q,true).console.empty(),"daily done page");
    auto t=daily_turn_in(s,q,100);
    check_quest(!t.paid && t.bubble.empty() && s.progress.quests.daily_done_day!=100,"not enough items");
    s.inventory.add(4,200); s.inventory.add(24,9);
    check_quest(daily_text(s,q,false).body.find("add_button|turnin|Turn in items|noflags|0|0|\n")!=std::string::npos,"turn-in button");
    t=daily_turn_in(s,q,100);
    check_quest(t.paid && s.inventory.quantity(4)==0 && s.inventory.quantity(24)==2 && s.inventory.quantity(growtoken)==1
        && t.bubble=="Thanks, pardner! Have a `2Growtoken``!"
        && t.console=="[`6You jammed 200 Item4 and 7 Item24 into the phone, and a `2Growtoken`` popped out!``]"
        && daily_done(s,100),"turn in");
    s.inventory.add(4,200); s.inventory.add(24,9);
    check_quest(daily_turn_in(s,q,100).bubble=="You've already done today's Quest!" && s.inventory.quantity(4)==200,"once per day");
    check_quest(!daily_done(s,101),"next day");
    s.inventory.add(growtoken,199);
    check_quest(daily_turn_in(s,q,101).bubble=="I can't carry another Growtoken!","no room for the token");
}
inline void quest_epic_test() {
    using namespace quests;
    check_quest(epic_quest_text(1)=="Catch a Perfect Stonefish" && epic_quest_text(32)=="Complete all achievements"
        && epic_quest_text(0)=="???" && epic_quest_text(33)=="???","epic texts");
    QuestState q;
    auto page=epic_text_page(0);
    check_quest(page.find("add_textbox|Epic Quests:|left|\n")!=std::string::npos
        && page.find("Completed:")==std::string::npos
        && page.find("add_label_with_icon|small|`3Sew a Wool Scarf``|left|482|\n")!=std::string::npos
        && page.find("add_url_button|urlstuff|`2Rules & Regulations``|noflags|http://growtopiagame.com/epicquests.php|Open the Rules webpage in your browser?|0|0|\n")!=std::string::npos,
        "epic page, nothing done");
    check_quest(credit(q,2) && !credit(q,2) && !credit(q,0) && !credit(q,33) && q.epic==2,"credit once");
    page=epic_text_page(q.epic);
    check_quest(page.find("add_textbox|Uncompleted:|left|\n")!=std::string::npos
        && page.find("add_textbox|Completed:|left|\nadd_label_with_icon|small|`9Sew a Wool Scarf``|left|3764|\n")!=std::string::npos
        && page.find("`3Sew a Wool Scarf")==std::string::npos,"epic page, one done");
    // RetroactiveEpicQuests: rings, Golden Pickaxe, three Legendary items, achievements.
    std::vector<std::string> names(6000,"");
    for(const auto& n:named) names[n.id]=n.name;
    catalog().names=names; renamed().clear();
    Session s;
    check_quest(retroactive_due(s).empty(),"nothing held");
    for(uint16_t id:{1874,1876,1904,1932,1986,1996,2970}) s.inventory.add(id,1);
    s.inventory.add(1438,1); s.inventory.add(2592,1); s.inventory.add(1782,1);
    check_quest(retroactive_due(s)==std::vector<int>{16},"seven rings, two legendary");
    s.inventory.add(3174,1); s.inventory.add(1784,1);
    s.progress.achievements[70]=achievements::earned;
    check_quest((retroactive_due(s)==std::vector<int>{24,29,16,31}),"rings, legendary, Growtopian Of The Year");
    for(auto& a:s.progress.achievements) a=achievements::earned;
    check_quest(retroactive_due(s).back()==32,"all achievements");
    names[1438]="Renamed";
    renamed().clear();
    for(const auto& n:named) if(names[n.id]!=n.name) renamed().insert(n.id);
    auto due=retroactive_due(s);
    check_quest(std::find(due.begin(),due.end(),16)==due.end(),"renamed catalog item is ignored");
}
inline void quest_weekly_test() {
    using namespace quests;
    // Period boundaries: (time + 3 days) / 14 days.
    check_quest(period(0)==0 && period(weekly_duration-weekly_offset-1)==0 && period(weekly_duration-weekly_offset)==1
        && reset_in(0)==uint32_t(weekly_duration-weekly_offset),"period");
    check_quest(weekly_size(0)==6 && weekly_size(1)==12 && weekly_size(2)==21,"weekly tables");
    std::mt19937 r{5};
    QuestState q;
    for(int i=0;i<50;++i) {
        q.weekly={0,99,0};
        load_weekly(q,r);
        for(unsigned slot=0;slot<3;++slot)
            check_quest((q.weekly[slot]&0x1fff)>=1 && (q.weekly[slot]&0x1fff)<weekly_size(slot),"RandomRange(1,n)");
    }
    q.weekly={6,12,13}; // index == size is kept; GetCrazyJimWeeklyGoal turns it into row 0
    load_weekly(q,r);
    check_quest(q.weekly[0]==6 && weekly_goal(6,0).type==weekly_goal(0,0).type,"index equal to size kept");

    const int64_t now=int64_t(weekly_duration)*100;
    Session s;
    // Slots: XP 2000, Fishing 200, Crystal 5.
    s.progress.quests.weekly_period=period(now)-1;
    s.progress.quests.weekly_done=true;
    s.progress.quests.weekly={5,6,11};
    auto page=weekly_text(s,now,r);
    check_quest(s.progress.quests.weekly_period==period(now) && !s.progress.quests.weekly_done,"new period resets");
    s.progress.quests.weekly={5,6,11};
    check_quest(weekly_earn(s.progress.quests,8,100,now-weekly_duration).lines.empty()
        && s.progress.quests.weekly[0]==5,"progress needs the current period");
    auto e=weekly_earn(s.progress.quests,8,200,now);
    check_quest(e.lines.size()==1 && e.lines[0]=="`9Biweekly Goal \"`2"+life_goals::describe(weekly_goal(5,0))+"``\" is 10% complete!``"
        && (s.progress.quests.weekly[0]>>13)==200,"10% step");
    e=weekly_earn(s.progress.quests,8,1800,now);
    check_quest(e.bubble=="`9Biweekly Goal \"`2"+life_goals::describe(weekly_goal(5,0))+"``\" is complete! Go call Crazy Jim!``","complete");
    weekly_earn(s.progress.quests,14,200,now);
    weekly_earn(s.progress.quests,13,4,now);
    page=weekly_text(s,now,r);
    check_quest(page.find("`2(OK!)``")!=std::string::npos && page.find(" (4/5)|left|\n")!=std::string::npos
        && page.find("completegoals")==std::string::npos
        && page.find("add_textbox|Biweekly Soul Quests will reset in ")!=std::string::npos,"weekly page in progress");
    check_quest(!weekly_complete(s,now),"unfinished goals refused");
    weekly_earn(s.progress.quests,13,1,now);
    page=weekly_text(s,now,r);
    check_quest(page.find("add_button|completegoals|Finish Goals|noflags|0|0|\n")!=std::string::npos,"finish button");
    catalog().names.assign(6000,""); catalog().names[soul_stone]="Soul Stone"; renamed().clear();
    check_quest(weekly_complete(s,now) && s.inventory.quantity(soul_stone)==1 && s.progress.quests.weekly_done,"claim");
    check_quest(!weekly_complete(s,now) && s.inventory.quantity(soul_stone)==1,"claim once");
    check_quest(weekly_text(s,now,r).rfind("add_textbox|You've already completed my Biweekly Soul Quests! Call me back soon.|left|\n",0)==0,
        "done page");
    // A full Soul Stone stack hides the button.
    Session full;
    full.progress.quests.weekly_period=period(now);
    full.progress.quests.weekly={2,3,1}; // plant rarity 2000, surgery 8, tokens 3
    full.progress.quests.weekly[0]|=2000u<<13; full.progress.quests.weekly[1]|=8u<<13; full.progress.quests.weekly[2]|=3u<<13;
    full.inventory.add(soul_stone,200);
    check_quest(weekly_text(full,now,r).find("you're already carrying the maximum amount of soul stones")!=std::string::npos,"max soul stones");
    // Rarity 999 does not count for rarity goals.
    QuestState rarity; rarity.weekly_period=period(now); rarity.weekly={2,0,0};
    weekly_earn(rarity,4,999,now);
    check_quest((rarity.weekly[0]>>13)==0,"rarity 999");
}
inline void quest_persistence_test() {
    const auto root=std::filesystem::temp_directory_path() /
        ("quests-test-"+std::to_string(std::chrono::steady_clock::now().time_since_epoch().count()));
    check_quest(std::filesystem::create_directory(root),"temp directory");
    Session source; source.account_id=mock_auth_accounts().at("test1").id;
    auto& q=source.progress.quests;
    q.epic=0x80000003u; q.daily_done_day=20441; q.weekly_period=1460; q.weekly={5|(17u<<13),6,11}; q.weekly_done=true;
    player_store::save(root,source);
    Session target; target.account_id=source.account_id;
    check_quest(player_store::load(root,target,5000),"load");
    const auto& b=target.progress.quests;
    check_quest(b.epic==q.epic && b.daily_done_day==20441 && b.weekly_period==1460 && b.weekly==q.weekly && b.weekly_done,
        "version 5 round trip");
    std::filesystem::remove(player_store::file(root,source));
    std::filesystem::remove(root);
}
inline void quests_test() {
    const auto saved=quests::catalog();
    const auto saved_renamed=quests::renamed();
    quest_random_test();
    quest_daily_test();
    quest_epic_test();
    quest_weekly_test();
    quest_persistence_test();
    quests::catalog()=saved;
    quests::renamed()=saved_renamed;
}
