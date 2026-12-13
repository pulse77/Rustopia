// SPDX-License-Identifier: MIT
// A synthetic pair of isolated loopback listeners. Each owns its map and player
// list. "doorID" carries a destination and guest display name, never credentials.
#pragma once
#include <cstdlib>
#include <string>

namespace travel {
inline std::string world() {
    const auto* configured=std::getenv("GT_TRAVEL_WORLD");
    return configured && std::string(configured)=="BUYWINGS" ? "BUYWINGS" : "TEST";
}
inline int other_port() {
    const auto* configured=std::getenv("GT_TRAVEL_PORT");
    if(!configured) return 0;
    char* end=nullptr;
    auto port=std::strtol(configured,&end,10);
    return *end==0 && port>=1024 && port<=65535 ? int(port) : 0;
}
inline std::string other() {
    return world()=="TEST" ? "BUYWINGS" : "TEST";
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
    std::string script="default|"+world()+"\nadd_filter|\n";
    const auto heading=target=="_-5000" ? "Random Worlds" : target=="_12" ? "Trade" :
                       target=="_16" ? "Your Worlds" : "Top Worlds";
    script+="add_heading|"+std::string(heading)+"|\n";
    auto button=[&](const std::string& name) {
        script+="add_floater|"+name+"|0|0.5|3529161471\n";
    };
    const bool paired=other_port()!=0;
    if(target=="_-5000" && paired) button(other());
    if(target!="_12" || world()=="BUYWINGS") button(world());
    if(target!="_-5000" && target!="_16" && paired && (target!="_12" || other()=="BUYWINGS")) button(other());
    if(target=="_12") for(auto name:{"BUYWORLD","BUYPLAT","BUYGRASS","BUYWING"}) button(name);
    return script;
}
}
