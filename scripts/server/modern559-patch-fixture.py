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
# Object transfers use independent bounds/inventory checks. Keep tile edits protected.
edit("gameplay.hpp", 'if(!can_edit(size_t(int((drop.y+8)/32)*100+int((drop.x+8)/32)),user_id.value_or(int32_t(actor)))) return denied("pickup");', '')
edit("gameplay.hpp", '|| !can_edit(size_t(int((y+8)/32)*100+int((x+8)/32)),*user_id)', '')
if sys.argv[2:] == ['--legacy']:
    raise SystemExit(0)
# Trade dispatch precedes other popup handlers. Use the process's world membership.
(root / "modern_trade.hpp").write_bytes((Path(__file__).resolve().parents[2] / "server" / "support" / "modern_trade.hpp").read_bytes())
edit('session.hpp','static void leave_players(ENetPeer* peer) {',
     '#include "modern_trade.hpp"\nstatic void leave_players(ENetPeer* peer) {\n    modern_trade::finish(peer,"Trade canceled. Player left.",true);')
edit('session.hpp','uint32_t type,const std::map<std::string,std::string>& f) {',
     'uint32_t type,const std::map<std::string,std::string>& f) {\n    if(modern_trade::handle(peer,s,f)) return;')
edit('protocol.hpp','float x=0,y=0;','float x=0,y=0,z=0;\n    static Variant vec3(float x,float y,float z) {return {4,{},0,x,y,z};}')
edit('protocol.hpp','else if(v[i].tag==3) {w.f32(v[i].x);w.f32(v[i].y);}','else if(v[i].tag==3) {w.f32(v[i].x);w.f32(v[i].y); }\n        else if(v[i].tag==4) {w.f32(v[i].x);w.f32(v[i].y);w.f32(v[i].z);}')
edit('gameplay.hpp','w.u8(uint8_t(items.size()+2+(dirt?1:0)))','w.u16(uint16_t(items.size()+2+(dirt?1:0)))')
edit('protocol.hpp','w.u32(16); w.u8(2);','w.u32(100); w.u16(2);')
edit('gameplay.hpp','items.size()+2+(dirt?1:0)>=16','items.size()+2+(dirt?1:0)>=100')
edit('gameplay.hpp','wire::Writer w(128); w.u8(1); w.u32(16);','wire::Writer w(407); w.u8(1); w.u32(100);')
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
edit('main.cpp','if (!login_callback_explicit && game_version == "2.994")','if (!login_callback_explicit && (game_version == "2.994" || game_version == "5.62"))')
edit('session.hpp','''    s.respawn_at=0;
    s.movement.clear();''','''    s.respawn_at=0;
    s.checkpoint=2450; s.adventure=false;
    if(!s.starter) {
        s.starter=true;
        s.inventory.add(2,20); s.inventory.add(5,4); s.inventory.add(15,4); s.inventory.add(370,1); s.inventory.add(3,4); s.inventory.add(11,4);
    }
    static bool initialized=false;
    if(!initialized) {
    initialized=true;
    for(int idx:{2446,2454}) {
        wire::Writer door(64); door.u8(1); door.str16(idx==2446?"Portal":"Adventure"); door.u8(0);
        test_game.foreground[idx]=idx==2446?12:1682;
        test_game.fixture_tiles[idx]={1,0,door.data};
    }
    test_game.foreground[2455]=410;
    test_game.foreground[2456]=4722;
    test_game.fixture_tiles[2456]={1,0,{58}};
    test_game.foreground[2453]=696;
    test_game.fixture_tiles[2453]={0x60,0,{}};
    test_game.set_lock(2449,9640,int32_t(s.user_id()));
    wire::Writer sign(64); sign.u8(2); sign.str16("modern559 fixture sign"); sign.u32(UINT32_MAX);
    test_game.foreground[2452]=20; test_game.fixture_tiles[2452]={0x11,0,sign.data};
    }
    s.movement.clear();''')
