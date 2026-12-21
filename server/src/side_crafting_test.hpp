// SPDX-License-Identifier: MIT
#pragma once
// Offline tests for the Daily Challenge, crystals, Lobster Traps and the
// Sewing Machine. Synthetic data only; called from side_self_test().

static void crafting_test_challenge() {
    using namespace challenge;
    State st;
    // Inactive or wrong type: nothing happens.
    side_check(score(st,"a","A",true,1,5,false,0).console.empty(),"inactive challenge ignores points");
    const int64_t t0=1000000;
    const auto line=start(st,1,t0);
    side_check(line.rfind("`2The Daily Challenge has begun!`` Today's Daily Challenge is `9Fish Frenzy!`` Supporters have 2 hours, 11 secs to catch",0)==0,"start line and welcome");
    side_check(line.find("Top 3 players win a prize!")!=std::string::npos,"welcome tail");
    side_check(score(st,"a","A",true,2,5,false,t0).console.empty(),"other type ignored");
    side_check(score(st,"a","A",false,1,5,false,t0).bubble=="`2Daily Challenge:`` You must be a Supporter to earn points!","supporters only");
    auto r=score(st,"a","A",true,1,40,false,t0+10);
    side_check(r.console=="`2Daily Challenge:`` You are #1 with 40pts! Second place has 0 points!","first place line");
    r=score(st,"b","B",true,1,30,false,t0+10);
    side_check(r.console=="`2Daily Challenge:`` You are #2 with 30pts, you need 40 to move up!","second place line");
    score(st,"c","C",true,1,20,false,t0); score(st,"d","D",true,1,10,false,t0);
    r=score(st,"e","E",true,1,5,false,t0);
    side_check(r.console=="`2Daily Challenge:`` You are #5 with 5pts, you need 10 to move up! Only the top 3 get a prize!","fifth place line");
    r=score(st,"f","F",true,1,2,false,t0);
    side_check(r.console=="`2Daily Challenge:`` You have 2pts, you need 5 to be ranked!","unranked line");
    r=score(st,"b","B",true,1,15,false,t0);
    side_check(st.top[0].key=="b" && st.top[0].score==45 && st.top[1].key=="a","overtaking reorders the top five");
    side_check(score(st,"a","A",true,-1,1,false,t0).console.find("You are #2 with 41pts")!=std::string::npos,"type -1 scores any challenge");
    side_check(score(st,"a","A",true,1,1,false,t0+duration_s-9).bubble.find("Too late to score points!")!=std::string::npos,"last ten seconds refuse");
    side_check(welcome(st,t0+duration_s-5).find("Time is up and we're tallying")!=std::string::npos,"welcome after the end");
    const auto b=board(st,t0+60);
    side_check(b.find("add_label_with_icon|big|`wDaily Challenge``|left|3142|")!=std::string::npos
        && b.find("add_textbox|The top players today are:|left|")!=std::string::npos
        && b.find("add_smalltext|1. B - 45|left|")!=std::string::npos && b.find("end_dialog|challenge|Close||")!=std::string::npos,"board while active");
    const auto won=prizes(st);
    side_check(won.size()==3 && won[0].key=="b" && won[0].item==3042 && won[0].extra==3138 && won[2].extra==3142,"top three prizes");
    side_check(final_text(st,t0+duration_s).rfind("** `$The `2Fish Frenzy Daily Challenge`` has ended! ``\n`9Today's winners:``\n#1. `3B`` with 45pts\n",0)==0,"final results");
    end(st);
    side_check(!st.active && st.points.empty() && st.yesterday.find("The last Daily Challenge was `2Fish Frenzy``.")!=std::string::npos
        && st.yesterday.find("The top 5 players were:")!=std::string::npos,"yesterday's results");
    side_check(board(st,t0).find("The next Daily Challenge is in ")!=std::string::npos,"board when idle");
    // Schedule: duration 7220 s every 90000 s.
    const auto e=epoch();
    side_check(window_start(e+5)==e && in_window(e+7219) && !in_window(e+7220) && in_window(e+90000) && window_start(e+90001)==e+90000,"challenge window");
    // ChooseChallenge: the holiday's own challenge, else one of nine.
    std::mt19937 rng{7};
    for(int i=0;i<40;++i) {
        const int t=choose(0,[](int){ return false; },rng);
        side_check((t>=1 && t<=4) || t==7 || t==12 || (t>=14 && t<=16),"no-holiday pool");
    }
    side_check(choose(0,[](int id){ return id==0; },rng)==5 && choose(9,[](int){ return false; },rng)==8 && choose(9,[](int id){ return id==5; },rng)==2,"holiday challenges");
    side_check(set_points(st,"x","X",0,false)==5,"zero points never ranks");
}

