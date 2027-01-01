// SPDX-License-Identifier: MIT
// Self-test for item_effects.hpp: state part, rolled bonuses, artifact slot and resonance.
#pragma once
static void item_effects_test() {
    namespace ie=item_effects;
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
    g0.item_actions.assign(12000,17); g0.item_flags.assign(12000,0); g0.item_collision.assign(12000,1);
    g0.item_max.assign(12000,200); g0.item_rarity.assign(12000,40); g0.item_durability.assign(12000,1); g0.item_grow_seconds.assign(12000,1000);
    for(const auto& e:ie::table) g0.item_actions[e.item]=e.item==5020||e.mod.id<1010?20:ie::artifact_type;
    g0.item_actions[3]=19; g0.item_flags[8]=gameplay::World::dropless|gameplay::World::seedless;
    worlds.rooms.erase("EFFECTTEST"); worlds.rooms.emplace("EFFECTTEST",std::move(fixture)); worlds.select("EFFECTTEST");
    ENetPeer pa{}; pa.state=ENET_PEER_STATE_CONNECTED;
    Session a; a.id=91; a.name="Vesta"; a.phase=Phase::world; a.world_name="EFFECTTEST"; a.inventory.slots=100;
    room().players={{&pa,&a}};
    auto& g=room().game;
    a.clothing[2]=0;

    // State part.
    a.clothing[6]=5206;
    auto st=character_state::stats(a);
    check(st.punch_fx==79 && st.punch_range==1 && st.knockback==500,"Cloak of Falling Waters state");
    a.clothing[6]=5264; check(character_state::stats(a).speed==310,"Neon Nerves speed");
    a.clothing[6]=5020; check(character_state::stats(a).flags&character_state::double_jump,"Prismatic Aura double jump");
    a.clothing[6]=0; a.clothing[5]=5424;
    st=character_state::stats(a); check(st.damage_add==1 && st.punch_range==1 && st.punch_fx==4,"Winter Frost Bow state");
    a.clothing[5]=0;

    // Newer items name their slot, and the last slot with a punch wins.
    a.clothing[0]=16578; check(character_state::stats(a).punch_fx==241,"Immortal Giant Eye Head punches");
    a.clothing[5]=11994; check(character_state::stats(a).punch_fx==237,"Pineapple of Locksley wins over the hat");
    a.clothing[5]=5276; check(character_state::stats(a).punch_fx==47,"Celestial Lance wins over the hat");
    a.clothing[8]=11554; check(character_state::stats(a).punch_fx==248,"the chest wins over all");
    a.clothing[0]=0; a.clothing[5]=0; a.clothing[8]=0; check(!character_state::stats(a).punch_fx,"bare fist");
    a.progress.artifact=13268; check(character_state::stats(a).punch_fx==246,"Jellyfish Trio punches from the artifact slot"); a.progress.artifact=0;

    // Artifact slot: toggle, swap, resonance, sound on removal, and loss of the item.
    a.inventory.add(5078,1); a.inventory.add(5126,1); a.inventory.add(3236,1);
    check(!ie::toggle_artifact(&pa,a,2),"other items are not artifacts");
    ie::toggle_artifact(&pa,a,5078);
    check(a.progress.artifact==5078 && saw(&pa,"Effortless XP...  (`$Extra XP... `` mod added)") && !saw(&pa,"dialog_confirm"),"equip artifact");
    a.clothing[1]=3236; sent.clear();
    ie::toggle_artifact(&pa,a,5126);
    check(a.progress.artifact==5126 && saw(&pa,"Aw, no more bonus XP. (`$Extra XP... `` mod removed)") && saw(&pa,"audio/dialog_confirm.wav")
          && saw(&pa,"is resonating with your "),"swap artifact");
    sent.clear(); ie::toggle_artifact(&pa,a,5126);
    check(!a.progress.artifact && saw(&pa,"has returned to normal."),"unequip artifact");
    ie::toggle_artifact(&pa,a,5126); a.inventory.remove(5126,1); refresh_equipment(a);
    check(!a.progress.artifact,"lost artifact");
    check(ie::resonates(310,5186) && !ie::resonates(310,5084) && ie::resonates(310,5188) && !ie::resonates(310,5190) && ie::resonates(4778,5162)
          && ie::resonates(3124,9212) && ie::resonates(3124,7168) && !ie::resonates(3124,7166),"resonance pairs");

    // Digger's Spade: dirt and bare Cave Background go in one hit, with one effect.
    {
        auto punch=[&](int x,int y) {
            const bool digs=ie::digs(a,g,x,y);
            const uint16_t block=!digs?0:g.foreground[size_t(y*100+x)]?2:14;
            auto r=g.edit(x,y,18,a.inventory,a.id,gameplay::World::clock_ms(),int32_t(a.user_id()),digs?50:character_state::punch_damage(a));
            if(digs) ie::dug(r,x,y,block);
            return r;
        };
        auto effects=[](const gameplay::Result& r) { return std::count_if(r.packets.begin(),r.packets.end(),[](const wire::Bytes& b) { return b[4]==17 && b[7]==0x61; }); };
        for(auto id:{2,10,14}) { g.item_durability[id]=8; g.item_reset_seconds.resize(12000,8); }
        g.item_actions[14]=18;
        const auto granted=character_state::grants; // the mod of the spade: 4 less damage
        character_state::grants[ie::spade]=playmods::find(129);
        const size_t at=2020;
        g.foreground[at]=2; g.background[at]=14;
        a.clothing[5]=0; check(!effects(punch(20,20)) && g.foreground[at]==2,"a fist needs more hits");
        g.damage.clear(); a.clothing[5]=ie::spade;
        check(ie::digs(a,g,20,20) && !ie::digs(a,g,-1,20) && !ie::digs(a,g,20,60),"spade tiles");
        auto dirt=punch(20,20);
        check(effects(dirt)==1 && !g.foreground[at] && g.background[at]==14,"spade breaks dirt only");
        float id=0; std::memcpy(&id,dirt.packets.front().data()+4+32,4); check(id==2,"spade effect carries the block");
        auto cave=punch(20,20);
        check(effects(cave)==1 && !g.background[at],"spade breaks bare cave background");
        g.foreground[at]=10; const auto rock=punch(20,20);
        check(!effects(rock) && g.foreground[at]==10 && g.damage[at].amount==2,"rock takes 2");
        gameplay::Result refused; refused.event="REJECT edit"; ie::dug(refused,20,20,2); check(refused.packets.empty(),"no effect on a refused punch");
        g.foreground[at]=0; g.drops.clear(); g.damage.clear(); a.clothing[5]=0;
        character_state::grants=granted;
    }

    // Spirit Storage Unit: jars on the tile are stored; past 20 the unit can explode.
    {
        std::vector<wire::Bytes> out; std::vector<std::string> said; std::set<uint32_t> prizes;
        const size_t at=2010; g.foreground[at]=spirit_storage::unit; g.fixture_tiles[at].extra={41,0,0,0,0};
        auto jars=[&](uint8_t n) { g.drops[900]={900,10*32+8,20*32+8,spirit_storage::jar,n}; };
        check(!spirit_storage::store(g,at,out,said,prizes,[](int) { return 0; }) && out.empty(),"nothing to store");
        jars(20); check(spirit_storage::store(g,at,out,said,prizes,[](int) { return 0; }) && g.fixture_tiles[at].extra[1]==20 && g.drops.empty() && said.empty(),"20 ghosts are safe");
        jars(1); spirit_storage::store(g,at,out,said,prizes,[](int n) { return n-1; });
        check(g.foreground[at]==spirit_storage::unit && g.fixture_tiles[at].extra[1]==21,"unlucky roll keeps the unit");
        jars(1); spirit_storage::store(g,at,out,said,prizes,[](int) { return 0; });
        check(g.foreground[at]==spirit_storage::destroyed && !g.fixture_tiles.count(at) && said.size()==1 && g.drops.size()==1 && g.drops.begin()->second.item==3734,"unit explodes");
        check(spirit_storage::prize(26,[](int) { return 0; })==3750 && spirit_storage::prize(40,[](int) { return 0; })==3736,"prize steps");
        g.drops.clear();
    }

    // XP: 5 % of rolls double the amount.
    a.progress.artifact=5078;
    unsigned doubled=0; sent.clear();
    for(int i=0;i<4000;++i) { const auto n=ie::xp(a,10); check(n==10 || n==20,"XP bonus size"); doubled+=n==20; }
    check(doubled>120 && doubled<290,"XP bonus chance");
    a.progress.artifact=0; check(ie::xp(a,10)==10,"no bonus without the totem");

    // Block bonus: about 5 % extra blocks, never for dropless items.
    a.progress.artifact=5080;
    unsigned extra=0;
    for(int i=0;i<4000;++i) { gameplay::Result r; unsigned gems=0; g.drops.clear(); ie::smash_bonus(a,g,r,10,10,2,gems); extra+=unsigned(g.drops.size()); check(!gems,"no gems"); }
    check(extra>120 && extra<290,"block bonus chance");
    for(int i=0;i<500;++i) { gameplay::Result r; unsigned gems=0; g.drops.clear(); ie::smash_bonus(a,g,r,10,10,8,gems); check(g.drops.empty(),"dropless blocks"); }
    // Gem bonus: 1..rarity/4 gems.
    a.progress.artifact=5186;
    unsigned hits=0;
    for(int i=0;i<4000;++i) { gameplay::Result r; unsigned gems=0; ie::smash_bonus(a,g,r,10,10,2,gems); check(gems<=10,"gem bonus size"); hits+=gems>0; }
    check(hits>250 && hits<480,"gem bonus chance");
    {
        // The edit hook reaches the acting player only.
        ie::Acting acting(a); gameplay::Result r; g.drops.clear();
        for(int i=0;i<200;++i) g.smash_rewards(r,10,10,2);
        check(ie::actor==&a,"acting player");
    }
    check(!ie::actor,"actor cleared");
    check(g.provider_start(10,1000)==10,"no provider bonus without the Orb of Time");
    a.progress.artifact=9212;
    { ie::Acting acting(a); check(g.provider_start(10,1000)==70 && g.provider_start(990,1000)==1000,"Orb of Time takes 6 % off"); }

    // Growth: level 5 takes 1/20 off, Food: Tree Growth another 1/20.
    a.progress.artifact=5168; a.inventory.add(3,2);
    g.foreground[1110]=2;
    auto r=g.edit(10,10,3,a.inventory,a.id,gameplay::World::clock_ms(),int32_t(a.user_id()));
    check(r.planted==1010,"planted tile");
    sent.clear(); ie::after_plant(&pa,a,r);
    check(g.trees.at(1010).initial_age==50 && saw(&pa,"Accelerated tree growth!"),"growth bonus");
    a.progress.artifact=5164; ie::after_plant(&pa,a,r);
    check(g.trees.at(1010).initial_age==80,"growth bonus of level 3 is 1/33");

    worlds.select(""); worlds.rooms.erase("EFFECTTEST"); test_outbox=previous_outbox;
    log("SELF-TEST PASS: item effects (state, artifact slot, resonance, XP, block, gem and growth bonuses).");
}
