// SPDX-License-Identifier: MIT
#pragma once
// Adventure items: ClientAdventure in references/server-binaries/.../by_class/
// ClientAdventure.c, the wrench/dialog handlers in ClientDialog.c and the
// tile-activate triggers in GameWorld::HandleTileActivateRequest @00598450.
//
// Everything is personal to one player. The 5.63 client keeps its own copy of
// the adventure state (five slots, brazier, idol, tomb gates, one-use robber)
// and is driven by game update 35 "special event" (5.63 dispatcher entry
// 140568379 -> GameLogicComponent::HandleSpecialEvent), which the reference
// sends with GameWorld::SendSpecialPacketToOneGuy @0058b340 for protocol >= 27:
//   type 0 slot item (dest=slot, x,y = tile or -1; dest=-1 resets all),
//   1 brazier (x 1/0), 2 idol (x 1/0), 3 adventure begins (x lives, y time),
//   4 one-use robber used (x,y tile), 5 tomb gates (x 1/0).
// Tile configuration is server-only: 5.63 TileExtra kinds 58/59 carry no body
// to the client, so it lives in the world's persisted specials map.
#include "adventure_docs.hpp"

namespace adventure {
using V=wire::Variant;
constexpr uint16_t gateway=1682, rope=1694, key=1696, golden_idol=1698, banana=1700, torch=1702,
    locked_door=4698, piton=4700, brazier=4704, barrier=4706, pedestal=4708, idol_gate=4710,
    gorilla=4712, pineapple=4716, mystery_door=4718, checkpoint=4720, begins=4722, goblet=4738,
    ends=4740, robber=4742, tomb_gate=4744, arrow=482;
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {gateway,"Gateway To Adventure"},{rope,"Adventure Item - Rope"},{key,"Adventure Item - Key"},
    {golden_idol,"Adventure Item - Golden Idol"},{banana,"Adventure Item - Banana"},{torch,"Adventure Item - Torch"},
    {locked_door,"Locked Adventure Door"},{piton,"Adventure Rope Piton"},{brazier,"Adventure Brazier"},
    {barrier,"Adventure Barrier"},{pedestal,"Adventure Pedestal"},{idol_gate,"Adventure Idol Gate"},
    {gorilla,"Angry Adventure Gorilla"},{pineapple,"Adventure Item - Pineapple"},{mystery_door,"Mystery Door"},
    {checkpoint,"Adventure Checkpoint"},{begins,"The Adventure Begins"},{goblet,"Adventure Item - Crystal Goblet"},
    {ends,"Adventure's End"},{robber,"Tomb Robber"},{tomb_gate,"Adventure Tomb Gate"},
    {arrow,"Big Old Sideways Arrow"}, // docs page 10 icon (GetDocs @00786b10)
};
// Distances recovered from the reference binary's data: DAT_0094292c = 128.0
// (step-on tiles in HandleTileActivateRequest) and DAT_00942930 = 64.0
// (HandleAdventureDoorDialog @00652da0), pixels from player centre to tile centre.
constexpr float step_range=128.f, door_range=64.f;
// Stand-in: the general activate range check ("dist > config -> hack") reads a
// config value that is not part of the export; 5 tiles is used.
constexpr float activate_range=160.f;
constexpr uint64_t effect_ms=10000; // brazier and fed gorilla, Update @00782d50

// IsAdventureItem @007831e0.
inline bool is_item(uint16_t id) { return (id>=0x69e && id<=0x6a6 && id%2==0) || id==0x1282 || id==0x126c; }
// AdventureItemSymbol @00784f50.
inline char symbol(uint16_t id) {
    switch(id) {
        case rope: return 'R'; case key: return 'K'; case golden_idol: return 'I'; case banana: return 'B';
        case torch: return 'T'; case pineapple: return 'P'; case goblet: return 'G';
    }
    return '?';
}
// ItemIDFromSymbol @00784fe0; IsAdventureSymbol @00785000 is item_of(c)!=0.
inline uint16_t item_of(char c) {
    switch(c) {
        case 'R': return rope; case 'K': return key; case 'I': return golden_idol; case 'B': return banana;
        case 'T': return torch; case 'P': return pineapple; case 'G': return goblet;
    }
    return 0;
}
inline bool is_symbol(char c) { return item_of(c)!=0; }
// AdventureItemName @00783210: the item name after its last '-' (+2).
inline std::string short_name(const std::string& full) {
    const auto dash=full.rfind('-');
    return dash==std::string::npos || dash+2>full.size()?"???":full.substr(dash+2);
}
inline std::string short_name(uint16_t id) { return short_name(side::item_name(id)); }
inline bool code_char(char c) { return c=='-' || c=='+' || c=='#'; }

// Current items in the five slots (0 = empty). The reference keeps Tile
// pointers and reads the tile's foreground each time, so a slot whose tile no
// longer holds an adventure item counts as free (FirstOpenSlot).
using Slots=std::array<uint16_t,5>;

// ButtonShouldRender @00781b80 (protocol >= 27 branch). A leading '&' means
// every code must hold; otherwise one is enough. "-X" holds when no unused
// slot has X, "+X"/"#X" when one does (and uses that slot up).
inline bool should_render(const std::string& s,const Slots& items) {
    if(s.size()<2) return true;
    const bool all=s[0]=='&';
    size_t i=all?1:0;
    if(s.size()-1<=i) return true;
    bool used[5]={}, coded=false;
    for(;;) {
        if(!code_char(s[i])) return coded?all:true;
        const char want=s[i+1];
        int match=-1;
        for(int k=0;k<5 && match<0;++k)
            if(items[k] && is_item(items[k]) && symbol(items[k])==want && !used[k]) match=k;
        if(s[i]=='-') {
            if(match>=0) { if(all) return false; }
            else if(!all) return true;
        } else {
            if(match>=0) { if(!all) return true; used[match]=true; }
            else if(all) return false;
        }
        i+=2;
        if(s.size()-1<=i) return all;
        coded=true;
    }
}
// GetVisibleButtonText @00782130: drop the '&' and the code pairs.
inline std::string visible_text(const std::string& s) {
    if(s.empty()) return s;
    size_t i=s[0]=='&'?1:0;
    while(i<s.size()-1 && code_char(s[i])) i+=2;
    return i<=s.size()?s.substr(i):std::string();
}
// Symbols taken by a clicked button: every '#' code (HandleButtonClick @007822a0).
inline std::string button_takes(const std::string& s) {
    std::string out;
    if(s.empty()) return out;
    size_t i=s[0]=='&'?1:0;
    while(i<s.size()-1 && code_char(s[i])) { if(s[i]=='#') out+=s[i+1]; i+=2; }
    return out;
}

// IntToTimeSeconds @004a0190 with the "short" flag false: m:ss, or h:mm:ss.
inline std::string clock_text(uint32_t seconds) {
    char buf[40];
    const uint32_t s=seconds%60, m=seconds/60%60, h=seconds/3600;
    if(h==0) std::snprintf(buf,sizeof buf,"%u:%02u",m,s);
    else std::snprintf(buf,sizeof buf,"%u:%02u:%02u",h,m,s);
    return buf;
}
// WinAdventure @007859c0 message.
inline std::string win_text(const std::string& name,uint32_t lives,uint32_t seconds) {
    std::string out=name+" completed an adventure";
    if(lives>0) out+=" with "+std::to_string(lives)+(lives==1?" life":" lives")+" left";
    return out+" in "+clock_text(seconds)+"!";
}

