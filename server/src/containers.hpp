// SPDX-License-Identifier: MIT
// Dialog-driven containers (dialogs.md section 4): mailbox, bulletin board,
// donation box, display block and vending machine. Contents are server state;
// the 5.63 tile extras carry only what the client draws (display/vending item
// and price, the 0x40 "has contents" tile flag). Contents are kept in memory.
#pragma once
namespace containers {
using namespace dialogs;
struct Letter { uint32_t sender=0; std::string name, text; };
struct Gift { uint32_t sender=0; std::string name, note; uint16_t item=0; unsigned count=0; };
struct Box {
    uint16_t item=0;          // foreground the state belongs to
    uint64_t placed=0;        // warm-up clock for donation boxes and display blocks
    std::vector<Letter> letters; // mailbox letters and bulletin posts
    std::vector<Gift> gifts;
    unsigned stock=0, earned=0;  // vending: item and price live in the tile extra
    uint8_t board=0;          // bulletin extra flags: 0x08 private, 0x10 hide names
    unsigned min_rarity=2;    // 00661ad1: 2 until the owner sets one
};
inline std::map<std::string,std::map<unsigned,Box>> boxes;
constexpr unsigned max_letters=20, max_per_visitor=3, max_gifts=20, vending_max_stock=5000;
constexpr unsigned max_posts=20; // HandleBulletinEdit 00659e22: the oldest posts go first
constexpr unsigned vending_max_price=20000, vending_max_earned=1000000;
constexpr uint64_t warm_up=5000;
enum Kind { none, mailbox, bulletin, donation, display, vending };
inline Kind kind_of(unsigned item) {
    switch(item_action(item)) {
        case 33: return mailbox;
        case 34: return bulletin;
        case 47: return donation;
        case 61: return display;
        case 62: return vending;
    }
    return none;
}
// 5.63 extra kinds for the three text containers (str, str, str, u8 on the wire).
inline uint8_t extra_kind(unsigned action) { return action==33?6:action==34?7:action==47?12:0; }
inline Box& box(unsigned index) {
    auto& b=boxes[travel::world()][index];
    const auto fg=room().game.foreground[index];
    if(b.item!=fg) { b=Box{}; b.item=fg; }
    return b;
}
// Called before placement so the warm-up starts with the tile.
inline void placing(unsigned index,unsigned item) {
    if(kind_of(item)==none || room().game.foreground[index]) return;
    auto& b=boxes[travel::world()][index];
    b=Box{}; b.item=uint16_t(item); b.placed=now_ms();
}
// Contents belong to the lock's owner and access list; a public lock does not hand
// them to visitors. Outside a lock anyone with edit access is the owner.
inline bool owns(unsigned index,const Session& s) {
    const auto& game=room().game;
    const auto controller=game.controlling_lock(index);
    if(!controller) return true;
    const auto lock=game.lock_at(*controller);
    if(!lock) return false;
    const auto me=int32_t(s.user_id());
    return lock->owner==me || std::find(lock->access.begin(),lock->access.end(),me)!=lock->access.end();
}
inline bool lock_public(unsigned index) {
    const auto controller=room().game.controlling_lock(index);
    const auto lock=controller?room().game.lock_at(*controller):std::nullopt;
    return lock && lock->public_access;
}
inline void set_contents_flag(unsigned index,bool on) {
    auto& flags=room().game.fixture_tiles[index].flags;
    const auto next=uint16_t(on?(flags|0x40):(flags&~0x40));
    if(next==flags) return;
    flags=next;
    social::publish(index);
}
inline void write_extra(unsigned index,const wire::Bytes& body) {
    auto& tile=room().game.fixture_tiles[index];
    tile.extra=body; tile.flags|=1;
    social::publish(index);
    room().dirty=true;
}
inline uint32_t extra_word(unsigned index,size_t offset) {
    const auto found=room().game.fixture_tiles.find(index);
    if(found==room().game.fixture_tiles.end() || found->second.extra.size()<offset+4) return 0;
    return wire::at32(found->second.extra.data()+offset);
}
inline uint16_t displayed(unsigned index) { return uint16_t(extra_word(index,1)); }
inline uint16_t vend_item(unsigned index) { return uint16_t(extra_word(index,1)); }
inline int32_t vend_price(unsigned index) { return int32_t(extra_word(index,5)); }
inline void write_display(unsigned index,uint16_t item) {
    wire::Writer w(5); w.u8(23); w.u32(item); write_extra(index,w.data);
}
inline void write_vending(unsigned index,uint16_t item,int32_t price) {
    wire::Writer w(9); w.u8(24); w.u32(item); w.u32(uint32_t(price)); write_extra(index,w.data);
}
inline std::string title(unsigned index) {
    const auto item=room().game.foreground[index];
    return "set_default_color|`o\nadd_label_with_icon|big|`w"+item_name(item)+"``|left|"+std::to_string(item)+"|\n";
}
inline unsigned posts_by(const Box& b,uint32_t user) {
    return unsigned(std::count_if(b.letters.begin(),b.letters.end(),[&](const Letter& l){return l.sender==user;}));
}
inline unsigned gifts_by(const Box& b,uint32_t user) {
    return unsigned(std::count_if(b.gifts.begin(),b.gifts.end(),[&](const Gift& g){return g.sender==user;}));
}
inline std::string plural(unsigned n,const std::string& word) { return std::to_string(n)+"`` "+word+(n==1?"":"s"); }

// OnRequestDialogMailbox @00650880.
inline std::string mailbox_script(unsigned index,const Session& s) {
    auto& b=box(index);
    std::string script=title(index)+embed_tile(index);
    if(owns(index,s)) {
        if(b.letters.empty()) script+="add_textbox|Your mailbox is currently empty.|left|\n";
        else {
            script+="add_textbox|You have `w"+plural(unsigned(b.letters.size()),"letter")+":|left|\n";
            for(const auto& l:b.letters) script+="add_label_with_icon|small|`#\""+l.text+"\" - `w"+l.name+"``|left|660|\nadd_spacer|small|\n";
        }
        script+="add_spacer|small|\nadd_button|clear|`4Empty Mailbox``|noflags|0|0|\n";
        if(b.letters.size()<max_letters)
            script+="add_textbox|Write a letter to yourself?|left|\nadd_text_input|sign_text|||128|\nadd_spacer|small|\nadd_button|send|`2Send Letter``|noflags|0|0|\n";
        else script+="add_textbox|This mailbox already has `w"+std::to_string(b.letters.size())+"`` letters in it, can't add more until you clear them.|left|\n";
    } else if(b.letters.size()>=max_letters) script+="add_textbox|This mailbox already has `w20`` letters in it.  Try again later.|left|\n";
    else if(posts_by(b,s.user_id())>=max_per_visitor) script+="add_textbox|You've already crammed `w3 ``of your letters into the mailbox, better wait.|left|\n";
    else script+="add_textbox|Want to leave a message for the owner?|left|\nadd_text_input|sign_text|||128|\nadd_spacer|small|\nadd_button|send|`2Send Letter``|noflags|0|0|\n";
    return script+"end_dialog|mailbox_edit|Cancel||\n";
}
// HandleMailboxEdit @00653320.
inline void mailbox_reply(ENetPeer* peer,Session& s,unsigned index,const Fields& f) {
    auto& b=box(index);
    const auto button=value(f,"buttonClicked");
    if(button=="clear") {
        if(!owns(index,s)) { bubble(peer,s,"You can't figure out how to open it."); return; }
        b.letters.clear();
        bubble(peer,s,"`2Mailbox emptied.``"); sfx(peer,"audio/page_turn.wav");
        set_contents_flag(index,false);
        return;
    }
    if(button!="send") return;
    const auto text=swear::filter(strip_dangerous(field(f,"sign_text")));
    const auto plain=strip_colors(text);
    if(plain.size()>200) { log("HACK Sent way too large letter?"); return; }
    if(plain.size()<3) { bubble(peer,s,"That's not interesting enough to mail."); return; }
    if(b.letters.size()>=max_letters) { bubble(peer,s,"You aren't able to fit another letter inside, it's jammed full."); return; }
    if(!owns(index,s) && posts_by(b,s.user_id())>=max_per_visitor) { bubble(peer,s,"Don't flood the mailbox."); return; }
    b.letters.push_back({s.user_id(),s.name,text});
    bubble(peer,s,"`2You place your letter in the mailbox.``");
    set_contents_flag(index,true);
}

// OnRequestDialogBulletin @00654270.
inline std::string bulletin_script(unsigned index,const Session& s) {
    auto& b=box(index);
    const bool owner=owns(index,s), hide=b.board&0x10;
    const auto icon=std::to_string(room().game.foreground[index]);
    std::string script=title(index)+embed_tile(index)+"add_spacer|small|\n";
    if(b.letters.empty()) script+="add_textbox|The "+item_name(room().game.foreground[index])+" is empty.|left|\n";
    for(size_t i=0;i<b.letters.size();++i) {
        const auto& post=b.letters[i];
        if(hide) script+="add_label|small|`2"+post.text+"``|left|\n";
        else if(owner) script+="add_label_with_icon_button|small|`w"+post.name+": ```2"+post.text+"``|left|660|edit"+std::to_string(i)+"|\n";
        else script+="add_label_with_icon|small|`w"+post.name+": ```2"+post.text+"``|left|660|\n";
    }
    const bool can_post=!(b.board&0x08) || owner;
    const bool posting=can_post && (owner || posts_by(b,s.user_id())<max_per_visitor);
    if(posting) script+="add_textbox|Add to conversation?|left|\nadd_text_input|sign_text|||128|\nadd_spacer|small|\nadd_button|send|`2Add``|noflags|0|0|\n";
    else if(can_post) script+="add_textbox|You already have `w3 ``posts up, take a break!|left|\n";
    if(owner) {
        script+="add_spacer|small|\nadd_label_with_icon|big|`wOwner Options|left|"+icon+"|\n";
        script+=hide?"add_textbox|Uncheck `5Hide names`` to enable individual comment removal options.|left|\n"
                    :"add_textbox|To remove an individual comment, click the icon to the left of it.|left|\n";
        script+="add_spacer|small|\nadd_button|clear|`4Clear Board``|noflags|0|0|\n";
        script+=std::string("add_checkbox|checkbox_locked|Public can add|")+((b.board&0x08)?"0":"1")+"\n";
        script+=std::string("add_checkbox|checkbox_hide|Hide names|")+(hide?"1":"0")+"\n";
        return script+"end_dialog|bulletin_edit|Cancel|OK|\n";
    }
    return script+(posting?"end_dialog|bulletin_edit|Cancel||\n":"end_dialog|bulletin_edit|Continue||\n");
}
// HandleBulletinEdit @00659650 and HandleRemoveBulletin @00655d10.
inline void bulletin_reply(ENetPeer* peer,Session& s,unsigned index,const Fields& f,bool removal) {
    auto& b=box(index);
    const bool owner=owns(index,s);
    const auto button=value(f,"buttonClicked");
    if(removal) {
        long long n=0;
        if(!owner) { bubble(peer,s,"It's not yours, don't do that!"); return; }
        if(!integer(value(f,"delete_index"),n) || n<0 || size_t(n)>=b.letters.size()) { bubble(peer,s,"Can't remove that, it's not there anymore!"); return; }
        b.letters.erase(b.letters.begin()+n);
        bubble(peer,s,"`2Bulletin removed.``");
        return;
    }
    if(owner && f.count("checkbox_locked")) {
        b.board=uint8_t((b.board&~0x08)|(value(f,"checkbox_locked")=="0"?0x08:0));
        b.board=uint8_t((b.board&~0x10)|(value(f,"checkbox_hide")=="1"?0x10:0));
    }
    if(button.rfind("edit",0)==0) {
        long long n=0;
        if(!owner) { bubble(peer,s,"It's not yours, don't do that!"); return; }
        if(!integer(button.substr(4),n) || n<0 || size_t(n)>=b.letters.size()) { bubble(peer,s,"Can't remove that, it's not there anymore!"); return; }
        show(peer,"set_default_color|`o\nadd_label_with_icon|small|Remove`` \"`w"+b.letters[size_t(n)].text+"``\"`` from your board?|left|"
            +std::to_string(room().game.foreground[index])+"|\n"+embed_tile(index)+"embed_data|delete_index|"+std::to_string(n)+"\nend_dialog|remove_bulletin|Cancel|OK|\n");
        return;
    }
    if(button=="clear") {
        if(!owner) { bubble(peer,s,"It's not yours, don't do that!"); return; }
        b.letters.clear();
        bubble(peer,s,"`2Text cleared.``"); sfx(peer,"audio/page_turn.wav");
        return;
    }
    if(button!="send") return;
    if(!owner && (b.board&0x08)) { bubble(peer,s,"The board was just set to private!"); return; }
    const auto text=swear::filter(strip_dangerous(field(f,"sign_text")));
    const auto plain=strip_colors(text);
    if(plain.size()<3 || plain.size()>200) { bubble(peer,s,"That's not interesting enough to post."); return; }
    if(!owner && posts_by(b,s.user_id())>=max_per_visitor) { bubble(peer,s,"Don't flood the board."); return; }
    if(b.letters.size()>=max_posts) b.letters.erase(b.letters.begin());
    b.letters.push_back({s.user_id(),s.name,text});
    bubble(peer,s,"`2Bulletin posted.``"); sfx(peer,"audio/page_turn.wav");
}

// OnRequestDialogDonationBox @00660c70.
inline std::string donation_script(unsigned index,const Session& s) {
    auto& b=box(index);
    std::string script=title(index)+embed_tile(index);
    const auto rarity="(Min rarity: `5"+std::to_string(b.min_rarity)+"``)";
    if(owns(index,s)) {
        if(b.gifts.empty()) script+="add_textbox|The box is currently empty.|left|\n";
        else {
            script+="add_textbox|You have `w"+plural(unsigned(b.gifts.size()),"gift")+" waiting:|left|\n";
            for(const auto& g:b.gifts)
                script+="add_label_with_icon|small|"+item_name(g.item)+" (`w"+std::to_string(g.count)+"``) from `w"+g.name+"```#- \""+g.note+"\"``|left|"+std::to_string(g.item)+"|\n";
            script+="add_spacer|small|\nadd_button|clear|`4Retrieve Gifts``|noflags|0|0|\n";
        }
        if(b.gifts.size()<max_gifts) script+="add_spacer|small|\nadd_item_picker|itemid|`wGive Gift`` "+rarity+"|Choose an item to give yourself|\n";
    } else {
        script+="add_textbox|You see `w"+plural(unsigned(b.gifts.size()),"gift")+" in the box!|left|\n";
        if(b.gifts.size()>=max_gifts) script+="add_textbox|This box already has `w20`` gifts in it.  Try again later.|left|\n";
        else if(gifts_by(b,s.user_id())>=max_per_visitor) script+="add_textbox|You've already crammed `w3 ``of your gifts into the box, better wait.|left|\n";
        else script+="add_textbox|Want to leave a gift for the owner?|left|\nadd_spacer|small|\nadd_item_picker|itemid|`wGive Gift`` "+rarity+"|Choose an item to give|\n";
    }
    return script+"end_dialog|donation_box_edit|Cancel||\n";
}
// ShowDonationBoxItemGive @00641f90.
inline std::string give_script(unsigned index,const Session& s,unsigned item) {
    const auto owned=s.inventory.quantity(uint16_t(item));
    std::string script="set_default_color|`o\nadd_label_with_icon|big|"+item_name(item)+"|left|"+std::to_string(item)+"|\n";
    if(!owned || unlimited(item))
        return script+"add_textbox|You don't seem to have any of those.|left|\nadd_button|cancel|Continue|noflags|0|0|\nend_dialog|give_item|||\n";
    return script+"add_textbox|How many to put in the box as a gift? (Note: You will `4LOSE`` the items you give!)|left|\n"
        "add_text_input|count|Count:|"+std::to_string(owned)+"|5|\nadd_text_input|sign_text|Optional Note:||128|\nadd_spacer|small|\n"
        "embed_data|itemID|"+std::to_string(item)+"\n"+embed_tile(index)+"add_button|give|`4Give the item(s)``|noflags|0|0|\nadd_spacer|small|\n"
        "add_button|cancel|`wCancel``|noflags|0|0|\nend_dialog|give_item|||\n";
}
// HandleDonationBoxEdit @0065f070 and HandleGiveItem @006622e0.
inline void donation_reply(ENetPeer* peer,Session& s,unsigned index,const Fields& f,bool give) {
    auto& b=box(index);
    if(!give) {
        long long item=0;
        if(integer(value(f,"itemid"),item) && item>0 && item<=65535) { show(peer,give_script(index,s,unsigned(item))); return; }
        if(value(f,"buttonClicked")!="clear" || !owns(index,s)) return;
        // Retrieve as much as fits; the rest stays in the box.
        std::vector<Gift> kept;
        for(const auto& g:b.gifts) {
            if(s.inventory.add(g.item,g.count)) continue;
            bubble(peer,s,"I don't have enough room in my backpack to get `5"+item_name(g.item)+"`` ...");
            kept.push_back(g);
        }
        b.gifts=kept;
        send_inventory(peer,s);
        bubble(peer,s,kept.empty()?"`2Box emptied.``":"`2(Couldn't get all of the gifts)``");
        set_contents_flag(index,!kept.empty());
        return;
    }
    if(value(f,"buttonClicked")!="give") return;
    long long item=0,count=0;
    if(!integer(value(f,"itemID"),item) || item<=0 || item>65535 || !integer(field(f,"count"),count)) return;
    if(b.placed && now_ms()<b.placed+warm_up) { bubble(peer,s,"`7[```4The donation box needs to warm up for 5 seconds before use!`7]``"); return; }
    if(count<0) { bubble(peer,s,"That would only have worked if Hamumu programmed this function!"); return; }
    if(!count) return;
    const auto note=swear::filter(strip_dangerous(field(f,"sign_text")));
    if(note.size()>200) return;
    if(b.gifts.size()>=max_gifts) { bubble(peer,s,"You aren't able to fit another gift inside, it's jammed full."); return; }
    if(!owns(index,s) && gifts_by(b,s.user_id())>=max_per_visitor) { bubble(peer,s,"`4Woah nelly, you don't want to be TOO nice.  Try again later.``"); return; }
    if(s.inventory.quantity(uint16_t(item))<count) { bubble(peer,s,"You don't have that to give!"); return; }
    if(untradeable(unsigned(item)) || unlimited(unsigned(item))) { bubble(peer,s,"You can't give that away!"); return; }
    if(fish(unsigned(item))) { bubble(peer,s,"You can't put a live fish in the box!  That would just be mean."); return; }
    if(const auto rarity=room().game.rarity_of(uint16_t(item));rarity && rarity<b.min_rarity) { // 006628f4: rarity 0 passes
        bubble(peer,s,"`7[```4This box only accepts items rarity "+std::to_string(b.min_rarity)+"+ or greater`7]``"); return;
    }
    if(!s.inventory.remove(uint16_t(item),unsigned(count))) return;
    b.gifts.push_back({s.user_id(),s.name,note,uint16_t(item),unsigned(count)});
    send_inventory(peer,s);
    for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED)
        call(other,{V::str("OnTalkBubble"),V::sint(int32_t(s.id)),V::str("`5[```w"+s.name+"`` places `5"+std::to_string(count)+"`` `2"
            +item_name(unsigned(item))+"`` into the "+item_name(room().game.foreground[index])+"`5]``"),V::sint(0),V::sint(1)});
    sfx(peer,"audio/page_turn.wav");
    set_contents_flag(index,true);
}

