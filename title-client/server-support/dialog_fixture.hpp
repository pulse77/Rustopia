#pragma once

// Test-authored dialog contents, not recovered official server wording.
static bool dialog_fixture(ENetPeer* peer, Session& s, const wire::Items& items,
                           const std::map<std::string,std::string>& fields) {
    if(s.phase!=Phase::world) return false;
    auto values=fields;
    auto nested=field(fields,"");
    auto split=nested.find('|');
    if(split!=std::string::npos) values[nested.substr(0,split)]=nested.substr(split+1);
    const auto action=field(values,"action");
    if(action!="drop" && action!="trash" && action!="info" && action!="dialog_return") return false;
    if(action=="dialog_return") {
        log("DIALOG_FIXTURE return name="+printable(field(values,"dialog_name"))+" (read-only; no inventory mutation)");
        return true;
    }
    const auto id_text=field(values,"itemID");
    if(id_text.empty() || id_text.size()>5 || !std::all_of(id_text.begin(),id_text.end(),[](unsigned char c){return c>='0'&&c<='9';})) {
        log("DIALOG_FIXTURE reject invalid itemID"); return true;
    }
    const auto id=std::stoul(id_text);
    if(id>=items.count || !s.inventory.quantity(uint16_t(id))) {
        log("DIALOG_FIXTURE reject unavailable item"); return true;
    }
    const auto count=std::to_string(s.inventory.quantity(uint16_t(id)));
    std::string payload="set_default_color|`o\nadd_label_with_icon|big|Dialog Probe: "+action+"|left|"+id_text+"\n"
        +"add_textbox|Test fixture only. Item "+id_text+", inventory count "+count+". No items will be changed.|left|\n"
        +"embed_data|itemID|"+id_text+"\n";
    if(action!="info") payload+="add_text_input|count|How many?|1|3|\n";
    payload+="add_quick_exit|\nend_dialog|probe_"+action+"|"+(action=="info"?"":"Cancel")+"|"+(action=="info"?"OK":"Submit")+"|\n";
    call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str(payload)});
    log("DIALOG_FIXTURE opened probe_"+action+" item="+id_text);
    return true;
}
