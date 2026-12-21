// SPDX-License-Identifier: MIT
#pragma once
// Sewing Machine (tile 3354): ClientDialog::OnDropItemOnSewingMachine
// @00674390, ClientDialog::HandleSewingDialog @006665d0, SewingMachine::Process
// @008f8470, StitchName @008f8350 and the recipe table in SewingMachine
// @008f94f0. The machine's list (bolt, stitch, bolt, stitch, bolt) and each
// player's known stitches (extra stat 0x79) live in memory and are not saved.

namespace sewing {
constexpr uint16_t machine=3354, mess=3358;
// Cloth bolts: 3336..3352 (even), Wool Bolt 3892 and Silk Bolt - Floral 4804.
inline bool is_bolt(uint16_t id) { return (id>=3336 && id<=3352 && id%2==0) || id==3892 || id==4804; }
inline const char* stitch_name(int i) {
    static const char* names[7]={"Straight","Locking","Triple Stretch","Zigzag","Overcasting","Saddle","Blind"};
    return i>=0 && i<7?names[i]:"???";
}
struct Recipe { uint16_t out; int parts[5]; };
inline const Recipe recipes[]={
    {3356,{3348,2,3348,6,3346}},{3360,{3336,0,3344,0,3336}},{3362,{3338,0,3344,0,3338}},{3364,{3340,0,3344,0,3340}},
    {3366,{3350,0,3344,0,3350}},{3368,{3346,0,3344,0,3346}},{3370,{3342,0,3344,0,3342}},{3376,{3346,3,3342,4,3342}},
    {3378,{3346,3,3340,4,3340}},{3372,{3346,3,3336,4,3336}},{3380,{3346,3,3346,4,3346}},{3374,{3346,3,3348,4,3348}},
    {3382,{3336,5,3336,1,3342}},{3384,{3340,0,3340,3,3344}},{3386,{3352,2,3352,6,3344}},{3388,{3342,4,3342,0,3346}},
    {3390,{3344,1,3344,6,3342}},{3392,{3350,5,3350,2,3346}},{3394,{3352,3,3350,4,3348}},{3432,{3350,5,3348,1,3338}},
    {3514,{3336,2,3350,6,3342}},{3516,{3344,3,3346,0,3348}},{3628,{3336,1,3346,5,3342}},{3776,{3350,5,3350,6,3346}},
    {3778,{3348,2,3344,5,3348}},{3780,{3338,6,3338,1,3344}},{3912,{3892,1,3346,2,3892}},{4130,{3346,5,3336,6,3348}},
    {4274,{3892,5,3336,2,3338}},{4276,{3892,6,3892,1,3352}},{4382,{3336,2,3344,6,3346}},{4384,{3340,4,3352,1,3340}},
    {4386,{3344,1,3344,2,3346}},{4388,{3338,0,3338,5,3346}},{4390,{3348,3,3344,4,3348}},{4402,{3344,1,3336,0,3892}},
    {4404,{3340,4,3892,5,3340}},{4406,{3892,3,3346,2,3346}},{4408,{3348,6,3892,5,3336}},{4392,{3336,3,3344,3,3336}},
    {4394,{3348,6,3338,6,3338}},{4396,{3340,2,3342,2,3352}},{4398,{3342,4,3346,4,3342}},{4476,{3352,1,3350,5,3338}},
    {4808,{3338,2,4804,4,3350}},{4806,{4804,5,3336,3,3348}},{4950,{3344,1,3344,3,3346}},{4952,{3342,1,3342,3,3346}},
};
inline const Recipe* match(const std::vector<int>& parts) {
    if(parts.size()!=5) return nullptr;
    for(const auto& r:recipes) if(std::equal(parts.begin(),parts.end(),r.parts)) return &r;
    return nullptr;
}
inline std::map<std::string,std::map<size_t,std::vector<int>>> machines; // world -> tile -> parts
inline std::map<std::string,uint32_t> known;                              // player key -> stitch bits
// A player who has never sewn knows the Straight stitch (stand-in: the
// reference's initial value of extra stat 0x79 was not recovered).
inline uint32_t stitches(const std::string& key) { auto f=known.find(key); return f==known.end()?1u:f->second; }

// OnDropItemOnSewingMachine dialog for one bolt.
inline std::string dialog(const std::vector<int>& parts,uint16_t bolt,uint32_t bits,int tx,int ty,
                          const std::function<std::string(uint16_t)>& name) {
    std::string out="set_default_color|`o\nadd_label_with_icon|big|`wSewing Machine``|left|"+std::to_string(machine)
        +"|\nadd_spacer|small|\nembed_data|tilex|"+std::to_string(tx)+"\nembed_data|tiley|"+std::to_string(ty)
        +"\nembed_data|item|"+std::to_string(bolt)+"\n";
    if(parts.empty())
        return out+"add_textbox|If you put this "+name(bolt)+" in the Sewing Machine, you won't be able to remove it, you'll only be able to add two more cloth bolts to complete an item. Are you sure?|left|\nend_dialog|sewing|Cancel|Sew it!|\n";
    // Contents line: bolts and " <stitch> Stitch" parts (joiners partly
    // dropped; ", " between parts is a stand-in).
    std::string contents;
    for(size_t i=0;i<parts.size();++i) {
        if(i) contents+=", ";
        contents+=i%2?std::string(stitch_name(parts[i]))+" Stitch":name(uint16_t(parts[i]));
    }
    out+="add_textbox|This Sewing Machine currently contains a "+contents+".|left|\n";
    out+="add_textbox|How will you stitch your "+name(bolt)+"?|left|\n";
    int count=0;
    for(int i=0;i<7;++i) if(bits&(1u<<i)) {
        ++count;
        out+="add_button|stitch"+std::to_string(i)+"|`8"+stitch_name(i)+" Stitch``|noflags|0|0|\n";
    }
    if(count==1) out+="add_smalltext|`w(You might learn new stitches when sewing successfully with the ones you know)``|left|\n";
    return out+"end_dialog|sewing|Cancel||\n";
}
// SewingMachine::Process after a successful sew: 20% to roll up to two
// Random(7) stitches and learn the unknown ones.
template<class R> inline std::vector<int> learn(uint32_t& bits,R&& random) {
    std::vector<int> learned;
    if(random(100)>=20) return learned;
    for(int roll=0;roll<2;++roll) {
        const int s=random(7);
        if(bits&(1u<<s)) continue;
        bits|=1u<<s; learned.push_back(s);
    }
    return learned;
}
} // namespace sewing
