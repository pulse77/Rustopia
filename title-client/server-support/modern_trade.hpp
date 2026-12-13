// SPDX-License-Identifier: MIT
// Single-threaded private listener. One stack per side, no escrow. Inventory
// stays authoritative until two distinct players confirm the same snapshot.
#pragma once
namespace modern_trade {
using V=wire::Variant;
struct Side {
    ENetPeer* partner=nullptr;
    uint16_t item=0;
    unsigned count=0;
    bool accepted=false, confirmed=false;
    uint64_t confirmation=0;
};
static std::map<ENetPeer*,Side> sides;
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
static void finish(ENetPeer* peer,const std::string& message, bool leaving=false) {
    auto it=sides.find(peer);
    if(it==sides.end()) return;
    auto partner=it->second.partner;
    sides.erase(partner);
    sides.erase(peer);
    for(auto p:{peer,partner}) {
        if((p==peer && leaving) || !world_players.count(p) || p->state!=ENET_PEER_STATE_CONNECTED) continue;
        call(p,{V::str("OnForceTradeEnd")});
        call(p,{V::str("OnTextOverlay"),V::str(message)});
        say(p,message);
    }
}
static void status(ENetPeer* peer,bool reset) {
    auto partner=sides.at(peer).partner;
    for(auto who:{peer,partner}) {
        auto& side=sides.at(who);
        auto& actor=*world_players.at(who);
        std::string script;
        if(side.count) script="add_slot|"+std::to_string(side.item)+"|"+std::to_string(side.count)+"\n";
        script+="locked|0\n";
        if(reset) script+="reset_locks|1\n";
        script+=side.accepted?"accepted|1\n":"accepted|0\n";
        for(auto destination:{peer,partner})
            call(destination,{V::str("OnTradeStatus"),V::sint(actor.id),V::str(""),V::str(actor.name+"'s offer."),V::str(script)});
    }
}
static std::string describe(const Side& side) {
    return side.count?std::to_string(side.count)+" x item #"+std::to_string(side.item):"nothing";
}
static void confirmation(ENetPeer* peer) {
    auto& mine=sides.at(peer);
    auto& theirs=sides.at(mine.partner);
    mine.confirmation=theirs.confirmation=++sequence;
    for(auto p:{peer,mine.partner}) {
        auto& give=sides.at(p);
        auto& get=sides.at(give.partner);
        std::string script="add_label|big|Confirm trade with "+safe_name(world_players.at(give.partner)->name)+"|left|\n";
        script+="add_textbox|You give "+describe(give)+". You receive "+describe(get)+".|left|\n";
        if(!get.count) script+="add_textbox|Warning! You will receive nothing.|left|\n";
        // Fixture-specific revision prevents a stale accept from authorizing a different exchange.
        script+="embed_data|trade_revision|"+std::to_string(give.confirmation)+"\n";
        script+="add_button|accept|Do The Trade!|noflags|0|0|\nadd_button|back|Cancel|noflags|0|0|\nend_dialog|trade_confirm|||\n";
        call(p,{V::str("OnForceTradeEnd")});
        call(p,{V::str("OnDialogRequest"),V::str(script)});
    }
}
static bool handle(ENetPeer* peer,Session& player,const std::map<std::string,std::string>& fields) {
    if(player.phase!=Phase::world || !world_players.count(peer)) return false;
    auto get=[&](const char* key){return field(fields,key);};
    const auto action=get("action"), dialog=action=="dialog_return"?get("dialog_name"):"";
    if(dialog=="popup" && get("buttonClicked")=="trade") {
        auto id=number(get("netID"));
        for(auto& [other,target]:world_players) {
            if(other==peer || target->id!=id || target->phase!=Phase::world || other->state!=ENET_PEER_STATE_CONNECTED) continue;
            if(sides.count(peer)||sides.count(other)) break;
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
       dialog!="trade_item" && dialog!="trade_confirm") return false;
    if(!sides.count(peer)) return true;
    auto& mine=sides.at(peer);
    auto partner=mine.partner;
    if(!world_players.count(partner)||partner->state!=ENET_PEER_STATE_CONNECTED) {
        finish(peer,"Trade canceled. Player left.");
        return true;
    }
    auto& theirs=sides.at(partner);
    auto& other=*world_players.at(partner);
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
        if((mine.count && !a.remove(mine.item,mine.count)) ||
           (theirs.count && !b.remove(theirs.item,theirs.count)) ||
           (mine.count && !b.add(mine.item,mine.count)) ||
           (theirs.count && !a.add(theirs.item,theirs.count))) {
            finish(peer,"Trade canceled. Check stacks and inventory space.");
            return true;
        }
        player.inventory=std::move(a);
        other.inventory=std::move(b);
        finish(peer,"Trade complete.");
        send_bytes(peer,wire::update(9,player.inventory.serialize()));
        send_bytes(partner,wire::update(9,other.inventory.serialize()));
        return true;
    }
    if(mine.confirmation) return true;
    if(action=="trade_started") {
        if(number(get("netid"))==other.id) status(peer,false);
        return true;
    }
    if(action=="trade_accept") {
        mine.accepted=get("status")=="1";
        status(peer,false);
        if(mine.accepted && theirs.accepted) confirmation(peer);
        return true;
    }
    const auto id=number(get("itemID"));
    if(!id || id>65535 || id==18 || id==32 || !player.inventory.quantity(uint16_t(id))) {
        say(peer,"Cannot offer that item.");
        return true;
    }
    const auto available=player.inventory.quantity(uint16_t(id));
    if(action=="mod_trade") {
        auto script="add_label|big|Offer item #"+std::to_string(id)+"|left|\nadd_text_input|count|Amount|"+std::to_string(available)+"|5|\nembed_data|itemID|"+std::to_string(id)+"\nend_dialog|trade_item|Cancel|OK|\n";
        call(peer,{V::str("OnDialogRequest"),V::str(script)});
        return true;
    }
    auto amount=number(get("count"));
    if(!amount || amount>available) {
        say(peer,"Invalid trade amount.");
        return true;
    }
    mine.item=uint16_t(id);
    mine.count=amount;
    mine.accepted=theirs.accepted=false;
    status(peer,true);
    for(auto p:{peer,partner}) call(p,{V::str("OnTextOverlay"),V::str("The deal has changed")});
    return true;
}
}
