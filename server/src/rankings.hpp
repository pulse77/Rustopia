// SPDX-License-Identifier: MIT
#pragma once
// World rankings, World of the Day and Video of the Week: ClientDialog
// ShowTopWorldsEntrance @006133c0, ShowTopWorlds @006211a0,
// HandleRankingButton @00622190, OnRequestTopRatingsDialog @006afd70,
// ShowVOTWs @0061e670, HandleVOTWButton @0061eda0, VOTWDB @0080edc0 and
// WorldDBManager::AwardWOTDFlag @00762210. Everything is in memory.
// The staff picked both winners through the admin server and its database.
// [S] Here a daily pick chooses the World of the Day, and the Super Mod
// commands /wotd and /votw stand in for the admin server.
#include "side_packets.hpp"
#include "world_ratings.hpp"

namespace quests { inline void epic(ENetPeer* peer,Session& s,int n); }
namespace rankings {
using namespace side_hooks;
constexpr uint16_t globe=3802, growie_award=1614, growtoken=1486;
constexpr uint8_t scoreboard_action=42;
constexpr int page=20, max_wotds=2000;                               // max_wotds_to_track|2000
inline const std::pair<uint16_t,const char*> catalog_names[]={{3802,"Globe"},{1614,"Growie Award"},{1486,"Growtoken"},{948,"Scoreboard"}};
enum List { total=0, yesterday=1, today=2, wotd=3 };                 // eRankingsListType

struct Winner { std::string world; uint32_t owner=0; int64_t day=0; };
struct Video { std::string player, id, name; int64_t day=0; };
inline std::vector<Winner> winners;                                  // newest first
inline std::vector<Video> videos;                                    // newest first
inline std::map<std::string,uint32_t> owners;                        // world lock owner when last visited
inline std::set<uint32_t> wotd_owners;                               // players.Settings 0x200000
inline std::set<std::string> votw_players;                           // players.Settings 0x400000, by player key
inline std::map<uint32_t,int> unpaid;                                // prizes for winners who are not online
inline int64_t picked_day=-1;

inline bool won(const Session& s) { return wotd_owners.count(s.user_id()) || votw_players.count(side::key_of(s)); }
inline bool was_wotd(const std::string& world) { return std::any_of(winners.begin(),winners.end(),[&](const Winner& w) { return w.world==world; }); } // WasAWOTD @00767480
inline std::set<std::string> unranked() {
    std::set<std::string> out;
    for(const auto& [name,bits]:moderation::world_bits) if(bits.count("norank")) out.insert(name);
    return out;
}
struct Record { std::string world; uint32_t owner=0; unsigned score=0; };
// WorldRankingManager::UpdateRankings @007cdc90
inline std::vector<Record> records(int list) {
    std::vector<Record> out;
    if(list==wotd) { for(const auto& w:winners) out.push_back({w.world,w.owner,0}); return out; }
    const auto hidden=unranked();
    for(auto& [name,w]:ratings::worlds_info) {
        ratings::roll(w,side::wall_day());
        const auto n=list==total?w.total:list==yesterday?w.yesterday:w.today;
        const auto o=owners.find(name);
        if(n && !hidden.count(name)) out.push_back({name,o==owners.end()?0:o->second,n});
    }
    std::stable_sort(out.begin(),out.end(),[](const Record& a,const Record& b) { return a.score>b.score; });
    if(out.size()>ratings::max_rankings) out.resize(ratings::max_rankings);
    return out;
}
const inline std::string head="set_default_color|`o\n", space="add_spacer|small|\n", back="add_button|back|Back|noflags|0|0|\n", close="add_button||Close|noflags|0|0|\n";
inline std::string entrance() {
    return head+"add_label_with_icon|big|`wWorld Rankings``|left|394|\n"+space
        +"add_textbox|`oWorld Rankings are based on unique daily visitors.  Where do your worlds stack up?``|left|\n"
        "add_button|toprated|`8Top Rated Worlds``|noflags|0|0|\nadd_button|today|`8Top worlds today``|noflags|0|0|\n"
        "add_button|yesterday|`5Top worlds yesterday``|noflags|0|0|\nadd_button|total|`wTop worlds overall``|noflags|0|0|\n"
        "add_button|wotd|`$World of the Day winners``|noflags|0|0|\nadd_button|votw|`$Video of the Week winners``|noflags|0|0|\n"+close+"end_dialog|ranking|||\n";
}
inline std::string top_worlds(int list,int starting) {
    static const char* titles[]={"`wTop Worlds Of All Time``","`5Top Worlds Of Yesterday``","`8Top Worlds Of Today``","`$World Of The Day Winners``"};
    std::string out=head+"add_label_with_icon|big|"+titles[list]+"|left|394|\n"+space;
    const auto all=records(list);
    starting=std::max(0,starting);
    int shown=0;
    for(int i=starting;i<starting+page && i<int(all.size());++i,++shown) {
        const auto& r=all[size_t(i)];
        // [I] Winners count down from the newest, so the first one stays #1.
        out+="add_url_button||`w#"+std::to_string(list==wotd?int(all.size())-i:i+1)+"`` "+r.world;
        if(r.owner) out+=" by `#"+lock_access::user_name(int32_t(r.owner))+"``";
        out+="|noflags|OPENWORLD|"+r.world+"|0|0|\n";
    }
    out+="embed_data|starting|"+std::to_string(starting)+"\nembed_data|ranktype|"+std::to_string(list)+"\n";
    if(starting+shown>page) out+="add_button|prev|`5<Previous "+std::to_string(page)+">|noflags|0|0|\n";
    if(shown==page) out+="add_button|next|`5<Next "+std::to_string(page)+">|noflags|0|0|\n";
    return out+back+close+"end_dialog|ranking|||\n";
}
inline std::string top_rated(int category) {
    std::string out=head+"embed_data|chosencat|"+std::to_string(category)+"\n";
    const std::string icon=std::to_string(globe);                    // [I] the icon id was not recovered
    if(category<1 || category>=ratings::category_count) {
        out+="add_label_with_icon|big|`wTop Rated Worlds``|left|"+icon+"|\nadd_textbox|Select a category to view.|left|\n";
        for(int i=1;i<ratings::category_count;++i) out+="add_button|cat"+std::to_string(i)+"|"+ratings::categories[i]+"|noflags|0|0|\n";
        return out+"end_dialog|toprated|Nevermind||\n";
    }
    out+="add_label_with_icon|big|`wTop 100 "+std::string(ratings::categories[category])+" Worlds``|left|"+icon+"|\n";
    const auto list=ratings::top(category,side::wall_seconds());
    if(list.empty()) out+="add_textbox|There are no worlds ranked in this category! Be the first!|left|\n";
    int rank=0;
    for(const auto& [name,value]:list) {
        std::ostringstream v; v<<std::fixed<<std::setprecision(1)<<value;
        out+="add_url_button||#"+std::to_string(++rank)+" "+name+" ("+v.str()+")|NOFLAGS|OPENWORLD|"+name+"|0|0|\n";
    }
    return out+"end_dialog|toprated|Nevermind|Back|\n";
}
inline std::string video_list(int starting) {
    starting=std::clamp(starting,0,std::max(0,int(videos.size())-1));
    const int end=std::min(int(videos.size()),starting+page);
    std::string out=head+"add_label_with_icon|big|`5Video Of The Week Winners``|left|"+std::to_string(growie_award)+"|\n"+space
        +"embed_data|starting|"+std::to_string(starting)+"|\n";
    if(starting) out+="add_button|prev|`5<Newer Videos>``|noflags|0|0|\n";
    out+="add_textbox|Growie Award-Winning videos, most recent first ("+std::to_string(videos.empty()?0:starting+1)+"-"+std::to_string(end)+" of "+std::to_string(videos.size())+"):|left|\n";
    for(int i=starting;i<end;++i) {
        const auto& v=videos[size_t(i)];
        out+="add_url_button|b"+std::to_string(i)+"|\""+v.name+"\" by "+v.player+"|noflags|https://www.youtube.com/watch?v="+v.id+"|Watch this video on YouTube?|0|0|\n";
    }
    if(end<int(videos.size())) out+="add_button|next|`5<Older Videos>``|noflags|0|0|\n";
    return out+space+back+close+"end_dialog|votwlist|||\n";
}

// ------------------------------------------------------------------ awards
// The trophy of this year, or the newest one in the catalog [S].
inline uint16_t trophy() {
    const auto* names=side::names_ref();
    if(!names) return 0;
    const auto t=std::time(nullptr); std::tm local{}; localtime_s(&local,&t);
    const auto wanted="WOTD Trophy "+std::to_string(local.tm_year+1900);
    size_t best=0;
    for(size_t i=0;i<names->size();++i) if((*names)[i].rfind("WOTD Trophy ",0)==0 && (*names)[i].size()==16 && (*names)[i]<=wanted && (!best || (*names)[i]>(*names)[best])) best=i;
    return uint16_t(best);
}
// Ten Growtokens (Secrets text), the trophy, achievement 37 and Epic Quest 28.
inline void pay(ENetPeer* peer,Session& s) {
    const auto due=unpaid.find(s.user_id());
    if(due==unpaid.end()) return;
    const int count=due->second; unpaid.erase(due);
    side::give(peer,s,growtoken,unsigned(count*10));
    if(const auto id=trophy()) side::give(peer,s,id,unsigned(count));
    side::notify(peer,"Your world won `$World of the Day``!","audio/achievement.wav");              // [S] wording
    achievements::announce(peer,s,achievements::credit(s.progress,37,1,false));
    quests::epic(peer,s,28);
}
inline bool set_wotd(const std::string& world) {                     // SetWOTD @00763ed0
    const auto o=owners.find(world);
    if(was_wotd(world) || o==owners.end() || !o->second) return false;
    winners.insert(winners.begin(),{world,o->second,side::wall_day()});
    if(winners.size()>max_wotds) winners.resize(max_wotds);
    wotd_owners.insert(o->second); ++unpaid[o->second];
    for(const auto& p:side::online()) if(p.s->user_id()==o->second) side::in_room(p.world,[&] { pay(p.peer,*p.s); });
    return true;
}
// [S] The best rated world, then the busiest one of yesterday; a world wins once.
inline void daily_pick() {
    const auto day=side::wall_day();
    if(picked_day==day) return;
    const bool first=picked_day<0; picked_day=day;
    if(first) return;
    const auto hidden=unranked();
    std::vector<std::pair<double,std::string>> rated;
    for(int c=1;c<ratings::category_count;++c) for(const auto& [name,value]:ratings::top(c,side::wall_seconds())) if(!hidden.count(name)) rated.emplace_back(value,name);
    std::stable_sort(rated.begin(),rated.end(),[](const auto& a,const auto& b) { return a.first>b.first; });
    for(const auto& [value,name]:rated) if(set_wotd(name)) return;
    for(const auto& r:records(yesterday)) if(set_wotd(r.world)) return;
}
inline bool command(ENetPeer* peer,Session& s,const std::string& text) {
    std::istringstream in(text); std::string cmd; in>>cmd;
    if(cmd=="/top") {
        std::string arg; std::getline(in>>std::ws,arg);
        if(!arg.empty()) return false;                               // category short cut in side_systems.hpp
        social::dialog(peer,entrance());
        return true;
    }
    if((cmd!="/wotd" && cmd!="/votw") || !moderation::is_smod(s)) return false;
    if(cmd=="/wotd") {
        std::string world; in>>world;
        world=world.empty()?travel::world():social::upper(world);
        say(peer,set_wotd(world)?world+" is World of the Day.":world+" can't be World of the Day: it needs an owner and can only win once.");
        return true;
    }
    Video v; in>>v.player>>v.id; std::getline(in>>std::ws,v.name);
    const auto plain=[](const std::string& t) { return !t.empty() && std::all_of(t.begin(),t.end(),[](unsigned char c) { return std::isalnum(c) || c=='-' || c=='_'; }); };
    if(!plain(v.player) || !plain(v.id) || v.id.size()>16 || v.name.empty() || v.name.size()>80 || v.name.find('|')!=std::string::npos) {
        say(peer,"Usage: /votw <player> <YouTube id> <title>"); return true;
    }
    v.day=side::wall_day(); videos.insert(videos.begin(),v);        // GrowieAwarded @0080fa20
    for(const auto& p:side::online()) if(side::lower(side::real_name(*p.s))==side::lower(v.player)) {
        votw_players.insert(side::key_of(*p.s));
        side::in_room(p.world,[&] { side::give(p.peer,*p.s,growie_award,1); quests::epic(p.peer,*p.s,28); });
    }
    say(peer,"\""+v.name+"\" is Video of the Week.");
    return true;
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string&,const std::map<std::string,std::string>& f) {
    (void)s;
    const auto get=[&](const char* k) { auto i=f.find(k); return i==f.end()?std::string():i->second; };
    const auto number=[&](const char* k) { const auto t=get(k); return t.empty() || t.size()>6 || !std::all_of(t.begin(),t.end(),[](unsigned char c) { return std::isdigit(c); })?0:std::stoi(t); };
    const auto name=get("dialog_name"), button=get("buttonClicked");
    if(name=="toprated") {
        if(button.rfind("cat",0)==0 && button.size()>3 && button.size()<6 && std::isdigit(static_cast<unsigned char>(button[3]))) social::dialog(peer,top_rated(std::atoi(button.c_str()+3)));
        else if(button.empty() && number("chosencat")) social::dialog(peer,top_rated(-1)); // [I] the Back button
        return true;
    }
    if(name=="votwlist") {
        if(button=="back") social::dialog(peer,entrance());
        else if(button=="next") social::dialog(peer,video_list(number("starting")+page));
        else if(button=="prev") social::dialog(peer,video_list(number("starting")-page));
        return true;
    }
    if(name!="ranking") return false;
    const int list=number("ranktype"), at=number("starting");
    if(button=="toprated") social::dialog(peer,top_rated(-1));
    else if(button=="today") social::dialog(peer,top_worlds(today,0));
    else if(button=="yesterday") social::dialog(peer,top_worlds(yesterday,0));
    else if(button=="total") social::dialog(peer,top_worlds(total,0));
    else if(button=="wotd") social::dialog(peer,top_worlds(wotd,0));
    else if(button=="votw") social::dialog(peer,video_list(0));
    else if(button=="back") social::dialog(peer,entrance());
    else if(list<4 && button=="next") social::dialog(peer,top_worlds(list,at+page));
    else if(list<4 && button=="prev") social::dialog(peer,top_worlds(list,at-page));
    return true;
}
// The Globe on a wrench (OnRequestEditTile @00627c1c); a Scoreboard on its first punch (ActivateSpecialTile @005a4442).
inline bool tile_action(ENetPeer* peer,Session&,uint32_t item,int x,int y) {
    if((item!=18 && item!=32) || x<0 || y<0 || x>99 || y>59) return false;
    const auto& g=room().game; const auto index=size_t(y*100+x); const auto fg=g.foreground[index];
    if(item==32 && fg==globe) { social::dialog(peer,entrance()); return true; }
    if(item==18 && fg && side::item_action(fg)==scoreboard_action && !g.damage.count(index)) social::dialog(peer,entrance());
    return false;
}
inline void on_enter(ENetPeer* peer,Session& s) {
    const auto lock=room().game.world_lock();
    const auto info=lock?room().game.lock_at(*lock):std::nullopt;
    owners[travel::world()]=info?uint32_t(info->owner):0;
    if(was_wotd(travel::world())) say(peer,"`$WOTD Winner``");       // GetHonorsForWorldID @007ccda0; own line without other honors [I]
    pay(peer,s);
}
inline void tick(uint64_t now) {
    static uint64_t last=0;
    if(now<last+10000) return;
    last=now; daily_pick();
}
inline void self_test() {
    using side::expect;
    const auto kept_info=ratings::worlds_info; const auto kept_winners=winners; const auto kept_videos=videos; const auto kept_owners=owners;
    {
        side::TestWorld t("RANKTEST");
        Session s; auto* p=t.add(s,821,"Rita",20,20);
        ratings::worlds_info.clear(); winners.clear(); videos.clear();
        for(int i=0;i<25;++i) for(int n=0;n<=i;++n) ratings::visit("W"+std::to_string(i),std::to_string(n),side::wall_seconds());
        const auto first=top_worlds(total,0), second=top_worlds(total,20);
        expect(first.find("`w#1`` W24|noflags|OPENWORLD|W24|0|0|")!=std::string::npos && first.find("|next|")!=std::string::npos && first.find("|prev|")==std::string::npos,"first page");
        expect(second.find("`w#25`` W0|")!=std::string::npos && second.find("|prev|")!=std::string::npos && second.find("|next|")==std::string::npos,"second page");
        owners["W3"]=s.user_id();
        expect(set_wotd("W3") && !set_wotd("W3") && !set_wotd("W4") && s.inventory.quantity(growtoken)==10 && won(s),"world of the day");
        expect(handle_text(p,s,"",{{"dialog_name","ranking"},{"buttonClicked","wotd"}}) && t.sent("World Of The Day Winners"),"winner list");
        videos={{"Eve","abc","Clip",0}};
        expect(video_list(0).find("add_url_button|b0|\"Clip\" by Eve|noflags|https://www.youtube.com/watch?v=abc|")!=std::string::npos && video_list(0).find("(1-1 of 1)")!=std::string::npos,"video row");
    }
    wotd_owners.erase(90821); unpaid.erase(90821);
    ratings::worlds_info=kept_info; winners=kept_winners; videos=kept_videos; owners=kept_owners;
}
} // namespace rankings
