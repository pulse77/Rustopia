// SPDX-License-Identifier: MIT
#pragma once
#include <map>
#include <cstdlib>
#include <string>

namespace travel {
inline std::string current="TEST";
inline const std::string& world() { return current; }
inline std::map<std::string,size_t> population{{"TEST",0},{"BUYWINGS",0}};
inline bool valid(const std::string& name) {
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
inline std::string menu(const std::string& target="") {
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
    std::string script="default|TEST\nadd_filter|\n";
    const auto heading=target=="_-5000" ? "Random Worlds" : target=="_12" ? "Trade" :
                       target=="_16" ? "Your Worlds" : "Top Worlds";
    script+="add_heading|"+std::string(heading)+"|\n";
    for(auto& [name,count]:population) {
        if(target=="_12" && name!="BUYWINGS") continue;
        script+="add_floater|"+name+"|"+std::to_string(count)+"|0.5|3529161471\n";
    }
    if(target=="_12") for(auto name:{"BUYWORLD","BUYPLAT","BUYGRASS","BUYWING"})
        script+="add_floater|"+std::string(name)+"|0|0.5|3529161471\n";
    return script;
}
}
