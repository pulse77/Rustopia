// SPDX-License-Identifier: MIT
#pragma once
// Telephone (tile 3898) and the Sales-Man phone shops.
// Wrench: ClientDialog::OnRequestEditTile @00624d50 -> OnUseTelephone(tile,-2,-1)
// @006960a0 -> Telephone::MakeTelephonePage @006fb480; dialog `phonecall` ->
// ClientDialog::HandleTelephoneDialog @00696210 -> Telephone::HandleCallClick
// @006f5360. Call table and the four SalesmanDef shops: Telephone::Telephone
// @006f0b50. Shops: GenerateSalesmanPage @006ef2f0, ListSalesmanOptions
// @006ee8f0, HandleSalesmanBuy @006ec360, SalesmanDef::GetSalesPrice @006eba70.
// Prize odds: GetSurgeryPrizeList @00709e20 (= surgery::prizes),
// GetWolfPrizeList @008ab0b0, GetChemSynthPrizes @00631490 (g_chemPrizes, the
// Zombie Defense list), GetCookingPrizeList @00638960. Strings are the
// reference literals (read from the binary where the decompile hid them).
// Not done: Crazy Jim's quest pages (call types 1, 2, 3, 7, 8, 9, 11:
// GenerateDailyQuestPage / GenerateGoalsPage / GenerateEpicQuestPage /
// GenerateWeeklyGoalsPage) render only their header and Back button; the
// item-throw animations (ThrowItemAtPlayerFromPosition) have no known 5.63
// packet here, so items go straight to the backpack; EarnQuestProgress(6) for
// Growtoken purchases has no quest system to feed.

