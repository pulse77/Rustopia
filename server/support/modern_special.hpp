// SPDX-License-Identifier: MIT
// Included inside social. Configuration belongs to the current fixture world.
#pragma once
struct Special {
    std::string label, id, target;
    unsigned owner=0, revision=0;
    bool built_in=false;
};
static std::map<unsigned,Special> special={
    {2446,{"Portal","","",0,0,true}}, {2452,{"modern559 fixture sign","",""}}
};
static unsigned revision=0;
static unsigned action_of(unsigned item) {
    return item<test_game.item_actions.size()?test_game.item_actions[item]:0;
}
static bool door_item(unsigned item) { return (action_of(item)==2 && item!=1682) || action_of(item)==26; }
static void publish(unsigned index) {
    auto packet=test_game.lock_update(index);
    for(auto& entry:world_players) send_bytes(entry.first,packet);
}
static void write_special(unsigned i) {
    auto& tile=test_game.fixture_tiles[i];
    auto& info=special.at(i);
    auto action=action_of(test_game.foreground[i]);
    wire::Writer body(256);
    if(action==2 || action==26) { body.u8(1); body.str16(info.label); body.u8(0); }
    if(action==10) { body.u8(2); body.str16(info.label); body.u32(info.owner); }
    if(action==46) { body.u8(11); body.u32(info.owner); body.str16(info.label); }
    // Empty state only. Populated containers require server-owned transactions.
    switch(action) {
        case 36: body.u8(8); body.u8(0); break;
        case 49: body.u8(14); body.str16(""); for(int n=0;n<23;n++) body.u8(0); break;
        case 55: body.u8(19); for(int n=0;n<18;n++) body.u8(0); break;
        case 59: body.u8(22); break;
        case 61: body.u8(23); body.u32(0); break;
        case 62: body.u8(24); body.u32(0); body.u32(0); break;
        case 83: body.u8(43); for(int n=0;n<4;n++) body.u32(0); break;
        case 93: body.u8(52); break;
        case 116: body.u8(66); body.u8(0); break;
    }
    tile.extra=body.data;
    if(!tile.extra.empty()) tile.flags|=1;
    publish(i);
}
static void refresh_monitors() {
    for(auto& [i,info]:special) {
        if(test_game.foreground[i]!=1240) continue;
        bool online=false;
        for(auto& entry:world_players) if(entry.second->user_id()==info.owner) online=true;
        auto& flags=test_game.fixture_tiles[i].flags;
        if(bool(flags&64)!=online) {flags^=64; publish(i);}
    }
}
static bool valid_code(const std::string& value) {
    return value.size()<=24 && value.find_first_not_of("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_")==std::string::npos;
}
static std::string upper(std::string s) {
    for(char& c:s) if(c>='a' && c<='z') c-=32;
    return s;
}
static void use_door(ENetPeer* peer,Session& s,unsigned i) {
    if(!(test_game.fixture_tiles[i].flags&128) && !test_game.can_edit(i,s.user_id())) {
        say(peer,"This door is private."); return;
    }
    auto& info=special[i];
    if(info.target.empty()) {
        if(info.built_in) {
            warp(s,54,24);
            call(peer,{V::str("OnZoomCamera"),V::real(10000.f),V::uint(1000)});
        } else say(peer,"Set a destination with the wrench.");
        return;
    }
    auto split=info.target.find(':');
    auto world=info.target.substr(0,split);
    auto id=split==std::string::npos?std::string():info.target.substr(split+1);
    // Prefer an actual world name. Also accept an unambiguous bare local door ID.
    if(split==std::string::npos && world!=travel::world() && world!=travel::other()) {
        for(const auto& [index,other]:special) {
            if(other.id==world && door_item(test_game.foreground[index])) {
                id=world; world.clear(); break;
            }
        }
    }
    if(!world.empty() && world!=travel::world()) {
        if(world==travel::other() && travel::other_port()) {
            call(peer,{V::str("OnSendToServer"),V::sint(travel::other_port()),V::sint(-1),
                V::sint(0),V::str("127.0.0.1|"+world+":"+safe_name(s.name)+":"+id+"|-1")});
        } else say(peer,"Destination world unavailable.");
        return;
    }
    if(id.empty()) { warp(s,50,24); return; }
    for(auto& [index,other]:special) {
        if(other.id==id && door_item(test_game.foreground[index])) {
            warp(s,index%100,index/100); return;
        }
    }
    say(peer,"Destination door not found.");
}
static bool punches_jammed() {
    if(travel::world()=="BUYWINGS") return true;
    for(const auto& [i,tile]:test_game.fixture_tiles)
        if(test_game.foreground[i]==1276 && (tile.flags&64)) return true;
    return false;
}
// Fixture-only player contact: one unobstructed horizontal cell. Never
// suppress a block punch or the client's arm animation when jammed.
static void player_contact(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    if(s.respawn_at || !lock_reach(s,x,y)) return;
    for(const auto& [other,target]:world_players) {
        if(other==peer || target->respawn_at || int((target->x+10)/32)!=int(x)
            || int((target->y+15)/32)!=int(y)) continue;
        if(punches_jammed()) {say(peer,"Player punches are jammed.");return;}
        int dest=int(x)+(target->x<s.x?-1:1);
        if(dest>=0 && dest<100 && !test_game.foreground[y*100+dest]) warp(*target,dest,y);
        return;
    }
}
static bool tile_tool(ENetPeer* peer,Session& s,unsigned tool,unsigned x,unsigned y,bool left) {
    if(x>=100 || y>=60) return false;
    auto i=x+y*100;
    auto& fg=test_game.foreground[i];
    if(tool==18 && !fg && !test_game.background[i]) {
        player_contact(peer,s,x,y);
        return true;
    }
    auto action=action_of(tool);
    bool place=action==2 || action==10 || action==12 || action==26 || action==31 || action==46;
    switch(action) {
        case 36: case 49: case 55: case 59: case 61: case 62: case 83: case 93: case 116:
            place=true; break;
    }
    bool wrench=tool==32 && (door_item(fg) || action_of(fg)==10);
    bool toggle=tool==18 && (action_of(fg)==12 || action_of(fg)==31);
    if(!place && !wrench && !toggle) return false;
    if(s.respawn_at || !lock_reach(s,x,y) || !test_game.can_edit(i,s.user_id())) {
        if(toggle) return false;
        say(peer,"Move closer and check your access."); return true;
    }
    if(place) {
        if(fg || tool>65535 || !s.inventory.remove(uint16_t(tool),1)) return true;
        fg=uint16_t(tool);
        test_game.damage.erase(i);
        auto& tile=test_game.fixture_tiles[i];
        tile.flags=uint16_t((tile.flags&~(1|0x20|64|128))|(left?0x20:0)|(action==46?64:0));
        special[i]={action==46?safe_name(s.name):"","","",s.user_id(),++revision};
        write_special(i);
        send_bytes(peer,wire::update(9,s.inventory.serialize()));
        return true;
    }
    auto& tile=test_game.fixture_tiles[i];
    if(toggle) {
        tile.flags^=64;
        publish(i);
        if(fg==598) say(peer,(tile.flags&64)?"Dragon Gate opened.":"Dragon Gate closed.");
        if(fg==1276) {
            for(auto& p:world_players) say(p.first,(tile.flags&64)?"Punch Jammer activated.":"Punch Jammer disabled.");
        }
        // Retain the original fixture torch test. Other switches still take damage.
        return fg==696 && i==2453;
    }
    auto& info=special[i];
    s.edit_door=int(i); s.edit_revision=info.revision;
    std::string script="embed_data|tilex|"+std::to_string(x)+"\nembed_data|tiley|"+std::to_string(y)+"\n";
    if(door_item(fg)) {
        auto title=action_of(fg)==26?"Edit Portal":"Edit Door";
        dialog(peer,std::string("add_label_with_icon|big|")+title+"|left|"+std::to_string(fg)+"|\n"+script+
            "add_text_input|label|Label|"+info.label+"|32|\nadd_text_input|destination|Destination|"+info.target+
            "|49|\nadd_textbox|Use WORLD:ID or :ID for this world.|left|\nadd_text_input|door_id|Door ID|"+info.id+
            "|24|\nadd_checkbox|public|Public|"+((tile.flags&128)?"1":"0")+"\nend_dialog|door_edit|Cancel|Save|\n");
    } else dialog(peer,script+"add_text_input|sign_text|Text|"+info.label+"|128|\nend_dialog|sign_edit|Cancel|OK|\n");
    return true;
}
static bool finish_tile_edit(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    auto name=field(f,"dialog_name");
    if(name!="door_edit" && name!="sign_edit") return false;
    int i=s.edit_door; s.edit_door=-1;
    if(i<0 || i>=6000 || s.respawn_at || !lock_reach(s,i%100,i/100) || !test_game.can_edit(i,s.user_id())
        || !special.count(i) || special.at(i).revision!=s.edit_revision) return true;
    auto item=test_game.foreground[i];
    bool door=name=="door_edit";
    if(door ? !door_item(item) : action_of(item)!=10) return true;
    auto label=field(f,door?"label":"sign_text");
    if(label.size()>(door?32:128) || label.find_first_of("|\r\n")!=std::string::npos) return true;
    auto& info=special.at(i);
    if(door) {
        auto id=upper(field(f,"door_id")),target=upper(field(f,"destination"));
        auto sep=target.find(':');
        if(!valid_code(id) || !valid_code(target.substr(0,sep)) ||
            (sep!=std::string::npos && !valid_code(target.substr(sep+1)))) {
            say(peer,"Invalid door ID or destination."); return true;
        }
        for(auto& [index,other]:special) if(index!=unsigned(i) && !id.empty() && other.id==id && door_item(test_game.foreground[index])) {
            say(peer,"This door ID is already in use."); return true;
        }
        info.id=id; info.target=target;
        auto& flags=test_game.fixture_tiles[i].flags;
        flags=uint16_t((flags&~128)|(field(f,"public")=="1"?128:0));
    }
    info.label=label; info.revision=++revision;
    write_special(i);
    return true;
}
