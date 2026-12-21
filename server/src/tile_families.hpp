// SPDX-License-Identifier: MIT
// Tile families from docs/research/server-parity/world-tiles.md section 9 and their
// dialogs (dialogs.md): weather machines, jammers, heart monitors, VIP Entrance,
// security camera, Giving Tree, fossils, fire hose, race flags, checkpoints, storage
// boxes, Birth Certificate and Change of Address. Rules cite the historical server
// export; wire layouts are the 5.63 extras parsed by client/src/modern_extra.rs.
// Server-side contents (camera logs, storage, races) are kept in memory only.
#pragma once
namespace families {
using namespace dialogs;
constexpr uint16_t vip_item=3798, camera_item=1436, giving_tree=3200, decorations=3204, prep_station=3938;
constexpr uint16_t fossil=3936, polished_fossil=4134, fossil_brush=4132, rock_hammer=3932, rock_chisel=3934;
constexpr uint16_t fire_hose=3066, falling_waters=5206, combustible_box=3090;
constexpr uint16_t birth_certificate=1280, change_of_address=2580, race_start=428, race_end=430;
constexpr unsigned storage_stacks=20, camera_rows=40, vip_max=25, heart_monitor_max=32;
constexpr uint32_t giving_tree_seconds=14400; // historical item_definitions anim_ms of 3200 (not in items.dat)

// --- server-side state ------------------------------------------------------------
struct Camera { uint8_t settings=8; std::deque<std::pair<uint32_t,std::string>> log; uint16_t item=0; };
inline std::map<std::string,std::map<unsigned,Camera>> cameras;
struct Storage { uint16_t item=0; std::vector<std::pair<uint16_t,unsigned>> stacks; };
inline std::map<std::string,std::map<unsigned,Storage>> storage;
struct Race { uint64_t start=0; std::string world; };
inline std::map<uint32_t,Race> races;                 // by netID
inline std::map<uint32_t,unsigned> fires_put_out;     // stat 0x77 by user id (not saved)
inline std::map<uint32_t,uint64_t> renamed_at;        // "Recently Name-Changed" stand-in clock (not saved)
inline uint64_t next_second=0, next_commit=0, next_fossil=0;
constexpr uint64_t fossil_ms=600000;                  // config fossil_time|600
constexpr size_t fossil_min_worlds=4;                 // config min_worlds_for_fossil|4

// Catalog ids used here, checked against the 5.63 names at startup.
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {226,"Signal Jammer"},{1276,"Punch Jammer"},{1278,"Zombie Jammer"},{4884,"Balloon Jammer"},{1240,"Heart Monitor"},
    {vip_item,"VIP Entrance"},{camera_item,"Security Camera"},{giving_tree,"Giving Tree"},{3202,"Giving Tree Stump"},
    {decorations,"Tree Decorations"},{prep_station,"Fossil Prep Station"},{fossil,"Fossil"},{polished_fossil,"Polished Fossil"},
    {fossil_brush,"Fossil Brush"},{rock_hammer,"Rock Hammer"},{rock_chisel,"Rock Chisel"},{fire_hose,"Fire Hose"},
    {falling_waters,"Cloak of Falling Waters"},{combustible_box,"Highly Combustible Box"},{birth_certificate,"Birth Certificate"},
    {change_of_address,"Change of Address"},{race_start,"Race Start Flag"},{race_end,"Race End Flag"},{756,"Slot Machine"},
    {1482,"Wall Clock"},{2252,"Crystal Clock"},{718,"Ultra Pinata"},{720,"Pinata"},{836,"Summer Surprise"},{1584,"Mystery Pinata"},
    {3918,"Fossil Rock"},{3920,"Fossil Boulder"},{3922,"Deep Fossil Rock"},{3924,"Fossilroid"},{3926,"Alien Fossil Rock"},
    {3928,"Igneous Fossil Rock"},{10,"Rock"},{944,"Boulder"},{1538,"Deep Rock"},{2492,"Asteroid"},{1134,"Mars Rock"},
    {3930,"Igneous Rock"},{3940,"Ammonite Block"},{3942,"Dino Ribcage"},{3946,"Ancient Plant Seed"},{4236,"Extractium Shard"},
    {3948,"Amber Block"},{3950,"T-Rex Skull"},{4126,"Stone Spear"},{3944,"Dinosaur Mask"},{3216,"Moose Cap"},
    {3252,"Weather Machine - Snowy Night"},{3230,"Toboggan"},{3236,"Winter Robe"},{3218,"Candy Cane Bait"},{3254,"Elf Stockings"},
    {3232,"Winter Wind"},{3240,"Hot Chocolate"},{3234,"Snowflake Block"},{3228,"Snowcone"},{1360,"Winter Gift"},
    {932,"Weather Machine - Sunny"},{934,"Weather Machine - Night"},{946,"Weather Machine - Arid"},
    {984,"Weather Machine - Rainy City"},{1210,"Weather Machine - Spooky"},{1364,"Weather Machine - Snowy"},
    {1490,"Weather Machine - Nothingness"},{1750,"Weather Machine - Warp Speed"},{2046,"Weather Machine - Comet"},
    {2284,"Weather Machine - Party"},{2744,"Weather Machine - Pineapples"},{3446,"Weather Machine - Spring"},
    {3534,"Weather Machine - Howling Sky"},{4242,"Weather Machine - Pagoda"},{4486,"Weather Machine - Apocalypse"},
    {4776,"Weather Machine - Jungle"},{5112,"Weather Machine - Autumn"},{3694,"Weather Machine - Heatwave"},
    {4892,"Weather Machine - Balloon Warz"},{5000,"Weather Machine - Background"},{3832,"Weather Machine - Stuff"},
    {4516,"Untrade-a-Box"},{6286,"Storage Box Xtreme - Level 1"},{10584,"Dynasty Vase"},{410,"Checkpoint"},
    {700,"Sombrero"},{712,"Habanero Pepper"},{716,"Adobe Block"},{2632,"Pinata Block"},{4736,"Luchador Announcer"},
    {834,"Fireworks"},{442,"Sand"},{4810,"Floral Lei"},{1572,"Churro Block"},{2642,"Cape of Shadows"},{2636,"Rapier"},
    {4660,"Confetti Cannon"},{3596,"Pinata Pal"},
};
inline unsigned verify_catalog(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& [id,name]:catalog_names)
        if(id>=names.size() || names[id]!=name) { log(std::string("CATALOG tile family id ")+std::to_string(id)+" is not "+name); ++bad; }
    return bad;
}

