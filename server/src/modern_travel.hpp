// SPDX-License-Identifier: MIT
#pragma once
#include <map>
#include <set>
#include <cstdlib>
#include <string>
#include <vector>
#include <algorithm>
#include <random>

namespace travel {
inline std::string current="TEST";
inline const std::string& world() { return current; }
inline std::map<std::string,size_t> population{{"TEST",0},{"BUYWINGS",0}};
// Worlds with an active Signal Jammer (GameWorld::IsSignalJammed @00589540): left out of the lists.
inline std::set<std::string> jammed;
inline bool valid(const std::string& name) {
    // Copies of an event map ("WOLFWORLD_3"): only wolfworld.hpp hands these names out.
    for(const std::string prefix:{"WOLFWORLD_","VALHOWLA_"})
        if(name.size()>prefix.size() && name.size()<=prefix.size()+3 && name.rfind(prefix,0)==0)
            return name.find_first_not_of("0123456789",prefix.size())==std::string::npos;
    // World balancer copies ("BLARNEY3_12", "GEIGERHILLS_4", world_balance.hpp).
    if(const auto bar=name.find('_'); bar!=std::string::npos && name.size()>bar+1 && name.size()<=bar+4 && name[bar+1]!='0'
       && name.find_first_not_of("0123456789",bar+1)==std::string::npos) {
        const auto base=name.substr(0,bar);
        if(base=="GEIGERHILLS" || (base.size()==8 && base.rfind("BLARNEY",0)==0 && base[7]>='1' && base[7]<='8')) return true;
    }
    return !name.empty() && name.size()<=24 &&
        name.find_first_not_of("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789")==std::string::npos;
}
inline int minimum_level(const std::string& name) {
    // PID1240: RX360,407,423,457. Fixture guests are below each threshold.
    if(name=="BUYWORLD") return 35;
    if(name=="BUYPLAT") return 20;
    if(name=="BUYGRASS") return 25;
    if(name=="BUYWING") return 15;
    return 0;
}
// SendExitMenuRequest @00594ab0 floater scale: p=count/10, 0.4+0.3p up to 0.7.
inline std::string scale(size_t count) {
    const double p=double(count)/10.0;
    const double value=p<=1?0.4+0.3*p:0.7;
    char text[16]; std::snprintf(text,sizeof text,"%.2f",value);
    return text;
}
inline std::string menu(const std::string& target="",const std::vector<std::string>& recent={}) {
    if(target=="_catselect_") {
        std::string script;
        const char* categories[]={"Top Worlds","Adventure","Art","Farm","Game","Information",
            "Parkour","Roleplay","Shop","Social","Storage","Story","Trade","Guild","Puzzle","Music","Your Worlds"};
        auto button=[&](std::string label,int key) {
            script+="add_button|"+label+"|_"+std::to_string(key)+"|0.7|3529161471|\n";
        };
        button("Default",-5100); button("Random",-5000);
        for(int i=0;i<=16;++i) button(categories[i],i);
        return script;
    }
    std::string script="default|"+(recent.empty()?std::string("TEST"):recent.front())+"\nadd_filter|\n";
    const auto heading=target=="_-5000" ? "Random Worlds" : target=="_12" ? "Trade" :
                       target=="_16" ? "Your Worlds" : "Top Worlds";
    script+="add_heading|"+std::string(heading)+"|\n";
    if(target=="_12") script+="add_floater|BUYWINGS|"+std::to_string(population["BUYWINGS"])+"|0.5|3529161471\n";
    else {
        // Top 4 populated worlds, 3 more at random, then up to 7 recent worlds.
        std::vector<std::pair<std::string,size_t>> active;
        for(auto& [name,count]:population) if(count>0 && count<=12 && !jammed.count(name)) active.push_back({name,count});
        std::stable_sort(active.begin(),active.end(),[](auto& a,auto& b){return a.second>b.second;});
        if(active.size()>4) {
            static std::mt19937 shuffle_rng{std::random_device{}()};
            std::shuffle(active.begin()+4,active.end(),shuffle_rng);
            active.resize(std::min<size_t>(active.size(),7));
        }
        std::vector<std::string> shown;
        for(auto& [name,count]:active) { script+="add_floater|"+name+"|"+std::to_string(count)+"|"+scale(count)+"|3529161471\n"; shown.push_back(name); }
        for(const auto& name:recent) {
            if(std::find(shown.begin(),shown.end(),name)!=shown.end()) continue;
            const auto count=population.count(name)?population.at(name):0;
            script+="add_floater|"+name+"|"+std::to_string(count)+"|"+scale(count)+"|3417414143\n";
            shown.push_back(name);
        }
        if(std::find(shown.begin(),shown.end(),"START")==shown.end())
            script+="add_floater|START|"+std::to_string(population.count("START")?population.at("START"):0)+"|1.00|3529161471\n";
    }
    if(target=="_12") for(auto name:{"BUYWORLD","BUYPLAT","BUYGRASS","BUYWING"})
        script+="add_floater|"+std::string(name)+"|0|0.5|3529161471\n";
    return script;
}
}