// OnWrenchDisplayBlock @0066be20.
inline std::string display_script(unsigned index,const Session& s) {
    const auto item=displayed(index);
    std::string script="set_default_color|`o\nadd_label_with_icon|big|`wDisplay Block``|left|2946|\nadd_spacer|small|\n"+embed_tile(index);
    if(!item) return script+"add_textbox|The Display Block is empty. Use an item on it to display the item!|left|\nend_dialog|displayblock|Okay||\n";
    const auto name=item_name(item);
    script+="add_textbox|"+article(name)+" "+name+" is on display here.|left|\n";
    return script+(owns(index,s) && room().game.can_edit(index,int32_t(s.user_id()))?"end_dialog|displayblock|Leave it|Pick it up|\n":"end_dialog|displayblock|Okay||\n");
}
// HandleDisplayBlockDialog @00665f60: OK means "Pick it up".
inline void display_reply(ENetPeer* peer,Session& s,unsigned index) {
    if(!owns(index,s) || !room().game.can_edit(index,int32_t(s.user_id()))) return;
    const auto item=displayed(index);
    if(!item) { bubble(peer,s,"There's nothing in there!"); return; }
    if(!s.inventory.add(item,1)) { bubble(peer,s,"You don't have room to pick that up!"); return; }
    write_display(index,0);
    send_inventory(peer,s);
    bubble(peer,s,"You removed `5"+item_name(item)+"`` from the Display Block.");
}
// OnDropItemOnDisplayBlock @006658e0.
inline void display_place(ENetPeer* peer,Session& s,unsigned index,unsigned item) {
    const auto controller=room().game.controlling_lock(index);
    if(!controller || !room().game.lock_at(*controller)) { bubble(peer,s,"This area must be locked to put your item on display!"); return; }
    if(!owns(index,s)) { bubble(peer,s,"Only the block's owner can place items in it."); return; }
    if(displayed(index)) { bubble(peer,s,"Remove what's in there first!"); return; }
    if(kind_of(item)==display || item_action(item)==3) { bubble(peer,s,"Sorry, no displaying Display Blocks or Locks."); return; }
    if(item==858) { bubble(peer,s,"Don't be a scammer."); return; }
    if(item==world_key) { bubble(peer,s,"No sir."); return; }
    if(untradeable(item)) { bubble(peer,s,"You can't display untradeable items."); return; }
    if(fish(item)) { bubble(peer,s,"If you wanna display a fish, use a fish tank!"); return; }
    const auto& b=box(index);
    auto ended=modern_trade::ended.find(s.id);
    if((b.placed && now_ms()<b.placed+warm_up) || (ended!=modern_trade::ended.end() && now_ms()<ended->second+warm_up)) {
        bubble(peer,s,"`5[`2Wait a few seconds!``]``"); return;
    }
    if(!s.inventory.remove(uint16_t(item),1)) return;
    write_display(index,uint16_t(item));
    send_inventory(peer,s);
    sfx(peer,"audio/blorb.wav");
}

