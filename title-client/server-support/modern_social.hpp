// SPDX-License-Identifier: MIT
// In-memory interactions for one isolated world. No external messaging or reports.
#pragma once
namespace social {
using V=wire::Variant;
static void dialog(ENetPeer* peer,const std::string& script) {
    call(peer,{V::str("OnDialogRequest"),V::str(script)});
}
static void warp(Session& s,int x,int y) {
    s.x=float(x*32); s.y=float(y*32); s.movement.clear();
    broadcast_target(s.id,{V::str("OnSetPos"),V::vec2(s.x,s.y)});
}
static bool near_tile(const Session& s,unsigned x,unsigned y) {
    return !s.respawn_at && x<100 && y<60 && std::abs(s.x+10-(x*32+16))<=48 && std::abs(s.y+15-(y*32+16))<=48;
}
static void activate(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    if(!near_tile(s,x,y)) return;
    unsigned index=x+y*100;
    auto item=test_game.foreground[index];
    if(item==410) {
        s.checkpoint=int(index);
        call_target(peer,s.id,{V::str("SetRespawnPos"),V::uint(index)});
    } else if(index==2446 && item==12) {
        warp(s,54,24);
        call(peer,{V::str("OnZoomCamera"),V::real(10000.f),V::uint(1000)});
    } else if(index==2454 && item==1682) {
        s.adventure=true;
        std::string script="add_label|big|Adventure Door|left|\nembed_data|tilex|54\nembed_data|tiley|24\n";
        for(int i=0;i<5;++i) script+="add_button|button"+std::to_string(i)+"|"+(i==1?"Click here!":"Don't click!")+"|noflags|0|0|\n";
        dialog(peer,script+"end_dialog|adventure_door|Cancel||\n");
    } else if(item==4722) {
        call(peer,{V::str("OnAddNotification"),V::str("interface/large/adventure.rttex"),V::str("Always double check your trade"),V::str("audio/gong.wav"),V::uint(0)});
    }
}
static void appearance(ENetPeer* peer,const Session& s) {
    call_target(peer,s.id,{V::str("OnChangeSkin"),V::uint(s.skin)});
    call_target(peer,s.id,{V::str("OnCountryState"),V::str(s.country)});
    call_target(peer,s.id,{V::str("OnSetClothing"),V::vec3(0,0,s.shorts?370.f:0.f),V::vec3(0,0,0),V::vec3(0,0,0),V::uint(s.skin),V::vec3(0,1,0)});
}
static bool handle(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    if(s.phase!=Phase::world || !world_players.count(peer)) return false;
    auto action=field(f,"action");
    if(action=="setSkin") {
        auto value=field(f,"color");
        if(value.empty() || value.size()>10 || value.find_first_not_of("0123456789")!=std::string::npos) return true;
        auto n=std::strtoull(value.c_str(),nullptr,10);
        if(n<=UINT32_MAX) {
            s.skin=uint32_t(n);
            broadcast_target(s.id,{V::str("OnChangeSkin"),V::uint(s.skin)});
        }
        return true;
    }
    auto button=field(f,"buttonClicked"), which=field(f,"dialog_name");
    if(action=="dialog_return" && which=="adventure_door") {
        if(!s.adventure) return true;
        s.adventure=false;
        if(!near_tile(s,54,24) || test_game.foreground[2454]!=1682) return true;
        if(button=="button1") warp(s,46,24);
        else say(peer,"The door stays closed.");
        return true;
    }
    if(action!="wrench" && !(action=="dialog_return" && (which=="popup" || which=="fixture_pm"))) return false;
    auto raw=field(f,"netid");
    if(raw.empty() && field(f,"").rfind("netid|",0)==0) raw=field(f,"").substr(6);
    if(action=="dialog_return") raw=field(f,"netID");
    auto id=modern_trade::number(raw);
    if(id==s.id || !id) return false;
    for(const auto& [other,p]:world_players) {
        if(p->id!=id || other->state!=ENET_PEER_STATE_CONNECTED) continue;
        const auto name=safe_name(p->name);
        auto embed="embed_data|netID|"+std::to_string(id)+"\n";
        if(action=="wrench") {
            // PID1240 remote popup. The fixture has no guild or level data.
            std::string script=embed+"add_label_with_icon|big|"+name+"|left|18|\n"+embed+
                "add_spacer|small|\n"
                "add_button|trade|Trade|noflags|0|0|\n"
                "add_button|sendpm|Send Message|noflags|0|0|\n"
                "add_textbox|(No Battle Leash equipped)|left|\n"
                "add_textbox|You need a valid license to battle!|left|\n"
                "add_button|friend_add|Add as friend|noflags|0|0|\n"
                "add_button|show_clothes|View worn clothes|noflags|0|0|\n"
                "add_button|ignore_player|Ignore Player|noflags|0|0|\n"
                "add_button|report_player|Report Player|noflags|0|0|\n"
                "add_spacer|small|\nend_dialog|popup||Continue|\nadd_quick_exit|\n";
            dialog(peer,script);
        } else if(which=="fixture_pm") {
            auto text=field(f,"message");
            if(text.empty() || text.size()>160 || p->ignored.count(s.id)) return true;
            say(other,"From "+safe_name(s.name)+": "+text);
            say(peer,"To "+name+": "+text);
        } else if(button=="sendpm") {
            dialog(peer,embed+"add_text_input|message|Message||160|\nend_dialog|fixture_pm|Cancel|Send|\n");
        } else if(button=="friend_add") {
            s.friends.insert(id);
            say(peer,"Added "+name+" to your session friends.");
        } else if(button=="ignore_player") {
            if(s.ignored.erase(id)) say(peer,"Unignored "+name);
            else {s.ignored.insert(id);say(peer,"Ignored "+name);}
        } else if(button=="show_clothes") {
            dialog(peer,"add_label|big|"+name+"|left|\nadd_textbox|"+(p->shorts?"Cargo Shorts":"No fixture clothing equipped")+"|left|\nend_dialog|clothes|Close||\n");
        } else if(button=="report_player") say(peer,"Reporting is unavailable on the private fixture.");
        return true;
    }
    say(peer,"Player left the world.");
    return true;
}
}
