// SPDX-License-Identifier: MIT
// Shared helpers for the reference dialogs (docs/research/server-parity/dialogs.md).
// Included from session.hpp after commands.hpp; everything here runs on the ENet thread.
#pragma once
namespace dialogs {
using V=wire::Variant;
using Fields=std::map<std::string,std::string>;
// Catalog names are needed for every item header; set by the session hook.
inline const wire::Items* catalog=nullptr;

inline std::string item_name(unsigned id) {
    if(catalog && id<catalog->names.size()) return catalog->names[id];
    return "item #"+std::to_string(id);
}
inline unsigned item_action(unsigned id) {
    const auto& actions=room().game.item_actions;
    return id<actions.size()?actions[id]:0;
}
inline bool untradeable(unsigned id) { return room().game.flags_of(uint16_t(id))&gameplay::World::untradeable; }
inline bool unlimited(unsigned id) { return id==18 || id==32; }
inline bool fish(unsigned id) { return item_action(id)==64; }
constexpr uint16_t world_key=1424, world_lock_item=242, diamond_lock=1796;
// Embedded values come back as `key|value|`; strip the echo pipe.
inline std::string value(const Fields& f,const std::string& key) {
    auto found=f.find(key);
    if(found==f.end()) return "";
    auto text=found->second;
    if(!text.empty() && text.back()=='|') text.pop_back();
    return text;
}
// GetIntFromText: an optional sign and up to nine digits; anything else fails.
inline bool integer(const std::string& text,long long& out) {
    size_t i=0; bool negative=false;
    if(!text.empty() && (text[0]=='-' || text[0]=='+')) { negative=text[0]=='-'; i=1; }
    if(i>=text.size() || text.size()-i>9) return false;
    long long n=0;
    for(;i<text.size();++i) {
        if(text[i]<'0' || text[i]>'9') return false;
        n=n*10+(text[i]-'0');
    }
    out=negative?-n:n;
    return true;
}
inline void show(ENetPeer* peer,const std::string& script) {
    call(peer,{V::str("OnDialogRequest"),V::str(script)});
}
// Talk bubble over the player's own avatar, seen only by that player.
inline void bubble(ENetPeer* peer,const Session& s,const std::string& text) {
    call(peer,{V::str("OnTalkBubble"),V::sint(int32_t(s.id)),V::str(text),V::sint(0),V::sint(1)});
}
inline void overlay(ENetPeer* peer,const std::string& text) {
    call(peer,{V::str("OnTextOverlay"),V::str(text)});
}
inline void sfx(ENetPeer* peer,const std::string& file) {
    send_text(peer,3,"action|play_sfx\nfile|"+file+"\ndelayMS|0\n");
}
inline void world_say(const std::string& text) {
    for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED) say(other,text);
}
inline void world_sfx(const std::string& file) {
    for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED) sfx(other,file);
}
// Common header of every tile dialog (OnRequestEditTile @00624d50).
inline std::string edit_header(unsigned id) {
    return "set_default_color|`o\nadd_label_with_icon|big|`wEdit "+item_name(id)+"``|left|"+std::to_string(id)+"|\n";
}
inline std::string embed_tile(unsigned index) {
    return "embed_data|tilex|"+std::to_string(index%100)+"\nembed_data|tiley|"+std::to_string(index/100)+"\n";
}
inline std::string strip_colors(const std::string& text) {
    std::string out;
    for(size_t i=0;i<text.size();++i) {
        if(text[i]=='`') { ++i; continue; }
        out+=text[i];
    }
    return out;
}
// StripDangerousFromChat: field separators and control characters cannot be stored.
inline std::string strip_dangerous(const std::string& text) {
    std::string out;
    for(unsigned char c:text) if(c>=32 && c!=127 && c!='|') out+=char(c);
    return out;
}
inline std::string upper(std::string text) {
    for(char& c:text) c=char(std::toupper(static_cast<unsigned char>(c)));
    return text;
}
inline std::string article(const std::string& name) {
    return (!name.empty() && std::string("AEIOUaeiou").find(name[0])!=std::string::npos)?"An":"A";
}
// Tile re-fetch used by every tile dialog: tilex/tiley must name a tile in reach.
inline std::optional<unsigned> tile_from(const Session& s,const Fields& f) {
    long long x=0,y=0;
    if(!integer(value(f,"tilex"),x) || !integer(value(f,"tiley"),y) || x<0 || x>=100 || y<0 || y>=60) return {};
    if(!lock_reach(s,int(x),int(y))) return {};
    return unsigned(y*100+x);
}
inline Session* player_by_net(uint32_t id,ENetPeer** found=nullptr) {
    for(const auto& [other,player]:room().players) {
        if(player->id!=id || other->state!=ENET_PEER_STATE_CONNECTED) continue;
        if(found) *found=other;
        return player;
    }
    return nullptr;
}
inline void send_inventory(ENetPeer* peer,Session& s) {
    refresh_equipment(s);
    send_bytes(peer,wire::update(9,s.inventory.serialize()));
}
inline void broadcast(const std::vector<wire::Bytes>& packets) {
    for(const auto& packet:packets) for(const auto& [other,player]:room().players)
        if(other->state==ENET_PEER_STATE_CONNECTED) send_bytes(other,packet);
}
// OnRequestTradeItemDialog @0061de20.
inline std::string trade_amount_script(unsigned id,unsigned owned) {
    return "set_default_color|`o\nadd_label_with_icon|big|`2Trade`` `w"+item_name(id)+"``|left|"+std::to_string(id)
        +"|\nadd_textbox|`2Trade how many?``|left|\nadd_text_input|count||"+std::to_string(owned)+"|5|\nembed_data|itemID|"
        +std::to_string(id)+"\nend_dialog|trade_item|Cancel|OK|\n";
}
inline uint64_t now_ms() { return gameplay::World::clock_ms(); }
}