// Tomb Robber flags (HandleTombRobber @006c07d0 checkbox bits).
constexpr uint8_t rob_friendly=1, rob_place_idol=2, rob_remove_idol=4, rob_one_use=8, rob_open=16, rob_shut=32;
// Robber symbols accepted by TombRobber @00783b50 (masks for I/K, B/R, P/T, G).
inline bool robber_symbol(char c) { return c=='I' || c=='K' || c=='B' || c=='R' || c=='P' || c=='T' || c=='G'; }
struct Robbery {
    bool acted=false;                 // false: the friendly robber only said what it wants
    std::string message;              // private talk bubble
    std::vector<int> cleared;         // slots taken (each sends a type 0 clear)
};
// TombRobber @00783b50 without the packets: slots are emptied in place.
inline Robbery rob(const std::string& name,const std::string& wants,uint8_t flags,Slots& slots,
                   const std::function<std::string(uint16_t)>& item_short=[](uint16_t id) { return short_name(id); }) {
    Robbery r;
    auto name_of=[&](char c) { return item_short(item_of(c)); };
    if(flags&rob_friendly) {
        std::string have, wanted;
        for(const auto id:slots) if(id) have+=symbol(id);
        bool missing=false;
        for(const char c:wants) {
            if(!robber_symbol(c)) continue;
            if(!wanted.empty()) wanted+=", ";
            wanted+=name_of(c);
            const auto at=have.find(c);
            if(at==std::string::npos) missing=true; else have[at]='.';
        }
        if(missing) { r.message=name+" wants [`2"+wanted+"``]!"; return r; }
    }
    std::string taken;
    for(const char c:wants) {
        if(!robber_symbol(c)) continue;
        for(int k=0;k<5;++k) if(slots[k] && is_item(slots[k]) && symbol(slots[k])==c) {
            slots[k]=0; r.cleared.push_back(k);
            if(!taken.empty()) taken+=", ";
            taken+=name_of(c);
            break;
        }
    }
    if(taken.empty()) r.message=name+((flags&rob_friendly)?" smiles at you":" sneers at you");
    else r.message=name+" takes [`2"+taken+"``]";
    if(!(flags&(rob_place_idol|rob_remove_idol|rob_open|rob_shut))) r.message+=(flags&rob_one_use)?" and sneaks away!":"!";
    else r.message+=(flags&rob_one_use)?", pulls a hidden lever, and sneaks away!":" and pulls a hidden lever!";
    r.acted=true;
    return r;
}
// Idol/gate switch: 0 none, 1 off, 2 on, 3 toggle. The gate value follows the
// decompiled (open + shut*2). The idol value is shown collapsed as
// "(flags>>1&1)*3" in the export; remove + place*2 is inferred from the gate
// pattern and the dialog text ("Check both ... to make it toggle").
inline bool switch_state(int how,bool state) {
    if(how==1) return false;
    if(how==2) return true;
    return how==3?!state:state;
}
inline int idol_switch(uint8_t flags) { return ((flags&rob_remove_idol)?1:0)+((flags&rob_place_idol)?2:0); }
// Gates: 1 opens, 2 shuts, 3 toggles (open state = "flipped").
inline int gate_switch(uint8_t flags) { return ((flags&rob_open)?1:0)+((flags&rob_shut)?2:0); }

// ---------------------------------------------------------------- state

struct State {
    std::array<int,5> slot{{-1,-1,-1,-1,-1}}; // tile indices
    int fed=-1; uint64_t fed_at=0;             // +0x30/+0x40
    uint64_t brazier_at=0;                     // +0x44 (0 = unlit)
    bool idol=false, gates=false;              // +0x48, +0x49
    int robber_used=-1;                        // +0x38
    bool active=false;                         // +0x58
    uint32_t time=0, lives=0; uint64_t start=0; // +0x4c, +0x54, +0x50
    std::string world;
};
inline std::map<uint32_t,State>& states() { static std::map<uint32_t,State> s; return s; }
inline State& state(const Session& s) {
    auto& st=states()[s.id];
    if(st.world!=travel::world()) { st=State{}; st.world=travel::world(); }
    return st;
}
inline uint16_t fg(int index) {
    return index>=0 && size_t(index)<room().game.foreground.size()?room().game.foreground[size_t(index)]:0;
}
inline Slots slots_of(const State& st) {
    Slots out{};
    for(int k=0;k<5;++k) { const auto id=fg(st.slot[k]); out[k]=st.slot[k]>=0 && is_item(id)?id:0; }
    return out;
}
inline float cx(int index) { return float(index%100*32+16); }
inline float cy(int index) { return float(index/100*32+16); }
inline float distance_to(const Session& s,int index) {
    const float dx=s.x+10-cx(index), dy=s.y+15-cy(index);
    return std::sqrt(dx*dx+dy*dy);
}

// SendSpecialPacketToOneGuy @0058b340: game update 35, byte 3 = type,
// +4 dest, +0x14 item, +0x18 position, +0x2c x, +0x30 y.
inline wire::Bytes special(uint8_t type,int32_t x,int32_t y,float px=0,float py=0,int32_t dest=0,int32_t item=0) {
    auto b=wire::update(35,{},dest,item);
    b[7]=type; wire::put_float(b,28,px); wire::put_float(b,32,py);
    wire::put32(b,48,uint32_t(x)); wire::put32(b,52,uint32_t(y));
    return b;
}
// Real tile, or with flag 0x40 cleared, to one player (BroadcastFullTileUpdate
// with a target client). Tile bytes start at 60: fg, bg, 0, flags.
inline void send_tile(ENetPeer* peer,int index,bool clear_40=false) {
    if(index<0 || size_t(index)>=room().game.foreground.size()) return;
    auto packet=room().game.lock_update(size_t(index));
    if(clear_40 && packet.size()>=68) packet[66]=uint8_t(packet[66]&~0x40);
    send_bytes(peer,packet);
}

// SetAdventureItem @007811e0.
inline void set_slot(ENetPeer* peer,State& st,int k,int index) {
    st.slot[k]=index;
    send_bytes(peer,special(0,index%100,index/100,cx(index),cy(index),k,fg(index)));
}
// TakeAwayItemBySymbol @00781680: the first slot with that symbol.
inline bool take(ENetPeer* peer,State& st,char c) {
    const auto items=slots_of(st);
    for(int k=0;k<5;++k) if(items[k] && symbol(items[k])==c) {
        st.slot[k]=-1;
        send_bytes(peer,special(0,-1,-1,0,0,k,0));
        return true;
    }
    return false;
}
// ResetAdventure @00781060.
inline void reset(ENetPeer* peer,State& st,bool resend_gorilla) {
    if(resend_gorilla && st.fed>=0 && fg(st.fed)==gorilla) send_tile(peer,st.fed);
    const auto world=st.world;
    st=State{}; st.world=world;
    send_bytes(peer,special(0,-1,-1,0,0,-1,0));
}
// GameClient::CountdownEvent @00530120: OnCountdownStart(uint seconds, int -1)
// or OnCountdownEnd to this player only, with race_start/race_end positioned
// sounds for the world. Both handlers are registered in 5.63
// (NetAvatar::SetupAvatar, registrations-5.63.tsv).
inline void countdown(ENetPeer* peer,const Session& s,bool start,uint32_t seconds=0) {
    if(start) call_target(peer,s.id,{V::str("OnCountdownStart"),V::uint(seconds),V::sint(-1)});
    else call_target(peer,s.id,{V::str("OnCountdownEnd")});
    const std::string sound=start?"audio/race_start.wav":"audio/race_end.wav";
    side::each_player([&](ENetPeer* p,Session&) { call_target(p,s.id,{V::str("OnPlayPositioned"),V::str(sound)}); });
}
// GameClient::ResetCheckpointToWhiteDoor @0052d1d0: checkpoint back to the
// main door (SetRespawnPos as the checkpoint path in modern_social uses).
inline void reset_checkpoint(ENetPeer* peer,Session& s) {
    const auto door=unsigned(room().game.main_door());
    s.checkpoint=door;
    call_target(peer,s.id,{V::str("SetRespawnPos"),V::uint(door)});
}
// FailAdventure @00782b50.
inline void fail(ENetPeer* peer,Session& s,State& st) {
    st.active=false;
    reset_checkpoint(peer,s);
    const auto door=room().game.main_door();
    s.x=float(door%100*32); s.y=float(door/100*32); s.movement.clear();
    broadcast_target(s.id,{V::str("OnSetPos"),V::vec2(s.x,s.y)});
    const bool timed=st.time!=0;
    reset(peer,st,true);
    side::bubble(peer,s.id,":~( I failed in my adventure!");
    side::sfx(peer,"audio/loser.wav");
    if(timed) countdown(peer,s,false);
}

