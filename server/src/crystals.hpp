// SPDX-License-Identifier: MIT
#pragma once
// Harmonic crystals and feng shui (CrystalSystem). Sources in the historical
// server export: GameWorld::OnTryingToUseASeedOnSomething @005a5400 (placing
// and adding crystals), CrystalSystem::SetupTileExtra @0079c930, AddCrystal
// @0079c9a0, GetRecipe @0079c7c0, ReportPossibleCombos @0079cb70,
// CalcFengShui @0079d1b0, FengShuiOK @0079d340, PrintFengShui @0079d480,
// BreakCrystal @0079ddf0, the recipe table in CrystalSystem @007a0280,
// GameWorld::ApplyEffectAfterPunchingTile @005a3980 and
// ClientDialog::OnRequestDialogCrystal (crystal_edit).
// Cluster state lives in memory per world and tile and is saved with the
// machines (machines.hpp, section 'M'). The tile extra is kind 20 with the code
// string: the layout client/src/modern_extra.rs reads for item type 56.

namespace crystals {
// Crystal items 1..5: Red, Green, Blue, White, Black (item type 56).
constexpr uint16_t first_crystal=2242;
inline bool is_crystal(uint16_t id) { return id>=2242 && id<=2250 && id%2==0; }
inline char digit(uint16_t id) { return char('1'+(id-first_crystal)/2); }
inline uint16_t item_of(char d) { return uint16_t(first_crystal+(d-'1')*2); }
constexpr uint16_t rainbow_block=3146, chi_harmonizer=5258, harmonic_lock=5260, water_bucket=822;
constexpr uint8_t crystal_type=56;

struct Recipe { const char* code; uint16_t item; uint8_t count; int holiday; };
inline const Recipe recipes[]={
    {"22344",2252,1,0},{"11333",2276,5,0},{"11134",2274,1,0},{"22333",2272,3,0},{"12233",2270,10,0},
    {"11444",2254,1,0},{"22444",2256,1,0},{"33444",2258,1,0},{"13444",2260,1,0},{"12444",2262,1,0},
    {"23444",2264,1,0},{"11233",2268,1,0},{"22455",2266,1,0},{"55555",2212,1,0},{"11234",2590,5,0},
    {"22244",2706,1,0},{"11555",2754,1,0},{"14445",2756,1,0},{"33333",2812,1,0},{"11133",2940,1,0},
    {"11222",2942,1,0},{"22233",2944,1,0},{"11334",2972,1,0},{"12355",3180,1,0},{"11224",3424,1,0},
    {"11122",3526,20,0},{"11225",3582,1,0},{"11223",3770,1,0},{"44555",4124,1,0},{"11335",4762,1,0},
    {"11244",5204,1,0},{"12344",5104,1,0},{"13344",5106,1,0},{"11124",5266,1,0},{"11144",5268,1,0},
    {"12234",5272,5,0},{"11125",5274,1,0},{"12223",5280,10,0},{"12333",5270,1,0},{"11145",392,1,1},
};
// GetRecipe(code, holiday check): holiday rows need ActiveHoliday() to match.
inline const Recipe* recipe(const std::string& code,int legacy_holiday,bool check_holiday=true) {
    for(const auto& r:recipes)
        if(code==r.code && (!check_holiday || !r.holiday || r.holiday==legacy_holiday)) return &r;
    return nullptr;
}
struct Cluster {
    std::string code;          // sorted digits, up to five
    int target[4]={0,0,0,0};   // Earth, Fire, Air, Water (SetupTileExtra)
    bool challenge=false;      // tile flag 0x200: placed during a Crystal Crusher challenge
};
// SetupTileExtra: four RandomRange(20,120) targets.
template<class R> inline Cluster make(char first,R&& random_range) {
    Cluster c; c.code=std::string(1,first);
    for(auto& t:c.target) t=random_range(20,120);
    return c;
}
// AddCrystal: append when shorter than five, then sort '1'..'5'.
inline std::string add(std::string code,char d) {
    if(code.size()<5) code.push_back(d);
    std::sort(code.begin(),code.end());
    return code;
}

// The world view CalcFengShui needs. element: the item's Chi, ItemInfo offset 12
// (itemdb::chi; items.dat only carries the material byte at offset 8).
struct View {
    const std::vector<uint16_t>* fg; const std::vector<uint16_t>* bg;
    std::function<bool(size_t)> water;
    std::function<uint16_t(uint16_t)> rarity;
    std::function<uint8_t(uint16_t)> element;
};
// CalcFengShui: over the 3x3 block, every background and (except the crystal
// itself) every foreground with rarity under 999 adds its rarity to its
// element; a water tile adds the Water Bucket's rarity to Water.
inline std::array<int,4> feng_shui(const View& v,size_t tile) {
    std::array<int,4> sum{};
    const int cx=int(tile%100), cy=int(tile/100);
    auto add_item=[&](uint16_t id) {
        if(!id) return;
        const int r=v.rarity(id), e=v.element(id);
        if(r<999 && e<4) sum[e]+=r;
    };
    for(int x=cx-1;x<=cx+1;++x) for(int y=cy-1;y<=cy+1;++y) {
        if(x<0 || y<0 || x>=100 || y>=60) continue;
        const auto i=size_t(y*100+x);
        add_item((*v.bg)[i]);
        if(i==tile) continue;
        add_item((*v.fg)[i]);
        if(v.water(i)) sum[3]+=v.rarity(water_bucket);
    }
    return sum;
}
// Tolerance: 30 on a Chi Harmonizer background, 15 in a Harmonic Lock world, else 6.
inline int tolerance(uint16_t background,uint16_t world_lock) {
    return background==chi_harmonizer?30:world_lock==harmonic_lock?15:6;
}
// FengShuiOK: five crystals and every element within the tolerance.
inline bool feng_shui_ok(const Cluster& c,const std::array<int,4>& sum,int tol) {
    if(c.code.size()<5) return false;
    for(int i=0;i<4;++i) if(sum[size_t(i)]<c.target[i]-tol || sum[size_t(i)]>c.target[i]+tol) return false;
    return true;
}
// PrintFengShui @0079d480: "<how> <element> Chi" joined by ", and ".
inline std::string feng_shui_text(const Cluster& c,const std::array<int,4>& sum,int tol) {
    static const char* names[4]={"Earth","Fire","Air","Water"};
    std::string parts;
    bool first=true;
    for(int i=0;i<4;++i) {
        const int diff=c.target[i]-sum[size_t(i)];
        std::string how;
        if(diff< -tol) how=diff< -tol*5?"vastly less":diff< -tol*3?"far less":diff< -tol*2?"less":"slightly less";
        else if(diff>tol) how=diff>tol*5?"vastly more":diff>tol*3?"far more":diff>tol*2?"more":"slightly more";
        else continue;
        if(!first) parts+=", and ";
        parts+=how+" "+names[i]+" Chi";
        first=false;
    }
    if(first) return "The crystals are in perfect harmonic resonance with the elements. A single tap should reveal their true essence.";
    return "The crystals are out of alignment with the elements. They need to be surrounded by "+parts+" to seek a higher form.";
}
// ReportPossibleCombos @0079cb70: crystal colours that still lead to a recipe,
// joined by ", " and ", and " before the last one.
inline std::string combos(const std::string& code,int legacy_holiday) {
    static const char* sung[5]={"crimson sunsets","emerald fields","azure ocean","alabaster clouds","deepest night"};
    if(code.size()==5) return "";
    bool want[5]={};
    bool any=false;
    for(const auto& r:recipes) {
        if(r.holiday && r.holiday!=legacy_holiday) continue;
        std::string rest=r.code;
        bool fits=true;
        for(char d:code) {
            const auto at=rest.find(d);
            if(at==std::string::npos) { fits=false; break; }
            rest.erase(at,1);
        }
        if(!fits) continue;
        for(char d:rest) { want[d-'1']=true; any=true; }
    }
    if(!any) return "The crystals are silent.";
    std::string out="The crystals sing of ";
    bool first=true;
    for(int i=0;i<5;++i) if(want[i]) {
        const bool last=std::none_of(want+i+1,want+5,[](bool w){ return w; });
        out+=std::string(first?"":last?", and ":", ")+sung[i];
        first=false;
    }
    return out+".";
}
// OnRequestDialogCrystal @0064baa0: "This is a cluster of ..." then combos (fewer
// than five) or the feng shui reading. A word stands for each count; colours are
// joined by "," and " and" before the last one.
inline std::string dialog(const Cluster& c,int tx,int ty,const std::string& reading) {
    static const char* colours[5]={"red","green","blue","white","black"};
    static const char* counts[5]={" a few "," several "," lots of "," tons of "," nothing but "};
    std::string list;
    size_t seen=0;
    for(int i=0;i<5;++i) {
        const auto n=size_t(std::count(c.code.begin(),c.code.end(),char('1'+i)));
        if(!n) continue;
        if(seen) list+=seen+n<c.code.size()?",":" and";
        list+=std::string(counts[std::min<size_t>(n,5)-1])+colours[i];
        seen+=n;
    }
    return "set_default_color|`o\nadd_label_with_icon|big|`wCrystal Cluster``|left|"+std::to_string(item_of(c.code[0]))
        +"|\nembed_data|tilex|"+std::to_string(tx)+"\nembed_data|tiley|"+std::to_string(ty)+"\n"
        +"add_textbox|This is a cluster of"+list+" crystals.|left|\n"
        +(reading.empty()?"":"add_textbox|"+reading+"|left|\n")
        +"end_dialog|crystal_edit|Cool, man||\n";
}
// BreakCrystal challenge points: 5 + 1 per White + 4 per Black.
inline int challenge_points(const std::string& code) {
    int points=5;
    for(char d:code) points+=d=='4'?1:d=='5'?4:0;
    return points;
}
inline std::map<std::string,std::map<size_t,Cluster>> clusters;
} // namespace crystals
