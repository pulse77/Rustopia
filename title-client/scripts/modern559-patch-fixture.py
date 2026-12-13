"""MIT licensed. Apply bounded modern559 wire changes to a NEW copied listener only."""
from pathlib import Path
import sys
root=Path(sys.argv[1]).resolve()
if root.name != 'fixture-source' or ('modern559' not in str(root) and sys.argv[2:] != ['--legacy']): raise SystemExit('Expected isolated modern559 fixture-source')
def edit(name, old, new):
 p=root/name;s=p.read_text();n=s.count(old)
 if n!=1:raise SystemExit(f'{name}: expected one insertion, found {n}: {old[:70]}')
 p.write_text(s.replace(old,new))
edit('session.hpp','if(player.first->state==ENET_PEER_STATE_CONNECTED) say(player.first,s.name+": "+text);','''if(player.first->state==ENET_PEER_STATE_CONNECTED) {
                    say(player.first,s.name+": "+text);
                    call(player.first,{wire::Variant::str("OnTalkBubble"),wire::Variant::sint(s.id),
                        wire::Variant::str(text),wire::Variant::sint(0),wire::Variant::sint(0)});
                }''')
if sys.argv[2:] == ['--legacy']:
    raise SystemExit(0)
edit('protocol.hpp','float x=0,y=0;','float x=0,y=0,z=0;\n    static Variant vec3(float x,float y,float z) {return {4,{},0,x,y,z};}')
edit('protocol.hpp','else if(v[i].tag==3) {w.f32(v[i].x);w.f32(v[i].y);}','else if(v[i].tag==3) {w.f32(v[i].x);w.f32(v[i].y); }\n        else if(v[i].tag==4) {w.f32(v[i].x);w.f32(v[i].y);w.f32(v[i].z);}')
edit('gameplay.hpp','w.u8(uint8_t(items.size()+2+(dirt?1:0)))','w.u16(uint16_t(items.size()+2+(dirt?1:0)))')
edit('protocol.hpp','w.u32(16); w.u8(2);','w.u32(16); w.u16(2);')
# Drop an entire incompatible recipe, never substitute an ID based on its name.
edit('gameplay.hpp','for(const auto& recipe:wiki_splicing::recipes) {',
     'for(const auto& recipe:wiki_splicing::recipes) {\n            bool compatible=true;')
edit('gameplay.hpp','throw std::runtime_error("Wiki splice catalog mismatch for "+std::string(expected.second));',
     '{ compatible=false; break; }')
edit('gameplay.hpp','const auto key=std::minmax(recipe.first,recipe.second);',
     'if(!compatible) continue;\n            const auto key=std::minmax(recipe.first,recipe.second);')
edit('gameplay.hpp','case 242: case 1796:','case 9640: case 242: case 1796:')
edit('gameplay.hpp','foreground[index]=id;\n        fixture_tiles[index]', 'extra.u32(1); extra.u32(0); // modern559 opaque captured lock tail\n        foreground[index]=id;\n        fixture_tiles[index]')
edit('gameplay.hpp','w.u16(3); w.u32(0); w.str16("TEST");','w.u16(27); w.u32(64); w.str16("TEST");')
edit('gameplay.hpp','w.u32(100); w.u32(60); w.u32(6000);','w.u32(100); w.u32(60); w.u32(6000); w.u32(0); w.u8(0); // opaque modern559 prefix')
a='''        w.u32(uint32_t(drops.size())); w.u32(last_uid);
        for(const auto& entry:drops) {
            const auto& d=entry.second; w.u16(d.item); w.f32(d.x); w.f32(d.y); w.u8(d.amount); w.u8(0); w.u32(d.uid);
        }
        for(int i=0;i<4;++i) w.u16(0);
        w.u32(0); return w.data;'''
# RX69 has a 12-byte prefix and 16-byte trailer around the existing object ledger.
edit('gameplay.hpp',a,'        for(int i=0;i<3;++i) w.u32(0);\n' + a[:a.index('        for(int i=0;i<4;')] +
     '        for(int i=0;i<4;++i) w.u32(0);\n        return w.data;')
edit('items/modern.hpp', 'if(v<11 || v>26) throw std::runtime_error("modern reader supports versions 11..26 only");',
     'if(v<11 || v>27) throw std::runtime_error("modern reader supports versions 11..27 only");')
edit('items/modern.hpp', 'if(v>=26) r.skip(1);', 'if(v>=26) r.skip(1);\n        if(v>=27) r.str16();')
edit('items.hpp', 'source_version<=26', 'source_version<=27')
edit('items.hpp', 'modern offline v11..26', 'modern offline v11..27')
edit('items.hpp','''            return;
        } else throw''','''            // Synthetic listener speaks raw modern catalog; gameplay metadata above remains decoded.
            bytes=std::move(source); version=source_version; checksum=hash(bytes); converted=false;
            return;
        } else throw''')