namespace salesman {
constexpr uint16_t telephone=3898, growtoken=1486, shwag_standee=4358, shwag_shades=4360,
    big_lock=204, pizza=964;
constexpr int sales_man=53785, dial_page=-2, disconnected=-1, riddle=41100, warehouse=-7;

inline const std::pair<uint16_t,const char*> catalog_names[]={
    {3898,"Telephone"},{1486,"Growtoken"},{4358,"Sales-Man Standee"},{4360,"Sales Shades"},
    {4298,"Caduceus"},{4300,"Golden Caduceus"},{4354,"Wolf Ticket"},{4356,"Enchanted Wolf Ticket"},
    {4450,"Zombie Brain"},{4452,"Pile of Zombie Brains"},{4612,"Mac n' Cheese Star"},
    {4614,"Plethora Of Mac n' Cheese Stars"},{204,"Big Lock"},{964,"Pizza"},
    // Call icons.
    {774,"Traffic Barricade"},{764,"g-Virus"},{3902,"Crazy Jim"},{1226,"Evil Eye"},
    {3090,"Highly Combustible Box"},{3802,"Globe"},{2354,"Villain Portrait - Kat 5"},{780,"Biohazard Sign"},
    // Wolf prizes.
    {124,"Red Coat"},{1188,"Wolfman Mask"},{3774,"No-Face"},{3538,"Howling Wolf Emblem"},{3136,"Wolfy Block"},
    {3176,"Anvil"},{2996,"Wolf Totem"},{2998,"Dire Wolf Mask"},{2992,"Wolf Whistle"},{2984,"Riding War Wolf"},
    {2986,"Wolf Tamer's Glove"},{3250,"Riding Winter Wolf"},{4342,"Massive Fang"},{4344,"Howler"},
    {4346,"Fuzzy Pants"},{4348,"Gemmin' Juice"},{4350,"Wolf Skull Shoulders"},{4352,"Wolf Gate"},
    // Zombie Defense prizes.
    {4492,"Chainlink Fence"},{4494,"Z.D.F. Fence"},{4482,"Objective Marker"},{4466,"Barricaded Door"},
    {4472,"Retinal Scan Data Repository"},{4460,"Zombie Defense Force Pants"},{4456,"Zombie Defense Force Helmet"},
    {4458,"Zombie Defense Force Uniform"},{4462,"Camouflage Facepaint"},{4538,"Bridle Design"},{4464,"AK-8087"},
    {4478,"Zombie Hound"},
    // Cooking prizes.
    {4616,"Mac n' Cheese Star Block"},{4504,"Chef's Pants"},{4500,"Chef's Whites"},{4502,"Chef's Cap"},
    {4498,"Commercial Oven"},{4506,"Butcher Knife"},
};

// ---- Prize odds (CMiniWeightRand insertion order) --------------------------
using Odds=std::pair<uint16_t,int>;
inline const Odds wolf_prizes[]={ // GetWolfPrizeList @008ab0b0
    {124,100},{1188,100},{3774,5},{3538,50},{3136,200},{3176,2},{2996,100},{2998,50},{2992,10},
    {2984,10},{2986,10},{3250,10},{4342,100},{4344,2},{4346,100},{4348,10},{4350,5},{4352,50}};
inline const Odds zombie_prizes[]={ // GetChemSynthPrizes @00631490 (g_chemPrizes)
    {4492,1000},{4494,800},{4482,500},{4466,400},{4472,400},{4460,300},{4456,200},{4458,200},
    {4462,100},{4538,100},{4464,50},{4478,10}};
inline const Odds cooking_prizes[]={ // GetCookingPrizeList @00638960
    {4616,1},{4504,10},{4500,20},{4502,30},{4498,50},{4506,100}};

// ---- SalesmanDef (Telephone::Telephone @006f0b50) ---------------------------
struct Def {
    int list_page, confirm_page, done_page;           // +0x20 +0x24 +0x28
    const Odds* odds; size_t odds_count;               // CMiniWeightRand
    unsigned min_ratio, step, multiplier;              // +0x2c +0x30 +0x34
    uint16_t small, big;                               // +0x38 +0x3c (1 big = 100 small)
    unsigned growtoken_price;                          // +0x40
    const char* plural; const char* suffix; const char* scaling; // +0x48 +0x50 +0x58
    bool direct;                                       // +0x60
};
inline const Def defs[]={
    {-16,-18,-19,surgery::prizes,std::size(surgery::prizes),200,100,1,4298,4300,100,"Caducei","Cd","12,300Cd",false},
    {-17,-20,-21,wolf_prizes,std::size(wolf_prizes),20,10,1,4354,4356,20,"Wolf Tickets","WT","5000WT",false},
    {-25,-23,-24,zombie_prizes,std::size(zombie_prizes),0,1,5,4450,4452,300,"Zombie Brains","ZB","5,000ZB",false},
    {-26,-27,-28,cooking_prizes,std::size(cooking_prizes),0,1,1,4612,4614,100,"Mac n' Cheese Stars","MC","100MC",true},
};
inline unsigned odds_of(const Def& d,uint16_t item) {
    for(size_t i=0;i<d.odds_count;++i) if(d.odds[i].first==item) return unsigned(d.odds[i].second);
    return 0;
}
inline unsigned total_odds(const Def& d) {
    unsigned t=0; for(size_t i=0;i<d.odds_count;++i) t+=unsigned(d.odds[i].second);
    return t;
}
// SalesmanDef::GetSalesPrice @006eba70.
inline unsigned price(const Def& d,uint16_t item) {
    if(item==growtoken) return d.growtoken_price;
    const unsigned odds=odds_of(d,item);
    if(!odds) return 0;
    if(d.direct) { const unsigned p=odds*d.multiplier; return p-p%d.step; }
    const unsigned ratio=total_odds(d)/odds;
    if(ratio<d.min_ratio) return 0;
    const unsigned p=ratio*d.multiplier;
    return p-p%d.step;
}
// FloatToMoney @0049ea00: whole number with thousands separators.
inline std::string money(int64_t n) {
    std::string digits=std::to_string(n<0?-n:n), out;
    for(size_t i=0;i<digits.size();++i) {
        if(i && (digits.size()-i)%3==0) out+=',';
        out+=digits[i];
    }
    return (n<0?"-":"")+out;
}
inline unsigned tokens(const gameplay::Inventory& bag,const Def& d) { return bag.quantity(d.big)*100u+bag.quantity(d.small); }
inline bool has_room(const gameplay::Inventory& bag,uint16_t item) { auto copy=bag; return copy.add(item,1); }

// ---- Call table -------------------------------------------------------------
// PhoneCallChoice: condition 1 = needs >= call price of the call item, 2 = has
// fewer; action 0 = open target (-1: just hang up), 1 = "<CLICK>", 2 = buy
// (pay call price, get amount x item, bubble response), 3 = open target with
// `response` as the page text.
struct Choice { const char* text; int target; int condition=0, action=0; unsigned amount=0; uint16_t item=0; const char* response=""; };
struct Call { int num; const char* title; uint16_t icon; const char* text; int type; int sub; unsigned price; uint16_t price_item; std::vector<Choice> choices; };
inline const std::vector<Call>& calls() {
    static const std::vector<Call> table={
        {-1,"Disconnected",774,"The number you have tried to reach is disconnected. Please check yourself before you wreck yourself.",0,0,0,0,{}},
        {-2,"Telephone",3898,"Dial a number to call somebody in Growtopia. Phone numbers have 5 digits. Most numbers are not in service!",0,0,0,0,{}},
        {0,"Operator",3898,"Operator! Who would you like to be connected to?",6,0,0,0,{}},
        {-9,"Operator",3898,"You wanna talk to Locke, that old coot? Well for sure I don't know where he is, but if YOU happen to find him, you be sure to ask him about `3Old Gertie``! Maybe that'll remind him of where his bread is buttered. Ah, we had good times once upon a blue moon... that jerk.",0,0,0,0,{}},
        {2893,"GrowTech Pharma",764,"GrowTech Pharmaceuticals. Press 2 to hear a list of reasons why you should have pressed 3. Press 3 to press 2. Press 4 if you're a rebel.",0,0,0,0,
            {{"*BOOP* 2",-13},{"*BEEP* 3",-13},{"*BAHP* 4",-14},{"0 for a representative",-15}}},
        {-13,"Reasons you should have pressed 3",764,"1. The 3 button is easier for an average thumb to reach than the 2 button.<CR>2. Since we just said that pressing 2 was going to do nothing but give a list of reasons to press 3.<CR>3. Pressing 3 is equivalent to pressing 2, but it's more exciting by exactly 1.",0,0,0,0,
            {{"Press * to return to main menu",2893}}},
        {-14,"You're a rebel",764,"Get a job, you hippie.",0,0,0,0,{}},
        {-15,"Representative",764,"We're sorry, all our representatives are currently assisting nobody at all, but they don't feel like assisting you either. Please hold for the next operator that feels like talking to you.",0,0,0,0,
            {{"<keep waiting>",-15}}},
        {12345,"Crazy Jim's Quest Emporium",3902,"HEEEEYYY there Growtopian! I'm Crazy Jim, and my quests are so crazy they're KERRRRAAAAZZY!! And that is clearly very crazy, so please, be cautious around them. What can I do ya for, partner?",0,0,0,0,
            {{"Daily Quest",-3},{"Goals",-4},{"Epic Quests",-5},{"Biweekly Soul Quests",-29}}},
        {-3,"Crazy Jim's Daily Quest",3902,"",1,0,0,0,{{"Back",12345}}},
        {-4,"Crazy Jim: Life Coach",3902,"",2,0,0,0,{{"Back",12345}}},
        {-5,"Crazy Jim's Epic Quests",3902,"",3,0,0,0,{{"Back",12345}}},
        {-29,"Crazy Jim's Soul Stone Quest",3902,"",11,0,0,0,{{"Back",12345}}},
        {-10,"Crazy Jim Believes In You!",3902,"",7,0,0,0,{}},
        {-11,"Crazy Jim: Delivery",3902,"",9,0,0,0,{}},
        {-12,"Crazy Jim: Goal Complete!",3902,"",8,0,0,0,{}},
        // RT_SERVER_PROTOCOL >= 0x1a wording (5.63 is far past it).
        {30912,"Growtopizza",964,"Hello, this is Growtopizza, we cook 'em when you book 'em. What would you like to order, sir or ma'am?",0,0,0,0,
            {{"1 Slice of Supreme With Cheese<CR>(costs 1 Big Lock)",-6}}},
        {-6,"Growtopizza",964,"Your total comes to 1 Big Lock. Will that be all tonight?",4,0,1,big_lock,
            {{"Thank you!",-1,1,2,1,pizza,"Wow, that's fast delivery!"},
             {"Nevermind",30912,0,3,0,0,"Okay, then what would you like, sir or ma'am?"}}},
        {41100,"Mysterious Voice",1226,"<there's a low growl on the line. Every few seconds, something thumps in the background. You can hear ragged, hungry breathing. After several seconds, a crackling computerized voice recites a series of letters><CR><CR>. . . .",5,0,0,0,{}},
        {-7,"Warehouse",3090,"Yup, this is the warehouse. Whatcha need?",0,0,0,0,{{"Uh, nothing.",-1}}},
        {53785,"Sales-Man",4358,"It is I, Sales-Man, savior of the wealthy! Let me rescue you from your riches. What would you like to buy today?",0,0,0,0,
            {{"Surgery Items",-16},{"Wolfworld Items",-17},{"Zombie Defense Items",-25},{"Cooking Items",-26}}},
        {-16,"Sales-Man: Surgery",4358,"Excellent! I'm happy to sell you rare and precious Surgery prizes in exchange for Caduceus medals.",10,1,0,0,{{"Back",53785}}},
        {-17,"Sales-Man: Wolfworld",4358,"Excellent! I'm happy to sell you rare and precious Wolfworld prizes in exchange for Wolf Tickets.",10,2,0,0,{{"Back",53785}}},
        {-25,"Sales-Man: Zombie Defense",4358,"Excellent! I'm happy to sell you Zombie Defense supplies in exchange for Zombie Brains.",10,3,0,0,{{"Back",53785}}},
        {-26,"Sales-Man: Cooking",4358,"Excellent! I'm happy to sell you Cooking supplies in exchange for Mac n' Cheese Stars.",10,4,0,0,{{"Back",53785}}},
        {-18,"Sales-Man",4358,"",10,10,0,0,{}},{-19,"Sales-Man",4358,"",10,11,0,0,{}},
        {-20,"Sales-Man",4358,"",10,12,0,0,{}},{-21,"Sales-Man",4358,"",10,13,0,0,{}},
        {-23,"Sales-Man",4358,"",10,14,0,0,{}},{-24,"Sales-Man",4358,"",10,15,0,0,{}},
        {-27,"Sales-Man",4358,"",10,16,0,0,{}},{-28,"Sales-Man",4358,"",10,17,0,0,{}},
        {77777,"Nobody",3898,"There's nobody there. I know, it really seemed like 77777 would be a valid phone number, didn't it? Sorry, it's not. You just wasted 3 seconds of your life. And now you're wasting like 5 more reading this text. Anyway, have fun playing Growtopia! We put in goofy stuff like this just to amuse you!",0,0,0,0,
            {{"We are not amused",-1}}},
        {90210,"Beverly Hills",3802,"Hello, this is Beverly Hills. How may I help you?",0,0,0,0,{{"Um, the city?",-8},{"Nothing, thanks",-1}}},
        {-8,"Beverly Hills",2354,"No! Why does everyone ask that? Beverly is a name, you know. I am Beverly. Of the Hills family. Please stop calling us!",0,0,0,0,{}},
        // Not reachable by dialing; kept with the table.
        {-22,"Lines Are Down",780,"You just hear an eerie buzzing noise. I guess the phone lines don't work so well during a zombie apocalypse.",0,0,0,0,{}},
    };
    return table;
}
inline const Call* call(int num) {
    for(const auto& c:calls()) if(c.num==num) return &c;
    return nullptr;
}
inline bool condition_met(const Choice& ch,const Call& c,const gameplay::Inventory& bag) {
    if(ch.condition==1) return bag.quantity(c.price_item)>=c.price;
    if(ch.condition==2) return bag.quantity(c.price_item)<c.price;
    return true;
}
// RiddleText @006eb1e0: ROT13 of one word, chosen by the last two digits.
inline std::string riddle_text(int last_two) {
    static const char* words[]={"ITS","DANGEROUS","TO","GO","ALONE","TAKE","THIS","AND","SMASH","THE",
        "LEFTWARD","JELLYFISH","WHICH","IS","ATOP","THE","WHITE","DOOR","!"};
    std::string w=words[((last_two%19)+19)%19];
    for(char& c:w) {
        if((c>='a' && c<='m') || (c>='A' && c<='M')) c=char(c+13);
        else if((c>='n' && c<='z') || (c>='N' && c<='Z')) c=char(c-13);
    }
    return w+". . . .";
}

using NameFn=std::function<std::string(uint16_t)>;
using FlagFn=std::function<bool(uint16_t)>; // true = HOLIDAY item flag 0x4000 (not sold)
// ListSalesmanOptions @006ee8f0.
inline std::string list_options(const Def& d,const gameplay::Inventory& bag,const FlagFn& holiday) {
    std::string out="add_smalltext|You currently have "+money(tokens(bag,d))+" "+d.plural+".|left|\n"
        "add_spacer|small|\ntext_scaling_string|"+std::string(d.scaling)+"|\n";
    auto button=[&](uint16_t item,unsigned p) {
        const auto id=std::to_string(item);
        out+="add_button_with_icon|buy"+id+"|"+money(p)+d.suffix+"|noflags|"+id+"||\n";
    };
    for(size_t i=0;i<d.odds_count;++i) {
        const auto item=d.odds[i].first;
        const auto p=price(d,item);
        if(item && p && !holiday(item)) button(item,p);
    }
    button(growtoken,d.growtoken_price);
    return out+"add_button_with_icon||END_LIST|noflags|0||\n";
}
// GenerateSalesmanPage @006ef2f0: list page, or the buy confirmation.
inline std::string salesman_page(int num,int item,const gameplay::Inventory& bag,const NameFn& name,const FlagFn& holiday) {
    for(const auto& d:defs) {
        if(d.list_page==num) return list_options(d,bag,holiday);
        if(d.confirm_page!=num) continue;
        const unsigned p=item>0 && item<65536?price(d,uint16_t(item)):0;
        if(!p || holiday(uint16_t(item)) || name(uint16_t(item)).empty()) return "add_textbox|That item doesn't exist.|left|\n";
        const auto have=tokens(bag,d);
        const auto head="add_textbox|"+name(uint16_t(item))+" costs "+money(p)+" "+d.plural;
        if(have<p) return head+". You only have "+money(have)+" so you can't afford it. Sorry!|left|\nadd_button|back|Back|noflags|0|0|\n";
        if(!has_room(bag,uint16_t(item)))
            return head+". You have "+money(have)+", but you don't have enough inventory space to buy it!|left|\nadd_button|back|Back|noflags|0|0|\n";
        return head+". Are you sure you want to buy it? You have "+money(have)+" "+d.plural+".|left|\n"
            "add_button|yesbuy|Yes, please|noflags|0|0|\nadd_button|no|No, thanks|noflags|0|0|\nembed_data|buyID|"+std::to_string(item)+"\n";
    }
    return "";
}
// MakeTelephonePage @006fb480. `extra` is the clicked choice index of `prev`,
// or the item id for a shop confirmation page.
inline std::string page(int num,int prev,int extra,int x,int y,const gameplay::Inventory& bag,uint32_t user,
                        const NameFn& name,const FlagFn& holiday) {
    int riddle_digits=0;
    if(num>=riddle && num<riddle+100) { riddle_digits=num%100; num=riddle_digits==int(user%100)?riddle:warehouse; }
    const Call* c=call(num);
    if(!c) c=call(disconnected);
    const Call* p=call(prev);
    const Choice* came_by=p && extra>=0 && size_t(extra)<p->choices.size()?&p->choices[size_t(extra)]:nullptr;
    std::string out="set_default_color|`o\nadd_label_with_icon|big|`w"+std::string(c->title)+"``|left|"+std::to_string(c->icon)
        +"|\nembed_data|tilex|"+std::to_string(x)+"\nembed_data|tiley|"+std::to_string(y)+"\nembed_data|num|"+std::to_string(num)+"\n";
    if(came_by && came_by->action==3) out+="add_textbox|"+std::string(came_by->response)+"|left|\n";
    else if(c->type==1 || c->type==2 || c->type==3 || c->type==7 || c->type==8 || c->type==9 || c->type==11) {
        // Crazy Jim's generated quest pages: not implemented (see header).
    } else {
        out+="add_textbox|"+std::string(c->text);
        if(c->type==5) out+=riddle_text(riddle_digits);
        out+="|left|\n";
        if(c->type==6) out+="add_text_input|operator|||32|\nadd_button|operdial|Connect Me|noflags|0|0|\n";
        if(c->type==10) out+=salesman_page(c->num,extra,bag,name,holiday);
    }
    if(c->type==4)
        out+="add_smalltext|`6You have "+std::to_string(bag.quantity(c->price_item))+" "+name(c->price_item)+".``|left|\n";
    if(num==dial_page) return out+"add_text_input|dial|Phone #||5|\nend_dialog|phonecall|Hang Up|Dial|\n";
    for(size_t i=0;i<c->choices.size();++i)
        if(condition_met(c->choices[i],*c,bag))
            out+="add_button|chc"+std::to_string(i)+"|"+c->choices[i].text+"|noflags|0|0|\n";
    return out+"end_dialog|phonecall|Hang Up||\n";
}
// Operator lookup (HandleCallClick, call type 6), lower-cased input.
inline int operator_number(std::string who) {
    for(char& ch:who) ch=char(std::tolower(static_cast<unsigned char>(ch)));
    if(who=="locke") return -9;
    if(who=="crazy jim") return 12345;
    if(who=="beverly hills") return 90210;
    if(who=="growtopizza") return 30912;
    return disconnected;
}
// Dial validation (HandleCallClick, page -2): returns the number, or -1 with
// the talk-bubble text.
inline int dial(const std::string& text,std::string& error) {
    if(text.size()!=5) { error="Phone numbers have 5 digits, try harder!"; return -1; }
    if(text.find_first_not_of("0123456789")!=std::string::npos) { error="Phone numbers are NUMBERS."; return -1; }
    return std::stoi(text);
}
// HandleSalesmanBuy @006ec360 payment: big tokens pay whole hundreds first;
// if the small tokens still fall short one more big token is broken and the
// change comes back as small tokens. Returns false (nothing changed) when the
// player cannot pay or has no room.
inline bool pay(gameplay::Inventory& bag,const Def& d,uint16_t item,unsigned cost) {
    const int big=int(bag.quantity(d.big)), small=int(bag.quantity(d.small));
    if(int(cost)>big*100+small || !has_room(bag,item)) return false;
    int left=int(cost), big_left=big;
    for(;big_left>0 && left>99;left-=100) --big_left;
    if(small<left) {
        if(!big_left) return false; // logged "purchase error" in the reference
        --big_left; left-=100;
    }
    auto next=bag;
    if(big_left<big && !next.remove(d.big,unsigned(big-big_left))) return false;
    if(left>0 && !next.remove(d.small,unsigned(left))) return false;
    if(left<0 && !next.add(d.small,unsigned(-left))) return false; // change over the stack cap: refused (stand-in)
    if(!next.add(item,1)) return false;
    bag=next;
    return true;
}

// ---- Server glue ------------------------------------------------------------
inline std::string strip(std::string v) { if(!v.empty() && v.back()=='|') v.pop_back(); return v; }
inline std::string get(const std::map<std::string,std::string>& f,const std::string& key) {
    auto it=f.find(key); return it==f.end()?"":strip(it->second);
}
inline bool holiday_item(uint16_t id) { return worlds.base.flags_of(id)&0x4000; }
inline std::string name_of(uint16_t id) {
    return id<worlds.base.item_names.size()?worlds.base.item_names[id]:"";
}
// OnUseTelephone @006960a0 / HandleCallClick range check: distance <= 96 px
// (DAT_0093edf0). Measured here between tile centres (inferred: the exact
// player anchor point is not pinned down).
inline bool in_range(const Session& s,int x,int y) {
    const auto t=side::tile_of(s);
    const float dx=float((int(t%100)-x)*32), dy=float((int(t/100)-y)*32);
    return std::sqrt(dx*dx+dy*dy)<=96.f;
}
inline void open(ENetPeer* peer,Session& s,int x,int y,int num,int prev,int extra) {
    if(!in_range(s,x,y)) { side::bubble(peer,s.id,"The phone cord doesn't reach that far!"); return; }
    social::dialog(peer,page(num,prev,extra,x,y,s.inventory,s.user_id(),name_of,holiday_item));
}
inline void buy(ENetPeer* peer,Session& s,const Def& d,const std::string& buy_id) {
    if(!side::digits(buy_id,5)) return;
    const auto item=uint16_t(std::stoi(buy_id));
    if(name_of(item).empty() || holiday_item(item)) return;
    const unsigned cost=price(d,item);
    if(!cost || !pay(s.inventory,d,item,cost)) return;
    side::send_inventory(peer,s);
    side::sfx(peer,"audio/cash_register.wav");
    log("[R] "+printable(s.name)+" buy "+name_of(item)+" for "+std::to_string(cost)+" "+d.plural);
    say(peer,"`3You bought "+name_of(item)+" for "+money(cost)+" "+d.plural+".``");
    if(item==growtoken) return; // EarnQuestProgress(6): no quest system here
    if(d.small==4450 || d.small==4612) return;
    const uint16_t shwag=side::random(2)==0?shwag_shades:shwag_standee;
    // Both console lines are sent with a 1500 ms delay in the reference
    // (sent at once here).
    say(peer,"<`9Sales-Man``> Thanks for the business! I'm gonna throw in a little Sales-Man shwag!");
    say(peer,"[`9Sales-Man tosses you a `2"+name_of(shwag)+"``!``]");
    log("[R] "+printable(s.name)+" gets 1 "+name_of(shwag)+" with purchase");
    side::give(peer,s,shwag,1);
}
// Choice action 2 (Growtopizza), HandleCallClick @006f5360: pay the call
// price, get the item. The console line's separators are inferred.
inline void choice_buy(ENetPeer* peer,Session& s,const Call& c,const Choice& ch) {
    if(s.inventory.quantity(c.price_item)<c.price) return;
    s.inventory.remove(c.price_item,c.price);
    side::send_inventory(peer,s);
    side::give(peer,s,ch.item,ch.amount);
    say(peer,"[`6You spent "+std::to_string(c.price)+" "+name_of(c.price_item)+" to get "+std::to_string(ch.amount)+" "+name_of(ch.item)+"``]");
    if(*ch.response) side::bubble(peer,s.id,ch.response);
    log("PHONE: "+printable(s.name)+" paid "+std::to_string(c.price)+" "+name_of(c.price_item)+" to get "
        +std::to_string(ch.amount)+" "+name_of(ch.item)+" in "+travel::world());
    side::sfx(peer,"audio/cash_register.wav");
}

inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(item!=32 || x<0 || x>=100 || y<0 || y>=60 || s.respawn_at) return false;
    if(room().game.foreground[size_t(y*100+x)]!=telephone) return false;
    open(peer,s,x,y,dial_page,-1,-1);
    return true;
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    if(which!="phonecall") return false;
    const auto tx=get(f,"tilex"), ty=get(f,"tiley"), num_text=get(f,"num");
    if(!side::digits(tx,2) || !side::digits(ty,2)) return true;
    const int x=std::stoi(tx), y=std::stoi(ty);
    if(x>=100 || y>=60 || num_text.empty() || num_text.size()>7
       || num_text.find_first_not_of("-0123456789")!=std::string::npos || num_text.find('-',1)!=std::string::npos) return true;
    const int num=std::stoi(num_text);
    if(room().game.foreground[size_t(y*100+x)]!=telephone) return true;
    if(!in_range(s,x,y)) { side::bubble(peer,s.id,"The phone cord doesn't reach that far!"); return true; }
    if(num==dial_page) {
        std::string error;
        const int dialed=dial(get(f,"dial"),error);
        if(dialed<0) side::bubble(peer,s.id,error); else open(peer,s,x,y,dialed,-1,-1);
        return true;
    }
    const Call* c=call(num);
    if(c && c->type==6) open(peer,s,x,y,operator_number(get(f,"operator")),num,-1);
    const auto button=get(f,"buttonClicked");
    if(button.empty()) return true;
    for(const auto& d:defs) {
        if(num==d.list_page) {
            if(button.rfind("buy",0)!=0 || !side::digits(button.substr(3),5)) open(peer,s,x,y,sales_man,0,-1);
            else open(peer,s,x,y,d.confirm_page,num,std::stoi(button.substr(3)));
            return true;
        }
        if(num==d.confirm_page) {
            if(button=="yesbuy") buy(peer,s,d,get(f,"buyID"));
            else open(peer,s,x,y,d.list_page,num,-1);
            return true;
        }
    }
    if(!c || button.rfind("chc",0)!=0 || button.size()<=3 || !side::digits(button.substr(3),3)) return true;
    const auto index=size_t(std::stoi(button.substr(3)));
    if(index>=c->choices.size() || !condition_met(c->choices[index],*c,s.inventory)) {
        side::bubble(peer,s.id,"Your call got disconnected."); return true;
    }
    const auto& ch=c->choices[index];
    if(ch.action==1) side::bubble(peer,s.id,"<CLICK>");
    else if(ch.action==2) choice_buy(peer,s,*c,ch);
    else if(ch.target!=-1) open(peer,s,x,y,ch.target,num,int(index));
    return true;
}
inline bool command(ENetPeer*,Session&,const std::string&) { return false; }
inline bool use_door(ENetPeer*,Session&,unsigned) { return false; }
inline std::string wrench_extra(const Session&,const Session&) { return ""; }
inline void on_enter(ENetPeer*,Session&) {}
inline void on_leave(ENetPeer*,Session&) {}
inline void on_death(Session&) {}
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}
inline void tick(uint64_t) {}

