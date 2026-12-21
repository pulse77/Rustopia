// SPDX-License-Identifier: MIT
#pragma once
// World ratings and categories (WorldRatingManager) and world rankings /
// honors (WorldRankingManager). In memory only, like the accounts.
// WorldRatingManager::PlayerRate @007d8ff0, StoreRating @007d7cc0,
// CalculateCategoryScore @007d0840, ProcessRatingQueue @007d3880,
// UpdateTopWorldList @007d4480, GetTop100String @007d5ce0,
// ChangeWorldCategory @007d7420, DeleteAllRatingsOrReportsForWorld @007d5f40;
// WorldRankingManager::UpdateRankings @007cdc90, GetHonorsForWorldID @007ccda0.

namespace ratings {
// Category index order of WorldRatingManager.
inline const char* const categories[]={"None","Adventure","Art","Farm","Game","Information",
    "Parkour","Roleplay","Shop","Social","Storage","Story","Trade"};
constexpr int category_count=13;
struct Vote { int rating; int64_t when; };
struct WorldInfo {
    int category=0;
    std::map<std::string,Vote> votes;     // player key -> rating (0 = report)
    int64_t last_visit=0;
    int32_t owner=0;                      // user id of the world lock owner at the last visit
    // Rankings: unique visitors per day.
    int64_t day=0;
    std::set<std::string> today_visitors;
    unsigned today=0, yesterday=0, total=0;
};
inline std::map<std::string,WorldInfo> worlds_info;
inline unsigned min_seconds=300;          // [S] ratings_time_in_world (clamped 0..3600) has no default and is not in config.txt
constexpr unsigned min_votes=10;
constexpr double percent_bonus=0.0;       // ratings_percent_bonus|0
constexpr int64_t max_age=30*86400, top_recent=10*86400;
constexpr unsigned prompt_seconds=1920;
inline const std::string help="Type \"/rate X\" to rate a world. You can rate a world 1-5! A 1 or 2 means you don't like it. 3 is average. 4 or 5 means you liked it! You can't rate a world of your own, or use alts to rate up your world. Nobody will ever see how you rated, so don't pay people to rate your world!";

// Score maintenance: drop old votes, then votes>=10 gives avg*(1+votes*bonus/100).
inline double score(WorldInfo& w,int64_t now) {
    for(auto i=w.votes.begin();i!=w.votes.end();) i=now-i->second.when>max_age?w.votes.erase(i):std::next(i);
    unsigned votes=0; double sum=0;
    for(const auto& [key,vote]:w.votes) if(vote.rating) { ++votes; sum+=vote.rating; }
    if(votes<min_votes) return 0;
    return sum/votes*(1+votes*percent_bonus/100);
}
inline const std::string not_yet="You must be level 10 and have a GrowID to rate worlds.";
inline const std::string thanks="Thanks for rating! World ratings are updated once a day. If you rate the same world again, it will replace this rating.";
// ProcessSlashCommand @00559a80 refusals; returns "" when the rating is stored.
inline std::string rate(const std::string& world,const std::string& key,int value,bool lock_access,
                        uint64_t seconds_in_world,int64_t now) {
    auto& w=worlds_info[world];
    if(value<1 || value>5) return help;
    if(!w.category) return "A world needs to have a category set on the World Lock to be rated.";
    if(lock_access) return "You can't rate your own world!";
    if(seconds_in_world<min_seconds) return not_yet; // the reference reuses this text
    w.votes[key]={value,now};
    return "";
}
inline std::string report(const std::string& world,const std::string& key,bool lock_access,bool taped,int64_t now) {
    if(lock_access) return "You have access to this world, so you'd be reporting yourself..."; // HandleReportDialog @00695e20
    if(taped) return "";
    auto& w=worlds_info[world];
    auto& vote=w.votes[key]; vote={0,now};
    return "Thank you for your report. Now leave this world so you don't get punished along with the scammers!";
}
inline unsigned reports(const WorldInfo& w) {
    return unsigned(std::count_if(w.votes.begin(),w.votes.end(),[](const auto& v){ return v.second.rating==0; }));
}
inline void clear(const std::string& world,bool only_reports) {
    auto& votes=worlds_info[world].votes;
    for(auto i=votes.begin();i!=votes.end();) i=(!only_reports || i->second.rating==0)?votes.erase(i):std::next(i);
}
// UpdateTopWorldList: score>0, visited in the last 10 days, best 100.
inline std::vector<std::pair<std::string,double>> top(int category,int64_t now) {
    std::vector<std::pair<std::string,double>> list;
    for(auto& [name,w]:worlds_info) {
        if(w.category!=category || now-w.last_visit>top_recent) continue;
        const auto s=score(w,now);
        if(s>0) list.emplace_back(name,s);
    }
    std::sort(list.begin(),list.end(),[](const auto& a,const auto& b){ return a.second>b.second || (a.second==b.second && a.first<b.first); });
    if(list.size()>100) list.resize(100);
    return list;
}
inline std::string top_rows(int category,int64_t now) {
    std::string d;
    const auto list=top(category,now);
    if(list.empty()) d+="add_textbox|There are no worlds ranked in this category! Be the first!|left|\n";
    int rank=0;
    for(const auto& [name,value]:list) {
        std::ostringstream s; s<<std::fixed<<std::setprecision(1)<<value;
        d+="add_url_button||#"+std::to_string(++rank)+" "+name+" ("+s.str()+")|NOFLAGS|OPENWORLD|"+name+"|0|0|\n";
    }
    return d;
}
inline std::string top_dialog(int category,int64_t now) {
    return "set_default_color|`o\nembed_data|chosencat|"+std::to_string(category)+"\nadd_label_with_icon|big|`wTop 100 "+std::string(categories[category])
        +" Worlds``|left|3802|\n"+top_rows(category,now)+"end_dialog|toprated|Nevermind|Back|\n";
}
// ClientDialog::OnRequestCategoryDialog @006af0b0; -1 lists the categories.
inline std::string category_dialog(int chosen=-1) {
    std::string d="set_default_color|`o\nadd_label_with_icon|big|`wSet World Category``|left|3802|\nembed_data|chosencat|"+std::to_string(chosen)+"\n";
    if(chosen>=0) {
        d+="add_textbox|Are you sure you want to change your world's category to "+std::string(categories[chosen])+"?|left|\n";
        if(!chosen) d+="add_smalltext|Worlds in the category \"None\" can't be rated by players, and they are only listed on the normal World Select screen.|left|\n";
        d+="add_smalltext|`4Warning:`` Changing your category will delete all ratings on your world .|left|\n";
        return d+"end_dialog|worldcategory|Nevermind|Change Category|\n";
    }
    d+="add_textbox|Select a category for your world.|left|\n";
    for(int i=0;i<category_count;++i) d+="add_button|cat"+std::to_string(i)+"|"+categories[i]+"|noflags|0|0|\n";
    d+="add_smalltext|Worlds in the category \"None\" can't be rated by players, and they are only listed on the normal World Select screen.|left|\n";
    d+="add_smalltext|`4Warning:`` Changing your category will delete all ratings on your world.|left|\n";
    return d+"end_dialog|worldcategory|Nevermind||\n";
}
// ClientDialog::OnRequestReportDialog @006aedc0.
inline std::string report_dialog() {
    return "set_default_color|`o\nadd_label_with_icon|big|`wReport this world as a scam``|left|3732|\n"
        "add_textbox|If this world is being used to scam or bully players, you can click `3Report`` to flag it for moderators to check.|left|\n"
        "add_smalltext|- This feature is for reporting the `2world``, not the players. If the world is fine, but people are being inappropriate, send a /msg to a mod instead.|left|\n"
        "add_smalltext|- We record who uses this feature. You will be banned if you file false reports.|left|\n"
        "add_smalltext|- Reporting multiple times doesn't do anything - just report once, and the world will be on our list to check.|left|\n"
        "add_smalltext|- There is no way to un-report, so don't report unless you are sure the world is bad!|left|\n"
        "add_smalltext|- Provide a short 32 character description of why you are reporting the world below.|left|\n"
        "add_text_input|report_reason|Reason:||32|\n"
        "add_textbox|`1If you are sure you want to report this world as a scam, click Report below!``|left|\n"
        "end_dialog|worldreport|Cancel|Report|\n";
}
inline std::string change_category(const std::string& world,int category) {
    auto& w=worlds_info[world];
    w.category=category; w.votes.clear();
    return "This world has been moved to the '"+std::string(categories[category])+"' category! Everyone, please type `2/rate`` to rate it from 1-5 stars.";
}
inline std::string reports_dialog() {
    std::vector<std::pair<unsigned,std::string>> list;
    for(const auto& [name,w]:worlds_info) if(auto n=reports(w)) list.emplace_back(n,name);
    std::sort(list.rbegin(),list.rend());
    if(list.size()>20) list.resize(20);
    std::string d="set_default_color|`o\nadd_label_with_icon|big|`wReported Worlds``|left|3802|\nadd_smalltext|These are the worlds with the most scam reports submitted. "
        "Tap to visit. Whether you find a problem with the world or not, remember to type /unreport when you're in the world to remove it from this list!|left|\n"; // @006afa60
    for(const auto& [n,name]:list) d+="add_url_button||"+name+" ("+std::to_string(n)+" rpts)|NOFLAGS|OPENWORLD|"+name+"|0|0|\n";
    return d+"end_dialog|worldreports|Exit||\n";
}

// ---------- Rankings: unique daily visitors (WorldRankRecord Total/Yest/Today).
inline void roll(WorldInfo& w,int64_t day) {
    if(w.day==day) return;
    w.yesterday=w.day+1==day?w.today:0;
    w.today=0; w.today_visitors.clear(); w.day=day;
}
inline void visit(const std::string& world,const std::string& key,int64_t now) {
    auto& w=worlds_info[world];
    roll(w,now/86400);
    w.last_visit=now;
    if(w.today_visitors.insert(key).second) { ++w.today; ++w.total; }
}
constexpr unsigned max_rankings=1000; // max_rankings_to_track|1000
inline unsigned rank(const std::string& world,unsigned WorldInfo::*field,const std::set<std::string>& excluded,int64_t day) {
    auto& self=worlds_info[world];
    roll(self,day);
    if(!(self.*field)) return 0;
    unsigned better=0;
    for(auto& [name,w]:worlds_info) { roll(w,day); if(!excluded.count(name) && w.*field>self.*field) ++better; }
    return better<max_rankings?better+1:0;
}
// GetHonorsForWorldID @007ccda0: part of the "World ... entered." line.
inline std::string honors(const std::string& world,const std::set<std::string>& excluded,int64_t day,bool wotd=false) {
    std::vector<std::string> parts;
    if(!excluded.count(world)) {
        if(auto n=rank(world,&WorldInfo::today,excluded,day)) parts.push_back("`8#"+std::to_string(n)+" today``");
        if(auto n=rank(world,&WorldInfo::yesterday,excluded,day)) parts.push_back("`5#"+std::to_string(n)+" yesterday``");
        if(auto n=rank(world,&WorldInfo::total,excluded,day)) parts.push_back("`w#"+std::to_string(n)+" overall``");
    }
    if(wotd) parts.push_back("`$WOTD Winner``");
    if(parts.empty()) return "";
    std::string line=" (`3Honors:`` ";
    for(size_t i=0;i<parts.size();++i) line+=(i?", ":"")+parts[i];
    return line+")";
}
// First tag of that line (AddClient @005aaabe): the category, with its top 100 place.
inline std::string category_tag(const std::string& world,int64_t now) {
    const auto i=worlds_info.find(world);
    if(i==worlds_info.end() || !i->second.category) return "";
    const int category=i->second.category;
    const auto list=top(category,now);
    for(size_t n=0;n<list.size();++n) if(list[n].first==world) return "`9#"+std::to_string(n+1)+" "+categories[category]+"``";
    return std::string("`9")+categories[category]+"``";
}
inline void rename(const std::string& from,const std::string& to) {
    auto node=worlds_info.extract(from);
    if(node.empty()) return;
    node.key()=to;
    worlds_info.insert(std::move(node));
}
} // namespace ratings
