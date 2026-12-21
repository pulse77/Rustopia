// SPDX-License-Identifier: MIT
// World balancer sets (WorldBalancer::WorldBalancer @00903810) and their name rules.
#pragma once
#include <string>
namespace world_balance {
struct Set { int id; const char* name; int max, holiday, cap; };
constexpr int build_max=999;
// CARNIVAL (3), WOLFWORLD (12), TOURNAMENT (13) and VALHOWLA (14) belong to systems this
// table does not cover; they are left out so nothing is claimed for them.
inline constexpr Set sets[]={
    {1,"GROWGANOTH",200,8,60},{2,"GROWCH",200,9,60},
    {4,"BLARNEY1",30,2,60},{5,"BLARNEY2",30,2,60},{6,"BLARNEY3",30,2,60},{7,"BLARNEY4",30,2,60},
    {8,"BLARNEY5",30,2,60},{9,"BLARNEY6",30,2,60},{10,"BLARNEY7",30,2,60},{11,"BLARNEY8",30,2,60},
    {15,"GEIGERHILLS",200,0,40},
};
// Blarney and Geiger copies need "_" before the number (WorldBalanceInfo +0x44).
inline bool underscored(const Set& s) { return s.id!=2 && s.id!=1; }
inline const Set* match(const std::string& name,int max_override=0) {
    for(const auto& s:sets) {
        const std::string base=s.name;
        if(name==base) return &s;
        if(name.compare(0,base.size(),base)!=0) continue;
        auto number=name.substr(base.size());
        if(underscored(s)) { if(number[0]!='_') continue; number.erase(0,1); }
        if(number.empty() || number.size()>9 || number[0]=='0' || number.find_first_not_of("0123456789")!=std::string::npos) continue;
        const int n=std::stoi(number);
        if(n>=1 && n<=(max_override?max_override:s.max)) return &s;
    }
    return nullptr;
}
// WorldBalancer::WorldBalanceSetEvenIfDisabled @00900900: 0 for an ordinary world.
inline int set_of(const std::string& name) { const auto* s=match(name); return s?s->id:0; }
// WorldBalancer::CantBuildHere @00901d30: the same names up to number 999.
inline bool cant_build(const std::string& name) { return match(name,build_max)!=nullptr; }
}