// ---------------------------------------------------------------- tile config

inline const social::Special* config(int index) {
    const auto found=room().specials.find(unsigned(index));
    return found==room().specials.end()?nullptr:&found->second;
}
inline social::Special& config_mut(int index) {
    auto& info=room().specials[unsigned(index)];
    info.revision=++social::revision;
    room().dirty=true;
    return info;
}
// The Adventure Begins (TileExtra 58): name, lives byte +0x30, time +0x34.
// Defaults from TileExtra::Init @ case 0x65: empty name, 0, 0.
struct Begins { std::string name; uint32_t time=0, lives=0; };
inline Begins begins_of(int index) {
    Begins b;
    if(const auto* c=config(index)) {
        b.name=c->label;
        const auto colon=c->target.find(':');
        if(colon!=std::string::npos) {
            b.time=uint32_t(std::strtoul(c->target.substr(0,colon).c_str(),nullptr,10));
            b.lives=uint32_t(std::strtoul(c->target.substr(colon+1).c_str(),nullptr,10));
        }
    }
    return b;
}
// Tomb Robber (TileExtra 59): name +0x10, wanted symbols +0x18, flags +9.
// Defaults from TileExtra::Init @ case 0x66: "The Tomb Robber", "", 0.
struct Robber { std::string name="The Tomb Robber", wants; uint8_t flags=0; };
inline Robber robber_of(int index) {
    Robber r;
    if(const auto* c=config(index)) { r.name=c->label; r.wants=c->id; r.flags=uint8_t(std::strtoul(c->target.c_str(),nullptr,10)); }
    return r;
}
// Gateway letters: story lines (type 0) then buttons (type 1, with a target).
struct Letter { bool button=false; std::string text, dest; };
inline std::vector<Letter> letters_of(int index) {
    std::vector<Letter> out;
    const auto* c=config(index);
    if(!c) return out;
    std::istringstream in(c->target);
    std::string line;
    while(std::getline(in,line)) {
        if(line.size()<2) continue;
        Letter l; l.button=line[0]=='B';
        const auto tab=line.find('\t');
        l.text=line.substr(1,tab==std::string::npos?std::string::npos:tab-1);
        if(tab!=std::string::npos) l.dest=line.substr(tab+1);
        out.push_back(l);
    }
    return out;
}
inline std::string encode_letters(const std::vector<Letter>& letters) {
    std::string out;
    for(const auto& l:letters) out+=std::string(l.button?"B":"S")+l.text+(l.button?"\t"+l.dest:"")+"\n";
    return out;
}
inline std::vector<std::string> mystery_dests(int index) {
    std::vector<std::string> out;
    if(const auto* c=config(index)) {
        std::istringstream in(c->target);
        std::string line;
        while(std::getline(in,line)) if(!line.empty()) out.push_back(line);
    }
    return out;
}

// ---------------------------------------------------------------- dialogs

inline std::string clean(const std::string& text) { // StripDangerousFromChat
    std::string out;
    for(unsigned char c:text) if(c>=32 && c!=127 && c!='|') out+=char(c);
    return out;
}
inline std::string upper_text(std::string t) { for(char& c:t) c=char(std::toupper(static_cast<unsigned char>(c))); return t; }
inline std::string no_colors(const std::string& t) {
    std::string out;
    for(size_t i=0;i<t.size();++i) { if(t[i]=='`') { ++i; continue; } out+=t[i]; }
    return out;
}
inline bool world_or_door(const std::string& t) { return t.find_first_not_of("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789")==std::string::npos; }
// Target check shared by HandleAdventureEdit @0065be50 and HandleRandomDoorEdit
// @006c21c0 (uppercase, colours stripped, at most 24 characters). The exact
// character test is not in the export; the door editor's world/door rule is used.
inline std::string target_error(std::string& t) {
    t=no_colors(upper_text(t));
    if(t.size()>24) return "That target world name is too long!";
    const auto colon=t.find(':');
    const auto world=t.substr(0,colon), door=colon==std::string::npos?std::string():t.substr(colon+1);
    if(!world_or_door(world) || !world_or_door(door)) return "Sorry, spaces and special characters are not allowed in world or door names.";
    return "";
}
inline std::string header(uint16_t item,int index) {
    return "set_default_color|`o\nadd_label_with_icon|big|`w"+side::item_name(item)+"``|left|"+std::to_string(item)
        +"|\nembed_data|tilex|"+std::to_string(index%100)+"\nembed_data|tiley|"+std::to_string(index/100)+"\n";
}
constexpr const char* docs_button="add_button|advdocs|How To Use Adventure Items|noflags|0|0|\n";

