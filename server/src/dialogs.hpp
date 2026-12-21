// SPDX-License-Identifier: MIT
// Entry points for the reference dialogs. session.hpp calls these hooks before its
// own handlers; each returns true when it consumed the packet.
#pragma once
#include "inventory_dialogs.hpp"
#include "tile_dialogs.hpp"
#include "growid_dialog.hpp"
#include "friends.hpp"
#include "containers.hpp"
#include "tile_families.hpp"
#include "cooking.hpp"
#include "spirit_storage.hpp"
#include "steam.hpp"
#include "display_tiles.hpp"
#include "tiles_machines.hpp"
namespace dialogs {
// ClientDialog::OnDialogReturn @0062ff30 dispatch for the dialogs implemented here.
inline bool handle_text(ENetPeer* peer,Session& s,const wire::Items& items,const Fields& f) {
    catalog=&items;
    poll_friend_alerts();
    if(handle_grow_id(peer,s,f)) return true;
    if(s.phase!=Phase::world || !room().players.count(peer)) return false;
    if(value(f,"action")=="dialog_return") {
        const auto name=value(f,"dialog_name");
        if(name=="sign_edit") { finish_sign(peer,s,f); return true; }
        if(name=="door_edit") { finish_door(peer,s,f); return true; }
        if(name=="password_reply") { finish_password(peer,s,f); return true; }
        long long tx=0, ty=0;
        const bool fixture=name=="boombox_edit" && integer(value(f,"tilex"),tx) && integer(value(f,"tiley"),ty) && tx==53 && ty==24 && test_boombox(2453);
        if(!fixture && (name=="gateway_edit" || name=="switcheroo_edit" || name=="boombox_edit" || name=="race_edit")) {
            finish_flags(peer,s,f,name); return true;
        }
        if(containers::reply(peer,s,f)) return true;
        if(families::reply(peer,s,f)) return true;
        if(cooking::reply(peer,s,f)) return true;
        if(displays::reply(peer,s,f)) return true;
        if(tiles_machines::reply(peer,s,f)) return true;
    }
    if(handle_inventory(peer,s,f)) return true;
    if(handle_friends(peer,s,f)) return true;
    if(handle_player_menu(peer,s,f)) return true;
    return false;
}
// Tile action (update 3): wrench dialogs, container use and container punches.
// Lock tiles are left to the lock dialog.
inline bool handle_tile(ENetPeer* peer,Session& s,unsigned tool,unsigned x,unsigned y) {
    if(x>=100 || y>=60 || s.respawn_at) return false;
    const auto index=y*100+x;
    if(room().game.lock_at(index)) return false;
    if(tool==32 && modern_trade::sides.count(peer)) {
        const auto& fg=room().game.foreground[index];
        if(fg && (containers::kind_of(fg)!=containers::none || sign_tile(fg) || door_tile(fg) || !flags_dialog_for(fg).empty()))
            modern_trade::finish(peer,s.name+" is too busy to trade.");
    }
    if(containers::tile(peer,s,tool,index)) return true;
    if(tool!=32 || !lock_reach(s,int(x),int(y))) return false;
    return wrench_tile_dialog(peer,s,index);
}
// Tile activation (update 7): a password door asks for its password.
inline bool activate(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    if(x>=100 || y>=60 || !social::near_tile(s,x,y)) return false;
    return password_prompt(peer,s,y*100+x);
}
}
