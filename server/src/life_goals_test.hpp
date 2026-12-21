// SPDX-License-Identifier: MIT
#pragma once

// Offline checks for Life Goals, the Telephone pages, the consumables of
// consumable_effects.hpp, terraformer worlds and the version-4 player and
// version-3 world persistence.
inline void check_goal(bool ok,const char* what) {
    if(!ok) throw std::runtime_error(std::string("life goals: ")+what);
}
inline void life_goal_rules_test() {
    using namespace life_goals;
    check_goal(count==523 && goal(0).type==none && goal(1).type==none && goal(2).type==harvest_rarity
        && goal(2).amount==400,"goal_definitions rows in file order");
    check_goal(index_of(pack(300,1234))==300 && progress_of(pack(300,1234))==1234,"stat packing");
    std::vector<std::string> names(6000,"?");
    configure(names);
    // Every BRING goal needs its historical item name in the catalog.
    for(unsigned i=0;i<count;++i) if(goal(i).type==bring) check_goal(!usable[i],"renamed BRING goal excluded");
    std::mt19937 r{7};
    PlayerProgress p;
    check_goal(daily(p,10,r) && !daily(p,10,r),"once per day");
    std::set<unsigned> types;
    for(auto v:p.goals) {
        const auto& g=goal(index_of(v));
        check_goal(index_of(v)>=2 && g.min==0 && g.max==0 && progress_of(v)==0,"goal in the Awesomeness band");
        types.insert(g.type);
    }
    check_goal(types.size()==3,"three different goal types");
    // Unfinished goals carry over; complete and given-up slots are refilled.
    const auto kept=p.goals[1];
    p.goals[0]=complete; p.goals[2]=gave_up;
    check_goal(daily(p,11,r) && p.goals[1]==kept && index_of(p.goals[0])>=2 && index_of(p.goals[2])>=2,"daily reload");
    // Nothing fits: slot 1 (given up).
    PlayerProgress tight; tight.awesomeness=100;
    tight.goals={pack(2,0),pack(2,0),0};
    usable.assign(count,false);
    select(tight,2,r);
    check_goal(tight.goals[2]==gave_up,"no goal fits");
    configure(names);

    // EarnCrazyJimProgress.
    PlayerProgress e;
    e.goals={pack(28,0),pack(41,0),pack(2,0)}; // rows 28 SMASH 100, 41 SMASH_RARITY 1000, 2 HARVEST_RARITY 400
    check_goal(describe(goal(28))=="Smash 100 blocks" && describe(goal(41))=="Smash 1000 rarity of blocks"
        && describe(goal(2))=="Harvest 400 rarity from trees","descriptions");
    auto out=earn(e,smash,9);
    check_goal(out.lines.empty() && progress_of(e.goals[0])==9,"below 10%");
    out=earn(e,smash,1);
    check_goal(out.lines.size()==1 && out.lines[0]=="`9Life Goal \"`2Smash 100 blocks``\" is 10% complete!``","10% step");
    out=earn(e,smash,85);
    check_goal(out.lines.size()==1 && out.lines[0].find("is 95% complete!")!=std::string::npos,"jump to 95%");
    out=earn(e,smash,1);
    check_goal(out.lines.empty() && out.bubble.empty(),"no lines from 90%");
    out=earn(e,smash,10);
    check_goal(out.bubble=="`9Life Goal \"`2Smash 100 blocks``\" is complete! Go call Crazy Jim!``"
        && progress_of(e.goals[0])==106,"complete");
    out=earn(e,smash,1);
    check_goal(progress_of(e.goals[0])==106 && out.bubble.empty(),"finished goals stop counting");
    earn(e,smash_rarity,999);
    check_goal(progress_of(e.goals[1])==0,"rarity 999 is not counted");
    earn(e,harvest_rarity,30); earn(e,harvest_rarity,-50);
    check_goal(progress_of(e.goals[2])==0,"negative progress clamps at 0");

    // CrazyJimPrize and reward texts.
    const auto seed=prize(0,25), gem=prize(1,0), xp_prize=prize(2,3);
    check_goal(seed.name=="Seed" && seed.min==5 && seed.max==25 && gem.min==1 && gem.max==50
        && xp_prize.min==300 && xp_prize.max==300,"prize table");
    check_goal(money(1234567)=="1,234,567" && money(50)=="50","FloatToMoney");
}
inline void life_goal_dialog_test() {
    using namespace life_goals;
    Session s; s.name="Alice"; s.id=4;
    s.progress.awesomeness=7;
    s.progress.goals={complete,gave_up,pack(28,100)};
    const auto list=goals_list(s,86400+3600);
    check_goal(list.find("add_label_with_icon|small|Alice's Goals|left|982|")!=std::string::npos
        && list.find("add_smalltext|`9Awesomeness: 7%``|left|")!=std::string::npos
        && list.find("Completed Life Goals will reset in 23 hours|left|")!=std::string::npos
        && list.find("add_label_with_icon|small|`3Seed Goal:`` `2COMPLETE!``|left|3|")!=std::string::npos
        && list.find("add_label_with_icon|small|`3Gem Goal:`` `4GIVEN UP!``|left|112|")!=std::string::npos
        && list.find("`3Experience Goal:`` Smash 100 blocks `2(OK!)``")!=std::string::npos
        && list.find("end_dialog|goalslist||Back|")!=std::string::npos,"goals list");
    s.progress.goals={pack(28,3),pack(41,0),pack(2,400)};
    const auto page=goals_page(s,5,6);
    check_goal(page.find("embed_data|tilex|5\nembed_data|tiley|6\nembed_data|num|-4\n")!=std::string::npos
        && page.find("`3Seed Goal:`` Smash 100 blocks (3/100), for a random seed of rarity 1``|left|3|")!=std::string::npos
        && page.find("add_button_with_icon|giveup0|`$Give Up``|noflags|2628||")!=std::string::npos
        && page.find("add_button_with_icon|finish2|`$Turn In``|noflags|2322||")!=std::string::npos
        && page.find("`3Gem Goal:`` Smash 1000 rarity of blocks (0/1000), for 1-50 Gems``")!=std::string::npos
        && page.find("end_dialog|phonecall|Hang Up||")!=std::string::npos,"Crazy Jim goals page");
    check_goal(dial_page(1,2).find("add_text_input|dial|Phone #||5|\nend_dialog|phonecall|Hang Up|Dial|")!=std::string::npos
        && jim_page(1,2).find("add_button|chc1|Goals|noflags|0|0|")!=std::string::npos,"telephone pages");
    // Claiming: XP goal of level 0 gives 0*100 XP clamped to 1.
    std::mt19937 r{3};
    auto c=claim_rewards(s,2,r,{});
    check_goal(c.claimed && c.xp==0 && s.progress.goals[2]==complete && s.progress.awesomeness==8
        && c.body.find("You completed your Experience Goal for the day! Here, I'll give you `2")!=std::string::npos
        && c.body.find("You are now slightly more `9Awesome (8%)``")!=std::string::npos,"claim experience goal");
    check_goal(!claim_rewards(s,0,r,{}).claimed && s.progress.goals[0]==pack(28,3),"unfinished goal cannot be claimed");
    s.progress.goals[0]=pack(28,100);
    c=claim_rewards(s,0,r,{});
    check_goal(!c.claimed && s.progress.goals[0]==pack(28,100)
        && c.body.find("`4You don't have room to carry your prize!``")!=std::string::npos,"seed prize needs a seed");
    c=claim_rewards(s,0,r,{{5,1}});
    check_goal(c.claimed && c.seed==5 && c.seeds==1 && s.inventory.quantity(5)==1,"seed prize");
    s.progress.goals[1]=pack(41,1000); s.progress.awesomeness=100;
    c=claim_rewards(s,1,r,{});
    check_goal(c.claimed && c.gems>=1 && c.gems<=50 && s.progress.awesomeness==100
        && c.body.find("You are as `9Awesome`` as someone can be!")!=std::string::npos,"gem prize at full Awesomeness");
}
inline void consumable_effects_test() {
    using namespace consumable_effects;
    // Hair dye steps (SetIntWithTarget), shampoo and refusals.
    auto d=dye(0,3822,0x0000ffffu,true,true);
    check_goal(d.refusal.empty() && d.colour==0xefefffffu && d.line=="You dyed your hair!","red dye from white");
    d=dye(0xefefffffu,3828,0x000000ffu,true,true);
    check_goal(d.colour==0xcfcfdfffu,"black dye steps 0x20");
    check_goal(dye(0,3830,0xffffffffu,true,true).refusal=="Your hair is already clean!"
        && dye(0x0000ffffu,3822,0x0000ffffu,true,true).refusal=="Your hair is already that color!"
        && dye(0,3822,0x0000ffffu,false,true).refusal=="You don't have any hair!"
        && dye(0,3822,0x0000ffffu,true,false).refusal=="You'll make a huge mess if you do that outside the Bathtub!","dye refusals");
    check_goal(dye(0x0000ffffu,3830,0xffffffffu,true,true).line=="Your hair got cleaner!","shampoo");
    // Paint colours.
    check_goal(paint_of(3478)->flags==0x2000 && paint_of(3480)->flags==0x6000 && paint_of(3484)->flags==0xc000
        && paint_of(3488)->flags==0xa000 && paint_of(3490)->flags==0xe000 && paint_of(varnish)->flags==0
        && !paint_of(3494),"paint flags");
    auto packet=effect_packet(0xa8,16,48,0,float(0x0000ff00));
    check_goal(packet[4]==0x11 && packet[7]==0xa8 && wire::at32(packet.data()+0x24)==0x477f0000,"BroadcastEffect packet");
    // Blast types and dialog.
    check_goal(blast_type(830)==terraformer::beach && blast_type(1402)==terraformer::empty
        && blast_type(4774)==terraformer::jungle && blast_type(2)<0,"blast types");
    check_goal(blast_dialog(942).find("end_dialog|terraformer_reply|Cancel|`5Create!``|")!=std::string::npos
        && strip_colours("`2NEW`oWORLD")=="NEWWORLD","terraformer dialog");
    Session s;
    check_goal(blast_problem(s,942,"ANYWHERE")=="You don't actually have one of those!","need the blast");
    s.inventory.add(942,1); s.inventory.add(830,1);
    check_goal(blast_problem(s,942,"").find("no name")!=std::string::npos
        && blast_problem(s,942,std::string(25,'A'))=="That world name is too long!"
        && blast_problem(s,942,"ADMIN")=="To reduce confusion, that world name isn't allowed."
        && blast_problem(s,942,"MY WORLD")=="Sorry, a world name can't contain special characters or spaces."
        && blast_problem(s,942,"PORNO")=="Not a great world name, kids play this game!"
        && blast_problem(s,830,"BEACHY")=="Requires 100 Fireworks to launch!"
        && blast_problem(s,942,"SANDY")=="","blast name checks");
    // Birth Certificate name checks.
    s.grow_id="Alice"; s.account_id=1;
    check_goal(name_problem(s,"Al ice").find("spaces")!=std::string::npos
        && name_problem(s,"Alice")=="`4Oops!`` That's exactly the name you already have! Don't waste your Birth Certificate."
        && name_problem(s,"ab").find("between")!=std::string::npos
        && name_problem(s,"Bob!x").find("letters and numbers")!=std::string::npos
        && name_problem(s,"Roberta").empty(),"name change checks");
}
inline void terraformer_test() {
    gameplay::World w;
    w.item_actions.resize(12000);
    for(int type=0;type<=8;++type) {
        terraformer::make(w,terraformer::Type(type));
        size_t doors=0, door_at=0;
        for(size_t i=0;i<w.foreground.size();++i) if(w.foreground[i]==6) { ++doors; door_at=i; }
        check_goal(doors==1 && door_at+100<6000,"one main door per world type");
    }
    terraformer::make(w,terraformer::mars);
    check_goal(w.weather==7,"Mars weather");
}
inline void persistence_test() {
    int step=0;
    auto check=[&](bool ok) { ++step; if(!ok) throw std::runtime_error("persistence step "+std::to_string(step)); };
    // Player version 4 round trip.
    const auto root=std::filesystem::temp_directory_path() /
        ("persistence-test-"+std::to_string(std::chrono::steady_clock::now().time_since_epoch().count()));
    check(std::filesystem::create_directory(root));
    Session source; source.account_id=mock_auth_accounts().at("test1").id;
    auto& p=source.progress;
    p.achievements[3]=-2; p.achievements[7]=55;
    p.mods[0]={2,196,gameplay::World::clock_ms(),3600};
    p.daily_bits=0x801; p.daily_day=20000; p.gems_today=70; p.gems_spent=900;
    p.awesomeness=42; p.goals={life_goals::pack(28,17),1,0}; p.goals_day=20001; p.hair=0x0000ffff;
    player_store::save(root,source);
    Session target; target.account_id=source.account_id;
    check(player_store::load(root,target,5000));
    const auto& q=target.progress;
    check(q.achievements[3]==-2 && q.achievements[7]==55 && q.mods[0].mod==2 && q.mods[0].item==196
        && q.mods[0].duration>=3599 && q.mods[0].duration<=3600 && q.daily_bits==0x801 && q.daily_day==20000
        && q.gems_today==70 && q.gems_spent==900 && q.awesomeness==42 && q.goals[0]==life_goals::pack(28,17)
        && q.goals[1]==1 && q.goals_day==20001 && q.hair==0x0000ffff);
    std::filesystem::remove(player_store::file(root,source));

    // World version 3 extension round trip, and version 2 files still load.
    persistence::install();
    containers::Box box; box.item=656; box.stock=3; box.letters.push_back({9,"Bob","hi"});
    box.gifts.push_back({9,"Bob","note",2,5});
    containers::boxes["PERSIST"][42]=box;
    dialogs::door_passwords["PERSIST"][77]="OPEN";
    dialogs::race_options["PERSIST"][78]=3;
    gameplay::World source_world, restored;
    source_world.item_actions.resize(700); restored.item_actions.resize(700);
    world_store::Specials specials, output;
    auto bytes=world_store::encode(source_world,specials,10,20,"PERSIST");
    containers::boxes.erase("PERSIST"); dialogs::door_passwords.erase("PERSIST"); dialogs::race_options.erase("PERSIST");
    world_store::decode(bytes,restored,output,10,20,"PERSIST");
    const auto& back=containers::boxes.at("PERSIST").at(42);
    check(back.item==656 && back.stock==3 && back.letters.at(0).text=="hi" && back.gifts.at(0).count==5
        && dialogs::door_passwords.at("PERSIST").at(77)=="OPEN" && dialogs::race_options.at("PERSIST").at(78)==3);
    // A corrupt extension leaves the stored state alone.
    auto extension=persistence::write_world("PERSIST");
    extension.pop_back();
    bool refused=false;
    try { persistence::read_world("PERSIST",extension); } catch(const std::runtime_error&) { refused=true; }
    check(refused && containers::boxes.at("PERSIST").count(42));
    // Version 2: no extension field.
    auto legacy=world_store::encode(source_world,specials,10,20);
    legacy.resize(legacy.size()-8);                 // checksum and empty extension length
    legacy[2+7]=2;                                  // version after str16("GTWORLD")
    const auto legacy_sum=world_store::checksum(legacy);
    for(int i=0;i<4;++i) legacy.push_back(uint8_t(legacy_sum>>(8*i)));
    world_store::decode(legacy,restored,output,10,20,"PERSIST");
    check(!containers::boxes.count("PERSIST") && !dialogs::door_passwords.count("PERSIST"));
    world_store::extension_writer=nullptr; world_store::extension_reader=nullptr;

    // Social file: only persistent accounts are kept.
    const auto a=mock_auth_accounts().at("test1").id, b=mock_auth_accounts().at("test2").id;
    const auto saved_db=dialogs::friend_db;
    const auto saved_names=consumable_effects::renamed;
    dialogs::friend_db.clear(); consumable_effects::renamed.clear();
    auto& fa=dialogs::friend_db[a]; fa.name="One"; fa.friends={b,999999}; fa.notifications=false;
    dialogs::friend_db[999999].friends={a};
    consumable_effects::renamed[a]="Renamed";
    persistence::save_social(root);
    dialogs::friend_db.clear(); consumable_effects::renamed.clear();
    persistence::load_social(root);
    check(dialogs::friend_db.size()==1 && dialogs::friend_db.at(a).friends==std::set<uint32_t>{b}
        && !dialogs::friend_db.at(a).notifications && dialogs::friend_db.at(a).show_location
        && consumable_effects::renamed.at(a)=="Renamed");
    dialogs::friend_db=saved_db; consumable_effects::renamed=saved_names;
    std::filesystem::remove(persistence::social_file(root));
    std::filesystem::remove(root);
}
inline void life_goals_test() {
    life_goal_rules_test();
    life_goal_dialog_test();
    consumable_effects_test();
    terraformer_test();
    persistence_test();
}
