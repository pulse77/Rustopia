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
    // World-owner moderation: GameClient::ProcessSlashCommand @00558c30,
    // HasPermissionToKick, HasPermissionToWorldBan @005197a0 and
    // GameWorld::AttemptToKickAll @0058df60 (docs/research/server-parity/side-systems.md).
    if(command=="/kick" || command=="/ban" || command=="/pull" || command=="/uba" || command=="/kickall") {
        auto& game=room().game;
        const auto me=int32_t(s.user_id());
        const auto broadcast=[&](const std::string& text) {
            for(const auto& [other,player]:room().players)
                if(other->state==ENET_PEER_STATE_CONNECTED) say(other,text);
        };
        const auto tile_of=[](const Session& who) {
            const int x=std::clamp(int((who.x+10)/32),0,99), y=std::clamp(int((who.y+15)/32),0,59);
            return size_t(y*100+x);
        };
        // A locked tile the player may build on.
        const auto controls=[&](size_t index) { return game.controlling_lock(index) && game.can_edit(index,me); };
        const auto world=game.world_lock();
        const bool world_access=world && game.lock_at(*world) && game.can_edit(*world,me);
        if(command=="/uba") {
            if(!world || !game.lock_at(*world)) say(peer,"Can't unban all, there is no world lock on this world!");
            else if(!world_access) say(peer,"You don't have access to the world lock, so you can't unban all!");
            else { room().bans.clear(); say(peer,"You've unbanned everybody from this world."); }
            return true;
        }
        if(command=="/kickall") {
            const auto now=gameplay::World::clock_ms();
            if(!world_access) { say(peer,"This command only works if you have access to the world lock."); return true; }
            if(now<room().kickall_ready) {
                say(peer,"You use `5/kickall`` again in "+std::to_string((room().kickall_ready-now+59999)/60000)+" minutes.");
                return true;
            }
            room().kickall_ready=now+600000; room().kickall_at=now+5000;
            broadcast(s.name+" has used `5/kickall``.  Everybody will be moved to the `wWhite Door`` in `55 SECONDS!``");
            say(peer,"'Tis done.  You can use `5/kickall`` again after a ten minute cooldown period.");
            return true;
        }
        // Target: unique player in this world whose name starts with at least three given characters.
        ENetPeer* target_peer=nullptr; Session* target=nullptr; bool ambiguous=false;
        if(arg.size()>=3) for(const auto& [other,player]:room().players) {
            if(other->state!=ENET_PEER_STATE_CONNECTED) continue;
            if(grow_key(player->name).rfind(grow_key(arg),0)!=0) continue;
            if(grow_key(player->name)==grow_key(arg)) { target_peer=other; target=player; ambiguous=false; break; }
            ambiguous=ambiguous || target; target_peer=other; target=player;
        }
        if(!target || ambiguous) { say(peer,"Usage: "+command+" NAME (at least three letters of a player in this world)"); return true; }
        if(target==&s) {
            if(command=="/kick") say(peer,"You give yourself a solid boot to the backside. But what did that really accomplish?");
            else say(peer,"You can't do that to yourself.");
            return true;
        }
        const auto them=int32_t(target->user_id());
        if(command=="/ban") {
            if(!world_access || game.can_edit(*world,them)) {
                call(peer,{wire::Variant::str("OnTextOverlay"),wire::Variant::str("Can't `4world ban``, is not in a world you control!")});
                return true;
            }
            broadcast(s.name+" `4world bans`` "+target->name+" from `w"+travel::world()+"``!");
            room().bans[them]=gameplay::World::clock_ms()+3600000;
            say(peer,"You've banned "+target->name+" from this world for an hour.");
            world_menu(target_peer,*target);
            return true;
        }
        if(!controls(tile_of(*target))) {
            call(peer,{wire::Variant::str("OnTextOverlay"),wire::Variant::str(command=="/kick"
                ?"Can't `4kick``, is not in a locked area you control!"
                :"Can't `5pull``, that player is not standing in an area you control!")});
            return true;
        }
        if(command=="/kick") {
            broadcast("`"+s.name+" `4kicks`` "+target->name+"!");
            target->checkpoint=unsigned(game.main_door());
            begin_death(*target,"kicked");
            return true;
        }
        if(!controls(tile_of(s))) { say(peer,"You can't pull someone there."); return true; }
        modern_trade::finish(peer,"Trade canceled."); modern_trade::finish(target_peer,"Trade canceled.");
        target->x=s.x; target->y=s.y; target->movement.clear();
        broadcast_target(target->id,{wire::Variant::str("OnSetPos"),wire::Variant::vec2(target->x,target->y)});
        broadcast(s.name+" pulls "+target->name+"!");
        call(target_peer,{wire::Variant::str("OnTextOverlay"),wire::Variant::str("You were pulled by "+s.name)});
        return true;
    }
    if(command=="/unaccess") { lock_access::unaccess_dialog(peer); return true; }
    if(command=="/help" || command=="/commands") {
        say(peer,"Session movement grants: /doublejump 0 or 1, /jumpflags 0..7.");
        say(peer,"World commands: /warp NAME, /who, /msg NAME MESSAGE, /weather ID, /respawn.");
        say(peer,"Owner commands: /kick NAME, /ban NAME, /pull NAME, /uba, /kickall.");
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
