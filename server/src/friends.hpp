// SPDX-License-Identifier: MIT
// Friends (ClientFriend / FriendsDB, dialogs.md section 7) and the other-player
// wrench menu (section 5). Links are kept in memory by user id; there is no database.
#pragma once
namespace dialogs {
struct FriendState {
    std::set<uint32_t> friends, ignored;
    uint32_t pending=0;                 // one outstanding request per player
    bool show_location=true, notifications=true; // inverted settings bits 0x20000 / 0x40000
    std::string name;
};
inline std::map<uint32_t,FriendState> friend_db;
constexpr size_t max_friends=400;   // config max_friends|400
constexpr bool warp_to_friend_enabled=true;
inline std::set<uint32_t> online_seen; // last periodic snapshot for FRIEND ALERT

struct Online { ENetPeer* peer; Session* session; std::string world; };
inline std::optional<Online> find_online(uint32_t user) {
    for(auto& [name,other]:worlds.rooms) for(auto& [p,player]:other.players)
        if(player->user_id()==user && p->state==ENET_PEER_STATE_CONNECTED) return Online{p,player,name};
    return {};
}
inline FriendState& friends_of(const Session& s) {
    auto& state=friend_db[s.user_id()];
    state.name=s.name;
    return state;
}
inline std::string friend_name(uint32_t user) {
    auto found=friend_db.find(user);
    return found==friend_db.end() || found->second.name.empty()?"#"+std::to_string(user):found->second.name;
}
// ClientFriend::OnEvent @00717f30, driven here by every received packet instead of a timer.
inline void poll_friend_alerts() {
    std::set<uint32_t> online;
    for(auto& [name,other]:worlds.rooms) for(auto& [p,player]:other.players)
        if(p->state==ENET_PEER_STATE_CONNECTED) online.insert(player->user_id());
    if(online==online_seen) return;
    auto notify=[&](uint32_t user,bool on) {
        for(auto& [owner,state]:friend_db) {
            if(!state.friends.count(user) || !state.notifications) continue;
            auto target=find_online(owner);
            if(!target) continue;
            say(target->peer,"`3FRIEND ALERT:`` "+friend_name(user)+(on?" has `2logged on``.":" has `4logged off``."));
            sfx(target->peer,on?"audio/friend_logon.wav":"audio/friend_logoff.wav");
        }
    };
    for(auto user:online) if(!online_seen.count(user)) notify(user,true);
    for(auto user:online_seen) if(!online.count(user)) notify(user,false);
    online_seen=std::move(online);
}
// FriendsDB::AddFriendLink @008a5310 twice; ClientFriend::Add @0071e000.
inline void add_friend_link(const Session& a,ENetPeer* pa,const Session& b,ENetPeer* pb) {
    auto& left=friends_of(a); auto& right=friends_of(b);
    left.friends.insert(b.user_id()); right.friends.insert(a.user_id());
    left.pending=right.pending=0;
    for(auto [peer,other]:{std::pair{pa,&b},std::pair{pb,&a}}) {
        say(peer,"`3FRIEND ADDED:`` You're now friends with "+other->name+"!");
        sfx(peer,"audio/love_in.wav");
    }
}
// ClientFriend::OnInitiateFriendRequest @0071e5c0.
inline void request_friend(ENetPeer* peer,Session& s,ENetPeer* other,Session& target) {
    auto& mine=friends_of(s); auto& theirs=friends_of(target);
    const auto me=s.user_id(), them=target.user_id();
    if(theirs.ignored.count(me) || target.ignored.count(s.id)) { bubble(peer,s,"`5[``Sorry, but "+target.name+" is totally ignoring you.`5]``"); return; }
    if(mine.ignored.count(them) || s.ignored.count(target.id)) { bubble(peer,s,"`5You can't friend someone you're already ignoring.``"); return; }
    if(mine.friends.count(them)) { bubble(peer,s,"That's already my friend!"); return; }
    if(mine.friends.size()>=max_friends) { bubble(peer,s,"You've got too many friends!  Remove some old ones maybe?"); return; }
    if(theirs.friends.size()>=max_friends) { bubble(peer,s,"Hmm, that player has already reached the maximum friends allowed."); return; }
    if(theirs.pending==me) { add_friend_link(s,peer,target,other); return; }
    const float dx=(s.x+10)-(target.x+10), dy=(s.y+15)-(target.y+15);
    if(std::sqrt(dx*dx+dy*dy)>96) { bubble(peer,s,"`5[```4Too far away`` - Stand closer to "+target.name+" first!`5]``"); return; }
    mine.pending=them;
    bubble(peer,s,"`5[``Friend request sent to "+target.name+"`5]``");
    say(other,"`3FRIEND REQUEST:`` You've received a `wfriend request`` from "+s.name
        +"! To accept, click the `wwrench by his/her name`` and then choose `wAdd as friend``.");
    sfx(other,"audio/tip_start.wav");
}
// ClientFriend::ShowFriendMenu @0071c7a0.
inline std::string friends_script(const Session& s,bool all) {
    const auto& state=friends_of(s);
    std::string online_rows, offline_rows;
    unsigned online=0;
    for(auto user:state.friends) {
        if(auto found=find_online(user)) { ++online; online_rows+="add_button|"+std::to_string(user)+"|`2ONLINE: ``"+found->session->name+"|0|0|\n"; }
        else if(all) offline_rows+="add_button|"+std::to_string(user)+"|`4OFFLINE: ``"+friend_name(user)+"|0|0|\n";
    }
    std::string script="set_default_color|`o\nadd_label_with_icon|big|"+std::to_string(online)+" of "+std::to_string(state.friends.size())
        +" `wFriends Online``|left|1366|\nadd_spacer|small|\n";
    const auto rows=online+(all?state.friends.size()-online:0);
    script+=online_rows+offline_rows;
    if(rows>10) script+="add_button|close|`wClose``|noflags|0|0|\n";
    if(state.friends.empty()) script+="add_textbox|`oYou currently have no friends.  That's just sad.  To make some, click a person's wrench icon, then choose `5Add as friend``.``|left|\n";
    else if(!online) script+="add_textbox|`oNone of your friends are currently online.``|left|\n";
    script+="add_spacer|small|\n";
    if(all) {
        for(auto user:state.ignored) script+="add_button|"+std::to_string(user)+"|`4Stop ignoring "+friend_name(user)+"``|0|0|\n";
        if(state.ignored.empty()) script+="add_textbox|`oYou aren't currently ignoring anyone.``|left|\n";
    }
    script+="add_spacer|small|\n";
    if(!all) script+="add_button|friend_all|Show offline and ignored too|noflags|0|0|\n";
    return script+"add_button|friends_options|Friend Options|noflags|0|0|\nadd_button||Close|noflags|0|0|\nend_dialog|friends|||\n";
}
// ShowEditFriend @00719af0.
inline std::string friend_page_script(const Session& s,uint32_t user) {
    const auto found=find_online(user);
    const auto name=found?found->session->name:friend_name(user);
    std::string script="set_default_color|`o\nadd_label_with_icon|big|`w"+name+"`` ("+(found?"`2online``":"`4offline``")+")|left|1366|\nadd_spacer|small|\nembed_data|friendID|"+std::to_string(user)+"\n";
    if(!found) script+="add_textbox|`o"+name+" is `4offline``.|left|\n";
    else {
        if(friend_db[user].show_location) {
            script+="add_textbox|`o"+name+" is `2online`` now in the world `5"+found->world+"``.|left|\n";
            if(warp_to_friend_enabled) script+="add_spacer|small|\nadd_button|goto|Warp to `5"+found->world+"``|noflags|0|0|\n";
        } else script+="add_textbox|`o"+name+" is `2online`` now, but has not made his/her location public to friends.|left|\n";
        script+="add_button|msg|`5Send message``|noflags|0|0|\n";
    }
    (void)s;
    return script+"add_spacer|small|\nadd_button|remove|Remove as friend|noflags|0|0|\nadd_button|back|Back|noflags|0|0|\nend_dialog|friends_edit|||\n";
}
inline std::string friend_options_script(const Session& s) {
    const auto& state=friends_of(s);
    return std::string("set_default_color|`o\nadd_label_with_icon|big|`wFriend Options``|left|1366|\n")
        +"add_checkbox|checkbox_public|Show location to friends|"+(state.show_location?"1":"0")+"\n"
        +"add_checkbox|checkbox_notifications|Show friend notifications|"+(state.notifications?"1":"0")+"\n"
        +"add_button|back|OK|noflags|0|0|\nend_dialog|friends_options|||\n";
}
// WarpToFriend @007183f0.
inline void warp_to_friend(ENetPeer* peer,Session& s,uint32_t user) {
    if(!friends_of(s).friends.count(user)) { overlay(peer,"That user is no longer your friend.  People can be cruel."); return; }
    auto found=find_online(user);
    if(!found) { overlay(peer,"That user is no longer online."); return; }
    if(!friend_db[user].show_location) { overlay(peer,"Some friends don't want to be found."); return; }
    if(found->world.empty()) { overlay(peer,"Hmm, my friend isn't in a world right now."); return; }
    if(found->world==travel::world()) { overlay(peer,"You want to warp to the same world you're in?  That's illogical, captain."); return; }
    overlay(peer,"Moving to friend location (`2"+found->world+"``) ...");
    sfx(peer,"audio/object_spawn.wav");
    transfer(peer,s,found->world,"");
}
inline uint32_t embedded_friend(const Fields& f) {
    long long id=0;
    return integer(value(f,"friendID"),id) && id>0 && id<=INT32_MAX?uint32_t(id):0;
}
inline bool handle_friends(ENetPeer* peer,Session& s,const Fields& f) {
    const auto action=value(f,"action");
    const auto dialog=action=="dialog_return"?value(f,"dialog_name"):"";
    const auto button=value(f,"buttonClicked");
    auto& state=friends_of(s);
    if(dialog=="socialportal" && button=="showfriend") { show(peer,friends_script(s,false)); return true; }
    if(dialog=="friends") {
        long long id=0;
        if(button=="friend_all") show(peer,friends_script(s,true));
        else if(button=="friends_options") show(peer,friend_options_script(s));
        else if(integer(button,id) && id>0) {
            const auto user=uint32_t(id);
            if(state.friends.count(user)) show(peer,friend_page_script(s,user));
            else if(state.ignored.count(user)) show(peer,"set_default_color|`o\nadd_label_with_icon|big|`4Remove ignore``|left|1366|\nadd_textbox|`oAre you sure you wish to stop ignoring "
                +friend_name(user)+"?|left|\nadd_button|remove|`4Remove ignore``|noflags|0|0|\nembed_data|friendID|"+std::to_string(user)
                +"\nadd_button|back|Back|noflags|0|0|\nend_dialog|friends_remove|||\n");
        }
        return true;
    }
    if(dialog=="friends_options") {
        state.show_location=value(f,"checkbox_public")!="0";
        state.notifications=value(f,"checkbox_notifications")!="0";
        show(peer,friends_script(s,false));
        return true;
    }
    if(dialog=="friends_edit" || dialog=="friends_message" || dialog=="friends_remove" || dialog=="friends_remove_finish") {
        const auto user=embedded_friend(f);
        if(button=="back" || dialog=="friends_remove_finish") { show(peer,friends_script(s,false)); return true; }
        if(!user) return true;
        if(dialog=="friends_edit" && button=="goto") { warp_to_friend(peer,s,user); return true; }
        if(dialog=="friends_edit" && button=="msg") {
            // ShowMessageFriend @0071bf50.
            show(peer,"set_default_color|`o\nadd_label_with_icon|big|`5Message to ``"+friend_name(user)+"|left|660|\nadd_text_input|text|||80|left|\nembed_data|friendID|"
                +std::to_string(user)+"\nadd_button|send|`5Send``|noflags|0|0|\nadd_button|back|Back|noflags|0|0|\nend_dialog|friends_message|||\n");
            return true;
        }
        if(dialog=="friends_edit" && button=="remove") {
            // ShowRemoveFriend @0071b7d0.
            show(peer,"set_default_color|`o\nadd_label_with_icon|big|`4Remove Friend``|left|1366|\nadd_textbox|`oAre you sure you wish to `4remove`` "+friend_name(user)
                +" as a friend?|left|\nadd_button|remove|`4Remove Friend``|noflags|0|0|\nembed_data|friendID|"+std::to_string(user)
                +"\nadd_button|back|Back|noflags|0|0|\nend_dialog|friends_remove|||\n");
            return true;
        }
        if(dialog=="friends_message" && button=="send") {
            // HandleFriendsMessage @0071ac30: a private /msg.
            const auto text=strip_dangerous(field(f,"text"));
            if(text.empty() || text.size()>80) return true;
            auto found=find_online(user);
            if(!found) { say(peer,"`4[```5Uh oh, that user has logged off!`4]``"); return true; }
            say(peer,"`6/msg /"+found->session->name+" "+text+"``");
            if(!found->session->ignored.count(s.id) && !friend_db[user].ignored.count(s.user_id())) say(found->peer,"From "+s.name+": "+text);
            return true;
        }
        if(dialog=="friends_remove" && button=="remove") {
            // ShowFriendRemoved @0071f230 / FriendsDB::RemoveFriendLink @008a5a50.
            if(state.ignored.erase(user)) {
                show(peer,"set_default_color|`o\nadd_label_with_icon|big|`4Ignore removed``|left|1366|\nadd_textbox|`oOk, you will now be able to see chat from "
                    +friend_name(user)+".|left|\nadd_button|back|OK|noflags|0|0|\nend_dialog|friends_remove_finish|||\n");
                if(auto found=find_online(user)) s.ignored.erase(found->session->id);
                return true;
            }
            if(!state.friends.erase(user)) return true;
            friend_db[user].friends.erase(s.user_id());
            show(peer,"set_default_color|`o\nadd_label_with_icon|big|`4Friend removed``|left|1366|\nadd_textbox|`oOk, you are no longer friends with "
                +friend_name(user)+".|left|\nadd_button|back|OK|noflags|0|0|\nend_dialog|friends_remove_finish|||\n");
            if(auto found=find_online(user)) say(found->peer,"`3FRIEND ALERT:`` "+s.name+" has removed you as a friend.");
            return true;
        }
        return true;
    }
    return false;
}

// Other-player menu: OnRequestPlayerPopUpDialog @0062bc70 with the 5.63 extra buttons
// this server already offered (message, clothes, ignore, report).
inline bool can_kick(const Session& actor,const Session& target) {
    // HasPermissionToKick @005196c0: the target's tile is governed by a lock the actor controls.
    const auto& game=room().game;
    const int x=std::clamp(int((target.x+10)/32),0,99), y=std::clamp(int((target.y+15)/32),0,59);
    const auto index=size_t(y*100+x);
    if(game.lock_at(index)) return false;
    const auto controller=game.controlling_lock(index);
    if(!controller) return false;
    const auto lock=game.lock_at(*controller);
    return lock && lock->owner==int32_t(actor.user_id()) && lock->owner!=int32_t(target.user_id());
}
inline bool can_world_ban(const Session& actor,const Session& target) {
    // HasPermissionToWorldBan @005197a0: the actor owns the World Lock.
    const auto& game=room().game;
    const auto world=game.world_lock();
    if(!world || !game.lock_at(*world)) return false;
    return game.lock_at(*world)->owner==int32_t(actor.user_id()) && !game.can_edit(*world,int32_t(target.user_id()));
}
inline std::string player_menu_script(const Session& s,const Session& target) {
    const auto embed="embed_data|netID|"+std::to_string(target.id)+"\n";
    std::string script="set_default_color|`o\n"+embed+"add_label_with_icon|big|`w"+target.name+" (`2"+std::to_string(target.level)+"``)``|left|18|\n"+embed
        +"add_spacer|small|\nadd_button|trade|`wTrade``|noflags|0|0|\nadd_button|sendpm|Send Message|noflags|0|0|\n"
        "add_textbox|(No Battle Leash equipped)|left|\n";
    if(can_kick(s,target)) script+="add_button|kick|`4Kick``|noflags|0|0|\nadd_button|pull|`5Pull``|noflags|0|0|\n";
    if(can_world_ban(s,target)) script+="add_button|worldban|`4World Ban``|noflags|0|0|\n";
    const auto& state=friend_db[s.user_id()];
    if(!state.friends.count(target.user_id())) script+="add_button|friend_add|`wAdd as friend``|noflags|0|0|\n";
    return script+"add_button|show_clothes|View worn clothes|noflags|0|0|\nadd_button|ignore_player|Ignore Player|noflags|0|0|\n"
        "add_button|report_player|Report Player|noflags|0|0|\nadd_spacer|small|\nend_dialog|popup||Continue|\nadd_quick_exit|\n";
}
inline bool handle_player_menu(ENetPeer* peer,Session& s,const Fields& f) {
    const auto action=value(f,"action");
    const auto dialog=action=="dialog_return"?value(f,"dialog_name"):"";
    if(action!="wrench" && dialog!="popup") return false;
    auto raw=action=="wrench"?value(f,"netid"):value(f,"netID");
    if(raw.empty() && field(f,"").rfind("netid|",0)==0) raw=field(f,"").substr(6);
    long long id=0;
    if(!integer(raw,id) || id<=0 || uint32_t(id)==s.id) return false;
    const auto button=value(f,"buttonClicked");
    if(dialog=="popup" && button!="friend_add" && button!="kick" && button!="pull" && button!="worldban") return false;
    ENetPeer* other=nullptr;
    auto* target=player_by_net(uint32_t(id),&other);
    if(!target || target->phase!=Phase::world) { bubble(peer,s,"Hmm, that person left."); return true; }
    if(action=="wrench") { show(peer,player_menu_script(s,*target)); return true; }
    if(button=="friend_add") { request_friend(peer,s,other,*target); return true; }
    // Button effects re-check permission and reuse the owner moderation commands.
    if(button=="worldban") {
        if(!can_world_ban(s,*target)) { overlay(peer,"Can't `4world ban``, is no longer in a locked area you control!"); return true; }
        server_command(peer,s,"/ban "+target->name); return true;
    }
    if(!can_kick(s,*target)) {
        overlay(peer,button=="kick"?"Can't `4kick``, is no longer in a locked area you control!":"Can't `5pull``, is no longer in a locked area you control!");
        return true;
    }
    server_command(peer,s,(button=="kick"?"/kick ":"/pull ")+target->name);
    return true;
}
}