// ClientDialog::OnRequestAdventureDocs @006bb890 + GetDocs @00786b10.
inline std::string docs_script(int page,int prev) {
    const auto& pages=adventure_docs::pages();
    if(page<0 || page>=int(pages.size())) page=0;
    const auto& p=pages[size_t(page)];
    std::string body;
    for(const auto& e:p.entries) {
        if(e.kind=='s') body+="add_spacer|small|\n";
        else if(e.kind=='b') body+="add_button|btn"+std::to_string(e.value)+"|"+e.text+"|noflags|0|0|\n";
        else if(e.value==0) body+=std::string("add_smalltext|")+e.text+"|left|\n";
        else body+=std::string("add_label_with_icon|small|")+e.text+"|left|"+std::to_string(e.value)+"|\n";
    }
    if(page!=0) {
        const int back=(prev<0 || prev==10 || prev==11)?0:prev;
        body+="add_spacer|small|\nadd_button|btn"+std::to_string(back)+"|Back|noflags|0|0|\n";
    }
    return "set_default_color|`o\nadd_label_with_icon|big|`w"+std::string(p.title)+"``|left|"+std::to_string(p.icon)
        +"|\nembed_data|pagenum|"+std::to_string(page)+"\n"+body+"end_dialog|advdocs|Exit||\n";
}
// OnRequestAdventureDoorDialog @00651ef0.
inline std::string door_script(int index,const std::vector<Letter>& letters,const Slots& items) {
    std::string out=header(gateway,index);
    int stories=0;
    for(const auto& l:letters) {
        if(l.button) continue;
        if(stories++==5) break;
        if(should_render(l.text,items)) out+="add_textbox|"+visible_text(l.text)+"|left|\n";
    }
    out+="add_spacer|small|\n";
    int i=0;
    for(const auto& l:letters) {
        if(!l.button) continue;
        if(i==5) break;
        if(should_render(l.text,items)) out+="add_button|button"+std::to_string(i)+"|"+visible_text(l.text)+"|noflags|0|0|\n";
        ++i;
    }
    return out+"end_dialog|adventure_door|Cancel||\n";
}
// OnRequestAdventureEdit @00656350 (from OnRequestEditTile @00624d50).
inline std::string gateway_edit_script(int index,const std::vector<Letter>& letters,bool access) {
    std::string out=header(gateway,index);
    if(!access)
        // Stand-in end line: the closing string appended here is not in the export.
        return out+"add_spacer|small|\nadd_textbox|Only the owner of this Gateway can craft an Adventure! Punch the Gateway if you want to use it.|left|\n"
            "end_dialog|adventure_edit|Cancel|OK|\n";
    std::vector<const Letter*> stories, buttons;
    for(const auto& l:letters) (l.button?buttons:stories).push_back(&l);
    out+="add_smalltext|Enter up to 5 lines of story text for players to read.|left|\n";
    for(int i=0;i<5;++i)
        out+="add_text_input|story"+std::to_string(i)+"||"+(size_t(i)<stories.size()?stories[size_t(i)]->text:"")+"|128|\n";
    out+="add_smalltext|Add up to 5 buttons the player can push, and what Door ID they lead to.|left|\n";
    for(int i=0;i<5;++i) {
        const bool has=size_t(i)<buttons.size();
        // Field i, label i+1 (inferred: two counters are formatted here).
        out+="add_text_input|button"+std::to_string(i)+"|Button "+std::to_string(i+1)+":|"+(has?buttons[size_t(i)]->text:"")+"|128|\n";
        out+="add_text_input|doorid"+std::to_string(i)+"|- Target:|"+(has?buttons[size_t(i)]->dest:"")+"|64|\n";
    }
    return out+"add_spacer|small|\nadd_button|clear|`4Clear All Text``|noflags|0|0|\n"+docs_button+"end_dialog|adventure_edit|Cancel|OK|\n";
}
// OnRequestAdventureResetEdit @006be8f0.
inline std::string begins_script(int index,const Begins& b) {
    return header(begins,index)
        +"add_smalltext|Players that step here will have their adventure items reset. If they don't reach `2Adventure's End`` within the time and life limit, they'll lose their checkpoint and be sent to the white door.|left|\n"
        "add_spacer|small|\n"
        "add_text_input|nameEnter|Adventure Name|"+b.name+"|32|\n"
        "add_text_input|time|Time Limit (sec)|"+std::to_string(b.time)+"|5|\n"
        "add_smalltext|(Enter 0 for unlimited time)|left|\n"
        "add_text_input|lives|Lives|"+std::to_string(b.lives)+"|3|\n"
        "add_smalltext|(Enter 0 for unlimited lives)|left|\n"
        "add_spacer|small|\n"+docs_button+"end_dialog|advbegins|Cancel|Update|\n";
}
// OnRequestTombRobber @006bf300.
inline std::string robber_script(int index,const Robber& r) {
    auto box=[&](uint8_t bit) { return std::string((r.flags&bit)?"1":"0")+"\n"; };
    return header(robber,index)
        +"add_text_input|nameEnter|Name|"+r.name+"|20|\n"
        "add_spacer|small|\n"
        "add_smalltext|Below, enter Adventure Item Symbols (R,K,I,G,B,T,P) for the items the robber will take from the player. You can put multiples of the same item.|left|\n"
        "add_text_input|items|Items taken|"+r.wants+"|20|\n"
        "add_checkbox|chk_friend|Friendly|"+box(rob_friendly)
        +"add_smalltext|A Friendly robber will only steal and trigger effects if you have all the items it wants. A message tells the player what it wants.|left|\n"
        "add_checkbox|chk_oneuse|One Use|"+box(rob_one_use)
        +"add_smalltext|One Use robbers will only work once per adventure, but triggering another One Use robber will re-activate them.|left|\n"
        "add_checkbox|chk_place_idol|Place Adventure Idol|"+box(rob_place_idol)
        +"add_checkbox|chk_remove_idol|Remove Adventure Idol|"+box(rob_remove_idol)
        +"add_smalltext|When the robber steals, it can also activate all Idol Gates in the world. Check both Place and Remove to make it toggle the gates.|left|\n"
        "add_checkbox|chk_open_tomb|Open Tomb Gates|"+box(rob_open)
        +"add_checkbox|chk_shut_tomb|Shut Tomb Gates|"+box(rob_shut)
        +"add_smalltext|When the robber steals, it can also activate or de-activate all Tomb Gates in the world. Check both Open and Shut to make it toggle the gates.|left|\n"
        "add_spacer|small|\n"+docs_button+"end_dialog|tombrob|Cancel|Update|\n";
}
// OnRequestRandomDoorEdit @006bd1e0. The two field-length suffixes are not in
// the export; the ordinary door editor's limits (100, 11) are stand-ins.
inline std::string mystery_script(int index,const std::string& label,const std::string& id,const std::vector<std::string>& dests) {
    std::string out=header(mystery_door,index)
        +"add_text_input|door_name|Label|"+label+"|100|\n"
        +"add_text_input|door_id|ID (optional)|"+id+"|11|\n"
        +"add_spacer|small|\nadd_smalltext|Enter up to 5 destinations. Players who punch the door will be sent to one at random.|left|\n";
    for(int i=0;i<5;++i) out+="add_text_input|dest"+std::to_string(i)+"||"+(size_t(i)<dests.size()?dests[size_t(i)]:"")+"|128|\n";
    return out+"end_dialog|random_door|Cancel|OK|\n";
}

// ---------------------------------------------------------------- actions

inline bool can_edit(const Session& s,int index) {
    return room().game.can_edit(size_t(index),int32_t(s.user_id())) || moderation::is_mod(s);
}
inline bool muted(const Session& s) { return playmod_api::active(side::key_of(s),playmod_api::duct_tape,side::now_ms()); }

// Join "WORLD:DOOR" (HandleButtonClick @007822a0, UseRandomDoor @00785040):
// an empty world means the current one. The reference sends OnJoinRequest even
// for the current world; here the current world is a local door arrival
// (inferred: keeps the adventure running, as the docs' ":TOP" example needs).
inline void go(ENetPeer* peer,Session& s,const std::string& dest) {
    const auto colon=dest.find(':');
    auto world=upper_text(dest.substr(0,colon));
    const auto door=colon==std::string::npos?std::string():upper_text(dest.substr(colon+1));
    if(world.empty()) world=travel::world();
    if(world!=travel::world()) {
        call_target(peer,s.id,{V::str("OnSetFreezeState"),V::sint(1)});
        transfer(peer,s,world,door);
        return;
    }
    if(!door.empty())
        for(const auto& [index,other]:room().specials)
            if(other.id==door && social::door_item(room().game.foreground[index])) { social::door_arrival(s,int(index%100),int(index/100),false); return; }
    const auto main=room().game.main_door();
    social::door_arrival(s,int(main%100),int(main/100),false);
}

