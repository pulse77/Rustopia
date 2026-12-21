// SPDX-License-Identifier: MIT
// Drop, trash, trade-amount and item-info dialogs (dialogs.md section 2).
#pragma once
#include "../data/item_chi.hpp"
namespace dialogs {
// GameClient::OnDropItem @0054ddb0 random scam warnings (Random(5)).
inline const char* const drop_warnings[]={
    "add_textbox|`4Warning:`` Once you drop an item, it is no longer yours. Anyone can take it from you and we CANNOT return it!|left|",
    "add_textbox|`4Warning:`` If someone is asking you to drop items, they are DEFINITELY trying to scam you. Do not drop items in other players' worlds.|left|",
    "add_textbox|`4Warning:`` We cannot restore items you lose because you dropped them. Do not drop items you want to keep!|left|",
    "add_textbox|If you are trying to trade an item with another player, use your wrench on them instead to use our Trade System! `4Dropping items is not safe!``|left|",
    "add_textbox|`4Warning:`` Any player who asks you to drop items is scamming you. We cannot restore scammed items.|left|",
};
// OnRequestDropItemDialog @0061c900.
inline std::string drop_script(unsigned id,unsigned owned,int warning) {
    std::string script="set_default_color|`o\nadd_label_with_icon|big|`wDrop "+item_name(id)+"``|left|"+std::to_string(id)
        +"|\nadd_textbox|How many to drop?|left|\nadd_text_input|count||"+std::to_string(owned)+"|5|\nembed_data|itemID|"+std::to_string(id)+"\n";
    if(warning>=0 && warning<5) script+=std::string(drop_warnings[warning])+"\n";
    return script+"end_dialog|drop_item|Cancel|OK|\n";
}
// GetRecycleValues @008ae120: gems per item, the item's own fixed number (ItemInfo+0x90,
// data/item_data.hpp) or 0 to high by rarity.
struct Recycle { bool fixed=false; unsigned high=0; };
inline Recycle recycle_values(unsigned id) {
    const unsigned base=item_data::base_item(uint16_t(id&~1u),room().game.flags_of(uint16_t(id&~1u)));
    if(const auto fixed=room().game.item_table.recycle(uint16_t(base))) return {true,fixed>20000?0:fixed};
    const auto rarity=room().game.rarity_of(uint16_t(base));
    if(rarity==999) return {true,0};
    const bool grown=catalog && base+1<catalog->ingredients.size() && catalog->ingredients[base+1].first && catalog->ingredients[base+1].second;
    if(rarity==1 || !grown) return {};
    const unsigned high=rarity<31?(rarity>>2)*3>>2:rarity>>2;
    return {false,std::min(high,250u)};
}
// RecycleGemAmount @008ae270.
inline unsigned recycle_gems(unsigned id,unsigned count) {
    const auto v=recycle_values(id);
    if(v.fixed) return v.high*count;
    unsigned gems=0;
    while(count--) gems+=unsigned(side::random(20)==0)+unsigned(side::random_range(0,int(v.high)+1));
    return gems;
}
// OnRequestTrashItemDialog @0061d280. Supporters recycle.
inline std::string trash_script(unsigned id,unsigned owned,bool recycler=false) {
    if(recycler) {
        const auto v=recycle_values(id);
        return "set_default_color|`o\nadd_label_with_icon|big|`4Recycle`` `w"+item_name(id)+"``|left|"+std::to_string(id)
            +"|\nadd_label|small|You will get "+(v.fixed?"":"0-")+std::to_string(v.high)+" gems per item.|left|\nadd_textbox|How many to `4destroy``? (you have "
            +std::to_string(owned)+")|left|\nadd_text_input|count||0|5|\nembed_data|itemID|"+std::to_string(id)+"\nend_dialog|trash_item|Cancel|OK|\n";
    }
    return "set_default_color|`o\nadd_label_with_icon|big|`4Trash`` `w"+item_name(id)+"``|left|"+std::to_string(id)
        +"|\nadd_textbox|How many to `4destroy``? (you have "+std::to_string(owned)+")|left|\nadd_text_input|count||0|5|\nembed_data|itemID|"
        +std::to_string(id)+"\nend_dialog|trash_item|Cancel|OK|\n";
}
// HandleTrashItem @0061b980: second confirmation for untradeables and Diamond Locks.
inline std::string trash_confirm_script(unsigned id,unsigned count,bool recycler=false) {
    const auto warning=std::string("You are ")+(recycler?"recycling ":"trashing ")+(id==diamond_lock
        ?"`9DIAMOND LOCKS``. Are you absolutely sure you want to do this? There is no way to get your items back if you click yes."
        :"an `9UNTRADABLE`` item. Are you absolutely sure you want to do this? There is no way to get the item back if you click yes.");
    return "set_default_color|`o\nadd_label_with_icon|big|`4"+std::string(recycler?"Recycle":"Trash")+"`` "+std::to_string(count)+" `w"+item_name(id)+"``|left|"+std::to_string(id)
        +"|\nembed_data|itemID|"+std::to_string(id)+"\nembed_data|count|"+std::to_string(count)+"\nadd_textbox|"+warning
        +"|left|\nend_dialog|trash_item2|NO!|Yes, I am sure|\n";
}
// OnRequestItemInfoDialog @006296e0. Descriptions are not in the decoded catalog
// fields, so only the property lines are produced.
inline std::string info_script(unsigned id) {
    std::string text;
    const auto flags=room().game.flags_of(uint16_t(id));
    if(item_action(id)==19 && id>0) {
        text+="Plant this seed to grow a `w"+item_name(id-1)+"``";
        if(catalog && id<catalog->ingredients.size() && catalog->ingredients[id].first && catalog->ingredients[id].second)
            text+="<CR>To grow, splice a `w"+item_name(catalog->ingredients[id].first)+"`` with a `w"+item_name(catalog->ingredients[id].second)+"``.<CR>";
    }
    if(flags&gameplay::World::untradeable) text+="<CR>`1This item cannot be dropped or traded.``";
    if(flags&2) text+="<CR>`1This item has special properties you can adjust with the Wrench.``";
    if((flags&gameplay::World::seedless) && item_action(id)!=19) text+="<CR>`1This item never drops any seeds.``";
    if(text.empty()) text="`wAbout "+item_name(id)+"``";
    return "set_default_color|`o\nadd_label_with_ele_icon|big|`wAbout "+item_name(id)+"``|left|"+std::to_string(id)
        +"|"+std::to_string(itemdb::chi(uint16_t(id)))+"|\nadd_spacer|small|\nadd_textbox|"+text+"|left|\nadd_spacer|small|\nembed_data|itemID|"+std::to_string(id)
        +"\nend_dialog|continue||OK|\n";
}

// Front tile: half a tile toward the facing direction (±0.75*32 px from the centre).
inline std::optional<unsigned> front_tile(const Session& s) {
    const bool left=s.movement.size()>=20 && (wire::at32(s.movement.data()+16)&0x10);
    const float x=s.x+10+(left?-24.f:24.f), y=s.y+15;
    if(x<0 || y<0 || x>=3200 || y>=1920) return {};
    return unsigned(int(y)/32*100+int(x)/32);
}
enum class DropCheck { ok, ignore, refused };
// GameClient::OnDropItem @0054ddb0 rules 1-9 (checked before the dialog and on reply).
inline DropCheck check_drop(ENetPeer* peer,Session& s,unsigned id,long long count,unsigned& tile,bool dialog=false) {
    if(s.respawn_at) return DropCheck::ignore;
    if(session_rules::jammer_active(4758)) { // GameWorld::IsDropJammed @005895b0: a switched-on Mini-Mod
        bubble(peer,s,dialog?"The Mini-Mod says no dropping allowed in this world!":"The Mini-Mod says no dropping items in this world!");
        return DropCheck::refused;
    }
    if(modern_trade::sides.count(peer)) {
        modern_trade::finish(peer,"Canceling trade since `w"+s.name+"`` is so busy.");
        return DropCheck::ignore;
    }
    if(auto ended=modern_trade::ended.find(s.id); ended!=modern_trade::ended.end() && now_ms()<ended->second+5000) {
        bubble(peer,s,"You can't drop items right now."); return DropCheck::refused;
    }
    if(id>65535 || !id) return DropCheck::ignore;
    const auto owned=s.inventory.quantity(uint16_t(id));
    if(count<0) { bubble(peer,s,"Nice try.  You remind me of myself at that age."); return DropCheck::refused; }
    if(!owned || !count || count>owned) { log("DROP ignored: not owned or over-dropping"); return DropCheck::ignore; }
    if(fish(id) && count!=owned) { overlay(peer,"Please don't chop up the fish."); return DropCheck::refused; }
    if(unlimited(id) || untradeable(id) || id==world_key) {
        overlay(peer,"You can't drop that."); sfx(peer,"audio/cant_place_tile.wav"); return DropCheck::refused;
    }
    const auto front=front_tile(s);
    const auto& game=room().game;
    if(!front || (game.foreground[*front]<game.item_collision.size() && game.item_collision[game.foreground[*front]]==1)) {
        overlay(peer,"You can't drop that here, face somewhere with open space."); return DropCheck::refused;
    }
    unsigned stacks=0;
    for(const auto& [uid,d]:game.drops) if(d.item==id && gameplay::World::object_tile(d)==*front) ++stacks;
    if(stacks>=20) { overlay(peer,"You can't drop that here, find an emptier spot!"); return DropCheck::refused; }
    if(game.foreground[*front]==6) { overlay(peer,"You can't drop items on the white door."); return DropCheck::refused; }
    tile=*front;
    return DropCheck::ok;
}
inline bool (*drop_special)(ENetPeer*,Session&,unsigned,long long)=nullptr; // the Maw and the Bunny Egg; true = handled
inline void drop_item(ENetPeer* peer,Session& s,unsigned id,long long count,bool button) {
    if(!button && drop_special && drop_special(peer,s,id,count)) return;
    unsigned tile=0;
    if(check_drop(peer,s,id,button?1:count,tile,!button)!=DropCheck::ok) return;
    if(button) {
        // The warning is shown only to players without a key to the world lock.
        const auto lock=room().game.world_lock();
        const bool key=lock && room().game.can_edit(*lock,int32_t(s.user_id()));
        show(peer,drop_script(id,s.inventory.quantity(uint16_t(id)),key?-1:room().game.random(5)));
        return;
    }
    auto& game=room().game;
    if(!game.can_spawn(1) || !s.inventory.remove(uint16_t(id),unsigned(count))) return;
    gameplay::Result r;
    const float x=std::clamp(float(tile%100*32+8+game.give_or_take(8)),0.f,3200.f-9);
    const float y=std::clamp(float(tile/100*32+8+game.give_or_take(8)),0.f,1920.f-9);
    game.spawn_at(r,x,y,uint16_t(id),uint8_t(count));
    room().dirty=true;
    send_inventory(peer,s);
    broadcast(r.packets);
    families_camera_drop(s,id,unsigned(count));
    log("DROP item="+std::to_string(id)+" count="+std::to_string(count)+" tile="+std::to_string(tile));
}
// GameClient::OnTrashItem @0054f050.
inline void trash_item(ENetPeer* peer,Session& s,unsigned id,long long count) {
    if(modern_trade::sides.count(peer)) { modern_trade::finish(peer,"Canceling trade since `w"+s.name+"`` is so busy."); return; }
    if(id>65535 || !id || count<=0) return;
    const auto owned=s.inventory.quantity(uint16_t(id));
    const bool in_use=(id==2992 && playmod_manager::has(s,0x83)) || (id==4364 && playmod_manager::has(s,0xa9));
    if(unlimited(id) || in_use) { overlay(peer,"You'd be sorry if you lost that!"); sfx(peer,"audio/cant_place_tile.wav"); return; }
    if(!owned || count>owned) { log("TRASH ignored: not owned or over-trashing"); return; }
    if(fish(id) && count!=owned) { overlay(peer,"You can only dispose of whole fish!"); sfx(peer,"audio/cant_place_tile.wav"); return; }
    if(!s.inventory.remove(uint16_t(id),unsigned(count))) return;
    send_inventory(peer,s);
    achievements::record(peer,s,achievements::trashed,count);
    const auto what=std::to_string(count)+(fish(id)?"lb. `w":" `w")+item_name(id);
    if(!is_supporter(s)) say(peer,what+"`` trashed.");
    else {
        const auto gems=recycle_gems(id,unsigned(count));
        say(peer,what+"`` recycled, `w"+std::to_string(gems)+"`` gems earned.");
        if(gems) side::add_gems(peer,s,gems);
    }
    sfx(peer,"audio/trash.wav");
}

inline bool handle_inventory(ENetPeer* peer,Session& s,const Fields& f) {
    const auto action=value(f,"action");
    const auto dialog=action=="dialog_return"?value(f,"dialog_name"):"";
    if(action!="drop" && action!="trash" && action!="info" && dialog!="drop_item" && dialog!="trash_item" && dialog!="trash_item2") return false;
    auto id_text=value(f,"itemID");
    if(id_text.empty() && field(f,"").rfind("itemID|",0)==0) id_text=field(f,"").substr(7);
    long long id=0, count=0;
    if(!integer(id_text,id) || id<=0 || id>65535) return true;
    if(action=="drop") { drop_item(peer,s,unsigned(id),1,true); return true; }
    if(action=="info") {
        if(!s.inventory.quantity(uint16_t(id))) { log("INFO hack: item not owned"); return true; }
        show(peer,info_script(unsigned(id))); return true;
    }
    if(action=="trash") {
        if(modern_trade::sides.count(peer)) { modern_trade::finish(peer,"Canceling trade since `w"+s.name+"`` is so busy."); return true; }
        if(unlimited(unsigned(id))) { overlay(peer,"You'd be sorry if you lost that!"); return true; }
        const auto owned=s.inventory.quantity(uint16_t(id));
        if(owned) show(peer,trash_script(unsigned(id),owned,is_supporter(s)));
        return true;
    }
    if(!integer(value(f,"count"),count)) return true;
    if(dialog=="drop_item") {
        if(count) drop_item(peer,s,unsigned(id),count,false);
        return true;
    }
    if(dialog=="trash_item2") {
        if(value(f,"buttonClicked")=="NO!") return true;
        trash_item(peer,s,unsigned(id),count); return true;
    }
    // HandleTrashItem @0061b980.
    if(!count) return true;
    if(count<0) { bubble(peer,s,"That would only have worked if Hamumu programmed this function!"); return true; }
    if(untradeable(unsigned(id)) || id==diamond_lock) {
        if(count<=s.inventory.quantity(uint16_t(id))) show(peer,trash_confirm_script(unsigned(id),unsigned(count),is_supporter(s)));
        return true;
    }
    trash_item(peer,s,unsigned(id),count);
    return true;
}
}