// Vending: World Locks held, counting each Diamond Lock as 100.
inline unsigned locks_held(const Session& s) { return s.inventory.quantity(world_lock_item)+100*s.inventory.quantity(diamond_lock); }
// Pays `cost` World Locks, breaking Diamond Locks into change when needed.
inline bool pay_locks(gameplay::Inventory& bag,unsigned cost) {
    const unsigned wl=bag.quantity(world_lock_item), dl=bag.quantity(diamond_lock);
    if(wl+100*dl<cost) return false;
    const unsigned left=wl+100*dl-cost;
    const unsigned new_dl=std::min(dl,left/100), new_wl=left-100*new_dl;
    if(new_wl>200) return false;
    auto next=bag;
    if(wl) next.remove(world_lock_item,wl);
    if(dl>new_dl) next.remove(diamond_lock,dl-new_dl);
    if(new_wl && !next.add(world_lock_item,new_wl)) return false;
    bag=next;
    return true;
}
// Gives `amount` World Locks as Diamond Locks plus World Locks; returns the amount given.
inline unsigned receive_locks(gameplay::Inventory& bag,unsigned amount) {
    unsigned given=0;
    while(amount-given>=100 && bag.add(diamond_lock,1)) given+=100;
    const auto wl=std::min(amount-given,200u-std::min(200u,bag.quantity(world_lock_item)));
    if(wl && bag.add(world_lock_item,wl)) given+=wl;
    return given;
}
// Cost in World Locks for `count` items, or nullopt when the count is not a whole lot.
inline std::optional<unsigned> vend_cost(int32_t price,unsigned count) {
    if(price>0) return unsigned(price)*count;
    if(price<0) { const auto per=unsigned(-price); if(count%per) return {}; return count/per; }
    return {};
}
inline std::string price_text(int32_t price) {
    return price>0?std::to_string(price)+" World Locks each":std::to_string(-price)+" per World Lock";
}
inline std::string vending_header(unsigned index) {
    return "set_default_color|`o\nadd_label_with_icon|big|`wVending Machine``|left|"+std::to_string(room().game.foreground[index])+"|\nadd_spacer|small|\n"+embed_tile(index);
}
// OnWrenchVendingMachine @0066c440.
inline std::string vending_script(unsigned index,const Session& s) {
    auto& b=box(index);
    const auto item=vend_item(index); const auto price=vend_price(index);
    std::string script=vending_header(index);
    if(owns(index,s)) {
        if(!item) return script+"add_item_picker|stockitem|`wPut an item in``|Choose an item to put in the machine!|\nend_dialog|vending|Close||\n";
        script+="add_textbox|The machine contains "+std::to_string(b.stock)+" `2"+item_name(item)+"``.|left|\n";
        const auto owned=s.inventory.quantity(item);
        if(owned && b.stock<vending_max_stock) script+="add_smalltext|You have "+std::to_string(owned)+" in your backpack.|left|\nadd_button|addstock|Add them to the machine|noflags|0|0|\n";
        script+="add_button|pullstock|Empty the machine|noflags|0|0|\n";
        if(price<0 && b.stock<unsigned(-price)) script+="add_smalltext|`4(You need to add more items or people can't purchase at this price!)``|left|\n";
        if(!price) script+="add_smalltext|`5(Vending Machine will not function when price is set to 0)``|left|\n";
        script+="add_text_input|setprice|Price|"+std::to_string(price<0?-price:price)+"|5|\n";
        script+=std::string("add_checkbox|chk_peritem|World Locks per Item|")+(price>=0?"1":"0")+"\n";
        script+=std::string("add_checkbox|chk_perlock|Items per World Lock|")+(price<0?"1":"0")+"\n";
        if(b.earned) script+="add_smalltext|You have earned "+std::to_string(b.earned)+" World Locks.|left|\nadd_button|withdraw|Withdraw World Locks|noflags|0|0|\n";
        return script+"end_dialog|vending|Close|Update|\n";
    }
    if(!item || !b.stock || !price) return script+"add_textbox|This Vending Machine is not currently for sale.|left|\nend_dialog|vending|Close||\n";
    if(lock_public(index)) return script+"add_textbox|Vending machines can't be used by customers when the lock is set to public!|left|\nend_dialog|vending|Close||\n";
    script+="add_label_with_icon|sml|The machine contains "+std::to_string(b.stock)+" `2"+item_name(item)+"``, on sale for "+price_text(price)+".|left|"+std::to_string(item)+"|\n";
    if(price<0 && b.stock<unsigned(-price))
        return script+"add_textbox|You'll need to wait for the owner to stock up to at least 1 World Lock's worth before you can buy.|left|\nend_dialog|vending|Close||\n";
    script+="add_textbox|You have "+std::to_string(locks_held(s))+" World Locks.|left|\n";
    script+="embed_data|expectprice|"+std::to_string(price)+"\nembed_data|expectitem|"+std::to_string(item)+"\n";
    return script+"add_text_input|buycount|How many would you like to buy?|0|3|\nend_dialog|vending|Close|Buy|\n";
}
// Purchase checks shared by the first reply and VendingMachineVerify @0067ebc0.
inline std::optional<unsigned> purchase_problem(ENetPeer* peer,Session& s,unsigned index,const Fields& f,unsigned& count) {
    auto& b=box(index);
    long long n=0, expect_price=0, expect_item=0;
    if(!integer(value(f,"expectprice"),expect_price) || !integer(value(f,"expectitem"),expect_item)
       || expect_price!=vend_price(index) || expect_item!=vend_item(index) || !vend_item(index)) {
        bubble(peer,s,"The Vending Machine has changed!"); return {};
    }
    if(!integer(value(f,"buycount"),n)) return {};
    if(n<0) { bubble(peer,s,"NEGATIVE, DOES NOT COMPUTE"); return {}; }
    if(!n) return {};
    if(lock_public(index)) { bubble(peer,s,"The lock was set to public, sale aborted!"); return {}; }
    count=unsigned(n);
    if(count>b.stock) { bubble(peer,s,"The Vending Machine has changed!"); return {}; }
    const auto cost=vend_cost(vend_price(index),count);
    if(!cost) { bubble(peer,s,"You have to buy a whole World Lock's worth at a time."); return {}; }
    if(locks_held(s)<*cost) { bubble(peer,s,"You can't afford that many!"); return {}; }
    if(b.earned+*cost>vending_max_earned) { bubble(peer,s,"This machine is too full of World Locks to sell more."); return {}; }
    auto bag=s.inventory;
    if(!pay_locks(bag,*cost) || !bag.add(vend_item(index),count)) { bubble(peer,s,"You don't have room in your backpack for that!"); return {}; }
    return cost;
}
// HandleVendingMachineDialog @006912b0.
inline void vending_reply(ENetPeer* peer,Session& s,unsigned index,const Fields& f) {
    auto& b=box(index);
    // The customer must stand on the machine (also checked when opening).
    const auto item=vend_item(index); const auto price=vend_price(index);
    if(!owns(index,s)) {
        unsigned count=0;
        const auto cost=purchase_problem(peer,s,index,f,count);
        if(!cost) return;
        if(value(f,"verify")!="1") {
            show(peer,vending_header(index)+"add_textbox|`wPurchase Confirmation``|left|\nadd_textbox|You will get:|left|\nadd_label_with_icon|small|(`w"
                +std::to_string(count)+"``) "+item_name(item)+"|left|"+std::to_string(item)+"|\nadd_textbox|You will pay:|left|\nadd_label_with_icon|small|(`w"
                +std::to_string(*cost)+"``) World Locks|left|242|\nembed_data|verify|1\nembed_data|buycount|"+std::to_string(count)
                +"\nembed_data|expectprice|"+std::to_string(price)+"\nembed_data|expectitem|"+std::to_string(item)+"\nend_dialog|vending|Cancel|OK|\n");
            return;
        }
        pay_locks(s.inventory,*cost);
        s.inventory.add(item,count);
        b.stock-=count; b.earned+=*cost;
        send_inventory(peer,s);
        for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED)
            call(other,{V::str("OnTalkBubble"),V::sint(int32_t(s.id)),V::str("`9["+s.name+" bought "+std::to_string(count)+" "+item_name(item)
                +" for "+std::to_string(*cost)+" World Locks.]``"),V::sint(0),V::sint(1)});
        world_sfx("audio/cash_register.wav");
        return;
    }
    const auto button=value(f,"buttonClicked");
    long long picked=0;
    if(integer(value(f,"stockitem"),picked) && picked>0 && picked<=65535) {
        const auto id=unsigned(picked);
        if(item) return;
        if(!s.inventory.quantity(uint16_t(id))) return;
        if(id==world_lock_item || id==diamond_lock || id==world_key) { bubble(peer,s,"No no no."); return; }
        if(untradeable(id) || unlimited(id)) { bubble(peer,s,"Can't put that in a vending machine."); return; }
        if(fish(id)) { bubble(peer,s,"Fish would rot in a vending machine."); return; }
        const auto owned=s.inventory.quantity(uint16_t(id));
        s.inventory.remove(uint16_t(id),owned);
        b.stock=owned;
        write_vending(index,uint16_t(id),0);
        send_inventory(peer,s);
        show(peer,vending_script(index,s));
        return;
    }
    if(button=="addstock") {
        if(!item) return;
        const auto add=std::min(s.inventory.quantity(item),vending_max_stock-std::min(vending_max_stock,b.stock));
        if(!add || !s.inventory.remove(item,add)) return;
        b.stock+=add;
        send_inventory(peer,s);
        show(peer,vending_script(index,s));
        return;
    }
    if(button=="pullstock") {
        if(!item || !b.stock) { bubble(peer,s,"Nothing to remove!"); return; }
        const auto held=s.inventory.quantity(item);
        unsigned take=std::min(b.stock,200u-std::min(200u,held));
        while(take && !s.inventory.add(item,take)) take=0;
        if(!take) { bubble(peer,s,"You can't carry any of those!"); return; }
        b.stock-=take;
        send_inventory(peer,s);
        bubble(peer,s,"You picked up "+std::to_string(take)+" "+item_name(item)+", leaving "+std::to_string(b.stock)+" in the machine.");
        if(!b.stock) write_vending(index,0,0);
        return;
    }
    if(button=="withdraw") {
        if(!b.earned) return;
        const auto given=receive_locks(s.inventory,b.earned);
        if(!given) { bubble(peer,s,"You don't have room in your backpack for that!"); return; }
        b.earned-=given;
        send_inventory(peer,s);
        bubble(peer,s,"You collected "+std::to_string(given)+" World Locks.");
        return;
    }
    if(!button.empty() || !item || !f.count("setprice")) return;
    long long amount=0;
    if(!integer(field(f,"setprice"),amount) || amount<0) return;
    const bool per_item=value(f,"chk_peritem")=="1", per_lock=value(f,"chk_perlock")=="1";
    if(per_item && per_lock) { bubble(peer,s,"You can't have it both ways."); return; }
    if(amount>vending_max_price) { bubble(peer,s,"Well, that's a silly price."); return; }
    if(per_lock && amount>200) { bubble(peer,s,"That price is so low, nobody can carry a World Lock worth of items!"); return; }
    if(per_lock && amount && b.stock<amount) { bubble(peer,s,"You don't have enough in there for anyone to buy at that price!"); return; }
    const auto next=int32_t(per_lock?-amount:amount);
    if(next==price) return;
    write_vending(index,item,next);
    if(!next) world_say(s.name+" disabled the Vending Machine.");
    else world_say(s.name+" changed the price of `2"+item_name(item)+"`` to "+(next>0?"`5"+std::to_string(next)+" World Locks each.``":"`6"+std::to_string(-next)+" per World Lock.``"));
}

