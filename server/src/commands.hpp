// SPDX-License-Identifier: MIT
#pragma once

// Commands that require the server directory, as opposed to a single inventory.
static bool server_command(ENetPeer* peer, Session& s, const std::string& text) {
    using V=wire::Variant;
    if(growch_command(peer,s,text) || side::command(peer,s,text)) return true;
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
    return false;
}
// Commands every player may use (GameClient::ProcessSlashCommand @00558c30 player list).
static bool player_command(ENetPeer* peer, Session& s, const std::string& text) {
    std::istringstream in(text);
    std::string command, arg;
    in>>command;
    for(char& c:command) c=char(std::tolower(static_cast<unsigned char>(c)));
    std::string rest; std::getline(in>>std::ws,rest);
    { std::istringstream words(rest); words>>arg; }
    std::string after_arg;
    if(const auto space=rest.find(' '); space!=std::string::npos) after_arg=rest.substr(space+1);
    if(command=="/?" || command=="/help") {
        say(peer,">> Commands: /msg /status /broadcast /sb /cb /sdb /stats /top /ignore /time /who /me /radio /uba /r /go /rgo /pull /kick /kickall /ban /wave /dance /love /sleep /facepalm /fp /yes /no /renderworld /omg /idk /shrug /trade /furious /rolleyes /unaccess /report /rate /friends /news"
            +std::string(super_supporter(s)?" /warp /hidestatus":""));
        if(peer->address.host==inet_addr("127.0.0.1")) server_command(peer,s,"/help");
        return true;
    }
    if(command=="/msg") { session_rules::private_msg(peer,s,arg,after_arg); return true; }
    if(command=="/r") {
        if(rest.empty()) say(peer,"Usage: /r <`$your message``> - This will send a private message to the last person who sent you a message. Use /msg to talk to somebody new!");
        else session_rules::reply(peer,s,rest);
        return true;
    }
    if(command=="/go" || command=="/rgo") {
        const auto& mine=session_rules::social_state[s.user_id()];
        const auto target=command=="/go"?mine.broadcast_world:mine.from_world;
        if(target.empty()) say(peer,command=="/go"?"Nobody has broadcast anything yet.":"Nobody has sent you a private message yet.");
        else transfer(peer,s,target,"");
        return true;
    }
    if(command=="/broadcast" || command=="/bc") { session_rules::broadcast(peer,s,"BC",rest); return true; }
    if(command=="/sb") {
        if(!rest.empty() && rest.find_first_not_of("0123456789")==std::string::npos) say(peer,"`5/sb`` should have letters , Did you mean `5/cb``?");
        else session_rules::broadcast(peer,s,"SB",rest);
        return true;
    }
    if(command=="/cb") {
        size_t count=0;
        if(arg.empty() || arg.find_first_not_of("0123456789")!=std::string::npos || arg.size()>8) {
            say(peer,"`5/cb`` allows you to broadcast to a specific # of people.  Usage: `5/cb <people to hit> <message>``.  It will max out at the current people online.  `5/cb <person count>`` with no other parms will show the cost to send to that many people.");
            return true;
        }
        count=std::stoul(arg);
        if(count<=session_rules::weak_broadcast_range) { say(peer,"`6>> The minimum users you can CB to is `51001``.``"); return true; }
        session_rules::broadcast(peer,s,"CB",after_arg,count); return true;
    }
    if(command=="/radio") {
        auto& mine=session_rules::social_state[s.user_id()];
        mine.radio=!mine.radio;
        say(peer,mine.radio?"Radio enabled, `2you can now see`` public broadcasts.":"Radio disabled, `4you now won't see`` public broadcasts.");
        return true;
    }
    if(command=="/who") {
        std::string names;
        for(const auto& [other,player]:room().players) {
            if(other->state!=ENET_PEER_STATE_CONNECTED) continue;
            names+=(names.empty()?"":", ")+player->name;
            session_rules::bubble_to(peer,player->id,player->name);
        }
        say(peer,"`wWho's in `$"+travel::world()+"``:`` "+names);
        return true;
    }
    if(command=="/me") {
        if(rest.empty()) { say(peer,"`6>> Type `5/me looks around suspiciously`` or any other text, useful for role playing."); return true; }
        if(playmod_manager::has(s,21) || playmod_api::active(side::key_of(s),playmod_api::duct_tape,side::now_ms())) {
            say(peer,"`6>> The tape on your mouth stops you from being expressive.``"); return true;
        }
        if(session_rules::peasant(peer,s)) return true;
        if(session_rules::spam(s,session_rules::rating(rest))) { say(peer,session_rules::spam_text); return true; }
        const auto line="`p<`#"+s.name+" "+session_rules::clean(rest)+"``p>``";
        const bool shadow=session_rules::looks_like_bot(rest);
        for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED && !player->ignored.count(s.id)) {
            if(shadow && other!=peer) continue;
            call(other,{wire::Variant::str("OnTalkBubble"),wire::Variant::sint(s.id),wire::Variant::str(line),wire::Variant::sint(0)});
            say(other,line);
        }
        return true;
    }
    // OnAction emotes: canonical names and aliases; busy players cannot emote.
    static const std::map<std::string,std::string> emotes={
        {"/wave","/wave"},{"/love","/love"},{"/kiss","/love"},{"/troll","/troll"},{"/cheer","/cheer"},
        {"/sleep","/sleep"},{"/yes","/yes"},{"/omg","/omg"},{"/no","/no"},{"/facepalm","/fp"},{"/fp","/fp"},
        {"/idk","/idk"},{"/shrug","/idk"},{"/foldarms","/fold"},{"/fa","/fold"},{"/fold","/fold"},{"/stubborn","/fold"},
        {"/rolleyes","/rolleyes"},{"/eyeroll","/rolleyes"},{"/furious","/furious"},{"/dance","/dance"}};
    if(const auto emote=emotes.find(command); emote!=emotes.end()) {
        if(session_rules::busy(s) || s.respawn_at || session_rules::peasant(peer,s)) return true; // ProcessSlashCommand 0055a24a
        static const std::set<std::string> filtered={"/no","/fp","/idk","/fold","/rolleyes","/furious","/dance"};
        if(filtered.count(emote->second) && session_rules::spam(s,1.0)) return true;
        side_emoted(s,emote->second);
        // La Vida De La Fiesta: dancing with the guitar and the sombrero, ProcessSlashCommand @0055b206.
        if(emote->second=="/dance" && s.clothing[5]==0x622 && s.clothing[0]==0x2c6) late::credit(s,64,1,true);
        for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED && !player->ignored.count(s.id))
            call_target(other,s.id,{wire::Variant::str("OnAction"),wire::Variant::str(emote->second)});
        return true;
    }
    static const std::map<std::string,std::string> faces={{"/wink",";)"},{"/mad",">:("},{"/sad",":("},{"/laugh",":D"},
        {"/lol",":D"},{"/smile",":)"},{"/cry",":'("}};
    if(const auto face=faces.find(command); face!=faces.end()) {
        if(session_rules::busy(s) || session_rules::spam(s,1.0)) return true;
        for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED && !player->ignored.count(s.id))
            call(other,{wire::Variant::str("OnTalkBubble"),wire::Variant::sint(s.id),wire::Variant::str(face->second),wire::Variant::sint(0)});
        return true;
    }
    if(command=="/trade") {
        if(arg.empty()) { say(peer,"To trade with a specific person in this world, do `2/trade <``full or partial name`2>``"); return true; }
        if(modern_trade::sides.count(peer)) { say(peer,"You'd better cancel your current trade first."); return true; }
        for(const auto& [other,player]:room().players) {
            if(other==peer || other->state!=ENET_PEER_STATE_CONNECTED || grow_key(player->name).rfind(grow_key(arg),0)!=0) continue;
            if(modern_trade::sides.count(other)) { session_rules::bubble_to(peer,s.id,"That person is busy."); return true; }
            std::map<std::string,std::string> fields{{"action","dialog_return"},{"dialog_name","popup"},
                {"buttonClicked","trade"},{"netID",std::to_string(player->id)}};
            modern_trade::handle(peer,s,fields,{});
            return true;
        }
        say(peer,"There's nobody here by that name.");
        return true;
    }
    if(command=="/ignore") {
        if(arg.empty()) { say(peer,"Type `5/ignore`` <`5name``> to mute them. (You can unmute people using the `5Friends List``)"); return true; }
        for(const auto& [other,player]:room().players) {
            if(other->state!=ENET_PEER_STATE_CONNECTED || grow_key(player->name).rfind(grow_key(arg),0)!=0) continue;
            if(player==&s) { say(peer,"You can't ignore yourself."); return true; }
            if(s.friends.count(player->id)) { say(peer,"You can't ignore a friend."); return true; }
            if(s.ignored.count(player->id)) { say(peer,player->name+" is already ignored."); return true; }
            if(s.ignored.size()>=100) { say(peer,"You can't ignore any more people."); return true; } // max_ignores
            s.ignored.insert(player->id); say(peer,"Ignored "+player->name+"."); return true;
        }
        say(peer,"There's nobody here by that name.");
        return true;
    }
    if(command=="/fc") {
        auto& mine=session_rules::social_state[s.user_id()];
        const auto t=session_rules::now();
        if(mine.last_friendcast && t<mine.last_friendcast+60000) {
            say(peer,"Oops, you'll have to wait "+std::to_string((mine.last_friendcast+60000-t+999)/1000)+" seconds before you can Friendcast again."); return true;
        }
        unsigned sent=0;
        for(auto& [name,other_room]:worlds.rooms) for(auto& [other,player]:other_room.players)
            if(other->state==ENET_PEER_STATE_CONNECTED && s.friends.count(player->id)) {
                say(other,"`3 >> Friendcast from `5"+s.name+"``: "+rest); ++sent;
            }
        if(!sent) say(peer,">> `3None of your friends are online right now!");
        else mine.last_friendcast=t;
        return true;
    }
    if(command=="/mods") { say(peer,"Mods online: (none)"); return true; }
    if(command=="/time") {
        const auto t=std::time(nullptr); char buffer[64];
        std::strftime(buffer,sizeof buffer,"%H:%M:%S %Y-%m-%d",std::gmtime(&t));
        say(peer,std::string("Server time is `w")+buffer+"`` (UTC).");
        return true;
    }
    if(command=="/stats" || command=="/status") {
        say(peer,"`wLevel "+std::to_string(s.level)+"``, `w"+std::to_string(s.xp)+"/"+std::to_string(gameplay::World::xp_needed(s.level))
            +"`` XP, `w"+std::to_string(s.mock_gems)+"`` gems, `w"+std::to_string(session_rules::online())+"`` players online.");
        return true;
    }
    for(const char* owner:{"/kick","/ban","/pull","/uba","/kickall","/unaccess"})
        if(command==owner) return server_command(peer,s,text);
    return false;
}
