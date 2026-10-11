#pragma once
// Controlled scene policy, not an implementation of official server rules.
static std::string door_mode="denied";
static void door_fixture_prepare(Session& s) {
    s.door_edit_index=-1;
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
        // A World Lock is global: no fabricated area-lock parent/region.
        test_game.fixture_tiles[index]={uint16_t((door_mode=="public" || pair.first==56)?0x80:0),0,{}};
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
static bool door_fixture_editable(const Session& s,size_t index) {
    if(test_game.foreground[index]==3798) {
        const auto& extra=test_game.fixture_tiles.at(index).extra;
        wire::Reader reader(extra); reader.u8(); reader.str16();
        return reader.u32()==s.id+700;
    }
    if(door_mode=="unowned") return true;
    const auto& extra=test_game.fixture_tiles.at(2349).extra;
    if(wire::at32(extra.data()+2)==s.id+700) return true;
    const auto count=wire::at32(extra.data()+6);
    for(uint32_t i=0;i<count;++i) if(wire::at32(extra.data()+10+i*4)==s.id+700) return true;
    return false;
}
static bool door_fixture_reach(const Session& s,int x,int y) {
    return x*32.+32.>s.x-64. && x*32.<s.x+20.+64.
        && y*32.+32.>s.y-64. && y*32.<s.y+30.+64.;
}
static bool door_fixture_update(ENetPeer* peer,Session& s,const unsigned char* p,size_t n) {
    if(s.phase!=Phase::world || n!=60 || p[4]!=3 || wire::at32(p+24)!=32) return false;
    const auto x=int32_t(wire::at32(p+48)),y=int32_t(wire::at32(p+52));
    s.door_edit_index=-1;
    if(x<0 || x>=100 || y<0 || y>=60 || !door_fixture_reach(s,x,y)) {say(peer,"Move closer to this door.");return true;}
    const auto index=size_t(y*100+x);
    const auto id=test_game.foreground[index];
    if(test_game.fixture_tiles.count(index)==0 || (test_game.item_collision[id]!=3 && test_game.item_collision[id]!=6)) return false;
    if(!door_fixture_editable(s,index)) {say(peer,"This door is locked: you do not have access.");return true;}
    s.door_edit_index=int(index);
    const auto checked=(test_game.fixture_tiles.at(index).flags&0x80)!=0;
    // Test-authored names/body, not claimed as official server dialog wording.
    const auto payload="set_default_color|`o\nadd_label_with_icon|big|Door Access|left|"+std::to_string(id)
        +"\nembed_data|tilex|"+std::to_string(x)+"\nembed_data|tiley|"+std::to_string(y)
        +"\nadd_checkbox|public|Public|"+(checked?"1":"0")
        +"\nadd_quick_exit|\nend_dialog|door_edit|Cancel|Save|\n";
    call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str(payload)});
    log("DOOR_FIXTURE wrench index="+std::to_string(index)+" public="+(checked?"1":"0"));
    return true;
}
static bool door_fixture_request(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    if(s.phase!=Phase::world) return false;
    if(field(f,"action")=="dialog_return" && field(f,"dialog_name")=="door_edit") {
        const auto x=field(f,"tilex"),y=field(f,"tiley"),value=field(f,"public");
        const auto index=s.door_edit_index; s.door_edit_index=-1;
        const auto matches_embed=[](const std::string& value,int expected) {
            const auto number=std::to_string(expected);
            return value==number || value==number+"|";
        };
        if(index<0 || !matches_embed(x,index%100) || !matches_embed(y,index/100)
            || (value!="0" && value!="1") || !door_fixture_reach(s,index%100,index/100)
            || !door_fixture_editable(s,size_t(index))) {say(peer,"Door change rejected.");return true;}
        auto& tile=test_game.fixture_tiles.at(size_t(index));
        tile.flags=uint16_t((tile.flags&~0x80)|(value=="1"?0x80:0));
        wire::Writer data(64);
        data.u16(test_game.foreground[index]); data.u16(test_game.background[index]);
        data.u16(tile.parent); data.u16(tile.flags);
        if(tile.flags&2) data.u16(tile.parent);
        data.data.insert(data.data.end(),tile.extra.begin(),tile.extra.end());
        auto packet=wire::update(5,data.data);
        wire::put32(packet,48,uint32_t(index%100)); wire::put32(packet,52,uint32_t(index/100));
        for(const auto& player:world_players) if(player.first->state==ENET_PEER_STATE_CONNECTED) send_bytes(player.first,packet);
        log("DOOR_FIXTURE saved index="+std::to_string(index)+" public="+value);
        return true;
    }
    if(field(f,"action")!="input") return false;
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