edit('main.cpp','if (!login_callback_explicit && game_version == "2.994")','if (!login_callback_explicit && (game_version == "2.994" || game_version == "5.59"))')
edit('session.hpp','''    s.respawn_at=0;
    s.movement.clear();''','''    s.respawn_at=0;
    test_game.foreground[2453]=696;
    test_game.fixture_tiles[2453]={0x60,0,{}};
    s.inventory.add(2,20); s.inventory.add(5,4); s.inventory.add(15,4); s.inventory.add(370,1); s.inventory.add(3,4); s.inventory.add(11,4);
    test_game.set_lock(2449,9640,int32_t(s.user_id()));
    wire::Writer sign(64); sign.u8(2); sign.str16("modern559 fixture sign"); sign.u32(UINT32_MAX);
    test_game.foreground[2452]=20; test_game.fixture_tiles[2452]={0x11,0,sign.data};
    s.movement.clear();''')
edit('session.hpp','count-width=u8 experimental=2.37','count-width=u16 synthetic=modern559')
edit('session.hpp','''    if(action=="join_request") {''','''    if(action=="validate_world") {
        auto name=field(f,"name"); for(char& c:name)c=char(std::toupper(static_cast<unsigned char>(c)));
        send_text(peer,3,"action|world_validated\\navailable|"+std::string(name=="TEST"?"0":"-1")+"\\nworld_name|"+name+"\\n"); return;
    }
    if(action=="join_request") {''')
edit('session.hpp','struct Session {','struct Session {\n    unsigned mock_gems=25;')
edit('session.hpp','    auto inv=wire::update(9,s.inventory.serialize());','''    // Synthetic subtype-34 snapshot followed by a new endpoint pair for track 0.
    wire::Writer track(64); track.u8(1); track.u8(1); track.u8(0);
    for(float v:{1500.f,650.f,1550.f,660.f,0.f,0.f,30.f}) track.f32(v);
    send_bytes(peer,wire::update(34,track.data,0,0));
    auto segment=wire::update(34,{},0,0); segment[5]=1; segment[7]=3;
    wire::Writer points(32);
    for(float v:{1550.f,660.f,1500.f,650.f,30.f}) points.f32(v);
    std::copy(points.data.begin(),points.data.end(),segment.begin()+28);
    send_bytes(peer,segment);
    call(peer,{wire::Variant::str("OnSetBux"),wire::Variant::uint(s.mock_gems)});
    auto inv=wire::update(9,s.inventory.serialize());''')
