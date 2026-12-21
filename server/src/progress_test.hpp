// SPDX-License-Identifier: MIT
#pragma once

// Offline checks for timed playmods, consumables, store, achievements and the
// daily bonus, with synthetic catalog names.
inline void check_progress(bool ok,const char* what) {
    if(!ok) throw std::runtime_error(std::string("progress: ")+what);
}
inline void playmod_test() {
    using namespace playmod_manager;
    check_progress(time_left(0)=="None" && time_left(1800)=="30 mins" && time_left(3600)=="1 hour"
        && time_left(3661)=="1 hour, 1 min, 1 secs" && time_left(2*86400+5)=="2 days, 5 secs"
        && time_left(20)=="20 secs","IntToTimeSeconds format");
    std::vector<std::string> names(5000,"?");
    names[156]="Fairy Wings"; names[160]="Jetpack"; names[1762]="Soda Jetpack";
    names[496]="Air Robinsons"; names[592]="Tiny Horsie"; names[98]="Pickaxe";
    character_state::configure(names);
    const uint64_t t=1000000;
    Session s; s.id=5;
    auto c=add(s,196,2,0,t);
    check_progress(c.ok && c.state && c.skin && c.lines.size()==1 && c.lines[0]==
        "A `!blueberry`` slides down your throat! (`$Feelin' Blue`` mod added, `$1 hour`` left)"
        && c.sounds.at(0)=="audio/spray.wav","blueberry added line");
    check_progress(character_state::skin(s)==0xff0000ffu,"timed mod skin");
    // No stacking: the slot is reused and only the sound replays.
    c=add(s,196,2,0,t+5000);
    check_progress(c.ok && c.lines.empty() && c.sounds.size()==1 && used(s)==1,"no stacking");
    check_progress(expire(s,t+5000+3600000).lines.empty(),"not expired at start+duration");
    c=expire(s,t+5000+3600001);
    check_progress(c.lines.size()==1 && c.lines[0]==
        "The effects of the `!blueberry`` have worn off. (`$Feelin' Blue`` mod removed)" && used(s)==0
        && character_state::skin(s)==s.skin,"expiry removes the mod");
    // Mod 12 has no off message: the removal is silent.
    add(s,276,12,0,t);
    check_progress(expire(s,t+2000).lines.empty() && used(s)==0,"silent removal");
    // Food mods replace each other.
    add(s,1474,60,0,t);
    c=add(s,4592,175,0,t);
    check_progress(c.ok && !has(s,60) && has(s,175) && c.lines.size()==2,"food mods are exclusive");
    remove(s,175);
    // Pineapple Magic cannot be held twice.
    check_progress(add(s,2732,112,0,t).ok,"pineapple magic");
    c=add(s,2746,113,0,t);
    check_progress(!c.ok && c.bubble=="I already have Pineapple Magic!" && !has(s,113),"pineapple exclusivity");
    remove(s,112);
    // Timed stats merge with clothing: ON FIRE adds 120 speed.
    add(s,712,32,0,t);
    check_progress(character_state::stats(s).speed==370,"timed speed");
    remove(s,32);
    // High Jump counts once; other mods stack per item.
    s.clothing[0]=160; s.clothing[1]=1762; s.clothing[2]=496; s.clothing[3]=592;
    const auto st=character_state::stats(s);
    check_progress(st.gravity==700 && st.speed==370,"high jump once, speed stacks");
    // 12 slots: 4 worn + 8 timed. The 13th evicts the priority-5 mod with the
    // least time left; priority-0 mods are never evicted.
    for(uint16_t mod:{13,21,31,55}) check_progress(add(s,0,mod,0,t).ok,"priority 0 mods");
    check_progress(add(s,0,2,100,t).ok && add(s,0,26,50,t).ok && add(s,0,39,0,t).ok && add(s,0,40,0,t).ok,"fill slots");
    check_progress(used(s)==12,"12 slots used");
    c=add(s,0,8,0,t);
    check_progress(c.ok && !has(s,26) && has(s,2) && has(s,8) && used(s)==12,"KillWeakestSlot");
    // A newly worn item also takes a slot.
    s.clothing[4]=98;
    c=fit(s,t);
    check_progress(used(s)==12 && c.lines.size()==1,"wearing evicts a timed mod");
    s.progress.mods={};
    for(uint16_t mod:{13,21,31,55}) add(s,0,mod,0,t);
    s.clothing[5]=156; s.clothing[6]=156; s.clothing[7]=156; s.clothing[8]=156;
    check_progress(used(s)==13 && !add(s,0,2,0,t).ok,"only priority-0 mods: add fails");
    character_state::grants.clear();
}
inline void consumable_test() {
    std::vector<std::string> names(5000,"?");
    for(const auto& [id,name]:std::vector<std::pair<uint16_t,const char*>>{
            {196,"Blueberry"},{676,"Apple"},{274,"Freeze Wand"},{2000,"Dragon Bone"},{1998,"Skeletal Dragon Claw"},
            {752,"Flipping Coin"},{950,"Bread"},{384,"Valentine"},{278,"Curse Wand"},{782,"Antidote"},
            {4844,"Small War Balloon"},{228,"Grow Spray Fertilizer"},{276,"Fire Wand"},{1474,"Eggs Benedict"}})
        names[id]=name;
    names[2034]="Wrong Name";
    consumables::configure(names);
    check_progress(consumables::table.count(196) && !consumables::table.count(2034) && !consumables::table.count(4590),
                   "catalog name check");
    const uint64_t t=5000;
    Session user, other; user.id=1; other.id=2; user.name="Alice"; other.name="Bob";
    for(uint16_t id:{196,676,274,384,278,782,4844,752,950,228,276}) user.inventory.add(id,3);
    auto e=consumables::resolve(user,196,&other,t);
    check_progress(e.handled && e.consumed==1 && e.holder==&other && playmod_manager::has(other,2)
        && !playmod_manager::has(user,2),"blueberry on another player");
    check_progress(consumables::resolve(user,196,nullptr,t).refusal=="Click on a person to use this.","needs a person");
    check_progress(consumables::resolve(user,676,&other,t).refusal=="No sharing apples!","self-only refusal");
    e=consumables::resolve(user,676,&user,t);
    check_progress(e.consumed==1 && playmod_manager::has(user,29),"apple on yourself");
    check_progress(consumables::resolve(user,384,&user,t).refusal=="Use that on somebody else!","valentine on yourself");
    e=consumables::resolve(user,384,&other,t);
    check_progress(e.world_lines.size()==1 && e.world_lines[0]=="`4>> `#Alice`` is now `#Bob``'s valentine!``","valentine broadcast");
    e=consumables::resolve(user,278,&other,t);
    check_progress(e.kill && e.hell && playmod_manager::has(other,13),"curse wand kills and sends to HELL");
    check_progress(consumables::resolve(user,276,&other,t).kill,"fireball kills");
    e=consumables::resolve(user,2000,&user,t);
    check_progress(!e.consumed && e.refusal=="","missing item is refused");
    user.inventory.add(2000,5);
    e=consumables::resolve(user,2000,&user,t);
    check_progress(!e.consumed && e.refusal=="`6There aren't enough bones here to make anything. Get more!``","combine needs 20");
    user.inventory.add(2000,15);
    e=consumables::resolve(user,2000,&user,t);
    check_progress(e.consumed==20 && e.give==1998 && e.user_lines.at(0)=="`5ZAP! When stuck together, the bones come to life!``",
                   "combine makes the product");
    e=consumables::resolve(user,752,nullptr,t,1);
    check_progress(e.world_lines.at(0)=="Alice flipped a coin... HEADS!","flipping coin");
    e=consumables::resolve(user,950,&other,t);
    check_progress(e.consumed==1 && e.holder==&other && e.bubble==":D`#YUM!``","food");
    other.progress.mods={}; playmod_manager::add(other,764,34,0,t);
    e=consumables::resolve(user,782,&other,t);
    check_progress(!playmod_manager::has(other,34) && playmod_manager::has(other,36)
        && e.world_lines.at(0)=="Alice cured Bob","antidote cures");
    playmod_manager::add(user,0,195,0,t);
    check_progress(consumables::resolve(user,4844,&other,t).refusal=="You can't use that here.","wet thrower");
    playmod_manager::remove(user,195);
    e=consumables::resolve(user,4844,&other,t);
    check_progress(e.consumed==1 && playmod_manager::has(other,195),"war balloon hits");
    check_progress(!consumables::resolve(user,228,nullptr,t).handled,"grow spray stays in gameplay");
    consumables::table.clear();
}
inline void store_test() {
    wire::Items items;
    items.count=5000;
    items.names.assign(5000,"?");
    items.rarity.assign(5000,0); items.actions.assign(5000,0); items.clothing.assign(5000,255);
    items.flags.assign(5000,0); items.max_amount.assign(5000,200);
    for(const auto& [id,name]:std::vector<std::pair<uint16_t,const char*>>{
            {12,"Door"},{20,"Sign"},{202,"Small Lock"},{1486,"Growtoken"},{2218,"Mighty Snow Rod"},{242,"World Lock"}})
        items.names[id]=name;
    for(uint16_t id:{101,103,105,107}) { items.actions[id]=19; items.rarity[id]=5; }
    items.actions[109]=19; items.rarity[109]=15;
    store::configure(items);
    check_progress(store::backpack_cost(16)==100 && store::backpack_cost(26)==200 && store::backpack_cost(36)==500
        && store::backpack_cost(46)==1000 && store::backpack_cost(186)==29000,"GetGemCost");
    unsigned total=0;
    for(unsigned slots=16;slots<196;slots+=10) total+=store::backpack_cost(slots);
    check_progress(total==180300,"all backpack upgrades");
    check_progress(store::page_of("locks_menu")=="locks" && store::page_of("iap")=="main" && store::page_of("door_pack").empty(),
                   "GoToPage codes");
    size_t pick=0;
    auto random=[&](size_t n) { return pick++%n; };
    Session s; s.mock_gems=25;
    auto r=store::buy(s,*store::find("door_pack"),random);
    check_progress(r.ok && s.mock_gems==10 && s.inventory.quantity(12)==1 && s.inventory.quantity(20)==1
        && r.text=="You've purchased the `oDoor And Sign Hello Pack`` for `$15`` Gems.\nYou have `$10`` Gems left.\n\n`5Received: ``1 Door, 1 Sign"
        && r.sound=="audio/piano_nice.wav","door pack purchase");
    r=store::buy(s,*store::find("small_lock"),random);
    check_progress(!r.ok && r.text=="You can't afford a `oSmall Lock``!  You're `$40`` Gems short."
        && r.sound=="audio/bleep_fail.wav","can't afford");
    s.mock_gems=100000;
    for(uint16_t id=300;s.inventory.items.size()+2<16;++id) s.inventory.add(id,1);
    r=store::buy(s,*store::find("small_lock"),random);
    check_progress(!r.ok && r.text=="You'll need 1 slots free to buy that! You have 0 slots.","slots free");
    r=store::buy(s,*store::find("upgrade_backpack"),random);
    check_progress(r.ok && s.inventory.slots==26 && s.mock_gems==99900,"backpack upgrade");
    check_progress(store::price(*store::find("upgrade_backpack"),s)==200,"upgrade price grows");
    check_progress(store::buy(s,*store::find("small_lock"),random).ok,"room after upgrade");
    s.inventory.slots=196;
    check_progress(store::buy(s,*store::find("upgrade_backpack"),random).text
        =="Your backpack can't be expanded anymore or it will technically become a tent.","backpack maximum");
    check_progress(store::page(s,"locks").find("upgrade_backpack")==std::string::npos,"upgrade button hidden at maximum");
    s.inventory.slots=26;
    const auto locks=store::page(s,"locks");
    check_progress(locks.rfind("set_description_text|`2Locks And Stuff!``",0)==0
        && locks.find("add_tab_button|locks_menu|Locks And Stuff|interface/large/btn_shop2.rttex||1|1|")!=std::string::npos
        && locks.find("add_button|upgrade_backpack|an `0Upgrade Backpack`` (`w10 Slots``)|interface/large/store_buttons/store_buttons.rttex|")
           !=std::string::npos && locks.find("|0|1|200|0|")!=std::string::npos,"locks page records");
    // Growtoken prices.
    r=store::buy(s,*store::find("snow_rod"),random);
    check_progress(!r.ok && r.text=="You can't afford `oMighty Snow Rod``!  You're `$30`` Growtokens short.","token shortfall");
    s.inventory.add(1486,30);
    const auto gems=s.mock_gems;
    r=store::buy(s,*store::find("snow_rod"),random);
    check_progress(r.ok && !s.inventory.quantity(1486) && s.inventory.quantity(2218)==1 && s.mock_gems==gems
        && r.text.find("Growtokens left.")!=std::string::npos,"token purchase");
    // Random seed pack: 4 seeds of rarity 2-12 and 1 of rarity 13-21.
    s.inventory.slots=196;
    r=store::buy(s,*store::find("5seed"),random);
    check_progress(r.ok && s.inventory.quantity(109)==1 && s.inventory.quantity(101)+s.inventory.quantity(103)
        +s.inventory.quantity(105)+s.inventory.quantity(107)==4,"random seed pack rarity ranges");
    check_progress(store::find("valentines") && store::find("gems_bag") && store::find("gems_bag")->usd_cents==99,
                   "holiday assortments and mock IAP kept");
    const auto season=holidays::legacy;
    holidays::legacy=0;
    check_progress(!store::on_sale(*store::find("valentines")),"no Valentine's pack out of season");
    holidays::legacy=1;
    check_progress(store::on_sale(*store::find("valentines")),"Valentine's pack in season");
    holidays::legacy=season;
}
inline void achievement_test() {
    PlayerProgress p;
    check_progress(achievements::event(p,achievements::smashed,99).empty(),"progress below goal");
    auto got=achievements::event(p,achievements::smashed,1);
    check_progress(got.size()==1 && got[0]==6 && p.achievements[6]==achievements::earned && p.achievements[7]==100,
                   "Demolition at 100 blocks");
    check_progress(achievements::event(p,achievements::gem_balance,999).empty()
        && achievements::event(p,achievements::gem_balance,500).empty() && p.achievements[9]==999,"max credit keeps the highest");
    got=achievements::event(p,achievements::gem_balance,25000);
    check_progress(got.size()==2 && got[0]==9 && got[1]==10,"Packrat and Hoarder together");
    check_progress(achievements::event(p,achievements::gem_balance,30000).empty(),"earned once");
    got=achievements::event(p,achievements::backpack,26);
    check_progress(got.size()==1 && got[0]==21,"Embiggened at 26 slots");
    check_progress(store_data::achievements[28].prize==1400 && std::string(store_data::achievements[28].name)=="Long Time Fan",
                   "prize table");
}
inline void daily_bonus_test() {
    Session s; s.name="Alice";
    std::vector<std::string> lines;
    check_progress(!daily_bonus::earn(s,0,lines,100) && daily_bonus::dialog(s,8640000)
        .find("add_textbox|Complete 5 Life Goals and reach Level 5 to unlock Daily Bonuses!|left|")!=std::string::npos,
        "locked below requirement");
    s.level=10; s.progress.awesomeness=10;
    check_progress(daily_bonus::on_gems(s,99,lines,100)==0 && daily_bonus::on_gems(s,1,lines,100)==10
        && lines.at(0)=="`8Daily Gem Bonus Complete!``" && lines.at(1)=="`8Bonus:`` `w10 bonus Gems``","gem bonus");
    check_progress(daily_bonus::on_gems(s,100,lines,100)==0,"once per day");
    check_progress(daily_bonus::earn(s,0,lines,101),"resets the next day");
    const auto text=daily_bonus::dialog(s,101*86400+3600);
    check_progress(text.find("add_checkbox|dud_checkbox|`8Gem Bonus``: `2COMPLETE!``|1|")!=std::string::npos
        && text.find("add_checkbox|dud_checkbox|`8Fish Bonus``: Double fish for your first catch when Fishing.|0|")!=std::string::npos
        && text.find("Raise your Awesomeness and Level both to 15 for a new Daily Bonus!")!=std::string::npos
        && text.find("Daily Bonuses will reset in 23 hours.")!=std::string::npos,"bonus list dialog");
    s.level=65; s.progress.awesomeness=65; lines.clear();
    for(unsigned i=1;i<10;++i) check_progress(daily_bonus::earn(s,i,lines,101),"earn bonuses");
    check_progress(s.progress.daily_bits==0x3ff && s.inventory.quantity(1486)==0,"ten bonuses earned");
    lines.clear();
    check_progress(daily_bonus::earn(s,10,lines,101) && (s.progress.daily_bits>>12)==1 && s.inventory.quantity(1486)==2
        && lines.back()=="`8Ultimate Bonus:`` `22 Growtokens!!``","Mega Bonus with the 11th other");
}
inline void progress_test() {
    playmod_test();
    consumable_test();
    store_test();
    achievement_test();
    daily_bonus_test();
}
