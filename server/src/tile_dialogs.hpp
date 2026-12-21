// SPDX-License-Identifier: MIT
// Sign, door, password-door and checkbox tile dialogs (dialogs.md section 4).
// Fields and limits follow the historical builders; flags keep the 5.63 tile bits
// already used by this server (0x80 public).
#pragma once
namespace dialogs {
constexpr uint16_t password_door_item=762, path_marker_item=1684, zombie_sign_item=4470, race_flag_item=428;
// Door passwords and race-flag options are server-only state (not in the 5.63 extra).
inline std::map<std::string,std::map<unsigned,std::string>> door_passwords;
inline std::map<std::string,std::map<unsigned,uint8_t>> race_options; // 1 disable playmods, 2 lose on death
// Only two of the five built-in easy door IDs were recovered (DOOR1, DOORA).
inline bool easy_door_id(const std::string& id) { return id.size()<=2 || id=="DOOR1" || id=="DOORA"; }
inline const char* easy_warning="`4Warning:`` That doorID is easy to guess.  People can use a doorID to warp directly in to this point from another world!";
inline bool locked_area(unsigned index) {
    const auto lock=room().game.controlling_lock(index);
    return lock && room().game.lock_at(*lock);
}
inline bool world_or_door_name(const std::string& text) {
    return text.find_first_not_of("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789")==std::string::npos;
}
inline bool sign_tile(unsigned item) { return item_action(item)==10 || item_action(item)==86; } // Tile::IsSign
inline bool door_tile(unsigned item) { return social::door_item(item) && item!=6; }

// Sign builder in OnRequestEditTile @00624d50.
inline std::string sign_script(unsigned index) {
    const auto item=room().game.foreground[index];
    const auto& info=room().specials[index];
    std::string prompt="What would you like to write on this sign?``";
    if(item==path_marker_item) prompt="Enter an ID. You can use this as a destination for Doors.``";
    else if(item_action(item)==86) prompt="Enter an ID. This flag will be connected to the Challenge Timer with the same ID.``";
    return edit_header(item)+"add_textbox|"+prompt+"|left|\nadd_text_input|sign_text||"+info.label+"|128|\n"
        +embed_tile(index)+"end_dialog|sign_edit|Cancel|OK|\n";
}
// Door builder in OnRequestEditTile @00624d50.
inline std::string door_script(unsigned index) {
    const auto item=room().game.foreground[index];
    const auto& info=room().specials[index];
    std::string script=edit_header(item)+"add_text_input|door_target|Target World|"+info.target+"|24|\n"
        "add_text_input|door_name|Label|"+info.label+"|100|\n";
    if(item==password_door_item) script+="add_text_input|door_id|Password|"+door_passwords[travel::world()][index]+"|23|\n";
    else script+="add_text_input|door_id|ID (optional)|"+info.id+"|11|\n";
    if(locked_area(index))
        script+=std::string("add_checkbox|checkbox_locked|Is open to public|")+((room().game.fixture_tiles[index].flags&0x80)?"1":"0")+"\n";
    return script+embed_tile(index)+"end_dialog|door_edit|Cancel|OK|\n";
}
// gateway_edit / switcheroo_edit / boombox_edit / race_edit builders.
inline std::string flags_script(unsigned index,const std::string& name) {
    const auto item=room().game.foreground[index];
    const auto flags=room().game.fixture_tiles.count(index)?room().game.fixture_tiles.at(index).flags:0;
    auto box=[](const std::string& key,const std::string& label,bool on) {
        return "add_checkbox|"+key+"|"+label+"|"+(on?"1":"0")+"\n";
    };
    std::string body;
    if(name=="race_edit") {
        const auto options=race_options[travel::world()][index];
        body=box("checkbox_playmod","`wDisable Playmods for the race``",options&1)+box("checkbox_death","`wLose the race on death``",options&2)
            +"add_textbox|(Players who aren't set to a checkpoint will lose the race either way)|left|\n";
    } else if(!locked_area(index)) body="add_textbox|This object has additional properties to edit if in a locked area.|left|\n";
    else if(name=="gateway_edit") body=box("checkbox_public","Is open to public",flags&0x80);
    else {
        body=box("checkbox_public","Usable by public",flags&0x80);
        if(name=="boombox_edit") body+=box("checkbox_silence","Silenced",flags&0x200);
    }
    return edit_header(item)+body+embed_tile(index)+"end_dialog|"+name+"|Cancel|OK|\n";
}
inline std::string flags_dialog_for(unsigned item) {
    if(item==race_flag_item) return "race_edit";
    switch(item_action(item)) {
        case 9: case 104: case 105: case 106: return "gateway_edit"; // and Team Entrances, HandleGatewayEdit @00611c50
        case 31: return "switcheroo_edit";
        case 12: case 36: return "boombox_edit";
    }
    return "";
}
// The controlled TEST world keeps its own boombox fixture dialog at 53,24 (session.hpp).
inline bool test_boombox(unsigned index) { return travel::world()=="TEST" && index==2453 && room().game.foreground[index]==696; }
// Wrench on a tile: returns true when one of these dialogs owns the tile.
inline bool wrench_tile_dialog(ENetPeer* peer,Session& s,unsigned index) {
    if(test_boombox(index)) return false;
    const auto item=room().game.foreground[index];
    const bool sign=sign_tile(item), door=door_tile(item);
    const auto flags=flags_dialog_for(item);
    if(!sign && !door && flags.empty()) return false;
    if(!room().game.can_edit(index,int32_t(s.user_id()))) {
        if(sign || door) return false; // Visitors keep the existing access message.
        bubble(peer,s,"I can't modify that!"); return true;
    }
    if(sign) { room().specials[index]; show(peer,sign_script(index)); }
    else if(door) { room().specials[index]; show(peer,door_script(index)); }
    else show(peer,flags_script(index,flags));
    return true;
}
// HandleSignEdit @00614d10.
inline void finish_sign(ENetPeer* peer,Session& s,const Fields& f) {
    const auto index=tile_from(s,f);
    if(!index || !sign_tile(room().game.foreground[*index]) || !room().game.can_edit(*index,int32_t(s.user_id()))) {
        bubble(peer,s,"Huh? The sign is gone!"); return;
    }
    const auto item=room().game.foreground[*index];
    if(item==zombie_sign_item) { bubble(peer,s,"You can't write in zombese!"); return; }
    auto text=field(f,"sign_text");
    auto& info=room().specials[*index];
    if(item==path_marker_item || item_action(item)==86) {
        text=upper(strip_colors(strip_dangerous(text)));
        if(text.size()>=12) { bubble(peer,s,item==path_marker_item?"That door ID is too long!":"That ID is too long!"); return; }
        if(!world_or_door_name(text)) { bubble(peer,s,"Sorry, spaces and special characters are not allowed in world or door names."); return; }
        if(!text.empty() && easy_door_id(text)) bubble(peer,s,easy_warning);
        if(!swear::clean(text)) text="WALT";
        info.id=text;
    } else {
        text=swear::filter(strip_dangerous(text));
        if(text.size()>128) return;
    }
    if(text==info.label && item!=path_marker_item) return;
    info.label=text; info.revision=++social::revision;
    log(s.name+" set sign on "+travel::world()+" to say "+printable(text));
    social::write_special(*index);
    room().dirty=true;
}
// HandleDoorEdit @00615950.
inline void finish_door(ENetPeer* peer,Session& s,const Fields& f) {
    const auto index=tile_from(s,f);
    if(!index || !door_tile(room().game.foreground[*index])) {
        bubble(peer,s,"I was looking at a door but now it's gone.  Magic is real!"); return;
    }
    if(!room().game.can_edit(*index,int32_t(s.user_id()))) { log("HACK door edit without access"); return; }
    const auto item=room().game.foreground[*index];
    auto target=field(f,"door_target");
    target=upper(target);
    if(target.size()>24) { bubble(peer,s,"That target world name is too long!"); return; }
    target=strip_colors(target);
    const auto colon=target.find(':');
    const auto world=target.substr(0,colon), door=colon==std::string::npos?std::string():target.substr(colon+1);
    if(!world_or_door_name(world) || !world_or_door_name(door) || (colon!=std::string::npos && door.empty())) {
        bubble(peer,s,"Sorry, spaces and special characters are not allowed in world or door names."); return;
    }
    if(!swear::clean(target)) target="DISNEYLAND";
    const auto label=swear::filter(strip_dangerous(field(f,"door_name")));
    if(label.size()>=64) { bubble(peer,s,"That door name is too long!"); return; }
    auto id=upper(field(f,"door_id"));
    const bool password=item==password_door_item;
    if(password) {
        id=strip_dangerous(id);
        if(id.size()>=24) { bubble(peer,s,"That password is too long!"); return; }
    } else {
        if(id.size()>=12) { bubble(peer,s,"That door ID is too long!"); return; }
        if(!world_or_door_name(id)) { bubble(peer,s,"Sorry, spaces and special characters are not allowed in world or door names."); return; }
        if(!swear::clean(id)) id="WALT";
        if(!id.empty() && easy_door_id(id)) bubble(peer,s,easy_warning);
    }
    auto& info=room().specials[*index];
    if(label!=info.label) log(s.name+" set door on "+travel::world()+" to "+printable(label));
    if(!password && id!=info.id) log(s.name+" set doorid on "+travel::world()+" to "+printable(id));
    info.label=label; info.target=target; info.revision=++social::revision;
    if(password) door_passwords[travel::world()][*index]=id;
    else info.id=id;
    // checkbox_locked is read only inside a lock; it defaults to public.
    auto& flags=room().game.fixture_tiles[*index].flags;
    const bool open=!locked_area(*index) || value(f,"checkbox_locked")!="0";
    flags=uint16_t((flags&~0x80)|(open?0x80:0));
    social::write_special(*index);
    room().dirty=true;
}
// gateway/switcheroo/boombox handlers @00611c50, @00611e40, @00612020 and race @00611760.
inline void finish_flags(ENetPeer* peer,Session& s,const Fields& f,const std::string& name) {
    const auto index=tile_from(s,f);
    if(!index || flags_dialog_for(room().game.foreground[*index])!=name) {
        bubble(peer,s,name=="race_edit"?"Huh? The race flag is gone!":"I was looking at something but now it's gone.  Magic is real!"); return;
    }
    if(!room().game.can_edit(*index,int32_t(s.user_id()))) return;
    if(name=="race_edit") {
        race_options[travel::world()][*index]=uint8_t((value(f,"checkbox_playmod")=="1"?1:0)|(value(f,"checkbox_death")=="1"?2:0));
        return;
    }
    if(!locked_area(*index)) return;
    auto& flags=room().game.fixture_tiles[*index].flags;
    auto next=uint16_t((flags&~0x80)|(value(f,"checkbox_public")=="1"?0x80:0));
    if(name=="boombox_edit") next=uint16_t((next&~0x200)|(value(f,"checkbox_silence")=="1"?0x200:0));
    if(next==flags) return;
    flags=next;
    social::publish(*index);
    room().dirty=true;
}
// OnRequestPasswordedDoorDialog @00629180.
inline bool password_prompt(ENetPeer* peer,Session& s,unsigned index) {
    if(room().game.foreground[index]!=password_door_item) return false;
    if(locked_area(index) && room().game.can_edit(index,int32_t(s.user_id()))) return false;
    show(peer,"set_default_color|`o\nadd_textbox|The door requires a password.|left|\nadd_text_input|password|Password||24|\n"
        +embed_tile(index)+"end_dialog|password_reply|Cancel|OK|\n");
    return true;
}
// HandlePasswordReply @006145a0.
inline void finish_password(ENetPeer* peer,Session& s,const Fields& f) {
    long long x=0,y=0;
    if(!integer(value(f,"tilex"),x) || !integer(value(f,"tiley"),y) || x<0 || x>=100 || y<0 || y>=60) return;
    const auto index=unsigned(y*100+x);
    if(room().game.foreground[index]!=password_door_item) return;
    if(!social::near_tile(s,unsigned(x),unsigned(y))) { bubble(peer,s,"The door can't hear me say the password from this distance."); return; }
    const auto& stored=door_passwords[travel::world()][index];
    if(stored.empty() || upper(field(f,"password"))!=upper(stored)) { bubble(peer,s,"`4Wrong password!``"); return; }
    if(room().specials[index].target.empty()) { bubble(peer,s,"`2The door opens! But nothing is behind it.``"); return; }
    bubble(peer,s,"`2The door opens!``");
    // The normal door transfer, past the door's own privacy flag.
    auto& flags=room().game.fixture_tiles[index].flags;
    const auto old=flags;
    flags|=0x80;
    social::use_door(peer,s,index);
    flags=old;
}
}
