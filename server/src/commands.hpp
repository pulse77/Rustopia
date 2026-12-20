// SPDX-License-Identifier: MIT
#pragma once

// Commands that require the server directory, as opposed to a single inventory.
static bool server_command(ENetPeer* peer, Session& s, const std::string& text) {
    using V=wire::Variant;
    std::istringstream in(text);
    std::string command, arg, trailing;
    in>>command>>arg;
    if(command=="/jumpflags" || command=="/doublejump") {
        const bool extra=command=="/jumpflags";
        if(arg.size()!=1 || arg[0]<'0' || arg[0]>(extra?'7':'1') || (in>>trailing)) {
            say(peer,extra?"Usage: /jumpflags 0..7":"Usage: /doublejump 0 or 1");
            return true;
        }
        if(extra) s.jump_mods=uint8_t(arg[0]-'0');
        else if(arg=="1") s.character_flags|=character_state::double_jump;
        else s.character_flags&=~character_state::double_jump;
        for(const auto& entry:room().players)
            if(entry.first->state==ENET_PEER_STATE_CONNECTED)
                character_state::send(entry.first,s);
        return true;
    }
    if(command=="/help" || command=="/commands") {
        say(peer,"Session movement grants: /doublejump 0 or 1, /jumpflags 0..7.");
        say(peer,"World commands: /warp NAME, /who, /msg NAME MESSAGE, /weather ID, /respawn.");
        return false;
    }
    if(command=="/warp") {
        if(!arg.empty() && !(in>>trailing)) transfer(peer,s,social::upper(arg),"");
        else say(peer,"Usage: /warp NAME");
        return true;
    }
    if(command=="/respawn") {
        if(!s.respawn_at) begin_death(s,"command");
        return true;
    }
    if(command=="/who") {
        std::string names;
        for(const auto& [other,player]:room().players) {
            if(other->state!=ENET_PEER_STATE_CONNECTED) continue;
            if(!names.empty()) names+=", ";
            names+=player->name;
        }
        say(peer,travel::world()+": "+names);
        return true;
    }
    if(command=="/weather") {
        const auto lock=room().game.world_lock();
        if(lock && !room().game.can_edit(*lock,s.user_id())) {
            say(peer,"You need world access to change the weather.");
            return true;
        }
        if(arg.empty() || arg.size()>3 || arg.find_first_not_of("0123456789")!=std::string::npos ||
           std::stoi(arg)>255 || (in>>trailing)) {
            say(peer,"Usage: /weather 0..255"); return true;
        }
        room().game.weather=uint16_t(std::stoi(arg));
        for(const auto& [other,player]:room().players)
            if(other->state==ENET_PEER_STATE_CONNECTED)
                call(other,{V::str("OnSetBaseWeather"),V::sint(room().game.weather)});
        return true;
    }
    if(command!="/msg") return false;
    std::string body;
    std::getline(in>>std::ws,body);
    if(body.empty() || body.size()>160) { say(peer,"Usage: /msg NAME MESSAGE (up to 160 characters)"); return true; }
    ENetPeer* recipient=nullptr;
    for(auto& [name,other]:worlds.rooms) for(auto& [target,player]:other.players) {
        if(target==peer || target->state!=ENET_PEER_STATE_CONNECTED ||
           grow_key(player->name)!=grow_key(arg) || player->ignored.count(s.id)) continue;
        if(recipient) { say(peer,"Multiple players share that name."); return true; }
        recipient=target;
    }
    if(!recipient) say(peer,"Player unavailable.");
    else {
        say(recipient,"From "+s.name+": "+body);
        say(peer,"To "+arg+": "+body);
    }
    return true;
}
