// SPDX-License-Identifier: MIT
#pragma once
static void parity_control_test() {
    namespace pc=parity_control;
    auto check=[](bool ok,const std::string& what) { if(!ok) test_failed("parity control: "+what); };
    const std::string ok="{\"ok\":true}", pick="world PARITYTEST\n";
    {
        side::TestWorld t("PARITYTEST");
        Session a,b;
        auto* pa=t.add(a,801,"Ann",20,20); auto* pb=t.add(b,802,"Bob",21,20);
        auto& g=room().game;

        // clear: only changed tiles are sent, objects are removed one by one.
        g.foreground[100]=2; g.fixture_tiles[100].flags=0x10; g.current_weather=5; g.weather=3;
        g.last_uid=3; g.drops[3]={3,10,10,2,1}; room().specials[100].label="old";
        check(pc::run(pick+"clear\n")==ok,"clear runs");
        check(room().parity && travel::world()=="PARITYTEST","world is a parity world and the selection is restored");
        check(g.foreground[2450]==6 && !g.foreground[2449] && !g.foreground[100] && g.foreground[2500]==2 && g.foreground[5999]==2,"blank scene");
        check(std::count(g.background.begin(),g.background.end(),uint16_t(0))==6000 && g.fixture_tiles.empty() && room().specials.empty(),"nothing else is left");
        check(t.updates(5).size()==2*3501,"changed tiles reach both players");
        const auto removed=t.updates(14);
        check(removed.size()==2 && wire::at32(removed[0].data()+24)==3 && g.drops.empty() && g.last_uid==3,"object is removed");
        check(!g.weather && !g.current_weather && t.sent("OnSetBaseWeather") && t.sent("OnSetCurrentWeather"),"weather is reset");
        t.out.clear();
        check(pc::run(pick+"clear")==ok && t.updates(5).empty(),"clearing a blank world sends no tiles");

        // tile
        t.out.clear();
        check(pc::run(pick+"\r\ntile 10 20 456 14 1 0803\r\n")==ok,"tile runs");
        auto tiles=t.updates(5);
        check(tiles.size()==2 && tiles[0].size()==70 && wire::at32(tiles[0].data()+48)==10 && wire::at32(tiles[0].data()+52)==20
            && wire::at32(tiles[0].data()+60)==(456u|14u<<16) && tiles[0][66]==1 && tiles[0][68]==8 && tiles[0][69]==3,"tile packet with flags and extra data");
        check(g.foreground[2010]==456 && g.background[2010]==14 && g.fixture_tiles.at(2010).extra==wire::Bytes({8,3}),"tile is stored");
        if(g.item_actions.size()<13) g.item_actions.resize(13);
        g.item_actions[12]=2;
        check(pc::run(pick+"tile 12 20 12 0 0\ndoor 12 20 A B")==ok && room().specials.at(2012).id=="A"
            && room().specials.at(2012).target==":B","door gets an ID and a destination");
        const auto slots=clothing_slots;
        if(g.item_actions.size()<593) g.item_actions.resize(593);
        if(clothing_slots.size()<593) clothing_slots.resize(593,255);
        g.item_actions[156]=g.item_actions[592]=20; clothing_slots[156]=6; clothing_slots[592]=3; t.out.clear();
        check(pc::run(pick+"wear 156 592")==ok && a.clothing[6]==156 && b.clothing[3]==592 && a.inventory.quantity(156)==1 && t.sent("OnSetClothing"),"wear dresses everybody");
        check(pc::run(pick+"wear 592\njumps 5")==ok && !a.clothing[6] && !a.inventory.quantity(156) && a.jump_mods==5 && t.updates(45).size()==4,"a new outfit and jump powers");
        g.item_actions[158]=107; check(pc::run(pick+"wear 592 158")==ok && a.progress.artifact==158 && a.inventory.quantity(158)==1 && pc::run(pick+"wear 592")==ok && !a.progress.artifact && !a.inventory.quantity(158),"wear takes one artifact");
        check(pc::run(pick+"wear 156 156")!=ok && pc::run(pick+"wear 2")!=ok && pc::run(pick+"jumps 8")!=ok,"wear needs clothing for different body parts");
        check(pc::run(pick+"clear")==ok && !a.clothing[3] && !a.jump_mods && !a.inventory.quantity(592),"clear undresses");
        clothing_slots=slots; t.out.clear();
        check(pc::run(pick+"puppet 100 200")==ok && t.sent("OnSpawn") && t.sent("netID|900000") && !t.sent("OnRemove"),"a puppet appears");
        check(pc::run(pick+"clear")==ok && t.sent("OnRemove"),"clear removes the puppet");
        t.out.clear(); check(pc::run(pick+"clear")==ok && !t.sent("OnRemove"),"no puppet is left");
        g.item_actions[242]=3; t.out.clear();
        check(pc::run(pick+"lock 45 24 242 777777777")==ok && !g.can_edit(2055,int32_t(a.user_id())) && g.can_edit(2055,777777777) && t.updates(5).size()==2,"lock closes the world");
        check(pc::run(pick+"lock 45 24 2 7")!=ok && pc::run(pick+"lock 45 24 242 0")!=ok && pc::run(pick+"clear")==ok && g.can_edit(2055,int32_t(a.user_id())),"lock line needs a lock; clear opens the world");
        check(pc::run(pick+"door 13 20 A B")!=ok && pc::run(pick+"tile 12 20 0 0 0")==ok && !room().specials.count(2012),"door line needs a door");
        check(pc::run(pick+"tile 10 20 0 0 0")==ok && !g.foreground[2010] && !g.fixture_tiles.count(2010),"tile is emptied");

        // weather, pos, give, raw
        t.out.clear();
        check(pc::run(pick+"weather 7")==ok && g.current_weather==7 && t.sent("OnSetCurrentWeather"),"weather");
        a.respawn_at=1; t.out.clear();
        check(pc::run(pick+"pos 1600 770")==ok && a.x==1600 && a.y==770 && b.x==1600 && b.y==770 && !a.respawn_at && t.sent("OnSetPos"),"pos");
        t.out.clear();
        check(pc::run(pick+"give 2 5")==ok && a.inventory.quantity(2)==5 && b.inventory.quantity(2)==5 && t.updates(9).size()==2,"give");
        check(pc::run(pick+"give 2 200")==ok && a.inventory.quantity(2)==200,"a repeated give fills the stack");
        const auto bag=a.inventory;
        a.inventory.slots=unsigned(a.inventory.items.size())+3; // dirt, fist and wrench
        const auto full=a.inventory.slots;
        check(pc::run(pick+"give 4 3")==ok && a.inventory.quantity(4)==3 && a.inventory.slots==full+10,"give makes room in a full backpack");
        a.inventory=bag; b.inventory.remove(4,3);
        const auto packet=wire::update(17,{});
        t.out.clear();
        check(pc::run(pick+"raw "+traffic::hex(packet.data(),packet.size()))==ok && t.out.size()==2,"raw");
        for(const auto& [peer,bytes]:t.out) check(wire::at32(bytes.data()+8)==(peer==pa?a.id:b.id) && (peer==pa || peer==pb),"raw net ID");

        // Errors name the line, and nothing after it runs.
        const auto bad=pc::run(pick+"weather 3\nbogus\nweather 4");
        check(bad.rfind("{\"ok\":false,\"line\":3,",0)==0 && g.current_weather==3,"stops at the bad line");
        for(const std::string line:{"tile 100 0 2 0 0","tile 0 60 2 0 0","tile -1 0 2 0 0","tile 0 0 60000 0 0","tile 0 0 2 0","tile 0 0 2 0 65536",
                "tile 0 0 2 0 1","tile 0 0 2 0 0 08","tile 0 0 2 0 1 080","tile 0 0 2 0 1 zz","weather 256","weather","pos 1 nan","pos 4000 1","pos 1",
                "give 0 1","give 18 1","give 2 0","give 2 201","raw","raw 0400","raw 04000000","clear now","world bad_name","CLEAR"})
            check(pc::run(pick+line).rfind("{\"ok\":false,\"line\":2,",0)==0,"rejects: "+line);
        check(pc::run("clear").rfind("{\"ok\":false,\"line\":1,",0)==0,"needs a world");

        // A missing world starts blank. Parity worlds are never written.
        check(pc::run("world PARITYNEW")==ok && worlds.rooms.count("PARITYNEW"),"world is created");
        if(const auto made=worlds.rooms.find("PARITYNEW"); made!=worlds.rooms.end()) {
            const auto& fresh=made->second.game;
            check(made->second.parity && fresh.foreground[2450]==6 && fresh.foreground[2550]==2 && !fresh.background[2550],"new world is blank");
        }
        const auto root=worlds.root;
        worlds.root=std::filesystem::temp_directory_path()/("parity-test-"+std::to_string(std::chrono::steady_clock::now().time_since_epoch().count()));
        std::filesystem::create_directory(worlds.root);
        room().dirty=true;
        worlds.save();
        check(!autosave::save_world(autosave::pacer,worlds,"PARITYTEST") && !std::filesystem::exists(worlds.file("PARITYTEST"))
            && !std::filesystem::exists(worlds.file("PARITYNEW")),"parity worlds are not saved");
        std::error_code ignored; std::filesystem::remove_all(worlds.root,ignored);
        worlds.root=root;

        // HTTP side: off by default, POST from loopback only, run by the game thread.
        std::string reply;
        const std::string path="/parity/control";
        check(!Options{}.parity_control && !pc::handle(false,"POST",path,true,pick,reply),"off by default");
        check(!pc::handle(true,"GET",path,true,pick,reply) && !pc::handle(true,"POST",path,false,pick,reply)
            && !pc::handle(true,"POST","/parity",true,pick,reply) && reply.empty(),"other requests are unknown paths");
        std::atomic<bool> answered{false};
        std::thread http([&] { pc::handle(true,"POST",path,true,pick+"weather 8",reply); answered=true; });
        while(!answered) { pc::pump(); platform::sleep_ms(1); }
        http.join();
        check(reply==ok && g.current_weather==8,"queued request runs in pump");
        const auto patience=pc::patience; pc::patience=std::chrono::milliseconds(10);
        pc::handle(true,"POST",path,true,pick+"weather 9",reply);
        pc::patience=patience;
        pc::pump();
        check(reply.find("timed out")!=std::string::npos && g.current_weather==8,"a timed-out request never runs");
        pc::handle(true,"POST",path,true,std::string(pc::max_body+1,' '),reply);
        check(reply.find("too large")!=std::string::npos,"body limit");
        session_rules::forget(a); session_rules::forget(b);
    }
    worlds.rooms.erase("PARITYNEW");
    for(const auto* name:{"PARITYTEST","PARITYNEW"}) { travel::population.erase(name); moderation::world_bits.erase(name); }
}
