// SPDX-License-Identifier: MIT
// Single-threaded private listener. Four ordered stacks per side, no escrow. Inventory
// stays authoritative until two distinct players confirm the same snapshot.
// Sequence, limits and messages follow TradeManager in the historical server
// (docs/research/server-parity/dialogs.md section 6); 5.63 additions (trade_lock,
// trade_check_price, ordered echo rows) are kept from the revised client work.
#pragma once
static bool lock_reach(const Session&,int,int);
#include "dialog_util.hpp"
namespace modern_trade {
using V=wire::Variant;
struct Side {
    ENetPeer* partner=nullptr;
    std::vector<std::pair<uint16_t,unsigned>> slots{};
    unsigned pending=0;
    bool accepted=false, confirmed=false, locked=false;
    uint64_t confirmation=0;
    uint64_t accept_at=0, next_op=0; // ForceDelayOfAcceptButton and the 500 ms edit limit
};
static std::map<ENetPeer*,Side> sides;
// TradeManager partner pointer before the trade is mutual (StartTradingWith @006007e0).
static std::map<ENetPeer*,ENetPeer*> targets;
// "Last trade ended" stamp per session id, read by the 5 s drop/display cooldown.
inline std::map<uint32_t,uint64_t> ended;
static void clear_requests(ENetPeer* peer) {
    targets.erase(peer);
    for(auto it=targets.begin();it!=targets.end();) {
        if(it->second==peer) it=targets.erase(it);
        else ++it;
    }
}
static uint64_t sequence=0;
constexpr unsigned max_slots=4;
constexpr uint64_t accept_delay=2000, edit_interval=500;

static std::string clean(std::string value) {
    if(!value.empty() && value.back()=='|') value.pop_back();
    return value;
}
static unsigned number(std::string value) {
    value=clean(value);
    if(value.empty() || value.size()>9) return 0;
    unsigned n=0;
    for(char c:value) {
        if(c<'0' || c>'9') return 0;
        n=n*10+unsigned(c-'0');
    }
    return n;
}
// 5.63 GetRemoteTradeDataAsString emits one row per filled partner box.
static bool matches_offer(const Side& offer,const std::vector<std::string>& rows) {
    if(offer.slots.size()!=rows.size()) return false;
    for(size_t i=0;i<rows.size();++i) {
        const auto [item,count]=offer.slots[i];
        if(rows[i]!=std::to_string(item)+"|"+std::to_string(count)) return false;
    }
    return true;
}
static Session* session_of(ENetPeer* p) {
    auto found=room().players.find(p);
    return found==room().players.end()?nullptr:found->second;
}
// Ends the trade on both sides. `message` goes to both (AbortTradeWithMessage @005feaa0).
static void finish(ENetPeer* peer,const std::string& message, bool leaving=false) {
    clear_requests(peer);
    auto it=sides.find(peer);
    if(it==sides.end()) return;
    auto partner=it->second.partner;
    sides.erase(partner);
    sides.erase(peer);
    for(auto p:{peer,partner}) {
        if(auto* s=session_of(p)) ended[s->id]=dialogs::now_ms();
        if((p==peer && leaving) || !room().players.count(p) || p->state!=ENET_PEER_STATE_CONNECTED) continue;
        call(p,{V::str("OnForceTradeEnd")});
        if(!message.empty()) { call(p,{V::str("OnTextOverlay"),V::str(message)}); say(p,message); }
    }
}
// KillTrades @005fece0: the partner of a mutual trade is told who canceled.
static void kill(ENetPeer* peer,const Session& who) {
    clear_requests(peer);
    auto it=sides.find(peer);
    if(it==sides.end()) return;
    auto partner=it->second.partner;
    sides.erase(partner); sides.erase(peer);
    ended[who.id]=dialogs::now_ms();
    if(auto* other=session_of(partner)) ended[other->id]=dialogs::now_ms();
    if(room().players.count(partner) && partner->state==ENET_PEER_STATE_CONNECTED) {
        call(partner,{V::str("OnForceTradeEnd")});
        call(partner,{V::str("OnTextOverlay"),V::str(who.name+" has canceled the trade")});
    }
}
// SendFullTradeStatus / GetSlotsAndStatusAsTextToSend @005fd140.
static void status(ENetPeer* peer,bool reset) {
    auto partner=sides.at(peer).partner;
    for(auto who:{peer,partner}) {
        auto& side=sides.at(who);
        auto& actor=*room().players.at(who);
        std::string script;
        for(auto [item,count]:side.slots) script+="add_slot|"+std::to_string(item)+"|"+std::to_string(count)+"\n";
        if(reset) side.locked=false;
        script+=side.locked?"locked|1\n":"locked|0\n";
        if(reset) script+="reset_locks|1\n";
        script+=side.accepted?"accepted|1\n":"accepted|0\n";
        for(auto destination:{peer,partner})
            call(destination,{V::str("OnTradeStatus"),V::sint(actor.id),V::str(""),V::str("`o"+actor.name+"`o's offer.``"),V::str(script)});
    }
}
static std::string describe(const Side& side) {
    std::string result;
    for(size_t i=0;i<side.slots.size();++i) {
        const auto [item,count]=side.slots[i];
        if(i) result+=i+1==side.slots.size()?" and ":", ";
        result+=std::to_string(count)+" "+dialogs::item_name(item);
    }
    return result.empty()?"nothing":result;
}
static bool has_key(const Side& side) {
    for(auto [item,count]:side.slots) if(item==dialogs::world_key) return true;
    return false;
}
// World Key rules shared by OnTradeItem and HasStuffRequiredForTrade @005fcd60.
static std::string world_key_problem(const Session& seller,bool final_check) {
    const auto& game=room().game;
    const auto lock=game.world_lock();
    if(!lock || !game.lock_at(*lock)) return final_check?"`4Oop - This world isn't locked!``":"You can only trade World Keys in a world you own!";
    const auto info=*game.lock_at(*lock);
    if(info.owner!=int32_t(seller.user_id())) return final_check?"`4Oop - You don't own this world!``":"You can only trade World Keys in a world you own!";
    for(const auto& [i,tile]:game.fixture_tiles) if(i!=*lock && game.lock_at(i))
        return final_check?"`4Oop - World has extra locks on it.  Remove them first!``":"You can only trade World Keys in a world you own!";
    if(!info.access.empty()) return final_check?"`4Oop - World needs all co-owners removed from World Lock first``":"You must remove all co-owners from the World Lock first!";
    if(info.public_access) return final_check?"`4Oop - Can't trade a world that's set to Public!``":"You must uncheck \"Anyone Can Build\" before you can sell the world.";
    for(size_t i=0;i<game.foreground.size();++i) if(game.foreground[i] && (game.flags_of(game.foreground[i])&gameplay::World::untradeable))
        return final_check?"`4Oop - Can't trade a world with Untradeable blocks!``":"There are Untradeable blocks in the world!";
    return "";
}
// HasStuffRequiredForTrade @005fcd60 and CanHandleAllItemStacks @005fc6d0 for one direction.
static std::string missing_for(const Session& giver,const Side& give,const Session& taker,const Side& take) {
    for(auto [item,count]:give.slots) if(giver.inventory.quantity(item)<count) return "`4Oop - Items missing from trade!``";
    if(has_key(give)) { auto problem=world_key_problem(giver,true); if(!problem.empty()) return problem; }
    unsigned new_types=0, freed=0;
    for(auto [item,count]:take.slots) if(taker.inventory.quantity(item)==count) ++freed;
    for(auto [item,count]:give.slots) {
        const auto held=taker.inventory.quantity(item);
        if(dialogs::fish(item) && held) return "`4Oops - can't trade a fish to someone already holding that fish type!``";
        if(held+count>room().game.max_stack(item) || held+count>200)
            return "`4Oops - "+taker.name+" needs more backpack space. ``";
        if(!held) ++new_types;
    }
    const auto used=unsigned(taker.inventory.items.size()+2+(taker.inventory.dirt?1:0));
    if(used-freed+new_types>100) return taker.name+" needs more backpack room first!";
    return "";
}
static std::string completion_problem(ENetPeer* peer) {
    auto& mine=sides.at(peer); auto& theirs=sides.at(mine.partner);
    auto& a=*room().players.at(peer); auto& b=*room().players.at(mine.partner);
    auto problem=missing_for(a,mine,b,theirs);
    return problem.empty()?missing_for(b,theirs,a,mine):problem;
}
static std::string give_list(const Side& side) {
    if(side.slots.empty()) return "add_textbox|Nothing!``|left|\n";
    std::string rows;
    for(auto [item,count]:side.slots)
        rows+="add_label_with_icon|small|(`w"+std::to_string(count)+"``) "+dialogs::item_name(item)+"|left|"+std::to_string(item)+"|\n";
    return rows;
}
// ShowDoubleAcceptDialog @006018e0.
static std::string confirmation_script(ENetPeer* p) {
    auto& give=sides.at(p);
    auto& get=sides.at(give.partner);
    auto& buyer=*room().players.at(p);
    std::string script="set_default_color|`o\nadd_label_with_icon|big|`wTrade Confirmation``|left|1366|\nadd_spacer|small|\n"
        "add_textbox|`4You'll give:``|left|\nadd_spacer|small|\n"+give_list(give)+"add_spacer|small|\n"
        "add_textbox|`2You'll get:``|left|\nadd_spacer|small|\n"+give_list(get)+"add_spacer|small|\n";
    if(has_key(get)) {
        script+="add_textbox|`4SCAM WARNING: ``You are buying this world, `#"+travel::world()+"``. Don't buy a world just to get its rare items, because scammers can easily place secret doors allowing someone to jump in and `4steal the items back`` after a trade!|left|\n"
            "add_textbox|Also, all ratings will be removed from a world when it is traded. Don't buy a world for its ranking!|left|\n"
            "add_textbox|To be safe, only buy a world for its name and placed blocks, not loose items or high ratings. Consider yourself warned!|left|\n";
        if(const auto lock=room().game.world_lock()) script+="add_textbox|This world is locked by "+dialogs::item_name(room().game.foreground[*lock])+".|left|\n";
    }
    if(has_key(give)) script+="add_textbox|`4WARNING: ``You are about to sell your world `#"+travel::world()
        +"`` - the world lock ownership will be transferred over to `w"+room().players.at(give.partner)->name+"``.|left|\n";
    (void)buyer;
    // Private stale-confirmation guard: the revision must match the offer shown.
    script+="embed_data|trade_revision|"+std::to_string(give.confirmation)+"\n";
    return script+"add_button|accept|Do The Trade!|noflags|0|0|\nadd_button|back|Cancel|noflags|0|0|\nend_dialog|trade_confirm|||\n";
}
static void confirmation(ENetPeer* peer) {
    auto& mine=sides.at(peer);
    auto& theirs=sides.at(mine.partner);
    mine.confirmation=theirs.confirmation=++sequence;
    mine.confirmed=theirs.confirmed=false;
    for(auto p:{peer,mine.partner}) {
        call(p,{V::str("OnForceTradeEnd")});
        call(p,{V::str("OnDialogRequest"),V::str(confirmation_script(p))});
    }
}
static void (*on_world_bought)(Session&)=nullptr; // late_features.hpp
// TransferItems @006039c0, one direction.
static void transfer_side(Session& from,const Side& side,Session& to,std::vector<std::string>& lines) {
    lines.push_back("`1"+from.name+" traded "+describe(side)+" to "+to.name+".``");
    if(has_key(side)) {
        // The buyer becomes the World Lock owner.
        auto& game=room().game;
        if(const auto lock=game.world_lock(); lock && game.lock_at(*lock)) {
            const auto info=*game.lock_at(*lock);
            game.set_lock(*lock,game.foreground[*lock],int32_t(to.user_id()),info.access,info.public_access);
            dialogs::broadcast({game.lock_update(*lock)});
            room().dirty=true;
            if(on_world_bought) on_world_bought(to);
        }
    }
}
static void offer_changed(ENetPeer* peer) {
    auto& mine=sides.at(peer); auto& theirs=sides.at(mine.partner);
    mine.accepted=theirs.accepted=false;
    const auto delay=dialogs::now_ms()+accept_delay;
    mine.accept_at=theirs.accept_at=delay;
    status(peer,true);
    for(auto p:{peer,mine.partner}) {
        call(p,{V::str("OnTextOverlay"),V::str("The deal has changed")});
        dialogs::sfx(p,"audio/tile_removed.wav");
    }
}
static void start(ENetPeer* peer,Session& player,ENetPeer* other,Session& target) {
    clear_requests(peer); clear_requests(other);
    sides.emplace(peer,Side{other}); sides.emplace(other,Side{peer});
    const auto delay=dialogs::now_ms()+accept_delay;
    sides.at(peer).accept_at=sides.at(other).accept_at=delay;
    (void)player; (void)target;
    status(peer,false);
}
static bool handle(ENetPeer* peer,Session& player,const std::map<std::string,std::string>& fields,
                   const std::vector<std::string>& trade_items) {
    if(player.phase!=Phase::world || !room().players.count(peer)) return false;
    auto get=[&](const char* key){return field(fields,key);};
    const auto action=get("action"), dialog=action=="dialog_return"?get("dialog_name"):"";
    // HandlePlayerPopUpItem `trade`: only the clicker gets OnStartTrade.
    if(dialog=="popup" && get("buttonClicked")=="trade") {
        auto id=number(get("netID"));
        for(auto& [other,target]:room().players) {
            if(other==peer || target->id!=id || target->phase!=Phase::world || other->state!=ENET_PEER_STATE_CONNECTED) continue;
            if(auto busy=sides.find(other); busy!=sides.end() && busy->second.partner!=peer) {
                dialogs::bubble(peer,player,"That person is busy."); return true;
            }
            call(peer,{V::str("OnStartTrade"),V::str(target->name),V::sint(target->id)});
            return true;
        }
        dialogs::bubble(peer,player,"Hmm, that person left.");
        return true;
    }
    if(action!="trade_started" && action!="mod_trade" && action!="trade_accept" &&
       action!="trade_lock" && action!="trade_check_price" && action!="trade_cancel" && action!="rem_trade" &&
       dialog!="trade_item" && dialog!="trade_confirm") return false;
    // StartTradingWith @006007e0.
    if(action=="trade_started") {
        const auto id=number(get("netid"));
        ENetPeer* other=nullptr; Session* target=nullptr;
        for(auto& [p,s]:room().players) if(p!=peer && s->id==id && p->state==ENET_PEER_STATE_CONNECTED) { other=p; target=s; }
        if(auto live=sides.find(peer); live!=sides.end()) {
            if(live->second.partner==other) { status(peer,false); return true; }
            kill(peer,player);
        }
        targets.erase(peer);
        if(!target) { call(peer,{V::str("OnTextOverlay"),V::str("That person left!!")}); call(peer,{V::str("OnForceTradeEnd")}); return true; }
        if(auto busy=sides.find(other); busy!=sides.end()) {
            call(peer,{V::str("OnForceTradeEnd")});
            call(peer,{V::str("OnTextOverlay"),V::str(target->name+" is trading with someone else now!")});
            return true;
        }
        if(auto reverse=targets.find(other); reverse!=targets.end() && reverse->second==peer) {
            start(peer,player,other,*target); return true;
        }
        targets[peer]=other;
        say(other,"`#TRADE ALERT:`` `w"+player.name+"`` wants to trade with you!  To start, use the `wWrench`` on that person's wrench icon, or type `w/trade "+player.name+"``");
        dialogs::sfx(other,"audio/cash_register.wav");
        return true;
    }
    // 5.63 TradeMenu CancelTrade button (1407c2510) sends action|trade_cancel.
    if(action=="trade_cancel") {
        if(sides.count(peer)) kill(peer,player);
        else clear_requests(peer);
        return true;
    }
    if(!sides.count(peer)) return true;
    auto& mine=sides.at(peer);
    auto partner=mine.partner;
    if(!room().players.count(partner)||partner->state!=ENET_PEER_STATE_CONNECTED) {
        finish(peer,dialog=="trade_confirm"?"The other person left the trade!":"That person left!!");
        return true;
    }
    auto& theirs=sides.at(partner);
    auto& other=*room().players.at(partner);
    // HandleTradeAccept @00605380.
    if(dialog=="trade_confirm") {
        if(get("buttonClicked")!="accept") {
            finish(peer,"`6[```4Trade canceled by`w "+player.name+"``!```6]``");
            return true;
        }
        if(!mine.confirmation || clean(get("trade_revision"))!=std::to_string(mine.confirmation)) return true;
        if(!theirs.accepted) { finish(peer,"The other person changed their mind!"); return true; }
        if(auto problem=completion_problem(peer); !problem.empty()) { finish(peer,problem); return true; }
        if(!theirs.confirmed) {
            if(has_key(theirs)) {
                call(peer,{V::str("OnTextOverlay"),V::str("`6[``you must wait for the other player to accept first`6]``")});
                call(peer,{V::str("OnDialogRequest"),V::str(confirmation_script(peer))});
                dialogs::bubble(partner,other,"`6[``You must accept first because you're selling a World Key`6]``");
                return true;
            }
            mine.confirmed=true;
            dialogs::bubble(partner,other,"`6[``Trade accepted by other player, waiting for you`6]``");
            dialogs::bubble(peer,player,"`6[``Trade accepted, waiting for other player to accept`6]``");
            return true;
        }
        // DoFinalTransaction @00604fd0.
        auto a=player.inventory, b=other.inventory;
        auto remove=[](auto& bag,const Side& side) {
            for(auto [item,count]:side.slots) if(!bag.remove(item,count)) return false;
            return true;
        };
        auto add=[](auto& bag,const Side& side) {
            for(auto [item,count]:side.slots) if(!bag.add(item,count)) return false;
            return true;
        };
        if(!remove(a,mine) || !remove(b,theirs) || !add(b,mine) || !add(a,theirs)) {
            finish(peer,"`4Trade Aborted for some reason!``");
            return true;
        }
        std::vector<std::string> lines;
        transfer_side(player,mine,other,lines);
        transfer_side(other,theirs,player,lines);
        player.inventory=std::move(a);
        other.inventory=std::move(b);
        refresh_equipment(player);
        refresh_equipment(other);
        finish(peer,"");
        send_bytes(peer,wire::update(9,player.inventory.serialize()));
        send_bytes(partner,wire::update(9,other.inventory.serialize()));
        for(const auto& line:lines) dialogs::world_say(line);
        dialogs::sfx(peer,"audio/keypad_hit.wav"); dialogs::sfx(partner,"audio/keypad_hit.wav");
        dialogs::world_sfx("audio/change_clothes.wav");
        return true;
    }
    if(mine.confirmation) return true;
    if(action=="trade_check_price") {
        say(peer,"Market prices are unavailable on this private server."); return true;
    }
    if(action=="trade_lock") {
        if(get("status")!="0" && get("status")!="1") return true;
        mine.locked=get("status")=="1";
        mine.pending=0;
        status(peer,false); return true;
    }
    if(mine.locked && (action=="mod_trade" || action=="rem_trade" || dialog=="trade_item")) {
        say(peer,"Unlock your offer to edit it."); return true;
    }
    const auto now=dialogs::now_ms();
    auto change=[&](unsigned item,unsigned count,bool added) {
        auto line="`1TRADE CHANGE: `` "+player.name+(added?" added `w":" removed `w")+std::to_string(count)+"`` "+dialogs::item_name(item)+" ";
        say(partner,line);
        mine.next_op=now+edit_interval;
        offer_changed(peer);
    };
    // OnRemItem @006017c0.
    if(action=="rem_trade") {
        const auto id=number(get("itemID"));
        auto slot=mine.slots.begin();
        while(slot!=mine.slots.end() && slot->first!=id) ++slot;
        if(slot==mine.slots.end()) return true;
        if(now<mine.next_op) { call(peer,{V::str("OnTextOverlay"),V::str("Slow down!  Please wait a second between adding and removing items")}); return true; }
        const auto removed=*slot;
        mine.slots.erase(slot);
        change(removed.first,removed.second,false);
        return true;
    }
    // OnSetAccept @006028e0.
    if(action=="trade_accept") {
        if(get("status")!="0" && get("status")!="1") return true;
        const bool accept=get("status")=="1";
        if(accept==mine.accepted || (mine.accepted && theirs.accepted)) return true;
        if(accept && now<mine.accept_at) { status(peer,false); return true; }
        if(accept && !matches_offer(theirs,trade_items)) {
            mine.accepted=theirs.accepted=false;
            status(peer,true);
            return true;
        }
        mine.accepted=accept;
        status(peer,false);
        if(mine.accepted && theirs.accepted) {
            if(auto problem=completion_problem(peer); !problem.empty()) {
                mine.accepted=theirs.accepted=false;
                for(auto p:{peer,partner}) call(p,{V::str("OnTextOverlay"),V::str(problem)});
                status(peer,false);
                return true;
            }
            confirmation(peer);
        }
        return true;
    }
    // GameClient::OnTradeItem @0051bd20 and TradeManager::OnAddItem @006010c0.
    const auto id=number(get("itemID"));
    auto slot=mine.slots.begin();
    while(slot!=mine.slots.end() && slot->first!=id) ++slot;
    bool select=action=="mod_trade";
    if(!select && mine.pending!=id) return true;
    mine.pending=0;
    if(!id || id>65535) return true;
    if(now<mine.next_op) { call(peer,{V::str("OnTextOverlay"),V::str("Slow down!  Please wait a second between adding and removing items")}); return true; }
    // Selecting an offered item again goes through the same path: the amount
    // dialog for stacks, else OnAddItem sets the amount. Only rem_trade removes.
    if(dialogs::unlimited(id) || dialogs::untradeable(id)) {
        call(peer,{V::str("OnTextOverlay"),V::str("You'd be sorry if you lost that!")});
        dialogs::sfx(peer,"audio/cant_place_tile.wav");
        return true;
    }
    const auto available=player.inventory.quantity(uint16_t(id));
    if(!available) return true;
    if(id==dialogs::world_key) {
        auto problem=world_key_problem(player,false);
        if(!problem.empty()) { call(peer,{V::str("OnTextOverlay"),V::str(problem)}); return true; }
    }
    if(slot==mine.slots.end() && mine.slots.size()>=max_slots) {
        call(peer,{V::str("OnTextOverlay"),V::str("Can't add another item!")}); return true;
    }
    if(select && available>1 && !dialogs::fish(id)) {
        mine.pending=id;
        call(peer,{V::str("OnDialogRequest"),V::str(dialogs::trade_amount_script(id,available))});
        return true;
    }
    long long amount=select?(dialogs::fish(id)?available:1):0;
    if(!select && !dialogs::integer(clean(get("count")),amount)) return true;
    if(!amount) return true;
    if(amount<0) { dialogs::bubble(peer,player,"Whatever scammer.  Bet you liked the game more before this cool trade system!"); return true; }
    if(amount>available) { log("TRADE over-offer ignored"); return true; }
    if(dialogs::fish(id)) amount=available;
    if(slot!=mine.slots.end()) slot->second=unsigned(amount);
    else mine.slots.emplace_back(uint16_t(id),unsigned(amount));
    change(id,unsigned(amount),true);
    return true;
}
}