inline void self_test() {
    auto check=[](bool ok,const char* what) { if(!ok) throw std::runtime_error(std::string("salesman self-test: ")+what); };
    const auto& surgery_def=defs[0]; const auto& wolf=defs[1]; const auto& zombie=defs[2]; const auto& cooking=defs[3];
    check(total_odds(surgery_def)==25349,"surgery odds total");
    // GetSalesPrice: ratio floor, minimum, step and direct mode.
    check(price(surgery_def,1494)==12600,"surgery rare price");     // 25349/2=12674 -> 12600
    check(price(surgery_def,2976)==200,"surgery 100-odds price");   // 253 -> 200
    check(price(surgery_def,1242)==0,"common surgery item unsold"); // 36 < 200
    check(total_odds(wolf)==914 && price(wolf,3176)==450 && price(wolf,124)==0,"wolf prices");
    check(total_odds(zombie)==4060 && price(zombie,4478)==2030 && price(zombie,4492)==20,"zombie prices");
    check(price(cooking,4506)==100 && price(cooking,4616)==1,"cooking direct prices");
    check(price(cooking,growtoken)==100 && price(zombie,growtoken)==300 && price(wolf,9999)==0,"growtoken and unknown");
    check(money(12300)=="12,300" && money(5)=="5" && money(1000000)=="1,000,000","money format");
    // Payment with change.
    gameplay::Inventory bag; bag.slots=30;
    bag.add(4300,2); bag.add(4298,50);
    check(pay(bag,surgery_def,2976,200) && bag.quantity(4300)==0 && bag.quantity(4298)==50 && bag.quantity(2976)==1,"pay whole hundreds");
    gameplay::Inventory b2; b2.slots=30; b2.add(4300,1); b2.add(4298,10);
    check(pay(b2,surgery_def,2976,50) && b2.quantity(4300)==0 && b2.quantity(4298)==60,"break a big token, change back");
    gameplay::Inventory b3; b3.slots=30; b3.add(4298,10);
    check(!pay(b3,surgery_def,2976,200) && b3.quantity(4298)==10,"cannot afford");
    // Pages.
    NameFn name=[](uint16_t id) { return id==2976?std::string("Thing"):id==1486?std::string("Growtoken"):id==204?std::string("Big Lock"):std::string("Item"); };
    FlagFn none=[](uint16_t) { return false; };
    gameplay::Inventory empty; empty.slots=30;
    const auto dial_text=page(-2,-1,-1,4,5,empty,7,name,none);
    check(dial_text.find("add_label_with_icon|big|`wTelephone``|left|3898|\nembed_data|tilex|4\nembed_data|tiley|5\nembed_data|num|-2\n")!=std::string::npos
          && dial_text.find("add_text_input|dial|Phone #||5|\nend_dialog|phonecall|Hang Up|Dial|\n")!=std::string::npos,"dial page");
    const auto sm=page(53785,-1,-1,0,0,empty,7,name,none);
    check(sm.find("add_button|chc0|Surgery Items|noflags|0|0|\n")!=std::string::npos && sm.find("add_button|chc3|Cooking Items|")!=std::string::npos,"sales-man menu");
    const auto list=page(-16,53785,0,0,0,bag,7,name,none);
    check(list.find("add_smalltext|You currently have 50 Caducei.|left|\nadd_spacer|small|\ntext_scaling_string|12,300Cd|\n")!=std::string::npos,"list header");
    check(list.find("add_button_with_icon|buy1494|12,600Cd|noflags|1494||\n")!=std::string::npos
          && list.find("buy1242")==std::string::npos && list.find("add_button_with_icon|buy1486|100Cd|noflags|1486||\n")!=std::string::npos
          && list.find("add_button_with_icon||END_LIST|noflags|0||\nadd_button|chc0|Back|")!=std::string::npos,"list rows");
    check(page(-16,53785,0,0,0,bag,7,name,[](uint16_t id){ return id==1494; }).find("buy1494")==std::string::npos,"holiday items hidden");
    check(page(-18,-16,2976,0,0,bag,7,name,none).find("add_textbox|Thing costs 200 Caducei. You only have 50 so you can't afford it. Sorry!|left|\nadd_button|back|Back|")!=std::string::npos,"cannot afford page");
    gameplay::Inventory rich; rich.slots=30; rich.add(4300,3);
    const auto confirm=page(-18,-16,2976,0,0,rich,7,name,none);
    check(confirm.find("Thing costs 200 Caducei. Are you sure you want to buy it? You have 300 Caducei.|left|\nadd_button|yesbuy|Yes, please|noflags|0|0|\nadd_button|no|No, thanks|noflags|0|0|\nembed_data|buyID|2976\n")!=std::string::npos,"confirm page");
    check(page(-18,-16,1242,0,0,rich,7,name,none).find("That item doesn't exist.")!=std::string::npos,"unsold item");
    // Operator, dial validation, riddle, pizza conditions, unknown numbers.
    check(operator_number("Crazy Jim")==12345 && operator_number("LOCKE")==-9 && operator_number("bob")==-1,"operator");
    std::string error;
    check(dial("1234",error)==-1 && error=="Phone numbers have 5 digits, try harder!","dial length");
    check(dial("12a45",error)==-1 && error=="Phone numbers are NUMBERS." && dial("53785",error)==53785,"dial digits");
    check(riddle_text(0)=="VGF. . . ." && riddle_text(18)=="!. . . ." && riddle_text(19)=="VGF. . . .","riddle rot13");
    check(page(41107,-1,-1,0,0,empty,207,name,none).find("`wMysterious Voice``")!=std::string::npos
          && page(41107,-1,-1,0,0,empty,207,name,none).find(". . . .NAQ. . . .|left|")!=std::string::npos,"riddle number");
    check(page(41108,-1,-1,0,0,empty,207,name,none).find("`wWarehouse``")!=std::string::npos,"wrong riddle number");
    check(page(11111,-1,-1,0,0,empty,7,name,none).find("`wDisconnected``")!=std::string::npos
          && page(11111,-1,-1,0,0,empty,7,name,none).find("embed_data|num|11111")!=std::string::npos,"disconnected");
    const auto pizza_page=page(-6,30912,0,0,0,empty,7,name,none);
    check(pizza_page.find("add_smalltext|`6You have 0 Big Lock.``|left|\n")!=std::string::npos
          && pizza_page.find("chc0")==std::string::npos && pizza_page.find("add_button|chc1|Nevermind|")!=std::string::npos,"pizza conditions");
    check(page(30912,-6,1,0,0,empty,7,name,none).find("add_textbox|Okay, then what would you like, sir or ma'am?|left|\n")!=std::string::npos,"response page");
    check(page(0,-1,-1,0,0,empty,7,name,none).find("add_text_input|operator|||32|\nadd_button|operdial|Connect Me|noflags|0|0|\nend_dialog|phonecall|Hang Up||\n")!=std::string::npos,"operator page");
}
} // namespace salesman