// --- helpers --------------------------------------------------------------------
inline gameplay::World& game() { return room().game; }
inline uint16_t hand(const Session& s) { return s.clothing[5]; }
inline uint16_t back(const Session& s) { return s.clothing[6]; }
inline uint16_t tile_flags(unsigned index) {
    const auto t=game().fixture_tiles.find(index);
    return t==game().fixture_tiles.end()?0:t->second.flags;
}
inline wire::Bytes* extra(unsigned index,uint8_t kind) {
    auto t=game().fixture_tiles.find(index);
    if(t==game().fixture_tiles.end() || t->second.extra.empty() || t->second.extra[0]!=kind) return nullptr;
    return &t->second.extra;
}
inline void reconcile(ENetPeer* peer,Session& s,unsigned index) {
    send_bytes(peer,game().lock_update(index));
    send_bytes(peer,wire::update(9,s.inventory.serialize()));
}
inline void world_sound(const std::string& file) {
    for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED) session_rules::sound(other,file);
}
inline void send_weather() {
    for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED)
        call(other,{V::str("OnSetCurrentWeather"),V::sint(game().current_weather)});
}
inline Session* online_user(int32_t user,ENetPeer** found=nullptr,std::string* world=nullptr) {
    for(auto& [name,other]:worlds.rooms) for(const auto& [peer,player]:other.players)
        if(int32_t(player->user_id())==user && peer->state==ENET_PEER_STATE_CONNECTED) {
            if(found) *found=peer;
            if(world) *world=name;
            return player;
        }
    return nullptr;
}
// GiveItemOrDropIfCant: into the backpack, else dropped at the player's tile.
inline void give(ENetPeer* peer,Session& s,uint16_t item,unsigned count) {
    if(s.inventory.add(item,count)) { send_inventory(peer,s); return; }
    gameplay::Result r;
    const int x=std::clamp(int((s.x+10)/32),0,99), y=std::clamp(int((s.y+15)/32),0,59);
    game().spawn_scattered(r,x,y,item,count);
    broadcast(r.packets);
}
inline std::string article_of(const std::string& name) {
    return (!name.empty() && std::string("AEIOUaeiou").find(name[0])!=std::string::npos)?"an":"a";
}
inline std::string weather_header(unsigned index) {
    const auto id=game().foreground[index];
    return "set_default_color|`o\nadd_label_with_icon|big|`w"+item_name(id)+"``|left|"+std::to_string(id)+"|\nadd_spacer|small|\n"+embed_tile(index);
}
// Short time as the clock bubble prints it, without the date. GetGrowtopiaTimeShort
// @004ef1d0 itself was not traced: private stand-in.
inline std::string short_time() {
    const auto t=std::time(nullptr); std::tm local{};
    localtime_s(&local,&t);
    int hour=local.tm_hour; const char* half="AM";
    if(hour>12) { hour-=12; half="PM"; }
    char text[16]; std::snprintf(text,sizeof text,"%d:%02d %s",hour,local.tm_min,half);
    return text;
}

// --- signal jammer, entry tags ----------------------------------------------------
inline bool jammer_on(uint16_t id) {
    for(const auto& [i,tile]:game().fixture_tiles) if(game().foreground[i]==id && (tile.flags&0x40)) return true;
    return false;
}
// GameWorld::IsSignalJammed @00589540: hide the world from the random world list.
inline void refresh_jammed() {
    if(jammer_on(226)) travel::jammed.insert(travel::world()); else travel::jammed.erase(travel::world());
}

// --- heart monitors: CheckAllHeartMonitors @0059f570 over every world ------------------
inline void refresh_monitors_everywhere() {
    const auto previous=travel::current;
    for(auto& [name,other]:worlds.rooms) {
        if(other.players.empty()) continue;
        worlds.select(name);
        social::refresh_monitors();
    }
    if(previous.empty() || worlds.rooms.count(previous)) worlds.select(previous);
}

// --- camera: RecordVisitOnCamera @0065f5e0 ----------------------------------------------
inline Camera& camera(unsigned index) {
    auto& c=cameras[travel::world()][index];
    if(c.item!=game().foreground[index]) { c=Camera{}; c.item=game().foreground[index]; }
    return c;
}
// event 0 entered (bit 0x08), 1 left (0x01), 2 took (0x10), 3 dropped (0x02).
inline void record(const Session& s,int event,uint16_t item=0,unsigned count=0) {
    static constexpr uint8_t bits[]={0x08,0x01,0x10,0x02};
    if(event<0 || event>3) return;
    const auto& fg=game().foreground;
    if(std::find(fg.begin(),fg.end(),camera_item)==fg.end()) return;
    if(moderation::bits(s)&moderation::invisible_bit) return; // ghosted mods are not logged
    std::string what=event==0?"entered":event==1?"left":
        (event==2?"took ":"dropped ")+std::to_string(count)+" "+(item<game().item_names.size()?game().item_names[item]:"???");
    const auto me=int32_t(s.user_id());
    for(unsigned i=0;i<fg.size();++i) {
        if(fg[i]!=camera_item) continue;
        auto& c=camera(i);
        if(!(c.settings&bits[event])) continue;
        const auto controller=game().world_lock()?game().world_lock():game().controlling_lock(i);
        if(const auto lock=controller?game().lock_at(*controller):std::nullopt) {
            const bool owner=lock->owner==me;
            const bool access=std::find(lock->access.begin(),lock->access.end(),me)!=lock->access.end();
            if(owner && (c.settings&0x40)) continue;
            if(!owner && access && (c.settings&0x80)) continue;
            if(!owner && !access && (c.settings&0x20)) continue;
        }
        const auto now=short_time();
        while(c.log.size()>camera_rows-1) c.log.pop_front();
        if(!c.log.empty() && c.log.back().first==s.user_id()) {
            auto& last=c.log.back().second;
            unsigned n=1; std::string body=last;
            if(body.rfind("[x",0)==0) {
                const auto close=body.find("] ");
                if(close!=std::string::npos) { n=unsigned(std::atoi(body.substr(2,close-2).c_str())); body=body.substr(close+2); }
            }
            const auto at=body.find(" at ");
            if(at!=std::string::npos && body.substr(0,at)==what) {
                auto first=body.substr(at+4);
                if(const auto to=first.find(" to "); to!=std::string::npos) first=first.substr(0,to);
                last="[x"+std::to_string(n+1)+"] "+what+" at "+first+" to "+now;
                continue;
            }
        }
        c.log.push_back({s.user_id(),what+" at "+now});
    }
}
// OnRequestDialogCamera @0065a720.
inline std::string camera_script(const Session& s,unsigned index) {
    auto script=weather_header(index);
    if(!game().can_edit(index,int32_t(s.user_id())) && !moderation::is_mod(s))
        return script+"add_spacer|small|\nadd_textbox|Camera logs can only be read by their owner!|left|\nend_dialog|camera_edit||OK|\n";
    auto& c=camera(index);
    if(c.log.empty()) script+="add_spacer|small|\nadd_textbox|The camera log is empty.|left|\n";
    else {
        script+="add_spacer|small|\n";
        for(const auto& [user,text]:c.log)
            script+="add_label_with_icon|small|`w"+lock_access::user_name(int32_t(user))+"`w "+text+"``|left|"
                +(text.find("took")!=std::string::npos && text.find("took")<6?"18":"1400")+"|\n";
    }
    auto box=[&](const char* key,const char* label,uint8_t bit) {
        return std::string("add_checkbox|")+key+"|"+label+"|"+((c.settings&bit)?"1":"0")+"\n";
    };
    script+="add_spacer|small|\n"+box("checkbox_showpick","Show Item Taking",0x10)+box("checkbox_itemdrop","Show Item Dropping",0x02)
        +box("checkbox_showenter","Show People Entering",0x08)+box("checkbox_showexit","Show People Exiting",0x01)
        +box("checkbox_noshowowner","Don't Show Owner",0x40)+box("checkbox_noshowadmin","Don't Show Admins",0x80)
        +box("checkbox_noshowother","Don't Show People Without Access",0x20)
        +"add_spacer|small|\nadd_button|clear|`4Clear Log``|noflags|0|0|\n";
    return script+"end_dialog|camera_edit||OK|\n";
}
// HandleCameraEdit @0063e660.
inline void finish_camera(ENetPeer* peer,Session& s,const Fields& f) {
    const auto index=tile_from(s,f);
    if(!index || game().foreground[*index]!=camera_item) { bubble(peer,s,"Huh? The camera is gone!"); return; }
    if(!game().can_edit(*index,int32_t(s.user_id())) && !moderation::is_mod(s)) { bubble(peer,s,"Security cameras are private business!"); return; }
    auto& c=camera(*index);
    for(const auto& [key,bit]:std::initializer_list<std::pair<const char*,uint8_t>>{{"checkbox_showpick",0x10},{"checkbox_itemdrop",0x02},
        {"checkbox_showenter",0x08},{"checkbox_showexit",0x01},{"checkbox_noshowowner",0x40},{"checkbox_noshowadmin",0x80},{"checkbox_noshowother",0x20}}) {
        if(!f.count(key)) continue;
        c.settings=uint8_t(value(f,key)=="1"?(c.settings|bit):(c.settings&~bit));
    }
    if(value(f,"buttonClicked")=="clear") {
        c.log.clear();
        bubble(peer,s,"`2Camera log cleared.``");
        sfx(peer,"audio/page_turn.wav");
    }
}

