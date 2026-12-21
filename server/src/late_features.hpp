// SPDX-License-Identifier: MIT
#pragma once
// Late player features: Super Duper Broadcast, achievement list and Achievement Block,
// Player Profile, World Rankings, "got punched", daily maintenance and the achievement
// credits of rules that live in other headers.
namespace features {
using namespace seasonal;
using Fields=std::map<std::string,std::string>;
constexpr uint16_t growtoken=1486, achievement_block=982, crystal_gate=2274;
constexpr uint8_t achievement_extra=10, no_achievement=0x7f;

// ---- Super Duper Broadcast ----
using late::sdb_cost;             // --sdb-cost
constexpr int sdb_clicks=90;      // config: visitors through one box
inline int clicks=0;
inline bool hidden_world() { return session_rules::jammer_active(226); }
inline int cost(const Session& s) { return moderation::is_smod(s)?0:sdb_cost; }
inline std::string too_poor(int n) { return ">> You don't have `$"+std::to_string(n)+" Growtokens``, you can't Super Duper Broadcast!"; }
// InitiateSuperDuperBroadcast @0051b1d0, OnRequestSuperDuperBroadcastEdit @0064f110.
inline void sdb_open(ENetPeer* peer,Session& s) {
    const auto now=side::now_ms();
    if(!sdb_cost && !moderation::is_smod(s)) {
        say(peer,"`6>> `4Oops: ``The super duper broadcast has been disabled for now, either because it was causing lag or just too dang annoying.  Try again later."); return;
    }
    if(playmod_api::active(side::key_of(s),playmod_api::duct_tape,now)) { say(peer,">> You're `4currently silenced``, no one can hear you."); return; }
    if(playmod_api::active(side::key_of(s),playmod_api::curse,now)) { say(peer,">> You're `4currently cursed``, no one can hear you."); return; }
    if(int(s.inventory.quantity(growtoken))<cost(s)) { say(peer,too_poor(cost(s))); return; }
    social::dialog(peer,"set_default_color|`o\nadd_label_with_icon|big|`2Super Duper Broadcast``|left|"+std::to_string(growtoken)+"|\nadd_spacer|small|\n"
        "add_textbox|Super Duper Broadcasts pop up a box with your message on every player's screen. The box even includes a button to visit your world! It costs `$"
        +std::to_string(cost(s))+" Growtokens to send.|left|\nadd_spacer|small|\nadd_smalltext|Enter up to 3 lines of text!|left|\n"
        "add_text_input|line1|||128|\nadd_text_input|line2|||128|\nadd_text_input|line3|||128|\n"
        +(hidden_world()?"add_smalltext|`5WARNING: You are broadcasting from a JAMMED world, so people will be given your message, but no button to come to you.``|left|\n":"")
        +"add_spacer|small|\nend_dialog|superduperbc|Cancel|Send|\n");
}
// StripDangerousFromChat: no control bytes or dialog separators; 128 characters.
inline std::string line_of(const Fields& f,const char* name) {
    std::string out;
    for(unsigned char c:field(f,name)) if(c>=32 && c!=127 && c!='|' && out.size()<128) out+=char(c);
    return out;
}
// HandleSuperDuperBroadcastEdit @0063fa70, SendSuperDuperBroadcast @0054d510 and @004f4830.
inline void sdb_send(ENetPeer* peer,Session& s,const Fields& f) {
    if(!sdb_cost && !moderation::is_smod(s)) return;
    const auto now=side::now_ms(); // checked again: the dialog may be old [S]
    if(playmod_api::active(side::key_of(s),playmod_api::duct_tape,now) || playmod_api::active(side::key_of(s),playmod_api::curse,now)) return;
    const bool jammed=hidden_world();
    const auto world=travel::world();
    const auto text=s.name+"\n"+(jammed?std::string("`5JAMMED``"):world)+"\n"+line_of(f,"line1")+"\n"+line_of(f,"line2")+"\n"+line_of(f,"line3");
    if(moderation::world_bit(world,"nogo") && !moderation::is_mod(s)) { say(peer,">> You are not allowed to broadcast or SB from this location."); return; }
    const int price=cost(s);
    if(int(s.inventory.quantity(growtoken))<price) { say(peer,too_poor(price)); return; }
    if(price) { s.inventory.remove(growtoken,unsigned(price)); side::send_inventory(peer,s); }
    const auto all=side::online();
    say(peer,">> Super Duper Broadcast sent to all `5"+std::to_string(all.size())+"`` players online.  Used `$"+std::to_string(price)+" Growtokens``. (`$"
        +std::to_string(s.inventory.quantity(growtoken))+"`` left)``");
    clicks=0;
    for(const auto& o:all) {
        if(o.s->ignored.count(s.id)) continue;
        // Third value: the world's number for /go. This server knows worlds by name, so 1 or 0 [S].
        call(o.peer,{V::str("OnSDBroadcast"),V::str(text),V::str(""),V::sint(jammed?0:1)});
        side::sfx(o.peer,"audio/bird3.wav",0);
        if(!jammed) session_rules::social_state[o.s->user_id()].broadcast_world=world;
    }
    log("SDB from "+printable(s.name)+" in "+world);
    side::sfx(peer,"audio/page_turn.wav",0);
}
// HandleSuperDuperBroadcastDialog @00640ae0: the button of the box.
inline void sdb_visit(ENetPeer* peer,Session& s,const Fields& f) {
    auto name=social::upper(field(f,"worldname"));
    while(!name.empty() && uint8_t(name.back())<=32) name.pop_back();
    if(name.empty() || !social::valid_code(name)) return;
    if(name==travel::world()) { side::bubble(peer,s.id,"You're already there!"); return; }
    if(clicks>=sdb_clicks) { side::bubble(peer,s.id,"The world `2"+name+"`` is too full to enter! Try again later!"); return; }
    ++clicks;
    side::sfx(peer,"audio/object_spawn.wav",0);
    transfer(peer,s,name,"");
}

// ---- achievements ----
inline bool has(const Session& s,int id) { return id>=0 && s.progress.achievements.at(size_t(id))==achievements::earned; }
// OnRequestAchievementList @0061f4d0: by tier, first what is next, then what is done.
inline std::string achievement_list(const Session& s) {
    std::string out="set_default_color|`o\nadd_label_with_icon|small|"+safe_name(s.name)+"'s Achievements|left|"+std::to_string(achievement_block)+"|\nadd_spacer|small|\n";
    for(const bool done:{false,true}) for(int tier=0;tier<4;++tier) for(const auto& a:store_data::achievements) {
        if(a.tier!=tier || has(s,a.id)!=done || (!done && a.previous>=0 && !has(s,a.previous))) continue;
        const auto value=std::max<int64_t>(0,s.progress.achievements.at(a.id));
        const auto text=done?std::string("Earned for ")+a.description:a.goal<2?std::string("Not achieved!"):"Progress: "+std::to_string(value*100/a.goal)+"%";
        out+=std::string("add_achieve|")+a.name+"|"+text+"|left|"+std::to_string(done?a.id:no_achievement)+"|\n";
    }
    return out+"add_spacer|small|\nend_dialog|alist||Back|\n";
}
// OnRequestDialogAchievementEdit @006224f0 and HandleAchieveReply @00612250.
inline bool may_etch(const Session& s) {
    const auto owner=room().game.world_owner();
    return (owner && *owner==int32_t(s.user_id())) || moderation::is_mod(s);
}
inline void block_dialog(ENetPeer* peer,Session& s,int x,int y) {
    if(!may_etch(s)) { side::bubble(peer,s.id,"An `5Achievement Block`` can only be etched by the owner of this world. (Requires `5World Lock``)"); return; }
    std::string out="set_default_color|`o\nadd_label_with_icon|big|`w"+side::item_name(achievement_block)+"``|left|"+std::to_string(achievement_block)
        +"|\nadd_textbox|Which design do you want to etch into the block? (Tap the icon)|left|\n";
    bool any=false;
    for(const auto& a:store_data::achievements) if(has(s,a.id)) {
        any=true;
        out+=std::string("add_achieve_button|")+a.name+"|Earned for "+a.description+"|left|"+std::to_string(a.id)+"|\n";
    }
    if(!any) out+="add_spacer|small|\nadd_textbox|(`4Oops, you haven't earned any achievements yet, come back later!``)|left|\n";
    social::dialog(peer,out+"embed_data|tilex|"+std::to_string(x)+"\nembed_data|tiley|"+std::to_string(y)+"\nend_dialog|achieve_reply|Cancel|Clear It|\n");
}
inline void etch(ENetPeer* peer,Session& s,const Fields& f) {
    const auto x=field(f,"tilex"), y=field(f,"tiley"), button=field(f,"buttonClicked");
    if(!side::digits(x,2) || !side::digits(y,2) || std::stoi(y)>=60) return;
    const auto tile=size_t(std::stoi(y)*100+std::stoi(x));
    auto& g=room().game;
    if(g.foreground[tile]!=achievement_block) { side::bubble(peer,s.id,"I was looking at something but now it's gone.  Magic is real!"); return; }
    if(!may_etch(s)) { side::bubble(peer,s.id,"Only the owner of the `$World Lock`` can etch these blocks."); return; }
    int id=no_achievement;
    if(!button.empty()) {
        if(!side::digits(button,2) || !has(s,std::stoi(button))) return;
        id=std::stoi(button);
    }
    auto& t=g.fixture_tiles[tile];
    t.extra={achievement_extra,uint8_t(id)}; t.flags|=1;
    consumable_items::publish(tile);
    room().dirty=true;
    side::bubble(peer,s.id,id==no_achievement?"`5Achievement Block`` cleared.":"Block etched.");
}
// ToggleClothing @005667d0: the vampire and Cupid costumes.
inline void costumes(ENetPeer*,Session& s) {
    const auto& c=s.clothing;
    if(c[4]==0x492 && c[6]==0x48e && c[1]==0x494 && (c[7]==0x490 || c[7]==0x4ce)) credit(s,48,1,true);
    if((c[6]==0x16a || c[6]==0x5b4) && (c[5]==0x16e || c[5]==0x5b8) && (c[2]==0x16c || c[2]==0x5b6) && playmod_manager::has(s,9)) credit(s,58,1,true);
}
// RetroactiveCheck @00882990. The account's age counts from its first day on this server [S].
inline void retroactive(ENetPeer* peer,Session& s) {
    const int64_t today=side::wall_day();
    if(!stat(s,first_day)) set_stat(s,first_day,uint32_t(today));
    const int age=int(today-int64_t(stat(s,first_day))), level=int(s.level);
    credit(s,56,age,true);
    if(level>=50) {
        credit(s,84,age,true);
        const auto hours=stat(s,play_seconds)/3600;
        if(is(anniversary) && age>1094 && stat(s,play_seconds)>360000 && !stat(s,anniversary_gift) && s.inventory.add(4374,1)) {
            set_stat(s,anniversary_gift,1);
            side::send_inventory(peer,s);
            side::bubble(peer,s.id,"For joining us on our Fourth Anniversary, playing for "+std::to_string(hours)+" hours over the last "+std::to_string(age)
                +" days, and reaching Level "+std::to_string(level)+", we think you've really earned a `2Party Fowl``!");
            fx(0xc6,s.x+10,s.y+15);
        }
    } else credit(s,84,std::min(729,std::min(age,730)*level/50),true);
    achievements::record(peer,s,achievements::level,level);
    achievements::record(peer,s,achievements::backpack,s.inventory.slots);
    achievements::record(peer,s,achievements::gem_balance,s.mock_gems);
    achievements::record(peer,s,achievements::gems_spent,int64_t(s.progress.gems_spent));
    // Growtopian Of The Year: every holiday achievement.
    bool all=true;
    for(int id:{45,46,47,48,52,53,54,55,57,58,59,60,61,62,63,64,65,66}) all=all && has(s,id);
    if(all) credit(s,70,1,true);
}
// DailyBonus::EarnDailyBonus @008c0950 during the Anniversary.
inline void bonus(Session& s,std::vector<std::string>& lines) {
    if(is(anniversary) && s.inventory.add(4376,1))
        lines.push_back("`5Anniversary Bonus: Celebrate our 4th Anniversary with a "+side::item_name(4376)+" for every Daily Bonus you complete!``");
}

// ---- daily maintenance: DoPlayerDailyMaintIfNeeded @0052b250 ----
// GetTokensForWorldRatings @007d5e30: is one of the player's worlds in a top ten?
inline bool top_ten_world(int32_t user) {
    for(int c=0;c<ratings::category_count;++c) {
        const auto list=ratings::top(c,side::wall_seconds());
        for(size_t i=0;i<list.size() && i<10;++i) if(ratings::worlds_info[list[i].first].owner==user) return true;
    }
    return false;
}
inline void maintenance(ENetPeer* peer,Session& s) {
    const auto today=uint32_t(side::wall_day()), last=stat(s,maintenance_day);
    if(last==today) return;
    set_stat(s,maintenance_day,today);
    const auto played=stat(s,played_today);
    set_stat(s,played_today,0);
    if(!is(pineapple) || today-last>=20) { set_stat(s,pineapples_today,0); set_stat(s,pineapples_now,0); }
    set_stat(s,blarney,0); // HolidayDailyPlayerMaint @005ebef0
    if(top_ten_world(int32_t(s.user_id()))) quests::epic(peer,s,8);
    if(!moderation::is_mod(s) && !moderation::is_smod(s)) return;
    if(played<0xa8d) { say(peer,"`4Oops.  ``Sorry, you didn't do enough modding yesterday to earn a mod appreciation bonus!"); return; }
    say(peer,"Your mod appreciation bonus (feel free keep, trade, or use for prizes) for today is:``");
    const int roll=side::random(6);
    if(roll>2) { const auto n=unsigned(side::random_range(400,700)); side::add_gems(peer,s,n); say(peer,std::to_string(n)+" Gems"); }
    else { const uint16_t gift=roll==0?0x114:roll==1?0x112:0x198; side::give(peer,s,gift,1); say(peer,side::item_name(gift)); }
}
inline void on_enter(ENetPeer* peer,Session& s) {
    auto& info=ratings::worlds_info[travel::world()];
    const auto owner=room().game.world_owner();
    info.owner=owner.value_or(0);
    // GameWorld::AddClient @005a9f00, event 10: the owner of a world ranked today.
    if(owner && *owner==int32_t(s.user_id())) {
        std::set<std::string> excluded;
        for(const auto& [name,bits]:moderation::world_bits) if(bits.count("norank")) excluded.insert(name);
        if(!excluded.count(travel::world())) {
            const auto rank=ratings::rank(travel::world(),&ratings::WorldInfo::today,excluded,side::wall_day());
            if(rank==1) credit(s,36,1,true);
            if(rank && rank<=100) credit(s,35,1,true);
            if(rank && rank<=1000) credit(s,34,1,true);
        }
    }
    retroactive(peer,s);
    maintenance(peer,s);
}
inline void second(ENetPeer* peer,Session& s) {
    set_stat(s,play_seconds,stat(s,play_seconds)+1);
    set_stat(s,played_today,stat(s,played_today)+1);
    maintenance(peer,s); // midnight while online
}

// ---- World Rankings ----
// ShowTopWorldsEntrance @006133c0.
inline void rankings(ENetPeer* peer) {
    social::dialog(peer,"set_default_color|`o\nadd_label_with_icon|big|`wWorld Rankings``|left|394|\nadd_spacer|small|\n"
        "add_textbox|`oWorld Rankings are based on unique daily visitors.  Where do your worlds stack up?``|left|\n"
        "add_button|toprated|`8Top Rated Worlds``|noflags|0|0|\nadd_button|today|`8Top worlds today``|noflags|0|0|\n"
        "add_button|yesterday|`5Top worlds yesterday``|noflags|0|0|\nadd_button|total|`wTop worlds overall``|noflags|0|0|\n"
        "add_button|wotd|`$World of the Day winners``|noflags|0|0|\nadd_button|votw|`$Video of the Week winners``|noflags|0|0|\n"
        "add_button||Close|noflags|0|0|\nend_dialog|ranking|||\n");
}
// ShowTopWorlds @006211a0: 0 total, 1 yesterday, 2 today, 3 World of the Day; 20 a page.
// World of the Day belongs to another system, so its list stays empty here.
inline std::string top_worlds(int kind,int start) {
    static const char* titles[]={"`wTop Worlds Of All Time","`5Top Worlds Of Yesterday","`8Top Worlds Of Today","`$World Of The Day Winners"};
    std::vector<std::pair<unsigned,std::string>> list;
    if(kind<3) for(auto& [name,w]:ratings::worlds_info) {
        ratings::roll(w,side::wall_day());
        const auto n=kind==0?w.total:kind==1?w.yesterday:w.today;
        if(n && !moderation::world_bit(name,"norank") && !travel::jammed.count(name)) list.emplace_back(n,name);
    }
    std::sort(list.begin(),list.end(),[](const auto& a,const auto& b) { return a.first>b.first || (a.first==b.first && a.second<b.second); });
    if(list.size()>ratings::max_rankings) list.resize(ratings::max_rankings);
    std::string out=std::string("set_default_color|`o\nadd_label_with_icon|big|")+titles[kind]+"``|left|394|\nadd_spacer|small|\n";
    int shown=0;
    for(int i=start;i<start+20 && i<int(list.size());++i,++shown) {
        const auto& name=list[size_t(i)].second;
        out+="add_url_button||`w#"+std::to_string(i+1)+"`` "+name;
        if(const auto owner=ratings::worlds_info[name].owner) out+=" by `#"+lock_access::user_name(owner)+"``";
        out+="|noflags|OPENWORLD|"+name+"|0|0|\n";
    }
    out+="embed_data|starting|"+std::to_string(start)+"\nembed_data|ranktype|"+std::to_string(kind)+"\n";
    if(start+shown>20) out+="add_button|prev|`5<Previous 20>|noflags|0|0|\n";
    if(shown==20) out+="add_button|next|`5<Next 20>|noflags|0|0|\n";
    return out+"add_button|back|Back|noflags|0|0|\nadd_button||Close|noflags|0|0|\nend_dialog|ranking|||\n";
}
// OnRequestTopRatingsDialog @006afd70; -1 = choose a category. Row format: the existing one of /top.
inline std::string top_rated(int category) {
    std::string out="set_default_color|`o\nembed_data|chosencat|"+std::to_string(category)+"\n";
    if(category<0) {
        out+="add_label_with_icon|big|`wTop Rated Worlds``|left|3802|\nadd_textbox|Select a category to view.|left|\n";
        for(int i=1;i<ratings::category_count;++i) out+="add_button|cat"+std::to_string(i)+"|"+ratings::categories[i]+"|noflags|0|0|\n";
        return out+"end_dialog|toprated|Nevermind||\n";
    }
    return out+"add_label_with_icon|big|`wTop 100 "+ratings::categories[category]+" Worlds``|left|3802|\n"
        +ratings::top_rows(category,side::wall_seconds())+"end_dialog|toprated|Nevermind|Back|\n";
}
// ShowVOTWs @0061e670. The winners were typed in by the operators; there are none here [S].
inline std::string videos() {
    return "set_default_color|`o\nadd_label_with_icon|big|`5Video Of The Week Winners``|left|394|\nadd_spacer|small|\nembed_data|starting|0|\n"
        "add_textbox|Growie Award-Winning videos, most recent first (0):|left|\nadd_spacer|small|\n"
        "add_button|back|Back|noflags|0|0|\nadd_button||Close|noflags|0|0|\nend_dialog|votwlist|||\n";
}
// HandleRankingButton @00622190, HandleTopRatingsDialog @006b7c10, HandleVOTWButton @0061eda0.
inline void ranking_button(ENetPeer* peer,const Fields& f) {
    const auto b=field(f,"buttonClicked"), start=field(f,"starting"), kind=field(f,"ranktype");
    if(b=="toprated") social::dialog(peer,top_rated(-1));
    else if(b=="total") social::dialog(peer,top_worlds(0,0));
    else if(b=="yesterday") social::dialog(peer,top_worlds(1,0));
    else if(b=="today") social::dialog(peer,top_worlds(2,0));
    else if(b=="wotd") social::dialog(peer,top_worlds(3,0));
    else if(b=="votw") social::dialog(peer,videos());
    else if(b=="back") rankings(peer);
    else if((b=="next" || b=="prev") && side::digits(start,4) && side::digits(kind,1) && std::stoi(kind)<4)
        social::dialog(peer,top_worlds(std::stoi(kind),std::max(0,std::stoi(start)+(b=="next"?20:-20))));
}
inline void rated_reply(ENetPeer* peer,const Fields& f) {
    const auto b=field(f,"buttonClicked");
    if(field(f,"chosencat")!="-1") { social::dialog(peer,top_rated(-1)); return; }
    const auto n=b.rfind("cat",0)==0?b.substr(3):std::string();
    if(side::digits(n,2) && std::stoi(n)>0 && std::stoi(n)<ratings::category_count) social::dialog(peer,top_rated(std::stoi(n)));
}

// ---- gazette and rules ----
// LoadNews @0048afd0 reads news.txt and rules.txt; here they belong in the --data folder.
// The operators' files are not available, so a short text stands in [S].
constexpr uint16_t gazette_item=5016;
inline std::string text_file(const char* name,const char* title) {
    std::ifstream in(worlds.root/name,std::ios::binary);
    std::string text((std::istreambuf_iterator<char>(in)),{});
    text.erase(std::remove(text.begin(),text.end(),'\r'),text.end());
    if(text.size()>16384) text.resize(16384);
    if(text.empty()) return std::string("set_default_color|`o\nadd_label_with_icon|big|`w")+title+"``|left|18|\nadd_spacer|small|\n"
        "add_textbox|This server has no "+name+".|left|\nadd_spacer|small|\n";
    if(text.back()!='\n') text+='\n';
    return text;
}
inline void news(ENetPeer* peer) { // OnRequestDailyNews @00617dc0, without the client update links
    social::dialog(peer,text_file("news.txt","The Growtopia Gazette")+"end_dialog|gazette||OK|\n");
}
inline void rules(ENetPeer* peer) { // OnRequestRules @00612bb0, without its web links
    social::dialog(peer,text_file("rules.txt","Rules")+"add_button|news|`wI accept these rules!``|noflags|0|0|\nend_dialog|generic|||\n");
}
inline std::set<uint32_t> read_news;
inline void first_news(ENetPeer* peer,const Session& s) { // OnJoinedALocalWorld @0051b900
    if(std::filesystem::exists(worlds.root/"news.txt") && read_news.insert(s.id).second) news(peer);
}

// ---- Got punched: GameWorld::HandlePunchRequest @005a7220 (game packet 0x17) ----
// The player who was hit reports the puncher's net id. The zombie and Balloon Warz parts
// belong to other systems.
inline bool gun(const Session& s) { for(uint16_t mod:{0x1c,0x16,0x23,0x30,0xac}) if(playmod_manager::has(s,mod)) return true; return false; }
inline void got_punched(ENetPeer* peer,Session& victim,uint32_t by) {
    Session* p=nullptr;
    for(const auto& [other,player]:room().players) if(player->id==by && player!=&victim) p=player;
    if(!p || victim.respawn_at) return;
    auto* puncher=playmod_manager::peer_of(*p);
    const auto& c=p->clothing;
    if(c[5]==0xa4c) {
        if(c[0]==0xa4e && c[4]==0xa50 && c[6]==0xa52) credit(*p,92,1,true); // the full Gorro outfit
        fx(0x84,victim.x+10,victim.y+15);
    }
    if(c[5]==0xb5c) fx(0x94,victim.x+10,victim.y+15);
    if(gun(*p) && std::count(std::begin(victim.clothing),std::end(victim.clothing),uint16_t(0x566))) {
        credit(*p,53,1,false);
        begin_death(victim,"shot in an Antler Hat");
    }
    // World event 2, Deathmatch: "Punch your friends and take their gems!"
    bool deathmatch=false;
    for(const auto& e:events::manager.active) deathmatch=deathmatch || (e.id==2 && e.world==travel::world());
    if(deathmatch && !victim.respawn_at) {
        if(room().game.foreground[size_t(side::tile_of(victim))]==6) side::bubble(puncher,p->id,"Can't hurt people on the white door!");
        else if(session_rules::damage(victim,3.f)) {
            const auto n=unsigned(side::random_range(2,5));
            if(n<=victim.mock_gems) {
                victim.mock_gems-=n;
                call(peer,{V::str("OnSetBux"),V::uint(victim.mock_gems)});
                side::add_gems(puncher,*p,n);
                say(puncher,"Found `$"+std::to_string(n)+"`` gems on `$"+safe_name(victim.name)+"``'s dead body!");
            }
            life_goals::earn(puncher,*p,1,1);
            begin_death(victim,"deathmatch");
        }
    }
    // Cloak of Falling Waters: the victim gets mod 0xcc.
    if(c[6]==0x1456 && !playmod_manager::has(victim,0xcc)) mod_of(victim,0x1456,0xcc);
}

// ---- chests: SpawnObjectFromDestroyedTile @0059d7e0, items of type 5 ----
// TreasureHoard @005f2210 and LockesMysteryBox @008d05c0. True = nothing else drops.
inline bool chest(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t block) {
    if(side::item_action(block)!=5) return false;
    uint16_t got=0;
    if(block==2478) {
        static const Choice rows[]={{0x9a8,10},{0x9a6,10},{0x9aa,10},{0x9a2,10},{0x9a4,10},{2,500},{0xeae,10}};
        got=pick(rows);
        if(got==2) { // GetRandomItem(-1,1,70): any item of rarity 1-70
            const auto count=int(std::min(g.item_rarity.size(),g.item_actions.size()));
            for(int n=0;n<10000;++n) {
                const auto id=uint16_t(side::random(count)&~1);
                const auto rarity=g.rarity_of(id);
                if(rarity<1 || rarity>70 || (g.item_flags[id]&(gameplay::World::dropless|gameplay::World::permanent))) continue;
                got=id; break;
            }
        }
    } else if(block==3604) {
        static const Choice rows[]={{112,200},{0xdf6,200},{0x33c,200},{0xe14,100},{0xdfe,100},{0x106,100},{0x33a,100},{0xafc,100},{0xe16,100},{0x7d2,1}};
        got=pick(rows);
        if(got==112) { g.spawn_gems(r,x,y,unsigned(side::random_range(50,200))); return true; }
        if(got==0xe16) deferred.push_back([](ENetPeer* peer,Session& s) { quests::epic(peer,s,14); });
    } else if(block==3608) { g.spawn_scattered(r,x,y,3610,unsigned(side::random(4)+1)); return true; }
    else { g.spawn_gems(r,x,y,unsigned(side::random(std::max(1,int(g.rarity_of(block))))+1)); return true; }
    g.spawn_scattered(r,x,y,got,1);
    return true;
}
// OnTryingToUseASeedOnSomething @005a5400: the Wizard's Staff over an Orange Block and five
// rows of Cliffside background, the Shifting Scroll over lava, then the pineapples.
inline uint16_t splice(gameplay::World& g,gameplay::Result& r,uint16_t a,uint16_t b,size_t tile,bool known) {
    const auto pair=[&](uint16_t x,uint16_t y) { return (a==x && b==y) || (a==y && b==x); };
    const auto at=[&](size_t rows) { return tile+rows*100<6000?tile+rows*100:size_t(5999); };
    if(pair(189,53) && g.foreground[at(1)]==172) {
        bool shaft=true;
        for(size_t i=2;i<7;++i) shaft=shaft && tile+i*100<6000 && g.background[at(i)]==1322;
        if(shaft) {
            deferred.push_back([](ENetPeer* peer,Session& s) { quests::epic(peer,s,5); });
            return 2867;
        }
    }
    if(known) return 0;
    if(pair(2035,3) && (g.foreground[at(1)]==4 || g.foreground[at(1)]==1630)) return 2917;
    return pineapples::splice(g,r,a,b,tile);
}

// ---- hooks ----
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t held,int x,int y) {
    if(x<0 || y<0 || x>=100 || y>=60 || (held!=18 && held!=32)) return false;
    // La Vida De La Fiesta: no call was found; playing the guitar = punching with it [I].
    if(held==18 && s.clothing[5]==0x622 && s.clothing[0]==0x2c6) credit(s,64,1,true);
    if(!within_reach(s,x,y)) return false;
    const auto tile=size_t(y*100+x);
    const auto fg=room().game.foreground[tile];
    if(fg==achievement_block && held==32) { block_dialog(peer,s,x,y); return true; }
    if(side::item_action(fg)==42) { // the World Rankings scoreboard, undamaged (ActivateSpecialTile @005a3fa0)
        const auto d=room().game.damage.find(tile);
        if(held==32 || d==room().game.damage.end() || d->second.expires<=side::now_ms()) rankings(peer);
        return held==32;
    }
    return false;
}
inline bool command(ENetPeer* peer,Session& s,const std::string& text) {
    const auto low=side::lower(text);
    if(low=="/sdb" || low.rfind("/sdb ",0)==0) { sdb_open(peer,s); return true; }
    if(low=="/top") { rankings(peer); return true; }
    if(low=="/rules") { rules(peer); return true; }
    return false;
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const Fields& f) {
    if(which=="superduperbc") sdb_send(peer,s,f);
    else if(which=="sdbrespond") sdb_visit(peer,s,f);
    else if(which=="popup" && field(f,"buttonClicked")=="alist") social::dialog(peer,achievement_list(s));
    else if(which=="alist") social::self_menu(peer,s); // HandleViewingAchievementsReply @0062e300
    else if(which=="achieve_reply") etch(peer,s,f);
    else if(which=="ranking" || which=="votwlist") ranking_button(peer,f);
    else if(which=="toprated") rated_reply(peer,f);
    else if(which=="gazette") { if(field(f,"buttonClicked")=="rules") rules(peer); }  // HandleGazetteItem @006132d0
    else if(which=="generic") {                                                       // HandleGenericButtonItem @006183f0
        if(field(f,"buttonClicked")=="rules") rules(peer);
        else if(field(f,"buttonClicked")=="news") news(peer);
        else return false;
    }
    else if(which!="profile") return false; // HandleProfileReply @006129d0 does nothing
    return true;
}
// HandleItemActivateRequest @0058c8f0: the Profile (type 44) opens its short dialog (@00612d90).
inline bool activate_item(ENetPeer* peer,Session& s,uint32_t id) {
    if(id>65535 || side::item_action(uint16_t(id))!=44 || !s.inventory.quantity(uint16_t(id))) return false;
    social::dialog(peer,"set_default_color|`o\nend_dialog|profile|Cancel|OK|\n");
    return true;
}
// HandleTileActivateRequest @00598450: a Crystal Gate to KILIMA:OKAVANGO in a world starting with Y.
inline bool use_door(ENetPeer* peer,Session& s,unsigned index) {
    auto& g=room().game;
    if(index>=6000 || g.foreground[index]!=crystal_gate || travel::world()[0]!='Y') return false;
    const auto info=room().specials.find(index);
    if(info==room().specials.end() || info->second.target!="KILIMA:OKAVANGO") return false;
    room().specials.erase(info);
    consumable_items::set_tile(index,0);
    fx(0x61,px(index),py(index));
    gameplay::Result r;
    g.spawn_drop(r,int(index%100),int(index/100),0xf4c,4);
    for(const auto& packet:r.packets) consumable_items::all(packet);
    consumable_items::publish(index);
    room().dirty=true;
    quests::epic(peer,s,4);
    side::bubble(peer,s.id,"I knew it!!");
    call_target(peer,s.id,{V::str("OnSetFreezeState"),V::sint(0)});
    return true;
}
inline void after_edit(ENetPeer*,Session& s,const gameplay::Result& r) {
    const auto starts=[&](const char* text) { return r.event.rfind(text,0)==0; };
    if(starts("PLACE area lock") || starts("PLACE world lock")) credit(s,24,1,true);
    if(starts("PLACE world lock")) credit(s,26,1,true);
    // HandleTileChangeRequest @005b2b11: breaking the world lock clears every Achievement Block.
    if(r.broken_index>=0 && gameplay::World::is_world_lock(r.broken)) {
        auto& g=room().game;
        for(size_t i=0;i<g.foreground.size();++i) if(g.foreground[i]==achievement_block) {
            g.fixture_tiles[i].extra={achievement_extra,no_achievement}; g.fixture_tiles[i].flags|=1;
            consumable_items::publish(i);
        }
    }
    if(starts("SPLICE seeds=2037,") || (starts("SPLICE ") && r.event.find(",2037 ")!=std::string::npos)) credit(s,79,1,true);
}
inline void lock_shared(Session& s) { credit(s,25,1,true); }                      // AcceptLockRequest @00534100
inline void lock_bought(Session& s) { credit(s,24,1,true); credit(s,26,1,true); } // ChangeWorldLockOwner @005a1e00
inline const late::Register names({{982,"Achievement Block"},{980,"Profile"},{948,"Scoreboard"},{5016,"Newspaper"},{2478,"Locke's Mystery Box"},{3604,"Golden Treasure Hoard"},{3606,"Topaz Block"},{3608,"Deep Iron"},{3610,"Deep Iron Ore"},{189,"Poppy Seed"},{53,"Wooden Background Seed"},{172,"Orange Block"},{1322,"Cliffside"},{2867,"Wizard's Staff Seed"},{2917,"Shifting Scroll Seed"},{2035,"Starseed"},{1630,"Lava Cube"},{394,"Ultra Trophy 3000"},{3802,"Globe"},{2274,"Crystal Gate"},
    {3916,"Illuminati Stone"},{4374,"Party Fowl"},{4376,"IIII Block"},{1382,"Antler Hat"},{1570,"Mariachi Guitar"},{710,"Fiesta Sombrero"},{5206,"Cloak of Falling Waters"},{2037,"Galactic Starseed"}});
} // namespace features
