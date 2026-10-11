#pragma once
// Controlled scene policy, not an implementation of official server rules.
static std::string door_mode="denied";
static void door_fixture_prepare(const Session& s) {
    test_game.fixture_tiles.clear();
    for(int x:{49,54,56,58,62,66,70,74,76}) {
        test_game.foreground[size_t(23*100+x)]=0;
        test_game.foreground[size_t(24*100+x)]=0;
    }
    const uint32_t user=s.id+700;
    const bool owned=door_mode!="unowned";
    const auto owner=door_mode=="owner"?user:999u;
    const auto lock_index=uint16_t(23*100+49);
    if(owned) {
        test_game.foreground[lock_index]=242;
        wire::Writer extra(32); extra.u8(3); extra.u8(0); extra.u32(owner);
        extra.u32(door_mode=="access"?1:0);
        if(door_mode=="access") extra.u32(user);
        test_game.fixture_tiles[lock_index]={1,0,extra.data};
    }
    for(auto pair:std::vector<std::pair<int,uint16_t>>{{54,2810},{56,2810},{58,224},{62,60},{70,1162}}) {
        auto index=size_t(24*100+pair.first);
        test_game.foreground[index]=pair.second;
        test_game.background[index]=2796;
        test_game.fixture_tiles[index]={uint16_t((door_mode=="public" || pair.first==56)?0x80:0),uint16_t(owned?lock_index:0),{}};
    }
    auto vip=size_t(24*100+66);
    test_game.foreground[vip]=3798;
    wire::Writer extra(32); extra.u8(2); extra.str16("VIP probe"); extra.u32(owner);
    test_game.fixture_tiles[vip]={uint16_t(1|(door_mode=="public"?0x80:0)),0,extra.data};
    for(int x:{74,76}) {
        auto index=size_t(24*100+x); test_game.foreground[index]=3286;
        test_game.fixture_tiles[index]={uint16_t(x==76?0x40:0),0,{}};
    }
    log("DOOR_FIXTURE mode="+door_mode+" userID="+std::to_string(user)+" netID="+std::to_string(s.id)+" owner="+std::to_string(owner));
}
static bool door_fixture_request(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    if(s.phase!=Phase::world || field(f,"action")!="input") return false;
    auto text=field(f,"text");
    if(text.empty() && field(f,"").rfind("text|",0)==0) text=field(f,"").substr(5);
    if(text.rfind("/doors ",0)!=0) return false;
    if(peer->address.host!=inet_addr("127.0.0.1")) {say(peer,"Door fixture commands are local-only.");return true;}
    const auto mode=text.substr(7);
    if(mode!="unowned" && mode!="owner" && mode!="access" && mode!="denied" && mode!="public") {
        say(peer,"Fixture modes: /doors unowned, owner, access, denied, public.");return true;
    }
    door_mode=mode;
    say(peer,"Door fixture mode: "+mode+". Rejoin TEST.");
    world_menu(peer,s);
    return true;
}