// PunchedAdventureItem @00783340 (from GameWorld::ActivateSpecialTile
// @005a3fa0 when the punched adventure item is at full health). Returns
// whether the punch was used (inferred: a carried tile is punched normally,
// so its owner can still break it).
inline bool punched(ENetPeer* peer,Session& s,int index) {
    auto& st=state(s);
    for(const int t:st.slot) if(t==index) return false;
    if(!within_reach(s,index%100,index/100)) { side::bubble(peer,s.id,"You can't reach that item!"); return true; }
    const auto items=slots_of(st);
    for(int k=0;k<5;++k) if(!items[k]) { set_slot(peer,st,k,index); return true; }
    side::bubble(peer,s.id,"You can't carry any more Adventure Items!");
    return true;
}
// AttemptToLightBrazier @00781840.
inline void light_brazier(ENetPeer* peer,State& st,int index) {
    if(st.brazier_at || !take(peer,st,'T')) return;
    send_bytes(peer,special(1,1,0,cx(index),cy(index)));
    st.brazier_at=side::now_ms();
}
// AttemptToPlaceIdol @00781910.
inline void place_idol(ENetPeer* peer,State& st,int index) {
    if(st.idol || !take(peer,st,'I')) return;
    send_bytes(peer,special(2,1,0,cx(index),cy(index)));
    st.idol=true;
}
// ThrowItemAtPositionFromPlayer @00587300: game update 19, byte 3 = 4,
// +8 thrower, +0x18 target, +0x2c item, +0x30 count, to everyone in the world.
inline wire::Bytes throw_item(uint32_t from,float x,float y,uint16_t item,int count) {
    auto b=wire::update(19,{},0,0);
    b[7]=4; wire::put32(b,12,from); wire::put_float(b,28,x); wire::put_float(b,32,y);
    wire::put32(b,48,item); wire::put32(b,52,uint32_t(count));
    return b;
}
// AttemptToFeedGorilla @007819c0.
inline void feed_gorilla(ENetPeer* peer,Session& s,State& st,int index) {
    if(!take(peer,st,'B')) return;
    if(st.fed>=0 && fg(st.fed)==gorilla) send_tile(peer,st.fed);
    st.fed=index; st.fed_at=side::now_ms();
    send_tile(peer,index,true);
    side::world_packet(throw_item(s.id,cx(index),cy(index),banana,1));
    side::sfx(peer,"audio/eat.wav");
}
// TheAdventureBegins @007828c0.
inline void adventure_begins(ENetPeer* peer,Session& s,State& st,int index) {
    if(st.active) return;
    const auto b=begins_of(index);
    reset(peer,st,true);
    st.active=true; st.start=side::now_ms(); st.time=b.time; st.lives=b.lives;
    side::notify(peer,b.name,"audio/gong.wav","interface/large/adventure.rttex");
    send_bytes(peer,special(3,int32_t(st.lives),int32_t(st.time),cx(index),cy(index)));
    if(st.time) countdown(peer,s,true,st.time);
}
// WinAdventure @007859c0.
inline void win(ENetPeer* peer,Session& s,State& st) {
    if(!st.active) return;
    reset_checkpoint(peer,s);
    if(st.time) countdown(peer,s,false);
    const auto seconds=uint32_t((side::now_ms()-st.start)/1000);
    const auto lives=st.lives;
    reset(peer,st,true);
    // GetClientFormattedName is approximated by the display name.
    const auto text=win_text(s.name,lives,seconds);
    side::each_player([&](ENetPeer* p,Session&) {
        call_target(p,s.id,{V::str("OnAction"),V::str("/lol")});      // OnBroadcastAction
        say(p,text);                                                    // SendActionToConsoleAndBubbleToAll
        side::bubble(p,s.id,text);
    });
    side::sfx(peer,"audio/success.wav");
}
// TombRobber @00783b50.
inline void tomb_robber(ENetPeer* peer,Session& s,State& st,int index) {
    if(st.robber_used==index) return;
    const auto r=robber_of(index);
    auto items=slots_of(st);
    const auto result=rob(r.name,r.wants,r.flags,items);
    for(const int k:result.cleared) { st.slot[size_t(k)]=-1; send_bytes(peer,special(0,-1,-1,0,0,k,0)); }
    side::bubble(peer,s.id,result.message);
    if(!result.acted) return;
    if(r.flags&rob_one_use) { st.robber_used=index; send_bytes(peer,special(4,index%100,index/100,cx(index),cy(index))); }
    if(const int how=idol_switch(r.flags)) {
        st.idol=switch_state(how,st.idol);
        send_bytes(peer,special(2,st.idol?1:0,0,cx(index),cy(index)));
    }
    if(const int how=gate_switch(r.flags)) {
        st.gates=switch_state(how,st.gates);
        send_bytes(peer,special(5,st.gates?1:0,0,cx(index),cy(index)));
    }
}
// UseRandomDoor @00785040: one of the non-empty destinations at random
// (RandomRange); none joins the current world's main door.
inline void random_door(ENetPeer* peer,Session& s,int index) {
    const auto dests=mystery_dests(index);
    go(peer,s,dests.empty()?std::string():dests[size_t(side::random_range(0,int(dests.size())))]);
}

// Shared-file hook: game update 7 (tile activate), before social::activate.
// GameWorld::HandleTileActivateRequest @00598450 branches for these items.
inline bool activate(ENetPeer* peer,Session& s,int x,int y) {
    if(s.respawn_at || x<0 || x>=100 || y<0 || y>=60) return false;
    const int index=y*100+x;
    const auto item=fg(index);
    if(item!=gorilla && item!=begins && item!=robber && item!=ends && item!=brazier && item!=pedestal && item!=gateway) return false;
    auto& st=state(s);
    // Stand-in range for the branches without their own distance check (the
    // reference's path check and "(too far away)" bubble are not reproduced).
    const bool distant=distance_to(s,index)>activate_range;
    switch(item) {
        case gorilla: if(!distant) feed_gorilla(peer,s,st,index); return true;
        case pedestal: if(!distant) place_idol(peer,st,index); return true;
        case gateway: {
            // OnRequestAdventureDoorDialog @00651ef0. The fixture gateway in TEST
            // (tile 2454) keeps its own dialog until someone configures it.
            const auto letters=letters_of(index);
            if(letters.empty() && index==2454 && travel::world()=="TEST") return false;
            if(distant) return true;
            social::dialog(peer,door_script(index,letters,slots_of(st)));
            return true;
        }
        default: break;
    }
    if(distance_to(s,index)>step_range) { side::bubble(peer,s.id,"You can't reach that!"); return true; }
    if(item==begins) adventure_begins(peer,s,st,index);
    else if(item==robber) tomb_robber(peer,s,st,index);
    else if(item==ends) win(peer,s,st);
    else light_brazier(peer,st,index);
    return true;
}

// Wrench on an adventure tile (OnRequestEditTile @00624d50 branches). Also a
// shared-file hook before dialogs::handle_tile, which would otherwise give the
// Mystery Door (a door) the ordinary door editor.
inline bool wrench(ENetPeer* peer,Session& s,int x,int y) {
    if(s.respawn_at || x<0 || x>=100 || y<0 || y>=60) return false;
    const int index=y*100+x;
    const auto item=fg(index);
    if(item!=gateway && item!=begins && item!=robber && item!=mystery_door) return false;
    if(!within_reach(s,x,y)) return false;
    const bool access=can_edit(s,index);
    if(item==gateway) { social::dialog(peer,gateway_edit_script(index,letters_of(index),access)); return true; }
    if(!access) return false; // the other editors need edit access; ordinary tile info applies
    if(item==begins) social::dialog(peer,begins_script(index,begins_of(index)));
    else if(item==robber) social::dialog(peer,robber_script(index,robber_of(index)));
    else {
        const auto* c=config(index);
        social::dialog(peer,mystery_script(index,c?c->label:"",c?c->id:"",mystery_dests(index)));
    }
    return true;
}