# All additional dialogs are fixture policy and carry no claim of native-server implementation.
edit('session.hpp','''    if(lock_dialog(peer,s,f)) return;''','''    if(s.phase==Phase::world && field(f,"action")=="dialog_return" && field(f,"dialog_name")=="lock_edit") {
        auto mapped=f; mapped["dialog_name"]="world_lock_edit"; mapped["public"]=field(f,"checkbox_public");
        if(lock_dialog(peer,s,mapped)) return;
    }
    if(s.phase==Phase::world && field(f,"action")=="dialog_return" && field(f,"dialog_name")=="sign_edit") {
        auto text=field(f,"sign_text"); if(text.size()>128) return;
        wire::Writer sign(256); sign.u8(2); sign.str16(text); sign.u32(UINT32_MAX);
        test_game.fixture_tiles[2452]={0x11,0,sign.data}; send_bytes(peer,test_game.lock_update(2452));
        log("MODERN559_SYNTHETIC SIGN_SAVED"); return;
    }
    if(s.phase==Phase::world && (field(f,"action")=="trash" || field(f,"action")=="drop")) {
        auto id=field(f,"itemID"); if(id.empty() && field(f,"").rfind("itemID|",0)==0) id=field(f,"").substr(7);
        const auto action=field(f,"action");
        call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str("add_label|big|Synthetic "+action+"|left|\\nadd_text_input|count|Count|1|5|\\nembed_data|itemID|"+id+"\\nend_dialog|"+action+"_item|Cancel|OK|\\n")}); return;
    }
    if(s.phase==Phase::world && field(f,"action")=="dialog_return" && (field(f,"dialog_name")=="drop_item" || field(f,"dialog_name")=="trash_item")) {
        auto id=field(f,"itemID"); if(!id.empty() && id.back()=='|') id.pop_back();
        auto cmd=field(f,"dialog_name")=="drop_item"?"/drop ":"/trash ";
        auto result=test_game.command(cmd+id+" "+field(f,"count"),s.inventory,items.count,s.x+8,s.y+8,items.names,int32_t(s.user_id()));
        for(const auto& packet:result.packets) send_bytes(peer,packet);
        if(result.inventory_changed) send_bytes(peer,wire::update(9,s.inventory.serialize()));
        say(peer,result.event); return;
    }
    if(s.phase==Phase::world && field(f,"action")=="wrench") {
        call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str("add_label|big|Synthetic self wrench|left|\\nadd_button|seed_diary_customization|Seed Diary|noflags|0|0|\\nend_dialog|popup||Continue|\\n")}); return;
    }
    { const auto action=field(f,"action");
    if(s.phase==Phase::world && (action=="store" || action=="storenavigate" || action=="buy")) {
        using V=wire::Variant;
        auto page=action=="store"?std::string("main"):field(f,"item");
        std::string receipt;
        if(action=="buy" && page=="door_pack") {
            auto next=s.inventory;
            if(s.mock_gems<15) receipt="Not enough gems.";
            else if(!next.add(12,1) || !next.add(20,1)) receipt="Inventory full.";
            else {
                s.inventory=next;
                s.mock_gems-=15;
                call(peer,{V::str("OnSetBux"),V::uint(s.mock_gems)});
                send_bytes(peer,wire::update(9,s.inventory.serialize()));
                receipt="Bought Door and Sign for 15 Gems. Balance: "+std::to_string(s.mock_gems);
            }
            page="itempack";
        }
        const std::vector<std::string> tabs={"main","locks","itempack","bigitems","weather","token","vouchers"};
        std::string script="set_description_text|Fixture shop: "+page+"|\\nenable_tabs|1|\\n";
        bool known=false;
        for(const auto& tab:tabs) {
            if(page==tab) known=true;
            script+="add_tab_button|"+tab+"_menu|"+tab+"||\\n";
        }
        if(!known) { say(peer,"Unknown fixture store category."); return; }
        if(page=="itempack") script+="add_button|door_pack|Door and Sign||One Door and one Sign|0|0|15|\\n";
        call(peer,{V::str("OnStoreRequest"),V::str(script)});
        if(!receipt.empty()) call(peer,{V::str("OnStorePurchaseResult"),V::str(receipt)});
        return;
    }
    if(s.phase==Phase::world && action=="dialog_return" && field(f,"dialog_name")=="boombox_edit") {
        if(test_game.foreground[2453]!=696) return;
        // Only the both-off response is confirmed. Other bit assignments are mock policy.
        const bool pub=field(f,"checkbox_public")=="1", quiet=field(f,"checkbox_silence")=="1";
        test_game.fixture_tiles[2453].flags=uint16_t(0x60|(pub?0x80:0)|(quiet?0x200:0));
        send_bytes(peer,test_game.lock_update(2453)); return;
    }
    if(action=="killstore") return;
    if(s.phase==Phase::world && action=="dialog_return" && field(f,"dialog_name")=="popup"
       && field(f,"buttonClicked")=="seed_diary_customization") {
        call(peer,{wire::Variant::str("OnDialogRequestRML"),wire::Variant::str("show_seed_diary_ui")}); return;
    }
    if(s.phase==Phase::world && action=="complete_seeddiary_tutorial") {
        say(peer,"Fixture seed diary tutorial completed."); return;
    }
    if(s.phase==Phase::world && action=="friends") {
        call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str("add_button|showfriend|Friends|noflags|0|0|\\nend_dialog|socialportal|Close||\\n")}); return;
    }
    if(s.phase==Phase::world && action=="dialog_return" && field(f,"dialog_name")=="socialportal") {
        call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str("add_label|big|No fixture friends|left|\\nend_dialog|friends|Close||\\n")}); return;
    }
    }
    if(lock_dialog(peer,s,f)) return;''')
edit('session.hpp','''    if((subtype==3 || subtype==11) && s.phase==Phase::world && n==60) {''','''    if(subtype==3 && n==60 && s.phase==Phase::world && wire::at32(p+24)==32 && wire::at32(p+48)==53 && wire::at32(p+52)==24 && test_game.foreground[2453]==696) {
        const auto flags=test_game.fixture_tiles[2453].flags;
        const auto script=std::string("add_checkbox|checkbox_public|Public|")+((flags&0x80)?"1":"0")+"|\\nadd_checkbox|checkbox_silence|Silence|"+((flags&0x200)?"1":"0")+"|\\nembed_data|tilex|53\\nembed_data|tiley|24\\nend_dialog|boombox_edit|Cancel|OK|\\n";
        call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str(script)}); return;
    }
    if(subtype==10 && s.phase==Phase::world && n==60) {
        call_target(peer,s.id,{wire::Variant::str("OnSetClothing"),wire::Variant::vec3(0,0,0),wire::Variant::vec3(0,0,0),wire::Variant::vec3(0,0,0),wire::Variant::uint(2190853119u),wire::Variant::vec3(0,1,0)}); return;
    }
    if(subtype==3 && s.phase==Phase::world && wire::at32(p+24)==32 && wire::at32(p+48)==52 && wire::at32(p+52)==24) {
        call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str("add_text_input|sign_text|Text|modern559 fixture sign|128|\\nembed_data|tilex|52\\nembed_data|tiley|24\\nend_dialog|sign_edit|Cancel|OK|\\n")}); return;
    }
    if((subtype==3 || subtype==11) && s.phase==Phase::world && n==60) {''')
edit('session.hpp','add_checkbox|public|Public building access|','add_checkbox|checkbox_public|Public building access|')
edit('session.hpp','end_dialog|world_lock_edit|Cancel|Save|','end_dialog|lock_edit|Cancel|Save|')
print('Patched copied supplied listener for bounded synthetic modern559 validation')