inline bool empty(unsigned index) {
    const auto found=boxes.find(travel::world());
    if(found==boxes.end()) return !displayed(index) || kind_of(room().game.foreground[index])!=display;
    const auto entry=found->second.find(index);
    switch(kind_of(room().game.foreground[index])) {
        case display: return !displayed(index);
        case none: return true;
        default: break;
    }
    if(entry==found->second.end() || entry->second.item!=room().game.foreground[index]) return true;
    const auto& b=entry->second;
    return b.letters.empty() && b.gifts.empty() && !b.stock && !b.earned;
}
// Tile interaction hook: wrench, item use and punch on a container tile.
inline bool tile(ENetPeer* peer,Session& s,unsigned tool,unsigned index) {
    const auto fg=room().game.foreground[index];
    const auto kind=kind_of(fg);
    if(kind==none) { placing(index,tool); return false; }
    const unsigned x=index%100, y=index/100;
    if(tool==18) {
        // Private policy: the reference break rules for filled containers were not
        // recovered, so a filled container cannot be broken and lose its contents.
        if(empty(index)) return false;
        bubble(peer,s,"Empty it first.");
        return true;
    }
    if(tool!=32) {
        if(kind!=display) return false;
        display_place(peer,s,index,tool);
        return true;
    }
    if(kind==vending) {
        if(int((s.x+10)/32)!=int(x) || int((s.y+15)/32)!=int(y)) { bubble(peer,s,"Get closer!"); return true; }
        show(peer,vending_script(index,s)); return true;
    }
    if(!lock_reach(s,int(x),int(y))) { bubble(peer,s,"`5[`2I'll need to get closer``]``"); return true; }
    switch(kind) {
        case mailbox: show(peer,mailbox_script(index,s)); break;
        case bulletin: show(peer,bulletin_script(index,s)); break;
        case donation: show(peer,donation_script(index,s)); break;
        case display: show(peer,display_script(index,s)); break;
        default: break;
    }
    return true;
}
inline bool reply(ENetPeer* peer,Session& s,const Fields& f) {
    const auto name=value(f,"dialog_name");
    Kind expected=none;
    if(name=="mailbox_edit") expected=mailbox;
    else if(name=="bulletin_edit" || name=="remove_bulletin") expected=bulletin;
    else if(name=="donation_box_edit" || name=="give_item") expected=donation;
    else if(name=="displayblock") expected=display;
    else if(name=="vending") expected=vending;
    if(expected==none) return false;
    const auto index=tile_from(s,f);
    if(!index || kind_of(room().game.foreground[*index])!=expected) {
        bubble(peer,s,"I was looking at something but now it's gone.  Magic is real!"); return true;
    }
    switch(expected) {
        case mailbox: mailbox_reply(peer,s,*index,f); break;
        case bulletin: bulletin_reply(peer,s,*index,f,name=="remove_bulletin"); break;
        case donation: donation_reply(peer,s,*index,f,name=="give_item"); break;
        case display: display_reply(peer,s,*index); break;
        case vending:
            if(!owns(*index,s) && (int((s.x+10)/32)!=int(*index%100) || int((s.y+15)/32)!=int(*index/100))) { bubble(peer,s,"Get closer!"); break; }
            vending_reply(peer,s,*index,f); break;
        default: break;
    }
    room().dirty=true;
    return true;
}
}
