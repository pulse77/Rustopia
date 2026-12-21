// SPDX-License-Identifier: MIT
#pragma once
#include "terraformer.hpp"

// Type-0/5/11/12 consumables of GameWorld::OnUseConsumableItem @005bf910 that
// need more than a playmod: Experience Potion, Birth Certificate, world
// blasts, paint buckets and hair dye. Rules come from the disassembly of the
// dispatcher (its decompilation failed) and the dialog handlers it calls.
// Stand-ins are marked [S], inferences [I].
namespace consumable_effects {
using V=wire::Variant;
constexpr uint16_t experience_potion=1488, birth_certificate=1280, paintbrush=3494, varnish=3492,
                   bathtub=230, fireworks=834, shampoo=3830;

// Birth Certificate renames by user id. Process-local GrowIDs are re-keyed, so
// the new name is the logon name. [S] Mock-service accounts keep their mock
// logon; the new name is their GrowID and display name from then on.
// Saved by persistence.hpp.
inline std::map<uint32_t,std::string> renamed;
inline bool renamed_taken(const std::string& key,uint32_t self) {
    for(const auto& [id,name]:renamed) if(id!=self && grow_key(name)==key) return true;
    return false;
}
inline void apply_rename(Session& s) {
    if(!s.account_id) return;
    if(auto found=renamed.find(s.account_id); found!=renamed.end()) s.name=s.grow_id=found->second;
}
inline void rename(Session& s,const std::string& name) {
    if(auto found=grow_accounts.find(grow_key(s.grow_id)); found!=grow_accounts.end() && found->second.user_id==s.account_id) {
        auto account=found->second; account.name=name;
        grow_accounts.erase(found);
        grow_accounts.emplace(grow_key(name),account);
    } else renamed[s.account_id]=name;
    s.name=s.grow_id=name;
}
inline void bubble(ENetPeer* peer,const Session& s,const std::string& text) {
    call(peer,{V::str("OnTalkBubble"),V::sint(int32_t(s.id)),V::str(text),V::sint(0),V::sint(1)});
}
template<class F> inline void each(F f) {
    for(auto& [peer,player]:room().players) if(peer->state==ENET_PEER_STATE_CONNECTED) f(peer,*player);
}
// GameWorld::ConsumableConsume @005bf600: XP per item (x3 with mod 190),
// achievement event 6, removal.
inline void consume(ENetPeer* peer,Session& s,uint16_t item) {
    s.inventory.remove(item,1);
    gain_xp(peer,s,playmod_manager::has(s,190)?3:1);
    achievements::record(peer,s,achievements::consumed,1);
}
// GameWorld::BroadcastEffect @00588d00 (offsets in the full message): game
// update 0x11, particle type at 7, net id 0, delay at 0x18, position at 0x1c,
// second float (xmm1) at 0x24, first float (xmm0) at 0x2c. The 5.63 client does
// not read byte 7: its id is the net id field, or the float at 0x28 when the
// server's proto is 44 or more (runtime dump 140567cde..140567d1c), so both are set.
inline wire::Bytes effect_packet(uint8_t type,float x,float y,float a,float b,int32_t n=0) {
    auto packet=wire::update(0x11,{},int32_t(type),n);
    packet[7]=type; wire::put_float(packet,0x28,float(type));
    wire::put_float(packet,0x1c,x); wire::put_float(packet,0x20,y);
    wire::put_float(packet,0x24,b); wire::put_float(packet,0x2c,a);
    return packet;
}

// ---- Paint (eConsumableType 11) ----
// Colour bits of tile flags 0xe000 and the particle colour, decoded from the
// branch at 005cc6c3: red 0x2000, green 0x4000, blue 0x8000 combine.
struct Paint { uint16_t flags; uint32_t colour; };
inline std::optional<Paint> paint_of(uint16_t item) {
    switch(item) {
        case 3478: return Paint{0x2000,0x0000ff00};  // Red
        case 3480: return Paint{0x6000,0x00ffff00};  // Yellow
        case 3482: return Paint{0x4000,0x00ff0000};  // Green
        case 3484: return Paint{0xc000,0xffff0000};  // Aqua
        case 3486: return Paint{0x8000,0xff000000};  // Blue
        case 3488: return Paint{0xa000,0xff00ff00};  // Purple
        case 3490: return Paint{0xe000,0x3c3c3c00};  // Charcoal
        case varnish: return Paint{0x0000,0xe6ffc100}; // removes paint
        default: return std::nullopt;
    }
}
// Returns the refusal, or "" after painting.
inline std::string paint(Session& s,uint16_t item,int x,int y,std::vector<wire::Bytes>& packets) {
    const auto p=paint_of(item);
    if(!p) return "";
    if(s.clothing[5]!=paintbrush) return "You need a Paintbrush to apply paint!"; // hand slot (body part 5)
    auto& game=room().game;
    const auto index=size_t(y*100+x);
    const auto fg=game.foreground[index];
    const auto action=fg<game.item_actions.size()?game.item_actions[fg]:0;
    if(fg==8 || fg==3760 || fg==6 || action==3 || action==0x38) return "That's too special to paint.";
    if(!game.can_edit(index,int32_t(s.user_id()))) return "Don't tag people's worlds.";
    auto found=game.fixture_tiles.find(index);
    const uint16_t current=found==game.fixture_tiles.end()?0:uint16_t(found->second.flags&0xe000);
    if(item==varnish && !current) return "Don't waste your varnish on an unpainted block!";
    if(!fg && !game.background[index]) return "There's nothing to paint!";
    if(current==p->flags) return "That block is already painted that color!";
    auto& tile=game.fixture_tiles[index];
    tile.flags=uint16_t((tile.flags&~0xe000)|p->flags);
    if(!tile.flags && !tile.parent && tile.extra.empty()) game.fixture_tiles.erase(index);
    packets.push_back(effect_packet(0xa8,float(x*32+16),float(y*32+16),0.f,float(p->colour)));
    packets.push_back(game.lock_update(index)); // BroadcastFullTileUpdate
    room().dirty=true;
    return "";
}

// ---- Hair dye (eConsumableType 12, branch 005cc005) ----
// Stat 0x82 is 0xBBGGRRAA; an unset stat (low byte not 0xff) counts as white.
// Each use moves every channel toward the dye colour by SetIntWithTarget
// @0049e4c0 steps: 0x20 on the dye's own channel, 0x10 on the others; black
// dye and shampoo step 0x20 on all three.
inline int toward(int value,int target,int step) {
    if(target<value) return std::max(value-step,target);
    return std::min(value+step,target);
}
struct Dye { std::string refusal, line; uint32_t colour=0; };
inline Dye dye(uint32_t current,uint16_t item,uint32_t target,bool hair,bool in_bathtub) {
    Dye d;
    if(!in_bathtub) { d.refusal="You'll make a huge mess if you do that outside the Bathtub!"; return d; }
    if(!hair) { d.refusal="You don't have any hair!"; return d; }
    if((current&0xff)!=0xff) current=0xffffffff;
    if(current==target) {
        d.refusal=item==shampoo?"Your hair is already clean!":"Your hair is already that color!"; return d;
    }
    int s1=0x10,s2=0x10,s3=0x10;
    if(item==3822) s1=0x20;                         // Red
    else if(item==3824) s2=0x20;                    // Green
    else if(item==3826) s3=0x20;                    // Blue
    else if((item&~2)==3828) s1=s2=s3=0x20;         // Black dye, Shampoo
    const int r=toward(int(current>>8&0xff),int(target>>8&0xff),s1);
    const int g=toward(int(current>>16&0xff),int(target>>16&0xff),s2);
    const int b=toward(int(current>>24&0xff),int(target>>24&0xff),s3);
    d.colour=uint32_t(r)<<8|uint32_t(g)<<16|uint32_t(b)<<24|0xff;
    d.line=item==shampoo?"Your hair got cleaner!":"You dyed your hair!";
    return d;
}

// ---- Terraformer blasts (eConsumableType 5) ----
// ClientDialog::OnRequestUseTerraformer @0061eee0.
inline std::string blast_dialog(uint16_t item) {
    const auto id=std::to_string(item);
    return "set_default_color|`o\nadd_label_with_icon|big|`w"+side::item_name(item)+"``|left|"+id+"|\n"
        "add_textbox|This item creates a new world!  Enter a unique name for it.|left|\n"
        "add_text_input|worldname|New World Name||24|\n"
        "embed_data|itemID|"+id+"\nend_dialog|terraformer_reply|Cancel|`5Create!``|\n";
}
// Item to eTerraformType, from the switch at 00616f7e.
inline int blast_type(uint16_t item) {
    switch(item) {
        case 830: return terraformer::beach;
        case 942: return terraformer::desert;
        case 1060: return terraformer::harvest;
        case 1136: return terraformer::mars;
        case 1402: return terraformer::empty;
        case 1532: return terraformer::undersea;
        case 3562: return terraformer::cave;
        case 4774: return terraformer::jungle;
        default: return -1;
    }
}
// Validation of ClientDialog::HandleTerraformerReply @00616e50, in its order.
// The name is stripped of colour codes and upper-cased first.
inline std::string blast_problem(const Session& s,uint16_t item,const std::string& name) {
    if(blast_type(item)<0) return "-";
    if(!s.inventory.quantity(item)) return "You don't actually have one of those!";
    if(name.empty()) return "You want to magically create a world with no name?  I don't think so.";
    if(name.size()>24) return "That world name is too long!";
    if(travel::population.count(name) || worlds.rooms.count(name) || std::filesystem::exists(worlds.file(name)))
        return "That world name already exists.  You'll have to be more original.  Maybe add some numbers after it?";
    const auto low=side::lower(name);
    if(!swear::name_allowed(low)) return "To reduce confusion, that world name isn't allowed.";
    if(!swear::clean(name)) return "That would be an inappropriate name and you know it!  Try another.";
    if(!travel::valid(name)) return "Sorry, a world name can't contain special characters or spaces.";
    if(swear::bad_world_name(low)) return "Not a great world name, kids play this game!";
    if(name=="TEST" || travel::minimum_level(name)) return "The device magically fails to work with that name.  Strange!";
    if(item==830 && s.inventory.quantity(fireworks)<100) return "Requires 100 Fireworks to launch!";
    return "";
}
inline std::string strip_colours(const std::string& text) {
    std::string out;
    for(size_t i=0;i<text.size();++i) { if(text[i]=='`') { ++i; continue; } out+=text[i]; }
    return out;
}

// ---- Birth Certificate (item 1280, branch 005c50c3) ----
// ClientDialog::OnRequestNameChangeDialog @00614120.
inline std::string name_change_dialog(const std::string& error="") {
    std::string out="set_default_color|`o\nadd_label_with_icon|big|`wChange your GrowID``|left|1280|\n";
    if(!error.empty()) out+="add_textbox|`4"+error+"``|left|\n";
    return out+"add_smalltext|This will change your GrowID `4permanently``.  You can't change it again for 30 days.<CR>Your `wBirth Certificate`` will be consumed if you click `5Change It``.<CR>Choose an appropriate name or `6we will change it for you!``|left|\n"
        "add_textbox|Enter your new name:|left|\nadd_text_input|name_box|||32|\nadd_spacer|small|\n"
        "end_dialog|name_change|Cancel|Change it!|\n";
}
inline std::string name_confirm_dialog(const std::string& name) {
    return "set_default_color|`o\nadd_label_with_icon|big|`wChange your GrowID``|left|1280|\n"
        "add_textbox|Are you absolutely sure you want to use up 1 `2Birth Certificate`` to permanently change your name to \"`9"+name+"``\"?|left|\n"
        "add_smalltext|This will change your GrowID `4permanently``.  You can't change it again for 30 days.<CR>Your `wBirth Certificate`` will be consumed if you click `5Change It``.<CR>Capitalization will be exactly as shown above.<CR>Choose an appropriate name or `6we will change it for you!``|left|\n"
        "embed_data|name_box|"+name+"\nembed_data|okay|1\nend_dialog|name_change|Cancel|Change it!|\n";
}
// ClientDialog::HandleNameChange @0061a800 checks, in order.
inline std::string name_problem(const Session& s,const std::string& name) {
    if(name.find(' ')!=std::string::npos) return "`4Oops!``  Your `$GrowID`` name can't have spaces in it.";
    if(name.find('`')!=std::string::npos) return "`4Oops!`` You can't use color codes in your `$GrowID``.";
    if(name.size()<3 || name.size()>12) return "`4Oops!``  Your `wGrowID`` must be between `$3`` and `$12`` characters long.";
    if(name==s.grow_id) return "`4Oops!`` That's exactly the name you already have! Don't waste your Birth Certificate.";
    if(!std::all_of(name.begin(),name.end(),[](unsigned char c){return std::isalnum(c);}))
        return "`4Oops!`` You can only use letters and numbers in your GrowID.";
    if(!swear::clean(name)) return "`4Oops!``  That is not a great choice for a name... kids play on here, man!"; // OnGrowIDRequest @0052a530
    if(!swear::name_allowed(side::lower(name))) return "`4Oops!``  To reduce confusion, that `wname`` has been `$reserved``.  Please choose a different `wGrowID`` name.";
    const auto key=grow_key(name);
    bool taken=grow_accounts.count(key) && grow_accounts.at(key).user_id!=s.account_id;
    for(const auto& [login,entry]:mock_auth_accounts()) taken|=grow_key(entry.name)==key && entry.id!=s.account_id;
    taken|=renamed_taken(key,s.account_id);
    if(taken) return "`4Oops!`` The name `w"+name+"`` is so cool someone else has already taken it.  Please choose a different name.";
    return "";
}

// Hook for a subtype-3 tile request. Returns false when the item is not one of these.
inline bool use(ENetPeer* peer,Session& s,uint16_t item,int x,int y) {
    if(!s.inventory.quantity(item)) return false;
    if(item==experience_potion) {
        // Branch 005cd1f8: GainXP(10000), positioned eat sound, private bubble.
        consume(peer,s,item);
        gain_xp(peer,s,10000);
        each([&](ENetPeer* p,Session&) { side::sfx(p,"audio/eat.wav"); });
        bubble(peer,s,"`5GULP! You got smarter!``");
        send_bytes(peer,wire::update(9,s.inventory.serialize()));
        return true;
    }
    if(item==birth_certificate) {
        if(s.grow_id.empty()) bubble(peer,s,"You need a `$GrowID`` to change your `$GrowID``!");
        else if(playmod_manager::has(s,55)) bubble(peer,s,"You can't change your `$GrowID`` again so soon!");
        else call(peer,{V::str("OnDialogRequest"),V::str(name_change_dialog())});
        send_bytes(peer,wire::update(9,s.inventory.serialize()));
        return true;
    }
    if(blast_type(item)>=0) {
        call(peer,{V::str("OnDialogRequest"),V::str(blast_dialog(item))});
        send_bytes(peer,wire::update(9,s.inventory.serialize()));
        return true;
    }
    if(paint_of(item)) {
        std::vector<wire::Bytes> packets;
        const auto refusal=paint(s,item,x,y,packets);
        if(!refusal.empty()) bubble(peer,s,refusal);
        else {
            for(const auto& packet:packets) each([&](ENetPeer* p,Session&) { send_bytes(p,packet); });
            consume(peer,s,item);
        }
        send_bytes(peer,wire::update(9,s.inventory.serialize()));
        return true;
    }
    if(item>=3822 && item<=3830 && !(item&1)) {
        const auto* row=consumables::table.count(item)?consumables::table.at(item):nullptr;
        if(!row || row->type!=12) return false;
        // [I] The dye's target bits select the user only; the player stands in the bathtub.
        const auto feet=side::tile_of(s);
        const bool bathtub=room().game.foreground[feet]==230; // Bathtub
        auto d=dye(s.progress.hair,item,row->value,s.clothing[7]!=0,bathtub); // GetClothingIDByBodyPart(7): hair
        if(!d.refusal.empty()) bubble(peer,s,d.refusal);
        else {
            s.progress.hair=d.colour;
            each([&](ENetPeer* p,Session& other) {
                call_target(p,s.id,{V::str("OnAction"),V::str("/shower")});
                side::sfx(p,"audio/shower.wav");
                character_state::send(p,s);
                (void)other;
            });
            bubble(peer,s,d.line);
            consume(peer,s,item);
        }
        send_bytes(peer,wire::update(9,s.inventory.serialize()));
        return true;
    }
    return false;
}

// Dialog replies: terraformer_reply and name_change.
inline bool handle_text(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    if(s.phase!=Phase::world || field(f,"action")!="dialog_return") return false;
    const auto dialog=field(f,"dialog_name");
    if(dialog=="terraformer_reply") {
        const auto item=uint16_t(std::atoi(field(f,"itemID").c_str()));
        auto name=strip_colours(field(f,"worldname"));
        for(char& c:name) c=char(std::toupper(static_cast<unsigned char>(c)));
        const auto problem=blast_problem(s,item,name);
        if(problem=="-") return true;
        if(!problem.empty()) { bubble(peer,s,problem); return true; }
        if(!worlds.prepare(name)) { bubble(peer,s,"The device magically fails to work with that name.  Strange!"); return true; }
        auto& target=worlds.rooms.at(name);
        terraformer::make(target.game,terraformer::Type(blast_type(item)));
        target.game.restore_providers(gameplay::World::clock_ms());
        target.dirty=true;
        if(item==830) s.inventory.remove(fireworks,100);
        if(item==1060) achievements::announce(peer,s,achievements::credit(s.progress,0x2e,1,false));
        s.inventory.remove(item,1);
        send_bytes(peer,wire::update(9,s.inventory.serialize()));
        gain_xp(peer,s,1);
        achievements::record(peer,s,achievements::consumed,1);
        const auto line="** `5"+s.name+" activates a "+side::item_name(item)+"! ``**";
        each([&](ENetPeer* p,Session&) { say(p,line); side::bubble(p,s.id,line); });
        log("TERRAFORM world="+name+" type="+std::to_string(blast_type(item)));
        transfer(peer,s,name,""); // LogonListener::SendWorldMoveRequest
        return true;
    }
    if(dialog=="name_change") {
        if(s.grow_id.empty()) { bubble(peer,s,"You need a `$GrowID`` to change your `$GrowID!``"); return true; }
        const auto name=field(f,"name_box");
        if(const auto problem=name_problem(s,name); !problem.empty()) {
            call(peer,{V::str("OnDialogRequest"),V::str(name_change_dialog(problem))}); return true;
        }
        if(!s.inventory.quantity(birth_certificate)) { bubble(peer,s,"Your `wBirth Certificate`` has vanished!"); return true; }
        if(field(f,"okay")!="1") { call(peer,{V::str("OnDialogRequest"),V::str(name_confirm_dialog(name))}); return true; }
        if(moderation::bits(s)&0x41) {   // HandleNameChange: cursed or muted players are refused
            call(peer,{V::str("OnDialogRequest"),V::str(name_change_dialog("`4Oops!``  Cursed or muted people cannot change their `$GrowID``."))}); return true;
        }
        moderation::add_note(side::key_of(s),"Use birthcert, used to be called "+s.name);
        s.inventory.remove(birth_certificate,1);
        send_bytes(peer,wire::update(9,s.inventory.serialize()));
        playmod_manager::apply(peer,s,playmod_manager::add(s,birth_certificate,55,0,gameplay::World::clock_ms()));
        rename(s,name);
        call(peer,{V::str("OnDialogRequest"),V::str(
            "set_default_color|`o\nadd_label_with_icon|big|`wYour GrowID has changed!``|left|1280|\n"
            "add_textbox|Your new `$GrowID`` is `w"+name+"``. Write it down, it will be required to log on from now on!|left|\n"
            "end_dialog|growid_apply|Continue||\n")});
        each([&](ENetPeer* p,Session&) { call_target(p,s.id,{V::str("OnNameChanged"),V::str(legendary::shown_name(s))}); });
        side::sfx(peer,"audio/piano_nice.wav",150);
        log("NAME_CHANGE user="+std::to_string(s.user_id()));
        return true;
    }
    return false;
}
} // namespace consumable_effects
