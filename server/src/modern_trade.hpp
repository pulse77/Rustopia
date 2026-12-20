// SPDX-License-Identifier: MIT
// Single-threaded private listener. Four ordered stacks per side, no escrow. Inventory
// stays authoritative until two distinct players confirm the same snapshot.
#pragma once
namespace modern_trade {
using V=wire::Variant;
struct Side {
    ENetPeer* partner=nullptr;
    std::vector<std::pair<uint16_t,unsigned>> slots{};
    unsigned pending=0;
    bool accepted=false, confirmed=false, locked=false;
    uint64_t confirmation=0;
};
static std::map<ENetPeer*,Side> sides;
struct Request { ENetPeer* target; enet_uint32 sent; };
static std::map<ENetPeer*,Request> requests;
static void clear_requests(ENetPeer* peer) {
    for(auto it=requests.begin();it!=requests.end();) {
        if(it->first==peer || it->second.target==peer) it=requests.erase(it);
        else ++it;
    }
}
static uint64_t sequence=0;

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
static void finish(ENetPeer* peer,const std::string& message, bool leaving=false) {
    clear_requests(peer);
    auto it=sides.find(peer);
    if(it==sides.end()) return;
    auto partner=it->second.partner;
    sides.erase(partner);
    sides.erase(peer);
    for(auto p:{peer,partner}) {
        if((p==peer && leaving) || !room().players.count(p) || p->state!=ENET_PEER_STATE_CONNECTED) continue;
        call(p,{V::str("OnForceTradeEnd")});
        call(p,{V::str("OnTextOverlay"),V::str(message)});
        say(p,message);
    }
}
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
            call(destination,{V::str("OnTradeStatus"),V::sint(actor.id),V::str(""),V::str(actor.name+"'s offer."),V::str(script)});
    }
}
static std::string describe(const Side& side) {
    std::string result;
    for(auto [item,count]:side.slots) {
        if(!result.empty()) result+=", ";
        result+=std::to_string(count)+" x item #"+std::to_string(item);
    }
    return result.empty()?"nothing":result;
}
static void confirmation(ENetPeer* peer) {
    auto& mine=sides.at(peer);
    auto& theirs=sides.at(mine.partner);
    mine.confirmation=theirs.confirmation=++sequence;
    for(auto p:{peer,mine.partner}) {
        auto& give=sides.at(p);
        auto& get=sides.at(give.partner);
        std::string script="add_label|big|Confirm trade with "+safe_name(room().players.at(give.partner)->name)+"|left|\n";
        script+="add_textbox|You give "+describe(give)+". You receive "+describe(get)+".|left|\n";
        if(get.slots.empty()) script+="add_textbox|Warning! You will receive nothing.|left|\n";
        // Fixture-specific revision prevents a stale accept from authorizing a different exchange.
        script+="embed_data|trade_revision|"+std::to_string(give.confirmation)+"\n";
        script+="add_button|accept|Do The Trade!|noflags|0|0|\nadd_button|back|Cancel|noflags|0|0|\nend_dialog|trade_confirm|||\n";
        call(p,{V::str("OnForceTradeEnd")});
        call(p,{V::str("OnDialogRequest"),V::str(script)});
    }
}
static bool handle(ENetPeer* peer,Session& player,const std::map<std::string,std::string>& fields,
                   const std::vector<std::string>& trade_items) {
    if(player.phase!=Phase::world || !room().players.count(peer)) return false;
    auto get=[&](const char* key){return field(fields,key);};
    const auto action=get("action"), dialog=action=="dialog_return"?get("dialog_name"):"";
    if(dialog=="popup" && get("buttonClicked")=="trade") {
        auto id=number(get("netID"));
        for(auto& [other,target]:room().players) {
            if(other==peer || target->id!=id || target->phase!=Phase::world || other->state!=ENET_PEER_STATE_CONNECTED) continue;
            if(sides.count(peer)||sides.count(other)) break;
            auto reverse=requests.find(other);
            auto now=enet_time_get();
            if(reverse==requests.end() || reverse->second.target!=peer || now-reverse->second.sent>=30000) {
                requests[peer]={other,now};
                auto msg=safe_name(player.name)+" wants to trade. Select Trade on them within 30 seconds.";
                say(other,msg);
                call(other,{V::str("OnTextOverlay"),V::str(msg)});
                say(peer,"Trade request sent.");
                return true;
            }
            clear_requests(peer);
            clear_requests(other);
            sides.emplace(peer,Side{other});
            sides.emplace(other,Side{peer});
            call(peer,{V::str("OnStartTrade"),V::str(target->name),V::sint(target->id)});
            call(other,{V::str("OnStartTrade"),V::str(player.name),V::sint(player.id)});
            return true;
        }
        say(peer,"Trader unavailable.");
        return true;
    }
    if(action!="trade_started" && action!="mod_trade" && action!="trade_accept" &&
       action!="trade_lock" && action!="trade_check_price" && action!="trade_cancel" && action!="rem_trade" &&
       dialog!="trade_item" && dialog!="trade_confirm") return false;
    if(!sides.count(peer)) return true;
    auto& mine=sides.at(peer);
    auto partner=mine.partner;
    if(!room().players.count(partner)||partner->state!=ENET_PEER_STATE_CONNECTED) {
        finish(peer,"Trade canceled. Player left.");
        return true;
    }
    auto& theirs=sides.at(partner);
    auto& other=*room().players.at(partner);
    if(dialog=="trade_confirm") {
        if(get("buttonClicked")!="accept") {
            finish(peer,"Trade canceled.");
            return true;
        }
        if(!mine.confirmation || clean(get("trade_revision"))!=std::to_string(mine.confirmation)) return true;
        mine.confirmed=true;
        if(!theirs.confirmed) {
            say(peer,"Trade accepted, waiting for the other player.");
            return true;
        }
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
            finish(peer,"Trade canceled. Check stacks and inventory space.");
            return true;
        }
        player.inventory=std::move(a);
        other.inventory=std::move(b);
        refresh_equipment(player);
        refresh_equipment(other);
        finish(peer,"Trade complete.");
        send_bytes(peer,wire::update(9,player.inventory.serialize()));
        send_bytes(partner,wire::update(9,other.inventory.serialize()));
        return true;
    }
    // 5.63 TradeMenu CancelTrade button (1407c2510) sends action|trade_cancel.
    if(action=="trade_cancel") {
        finish(peer,"Trade canceled.");
        return true;
    }
    if(mine.confirmation) return true;
    // 5.63 OnOwnTradeBoxClicked (1407c1fa0) on a filled box sends action|rem_trade.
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
    if(action=="rem_trade") {
        const auto id=number(get("itemID"));
        auto slot=mine.slots.begin();
        while(slot!=mine.slots.end() && slot->first!=id) ++slot;
        if(slot==mine.slots.end()) return true;
        mine.slots.erase(slot);
        mine.accepted=theirs.accepted=false;
        status(peer,true);
        for(auto p:{peer,partner}) call(p,{V::str("OnTextOverlay"),V::str("The deal has changed")});
        return true;
    }
    if(action=="trade_started") {
        if(number(get("netid"))==other.id) status(peer,false);
        return true;
    }
    if(action=="trade_accept") {
        if(get("status")!="0" && get("status")!="1") return true;
        if(get("status")=="1" && !matches_offer(theirs,trade_items)) {
            mine.accepted=theirs.accepted=false;
            status(peer,true);
            say(peer,"The offer changed. Review it before accepting.");
            return true;
        }
        mine.accepted=get("status")=="1";
        status(peer,false);
        if(mine.accepted && theirs.accepted) confirmation(peer);
        return true;
    }
    const auto id=number(get("itemID"));
    auto slot=mine.slots.begin();
    while(slot!=mine.slots.end() && slot->first!=id) ++slot;
    bool select=action=="mod_trade";
    if(!select && mine.pending!=id) return true;
    mine.pending=0;
    if(select && slot!=mine.slots.end()) {
        mine.slots.erase(slot);
    } else {
        if(!id || id>65535 || id==18 || id==32 || slot!=mine.slots.end() || mine.slots.size()>=4) {
            say(peer,"Cannot offer that item. Check your four slots.");
            return true;
        }
        const auto available=player.inventory.quantity(uint16_t(id));
        if(select && available>1) {
            mine.pending=id;
            auto script="add_label|big|Offer item #"+std::to_string(id)+"|left|\nadd_text_input|count|Amount|"+std::to_string(available)+"|5|\nembed_data|itemID|"+std::to_string(id)+"\nend_dialog|trade_item|Cancel|OK|\n";
            call(peer,{V::str("OnDialogRequest"),V::str(script)});
            return true;
        }
        auto amount=select?1u:number(get("count"));
        if(!amount || amount>available) {
            say(peer,"Invalid trade amount.");
            return true;
        }
        mine.slots.emplace_back(uint16_t(id),amount);
    }
    mine.accepted=theirs.accepted=false;
    status(peer,true);
    for(auto p:{peer,partner}) call(p,{V::str("OnTextOverlay"),V::str("The deal has changed")});
    return true;
}
}
