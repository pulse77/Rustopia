# SPDX-License-Identifier: MIT
from pathlib import Path
import shutil


def patch(root, edit):
    support = Path(__file__).resolve().parents[2] / "server" / "support"
    shutil.copyfile(support / "modern_travel.hpp", root / "modern_travel.hpp")
    edit("main.cpp", '#include "gameplay.hpp"', '#include "modern_travel.hpp"\n#include "gameplay.hpp"')
    edit("gameplay.hpp", 'w.str16("TEST");', 'w.str16(travel::world());')
    edit("session.hpp", 'struct Session {', 'struct Session {\n    bool travel_arrival=false; std::string arrival_id;')
    edit("session.hpp", r'wire::Variant::str("default|TEST\nadd_floater|TEST|0|0.5|3529161471\n")',
         'wire::Variant::str(travel::menu())')
    edit("session.hpp", 'else s.name=safe_name(field(f,"requestedName"));', '''else {
            s.name=safe_name(field(f,"requestedName"));
            auto door=field(f,"doorID"), prefix=travel::world()+":";
            if(travel::other_port() && door.rfind(prefix,0)==0) {
                auto split=door.find(':',prefix.size());
                s.name=safe_name(door.substr(prefix.size(),split-prefix.size()));
                if(split!=std::string::npos) s.arrival_id=door.substr(split+1);
                s.travel_arrival=true;
            }
        }''')
    edit("session.hpp", 'if(action=="enter_game") {', '''if(action=="enter_game") {
        if(s.travel_arrival && (s.phase==Phase::accepted || s.phase==Phase::items_sent)) {
            s.travel_arrival=false;
            join_test(peer,s,options);
            if(!s.arrival_id.empty()) {
                for(auto& [i,info]:social::special) if(info.id==s.arrival_id && social::door_item(test_game.foreground[i])) {
                    social::warp(s,i%100,i/100); break;
                }
                s.arrival_id.clear();
            }
            return;
        }''')
    edit("session.hpp", '    if(action=="join_request") {', r'''    if(action=="world_button" && s.phase==Phase::menu) {
        call(peer,{wire::Variant::str("OnRequestWorldSelectMenu"),
                   wire::Variant::str(travel::menu(field(f,"name")))});
        return;
    }
    if(action=="validate_world" && s.phase==Phase::menu) {
        const auto original=field(f,"name");
        auto name=original;
        for(char& c:name)c=char(std::toupper(static_cast<unsigned char>(c)));
        bool known=name==travel::world() || (travel::other_port() && name==travel::other()) || travel::minimum_level(name);
        send_text(peer,3,"action|world_validated\navailable|"+std::string(known?"0":"-1")+"\nworld_name|"+original);
        return;
    }
    if(action=="join_request") {''')
    edit("session.hpp", 'if(name!="TEST") { say(peer,"Only TEST is available. Enter TEST in the world selector."); world_menu(peer,s); return; }',
         '''if(name!=travel::world()) {
            using V=wire::Variant;
            if(name==travel::other() && travel::other_port()) {
                call(peer,{V::str("OnSendToServer"),V::sint(travel::other_port()),V::sint(-1),
                    V::sint(0),V::str("127.0.0.1|"+name+":"+safe_name(s.name)+"|-1")});
                return;
            }
            int minimum=travel::minimum_level(name);
            call(peer,{V::str("OnConsoleMessage"),V::str(minimum?
                "Players lower than level "+std::to_string(minimum)+" cannot enter "+name+"." :
                std::string("World unavailable on this fixture."))});
            call(peer,{V::str("OnFailedToEnterWorld")});
            world_menu(peer,s); return;
        }''')

    edit("session.hpp", 'if(s.phase!=Phase::menu) { log("UNEXPECTED join_request',
         'if(s.phase==Phase::world) { leave_players(peer); s.respawn_at=0; s.phase=Phase::menu; }\n        if(s.phase!=Phase::menu) { log("UNEXPECTED join_request')