edit('session.hpp','count-width=u8 experimental=2.37','count-width=u16 synthetic=modern559')
sys.dont_write_bytecode = True
from modern_travel import patch as patch_travel
patch_travel(root, edit)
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
        if(s.lock_edit_index<0) return;
        auto current=test_game.lock_at(size_t(s.lock_edit_index));
        if(!current) return;
        std::string access;
        for(auto user:current->access) access+=(access.empty()?"":",")+std::to_string(user);
        auto selected=field(f,"playerNetID");
        if(!selected.empty()) {
            bool found=false;
            for(auto& [other,player]:world_players) {
                if(other==peer || other->state!=ENET_PEER_STATE_CONNECTED || selected!=std::to_string(player->id)) continue;
                access+=(access.empty()?"":",")+std::to_string(player->user_id());
                found=true; break;
            }
            if(!found){say(peer,"Player unavailable.");return;}
        }
        mapped["access"]=access;
        if(lock_dialog(peer,s,mapped)) return;
    }
    if(s.phase==Phase::world && field(f,"action")=="dialog_return" && field(f,"dialog_name")=="sign_edit") {
        auto text=field(f,"sign_text"); if(text.size()>128) return;
        wire::Writer sign(256); sign.u8(2); sign.str16(text); sign.u32(UINT32_MAX);
        test_game.fixture_tiles[2452]={0x11,0,sign.data};
        for(auto& player:world_players) send_bytes(player.first,test_game.lock_update(2452));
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
        for(const auto& packet:result.packets) for(auto& player:world_players) send_bytes(player.first,packet);
        if(result.inventory_changed) send_bytes(peer,wire::update(9,s.inventory.serialize()));
        say(peer,result.event); return;
    }
    if(s.phase==Phase::world && field(f,"action")=="wrench") {
        social::self_menu(peer,s); return;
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
        for(auto& player:world_players) send_bytes(player.first,test_game.lock_update(2453));
        return;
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
        std::string list;
        for(const auto& entry:world_players) if(s.friends.count(entry.second->id))
            list+="add_textbox|"+safe_name(entry.second->name)+"|left|\\n";
        social::dialog(peer,(list.empty()?"add_label|big|No fixture friends|left|\\n":list)+"end_dialog|friends|Close||\\n"); return;
    }
    }
    if(lock_dialog(peer,s,f)) return;''')
edit('session.hpp','''    if((subtype==3 || subtype==11) && s.phase==Phase::world && n==60) {''','''    if(subtype==3 && n==60 && s.phase==Phase::world && wire::at32(p+24)==32 && wire::at32(p+48)==53 && wire::at32(p+52)==24 && test_game.foreground[2453]==696) {
        const auto flags=test_game.fixture_tiles[2453].flags;
        const auto script=std::string("add_checkbox|checkbox_public|Public|")+((flags&0x80)?"1":"0")+"|\\nadd_checkbox|checkbox_silence|Silence|"+((flags&0x200)?"1":"0")+"|\\nembed_data|tilex|53\\nembed_data|tiley|24\\nend_dialog|boombox_edit|Cancel|OK|\\n";
        call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str(script)}); return;
    }
    if(subtype==7 && s.phase==Phase::world && n==60) {
        const auto x=wire::at32(p+48),y=wire::at32(p+52);
        if(x==50 && y==24 && social::near_tile(s,x,y)) world_menu(peer,s);
        else social::activate(peer,s,x,y);
        return;
    }
    if(subtype==10 && s.phase==Phase::world && n==60) {
        auto id=wire::at32(p+24);
        if(id<=65535 && id<clothing_slots.size() && clothing_slots[id]<9 && s.inventory.quantity(uint16_t(id))) {
            auto& equipped=s.clothing[clothing_slots[id]];
            equipped=equipped==id?0:uint16_t(id);
            for(auto& player:world_players) social::appearance(player.first,s);
        }
        return;
    }
    if(subtype==3 && s.phase==Phase::world && wire::at32(p+24)==32 && wire::at32(p+48)==52 && wire::at32(p+52)==24) {
        call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str("add_text_input|sign_text|Text|modern559 fixture sign|128|\\nembed_data|tilex|52\\nembed_data|tiley|24\\nend_dialog|sign_edit|Cancel|OK|\\n")}); return;
    }
    if((subtype==3 || subtype==11) && s.phase==Phase::world && n==60) {''')
edit('session.hpp','World Permissions|left|','Edit My First World Lock|left|')
edit('session.hpp','add_textbox|Owner user ID: "+std::to_string(lock->owner)+"|left|','add_label|small|Access list:|left|')
edit('session.hpp','add_text_input|access|Access user IDs (comma separated)|"+access+"|512|',
     r'add_spacer|small|\nadd_textbox|"+(access.empty()?"Currently, you are the only one with access.":std::to_string(lock->access.size())+" additional players have access.")+"|left|\nadd_spacer|small|\nadd_player_picker|playerNetID|Add|')
edit('session.hpp','add_checkbox|public|Public building access|','add_checkbox|checkbox_public|Allow anyone to Build and Break|')
edit('session.hpp','end_dialog|world_lock_edit|Cancel|Save|','end_dialog|lock_edit|Cancel|Save|')


# The common primary prefix stores clothing type immediately after reset_time.
edit("items.hpp", "std::vector<uint8_t> actions;", "std::vector<uint8_t> actions, clothing;")
edit("items.hpp", "for(const auto& item:modern.records) {", """clothing.clear();
            for(const auto& item:modern.records) {
                clothing.push_back(item.action==20?item.primary.at(19):255);""")
edit("session.hpp","static gameplay::World test_game;", "static std::vector<uint8_t> clothing_slots;\nstatic gameplay::World test_game;")
edit("main.cpp","test_game.item_actions=items.actions;", "test_game.item_actions=items.actions; clothing_slots=items.clothing;")
# Modern multiplayer fixture additions, applied only after the copied legacy branch exits.
(root/"modern_social.hpp").write_bytes((Path(__file__).resolve().parents[2]/"server"/"support"/"modern_social.hpp").read_bytes())
edit("session.hpp","struct Session {", """#include <set>
struct Session {
    int edit_door=-1;
    unsigned checkpoint=2450;
    bool adventure=false, starter=false;
    uint16_t clothing[9]={0,0,370};
    uint32_t skin=2190853119u;
    std::set<unsigned> ignored, friends;""")
edit("session.hpp",'#include "modern_trade.hpp"', '#include "modern_trade.hpp"\n#include "modern_social.hpp"')
edit("session.hpp","if(modern_trade::handle(peer,s,f)) return;", """if(modern_trade::handle(peer,s,f)) return;
    if(social::handle(peer,s,f)) return;""")
edit("session.hpp","s.x=1600; s.y=768; s.movement.clear();",
     "s.x=float(s.checkpoint%100*32); s.y=float(s.checkpoint/100*32); s.movement.clear();")
edit("protocol.hpp","static Variant vec2", "static Variant real(float x) { return {1,{},0,x}; }\n    static Variant vec2")
edit("protocol.hpp","if(v[i].tag==2) w.str32(v[i].text);","if(v[i].tag==1) w.f32(v[i].x); else if(v[i].tag==2) w.str32(v[i].text);")
edit("session.hpp","send_bytes(peer,player_snapshot(*player.second));","send_bytes(peer,player_snapshot(*player.second)); social::appearance(peer,*player.second);")
edit("session.hpp","send_bytes(player.first,player_snapshot(s));","send_bytes(player.first,player_snapshot(s)); social::appearance(player.first,s);")
edit("session.hpp","world_players[peer]=&s;", """world_players[peer]=&s;
    social::appearance(peer,s);
    if(travel::world()=="BUYWINGS") call(peer,{wire::Variant::str("OnConsoleMessage"),
        wire::Variant::str("World `wBUYWINGS `0[```9Trade``, `2NOPUNCH``, `2IMMUNE``, `2NOWAR``, `2ANTIGRAVITY```0]`` `` entered.")});""")
edit("session.hpp","if(text[0]=='/') {", """if(text=="/omg" || text=="/troll") {
            for(auto& entry:world_players) if(!entry.second->ignored.count(s.id))
                call_target(entry.first,s.id,{wire::Variant::str("OnAction"),wire::Variant::str(text)});
            return;
        }
        if(text[0]=='/') {""")
edit("session.hpp",'say(player.first,s.name+": "+text);','if(player.second->ignored.count(s.id)) continue;\n                    say(player.first,s.name+": "+text);')
edit("session.hpp","if((subtype==3 || subtype==11) && s.phase==Phase::world && n==60) {", """if(subtype==3 && n==60 && travel::world()=="BUYWINGS" && wire::at32(p+24)==18) {
        say(peer,"This fixture world has NOPUNCH enabled."); return;
    }
    if(subtype==3 && n==60 && s.phase==Phase::world && social::tile_tool(peer,s,wire::at32(p+24),wire::at32(p+48),wire::at32(p+52))) return;
    if((subtype==3 || subtype==11) && s.phase==Phase::world && n==60) {""")

# A final copy leaving the bag also takes the item off the avatar.
edit("session.hpp", '#include "modern_trade.hpp"', """static void refresh_equipment(Session& s);
#include "modern_trade.hpp" """)
edit("session.hpp", '#include "modern_social.hpp"', """#include "modern_social.hpp"
static void refresh_equipment(Session& s) {
    bool changed=false;
    for(auto& id:s.clothing) if(id && !s.inventory.quantity(id)) { id=0; changed=true; }
    if(changed) for(auto& entry:world_players) social::appearance(entry.first,s);
}""")
session=root/"session.hpp"
session.write_text(session.read_text().replace(
    'if(result.inventory_changed) send_bytes(peer,wire::update(9,s.inventory.serialize()));',
    'if(result.inventory_changed) { refresh_equipment(s); send_bytes(peer,wire::update(9,s.inventory.serialize())); }'))
print("Patched copied listener for synthetic 5.62 protocol 228 validation")
