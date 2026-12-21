// SPDX-License-Identifier: MIT
#pragma once
#include <ctime>

// DailyBonus rows (DailyBonus::DailyBonus @008ae360) and EarnDailyBonus
// @008c0950 (docs/research/server-parity/playmods-store.md 7). Bonus i needs
// 5 + 5i in both requirement stats: 0x66 (level) and 0x86 (Awesomeness, low 7
// bits; ModAwesomeness @008823d0). Awesomeness comes from Life Goals
// (life_goals.hpp).
namespace life_goals { inline void earn(ENetPeer* peer,Session& s,unsigned type,int64_t n); }
namespace daily_bonus {
constexpr uint16_t growtoken=1486;
constexpr unsigned count=13, mega=12;
inline unsigned requirement(unsigned index) { return 5+5*index; }
inline int64_t day(std::time_t now=std::time(nullptr)) { return int64_t(now)/86400; } // UTC midnight reset
inline void roll(PlayerProgress& p,int64_t today) {
    if(p.daily_day==today) return;
    p.daily_day=today; p.daily_bits=0; p.gems_today=0;
}
inline bool available(const Session& s,unsigned index) {
    return index<count && s.level>=requirement(index) && s.progress.awesomeness>=requirement(index);
}
inline void (*after_earn)(Session&,std::vector<std::string>&)=nullptr; // late_features.hpp: Anniversary Bonus
// EarnDailyBonus: true only the first time per day; the caller grants its reward.
// Earning the 11th of bonuses 0-11 also grants the Mega Bonus (2 Growtokens).
inline bool earn(Session& s,unsigned index,std::vector<std::string>& lines,int64_t today=day()) {
    auto& p=s.progress;
    roll(p,today);
    if(!available(s,index) || (p.daily_bits>>index)&1) return false;
    p.daily_bits|=1u<<index;
    lines.push_back(std::string("`8Daily ")+store_data::bonuses[index].name+" Complete!``");
    if(after_earn) after_earn(s,lines);
    unsigned others=0;
    for(unsigned i=0;i<mega;++i) others+=(p.daily_bits>>i)&1;
    if(index!=mega && others==11 && earn(s,mega,lines,today)) {
        if(s.inventory.add(growtoken,2)) lines.push_back("`8Ultimate Bonus:`` `22 Growtokens!!``");
        else if(s.inventory.add(growtoken,1)) lines.push_back("`8Ultimate Bonus:`` `22 Growtokens!!`` But only room for one, sorry!");
        else lines.push_back("`8Ultimate Bonus:`` `4No room for 2 bonus Growtokens! Sorry!``");
        if(auto* peer=playmod_manager::peer_of(s)) life_goals::earn(peer,s,6,2);   // EarnQuestProgress(6, 2) @008c0cbb
    }
    return true;
}
// Gem Bonus, from GameClient::ModGems @005348a0: earn X = stat x 10 gems in
// a day for Y = stat bonus gems. Returns the bonus.
inline unsigned on_gems(Session& s,unsigned gained,std::vector<std::string>& lines,int64_t today=day()) {
    roll(s.progress,today);
    s.progress.gems_today+=gained;
    const unsigned stat=s.level;
    if(!stat || s.progress.gems_today<uint64_t(stat)*10 || !earn(s,0,lines,today)) return 0;
    lines.push_back("`8Bonus:`` `w"+std::to_string(stat)+" bonus Gems``");
    return stat;
}
// DailyBonusText @008b3090 / ClientDialog::OnRequestBonusList.
inline std::string dialog(const Session& s,std::time_t now=std::time(nullptr)) {
    std::string out="set_default_color|`o\nadd_label_with_icon|big|`9"+safe_name(s.name)+"'s Daily Bonuses|left|"
        +std::to_string(growtoken)+"|\n";
    const auto& p=s.progress;
    const bool fresh=p.daily_day==day(now);
    if(!available(s,0)) out+="add_textbox|Complete 5 Life Goals and reach Level 5 to unlock Daily Bonuses!|left|\n";
    for(unsigned i=0;i<count && available(s,i);++i) {
        const auto& b=store_data::bonuses[i];
        const bool done=fresh && ((p.daily_bits>>i)&1);
        std::string text=b.description;
        if(i==0) text="Earn "+std::to_string(s.level*10)+" Gems, for "+std::to_string(s.level)+" bonus Gems";
        out+="add_checkbox|dud_checkbox|`8"+std::string(b.name)+"``: "+(done?"`2COMPLETE!``":text)+"|"+(done?"1":"0")+"|\n";
    }
    for(unsigned i=0;i<count;++i) {
        if(available(s,i)) continue;
        const auto need=requirement(i);
        if(s.level<need && p.awesomeness<need)
            out+="add_smalltext|`3Raise your Awesomeness and Level both to "+std::to_string(need)+" for a new Daily Bonus!``|left|\n";
        else if(s.level<need) out+="add_smalltext|`3Next bonus available at Level "+std::to_string(need)+"!``|left|\n";
        else out+="add_smalltext|`3Next bonus available at "+std::to_string(need)+"% Awesomeness!``|left|\n";
        break;
    }
    const auto left=uint32_t(86400-int64_t(now)%86400);
    out+="add_smalltext|Daily Bonuses will reset in "+playmod_manager::time_left(left)+".|left|\n";
    return out+"end_dialog|daily_bonus||OK|\nadd_quick_exit|\n";
}
} // namespace daily_bonus
