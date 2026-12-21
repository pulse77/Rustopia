// SPDX-License-Identifier: MIT
#pragma once
#include "../data/goals.hpp"

// Life Goals (Crazy Jim) and the Telephone that reaches him. Rules from the
// historical server; addresses cite its functions. Stand-ins are marked [S],
// inferences [I]. Player stats of the reference: 0x86 low 7 bits Awesomeness,
// 0x87-0x89 goal slots (low 13 bits goal index, bits 13+ progress).
namespace life_goals {
using goal_data::Goal;
enum Type : uint8_t { bring=0, kill, smash, smash_rarity, plant_rarity, harvest_rarity, tokens, collect, xp,
    surgery, carnival, criminal, geiger, crystal, fishing, ghosts, fire, petbattle, wolfworld, sewing,
    lobster, forge, ssu, none, chemsynth, cooking };
constexpr unsigned complete=0, gave_up=1, slots=3;
constexpr uint16_t telephone=3898, jim_icon=3902, growtoken=1486, gem_item=112;
constexpr int jim_number=12345;
constexpr unsigned count=sizeof(goal_data::table)/sizeof(Goal);
inline unsigned index_of(uint32_t v) { return v&0x1fff; }
inline unsigned progress_of(uint32_t v) { return v>>13; }
inline uint32_t pack(unsigned index,unsigned progress) { return (index&0x1fff)|(std::min(progress,0x7ffffu)<<13); }
inline const Goal& goal(unsigned index) { return goal_data::table[index<count?index:0]; }

// [S] A BRING goal whose historical item name differs from the installed
// 5.63 catalog would ask for the wrong item, so it is never handed out.
inline std::vector<bool> usable;
inline std::vector<std::string> catalog_names;
inline void configure(const std::vector<std::string>& names) {
    catalog_names=names;
    usable.assign(count,true);
    auto lower=[](std::string t) { for(char& c:t) c=char(std::tolower(static_cast<unsigned char>(c))); return t; };
    for(unsigned i=0;i<count;++i) {
        const auto& g=goal_data::table[i];
        if(g.type!=bring) continue;
        usable[i]=g.item && g.item<names.size() && lower(names[g.item])==lower(g.name);
    }
}
inline std::string item_name(uint16_t id) {
    return id<catalog_names.size() && !catalog_names[id].empty()?catalog_names[id]:"item #"+std::to_string(id);
}
// FloatToMoney: thousands separated by commas.
inline std::string money(int64_t n) {
    auto digits=std::to_string(n<0?-n:n);
    for(int at=int(digits.size())-3;at>0;at-=3) digits.insert(size_t(at),",");
    return (n<0?"-":"")+digits;
}

// DescribeCrazyJimGoal @00700920.
inline std::string describe(const Goal& g) {
    const auto n=std::to_string(g.amount);
    switch(g.type) {
        case bring: return "Deliver "+n+" "+item_name(g.item);
        case kill: return "Defeat "+n+" players in Games";
        case smash: return "Smash "+n+" blocks";
        case smash_rarity: return "Smash "+n+" rarity of blocks";
        case plant_rarity: return "Plant "+n+" rarity of trees";
        case harvest_rarity: return "Harvest "+n+" rarity from trees";
        case tokens: return "Earn "+n+" Growtokens";
        case collect: return "Collect "+n+" items from Providers";
        case xp: return "Earn "+n+" XP";
        case surgery: return "Complete "+n+" surgeries";
        case carnival: return "Win "+n+" Carnival games";
        case criminal: return "Defeat "+n+" criminals in card battles";
        case geiger: return "Find "+n+" radioactive items with a Geiger Counter";
        case crystal: return "Shatter "+n+" balanced Harmonic Crystals";
        case fishing: return "Catch "+n+"lbs. of fish";
        case ghosts: return "Trap "+n+" Ghosts";
        case fire: return "Put out "+n+" fires";
        case petbattle: return "Beat "+n+" Pet Trainers";
        case wolfworld: return "Survive Wolfworld "+n+" times";
        case sewing: return "Sew "+n+" items";
        case lobster: return "Trap "+n+"lbs. of sea life in Lobster Traps";
        case forge: return "Forge "+n+" items";
        case ssu: return "Store "+n+" Ghosts in Spirit Storage Units";
        case chemsynth: return "Create "+n+" Synthetic Chemicals";
        case cooking: return "Cook "+n+" meals";
        default: return "???";
    }
}

// CrazyJimPrize @007006b0: slot 0 seeds, 1 gems, 2 experience; level is the
// goal's minimum Awesomeness.
struct Prize { std::string name; int max=1, min=1, icon=0; };
inline Prize prize(unsigned slot,int level) {
    Prize p;
    if(slot==0) { p.name="Seed"; p.max=level; p.min=level/5; p.icon=3; }
    else if(slot==1) { p.name="Gem"; p.min=level; p.max=std::max(level*50,50); p.icon=gem_item; }
    else if(slot==2) { p.name="Experience"; p.min=p.max=level*100; p.icon=0; }
    else { p.name="???"; p.min=p.max=0; }
    if(p.min<1) p.min=1;
    if(p.max<p.min) p.max=p.min;
    return p;
}
// Reward text of Telephone::GenerateGoalsPage @006f7a50.
inline std::string reward_text(unsigned slot,const Goal& g) {
    const auto p=prize(slot,g.min);
    if(slot==0) {
        const int n=g.min/10;
        std::string out=n<=1?"a random seed of rarity "+std::to_string(p.min)
                            :std::to_string(n)+" random seeds of rarity "+std::to_string(p.min);
        if(p.min<p.max) out+="-"+std::to_string(p.max);
        return out;
    }
    if(slot==1) return money(p.min)+"-"+money(p.max)+" Gems";
    return money(p.max)+" XP";
}

// SelectCrazyJimGoalForPlayer @00707080: up to 100000 tries of
// RandomRange(2,count) for a goal in the Awesomeness band whose type differs
// from the other two slots; slot 1 (given up) when nothing fits.
inline void select(PlayerProgress& p,unsigned slot,std::mt19937& rng) {
    p.goals[slot]=complete;
    for(int tries=0;tries<100000;++tries) {
        const unsigned i=2+unsigned(rng()%(count-2));
        const auto& g=goal_data::table[i];
        if(!usable.empty() && !usable[i]) continue;
        if(p.awesomeness<g.min || p.awesomeness>g.max) continue;
        bool clash=false;
        for(unsigned other=0;other<slots;++other)
            clash|=other!=slot && goal(index_of(p.goals[other])).type==g.type;
        if(clash) continue;
        p.goals[slot]=pack(i,0);
        return;
    }
    p.goals[slot]=gave_up;
}
inline std::mt19937& rng() { static std::mt19937 r{std::random_device{}()}; return r; }
// LoadUpCrazyJimGoalsForPlayer @007079c0, run by GameClient::DoPlayerDailyMaintIfNeeded
// @0052b250 on the first logon of a day. [I] Here it runs on the first
// world entry of each UTC day. Unfinished goals carry over.
inline bool daily(PlayerProgress& p,int64_t today,std::mt19937& r=rng()) {
    if(p.goals_day==today) return false;
    p.goals_day=today;
    for(unsigned slot=0;slot<slots;++slot) {
        const auto i=index_of(p.goals[slot]);
        if(i<2 || i>=count) select(p,slot,r);
    }
    return true;
}

// EarnCrazyJimProgress @00702710 via EarnQuestProgress @008ae510. Returns the
// console lines and the private talk bubble it produced.
struct Earned { std::vector<std::string> lines; std::string bubble; };
inline Earned earn(PlayerProgress& p,unsigned type,int64_t n) {
    Earned out;
    if((type==smash_rarity || type==plant_rarity || type==harvest_rarity) && n==999) return out;
    for(unsigned slot=0;slot<slots;++slot) {
        const auto i=index_of(p.goals[slot]);
        if(i<2 || i>=count) continue;
        const auto& g=goal(i);
        const int64_t old=progress_of(p.goals[slot]);
        if(g.type!=type || old>=int64_t(g.amount)) continue;
        const int64_t now=std::max<int64_t>(0,old+n);
        p.goals[slot]=pack(i,unsigned(std::min<int64_t>(now,0x7ffff)));
        const auto desc=describe(g);
        if(now>=int64_t(g.amount)) out.bubble="`9Life Goal \"`2"+desc+"``\" is complete! Go call Crazy Jim!``";
        else {
            const auto before=old*100/g.amount, after=now*100/g.amount;
            if(before<90 && after/10>before/10)
                out.lines.push_back("`9Life Goal \"`2"+desc+"``\" is "+std::to_string(after)+"% complete!``");
        }
    }
    return out;
}
inline void earn(ENetPeer* peer,Session& s,unsigned type,int64_t n) {
    const auto e=earn(s.progress,type,n);
    for(const auto& line:e.lines) say(peer,line);
    if(!e.bubble.empty())
        call(peer,{wire::Variant::str("OnTalkBubble"),wire::Variant::sint(int32_t(s.id)),wire::Variant::str(e.bubble),
                   wire::Variant::sint(0),wire::Variant::sint(1)});
    quests::earn(peer,s,type,n); // EarnQuestProgress @008ae510 -> EarnCrazyJimWeeklyProgress @00702f50
}

// ClientDialog::OnRequestGoalsList @006b0f20 (dialog "goalslist").
// [S] The Daily Quest, Biweekly, Ringmaster, Legendary, Wolf Trial and Epic
// Quest sections are omitted: those systems do not exist on this server.
inline std::string goals_list(const Session& s,std::time_t now=std::time(nullptr)) {
    const auto& p=s.progress;
    std::string out="set_default_color|`o\nadd_label_with_icon|small|"+safe_name(s.name)+"'s Goals|left|982|\n"
        "add_spacer|small|\nadd_smalltext|`9Awesomeness: "+std::to_string(p.awesomeness)+"%``|left|\n"
        "add_smalltext|Completed Life Goals will reset in "+playmod_manager::time_left(uint32_t(86400-int64_t(now)%86400))
        +"|left|\nadd_button|back|Back|noflags|0|0|\nadd_textbox|`9Life Goals``|left|\n";
    for(unsigned slot=0;slot<slots;++slot) {
        const auto i=index_of(p.goals[slot]);
        const auto& g=goal(i);
        const auto pr=prize(slot,g.min);
        const auto icon=std::to_string(pr.icon?pr.icon:1488);
        if(i==complete) out+="add_label_with_icon|small|`3"+pr.name+" Goal:`` `2COMPLETE!``|left|"+icon+"|\n";
        else if(i==gave_up) out+="add_label_with_icon|small|`3"+pr.name+" Goal:`` `4GIVEN UP!``|left|"+icon+"|\n";
        else {
            const auto progress=progress_of(p.goals[slot]);
            const std::string tail=progress<g.amount?" ("+std::to_string(progress)+"/"+std::to_string(g.amount)+")":" `2(OK!)``";
            out+="add_label_with_icon|small|`3"+pr.name+" Goal:`` "+describe(g)+tail+"``|left|"+icon+"|\n";
        }
    }
    return out+"add_spacer|small|\nend_dialog|goalslist||Back|\n";
}

// ---- Telephone (Telephone::MakeTelephonePage @006fb480) ----
struct Call { int x=0, y=0; };
inline std::string page_head(const std::string& title,int icon,int x,int y,int number) {
    return "set_default_color|`o\nadd_label_with_icon|big|`w"+title+"``|left|"+std::to_string(icon)+"|\n"
        "embed_data|tilex|"+std::to_string(x)+"\nembed_data|tiley|"+std::to_string(y)+"\nembed_data|num|"+std::to_string(number)+"\n";
}
inline std::string choice(unsigned i,const std::string& label) {
    return "add_button|chc"+std::to_string(i)+"|"+label+"|noflags|0|0|\n";
}
inline std::string hang_up() { return "end_dialog|phonecall|Hang Up||\n"; }
// Telephone::GenerateGoalsPage @006f7a50, page -4.
inline std::string goals_page(const Session& s,int x,int y) {
    const auto& p=s.progress;
    std::string out=page_head("Crazy Jim: Life Coach",jim_icon,x,y,-4)
        +"add_smalltext|What's crazy about wanting to better yourself through positive thinking, affirmation, and putting peanut butter in your ear? NOTHING, that's what!|left|\n"
         "add_smalltext|That's why I'm here to guide you through life. I've been around, and I think it's safe to say I know what's best. You keep on trucking with these Life Goals, and I'll make detailed notes of your accomplishments in my tin foil journal. Each one you complete will raise your `9Awesomeness`` and earn you a prize. The more `9Awesome`` you are, the harder the goals, and the bigger the prizes.|left|\n"
         "add_spacer|small|\nadd_smalltext|`9Awesomeness: "+std::to_string(p.awesomeness)+"%``|left|\n"
         "add_spacer|small|\ntext_scaling_string|Give Up Long|\n";
    for(unsigned slot=0;slot<slots;++slot) {
        const auto i=index_of(p.goals[slot]);
        const auto& g=goal(i);
        const auto pr=prize(slot,g.min);
        const auto icon=std::to_string(slot==2?2340:pr.icon);
        if(i==complete) { out+="add_label_with_icon|small|`3"+pr.name+" Goal:`` `2COMPLETE!``|left|"+icon+"|\n"; continue; }
        if(i==gave_up) { out+="add_label_with_icon|small|`3"+pr.name+" Goal:`` `4GIVEN UP!``|left|"+icon+"|\n"; continue; }
        const auto progress=progress_of(p.goals[slot]);
        const std::string tail=progress<g.amount?" ("+std::to_string(progress)+"/"+std::to_string(g.amount)+")":" `2(OK!)``";
        out+="add_label_with_icon|small|`3"+pr.name+" Goal:`` "+describe(g)+tail+", for "+reward_text(slot,g)+"``|left|"+icon+"|\n";
        if(progress<g.amount) {
            out+="add_button_with_icon|giveup"+std::to_string(slot)+"|`$Give Up``|noflags|2628||\n";
            if(g.type==bring) {
                const auto held=g.item==gem_item?int64_t(s.mock_gems):int64_t(s.inventory.quantity(g.item));
                if(held>0) out+="add_button_with_icon|deliver"+std::to_string(slot)+"|`$Deliver``|noflags|"
                    +std::to_string(g.item)+"|"+std::to_string(held)+"|\n";
            }
        } else out+="add_button_with_icon|finish"+std::to_string(slot)+"|`$Turn In``|noflags|2322||\n";
        out+="add_button_with_icon||END_LIST|noflags|0||\n";
    }
    return out+"add_spacer|small|\n"+choice(0,"Back")+hang_up();
}
inline std::string jim_page(int x,int y) {
    return page_head("Crazy Jim's Quest Emporium",jim_icon,x,y,jim_number)
        +"add_textbox|HEEEEYYY there Growtopian! I'm Crazy Jim, and my quests are so crazy they're KERRRRAAAAZZY!! And that is clearly very crazy, so please, be cautious around them. What can I do ya for, partner?|left|\n"
        +choice(0,"Daily Quest")+choice(1,"Goals")+choice(2,"Epic Quests")+choice(3,"Biweekly Soul Quests")+hang_up();
}
inline std::string dial_page(int x,int y) {
    return page_head("Telephone",telephone,x,y,-2)
        +"add_textbox|Dial a number to call somebody in Growtopia. Phone numbers have 5 digits. Most numbers are not in service!|left|\n"
         "add_text_input|dial|Phone #||5|\nend_dialog|phonecall|Hang Up|Dial|\n";
}
inline std::string disconnected_page(int x,int y) {
    return page_head("Telephone",774,x,y,-1)
        +"add_textbox|The number you have tried to reach is disconnected. Please check yourself before you wreck yourself.|left|\n"+hang_up();
}
inline std::string give_up_page(const Session& s,unsigned slot,int x,int y) {
    return page_head("Crazy Jim Believes In You!",jim_icon,x,y,-10)
        +"add_smalltext|What? Give up? Come on, you can do it!  Well, if I can't convince you to stick to your dreams, I guess you can give up on this one... but I won't give you a replacement goal until tomorrow! It will be impossible to complete today's Growtoken goal without 3 goals.|left|\n"
         "add_textbox|Are you sure you want to give up on the goal \""+describe(goal(index_of(s.progress.goals[slot])))+"\"?|left|\n"
         "embed_data|goal|"+std::to_string(slot)+"|\nadd_button|giveuptrue|Yes!|noflags|0|0|\n"
         "add_button|dontgiveup|No, I will be strong!|noflags|0|0|\n"+hang_up();
}
inline int64_t held(const Session& s,uint16_t item) {
    return item==gem_item?int64_t(s.mock_gems):int64_t(s.inventory.quantity(item));
}
inline std::string deliver_page(const Session& s,unsigned slot,int x,int y) {
    const auto& g=goal(index_of(s.progress.goals[slot]));
    const auto need=int64_t(g.amount)-progress_of(s.progress.goals[slot]);
    const auto have=held(s,g.item);
    const auto name=item_name(g.item);
    // [I] "need" is the remaining amount of the goal.
    return page_head("Crazy Jim: Delivery",jim_icon,x,y,-11)
        +"add_textbox|You need to deliver "+std::to_string(need)+" "+name+" to complete this goal. You're holding "+std::to_string(have)+" of them.|\n"
         "add_textbox|Do you want to deliver "+std::to_string(std::min(have,need))+" "+name+"?|\n"
         "embed_data|goal|"+std::to_string(slot)+"|\nadd_button|deliveryes|Yes!|noflags|0|0|\n"
         "add_button|deliverno|No, I'm keeping these!|noflags|0|0|\n"+hang_up();
}

// Page -12: claiming a finished goal. Returns the page; applies the reward.
struct Claim { std::string body; uint16_t seed=0; unsigned seeds=0, gems=0, xp=0; bool claimed=false, bonus_token=false; };
inline Claim claim_rewards(Session& s,unsigned slot,std::mt19937& r,const std::vector<std::pair<uint16_t,uint16_t>>& seed_pool) {
    Claim c;
    auto& p=s.progress;
    const auto i=index_of(p.goals[slot]);
    if(i<2 || i>=count || progress_of(p.goals[slot])<goal(i).amount) return c;
    const auto& g=goal(i);
    const auto pr=prize(slot,g.min);
    std::string reward;
    if(slot==1) { c.gems=unsigned(pr.min+int(r()%unsigned(pr.max+1-pr.min))); reward=money(c.gems)+" Gems"; }
    else if(slot==2) { c.xp=unsigned(g.min*100); reward=money(c.xp)+" XP"; }
    else {
        std::vector<uint16_t> pool;
        for(auto [id,rarity]:seed_pool) if(int(rarity)>=pr.min && int(rarity)<=pr.max) pool.push_back(id);
        c.seeds=unsigned(std::clamp(int(g.min)/10,1,10));
        if(!pool.empty()) c.seed=pool[r()%pool.size()];
        // [I] Seed reward wording: count and item name.
        reward=std::to_string(c.seeds)+" "+item_name(c.seed);
        if(!c.seed || !s.inventory.add(c.seed,c.seeds)) {
            c.body="add_textbox|You completed your "+pr.name+" Goal for the day! Here, I'll give you `2"+reward
                +"``... oh wait! `4You don't have room to carry your prize!`` Drop some stuff and come back and we'll talk.|left|\n";
            c.seed=0; c.seeds=0;
            return c;
        }
    }
    c.claimed=true;
    p.goals[slot]=complete;
    c.body="add_textbox|You completed your "+pr.name+" Goal for the day! Here, I'll give you `2"+reward;
    if(p.awesomeness<100) {
        ++p.awesomeness;
        c.body+="``! You are now slightly more `9Awesome ("+std::to_string(p.awesomeness)+"%)`` as well. Keep reaching for those stars!|left|\n";
    } else c.body+="``! You are as `9Awesome`` as someone can be!|left|\n";
    c.body="`9"+pr.name+" Goal completed! Reward: `2"+reward+"\n"+c.body; // first line: console text
    return c;
}

inline bool reach(const Session& s,int x,int y) {
    const auto me=side::tile_of(s);
    const float dx=float(int(me%100)-x)*32, dy=float(int(me/100)-y)*32;
    return std::sqrt(dx*dx+dy*dy)<=96.f; // ClientDialog::OnUseTelephone @006960a0: > 96 px refuses
}
inline void show(ENetPeer* peer,const std::string& page) {
    call(peer,{wire::Variant::str("OnDialogRequest"),wire::Variant::str(page)});
}
// Wrench on a Telephone (ClientDialog::OnUseTelephone @006960a0).
inline bool wrench(ENetPeer* peer,Session& s,int x,int y) {
    if(x<0 || y<0 || x>=100 || y>=60 || room().game.foreground[size_t(y*100+x)]!=telephone) return false;
    if(!reach(s,x,y)) { side::bubble(peer,s.id,"The phone cord doesn't reach that far!"); return true; }
    show(peer,dial_page(x,y));
    return true;
}
inline void open_number(ENetPeer* peer,Session& s,int number,int x,int y) {
    if(quests::open(peer,s,number,x,y)) return; // pages -3, -5, -29 (quests.hpp)
    if(number==jim_number) show(peer,jim_page(x,y));
    else if(number==-4) show(peer,goals_page(s,x,y));
    else show(peer,disconnected_page(x,y)); // [S] Sales-Man (53785) and other services are not implemented
}
// HandleCallClick @006f5360 (dialog "phonecall").
inline bool phone_reply(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    auto get=[&](const char* k) { auto it=f.find(k); return it==f.end()?std::string():it->second; };
    const int x=std::atoi(get("tilex").c_str()), y=std::atoi(get("tiley").c_str()), num=std::atoi(get("num").c_str());
    if(x<0 || y<0 || x>=100 || y>=60 || room().game.foreground[size_t(y*100+x)]!=telephone) return true;
    if(!reach(s,x,y)) { side::bubble(peer,s.id,"The phone cord doesn't reach that far!"); return true; }
    const auto button=get("buttonClicked");
    auto slot_of=[&](const std::string& prefix)->int {
        if(button.rfind(prefix,0)!=0 || button.size()!=prefix.size()+1) return -1;
        const int n=button.back()-'0'; return n>=0 && n<3?n:-1;
    };
    if(button.empty() && f.count("dial")) {
        auto dial=get("dial");
        std::string lowered=dial; for(char& c:lowered) c=char(std::tolower(static_cast<unsigned char>(c)));
        if(lowered=="crazy jim") { open_number(peer,s,jim_number,x,y); return true; }
        if(dial.empty() || !std::all_of(dial.begin(),dial.end(),[](unsigned char c){return std::isdigit(c);})) {
            side::bubble(peer,s.id,"Phone numbers are NUMBERS."); return true;
        }
        if(dial.size()!=5) { side::bubble(peer,s.id,"Phone numbers have 5 digits, try harder!"); return true; }
        if(dial[0]=='0') { side::bubble(peer,s.id,"That's not a real phone number."); return true; } // [I] leading zero
        open_number(peer,s,std::atoi(dial.c_str()),x,y);
        return true;
    }
    if(button.rfind("chc",0)==0) {
        const int c=std::atoi(button.c_str()+3);
        // Telephone::Telephone @006f0b50: Daily Quest -3, Goals -4, Epic Quests -5, Biweekly Soul Quests -29.
        static constexpr int jim_choices[]={-3,-4,-5,-29};
        if(num==jim_number && c>=0 && c<4) open_number(peer,s,jim_choices[c],x,y);
        else if(num==jim_number) side::bubble(peer,s.id,"Your call got disconnected.");
        else open_number(peer,s,jim_number,x,y);                    // Back from the quest and goals pages
        return true;
    }
    if(quests::reply(peer,s,num,button,size_t(y)*100+size_t(x))) return true; // Daily turn-in, Biweekly claim
    if(const int slot=slot_of("giveup"); slot>=0) { show(peer,give_up_page(s,unsigned(slot),x,y)); return true; }
    if(const int slot=slot_of("deliver"); slot>=0) { show(peer,deliver_page(s,unsigned(slot),x,y)); return true; }
    const int goal_slot=std::atoi(get("goal").c_str());
    const bool slot_ok=f.count("goal") && goal_slot>=0 && goal_slot<3;
    if(button=="giveuptrue" && slot_ok) {
        const auto i=index_of(s.progress.goals[goal_slot]);
        if(i>=2 && i<count && progress_of(s.progress.goals[goal_slot])<goal(i).amount) s.progress.goals[goal_slot]=gave_up;
        open_number(peer,s,-4,x,y);
        return true;
    }
    if(button=="deliveryes" && slot_ok) {
        auto& v=s.progress.goals[goal_slot];
        const auto i=index_of(v);
        if(i>=2 && i<count && goal(i).type==bring) {
            const auto& g=goal(i);
            const auto take=std::min<int64_t>(held(s,g.item),int64_t(g.amount)-progress_of(v));
            if(take>0) {
                if(g.item==gem_item) {
                    s.mock_gems-=unsigned(take);
                    call(peer,{wire::Variant::str("OnSetBux"),wire::Variant::uint(s.mock_gems)});
                } else { s.inventory.remove(g.item,unsigned(take)); side::send_inventory(peer,s); }
                earn(peer,s,bring,take); // CrazyJimGainProgress @00700820
            }
        }
        open_number(peer,s,-4,x,y);
        return true;
    }
    if(const int slot=slot_of("finish"); slot>=0) {
        auto c=claim_rewards(s,unsigned(slot),rng(),store::seeds);
        std::string body;
        if(!c.body.empty()) {
            if(c.claimed) {
                const auto newline=c.body.find('\n');
                say(peer,c.body.substr(0,newline));
                body=c.body.substr(newline+1);
                if(c.seed) side::send_inventory(peer,s);
                if(c.gems) { side::add_gems(peer,s,c.gems); progress::gems(peer,s,c.gems); }
                if(c.xp) gain_xp(peer,s,c.xp);
                if(s.progress.awesomeness==100) quests::epic(peer,s,9); // GenerateGoalsPage @006fa0b3
                // Particle 0x30 and the achievement sound for everyone in the world.
                const auto burst=consumable_effects::effect_packet(0x30,s.x+10,s.y+15,0,0);
                side::each_player([&](ENetPeer* p,Session&) { send_bytes(p,burst); side::sfx(p,"audio/achievement.wav"); });
                auto& g=s.progress.goals;
                if(g[0]==complete && g[1]==complete && g[2]==complete) {
                    std::vector<std::string> lines;
                    if(daily_bonus::earn(s,11,lines)) {
                        for(const auto& line:lines) say(peer,line);
                        earn(peer,s,tokens,1);
                        if(s.inventory.add(growtoken,1)) { say(peer,"`8Bonus:`` `2Growtoken!!``"); side::send_inventory(peer,s); }
                        else say(peer,"`8Bonus:`` `4No room for bonus Growtoken! Sorry!``");
                    }
                }
            } else body=c.body;
        }
        show(peer,page_head("Crazy Jim: Goal Complete!",jim_icon,x,y,-12)+body+"add_button|back|Hooray!|noflags|0|0|\n"+hang_up());
        return true;
    }
    // back, dontgiveup, deliverno, turnin: return to the goals page.
    if(button=="back" || button=="dontgiveup" || button=="deliverno" || button=="turnin") { open_number(peer,s,-4,x,y); return true; }
    return true;
}

// Hooks called by progress.hpp.
inline bool handle_text(ENetPeer* peer,Session& s,const std::map<std::string,std::string>& f) {
    if(s.phase!=Phase::world || field(f,"action")!="dialog_return") return false;
    const auto dialog=field(f,"dialog_name");
    if(dialog=="popup" && field(f,"buttonClicked")=="goals") { show(peer,goals_list(s)); return true; }
    if(dialog=="goalslist") { if(field(f,"buttonClicked")=="back") social::self_menu(peer,s); return true; }
    if(dialog=="phonecall") return phone_reply(peer,s,f);
    return false;
}
inline void on_join(Session& s) { daily(s.progress,daily_bonus::day()); }
// Gameplay results: smash and smash rarity (HandleTileChangeRequest), plant
// rarity (OnTryingToUseASeedOnSomething), harvest rarity x fruit
// (OnPunchedTreeWithFruit), provider items (OnPunchedProviderWithFruit),
// fires put out with a bucket (PutOutFire).
inline void after_result(ENetPeer* peer,Session& s,const gameplay::Result& r) {
    const auto& e=r.event;
    auto number=[&](const char* key)->long {
        const auto at=e.find(key); return at==std::string::npos?-1:std::atol(e.c_str()+at+std::strlen(key));
    };
    const auto& game=room().game;
    if(e.rfind("BREAK item=",0)==0) {
        const auto item=uint16_t(number("item="));
        if(item<game.item_actions.size() && game.item_actions[item]==19) return; // trees give no smash progress
        earn(peer,s,smash,1);
        earn(peer,s,smash_rarity,game.rarity_of(item));
    } else if(e.rfind("PLANT seed=",0)==0) earn(peer,s,plant_rarity,game.rarity_of(uint16_t(number("seed="))));
    else if(e.rfind("HARVEST seed=",0)==0) {
        const auto rarity=game.rarity_of(uint16_t(number("seed=")));
        earn(peer,s,harvest_rarity,rarity>=999?999:int64_t(rarity)*std::max(0L,number("fruit=")));
    } else if(e.rfind("PROVIDER item=",0)==0) {
        // Item yields count each item; a gem yield (item 112) counts 1.
        const auto row=game.provider_items.find(uint16_t(number("item=")));
        const bool gems=row!=game.provider_items.end() && row->second->item==gem_item;
        earn(peer,s,collect,gems?1:std::max(0L,number("yield=")));
    }
    else if(e.rfind("WATER bucket",0)==0 && e.find(" fire-out")!=std::string::npos) earn(peer,s,fire,1);
}
} // namespace life_goals
inline unsigned life_goals_count() { return life_goals::count; }
inline bool life_goals_usable(unsigned i) { return i<life_goals::usable.size() && life_goals::usable[i]; }