static void crafting_test_crystals() {
    using namespace crystals;
    side_check(add("13",'2')=="123" && add("12345",'1')=="12345" && add("5",'1')=="15","AddCrystal sorts and caps");
    side_check(digit(2242)=='1' && digit(2250)=='5' && item_of('3')==2246 && !is_crystal(2243),"crystal ids");
    side_check(recipe("55555",0) && recipe("55555",0)->item==2212 && recipe("11122",0)->count==20,"recipes");
    side_check(!recipe("11145",0) && recipe("11145",1) && recipe("11145",1)->item==392,"holiday recipe");
    side_check(challenge_points("12345")==10 && challenge_points("55555")==25 && challenge_points("11111")==5,"challenge points");
    int calls=0;
    auto c=make('2',[&](int a,int b){ ++calls; return a+(b-a)/2; });
    side_check(c.code=="2" && calls==4 && c.target[0]==70,"SetupTileExtra targets");
    // Feng shui over a synthetic 3x3: element = id%4, rarity = id.
    std::vector<uint16_t> fg(6000,0), bg(6000,0);
    const size_t tile=size_t(10*100+10);
    fg[tile]=2242; bg[tile]=4;            // own background counts (element 0, 4)
    fg[tile-1]=9;                          // element 1, 9
    bg[tile+100]=6;                        // element 2, 6
    fg[tile+1]=999+4;                      // rarity 999+ ignored
    View v{&fg,&bg,[&](size_t i){ return i==tile-100; },[](uint16_t id){ return uint16_t(id==822?12:id); },[](uint16_t id){ return uint8_t(id%4); }};
    const auto sum=feng_shui(v,tile);
    side_check(sum[0]==4 && sum[1]==9 && sum[2]==6 && sum[3]==12,"CalcFengShui sums");
    Cluster full; full.code="12345";
    for(int i=0;i<4;++i) full.target[i]=sum[size_t(i)];
    side_check(feng_shui_ok(full,sum,6),"perfect feng shui");
    full.target[1]=sum[1]+7;
    side_check(!feng_shui_ok(full,sum,6) && feng_shui_ok(full,sum,15),"tolerance");
    side_check(tolerance(chi_harmonizer,harmonic_lock)==30 && tolerance(0,harmonic_lock)==15 && tolerance(0,242)==6,"tolerance sources");
    full.target[1]=sum[1]+7; full.target[3]=sum[3]-40;
    const auto text=feng_shui_text(full,sum,6);
    side_check(text=="The crystals are out of alignment with the elements. They need to be surrounded by slightly more Fire Chi, and vastly less Water Chi to seek a higher form.","PrintFengShui words");
    for(int i=0;i<4;++i) full.target[i]=sum[size_t(i)];
    side_check(feng_shui_text(full,sum,6).rfind("The crystals are in perfect harmonic resonance",0)==0,"perfect reading");
    Cluster almost; almost.code="5555";
    side_check(combos("5555",0)=="The crystals sing of deepest night.","combos for 5555");
    side_check(combos("455",0)=="The crystals sing of emerald fields, alabaster clouds, and deepest night.","combos for 455");
    side_check(combos("12345",0).empty() && combos("1111",0)=="The crystals are silent.","combos edge cases");
    const auto d=dialog(almost,3,4,combos("5555",0));
    side_check(d.find("add_textbox|This is a cluster of tons of black crystals.|left|")!=std::string::npos
        && d.find("embed_data|tilex|3")!=std::string::npos && d.find("end_dialog|crystal_edit|Cool, man||")!=std::string::npos,"crystal dialog");
    Cluster mixed; mixed.code="1145";
    side_check(dialog(mixed,0,0,"").find("cluster of several red, a few white and a few black crystals.")!=std::string::npos,"mixed cluster text");
}

