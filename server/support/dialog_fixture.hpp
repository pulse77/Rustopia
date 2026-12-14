#pragma once

// Test-authored server policy and wording. Never installed into supplied server.
// Windows protocol readers are exercised here; these confirmation rules are not
// evidence of official/native inventory action policy.
static bool fixture_number(std::string text,unsigned& out,bool embedded=false) {
    if(embedded && !text.empty() && text.back()=='|') text.pop_back();
    if(text.empty() || text.size()>5) return false;
    out=0;
    for(const auto c:text) {if(c<'0'||c>'9') return false; out=out*10+unsigned(c-'0');}
    return true;
}
static void fixture_form(ENetPeer* peer,Session& s,const std::string& action,bool confirm=false) {
    const auto id=std::to_string(s.fixture_item);
    std::string payload="set_default_color|`o\nadd_label_with_icon|big|Inventory Fixture: "+action+"|left|"+id+"\n"
        +"add_textbox|Test-authored policy. Item "+id+", inventory count "+std::to_string(s.fixture_quantity)
        +". "+(confirm?"Confirm permanent removal of "+std::to_string(s.fixture_amount)+" items.":"Drop creates a world object; Trash requires confirmation; Info is read-only.")+"|left|\n"
        +"embed_data|itemID|"+id+"\nembed_data|fixtureToken|"+std::to_string(s.fixture_token)+"\n";
    if(action=="info") payload+="add_spacer|small|\nadd_button|ack_info|Acknowledge|noflags|\n";
    if(action!="info" && !confirm) payload+="add_text_input|count|How many?|1|3|\n";
    payload+="add_quick_exit|\nend_dialog|probe_"+action+(confirm?"_confirm":"")+"|"+(action=="info"?"":"Cancel")+"|"+(confirm?"Confirm":action=="info"?"OK":"Submit")+"|\n";
    call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str(payload)});
}
static bool dialog_fixture(ENetPeer* peer,Session& s,const wire::Items& items,
                           const std::map<std::string,std::string>& fields) {
    auto values=fields;
    auto nested=field(fields,"");
    auto split=nested.find('|');
    if(split!=std::string::npos) values[nested.substr(0,split)]=nested.substr(split+1);
    const auto action=field(values,"action");
    const auto name=field(values,"dialog_name");
    if(action=="dialog_return" && name.rfind("probe_",0)!=0) return false;
    if(action!="drop" && action!="trash" && action!="info" && action!="dialog_return") return false;
    if(s.phase!=Phase::world) {s.fixture_action.clear(); return true;}
    auto reject=[&](const std::string& reason) {
        s.fixture_action.clear(); say(peer,"Inventory fixture rejected: "+reason);
        log("DIALOG_FIXTURE REJECT "+reason); return true;
    };
    if(s.respawn_at) return reject("player unavailable");
    unsigned id=0;
    if(!fixture_number(field(values,"itemID"),id,action=="dialog_return") || !id || id>=items.count || id>65535)
        return reject("invalid itemID");
    if(action!="dialog_return") {
        s.fixture_action.clear();
        if(!s.inventory.quantity(uint16_t(id)) || (action!="info" && (id==18 || id==32))) return reject("unavailable/permanent item");
        s.fixture_item=uint16_t(id); s.fixture_quantity=s.inventory.quantity(uint16_t(id));
        s.fixture_amount=0; s.fixture_action=action;
        s.fixture_token=s.fixture_token%99998+1; // Per-session bounded replay/replacement guard.
        s.fixture_until=gameplay::World::clock_ms()+600000;
        fixture_form(peer,s,action);
        return true;
    }
    unsigned token=0;
    if(s.fixture_action.empty() || id!=s.fixture_item
        || !fixture_number(field(values,"fixtureToken"),token,true) || token!=s.fixture_token
        || name!="probe_"+s.fixture_action || gameplay::World::clock_ms()>s.fixture_until)
        return reject("stale or mismatched dialog");
    if(s.inventory.quantity(uint16_t(id))!=s.fixture_quantity) return reject("inventory changed while dialog open");
    if(s.fixture_action=="info") {s.fixture_action.clear(); say(peer,"Inventory fixture Info acknowledged."); return true;}
    unsigned amount=s.fixture_amount;
    if(s.fixture_action!="trash_confirm"
        && (!fixture_number(field(values,"count"),amount) || !amount || amount>200 || amount>s.fixture_quantity))
        return reject("invalid quantity");
    if(s.fixture_action=="trash") {
        s.fixture_action="trash_confirm"; s.fixture_amount=amount;
        fixture_form(peer,s,"trash",true); return true;
    }
    const bool dropping=s.fixture_action=="drop";
    const auto command=dropping?"/drop":"/trash";
    // User-observed native throw: one tile in facing direction. Windows movement
    // flags at full-packet16 contain facing bit0x10 (player-movement-research.md).
    const bool left=s.movement.size()>=20 && (wire::at32(s.movement.data()+16)&0x10)!=0;
    const float target_x=s.x+8+(dropping?(left?-32.0f:32.0f):0.0f);
    s.fixture_action.clear();
    auto result=test_game.command(std::string(command)+" "+std::to_string(id)+" "+std::to_string(amount),
        s.inventory,items.count,target_x,s.y+8,items.names,int32_t(s.user_id()));
    for(const auto& packet:result.packets) for(const auto& player:world_players)
        if(player.first->state==ENET_PEER_STATE_CONNECTED) send_bytes(player.first,packet);
    if(result.inventory_changed) send_bytes(peer,wire::update(9,s.inventory.serialize()));
    say(peer,"Inventory fixture: "+result.event); log("DIALOG_FIXTURE "+result.event);
    return true;
}