// --- VIP Entrance: OnRequestVIPDialog @006a49e0, HandleVIPEdit @006a24f0 -----------------
struct Vip { int32_t owner=-1; std::vector<int32_t> list; };
inline std::optional<Vip> vip(unsigned index) {
    const auto* e=extra(index,44);
    if(!e || e->size()<10) return {};
    Vip v; v.owner=int32_t(wire::at32(e->data()+2));
    const auto n=wire::at32(e->data()+6);
    if(e->size()!=10+size_t(n)*4) return {};
    for(uint32_t i=0;i<n;++i) v.list.push_back(int32_t(wire::at32(e->data()+10+i*4)));
    return v;
}
inline void set_vip(unsigned index,const Vip& v) {
    wire::Writer e(16+4*v.list.size());
    e.u8(44); e.u8(0); e.u32(uint32_t(v.owner)); e.u32(uint32_t(v.list.size()));
    for(auto id:v.list) e.u32(uint32_t(id));
    game().fixture_tiles[index].extra=e.data; game().fixture_tiles[index].flags|=1;
    room().dirty=true;
}
inline bool on_list(const Vip& v,int32_t user) { return v.owner==user || std::find(v.list.begin(),v.list.end(),user)!=v.list.end(); }
inline size_t true_count(const Vip& v) { return size_t(std::count_if(v.list.begin(),v.list.end(),[](int32_t id){return id>0;})); }
inline std::string vip_script(const Session& s,unsigned index,const Vip& v) {
    const auto id=game().foreground[index];
    const auto me=int32_t(s.user_id());
    const auto head="set_default_color|`o\nadd_label_with_icon|big|`wEdit "+item_name(id)+"``|left|"+std::to_string(id);
    if(v.owner!=me && !moderation::is_mod(s)) {
        auto script=head+"|\n"+embed_tile(index);
        if(std::find(v.list.begin(),v.list.end(),me)!=v.list.end())
            return script+"add_label|small|You're on the VIP list!|left\nend_dialog|vip_edit|Cancel|Remove My Access|\n";
        if(tile_flags(index)&0x80)
            return script+"add_label|small|You're not on the VIP list, but the door is unlocked anyway!|left\nend_dialog|vip_edit|Cancel||\n";
        return script+"add_label|small|You're not on the VIP list!|left\nend_dialog|vip_edit|Cancel||\n";
    }
    auto script=head+"|\n";
    if(v.owner!=me) script+="add_label|small|`wOwner:``"+lock_access::user_name(v.owner)+"|left\n";
    script+="add_label|small|`wVIP list:``|left\n"+embed_tile(index)+"add_spacer|small|\n";
    for(auto user:v.list) if(user>0) script+="add_checkbox|checkbox_"+std::to_string(user)+"|`w"+lock_access::user_name(user)+"``|1\n";
    const auto count=true_count(v);
    if(count==0) script+="add_label|small|Nobody!|left\n";
    if(count<=vip_max) script+="add_spacer|small|\nadd_player_picker|playerNetID|`wAdd``|\n";
    else script+="add_spacer|small|\nadd_label|small|`4(max players added)``|left\n";
    script+=std::string("add_checkbox|checkbox_public|Allow anyone to enter|")+((tile_flags(index)&0x80)?"1":"0")+"\n";
    return script+"end_dialog|vip_edit|Cancel|OK|\n";
}
inline void finish_vip(ENetPeer* peer,Session& s,const Fields& f) {
    const auto index=tile_from(s,f);
    if(!index) return;
    auto v=vip(*index);
    if(!v) return;
    const auto me=int32_t(s.user_id());
    if(v->owner!=me && !moderation::is_mod(s)) {
        auto found=std::find(v->list.begin(),v->list.end(),me);
        if(found==v->list.end()) { log(s.name+" tried to hack VIP?"); return; }
        v->list.erase(found); set_vip(*index,*v);
        bubble(peer,s,"I've removed my access!");
        social::publish(*index);
        sfx(peer,"audio/dialog_cancel.wav");
        world_say(s.name+" removed their access from a "+item_name(game().foreground[*index]));
        return;
    }
    bool changed=false;
    auto& flags=game().fixture_tiles[*index].flags;
    const bool was_public=flags&0x80;
    const bool now_public=value(f,"checkbox_public")=="1";
    if(was_public!=now_public) {
        flags=uint16_t(now_public?(flags|0x80):(flags&~0x80));
        world_say(s.name+" has set a `$VIP Entrance`` to "+(was_public?"`4PRIVATE``":"`$PUBLIC"));
        changed=true; room().dirty=true;
    }
    long long net=0;
    // [I] An empty picker is treated as absent so the removal scan still runs.
    if(integer(value(f,"playerNetID"),net)) {
        ENetPeer* target_peer=nullptr;
        auto* target=net>0?player_by_net(uint32_t(net),&target_peer):nullptr;
        if(!target) bubble(peer,s,"Unable to add person to list. Try again.");
        else if(target==&s) bubble(peer,s,"I'm already a VIP!");
        else if(on_list(*v,int32_t(target->user_id()))) bubble(peer,s,"`w"+target->name+"`` is already on the VIP list.");
        else if(true_count(*v)>vip_max) bubble(peer,s,"`w"+target->name+"`` can't be added, the list is full!");
        else {
            v->list.push_back(int32_t(target->user_id())); set_vip(*index,*v);
            bubble(peer,s,"Put `w"+target->name+"`` on the VIP List.");
            social::publish(*index); changed=false;
            world_say(target->name+" was added to a VIP List.");
            sfx(target_peer,"audio/secret.wav");
        }
    } else {
        for(const auto& [key,text]:f) {
            if(key.rfind("checkbox_",0)!=0 || value(f,key)!="0") continue;
            const auto user=int32_t(std::strtol(key.substr(9).c_str(),nullptr,10));
            if(!user) continue;
            auto found=std::find(v->list.begin(),v->list.end(),user);
            if(found==v->list.end()) continue;
            v->list.erase(found); set_vip(*index,*v); changed=true;
            ENetPeer* their_peer=nullptr; std::string where;
            if(auto* their=online_user(user,&their_peer,&where)) {
                call(their_peer,{V::str("OnTalkBubble"),V::sint(int32_t(their->id)),
                    V::str("`w"+s.name+"`` has `4removed`` you from a VIP List in `w"+travel::world()+"``."),V::sint(0),V::sint(1)});
                world_say(their->name+" was removed from a VIP List.");
                sfx(their_peer,"audio/dialog_cancel.wav");
            } else world_say(lock_access::user_name(user)+" was removed from a VIP List.");
        }
    }
    if(changed) social::publish(*index);
}
// GameWorld::ResetVIPDoors @0059f790: a new world lock owner owns every VIP Entrance.
inline void reset_vip_doors(int32_t owner) {
    for(unsigned i=0;i<game().foreground.size();++i) {
        if(item_action(game().foreground[i])!=84 || !vip(i)) continue;
        Vip v; v.owner=owner; set_vip(i,v);
        social::publish(i);
    }
}