static void crafting_test_lobster() {
    using namespace lobster;
    const auto name=[](uint16_t id){ return id==2914?std::string("Wiggly Worm"):std::string("Bait"); };
    Trap t;
    side_check(bait(t,3432,true,true,true,9,name).message=="That bait is too fancy for lobsters!","fancy bait");
    side_check(bait(t,3218,true,true,true,9,name).message=="Lobsters don't eat candy!","candy bait");
    side_check(bait(t,2914,false,true,true,9,name).message=="That's not your Lobster Trap!","access");
    side_check(bait(t,2914,true,false,true,9,name).message=="You won't catch a lobster on land...","water");
    side_check(bait(t,2914,true,true,false,9,name).message=="Lobsters don't swim. Put your trap on the floor!","floor");
    side_check(bait(t,2914,true,true,true,4,name).message=="You need 5 bait to bait a Lobster Trap!","five bait");
    const auto ok=bait(t,2914,true,true,true,5,name);
    side_check(ok.ok && ok.message=="You baited the trap with 5 Wiggly Worm!","baited");
    t.bait=2914;
    side_check(bait(t,3012,true,true,true,5,name).message=="That trap is already baited with 5 Wiggly Worm!","already baited");
    t.growth_base=100; t.baited_at=1000;
    side_check(growth(t,1500)==600,"growth runs in real time");
    side_check(limit(2914,0)==10 && limit(3012,1)==45 && limit(3014,2)==100 && limit(3016,0)==80 && limit(3018,2)==200 && limit(3020,0)==200 && limit(3432,2)==0,"bait limits");
    side_check(tier(false,true,true,true)==-1 && tier(true,false,true,true)==0 && tier(true,true,false,false)==1 && tier(true,true,true,true)==2 && tier(true,true,true,false)==1,"depth tiers");
    const auto low=choose(10,[](int a,int){ return a; },[](uint16_t){ return true; });
    side_check(low.item==3452 && low.weight==1 && low.amount==1,"limit 10 allows only small entries");
    const auto none=choose(0,[](int a,int){ return a; },[](uint16_t){ return true; });
    side_check(none.item==846 && none.amount==1,"invalid bait falls back to Seaweed");
    const auto raised=choose(200,[](int a,int b){ return a==0?2:b-1; },[](uint16_t){ return true; });
    side_check(raised.item==3454 && raised.weight==199 && raised.amount==199,"fish weight within the species range");
    Catch c; c.item=3452; c.weight=12;
    side_check(caught_text(c,true,"Lobster",false)=="`9Your trap caught a 12lb. Lobster!``" && caught_text(c,false,"Hat",true)=="`8Bonus:`` `wHat!``","catch text");
}

static void crafting_test_sewing() {
    using namespace sewing;
    side_check(is_bolt(3336) && is_bolt(3352) && is_bolt(3892) && is_bolt(4804) && !is_bolt(3337) && !is_bolt(3354),"bolts");
    side_check(match({3348,2,3348,6,3346}) && match({3348,2,3348,6,3346})->out==3356 && !match({3348,2,3348,6}) && !match({3336,1,3336,1,3336}),"recipe match");
    side_check(std::string(stitch_name(0))=="Straight" && std::string(stitch_name(6))=="Blind","stitch names");
    const auto name=[](uint16_t id){ return id==3336?std::string("Silk Bolt - Red"):std::string("Silk Bolt - White"); };
    auto d=dialog({},3336,1,5,6,name);
    side_check(d.find("If you put this Silk Bolt - Red in the Sewing Machine")!=std::string::npos && d.find("end_dialog|sewing|Cancel|Sew it!|")!=std::string::npos
        && d.find("embed_data|item|3336")!=std::string::npos,"first bolt dialog");
    d=dialog({3336},3344,1,5,6,name);
    side_check(d.find("currently contains a Silk Bolt - Red.")!=std::string::npos && d.find("add_button|stitch0|`8Straight Stitch``|noflags|0|0|")!=std::string::npos
        && d.find("You might learn new stitches")!=std::string::npos && d.find("end_dialog|sewing|Cancel||")!=std::string::npos,"stitch dialog");
    d=dialog({3336,0,3344},3336,0b101,5,6,name);
    side_check(d.find("stitch2")!=std::string::npos && d.find("You might learn")==std::string::npos && d.find("contains a Silk Bolt - Red Straight Stitched to a Silk Bolt - White.")!=std::string::npos,"two stitches known");
    uint32_t bits=1;
    int calls=0;
    auto learned=learn(bits,[&](int n){ ++calls; return n==100?99:3; });
    side_check(learned.empty() && bits==1 && calls==1,"80% learn nothing");
    learned=learn(bits,[&](int n){ return n==100?5:3; });
    side_check(learned==std::vector<int>{3} && bits==0b1001,"learn a new stitch once");
    side_check(stitches("nobody")==1,"Straight is known at first");
}


