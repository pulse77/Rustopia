// SPDX-License-Identifier: MIT
#pragma once

// Lock dialog and access offers from the historical server:
// ClientDialog::OnRequestDialogLock @00622f00, HandleLockEdit @006185d0,
// GameClient::SendLockRequest @00533cc0, AcceptLockRequest @00534100,
// OnAcceptAccessDialog @006b3d40, HandleAccessDialog @00696560,
// OnRequestUnaccessDialog @006b3a20, HandleUnaccessDialog @00696240 and
// GameWorld::OnPunchedSomeoneElsesLock @005a2270.
// Strings: docs/research/server-parity/dialogs.md "lock_edit" and world-tiles.md section 6.
// The world-lock owner layout follows the 5.63 capture client/src/dialog_fixtures/modern-351.txt.
namespace lock_access {
using V=wire::Variant;
inline std::vector<std::string> names;
constexpr size_t max_users=26; // 0x1a
struct Offer { int32_t owner; size_t index; std::string world; uint16_t item; };
inline std::map<int32_t,Offer> offers;          // target user -> pending offer
inline std::map<int32_t,uint64_t> last_offer;   // owner user -> steady ms

inline void (*on_shared)(Session&)=nullptr; // late_features.hpp: accepted access to a lock
inline std::string lock_name(uint16_t id) { return id<names.size()?names[id]:"Lock"; }
inline std::string user_name(int32_t user) {
    for(const auto& [name,room]:worlds.rooms) for(const auto& [peer,player]:room.players)
        if(int32_t(player->user_id())==user) return player->name;
    for(const auto& [key,account]:grow_accounts) if(int32_t(account.user_id)==user) return account.name;
    return "#"+std::to_string(user);
}
inline void bubble(ENetPeer* peer,const Session& s,const std::string& text) {
    call(peer,{V::str("OnTalkBubble"),V::sint(s.id),V::str(text),V::sint(0),V::sint(1)});
}
inline void everyone(const std::string& text) {
    for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED) say(other,text);
}
inline void broadcast_tile(size_t index) {
    const auto update=room().game.lock_update(index);
    for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED) send_bytes(other,update);
}
inline std::vector<int32_t> users_of(const gameplay::World::Lock& lock) {
    std::vector<int32_t> users;
    for(auto id:lock.access) if(id>0) users.push_back(id);
    return users;
}
inline int bpm_of(const gameplay::World::Lock& lock) {
    for(auto id:lock.access) if(id<0) return -id;
    return 100;
}
inline void store(size_t index,const gameplay::World::Lock& lock,const std::vector<int32_t>& users,int bpm,bool pub,uint8_t flags) {
    auto access=users;
    if(bpm!=100) access.push_back(-bpm); // HandleLockEdit stores the BPM as a negative entry
    room().game.set_lock(index,room().game.foreground[index],lock.owner,access,pub,flags);
}
inline std::string header(uint16_t id) {
    return "set_default_color|`o\nadd_label_with_icon|big|`wEdit "+lock_name(id)+"``|left|"+std::to_string(id)+"|\nadd_popup_name|LockEdit|\n";
}
// The world rating category and the World Key button of the World Lock dialog
// (OnRequestDialogLock @00622f00); last_features.hpp fills them in.
constexpr uint16_t royal_lock=4802;
inline std::string (*world_options)(const Session&,int32_t owner)=nullptr;
inline bool (*world_button)(ENetPeer*,Session&,const std::string&)=nullptr;
inline std::string owner_dialog(size_t index,const gameplay::World::Lock& lock,const Session& s) {
    const auto id=room().game.foreground[index];
    const bool world=gameplay::World::is_world_lock(id);
    const auto users=users_of(lock);
    std::string d=header(id)+"add_label|small|`wAccess list:``|left\nembed_data|tilex|"+std::to_string(index%100)
        +"\nembed_data|tiley|"+std::to_string(index/100)+"\nadd_spacer|small|\n";
    for(auto user:users) d+="add_checkbox|checkbox_"+std::to_string(user)+"|`w"+user_name(user)+"``|1\n";
    if(users.empty()) d+="add_label|small|Currently, you're the only one with access.``|left\n";
    d+=users.size()<max_users?"add_spacer|small|\nadd_player_picker|playerNetID|`wAdd``|\n"
                             :"add_spacer|small|\nadd_label|small|`4(max players added)``|left\n";
    const auto pub=std::string(lock.public_access?"1":"0");
    if(world) {
        d+="add_checkbox|checkbox_public|Allow anyone to Build and Break|"+pub+"\n"
           "add_checkbox|checkbox_disable_music|Disable Custom Music Blocks|"+((lock.flags&0x10)?"1":"0")+"\n"
           "add_text_input|tempo|Music BPM|"+std::to_string(bpm_of(lock))+"|3|\n"
           "add_checkbox|checkbox_disable_music_render|Make Custom Music Blocks invisible|"+((lock.flags&0x20)?"1":"0")+"\n"
           "add_text_input|minimum_entry_level|World Level: |"+std::to_string(room().game.min_level)+"|3|\n"
           "add_smalltext|Set minimum world entry level.|\n";
        if(id==royal_lock)
            d+="add_textbox|Ye Royal Options|left|\nadd_checkbox|checkbox_silence|Silence, Peasants!|"+std::string((lock.flags&0x40)?"1":"0")
                +"\nadd_checkbox|checkbox_rainbow|Royal Rainbows!|"+((lock.flags&0x80)?"1":"0")+"\n";
    } else {
        d+=std::string("add_checkbox|checkbox_public|")+(id==4994?"Allow anyone to Build or Break":"Allow anyone to build")+"|"+pub+"\n"
           "add_checkbox|checkbox_ignore|Ignore empty air|"+((lock.flags&1)?"1":"0")+"\n"
           "add_button|recalcLock|`wRe-apply lock``|noflags|0|0|\n";
        if(id==4994)
            d+="add_smalltext|This lock allows Building or Breaking.|left|\n"
               "add_smalltext|(ONLY if \"Allow anyone to Build or Break\" is checked above)!|left|\n"
               "add_smalltext|Leaving this box unchecked only allows Breaking.|left|\n"
               "add_checkbox|checkbox_buildonly|Only Allow Building!|"+std::string((lock.flags&0x40)?"1":"0")+"\n"
               "add_smalltext|People with lock access can both build and break unless you check below. The lock owner can always build and break.|left|\n"
               "add_checkbox|checkbox_admins|Admins Are Limited|"+((lock.flags&0x80)?"1":"0")+"\n";
    }
    if(world && world_options) d+=world_options(s,lock.owner);
    return d+"end_dialog|lock_edit|Cancel|OK|\n";
}
// Wrenching a lock. Returns false when the tile is not a lock.
inline bool wrench(ENetPeer* peer,Session& s,size_t index) {
    const auto lock=room().game.lock_at(index);
    if(!lock) return false;
    const auto me=int32_t(s.user_id());
    s.lock_edit_index=int(index);
    if(lock->owner==me) {
        call(peer,{V::str("OnDialogRequest"),V::str(owner_dialog(index,*lock,s))});
        return true;
    }
    const auto users=users_of(*lock);
    if(std::find(users.begin(),users.end(),me)!=users.end()) {
        call(peer,{V::str("OnDialogRequest"),V::str(header(room().game.foreground[index])
            +"embed_data|tilex|"+std::to_string(index%100)+"\nembed_data|tiley|"+std::to_string(index/100)
            +"\nadd_label|small|This lock is owned by `w"+user_name(lock->owner)+"``, but I have access on it.|left\n"
            "end_dialog|lock_edit|Cancel|Remove My Access|\n")});
        return true;
    }
    s.lock_edit_index=-1;
    bubble(peer,s,"I'm `4unable`` to pick the lock.");
    return true;
}
// OnPunchedSomeoneElsesLock: a lock owned by someone else is never damaged.
inline bool punched(ENetPeer* peer,Session& s,size_t index) {
    const auto lock=room().game.lock_at(index);
    const auto me=int32_t(s.user_id());
    if(!lock || lock->owner==me) return false;
    const auto users=users_of(*lock);
    std::string text="`w"+user_name(lock->owner)+"``'s `$"+lock_name(room().game.foreground[index])+"``.";
    if(lock->public_access) text+=" (`wOpen to public``)";
    else if(std::find(users.begin(),users.end(),me)!=users.end()) text+=" (`wAccess granted``)";
    else text+=" (`4No access``)";
    bubble(peer,s,text);
    return true;
}
inline void offer(ENetPeer* peer,Session& s,size_t index,const gameplay::World::Lock& lock,const std::string& net) {
    Session* target=nullptr; ENetPeer* target_peer=nullptr;
    for(const auto& [other,player]:room().players)
        if(other->state==ENET_PEER_STATE_CONNECTED && std::to_string(player->id)==net) { target=player; target_peer=other; }
    if(!target) { bubble(peer,s,"Unable to add person to lock.  Try again."); return; }
    const auto them=int32_t(target->user_id());
    const auto users=users_of(lock);
    if(them==lock.owner) { bubble(peer,s,"I already have access!"); return; }
    if(std::find(users.begin(),users.end(),them)!=users.end()) { bubble(peer,s,"`w"+target->name+"`` already has access to the lock."); return; }
    if(users.size()>=max_users) { bubble(peer,s,"`w"+target->name+"`` can't be added, the lock is full!"); return; }
    const auto now=gameplay::World::clock_ms();
    if(auto last=last_offer.find(lock.owner); last!=last_offer.end() && now<last->second+5000) {
        bubble(peer,s,"`4You need to wait a little bit before accessing someone else.``"); return;
    }
    last_offer[lock.owner]=now;
    const auto id=room().game.foreground[index];
    offers[them]={lock.owner,index,travel::world(),id};
    say(target_peer,s.name+" wants to add you to a "+lock_name(id)+". Wrench yourself to accept.");
    call(target_peer,{V::str("OnPlayPositioned"),V::str("audio/secret.wav")});
    bubble(peer,s,"Offered "+target->name+" access to lock.");
}
// Self-wrench menu row while an offer is pending.
inline std::string accept_button(const Session& s) {
    const auto found=offers.find(int32_t(s.user_id()));
    if(found==offers.end() || found->second.world!=travel::world()) return "";
    return "add_button|acceptlock|`2Accept Access on "+lock_name(found->second.item)+"``|noflags|0|0|\n";
}
inline void remove_user(size_t index,int32_t user) {
    const auto lock=room().game.lock_at(index);
    if(!lock) return;
    auto users=users_of(*lock);
    users.erase(std::remove(users.begin(),users.end(),user),users.end());
    store(index,*lock,users,bpm_of(*lock),lock->public_access,lock->flags);
    broadcast_tile(index);
}
inline bool unaccess_all(int32_t user) {
    bool any=false;
    for(size_t i=0;i<room().game.foreground.size();++i) {
        const auto lock=room().game.lock_at(i);
        if(!lock || lock->owner==user) continue;
        const auto users=users_of(*lock);
        if(std::find(users.begin(),users.end(),user)==users.end()) continue;
        remove_user(i,user); any=true;
    }
    return any;
}
inline void unaccess_dialog(ENetPeer* peer) {
    call(peer,{V::str("OnDialogRequest"),V::str(
        "set_default_color|`o\nadd_label_with_icon|small|Remove Your Access From World|left|242|\n"
        "add_textbox|Any locks you placed will still be owned by you, but you will be removed from any other locks that you have access on.|left|\n"
        "end_dialog|unaccess|No|Yes|\n")});
}
inline bool handle(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    if(s.phase!=Phase::world || field(f,"action")!="dialog_return") return false;
    const auto dialog=field(f,"dialog_name"), button=field(f,"buttonClicked");
    const auto me=int32_t(s.user_id());
    if(button=="acceptlock") {
        const auto found=offers.find(me);
        if(found==offers.end()) return true;
        call(peer,{V::str("OnDialogRequest"),V::str(
            "set_default_color|`o\nadd_label_with_icon|small|Accept Access To World|left|"+std::to_string(found->second.item)+"|\n"
            "add_smalltext|When you have access to a world, you are responsible for anything the world's owners or other admins do.|left|\n"
            "add_smalltext|Don't accept access to a world unless it is from people you trust.|left|\n"
            "add_smalltext|You can remove your access later by either wrenching the lock, or typing `2/unaccess`` to remove yourself from all locks in the world.|left|\n"
            "end_dialog|acceptaccess|No|Yes|\n")});
        return true;
    }
    if(dialog=="acceptaccess") {
        const auto found=offers.find(me);
        if(found==offers.end()) return true;
        const auto o=found->second; offers.erase(found);
        const auto lock=room().game.lock_at(o.index);
        bool owner_here=false;
        for(const auto& [other,player]:room().players) owner_here=owner_here || int32_t(player->user_id())==o.owner;
        if(o.world!=travel::world() || !lock || lock->owner!=o.owner || !owner_here) return true; // offer dropped
        auto users=users_of(*lock);
        if(users.size()>=max_users || std::find(users.begin(),users.end(),me)!=users.end()) return true;
        users.push_back(me);
        store(o.index,*lock,users,bpm_of(*lock),lock->public_access,lock->flags);
        broadcast_tile(o.index);
        everyone(s.name+" was given access to a "+lock_name(o.item)+".");
        if(on_shared) on_shared(s);
        return true;
    }
    if(dialog=="unaccess") {
        if(unaccess_all(me)) { say(peer,"Removed your access from all locks."); everyone(s.name+" removed their own access from all locks."); }
        else say(peer,"You didn't have access on any locks!");
        return true;
    }
    if(dialog!="lock_edit") return false;
    const auto index=s.lock_edit_index; s.lock_edit_index=-1;
    const auto lock=index>=0?room().game.lock_at(size_t(index)):std::optional<gameplay::World::Lock>{};
    const auto tx=field(f,"tilex"), ty=field(f,"tiley");
    auto same=[](std::string v,int n){ if(!v.empty() && v.back()=='|') v.pop_back(); return v==std::to_string(n); };
    if(!lock || !same(tx,index%100) || !same(ty,index/100)) return true;
    const auto id=room().game.foreground[size_t(index)];
    if(lock->owner!=me) {
        auto users=users_of(*lock);
        if(std::find(users.begin(),users.end(),me)==users.end()) { log("LOCK "+s.name+" tried to hack lock?"); return true; }
        remove_user(size_t(index),me);
        bubble(peer,s,"I've removed my access!");
        everyone(s.name+" removed their access from a "+lock_name(id)+".");
        return true;
    }
    auto flag=[&](const char* name){ return field(f,name)=="1"; };
    uint8_t flags=lock->flags;
    auto set=[&](uint8_t bit,bool on){ flags=uint8_t(on?(flags|bit):(flags&~bit)); };
    const bool world=gameplay::World::is_world_lock(id);
    int bpm=bpm_of(*lock);
    if(world) {
        set(0x10,flag("checkbox_disable_music")); set(0x20,flag("checkbox_disable_music_render"));
        if(f.count("tempo")) {
            const auto text=field(f,"tempo");
            int value=text.empty() || text.size()>3 || text.find_first_not_of("0123456789")!=std::string::npos?-1:std::stoi(text);
            if(value==0) value=100;
            if(value<20 || value>200) bubble(peer,s,"Tempo must be from 20-200 BPM.");
            else bpm=value;
        }
        if(f.count("minimum_entry_level")) {
            const auto text=field(f,"minimum_entry_level");
            if(!text.empty() && text.size()<=3 && text.find_first_not_of("0123456789")==std::string::npos)
                room().game.min_level=uint8_t(std::clamp(std::stoi(text),1,100));
        }
        if(id==royal_lock) { // HandleLockEdit 006192f2, 00619453
            const bool silence=flag("checkbox_silence");
            if(silence!=bool(lock->flags&0x40))
                everyone("`9"+s.name+(silence?"```w has silenced the peasants!``":"```w has allowed the peasants to speak.``"));
            set(0x40,silence); set(0x80,flag("checkbox_rainbow"));
        }
    } else {
        set(0x01,flag("checkbox_ignore"));
        if(id==4994) { set(0x40,flag("checkbox_buildonly")); set(0x80,flag("checkbox_admins")); }
    }
    const bool pub=f.count("checkbox_public")?flag("checkbox_public"):lock->public_access;
    auto users=users_of(*lock);
    std::vector<int32_t> removed;
    for(auto user:users) if(field(f,"checkbox_"+std::to_string(user))=="0") removed.push_back(user);
    for(auto user:removed) users.erase(std::remove(users.begin(),users.end(),user),users.end());
    store(size_t(index),*lock,users,bpm,pub,flags);
    if(world && pub!=lock->public_access)
        everyone(s.name+" has set the `$World Lock`` to "+(pub?"`$PUBLIC``":"`4PRIVATE``"));
    for(auto user:removed) {
        for(const auto& [other,player]:room().players) if(int32_t(player->user_id())==user)
            say(other,"`w"+s.name+"`` has `4removed`` your access from a lock on world `w"+travel::world()+"``.");
        everyone(user_name(user)+" was removed from a "+lock_name(id)+".");
    }
    if(world && world_button && world_button(peer,s,button)) { room().dirty=true; broadcast_tile(size_t(index)); return true; }
    if(button=="recalcLock" && !world) room().game.reapply_area_lock(size_t(index));
    if(button=="recalcLock" && !world) {
        // ApplyAndBroadcastLockChange: resend the whole map region the lock now covers.
        for(size_t i=0;i<room().game.foreground.size();++i) {
            const auto t=room().game.fixture_tiles.find(i);
            if(t!=room().game.fixture_tiles.end() && t->second.parent==size_t(index)) broadcast_tile(i);
        }
    }
    broadcast_tile(size_t(index));
    if(const auto net=field(f,"playerNetID"); !net.empty() && net!="0") {
        const auto now=room().game.lock_at(size_t(index));
        if(now) offer(peer,s,size_t(index),*now,net);
    }
    room().dirty=true;
    return true;
}
}