// --- weather machine dialog: OnWrenchSpecialWeather @00698030 ------------------------------
inline bool background_item(unsigned id) { const auto a=item_action(id); return a==18 || a==22 || a==23 || a==28; }
inline std::string weather_script(unsigned index) {
    const auto id=game().foreground[index];
    auto script=weather_header(index);
    if(const auto* e=extra(index,40); e && e->size()==5) {
        const auto v=wire::at32(e->data()+1);
        if(id==3694) script+="add_textbox|Adjust the color of your heat wave here, by including 0-255 of Red, Green, and Blue.|left|\n"
            "add_text_input|red|Red|"+std::to_string((v>>8)&255)+"|3|\nadd_text_input|green|Green|"+std::to_string((v>>16)&255)
            +"|3|\nadd_text_input|blue|Blue|"+std::to_string((v>>24)&255)+"|3|\n";
        if(id==5000) {
            const unsigned shown=v<game().item_actions.size() && background_item(v)?v:14;
            script+="add_textbox|You can scan any Background Block to set it up in your weather machine.|left|\n"
                "add_item_picker|choose|Item: `2"+item_name(shown)+"``|Select any Background Block|\n";
        }
    } else if(const auto* e=extra(index,49); e && e->size()==10) {
        const auto item=wire::at32(e->data()+1);
        script+="add_item_picker|choose|Item: `2"+item_name(item)+"``|Select any item to rain down|\n"
            "add_text_input|gravity|Gravity:|"+std::to_string(int32_t(wire::at32(e->data()+5)))+"|5|\n"
            "add_checkbox|spin|Spin Items|"+std::string(((*e)[9]&1)?"1":"0")+"\nadd_checkbox|invert|Invert Sky Colors|"+(((*e)[9]&2)?"1":"0")+"\n";
    }
    return script+"end_dialog|weatherspcl|Cancel|Okay|\n";
}
// HandleSpecialWeatherDialog @006957c0.
inline void finish_weather(ENetPeer* peer,Session& s,const Fields& f) {
    const auto index=tile_from(s,f);
    if(!index || (!extra(*index,40) && !extra(*index,49))) return;
    if(!game().can_edit(*index,int32_t(s.user_id())) && !moderation::is_mod(s)) return;
    const auto id=game().foreground[*index];
    bool changed=false;
    auto owned_ok=[&](long long item) {
        return item>0 && item<65536 && s.inventory.quantity(uint16_t(item)) && !(game().flags_of(uint16_t(item))&0x500);
    };
    if(auto* e=extra(*index,40); e && e->size()==5) {
        if(id==3694) {
            long long c[3]={0,0,0};
            const char* keys[]={"red","green","blue"};
            for(int i=0;i<3;++i) { integer(value(f,keys[i]),c[i]); c[i]=std::clamp(c[i],0LL,255LL); }
            if(c[0]<=39 && c[1]<=39 && c[2]<=39) { bubble(peer,s,"You can't make a heatwave that dark (one of the colors must be 40+)!"); return; }
            const uint32_t packed=uint32_t(c[0]<<8|c[1]<<16|c[2]<<24);
            if(packed!=wire::at32(e->data()+1)) { wire::put32(*e,1,packed); changed=true; }
        } else if(id==5000) {
            long long item=0;
            if(!integer(value(f,"choose"),item) || !owned_ok(item)) return;
            if(!background_item(unsigned(item))) { bubble(peer,s,"That's not a background!"); return; }
            const auto stored=wire::at32(e->data()+1);
            if(uint32_t(item)==stored || (item==14 && stored==0)) return;
            wire::put32(*e,1,uint32_t(item)); changed=true;
        }
    } else if(auto* e=extra(*index,49); e && e->size()==10) {
        long long item=0, gravity=0;
        if(integer(value(f,"choose"),item) && owned_ok(item)) { wire::put32(*e,1,uint32_t(item)); changed=true; }
        if(integer(value(f,"gravity"),gravity) && int32_t(wire::at32(e->data()+5))!=gravity) {
            wire::put32(*e,5,uint32_t(int32_t(std::clamp(gravity,-500LL,500LL)))); changed=true;
        }
        for(const auto& [key,bit]:std::initializer_list<std::pair<const char*,uint8_t>>{{"spin",1},{"invert",2}}) {
            if(!f.count(key)) continue;
            const bool on=value(f,key)=="1";
            if(on!=bool((*e)[9]&bit)) { (*e)[9]^=bit; changed=true; }
        }
    }
    if(!changed) return;
    room().dirty=true;
    social::publish(*index);
    send_weather();
}