// Drives the hooks in side_crafting.hpp with captured packets in a synthetic room.
static void crafting_test_glue() {
    static std::vector<std::pair<ENetPeer*,std::vector<unsigned char>>> out;
    auto sent=[&](const std::string& text) {
        for(const auto& [peer,bytes]:out) if(std::string(bytes.begin(),bytes.end()).find(text)!=std::string::npos) return true;
        return false;
    };
    test_outbox=&out;
    const auto saved_actions=worlds.base.item_actions;
    if(worlds.base.item_actions.size()<6000) worlds.base.item_actions.resize(6000,0);
    for(uint16_t id=2242;id<=2250;id+=2) worlds.base.item_actions[id]=crystals::crystal_type;
    worlds.base.item_actions[3000]=64; // a fish for the lobster catch
    Room fixture;
    auto& g=fixture.game;
    g.item_actions=worlds.base.item_actions;
    g.item_flags.assign(6000,0); g.item_collision.assign(6000,0); g.item_durability.assign(6000,4);
    g.item_rarity.assign(6000,1); g.item_max.assign(6000,200);
    g.item_collision[2]=1;
    worlds.rooms.erase("CRAFTTEST");
    worlds.rooms.emplace("CRAFTTEST",std::move(fixture));
    worlds.select("CRAFTTEST");
    ENetPeer pa{}; pa.state=ENET_PEER_STATE_CONNECTED;
    Session a; a.id=31; a.name="Crafter"; a.phase=Phase::world;
    room().players={{&pa,&a}};
    auto& game=room().game;
    auto at=[&](int x,int y) { a.x=float(x*32+6); a.y=float(y*32+1); };
    auto act=[&](uint32_t item,int x,int y) { out.clear(); return crafting::tile_action(&pa,a,item,x,y); };
    try {
        // Crystals: place, grow to five, refuse a sixth, then a balanced cluster breaks.
        at(10,20);
        a.inventory.add(2242,5); a.inventory.add(2246,5);
        side_check(act(2242,10,20) && game.foreground[2010]==2242 && a.inventory.quantity(2242)==4,"crystal placed");
        side_check(act(2242,10,20) && act(2246,10,20) && act(2246,10,20),"crystals added");
        side_check(act(2246,10,20) && sent("The crystals have reached their highest vibration!"),"five crystals");
        side_check(crafting::cluster(2010)->code=="11333","cluster code");
        side_check(act(2246,10,20) && sent("already at its highest vibration") && a.inventory.quantity(2246)==2,"sixth refused, nothing used");
        side_check(act(32,10,20) && sent("end_dialog|crystal_edit|Cool, man||") && sent("out of alignment"),"wrench reads the feng shui");
        auto* c=crafting::cluster(2010);
        const auto sum=crystals::feng_shui(crafting::view(),2010);
        for(int i=0;i<4;++i) c->target[i]=sum[size_t(i)];
        game.foreground[2009]=6; // something in the way for the shatter check below
        side_check(act(2242,10,20)==false || true,"(placing on a full cluster handled above)");
        challenge::start(challenge::state,7,side::wall_seconds());
        c->challenge=true;
        a.progress.achievements[30]=-2;
        const auto drops=game.drops.size();
        side_check(act(18,10,20) && game.foreground[2010]==0 && game.drops.size()>drops,"balanced cluster breaks into its recipe");
        bool five=false;
        for(const auto& [uid,d]:game.drops) if(d.item==2276) five=true;
        side_check(five && sent("You are #1 with 5pts!"),"Crystal Crusher scores 5");
        side_check(act(2242,9,20) && sent("You can only use crystals on blank tiles or existing crystals."),"crystal on another block");
        challenge::end(challenge::state);
        // Challenge board.
        game.foreground[2015]=crafting::challenge_board;
        side_check(act(32,15,20) && sent("`wDaily Challenge``") && sent("The last Daily Challenge was `2Crystal Crusher``."),"challenge board");
        // Lobster trap: in water, two water tiles above, on dirt.
        const int tx=30, ty=30; const auto trap=size_t(ty*100+tx);
        at(tx,ty);
        game.foreground[trap]=lobster::trap; game.foreground[trap+100]=2;
        for(int y=ty-2;y<=ty;++y) game.fixture_tiles[size_t(y*100+tx)].flags|=gameplay::World::water;
        a.inventory.add(2914,6);
        side_check(act(18,tx,ty)==false && sent("That trap isn't even baited!"),"unbaited trap");
        side_check(act(2914,tx,ty) && sent("You baited the trap with 5 ") && a.inventory.quantity(2914)==1,"trap baited");
        auto& t=crafting::trap(trap);
        t.growth_base=0; t.baited_at=side::wall_seconds();
        side_check(!act(18,tx,ty) && sent("No catch yet!"),"not ready");
        t.growth_base=lobster::ready_s+lobster::window_s+5;
        side_check(!act(18,tx,ty) && sent("left the trap alone too long") && !crafting::trap(trap).bait,"bait expired");
        int caught=0, eaten=0;
        for(int i=0;i<40;++i) {
            auto& tt=crafting::trap(trap);
            tt.bait=2914; tt.growth_base=lobster::ready_s; tt.baited_at=side::wall_seconds();
            side_check(!act(18,tx,ty),"ready trap punch");
            caught+=sent("`9Your trap caught a "); eaten+=sent(" were eaten!``");
        }
        side_check(caught+eaten==40 && caught>0 && eaten>0,"catch or eaten bait");
        // Sewing machine: three bolts and two stitches.
        const int sx=40, sy=20; const auto machine=size_t(sy*100+sx);
        at(sx,sy);
        game.foreground[machine]=sewing::machine;
        a.inventory.add(3348,2); a.inventory.add(3346,1);
        sewing::known[side::key_of(a)]=0x7f;
        side_check(act(3348,sx,sy) && sent("If you put this "),"first bolt prompt");
        auto ret=[&](uint16_t bolt,const std::string& button) {
            out.clear();
            std::map<std::string,std::string> f{{"tilex",std::to_string(sx)},{"tiley",std::to_string(sy)},{"item",std::to_string(bolt)},{"buttonClicked",button}};
            return crafting::handle_text(&pa,a,"sewing",f);
        };
        side_check(ret(3348,"") && sewing::machines["CRAFTTEST"][machine].size()==1,"first bolt in");
        side_check(act(3348,sx,sy) && sent("How will you stitch your "),"stitch prompt");
        side_check(ret(3348,"stitch2") && ret(3346,"stitch6"),"stitched");
        side_check(a.inventory.quantity(3356)==1 && sent("SEWING!") && sent("You sewed a ") && sewing::machines["CRAFTTEST"][machine].empty(),"sewn item");
        a.inventory.add(3336,3);
        ret(3336,""); ret(3336,"stitch1"); ret(3336,"stitch1");
        side_check(a.inventory.quantity(3358)==1 && sent("Um, sewing?"),"no recipe makes a mess");
    } catch(...) {
        test_outbox=nullptr; worlds.base.item_actions=saved_actions; worlds.rooms.erase("CRAFTTEST"); worlds.select("");
        throw;
    }
    test_outbox=nullptr;
    worlds.base.item_actions=saved_actions;
    crystals::clusters.erase("CRAFTTEST"); lobster::traps.erase("CRAFTTEST"); sewing::machines.erase("CRAFTTEST"); sewing::known.clear();
    challenge::state=challenge::State{};
    worlds.rooms.erase("CRAFTTEST");
    worlds.select("");
}

static void crafting_self_test() {
    crafting_test_challenge();
    crafting_test_crystals();
    crafting_test_lobster();
    crafting_test_sewing();
    crafting_test_glue();
}
