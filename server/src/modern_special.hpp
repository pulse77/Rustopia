// SPDX-License-Identifier: MIT
// Included inside social. Configuration belongs to the current fixture world.
#pragma once
static unsigned action_of(unsigned item) {
    return item<room().game.item_actions.size()?room().game.item_actions[item]:0;
}
static bool door_item(unsigned item) { return (action_of(item)==2 && item!=1682) || action_of(item)==26; }
static void publish(unsigned index) {
    auto packet=room().game.lock_update(index);
    for(auto& entry:room().players) send_bytes(entry.first,packet);
}
static void write_special(unsigned i) {
    auto& tile=room().game.fixture_tiles[i];
    auto& info=room().specials.at(i);
    auto action=action_of(room().game.foreground[i]);
    wire::Writer body(256);
    if(action==2 || action==26) { body.u8(1); body.str16(info.label); body.u8(0); }
    if(action==10) { body.u8(2); body.str16(info.label); body.u32(info.owner); }
    if(action==86) body.u8(33); // challenge flag: the 5.63 network form carries no text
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
        // Mailbox, bulletin board, donation box: three strings and a byte; contents are server-side (containers.hpp).
        case 33: case 34: case 47: body.u8(action==33?6:action==34?7:12); body.str16(""); body.str16(""); body.str16(""); body.u8(0); break;
    }
    tile.extra=body.data;
    if(!tile.extra.empty()) tile.flags|=1;
    publish(i);
}
static void refresh_monitors() {
    for(auto& [i,info]:room().specials) {
        if(room().game.foreground[i]!=1240) continue;
        bool online=false;
        // CheckAllHeartMonitors @0059f570: the owner counts as online in any world.
        for(auto& [name,other]:worlds.rooms) for(auto& entry:other.players)
            if(entry.second->user_id()==info.owner && entry.first->state==ENET_PEER_STATE_CONNECTED) online=true;
        auto& flags=room().game.fixture_tiles[i].flags;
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
    if(side_use_door(peer,s,i)) return;
    if(!(room().game.fixture_tiles[i].flags&128) && !room().game.can_edit(i,s.user_id())) {
        say(peer,"This door is private."); return;
    }
    const bool teleport=action_of(room().game.foreground[i])==26;
    auto& info=room().specials[i];
    if(info.target.empty()) {
        if(info.built_in) {
            door_arrival(s,54,24,false);
        } else say(peer,"Set a destination with the wrench.");
        return;
    }
    auto split=info.target.find(':');
    auto world=info.target.substr(0,split);
    auto id=split==std::string::npos?std::string():info.target.substr(split+1);
    // Prefer an actual world name. Also accept an unambiguous bare local door ID.
    if(split==std::string::npos && !travel::population.count(world)) {
        for(const auto& [index,other]:room().specials) {
            if(other.id==world && door_item(room().game.foreground[index])) {
                id=world; world.clear(); break;
            }
        }
    }
    if(!world.empty() && world!=travel::world()) {
        transfer(peer,s,world,id);
        return;
    }
    if(id.empty()) {
        const auto main=room().game.main_door();
        door_arrival(s,int(main%100),int(main/100),teleport); return;
    }
    for(auto& [index,other]:room().specials) {
        if(other.id==id && door_item(room().game.foreground[index])) {
            door_arrival(s,index%100,index/100,teleport); return;
        }
    }
    say(peer,"Destination door not found.");
}
static bool punches_jammed() {
    if(travel::world()=="BUYWINGS") return true;
    for(const auto& [i,tile]:room().game.fixture_tiles)
        if(room().game.foreground[i]==1276 && (tile.flags&64)) return true;
    return false;
}
// Fixture-only player contact: one unobstructed horizontal cell. Never
// suppress a block punch or the client's arm animation when jammed.
static void player_contact(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    if(s.respawn_at || !lock_reach(s,x,y)) return;
    for(const auto& [other,target]:room().players) {
        if(other==peer || target->respawn_at || int((target->x+10)/32)!=int(x)
            || int((target->y+15)/32)!=int(y)) continue;
        if(punches_jammed()) {say(peer,"Player punches are jammed.");return;}
        int dest=int(x)+(target->x<s.x?-1:1);
        if(dest>=0 && dest<100 && !room().game.foreground[y*100+dest]) warp(*target,dest,y);
        return;
    }
}
static bool tile_tool(ENetPeer* peer,Session& s,unsigned tool,unsigned x,unsigned y,bool left) {
    if(x>=100 || y>=60) return false;
    auto i=x+y*100;
    auto& fg=room().game.foreground[i];
    if(tool==18 && !fg && !room().game.background[i]) {
        player_contact(peer,s,x,y);
        return true;
    }
    auto action=action_of(tool);
    bool place=action==2 || action==10 || action==12 || action==26 || action==31 || action==46;
    switch(action) {
        case 33: case 34: case 47:
        case 36: case 49: case 55: case 59: case 61: case 62: case 83: case 93: case 116:
            place=true; break;
    }
    bool wrench=tool==32 && (door_item(fg) || action_of(fg)==10);
    if(!place && !wrench) return false;
    if(s.respawn_at || !lock_reach(s,x,y) || !room().game.can_edit(i,s.user_id())) {
        say(peer,"Move closer and check your access."); return true;
    }
    if(place) {
        if(fg || tool>65535 || !s.inventory.remove(uint16_t(tool),1)) return true;
        fg=uint16_t(tool);
        room().game.damage.erase(i);
        auto& tile=room().game.fixture_tiles[i];
        tile.flags=uint16_t((tile.flags&~(1|0x20|64|128))|(left?0x20:0)|(action==46?64:0));
        room().specials[i]={action==46?safe_name(s.name):"","","",s.user_id(),++revision};
        write_special(i);
        send_bytes(peer,wire::inventory_delta(uint16_t(tool),1,0));
        return true;
    }
    auto& tile=room().game.fixture_tiles[i];
    auto& info=room().specials[i];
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
    if(i<0 || i>=6000 || s.respawn_at || !lock_reach(s,i%100,i/100) || !room().game.can_edit(i,s.user_id())
        || !room().specials.count(i) || room().specials.at(i).revision!=s.edit_revision) return true;
    auto item=room().game.foreground[i];
    bool door=name=="door_edit";
    if(door ? !door_item(item) : action_of(item)!=10) return true;
    auto label=field(f,door?"label":"sign_text");
    if(label.size()>(door?32:128) || label.find_first_of("|\r\n")!=std::string::npos) return true;
    auto& info=room().specials.at(i);
    if(door) {
        auto id=upper(field(f,"door_id")),target=upper(field(f,"destination"));
        auto sep=target.find(':');
        if(!valid_code(id) || !valid_code(target.substr(0,sep)) ||
            (sep!=std::string::npos && !valid_code(target.substr(sep+1)))) {
            say(peer,"Invalid door ID or destination."); return true;
        }
        for(auto& [index,other]:room().specials) if(index!=unsigned(i) && !id.empty() && other.id==id && door_item(room().game.foreground[index])) {
            say(peer,"This door ID is already in use."); return true;
        }
        info.id=id; info.target=target;
        auto& flags=room().game.fixture_tiles[i].flags;
        flags=uint16_t((flags&~128)|(field(f,"public")=="1"?128:0));
    }
    info.label=label; info.revision=++revision;
    write_special(i);
    return true;
}