// --- storage boxes: OnRequestStorageBlock @006c38e0, HandleStorageDialog @006c50b0 ------------
inline Storage& box(unsigned index) {
    auto& b=storage[travel::world()][index];
    if(b.item!=game().foreground[index]) { b=Storage{}; b.item=game().foreground[index]; }
    return b;
}
inline bool has_contents(unsigned index) {
    const auto w=storage.find(travel::world());
    if(w==storage.end()) return false;
    const auto b=w->second.find(index);
    return b!=w->second.end() && b->second.item==game().foreground[index] && !b->second.stacks.empty();
}
inline bool untradeable_box(unsigned index) { return game().flags_of(game().foreground[index])&gameplay::World::untradeable; }
inline bool box_owner(const Session& s,unsigned index) {
    return game().actual_owner(index,int32_t(s.user_id())) || moderation::is_mod(s);
}
inline std::string storage_header(unsigned index) { return weather_header(index); }
inline std::string storage_script(const Session& s,unsigned index) {
    auto& b=box(index);
    auto script=storage_header(index);
    if(!box_owner(s,index)) {
        script+="add_textbox|Only the World Lock owner has access to this box.";
        if(b.stacks.empty()) script+=" It is empty.|left|\n";
        else {
            script+=" It contains:|left|\n";
            for(const auto& [id,count]:b.stacks) script+="add_smalltext|"+std::to_string(count)+" "+item_name(id)+"|left|\n";
        }
        return script+"end_dialog|storage|Exit||\n";
    }
    script+="add_spacer|small|\ntext_scaling_string|aaaaaaaaaaaaaaa|\n";
    for(size_t i=0;i<b.stacks.size();++i) {
        auto name=item_name(b.stacks[i].first);
        if(name.size()>14) name=name.substr(0,12)+"...";
        script+="add_button_with_icon|itm"+std::to_string(i+1)+"|"+name+"|frame|"+std::to_string(b.stacks[i].first)+"|"
            +std::to_string(b.stacks[i].second)+"|\n";
    }
    script+="add_button_with_icon||END_LIST|noflags|0||\nadd_textbox|`w"+std::to_string(b.stacks.size())+"/"+std::to_string(storage_stacks)
        +"`` items stored.|left|\nadd_spacer|small|\n";
    script+=untradeable_box(index)?"add_item_picker|itemid|`wDeposit Untradeable Item``|Choose an Untradeable item|\n"
                                  :"add_item_picker|itemid|`wDeposit Item``|Choose an item to store|\n";
    return script+"end_dialog|storage|Exit||\n";
}
// IsValidForStorage @006b9810.
inline std::string storage_problem(const Session& s,unsigned index,unsigned id,long long count) {
    if(id>65535 || count<1 || !s.inventory.quantity(uint16_t(id)) || s.inventory.quantity(uint16_t(id))<count) return "You don't have that!";
    const bool item_untradeable=untradeable(id);
    if(!untradeable_box(index) && item_untradeable) return "You can't store Untradeable items there!";
    if(untradeable_box(index) && !item_untradeable) return "You can't store tradeable items there!";
    for(unsigned refused:{0u,18u,32u,112u,980u,1424u,4226u}) if(id==refused) return "No sir.";
    if(fish(id)) return "Fish need water to live in!";
    return "";
}
inline std::pair<uint16_t,unsigned>* stack_of(Storage& b,unsigned id) {
    for(auto& entry:b.stacks) if(entry.first==id) return &entry;
    return nullptr;
}
inline std::string capacity_problem(Storage& b,unsigned id) {
    if(auto* st=stack_of(b,id); st && st->second>=game().max_stack(uint16_t(id))) return "You can't fit any more of those in the box!";
    if(!stack_of(b,id) && b.stacks.size()>=storage_stacks) return "The box is already full!";
    return "";
}
inline bool open_storage(ENetPeer* peer,Session& s,unsigned index) {
    const float dx=(s.x+10)-(index%100*32+16), dy=(s.y+15)-(index/100*32+16);
    if(std::sqrt(dx*dx+dy*dy)/32>4) { bubble(peer,s,"`5[`2I'll need to get closer``]``"); return true; }
    if(untradeable_box(index) && !game().world_lock()) { bubble(peer,s,"`5[`2World Lock the world first!``]``"); return true; }
    show(peer,storage_script(s,index));
    return true;
}
inline void finish_storage(ENetPeer* peer,Session& s,const Fields& f) {
    long long x=0,y=0;
    if(!integer(value(f,"tilex"),x) || !integer(value(f,"tiley"),y) || x<0 || x>=100 || y<0 || y>=60) return;
    const auto index=unsigned(y*100+x);
    if(item_action(game().foreground[index])!=97) { bubble(peer,s,"Huh? The box is gone!"); return; }
    if(!box_owner(s,index)) { bubble(peer,s,"That's not your box!"); return; }
    auto& b=box(index);
    const auto button=value(f,"buttonClicked");
    long long id=0, count=0;
    integer(value(f,"itemid"),id); integer(value(f,"itemcount"),count);
    const auto name=item_name(unsigned(id));
    const auto box_name=item_name(game().foreground[index]);
    if(button=="do_add") {
        if(const auto p=capacity_problem(b,unsigned(id)); !p.empty()) { bubble(peer,s,p); return; }
        if(const auto p=storage_problem(s,index,unsigned(id),count); !p.empty()) { bubble(peer,s,p); return; }
        auto* st=stack_of(b,unsigned(id));
        const long long room_left=(long long)game().max_stack(uint16_t(id))-(st?st->second:0);
        count=std::min(count,room_left);
        if(count<=0) { bubble(peer,s,"You can't store any more `2"+name+"`` in there!"); return; }
        if(!s.inventory.remove(uint16_t(id),unsigned(count))) return;
        if(st) st->second+=unsigned(count); else b.stacks.push_back({uint16_t(id),unsigned(count)});
        send_inventory(peer,s);
        social::publish(index);
        bubble(peer,s,"Stored `w"+std::to_string(count)+" "+name+"`` in the "+box_name+".");
        show(peer,storage_script(s,index));
        return;
    }
    if(button=="do_take") {
        if(count>200 || count<1) return;
        auto* st=stack_of(b,unsigned(id));
        if(!st) { bubble(peer,s,"You couldn't pick those up!"); return; }
        const auto held=s.inventory.quantity(uint16_t(id));
        const auto max=game().max_stack(uint16_t(id));
        if(held>=max) { bubble(peer,s,"You can't hold any more of those!"); return; }
        count=std::min<long long>({count,(long long)st->second,(long long)(max-held)});
        if(count<=0 || !s.inventory.add(uint16_t(id),unsigned(count))) { bubble(peer,s,"You don't have room to carry those!"); return; }
        st->second-=unsigned(count);
        if(!st->second) b.stacks.erase(b.stacks.begin()+(st-b.stacks.data()));
        send_inventory(peer,s);
        social::publish(index);
        bubble(peer,s,"Removed `w"+std::to_string(count)+" "+name+"`` from the "+box_name+".");
        show(peer,storage_script(s,index));
        return;
    }
    if(button.rfind("itm",0)==0) {
        long long slot=0;
        if(!integer(button.substr(3),slot) || slot<1 || size_t(slot)>b.stacks.size()) return;
        const auto& [item,stored]=b.stacks[size_t(slot-1)];
        show(peer,storage_header(index)+"add_textbox|You have `w"+std::to_string(stored)+" "+item_name(item)+"`` stored.|left|\n"
            "add_textbox|Withdraw how many?|left|\nembed_data|itemid|"+std::to_string(item)+"\nadd_text_input|itemcount||"
            +std::to_string(stored)+"|3|\nadd_button|do_take|Remove Items|noflags|0|0|\nadd_button|cancel|Back|noflags|0|0|\nend_dialog|storage|Exit||\n");
        return;
    }
    if(button=="cancel") { show(peer,storage_script(s,index)); return; }
    if(!f.count("itemid")) return;
    if(const auto p=capacity_problem(b,unsigned(id)); !p.empty()) { bubble(peer,s,p); return; }
    if(const auto p=storage_problem(s,index,unsigned(id),1); !p.empty()) { bubble(peer,s,p); return; }
    const auto* st=stack_of(b,unsigned(id));
    const unsigned stored=st?st->second:0;
    const auto owned=s.inventory.quantity(uint16_t(id));
    auto script=storage_header(index)+"add_textbox|You have "+std::to_string(owned)+" "+name+". How many to store?|left|\n";
    if(stored) script+="add_textbox|(The box already contains "+std::to_string(stored)+".)|left|\n";
    script+="embed_data|itemid|"+std::to_string(id)+"\nadd_text_input|itemcount||"+std::to_string(std::min<long long>(owned,200-(long long)stored))
        +"|3|\nadd_button|do_add|Store Items|noflags|0|0|\nend_dialog|storage|Cancel||\n";
    show(peer,script);
}