inline std::optional<int> tile_field(const std::map<std::string,std::string>& f) {
    const auto x=field(f,"tilex"), y=field(f,"tiley");
    if(!side::digits(x,3) || !side::digits(y,3)) return std::nullopt;
    const int tx=std::stoi(x), ty=std::stoi(y);
    if(tx>=100 || ty>=60) return std::nullopt;
    return ty*100+tx;
}
inline void edited(ENetPeer* peer,Session& s,const std::string& text) {
    side::bubble(peer,s.id,text);
    side::sfx(peer,"audio/page_turn.wav");
}
// HandleAdventureEdit @0065be50.
inline void gateway_edit(ENetPeer* peer,Session& s,int index,const std::map<std::string,std::string>& f) {
    if(fg(index)!=gateway) { side::bubble(peer,s.id,"Huh? The Gateway to Adventure is gone!"); return; }
    if(!can_edit(s,index)) { side::bubble(peer,s.id,"You can't edit that!"); return; }
    if(muted(s)) { side::bubble(peer,s.id,"You can't do that while muted!"); return; }
    if(field(f,"buttonClicked")=="clear") {
        config_mut(index).target.clear();
        edited(peer,s,"`2Gateway To Adventure cleared.``");
        return;
    }
    std::vector<Letter> letters;
    for(int i=0;i<5;++i) {
        const auto text=clean(field(f,"story"+std::to_string(i)));
        if(!text.empty()) letters.push_back({false,text,""});
    }
    for(int i=0;i<5;++i) {
        const auto text=clean(field(f,"button"+std::to_string(i)));
        if(text.empty()) continue;
        auto dest=clean(field(f,"doorid"+std::to_string(i)));
        if(const auto why=target_error(dest); !why.empty()) { side::bubble(peer,s.id,why); return; }
        letters.push_back({true,text,dest});
    }
    const auto encoded=encode_letters(letters);
    const auto* c=config(index);
    if(c && c->target==encoded) return;
    if(!c && encoded.empty()) return;
    config_mut(index).target=encoded;
    edited(peer,s,"`2Gateway updated.``");
}
// HandleAdventureResetEdit @006c0230.
inline void begins_edit(ENetPeer* peer,Session& s,int index,const std::map<std::string,std::string>& f) {
    if(fg(index)!=begins) { side::bubble(peer,s.id,"Huh? The Adventure Begins is gone!"); return; }
    if(!can_edit(s,index)) return;
    auto b=begins_of(index);
    const auto before=b;
    b.name=clean(field(f,"nameEnter")).substr(0,32);
    auto number=[&](const char* key,uint32_t max,uint32_t& out) {
        const auto text=field(f,key);
        if(text.empty()) return;
        long long v=std::strtoll(text.c_str(),nullptr,10);
        out=uint32_t(std::clamp<long long>(v,0,max));
    };
    number("time",99999,b.time);
    number("lives",200,b.lives);
    if(b.name==before.name && b.time==before.time && b.lives==before.lives) return;
    auto& info=config_mut(index);
    info.label=b.name; info.target=std::to_string(b.time)+":"+std::to_string(b.lives);
    side::bubble(peer,s.id,"Updated adventure!");
    log(s.name+" advbegin edit in "+travel::world()+" - name \""+printable(b.name)+"\", time "+std::to_string(b.time)+", lives "+std::to_string(b.lives));
}
// HandleTombRobber @006c07d0.
inline void robber_edit(ENetPeer* peer,Session& s,int index,const std::map<std::string,std::string>& f) {
    if(fg(index)!=robber) { side::bubble(peer,s.id,"Huh? The Tomb Robber is gone!"); return; }
    if(!can_edit(s,index)) return;
    auto r=robber_of(index);
    if(f.count("nameEnter")) r.name=clean(field(f,"nameEnter")).substr(0,20);
    if(f.count("items")) {
        auto wants=upper_text(clean(field(f,"items"))).substr(0,20);
        for(const char c:wants)
            if(!is_symbol(c)) { side::bubble(peer,s.id,"\""+std::string(1,c)+"\" is not a valid Adventure Item Symbol!"); return; }
        r.wants=wants;
    }
    uint8_t flags=0;
    const std::pair<const char*,uint8_t> boxes[]={{"chk_friend",rob_friendly},{"chk_oneuse",rob_one_use},{"chk_place_idol",rob_place_idol},
        {"chk_remove_idol",rob_remove_idol},{"chk_open_tomb",rob_open},{"chk_shut_tomb",rob_shut}};
    for(const auto& [name,bit]:boxes) if(field(f,name)=="1") flags|=bit;
    r.flags=flags;
    auto& info=config_mut(index);
    info.label=r.name; info.id=r.wants; info.target=std::to_string(r.flags);
    side::bubble(peer,s.id,"Robber ready to rob!");
}
// HandleRandomDoorEdit @006c21c0.
inline void mystery_edit(ENetPeer* peer,Session& s,int index,const std::map<std::string,std::string>& f) {
    if(fg(index)!=mystery_door) { side::bubble(peer,s.id,"Huh? The Mystery Door is gone!"); return; }
    if(!can_edit(s,index)) { side::bubble(peer,s.id,"You can't edit that!"); return; }
    if(muted(s)) { side::bubble(peer,s.id,"You can't do that while muted!"); return; }
    const auto label=clean(field(f,"door_name"));
    const auto id=no_colors(upper_text(clean(field(f,"door_id"))));
    std::string dests;
    for(int i=0;i<5;++i) {
        auto dest=clean(field(f,"dest"+std::to_string(i)));
        if(dest.empty()) continue;
        if(const auto why=target_error(dest); !why.empty()) { side::bubble(peer,s.id,why); return; }
        dests+=dest+"\n";
    }
    const auto* c=config(index);
    if(c && c->label==label && c->id==id && c->target==dests) return;
    auto& info=config_mut(index);
    info.label=label; info.id=id; info.target=dests;
    social::write_special(unsigned(index));
    edited(peer,s,"`2Door updated.``");
}

// ---------------------------------------------------------------- hooks

inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(x<0 || x>=100 || y<0 || y>=60) return false;
    const int index=y*100+x;
    if(item==32) return wrench(peer,s,x,y);
    if(item!=18 || s.respawn_at || !is_item(fg(index))) return false;
    // Full health only (GetHealthPercent == 1.0): a damaged item is punched normally.
    if(room().game.damage.count(size_t(index))) return false;
    return punched(peer,s,index);
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    const auto button=field(f,"buttonClicked");
    if(which=="advdocs") {
        // HandleAdventureDocs @006bbe00: "btn<page>", previous page from pagenum.
        if(button.size()>3 && button.compare(0,3,"btn")==0 && side::digits(button.substr(3),2)) {
            const auto prev=field(f,"pagenum");
            social::dialog(peer,docs_script(std::stoi(button.substr(3)),side::digits(prev,2)?std::stoi(prev):-1));
        }
        return true;
    }
    if(which!="adventure_door" && which!="adventure_edit" && which!="advbegins" && which!="tombrob" && which!="random_door") return false;
    const auto index=tile_field(f);
    if(which=="adventure_door") {
        // HandleAdventureDoorDialog @00652da0; the unconfigured TEST fixture
        // gateway keeps its own handler in modern_social.
        if(!index) return false;
        if(fg(*index)==gateway && letters_of(*index).empty() && *index==2454 && travel::world()=="TEST") return false;
        if(fg(*index)!=gateway) { side::bubble(peer,s.id,"Huh? The Gateway to Adventure is gone!"); return true; }
        if(distance_to(s,*index)>door_range) { side::bubble(peer,s.id,"You walked away from the door!"); return true; }
        int i=0;
        for(const auto& l:letters_of(*index)) {
            if(!l.button) continue;
            if(i>4) break;
            if(button=="button"+std::to_string(i)) {
                auto& st=state(s);
                if(!should_render(l.text,slots_of(st))) return true;
                for(const char c:button_takes(l.text)) take(peer,st,c);
                if(!l.dest.empty()) go(peer,s,l.dest);
                return true;
            }
            ++i;
        }
        return true;
    }
    if(button=="advdocs") { social::dialog(peer,docs_script(0,-1)); return true; }
    if(!index || !within_reach(s,*index%100,*index/100)) return true;
    if(which=="adventure_edit") gateway_edit(peer,s,*index,f);
    else if(which=="advbegins") begins_edit(peer,s,*index,f);
    else if(which=="tombrob") robber_edit(peer,s,*index,f);
    else mystery_edit(peer,s,*index,f);
    return true;
}
inline bool command(ENetPeer*,Session&,const std::string&) { return false; }
// Mystery Door (a door item) arrives here through modern_special use_door.
inline bool use_door(ENetPeer* peer,Session& s,unsigned index) {
    if(index>=6000 || fg(int(index))!=mystery_door) return false;
    random_door(peer,s,int(index));
    return true;
}
inline std::string wrench_extra(const Session&,const Session&) { return ""; }
// GameWorld::AddClient @005a9f00: ResetAdventure(false) on joining a world.
inline void on_enter(ENetPeer* peer,Session& s) {
    auto& st=states()[s.id];
    st=State{}; st.world=travel::world();
    send_bytes(peer,special(0,-1,-1,0,0,-1,0));
}
inline void on_leave(ENetPeer*,Session& s) { states().erase(s.id); }
// Crystal Goblets shatter on any damage (GameClient::OnDamage @0052e670 takes
// up to six 'G', PlayerDied @00782e80 all of them) with effect 97 for everyone.
inline bool break_goblets(ENetPeer* peer,const Session& s,State& st) {
    bool broke=false;
    for(int n=0;n<6 && take(peer,st,'G');++n) broke=true;
    if(broke) side::each_player([&](ENetPeer* p,Session&) { side::effect(p,97,s.x+10,s.y+15); });
    return broke;
}
// Shared-file hook: movement with a damage flag.
inline void on_damage(ENetPeer* peer,Session& s) {
    const auto found=states().find(s.id);
    if(found!=states().end() && found->second.world==travel::world()) break_goblets(peer,s,found->second);
}
inline void on_death(Session& s) {
    const auto found=states().find(s.id);
    if(found==states().end() || found->second.world!=travel::world()) return;
    ENetPeer* peer=nullptr;
    side::each_player([&](ENetPeer* p,Session& other) { if(&other==&s) peer=p; });
    if(!peer) return;
    auto& st=found->second;
    break_goblets(peer,s,st);
    // PlayerDied: a life is lost; the last one fails the adventure.
    if(st.active && st.lives!=0 && --st.lives==0) fail(peer,s,st);
}
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}
// Update @00782d50 for each player.
inline void tick(uint64_t now) {
    for(const auto& entry:side::online()) {
        const auto found=states().find(entry.s->id);
        if(found==states().end() || found->second.world!=entry.world) continue;
        side::in_room(entry.world,[&]() {
            auto& st=found->second;
            if(st.brazier_at && now>st.brazier_at+effect_ms) { st.brazier_at=0; send_bytes(entry.peer,special(1,0,0)); }
            if(st.fed_at && now>st.fed_at+effect_ms) {
                st.fed_at=0;
                if(st.fed>=0 && fg(st.fed)==gorilla) send_tile(entry.peer,st.fed);
                st.fed=-1;
            }
            if(st.active && st.time && now>st.start+uint64_t(st.time)*1000) fail(entry.peer,*entry.s,st);
        });
    }
}

