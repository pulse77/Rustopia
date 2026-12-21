// SPDX-License-Identifier: MIT
// Balloon-O-Matic: OnDropItemOnBalloonOMatic @0064dcf0, HandleBalloonOMatic
// @00663870 (dialog balloono_matic) and BalloonOMaticItem @004d3f80..@004d77f0.
// Included after machines.hpp; the war itself is faction_warz.hpp. A Team
// Entrance (item actions 104-106) only needs its gateway dialog (tile_dialogs.hpp).
#pragma once
namespace balloonomatic {
using namespace displays;
constexpr uint16_t machine=4830, destroyed=4832, world_lock=242, fragment=faction_warz::fragment, launcher=4840, weather=4892;
constexpr uint8_t extra_kind=60;                  // u32 rarity converted (+0x34), u8 team (+0x38)
constexpr uint16_t stat_converted=0x8e;           // extra stat: rarity this player converted
constexpr int world_lock_rarity=50, batch=200, prize_step=8000, safe_total=100000;
inline const std::pair<uint16_t,const char*> catalog_names[]={
    {machine,"Balloon-O-Matic"},{destroyed,"Destroyed Balloon-O-Matic"},{launcher,"Balloon Launcher"},{weather,"Weather Machine - Balloon Warz"},
    {4850,"Bucket of Small War Balloons"},{4852,"Bucket of Medium War Balloons"},{4854,"Bucket of Large War Balloons"},
    {4834,"Team Entrance - Punch"},{4836,"Team Entrance - Grow"},{4838,"Team Entrance - Build"},{4858,"Balloon Filling Station"},
    {4860,"Team Shorts - Punch"},{4862,"Team Shorts - Grow"},{4864,"Team Shorts - Build"},{4866,"Team Shirt - Punch"},{4868,"Team Shirt - Grow"},
    {4870,"Team Shirt - Build"},{4872,"Team Pennant - Punch"},{4874,"Team Pennant - Grow"},{4876,"Team Pennant - Build"},{4878,"Bouncy Balloon"},
    {4882,"Towel Rack Checkpoint"},{4884,"Balloon Jammer"},{4886,"Team Bunting - Punch"},{4888,"Team Bunting - Grow"},{4890,"Team Bunting - Build"},
    {4920,"Balloon Throwing Stand"},{4922,"Target"},{4924,"Team Headband - Punch"},{4926,"Team Headband - Grow"},{4928,"Team Headband - Build"},
    {4930,"Red Facepaint"},{4932,"Green Facepaint"},{4934,"Blue Facepaint"},{4936,"Red Floaty Balloon"},{4938,"Green Floaty Balloon"},
    {4940,"Blue Floaty Balloon"},{4942,"Dark Green Wallpaper"},{4944,"Dark Blue Wallpaper"},{170,"Red Block"},{176,"Green Block"},{180,"Blue Block"},
    {510,"Pastel Pink Block"},{516,"Pastel Green Block"},{520,"Pastel Blue Block"},{2014,"Dark Red Block"},{2020,"Dark Green Block"},{2024,"Dark Blue Block"},
    {558,"Red Wallpaper"},{564,"Green Wallpaper"},{568,"Blue Wallpaper"},{2496,"Pastel Pink Wallpaper"},{2502,"Pastel Green Wallpaper"},
    {2506,"Pastel Blue Wallpaper"},{2962,"Dark Red Wallpaper"}};
inline unsigned verify_names(const std::vector<std::string>& names) {
    unsigned bad=0;
    for(const auto& [id,name]:catalog_names)
        if(id>=names.size() || names[id]!=name) { log(std::string("CATALOG balloon machine id ")+std::to_string(id)+" is not "+name); ++bad; }
    return bad;
}

// ---- state ----
inline uint32_t total(unsigned index) { const auto* e=extra(index,extra_kind); return e && e->size()>=6?wire::at32(e->data()+1):0; }
inline int team(unsigned index) { const auto* e=extra(index,extra_kind); return e && e->size()>=6?(*e)[5]:0; }
inline void set_state(unsigned index,uint32_t rarity,int owner) {
    wire::Writer e(6); e.u8(extra_kind); e.u32(rarity); e.u8(uint8_t(owner));
    set_extra(index,e.data); changed(index);
}
inline uint32_t converted(const Session& s) { const auto f=s.progress.stats.find(stat_converted); return f==s.progress.stats.end()?0:f->second; }
inline float melt_chance(uint32_t rarity) { return rarity>safe_total?float(rarity-safe_total)*.001f:0.f; }

// ---- prizes ----
using Table=std::vector<std::pair<uint16_t,int>>;
inline uint16_t draw(const Table& rows) {         // CWeightRand::GetRandom
    int sum=0;
    for(const auto& [id,weight]:rows) sum+=weight;
    int roll=side::random(sum);
    for(const auto& [id,weight]:rows) { if(roll<weight) return id; roll-=weight; }
    return rows.back().first;
}
inline void add(Table& to,const Table& more) { to.insert(to.end(),more.begin(),more.end()); }
inline Table melt_table(float chance,int team) {  // GetTieredItem @004d3f80
    static const Table teams[]={{{4886,4000},{4872,4000},{4866,2000},{4834,1000}},{{4888,4000},{4874,4000},{4868,2000},{4836,1000}},
                                {{4890,4000},{4876,4000},{4870,2000},{4838,1000}}};
    Table t{{4922,4000},{4878,3000}};
    if(team>=1 && team<=3) add(t,teams[team-1]);
    const int extra=int(std::floor(chance))*5;    // 0092f698 5.0, 0092f69c 300.0, 0092f6a0 50.0
    add(t,{{4884,extra+300},{weather,extra+50}});
    return t;
}
inline Table fragment_table(int count,int team) { // GetItemFromFagments @004d4280
    static const Table teams[]={{{4930,2000},{4924,2000}},{{4932,2000},{4926,2000}},{{4934,2000},{4928,2000}}};
    Table t{{4848,500},{4920,2000},{4882,1000},{4842,count*15+200},{4856,count*10+100},{launcher,count*5+10}};
    if(team>=1 && team<=3) add(t,teams[team-1]);
    return t;
}
inline Table prize_table(int team) {              // GetPrizeForContribution @004d4400
    static const Table teams[]={
        {{170,100},{510,100},{2014,80},{558,70},{2496,80},{2962,70},{4872,80},{4860,70},{4834,50},{4936,2}},
        {{176,100},{516,100},{2020,80},{564,70},{2502,80},{4942,70},{4874,80},{4862,70},{4836,50},{4938,2}},
        {{180,100},{520,100},{2024,80},{568,70},{2506,80},{4944,70},{4876,80},{4864,70},{4838,50},{4940,2}}};
    Table t{{4848,40},{4922,80},{4858,10}};
    if(team>=1 && team<=3) add(t,teams[team-1]);
    return t;
}
// GetItemCountFed @004d46e0 and GetItemCountFragmentFed @004d4840
inline unsigned amount(uint16_t item,bool from_fragments) {
    const auto range=[](int a,int b) { return unsigned(side::random_range(a,b)); };
    switch(item) {
        case 4844: return from_fragments?range(5,10):range(5,12);
        case 4846: return range(2,8);
        case 4848: return from_fragments?range(10,30):range(5,10);
        case 4872: case 4874: case 4876: return range(1,2);
        case 4886: case 4888: case 4890: case 170: case 176: case 180: case 510: case 516: case 520: case 2014: case 2020: case 2024: return range(2,6);
        case 558: case 564: case 568: case 2496: case 2502: case 2506: case 2962: case 4942: case 4944: return range(2,4);
    }
    return 1;
}
// GiveIntermediateItem @004d5220: one draw of balloons for every 200 rarity.
inline bool give_balloons(ENetPeer* peer,Session& s,uint32_t before,uint32_t after) {
    const int draws=int(after/batch)-int(before/batch);
    if(draws<1) return false;
    static const Table sizes{{4844,60},{4846,35},{4848,5}};
    std::map<uint16_t,unsigned> made;
    for(int n=0;n<draws;++n) {
        const auto id=draw(sizes);
        made[id]+=unsigned(id==4844?side::random_range(5,10):id==4846?side::random_range(2,8):side::random_range(1,5));
    }
    for(const uint16_t id:{uint16_t(4844),uint16_t(4846),uint16_t(4848)}) if(const auto at=made.find(id); at!=made.end() && at->second>100) {
        made[uint16_t(4850+(id-4844))]=at->second/100;       // a bucket holds a hundred
        at->second%=100;
        if(!at->second) made.erase(at);
    }
    std::string line="The `5Balloon-O-Matic`` has enough rarity. It whirs to life and creates";
    bool first=true;
    for(const auto& [id,count]:made) {
        side::give(peer,s,id,count);
        line+=(first?" ":", ")+std::to_string(count)+" "+item_name(id)+(count!=1 && id<=4848?"s":"");
        first=false;
    }
    say(peer,line+".");
    return true;
}
inline bool give_prizes(ENetPeer* peer,Session& s,uint32_t before,uint32_t after) { // GiveContribPrizes @004d49a0
    const int prizes=int(after/prize_step)-int(before/prize_step);
    for(int n=0;n<prizes;++n) {
        const auto id=draw(prize_table(faction_warz::faction(s))); const auto count=amount(id,false);
        side::give(peer,s,id,count);
        say(peer,"Congratulations! You converted 8,000 rarity to balloons.\n`2BONUS``: "+std::to_string(count)+" "+item_name(id));
    }
    return prizes>0;
}
inline void melt_down(unsigned index,float chance) {
    const int owner=team(index), x=int(index%100), y=int(index/100);
    side::set_tile(index,destroyed); side::publish(index);
    side::world_effect(7,side::centre(size_t(index)));
    side::world_sfx("audio/explode.wav");
    gameplay::Result r;
    for(int n=side::random_range(2,6);n>0;--n) {
        const auto id=draw(melt_table(chance,owner));
        game().spawn_scattered(r,x,y,id,amount(id,false));
        if(id==weather) side::global_say("`8*** A Weather machine just got dropped in the world ``"+travel::world());
    }
    for(const auto& packet:r.packets) side::world_packet(packet);
}
inline void fed(ENetPeer* peer,Session& s,unsigned index,uint32_t value) { // OnBalloonOMaticFed @004d77f0
    const auto before=converted(s), after=before+value;
    s.progress.stats[stat_converted]=after;
    const bool balloons=give_balloons(peer,s,before,after), prize=give_prizes(peer,s,before,after);
    if(!balloons && !prize) say(peer,"You'll need more rarity to create some balloons.");
    const float chance=melt_chance(total(index));
    if(chance>0 && float(side::random(1000000))*.0001f<=chance) melt_down(index,chance);
}
inline void fed_fragments(ENetPeer* peer,Session& s,int count) {           // OnBalloonOMaticFragmentFed @004d6bb0
    const int mine=faction_warz::faction(s);
    if(!mine) return;
    const auto id=draw(fragment_table(count,mine));
    const auto n=amount(id,true);
    side::give(peer,s,id,n);
    say(peer,"The `5Balloon-O-Matic`` converted your fragments to "+std::to_string(n)+" "+item_name(id));
    if(id==launcher) side::global_say(s.name+" just got a launcher");
}

// ---- dialogs ----
inline bool accepted(uint16_t item) {
    return item==fragment || item==world_lock || (!(game().flags_of(item)&0x8400) && game().rarity_of(item)<=200);
}
inline unsigned rarity(uint16_t item) { return item==world_lock?unsigned(world_lock_rarity):game().rarity_of(item); }
inline std::string info(const Session& s,unsigned index) {
    std::string out=icon_header(machine,"Balloon-O-Matic")+"add_spacer|small|\n";
    const float chance=melt_chance(total(index));
    if(chance>0) out+=std::string("add_textbox|`4WARNING``|left|\nadd_textbox|")
        +(chance<25?"`9Overheating!``":chance<35?"`6Overheating! High chance of Melt Down!``":"`8Melt Down Imminent!``")+"|left|\n";
    return out+"add_spacer|small|\nadd_textbox|Use this to convert any item with a rarity below 200 into war balloons."
        " It takes 200 rarity worth of any items to create some balloons.|left|\nadd_textbox|If you give extras, they will be stored in the cloud and will be accessible from any `5Balloon-O-Matic``.|left|\n"
        "add_textbox|Just tap items on me to convert them. | left | \nadd_textbox|Every 8,000 rarity I will create something special.|left|\n"
        "add_textbox|You have currently converted "+faction_warz::money(converted(s))+" rarity into balloons.|left|\nend_dialog|balloono_matic|Thanks for the info!||\n";
}
inline void use(ENetPeer* peer,Session& s,unsigned index,uint16_t item) {
    const auto refuse=[&](const char* text) { bubble(peer,s,std::string("`5[`2")+text+"``]``"); };
    if(!faction_warz::running()) return refuse("This only works during Balloon Warz");
    if(!team(index)) return refuse("This is not functioning");
    if(team(index)!=faction_warz::faction(s)) { bubble(peer,s,"`5[`2Go use your own team's`` Balloon-O-Matic!]``"); return; }
    if(item==32) { show(peer,info(s,index)); return; }
    if(tile_distance(s,index)>=4) return refuse("I'll need to get closer");
    if(!accepted(item)) return refuse("That item is just too valuable convert to balloons");
    const auto have=s.inventory.quantity(item);
    if(!have) return refuse("You don't have that item anymore");
    // Fragments skip the two rarity lines.
    show(peer,"set_default_color|`o\nadd_label_with_icon|big|`wGive "+item_name(item)+"``|left|"+std::to_string(item)+"|\n"
        +(item==fragment?"":"add_textbox|Those have "+std::to_string(rarity(item))+" rarity, and you have "+std::to_string(have)+" of them.|left|\n"
            "add_textbox|Currently you have "+std::to_string(converted(s)%batch)+" rarity stored from last time.|left|\n")
        +"add_textbox|How many do you want to convert?|left|\nadd_text_input|count||"+std::to_string(have)+"|5|\nembed_data|itemID|"+std::to_string(item)
        +"\nembed_data|tileX|"+std::to_string(index%100)+"\nembed_data|tileY|"+std::to_string(index/100)+"\nend_dialog|balloono_matic|Cancel|OK|\n");
}
inline void finish(ENetPeer* peer,Session& s,const Fields& f) { // HandleBalloonOMatic @00663870
    const auto refuse=[&](const char* text) { bubble(peer,s,std::string("`5[`2")+text+"``]``"); };
    long long item=0, count=0, x=0, y=0;
    if(!integer(value(f,"itemID"),item)) return;               // the info page has nothing to answer
    if(!integer(value(f,"count"),count) || !integer(value(f,"tileX"),x) || !integer(value(f,"tileY"),y)) return;
    if(!faction_warz::running()) return refuse("This only works during Balloon Warz");
    if(x<0 || y<0 || x>=100 || y>=60 || item<=0 || item>65535) return;
    const auto index=unsigned(y*100+x);
    if(game().foreground[index]!=machine) return refuse("Item does not exist anymore!");
    if(!count) return;
    if(count<0) { bubble(peer,s,"Nice try, kiddo."); return; }
    // The tap checks are repeated here, since the reply is the client's word. [S]
    if(!team(index) || team(index)!=faction_warz::faction(s) || tile_distance(s,index)>=4) return;
    const auto id=uint16_t(item);
    if(!accepted(id)) return refuse("That item is just too valuable to feed");
    if((long long)s.inventory.quantity(id)<count) return refuse("You don't have that many!");
    take(peer,s,id,unsigned(count));
    if(id==fragment) { fed_fragments(peer,s,int(count)); return; }
    const auto value=uint32_t(rarity(id)*unsigned(count));
    set_state(index,total(index)+value,team(index));
    fed(peer,s,index,value);
}

// ---- hooks ----
inline bool tile(ENetPeer* peer,Session& s,uint32_t tool,uint32_t x,uint32_t y) {
    if(x>=100 || y>=60 || s.respawn_at || tool>65535 || tool==18) return false;
    const auto index=unsigned(y*100+x); const auto item=uint16_t(tool);
    const auto fg=game().foreground[index];
    if(fg==machine) {
        if(tool!=32 && (!within_reach(s,int(x),int(y)) || !s.inventory.quantity(item))) return false;
        use(peer,s,index,item);
        if(tool!=32) families::reconcile(peer,s,index);
        return true;
    }
    if(item!=machine || fg || !s.inventory.quantity(machine)) return false;
    // HandleTileChangeRequest @005afa70: a new machine needs the war and a team.
    if(!faction_warz::running()) bubble(peer,s,"This can only be placed when the war is running!");
    else if(!faction_warz::faction(s)) bubble(peer,s,"You need to be at least `9Level 10`` or a `9Supporter`` to use this!");
    else return false;
    families::reconcile(peer,s,index);
    return true;
}
inline void after_edit(Session& s,const gameplay::Result& r) {   // the new machine belongs to the placer's team
    if(r.placed_index>=0 && game().foreground[size_t(r.placed_index)]==machine) set_state(unsigned(r.placed_index),0,faction_warz::faction(s));
}
inline bool reply(ENetPeer* peer,Session& s,const Fields& f) {
    if(value(f,"dialog_name")!="balloono_matic") return false;
    finish(peer,s,f);
    return true;
}
inline void self_test() {
    using side::expect;
    const int kept=faction_warz::forced; faction_warz::forced=faction_warz::unavailable;
    {
        side::TestWorld t("MATICTEST",{{machine,103}});
        Session a; auto* p=t.add(a,811,"Mia",20,20); a.level=10; a.inventory.slots=100;
        a.inventory.add(machine,1); a.inventory.add(170,200);
        worlds.base.item_rarity[170]=room().game.item_rarity[170]=100;
        expect(tile(p,a,machine,21,20) && t.sent("when the war is running"),"machine outside the war");
        faction_warz::forced=faction_warz::war;
        faction_warz::score(a).faction=0;
        expect(tile(p,a,machine,21,20) && t.sent("at least `9Level 10``"),"machine without a team");
        faction_warz::score(a).faction=1;
        expect(!tile(p,a,machine,21,20),"machine may be placed");
        gameplay::Result r; r.placed_index=2021; game().foreground[2021]=machine; after_edit(a,r);
        expect(team(2021)==1 && !total(2021),"machine team");
        faction_warz::score(a).faction=2;
        expect(tile(p,a,170,21,20) && t.sent("Go use your own team's"),"other team");
        faction_warz::score(a).faction=1;
        t.out.clear(); expect(tile(p,a,170,21,20) && t.sent("Those have 100 rarity, and you have 200 of them."),"feed dialog");
        const Fields f{{"dialog_name","balloono_matic"},{"itemID","170"},{"count","1"},{"tileX","21"},{"tileY","20"}};
        expect(reply(p,a,f) && total(2021)==100 && converted(a)==100 && t.sent("You'll need more rarity"),"first half");
        reply(p,a,f);
        expect(converted(a)==200 && t.sent("whirs to life and creates"),"200 rarity make balloons");
        auto more=f; more["count"]="78"; t.out.clear(); reply(p,a,more);
        expect(converted(a)==8000 && a.inventory.quantity(170)>=120 && t.sent("`2BONUS``"),"8,000 rarity prize");
        more["count"]="-1"; reply(p,a,more); expect(t.sent("Nice try, kiddo."),"negative count");
        set_state(2021,130000,1);
        expect(info(a,2021).find("High chance")!=std::string::npos,"heat warning");
        melt_down(2021,30); expect(game().foreground[2021]==destroyed && t.sent("audio/explode.wav"),"melt down");
        expect(melt_table(10,2).back().second==100 && melt_table(10,2)[2].first==4888,"melt weights");
        expect(amount(launcher,true)==1,"one launcher");
    }
    faction_warz::clear(); faction_warz::forced=kept;
}
} // namespace balloonomatic