// --- Birth Certificate: OnRequestNameChangeDialog @00614120, HandleNameChange @0061a800 ------------
inline const char* name_change_text="add_smalltext|This will change your GrowID `4permanently``.  You can't change it again for 30 days.<CR>Your `wBirth Certificate`` will be consumed if you click `5Change It``.<CR>";
inline std::string name_change_script(const std::string& error) {
    std::string script="set_default_color|`o\nadd_label_with_icon|big|`wChange your GrowID``|left|1280|\n";
    if(!error.empty()) script+="add_textbox|`4"+error+"``|left|\n";
    return script+name_change_text+"Choose an appropriate name or `6we will change it for you!``|left|\n"
        "add_textbox|Enter your new name:|left|\nadd_text_input|name_box|||32|\nadd_spacer|small|\nend_dialog|name_change|Cancel|Change it!|\n";
}
// The rename itself uses OnGrowIDRequest @52a530 checks; IsNameAllowed and the swear
// filter lists were not recovered.
inline std::string name_problem(const std::string& name) {
    if(name.find(' ')!=std::string::npos) return "`4Oops!``  Your `$GrowID`` name can't have spaces in it.";
    if(name.find('`')!=std::string::npos) return "`4Oops!`` You can't use color codes in your `$GrowID``.";
    if(name.find_first_not_of("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789")!=std::string::npos)
        return "`4Oops!`` You can only use letters and numbers in your GrowID.";
    if(name.size()<3 || name.size()>12) return "`4Oops!``  Your `wGrowID`` must be between `$3`` and `$12`` characters long.";
    return "";
}
inline std::string taken_problem(const Session& s,const std::string& name) {
    if(grow_key(name)==grow_key(s.grow_id)) {
        if(name==s.grow_id) return "`4Oops!`` That's exactly the name you already have! Don't waste your Birth Certificate.";
        return ""; // a case-only change of your own name is allowed
    }
    MockAuthAccount ignored{};
    if(grow_accounts.count(grow_key(name)) || mock_auth_account_by_name(name,ignored))
        return "`4Oops!`` The name `w"+name+"`` is so cool someone else has already taken it.  Please choose a different name.";
    return "";
}
inline bool use_birth_certificate(ENetPeer* peer,Session& s) {
    if(s.grow_id.empty()) { bubble(peer,s,"You need a `$GrowID`` to change your `$GrowID``!"); return true; }
    if(auto at=renamed_at.find(s.user_id()); at!=renamed_at.end() && now_ms()<at->second+2592000000ull) {
        bubble(peer,s,"You can't change your `$GrowID`` again so soon!"); return true;
    }
    show(peer,name_change_script(""));
    return true;
}
inline void finish_name_change(ENetPeer* peer,Session& s,const Fields& f) {
    if(s.grow_id.empty()) { bubble(peer,s,"You need a `$GrowID`` to change your `$GrowID!``"); return; }
    long long okay=0; integer(value(f,"okay"),okay);
    auto name=value(f,"name_box");
    auto error=name_problem(name);
    if(!error.empty()) { show(peer,name_change_script(error)); return; }
    if(!s.inventory.quantity(birth_certificate)) { bubble(peer,s,"Your `wBirth Certificate`` has vanished!"); return; }
    if(const auto taken=taken_problem(s,name); !taken.empty()) { show(peer,name_change_script(taken)); return; }
    if(okay!=1) {
        show(peer,"set_default_color|`o\nadd_label_with_icon|big|`wChange your GrowID``|left|1280|\nadd_textbox|Are you absolutely sure you want to use up 1 `2Birth Certificate`` to permanently change your name to \"`9"
            +name+"``\"?|left|\n"+name_change_text+"Capitalization will be exactly as shown above.<CR>Choose an appropriate name or `6we will change it for you!``|left|\n"
            "embed_data|name_box|"+name+"\nembed_data|okay|1\nend_dialog|name_change|Cancel|Change it!|\n");
        return;
    }
    if(moderation::bits(s)&0x41) { show(peer,name_change_script("`4Oops!``  Cursed or muted people cannot change their `$GrowID``.")); return; }
    auto account=grow_accounts.find(grow_key(s.grow_id));
    // Private stand-in: the synthetic mock-auth accounts are fixed, so only GrowIDs made on
    // this server can be renamed.
    if(account==grow_accounts.end()) { show(peer,name_change_script("`4Oops!`` This server can't rename its built-in test accounts.")); return; }
    const auto old=s.name;
    auto renamed=account->second; renamed.name=name;
    grow_accounts.erase(account);
    grow_accounts.emplace(grow_key(name),renamed);
    s.inventory.remove(birth_certificate,1);
    send_inventory(peer,s);
    renamed_at[s.user_id()]=now_ms();
    moderation::add_note(side::key_of(s),"Use birthcert, used to be called "+old);
    s.grow_id=s.name=name;
    call(peer,{V::str("SetHasGrowID"),V::sint(1),V::str(name)});
    show(peer,"set_default_color|`o\nadd_label_with_icon|big|`wYour GrowID has changed!``|left|1280|\nadd_textbox|Your new `$GrowID`` is `w"+name
        +"``. Write it down, it will be required to log on from now on!|left|\nend_dialog|growid_apply|Continue||\n");
    for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED)
        call_target(other,s.id,{V::str("OnNameChanged"),V::str(s.name)});
    sfx(peer,"audio/piano_nice.wav");
    log("NAME_CHANGE "+old+" -> "+name);
}

// --- Change of Address: OnRequestWorldNameSwapDialog @0067df60, HandleWorldNameSwapDialog @0067e3e0 ---
inline std::string world_swap_script(const std::string& error) {
    std::string script="set_default_color|`o\nadd_label_with_icon|big|`wSwap World Names``|left|2580|\n";
    if(!error.empty()) script+="add_textbox|`4"+error+"``|left|\n";
    return script+"add_smalltext|This will swap the name of the world you are standing in with another world `4permanently``.  You must own both worlds, with a World Lock in place.<CR>Your `wChange of Address`` will be consumed if you click `5Swap 'Em``.|left|\n"
        "add_textbox|Enter the other world's name:|left|\nadd_text_input|name_box|||32|\nadd_spacer|small|\nend_dialog|world_swap|Cancel|Swap 'Em!|\n";
}
inline bool use_change_of_address(ENetPeer* peer,Session& s) {
    if(game().world_owner()!=std::optional<int32_t>(int32_t(s.user_id()))) {
        bubble(peer,s,"You can only change the name of a world that you own!"); return true;
    }
    if(moderation::world_bit(travel::world(),"nogo")) { bubble(peer,s,"Nope, this world is banned."); return true; }
    show(peer,world_swap_script(""));
    return true;
}
// AdminServer::SwapWorldNames @00504510.
inline std::string swap_worlds(const std::string& current,std::string other) {
    other=upper(other);
    const bool exists=worlds.rooms.count(other) || travel::population.count(other) || std::filesystem::exists(worlds.file(other));
    if(!exists || !travel::valid(other) || other=="TEST" || current=="TEST") return "World swap failed - "+other+" does not exist!";
    if(other==current) return "World swap failed - that's the world you're in!";
    if(!worlds.prepare(other)) return "World swap failed - "+other+" does not exist!";
    const auto mine=worlds.rooms.at(current).game.world_owner(), theirs=worlds.rooms.at(other).game.world_owner();
    if(!mine || mine!=theirs) return "World swap failed - you don't own both worlds!";
    std::string temp;
    for(unsigned n=0;n<1000 && temp.empty();++n) {
        const auto name="SWAP"+std::to_string(n)+"TEMP";
        if(!worlds.rooms.count(name) && !travel::population.count(name) && !std::filesystem::exists(worlds.file(name))) temp=name;
    }
    if(temp.empty()) return "World swap failed - "+other+" does not exist!";
    for(const auto& [from,to]:{std::pair{current,temp},{other,current},{temp,other}})
        if(const auto problem=moderation::rename_world(from,to); !problem.empty()) return "World swap failed - "+problem;
    log("WORLD SWAP: "+current+" and "+other);
    return "Ok, "+current+" and "+other+" have swapped names!";
}
inline void finish_world_swap(ENetPeer* peer,Session& s,const Fields& f) {
    if(s.world_name.empty()) return;
    if(!s.inventory.quantity(change_of_address)) { bubble(peer,s,"Your `wChange of Address`` has vanished!"); return; }
    if(game().world_owner()!=std::optional<int32_t>(int32_t(s.user_id()))) {
        bubble(peer,s,"You can only change the name of a world that you own!"); return;
    }
    const auto previous=travel::current;
    const auto result=swap_worlds(previous,value(f,"name_box"));
    worlds.select(s.world_name);
    if(result.rfind("Ok,",0)!=0) { show(peer,world_swap_script(result)); return; }
    bubble(peer,s,result);
    sfx(peer,"audio/piano_nice.wav");
    s.inventory.remove(change_of_address,1);
    send_inventory(peer,s);
    for(const auto& [other,player]:room().players) if(other->state==ENET_PEER_STATE_CONNECTED) {
        say(other,"This world has just been renamed to `5"+s.world_name+"`` by the owner! (Please join it again)");
        call(other,{V::str("OnAddNotification"),V::str("interface/large/jump_icon.rttex"),
            V::str("This world has just been renamed to `5"+s.world_name+"``!"),V::str("audio/gate_close.wav"),V::uint(0)});
    }
}