inline void self_test() {
    auto expect=[](bool ok,const char* what) { if(!ok) throw std::runtime_error(std::string("adventure self-test: ")+what); };
    auto ends=[](const std::string& text,const std::string& tail) { return text.size()>=tail.size() && text.compare(text.size()-tail.size(),tail.size(),tail)==0; };
    // Symbols and names.
    expect(symbol(rope)=='R' && symbol(key)=='K' && symbol(golden_idol)=='I' && symbol(banana)=='B' && symbol(torch)=='T'
        && symbol(pineapple)=='P' && symbol(goblet)=='G' && symbol(gateway)=='?',"symbols");
    for(const char c:std::string("RKIBTPG")) expect(symbol(item_of(c))==c && is_item(item_of(c)) && is_symbol(c),"symbol round trip");
    expect(!is_symbol('X') && !is_item(1693) && !is_item(1704) && is_item(1702),"non-items");
    expect(short_name("Adventure Item - Golden Idol")=="Golden Idol" && short_name("Tomb Robber")=="???","short names");
    // ButtonShouldRender / GetVisibleButtonText.
    const Slots none{}, rt{{rope,torch,0,0,0}}, tt{{torch,torch,0,0,0}}, t1{{torch,0,0,0,0}};
    expect(should_render("",none) && should_render("x",none) && should_render("Hello",none),"plain text");
    expect(!should_render("+THave",none) && should_render("+THave",t1) && should_render("-TNone",none) && !should_render("-TNone",t1),"single codes");
    expect(should_render("+G-R-TYay",none) && !should_render("+G-R-TYay",rt),"or codes");
    expect(!should_render("&+G-R-TYay",none) && should_render("&+R+TGo",rt) && !should_render("&+R-TGo",rt),"and codes");
    expect(should_render("&+T+TTwo",tt) && !should_render("&+T+TTwo",t1) && should_render("+T+TOne",t1),"slot use-up");
    expect(should_render("&#T+TGimme",tt) && !should_render("&-R-TClimb",rt) && should_render("&-R-TClimb",none),"docs examples");
    expect(visible_text("&+R-TYou have a rope")=="You have a rope" && visible_text("+TA")=="A" && visible_text("Plain")=="Plain"
        && visible_text("")=="" && visible_text("&").empty(),"visible text");
    expect(button_takes("&#B#K#G-IGive")=="BKG" && button_takes("+T#RTie")=="R" && button_takes("Go").empty(),"button takes");
    // Time and win text.
    expect(clock_text(5)=="0:05" && clock_text(65)=="1:05" && clock_text(3725)=="1:02:05","clock text");
    expect(win_text("Bob",0,65)=="Bob completed an adventure in 1:05!" && win_text("Bob",1,5)=="Bob completed an adventure with 1 life left in 0:05!"
        && win_text("Bob",3,5)=="Bob completed an adventure with 3 lives left in 0:05!","win text");
    // Tomb Robber.
    auto nm=[](uint16_t id) { return short_name(std::string(id==rope?"Adventure Item - Rope":id==key?"Adventure Item - Key":id==torch?"Adventure Item - Torch":"Adventure Item - Golden Idol")); };
    Slots a{{rope,key,0,0,0}};
    auto r=rob("Rob","RKT",rob_friendly,a,nm);
    expect(!r.acted && r.message=="Rob wants [`2Rope, Key, Torch``]!" && a[0]==rope,"friendly wants");
    Slots b{{rope,key,torch,0,0}};
    r=rob("Rob","RKT",rob_friendly|rob_open,b,nm);
    expect(r.acted && r.message=="Rob takes [`2Rope, Key, Torch``] and pulls a hidden lever!" && b==Slots{} && r.cleared.size()==3,"friendly takes");
    Slots c{{key,0,0,0,0}};
    r=rob("Rob","RI",0,c,nm);
    expect(r.acted && r.message=="Rob sneers at you!" && c[0]==key,"unfriendly nothing");
    r=rob("Rob","KK",rob_one_use,c,nm);
    expect(r.message=="Rob takes [`2Key``] and sneaks away!" && c[0]==0,"unfriendly one use");
    Slots d{};
    r=rob("Rob","",rob_friendly|rob_one_use|rob_place_idol,d,nm);
    expect(r.acted && r.message=="Rob smiles at you, pulls a hidden lever, and sneaks away!","friendly empty list");
    Slots e{{golden_idol,golden_idol,0,0,0}};
    r=rob("Rob","III",rob_friendly,e,nm);
    expect(!r.acted && r.message=="Rob wants [`2Golden Idol, Golden Idol, Golden Idol``]!","friendly counts");
    expect(idol_switch(rob_remove_idol)==1 && idol_switch(rob_place_idol)==2 && idol_switch(rob_place_idol|rob_remove_idol)==3,"idol switch");
    expect(gate_switch(rob_open)==1 && gate_switch(rob_shut)==2 && gate_switch(rob_open|rob_shut)==3 && gate_switch(0)==0,"gate switch");
    expect(!switch_state(1,true) && switch_state(2,false) && switch_state(3,false) && !switch_state(3,true) && switch_state(0,true),"switch state");
    // Special event packet layout.
    const auto p=special(0,12,34,400.f,800.f,3,rope);
    expect(p.size()==60 && p[4]==35 && p[7]==0 && wire::at32(p.data()+8)==3 && wire::at32(p.data()+24)==rope
        && wire::at32(p.data()+48)==12 && wire::at32(p.data()+52)==34 && wire::at32(p.data()+12)==0,"special packet");
    const auto q=special(0,-1,-1,0,0,-1,0);
    expect(wire::at32(q.data()+8)==0xffffffffu && wire::at32(q.data()+48)==0xffffffffu,"reset packet");
    const auto t=throw_item(7,1.f,2.f,banana,1);
    expect(t[4]==19 && t[7]==4 && wire::at32(t.data()+12)==7 && wire::at32(t.data()+48)==banana && wire::at32(t.data()+52)==1,"throw packet");
    // Dialogs.
    const std::vector<Letter> letters={{false,"&-R-TYou need rope and a torch.",""},{false,"+RYou have a rope.",""},
        {true,"&+T#RTie the rope","TOP"},{true,"-T-RFall",":BOTTOM"}};
    const auto door=door_script(2454,letters,Slots{{rope,torch,0,0,0}});
    expect(door.find("embed_data|tilex|54\nembed_data|tiley|24\n")!=std::string::npos
        && door.find("add_textbox|You have a rope.|left|\n")!=std::string::npos && door.find("You need rope")==std::string::npos
        && door.find("add_button|button0|Tie the rope|noflags|0|0|\n")!=std::string::npos && door.find("button1")==std::string::npos
        && door.find("add_spacer|small|\n")!=std::string::npos && ends(door,"end_dialog|adventure_door|Cancel||\n"),"door dialog");
    const auto encoded=encode_letters(letters);
    expect(encoded=="S&-R-TYou need rope and a torch.\nS+RYou have a rope.\nB&+T#RTie the rope\tTOP\nB-T-RFall\t:BOTTOM\n","letters encode");
    const auto edit=gateway_edit_script(2454,letters,true);
    expect(edit.find("add_text_input|story1||+RYou have a rope.|128|\n")!=std::string::npos
        && edit.find("add_text_input|button0|Button 1:|&+T#RTie the rope|128|\nadd_text_input|doorid0|- Target:|TOP|64|\n")!=std::string::npos
        && edit.find("add_text_input|story4|||128|\n")!=std::string::npos && edit.find("end_dialog|adventure_edit|Cancel|OK|\n")!=std::string::npos,"gateway edit");
    expect(gateway_edit_script(1,{},false).find("Only the owner of this Gateway")!=std::string::npos,"gateway no access");
    const auto bs=begins_script(5,Begins{"Quest",60,3});
    expect(bs.find("add_text_input|nameEnter|Adventure Name|Quest|32|\nadd_text_input|time|Time Limit (sec)|60|5|\n")!=std::string::npos
        && bs.find("add_text_input|lives|Lives|3|3|\n")!=std::string::npos && bs.find("end_dialog|advbegins|Cancel|Update|\n")!=std::string::npos,"begins dialog");
    const auto rs=robber_script(5,Robber{"Bandit","RKT",rob_friendly|rob_shut});
    expect(rs.find("add_text_input|nameEnter|Name|Bandit|20|\n")!=std::string::npos && rs.find("add_text_input|items|Items taken|RKT|20|\n")!=std::string::npos
        && rs.find("add_checkbox|chk_friend|Friendly|1\n")!=std::string::npos && rs.find("add_checkbox|chk_shut_tomb|Shut Tomb Gates|1\n")!=std::string::npos
        && rs.find("add_checkbox|chk_oneuse|One Use|0\n")!=std::string::npos && rs.find("end_dialog|tombrob|Cancel|Update|\n")!=std::string::npos,"robber dialog");
    const auto ms=mystery_script(5,"Lbl","ID",{"A:B"});
    expect(ms.find("add_text_input|dest0||A:B|128|\nadd_text_input|dest1|||128|\n")!=std::string::npos && ms.find("end_dialog|random_door|Cancel|OK|\n")!=std::string::npos,"mystery dialog");
    std::string target="start:main";
    expect(target_error(target).empty() && target=="START:MAIN","target ok");
    target="st art"; expect(!target_error(target).empty(),"target spaces");
    target=std::string(25,'A'); expect(target_error(target)=="That target world name is too long!","target length");
    // Docs.
    expect(adventure_docs::pages().size()==13,"docs pages");
    const auto d0=docs_script(0,-1);
    expect(d0.rfind("set_default_color|`o\nadd_label_with_icon|big|`wHow To Use Adventure Items``|left|4722|\nembed_data|pagenum|0\n",0)==0
        && d0.find("add_button|btn12|Adv. Items In General|noflags|0|0|\n")!=std::string::npos && d0.find("|Back|")==std::string::npos
        && ends(d0,"\nend_dialog|advdocs|Exit||\n"),"docs page 0");
    const auto d10=docs_script(10,2);
    expect(d10.find("add_label_with_icon|small|`2Rope``: R|left|1694|\n")!=std::string::npos && d10.find("add_button|btn2|Back|noflags|0|0|\n")!=std::string::npos,"docs page 10");
    expect(docs_script(11,10).find("add_button|btn0|Back|")!=std::string::npos && docs_script(4,-1).find("add_button|btn0|Back|")!=std::string::npos,"docs back");
    expect(docs_script(4,0).find("add_smalltext|This special door is impassable")!=std::string::npos,"docs smalltext");
}
} // namespace adventure
