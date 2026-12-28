// SPDX-License-Identifier: MIT
// In-memory interactions for one isolated world. No external messaging or reports.
#pragma once
static bool lock_reach(const Session&,int,int);
namespace social {
using V=wire::Variant;
static void dialog(ENetPeer* peer,const std::string& script) {
    call(peer,{V::str("OnDialogRequest"),V::str(script)});
}
static void warp(Session& s,int x,int y) {
    s.x=float(x*32); s.y=float(y*32); s.movement.clear();
    broadcast_target(s.id,{V::str("OnSetPos"),V::vec2(s.x,s.y)});
}
// 29 completes the native zoom/freeze sequence. Knockback still uses OnSetPos.
static void door_arrival(Session& s,int x,int y,bool teleport) {
    s.x=float(x*32); s.y=float(y*32); s.movement.clear();
    auto packet=wire::use_door(s.id,s.x,s.y,teleport);
    for(auto& [peer,player]:room().players)
        if(peer->state==ENET_PEER_STATE_CONNECTED) send_bytes(peer,packet);
}
static bool near_tile(const Session& s,unsigned x,unsigned y,float moved=0) {
    return !s.respawn_at && x<100 && y<60 && std::abs(s.x+10-(x*32+16))<=48+moved && std::abs(s.y+15-(y*32+16))<=48+moved;
}
#include "modern_special.hpp"
static void activate(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    // The request carries no position, and a moving client reports one only every half second.
    // Until then it can fall at 400 px/s: a door walked into would never answer.
    constexpr float unreported=200;
    if(!near_tile(s,x,y,unreported)) return;
    unsigned index=x+y*100;
    auto item=room().game.foreground[index];
    if((action_of(item)==52 || item==2994 || item==4368) && side_use_door(peer,s,index)) return; // Game Flag / Game Goal (game_battle.hpp)
    if(item==410 || action_of(item)==27) {
        s.checkpoint=int(index);
        call_target(peer,s.id,{V::str("SetRespawnPos"),V::uint(index)});
    } else if(door_item(item)) {
        use_door(peer,s,index);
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
    call_target(peer,s.id,{V::str("OnChangeSkin"),V::uint(character_state::skin(s))});
    call_target(peer,s.id,{V::str("OnCountryState"),V::str(s.country)});
    const auto& c=s.clothing;
    call_target(peer,s.id,{V::str("OnSetClothing"),V::vec3(c[0],c[1],c[2]),V::vec3(c[3],c[4],c[5]),V::vec3(c[6],c[7],c[8]),V::uint(character_state::skin(s)),V::vec3(s.progress.artifact,1,0)});
    character_state::send(peer,s);
}
static void self_menu(ENetPeer* peer,const Session& s) {
    dialog(peer,"add_popup_name|WrenchMenu|\nadd_player_info|`2"+safe_name(s.name)+"``|"+std::to_string(s.level)+"|"+std::to_string(s.xp)+"|"+std::to_string(gameplay::World::xp_needed(s.level))+"|\n"
        +lock_offer_button(s)+"add_spacer|small|\nadd_button|renew_pvp_license|Get Card Battle License|noflags|0|0|\nadd_spacer|small|\n"
        "add_custom_button|set_online_status|image:|\n"
        "add_custom_button|wardrobe_customization|image:|\n"
        "add_custom_button|seed_diary_customization|image:|\n"
        "add_custom_button|notebook_edit|image:|\n"
        "add_custom_button|goals|image:|\n"
        "add_custom_button|bonus|image:|\n"
        "add_custom_button|my_worlds|image:|\n"
        "add_custom_button|alist|image:|\n"
        "add_custom_button|emojis|image:|\n"
        "add_custom_button|marvelous_missions|image:|\n"
        "add_custom_button|title_edit|image:|\n"
        "add_custom_button|trade_scan|image:|\n"
        "add_custom_button|pets|image:|\n"
        "add_custom_button|wrench_customization|image:|\n"
        "add_custom_button|open_worldlock_storage|image:|\n"
        +side_self_buttons(s)+"add_spacer|small|\nadd_textbox|Surgeon Level: 0|left|\n"+side_self_lines(s)+"end_dialog|popup||Continue|\nadd_quick_exit|\n");
}
static bool handle(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    if(s.phase!=Phase::world || !room().players.count(peer)) return false;
    auto action=field(f,"action");
    if(action=="dialog_return" && finish_tile_edit(peer,s,f)) return true;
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
        if(!near_tile(s,54,24) || room().game.foreground[2454]!=1682) return true;
        if(button=="button1") door_arrival(s,46,24,false);
        else say(peer,"The door stays closed.");
        return true;
    }
    if(action!="wrench" && !(action=="dialog_return" && (which=="popup" || which=="fixture_pm"))) return false;
    auto raw=field(f,"netid");
    if(raw.empty() && field(f,"").rfind("netid|",0)==0) raw=field(f,"").substr(6);
    if(action=="dialog_return") raw=field(f,"netID");
    auto id=modern_trade::number(raw);
    if(id==s.id || !id) return false;
    for(const auto& [other,p]:room().players) {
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
                "add_button|report_player|Report Player|noflags|0|0|\n"+side_wrench_extra(s,*p)+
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
            std::string clothes;
            for(auto id:p->clothing) if(id) clothes+=id==370?"Cargo Shorts ":"Item #"+std::to_string(id)+" ";
            dialog(peer,"add_label|big|"+name+"|left|\nadd_textbox|"+(clothes.empty()?"No clothing equipped":clothes)+"|left|\nend_dialog|clothes|Close||\n");
        } else if(button=="report_player") say(peer,"Reporting is unavailable on the private fixture.");
        return true;
    }
    say(peer,"Player left the world.");
    return true;
}
}