// --- races: StartRace @00519350, EndRace @0052d310 -----------------------------------
inline std::string race_time(uint64_t ms) {
    char text[32];
    std::snprintf(text,sizeof text,"%u:%02u.%02u",unsigned(ms/60000),unsigned(ms/1000%60),unsigned(ms/10%100));
    return text;
}
inline void reset_checkpoint(ENetPeer* peer,Session& s) {
    s.checkpoint=unsigned(game().main_door());
    call_target(peer,s.id,{V::str("SetRespawnPos"),V::uint(s.checkpoint)});
}
inline bool activate(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    if(x>=100 || y>=60 || s.respawn_at || !within_reach(s,int(x),int(y))) return false;
    const auto fg=game().foreground[y*100+x];
    if(fg==race_start) {
        if(races.count(s.id)) return true;
        races[s.id]={now_ms(),travel::world()};
        call_target(peer,s.id,{V::str("OnRaceStart")});
        world_sound("audio/race_start.wav");
        return true;
    }
    if(fg==race_end) {
        const auto race=races.find(s.id);
        if(race==races.end()) return true;
        const auto ms=now_ms()-race->second.start;
        races.erase(race);
        world_sound("audio/race_end.wav");
        world_say("`2"+s.name+" `0finished in`` "+race_time(ms)+"`o!````");
        call_target(peer,s.id,{V::str("OnRaceEnd"),V::uint(uint32_t(ms))});
        reset_checkpoint(peer,s);
        return true;
    }
    return false;
}

// --- punches and items used on tiles ---------------------------------------------------
// GameClient::PutOutFire @00565310.
inline void put_out_fire(ENetPeer* peer,Session& s,unsigned index) {
    game().set_fire(index,false);
    social::publish(index);
    room().dirty=true;
    const auto done=++fires_put_out[s.user_id()];
    if(done%100==0) {
        give(peer,s,combustible_box,1);
        say(peer,"I'm so good at fighting fires, I rescued this `2Highly Combustible Box``!");
    }
    gain_xp(peer,s,1);
}
// RandomFossilItem @005f23b0.
inline uint16_t fossil_prize(bool polished) {
    static constexpr gameplay::World::Weighted rows[]={{3940,820},{3942,200},{3946,400},{4236,100},{3948,200},{3950,200},{4126,10},{3944,10}};
    return polished?game().roll(rows+1,std::size(rows)-1):game().roll(rows,std::size(rows));
}
// GivingTreePunched @005f0a10 prize by decoration percent.
inline uint16_t giving_tree_prize(unsigned percent) {
    if(percent>=100) return 3216;
    static constexpr uint16_t by_tens[]={1360,3228,3234,3218,3240,3232,3254,3218,3236,3230,3252};
    return percent==0?1360:by_tens[percent/10+1];
}
inline bool punch(ENetPeer* peer,Session& s,unsigned index) {
    auto& g=game();
    const auto fg=g.foreground[index];
    const bool burning=tile_flags(index)&gameplay::World::fire;
    // HandleTileChangeRequest asm 5aff90: the hose only fights fire; other punches on fire fail.
    if(hand(s)==fire_hose) {
        if(burning) put_out_fire(peer,s,index); else reconcile(peer,s,index);
        return true;
    }
    if(burning && back(s)==falling_waters) put_out_fire(peer,s,index);
    else if(burning) { reconcile(peer,s,index); return true; }
    if(!fg) return false;
    const auto action=item_action(fg);
    if(fg==vip_item && !g.actual_owner(index,int32_t(s.user_id()))) {        // asm 5b239d
        bubble(peer,s,"Only the owner can smash a VIP Entrance!");
        g.damage.erase(index); reconcile(peer,s,index); return true;
    }
    if(action==97 && has_contents(index)) {                                  // HandleTileChangeRequest
        bubble(peer,s,"Empty the box before breaking it!"); reconcile(peer,s,index); return true;
    }
    if(action==90) {                                                         // asm 5b1e7d -> 5b460b
        if(!(tile_flags(index)&0x40)) {
            if(hand(s)==rock_hammer && g.random_range(0,100)<=4) {
                g.fixture_tiles[index].flags|=0x40; social::publish(index); room().dirty=true;
                bubble(peer,s,"`2I unearthed a Fossil!`` I better be careful getting it out...");
                sfx(peer,"audio/switch2.wav");
                return true;
            }
            return false;
        }
        if(hand(s)==rock_chisel) return false;
        const auto rock=gameplay::World::rock_of(fg);
        if(!rock) return false;
        g.foreground[index]=rock; g.damage.erase(index);
        g.set_fire(index,false); g.fixture_tiles[index].flags&=uint16_t(~0x40);
        if(!g.fixture_tiles[index].flags && !g.fixture_tiles[index].parent && g.fixture_tiles[index].extra.empty()) g.fixture_tiles.erase(index);
        social::publish(index); room().dirty=true;
        bubble(peer,s,"`4I smashed a Fossil!``");
        return true;
    }
    if(fg==prep_station && (tile_flags(index)&0x40)) {                       // asm 5b64d1
        if(g.timed_value(index,now_ms())) {
            bubble(peer,s,"There's a fossil being prepared in there. You'll have to wait to break this or you'd lose the fossil!");
            reconcile(peer,s,index); return true;
        }
        const auto prize=fossil_prize(tile_flags(index)&0x200);
        gain_xp(peer,s,10);
        give(peer,s,prize,1);
        say(peer,"The fossil turned out to be "+article_of(item_name(prize))+" `2"+item_name(prize)+"``!");
        sfx(peer,"audio/bubble_boil.wav");
        g.fixture_tiles[index].flags&=uint16_t(~0x240);
        social::publish(index); room().dirty=true;
        return true;
    }
    if(fg==giving_tree) {                                                    // asm 5b1f53
        auto* e=extra(index,28);
        if(!e || e->size()!=7 || ((*e)[1]&1) || g.timed_value(index,now_ms())<giving_tree_seconds) return false;
        // The GROWCH world-balancer refusal is not implemented (no balancer here).
        const auto prize=giving_tree_prize((*e)[6]);
        give(peer,s,prize,1);
        bubble(peer,s,"I found a `2"+item_name(prize)+"`` under the tree!");
        if(holidays::legacy!=9) (*e)[1]|=1;                                  // gifts only once outside Winterfest
        (*e)[6]=0; g.set_timed(index,0,now_ms());
        social::publish(index); room().dirty=true;
        return true;
    }
    return false;
}
// Items used on a tile (OnUseConsumableItem branches).
inline bool use_item(ENetPeer* peer,Session& s,unsigned tool,unsigned index) {
    auto& g=game();
    const auto fg=g.foreground[index];
    if(tool==birth_certificate) return use_birth_certificate(peer,s);
    if(tool==change_of_address) return use_change_of_address(peer,s);
    if(tool==decorations) {                                                  // asm 5c5374
        auto* e=extra(index,28);
        if(fg!=giving_tree || !e || e->size()!=7) bubble(peer,s,"`4Can't waste decorations on a non-Giving Tree!``");
        else if(!g.can_edit(index,int32_t(s.user_id()))) bubble(peer,s,"`4Decorate your own tree!``");
        else if((*e)[6]>99) bubble(peer,s,"`4You can't get any more decorated than this!``");
        else if(!((*e)[1]&1) && g.timed_value(index,now_ms())>=giving_tree_seconds)
            bubble(peer,s,"`4There's a gift! Why are you wasting your time decorating!?``");
        else if(s.inventory.remove(decorations,1)) {
            ++(*e)[6]; social::publish(index); room().dirty=true;
        }
        send_inventory(peer,s);
        return true;
    }
    if(tool==fossil_brush) {
        for(auto& [uid,d]:g.drops) {
            if(gameplay::World::object_tile(d)!=index || d.item!=fossil || d.amount!=1 || !g.fresh_fossils.count(uid)) continue;
            if(!s.inventory.remove(fossil_brush,1)) return true;
            d.item=polished_fossil; g.fresh_fossils.erase(uid);
            auto b=wire::update(14,{},-3,int32_t(polished_fossil)); wire::put32(b,12,uid);
            wire::put_float(b,20,1.f); wire::put_float(b,28,d.x); wire::put_float(b,32,d.y);
            broadcast({b});
            bubble(peer,s,"You polished the `2Fossil``, using up 1 `2Fossil Brush``.");
            send_inventory(peer,s); room().dirty=true;
            return true;
        }
        bubble(peer,s,item_action(fg)==90?"You need to extract the fossil before you can brush it! But don't pick it up!"
                                         :"You can only brush Fossils that have never been picked up!");
        send_inventory(peer,s);
        return true;
    }
    if(tool==fossil || tool==polished_fossil) {
        if(fg!=prep_station) bubble(peer,s,"This fossil needs preparation!");
        else if(tile_flags(index)&0x40) bubble(peer,s,"That station is in use!");
        else if(!g.can_edit(index,int32_t(s.user_id()))) bubble(peer,s,"That's not your prep station!");
        else if(s.inventory.remove(uint16_t(tool),1)) {
            g.fixture_tiles[index].flags|=uint16_t(0x40|(tool==polished_fossil?0x200:0));
            g.set_timed(index,uint32_t(g.random_range(3600,86400)),now_ms());
            social::publish(index); room().dirty=true;
        }
        send_inventory(peer,s);
        return true;
    }
    return false;
}
// Subtype 3 hook, before the side systems and the generic edit path.
inline bool tile(ENetPeer* peer,Session& s,uint32_t tool,uint32_t x,uint32_t y) {
    if(x>=100 || y>=60 || s.respawn_at || tool>65535) return false;
    const auto index=unsigned(y*100+x);
    auto& g=game();
    const auto fg=g.foreground[index];
    const auto action=item_action(fg);
    if(tool==32) {
        if(!lock_reach(s,int(x),int(y)) || g.lock_at(index)) return false;
        if(action==84) { if(const auto v=vip(index)) show(peer,vip_script(s,index,*v)); return true; }
        if(action==50) { show(peer,camera_script(s,index)); return true; }
        if(action==81 || action==89) {
            if(g.can_edit(index,int32_t(s.user_id())) || moderation::is_mod(s)) show(peer,weather_script(index));
            return true;
        }
        if(action==97) return open_storage(peer,s,index);
        return false;
    }
    if(!within_reach(s,int(x),int(y))) return false;
    if(tool==18) return punch(peer,s,index);
    if(!s.inventory.quantity(uint16_t(tool))) return false;
    if(use_item(peer,s,tool,index)) return true;
    // Placements that bypass World::edit (social::tile_tool) still get the reference refusals.
    if(!fg && (tool==226 || tool==1276 || tool==1278 || tool==4884)) {
        if(const auto problem=g.placement_problem(index,uint16_t(tool),int32_t(s.user_id())); !problem.empty()) {
            bubble(peer,s,problem); reconcile(peer,s,index); return true;
        }
    }
    if(!fg && item_action(tool)==46 && std::count(g.foreground.begin(),g.foreground.end(),uint16_t(1240))>=heart_monitor_max) {
        bubble(peer,s,"``Due to wiring concerns, you can only place 32 Heart Monitors in a world.");
        reconcile(peer,s,index); return true;
    }
    return false;
}
// After World::edit / collect: sounds, bubbles, weather, destroyed tiles, world locks.
inline void after_edit(ENetPeer* peer,Session& s,const gameplay::Result& r) {
    for(const auto& file:r.sounds) world_sound(file);
    for(const auto& text:r.bubbles) bubble(peer,s,text);
    if(r.weather_changed) send_weather();
    if(r.picked_item) record(s,2,r.picked_item,r.picked_amount);
    if(r.broken_index>=0) {
        const auto index=unsigned(r.broken_index);
        // GameWorld::CheckpointDestroyed @00589c00: holders go back to the main door; the
        // index sent is the destroyed checkpoint's, as in the reference.
        if(item_action(r.broken)==27) for(const auto& [other,player]:room().players)
            if(player->checkpoint==index) {
                player->checkpoint=unsigned(game().main_door());
                call_target(other,player->id,{V::str("SetRespawnPos"),V::uint(index)});
            }
        if(auto w=storage.find(travel::world()); w!=storage.end()) w->second.erase(index);
        if(auto w=cameras.find(travel::world()); w!=cameras.end()) w->second.erase(index);
    }
    if(r.event.rfind("PLACE world lock",0)==0) if(const auto owner=game().world_owner()) reset_vip_doors(*owner);
    refresh_jammed();
}
inline bool reply(ENetPeer* peer,Session& s,const Fields& f) {
    const auto name=value(f,"dialog_name");
    if(name=="vip_edit") { finish_vip(peer,s,f); return true; }
    if(name=="camera_edit") { finish_camera(peer,s,f); return true; }
    if(name=="weatherspcl") { finish_weather(peer,s,f); return true; }
    if(name=="storage") { finish_storage(peer,s,f); return true; }
    if(name=="name_change") { finish_name_change(peer,s,f); return true; }
    if(name=="world_swap") { finish_world_swap(peer,s,f); return true; }
    return false;
}
// GameWorld::AttemptToAddFossil @0058bc00: one rock in a random loaded world becomes a fossil.
inline void add_fossil(const std::string& world) {
    const auto previous=travel::current;
    worlds.select(world);
    std::vector<unsigned> rocks;
    for(unsigned i=0;i<game().foreground.size();++i) if(gameplay::World::fossil_of(game().foreground[i])) rocks.push_back(i);
    if(!rocks.empty()) {
        const auto pick=rocks[size_t(game().random(int(rocks.size())))];
        game().foreground[pick]=gameplay::World::fossil_of(game().foreground[pick]);
        game().damage.erase(pick);
        social::publish(pick); room().dirty=true;
        log("FOSSIL added in "+world+" tile="+std::to_string(pick));
    }
    if(previous.empty() || worlds.rooms.count(previous)) worlds.select(previous);
}
inline void tick(uint64_t now) {
    if(now>=next_second) {
        next_second=now+1000;
        refresh_monitors_everywhere();
        // OnDeathSpike and EnterLocalWorld cancel a race silently.
        for(auto it=races.begin();it!=races.end();) {
            Session* racer=nullptr;
            for(auto& [name,other]:worlds.rooms) for(auto& [peer,player]:other.players) if(player->id==it->first) racer=player;
            if(!racer || racer->respawn_at || racer->world_name!=it->second.world) it=races.erase(it); else ++it;
        }
    }
    if(now>=next_commit) {
        next_commit=now+60000;
        for(auto& [name,other]:worlds.rooms) other.game.commit_timed(now);
    }
    // GameServer::UpdateWorlds @4f3500 (asm 4f3607).
    if(!next_fossil) next_fossil=now+fossil_ms;
    else if(now>=next_fossil) {
        next_fossil=now+fossil_ms;
        if(worlds.rooms.size()>=fossil_min_worlds) {
            static std::mt19937 rng{std::random_device{}()};
            auto it=worlds.rooms.begin();
            std::advance(it,long(rng()%worlds.rooms.size()));
            add_fossil(it->first);
        }
    }
}
} // namespace families
// Session hooks declared in session.hpp.
static void families_on_enter(ENetPeer*,Session& s) { families::races.erase(s.id); families::record(s,0); families::refresh_jammed(); }
static void families_on_leave(ENetPeer*,Session& s) { families::record(s,1); }
static void families_camera_drop(const Session& s,unsigned item,unsigned count) { families::record(s,3,uint16_t(item),count); }
