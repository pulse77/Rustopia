// SPDX-License-Identifier: MIT
#pragma once
// Legendary Quests (Legendary Wizard 1790, Great Legendary Orb 1792) and the
// Ringmaster's Ring Quest (tile 1900). Rules and texts from the historical
// server; addresses cite its functions. Stand-ins are marked [S], inferences [I].
namespace legendary {
using V=wire::Variant;
struct Step { uint8_t type; int amount; uint16_t item; };
struct Quest { const char* name; uint16_t reward; Step steps[20]; };
constexpr uint16_t wizard=1790, wizard_seed=1791, great_orb=1792, orb=1794, ringmaster=1900, ticket=1898, gems=112, ouroboros=3908;
constexpr int step_count=20, ring_steps=10;

// InitQuests @008bcdf0. Step types are life_goals::Type.
inline constexpr Quest table[]={
    {"Quest For Honor",0,{{0,2000,442},{1,100,0},{2,5000,0},{0,600,1422},{4,50000,0},{6,50,0},{0,3,1462},{8,10000,0},{0,1000,784},{0,100000,112},
        {3,100000,0},{9,100,0},{7,1000,0},{0,3,1458},{5,100000,0},{0,1,1614},{0,3,1680},{0,10,1672},{0,3,1280},{0,1,1794}}},
    {"Quest For Fire",1782,{{0,2000,4},{1,100,0},{2,5000,0},{0,600,598},{4,50000,0},{6,50,0},{0,10,900},{8,10000,0},{0,1000,1114},{0,100000,112},
        {3,100000,0},{9,100,0},{7,1000,0},{0,3,1576},{5,100000,0},{0,1,394},{0,3,1378},{0,1000,1128},{0,3,1206},{0,1,1794}}},
    {"Quest Of Steel",1780,{{0,2000,914},{1,100,0},{2,5000,0},{0,600,254},{4,50000,0},{6,50,0},{0,3,1274},{8,10000,0},{0,1000,324},{0,100000,112},
        {3,100000,0},{9,100,0},{7,1000,0},{0,3,1250},{5,100000,0},{0,1,1602},{0,5,1354},{0,5,1396},{0,2,1494},{0,1,1794}}},
    {"Quest Of The Heavens",1784,{{0,1000,728},{1,100,0},{2,5000,0},{0,600,156},{4,50000,0},{6,50,0},{0,3,1550},{8,10000,0},{0,800,678},{0,100000,112},
        {3,100000,0},{9,100,0},{7,1000,0},{0,20,1672},{5,100000,0},{0,3,1460},{0,100,818},{0,1,1674},{0,50,1574},{0,1,1794}}},
    {"Quest For The Blade",2592,{{0,1000,684},{1,100,0},{2,5000,0},{0,600,604},{4,50000,0},{6,50,0},{0,3,2386},{8,10000,0},{0,800,690},{0,100000,112},
        {3,100000,0},{11,100,0},{12,100,0},{0,20,810},{5,100000,0},{0,1,2002},{0,10,2456},{0,20,2572},{0,20,2266},{0,1,1794}}},
};
inline constexpr Step ring_tasks[]={{10,10,0},{3,5000,0},{7,100,0},{0,400,2},{0,10000,112},{4,5000,0},{8,1000,0},{1,100,0},{0,20,262},
    {2,500,0},{9,20,0},{5,5000,0},{0,50,998},{6,4,0},{11,10,0},{12,20,0},{13,8,0}};
constexpr int quest_count=int(std::size(table)), ring_count=int(std::size(ring_tasks));
inline constexpr uint16_t rings[]={1874,1876,1904,1932,1986,1996,2970,3174}; // CompleteRingQuest @008c11f0
inline const late::Register names({{442,"Sand"},{wizard,"Legendary Wizard"},{wizard_seed,"Legendary Wizard Seed"},{great_orb,"Great Legendary Orb"},
    {orb,"Legendary Orb"},{ouroboros,"Code Block: Ouroboros"},{1787,"Legen Seed"},{1789,"Dary Seed"},{2035,"Starseed"},{2037,"Galactic Starseed"},
    {4455,"Mutated Seed"},{144,"X-Ray Specs"},{2234,"Yeti Hat"},{788,"Zombie-Stompin' Boots"},{1782,"Dragon of Legend"},{1780,"Legendbot-009"},
    {1784,"Legendary Wings"},{2592,"Legendary Katana"}});

// ---- state ----
inline int quest_of(const QuestState& q) { return int(q.legendary/20)-1; }
inline int step_of(const QuestState& q) { return int(q.legendary%20); }
inline const Step* current(const QuestState& q) {
    const int n=quest_of(q);
    return n>=0 && n<quest_count?&table[n].steps[step_of(q)]:nullptr;
}
inline int ring_task(const QuestState& q) { return int(q.ring_step/100); }
inline bool ring_active(const QuestState& q) { return q.ring_goal && ring_task(q)<ring_count; }
inline uint16_t ring_item(const QuestState& q) { return uint16_t(q.ring_goal/20000); }
inline int ring_amount(const QuestState& q) { return int(q.ring_goal%20000); }
inline std::string money(int64_t n) { return life_goals::money(n); }

// GetClientFormattedName @00517b80 with GetNameColor @00517910 and GetNamePrefix
// @00517a50. " of Legend" (settings bit 0x80000) is hidden while playmod 29 (Doctor
// Repulsion) is active; a moderator under another name (+0x471) shows no rank.
inline std::string shown_name(const Session& s) {
    const bool legend=s.progress.quests.legend && !playmod_manager::has(s,29), ranked=moderation::is_mod(s) && !side::real_names().count(s.id);
    const auto color=[&] {
        if(ranked) return moderation::is_smod(s)?"`6":"`#";
        const auto& g=room().game;
        if(const auto at=g.world_lock()) if(const auto lock=g.lock_at(*at)) {
            if(lock->owner==int32_t(s.user_id())) return "`2";
            if(std::find(lock->access.begin(),lock->access.end(),int32_t(s.user_id()))!=lock->access.end()) return "`^";
        }
        return legend?"`9":"`w";
    };
    return color()+std::string(ranked?"@":"")+s.name+(legend?" of Legend":"")+"``";
}
inline void name_state(const Session& s) { // BroadcastNameState
    side::each_player([&](ENetPeer* p,Session&) { call_target(p,s.id,{V::str("OnNameChanged"),V::str(shown_name(s))}); });
}

// EarnLegendaryQuestProgress @008ae600 / EarnRingQuestProgress: only a
// matching step below its amount moves; true when it reaches the amount.
inline bool advance(uint32_t& progress,int amount,unsigned step_type,unsigned type,int64_t n) {
    if(type!=step_type || type==life_goals::bring || int64_t(progress)>=amount) return false;
    if((type==life_goals::smash_rarity || type==life_goals::plant_rarity || type==life_goals::harvest_rarity) && n==999) return false;
    progress=uint32_t(std::clamp<int64_t>(int64_t(progress)+n,0,amount));
    return int64_t(progress)>=amount;
}
inline void earn(ENetPeer* peer,Session& s,unsigned type,int64_t n) {
    auto& q=s.progress.quests;
    auto shout=[&](const char* text) { call(peer,{V::str("OnTalkBubble"),V::sint(int32_t(s.id)),V::str(text),V::sint(0),V::sint(1)}); };
    if(const auto* step=current(q); step && advance(q.legendary_progress,step->amount,step->type,type,n))
        shout("`9Legendary Quest step complete! I'm off to see a Wizard!``");
    if(ring_active(q) && advance(q.ring_progress,ring_amount(q),ring_tasks[ring_task(q)].type,type,n))
        shout("`9Ring Quest task complete! Go tell the Ringmaster!``");
}

// ---- status lines: ShowQuestStatus @008b23a0, ShowRingQuestStatus @008afe50 ----
inline std::string suffix(const Step& step,uint16_t item,bool ring) {
    switch(step.type) {
        case 0: return side::item_name(item)+" delivered.";
        case 1: return "Growtopians defeated.";
        case 2: return "blocks smashed.";
        case 3: return "rarity of blocks smashed.";
        case 4: return "rarity of trees planted.";
        case 5: return "rarity of fruit harvested.";
        case 6: return "Growtokens earned.";
        case 7: return "provisions collected.";
        case 8: return "XP earned.";
        case 9: return ring?"surgeries completed.":"Surgeries completed.";
        case 10: return "Carnival games won.";
        case 11: return ring?"villains defeated.":"Villains defeated.";
        case 12: return ring?"radioactive items detected.":"Radioactive items detected.";
        case 13: return "harmonic crystals shattered.";
        default: return "lbs of fish caught.";
    }
}
inline std::string status(const QuestState& q) {
    const auto* step=current(q);
    if(!step) return "";
    // The shown step number counts from 1, @008aff09.
    return "`9"+std::string(table[quest_of(q)].name)+"`` (Step "+std::to_string(step_of(q)+1)+"/20) - "
        +money(q.legendary_progress)+"/"+money(step->amount)+" "+suffix(*step,step->item,false);
}
inline std::string ring_status(const QuestState& q) {
    if(!ring_active(q)) return "";
    return "`9Quest For The Ring`` (Step "+std::to_string(q.ring_step%100+1)+"/10) - "+money(q.ring_progress)+"/"+money(ring_amount(q))+" "
        +suffix(ring_tasks[ring_task(q)],ring_item(q),true);
}
// Sections of OnRequestGoalsList @006b0f20 above and below the Life Goals.
inline std::string goals_above(const Session& s) {
    const auto& q=s.progress.quests;
    const std::string gap="add_spacer|small|\n";
    std::string out=gap+"add_textbox|`9Daily Quest``|left|\n";
    if(q.daily_done_day==daily_bonus::day()) out+="add_label_with_icon|small|`2COMPLETE!`` Check again tomorrow.|left|1486|\n";
    else {
        const auto d=quests::daily_today();
        out+="add_label_with_icon|small|Deliver `2200 "+quests::name(uint16_t(d.first))+"`` and `2"+std::to_string(d.count)+" "
            +quests::name(uint16_t(d.second))+"`` to Crazy Jim|left|1486|\n";
    }
    out+=gap+"add_textbox|`9Biweekly Quest``|left|\n";
    const bool current_period=quests::period(int64_t(std::time(nullptr)))==q.weekly_period;
    if(current_period && q.weekly_done) out+="add_label_with_icon|small|`2COMPLETE!`` Check again in a couple of weeks.|left|5202|\n";
    else {
        out+="add_label_with_icon|small|`2Quest progress``|left|5202|\n";
        // [I] A period the player has not opened yet has no goals to list.
        if(current_period) for(unsigned slot=0;slot<3;++slot) {
            const auto& g=quests::weekly_goal(int(q.weekly[slot]&0x1fff),slot);
            const auto progress=quests::weekly_progress(s,slot);
            out+="add_textbox|- "+life_goals::describe(g)+(progress<int64_t(g.amount)?" ("+std::to_string(progress)+"/"+std::to_string(g.amount)+")":std::string(" `2(OK!)``"))+"|left|\n";
        }
    }
    if(const auto line=ring_status(q); !line.empty())
        out+=gap+"add_textbox|`9Ringmaster Quest``|left|\nadd_label_with_icon|small|"+line+"|left|1900|\n";
    if(const auto line=status(q); !line.empty())
        out+=gap+"add_textbox|`9Legendary Quest``|left|\nadd_label_with_icon|small|"+line+"|left|1794|\n";
    return out+gap;
}
inline std::string goals_below(const Session& s) {
    const auto done=s.progress.quests.epic;
    std::string out="add_spacer|small|\n", finished;
    if(const auto wolves=s.progress.stats.find(0x8c); wolves!=s.progress.stats.end() && (wolves->second&0x7f)) { // set by wolfworld.hpp
        out+="add_textbox|`9The Trial of The Wolf:`` ";
        for(int n=0;n<7;++n) out+=(wolves->second>>n)&1?'X':'-';
        out+="|left|\nadd_spacer|small|\n";
    }
    out+=done?"add_textbox|`9Uncompleted Epic Quests:``|left|\n":"add_textbox|`9Epic Quests:``|left|\n";
    for(int n=1;n<=32;++n) {
        if(done&quests::epic_bit(n)) finished+="add_label_with_icon|small|`9"+quests::epic_quest_text(n)+"``|left|3764|\n";
        else out+="add_label_with_icon|small|`3"+quests::epic_quest_text(n)+"``|left|482|\n";
    }
    if(done) out+="add_textbox|`9Completed Epic Quests:``|left|\n"+finished;
    return out;
}

// ---- dialogs ----
inline std::string head(const std::string& title,uint16_t icon,size_t tile,int quest=-1) {
    return "set_default_color|`o\nadd_label_with_icon|big|`9"+title+"``|left|"+std::to_string(icon)+"|\nembed_data|tilex|"+std::to_string(tile%100)
        +"\nembed_data|tiley|"+std::to_string(tile/100)+(quest<0?"":"\nembed_data|questnum|"+std::to_string(quest))+"\n";
}
inline std::string minor(const std::string& text) { return "add_smalltext|"+text+"|left|\n"; }
inline std::string button(const std::string& id,const std::string& label) { return "add_button|"+id+"|"+label+"|noflags|0|0|\n"; }
inline std::string reward_name(int quest) { return table[quest].reward?side::item_name(table[quest].reward):"Legendary Title"; }
// The step texts of OnRequestQuestDialog @008b38d0 and OnRequestRingQuestDialog @008b7b80.
struct Text { const char* before; const char* after; const char* hint; const char* done; const char* more; };
inline Text step_text(unsigned type,bool ring) {
    const char* smash_hint="(For example, if you smash a block of rarity 50, you get 50 points. A Dirt block is 1 point because it is rarity 1)";
    const char* plant_hint="(For example, if you plant a tree of rarity 50, you get 50 points. A Dirt Tree is 1 point because it is rarity 1)";
    const char* fruit_hint="(For example, if you smash a rarity-50 tree and get 3 fruit from it, you get 150 points)";
    const char* provider_hint="(Providers are items like Science Stations and Cows, that give you an item on a regular basis)";
    const char* way="I'm on my way!";
    switch(type) {
        case 1: return ring?Text{"Prove your might by trouncing "," Growtopians! You can pummel them in Games or in Deathmatch events.","","I am the champion!","Let's see your moves!"}
            :Text{"Prove your might by defeating "," Growtopians in single combat! You can battle them in Games or in Deathmatch events.","","I am the champion!","You have not proven your might!"};
        case 2: return ring?Text{"You must crush "," blocks for me! I don't care what kind!","","I bashed 'em good!","Keep on smashing!"}
            :Text{"You must defeat "," blocks in battle! Smash them!","","I have slain them all!","You are not yet worthy!"};
        case 3: return {ring?"You must pummel ":"You must crush "," rarity worth of blocks! Destroy!",smash_hint,"No block can beat me!","I will go smash more!"};
        case 4: return {"You must plant ",ring?" rarity worth of trees!":" rarity worth of trees! Bring life to this land!",plant_hint,"I have planted them all!","I will go plant more!"};
        case 5: return {"You must pluck "," rarity worth of delicious fruit from any tree! I don't want the fruit, I'm just mad that it's up there!",fruit_hint,"The fruit is no more!","I will go pick fruit!"};
        case 6: return {"Prove your skill! Earn ",ring?" Growtokens! You can keep the Growtokens, I'm more popular than you can imagine!"
            :" Growtokens in whatever way you want! You can keep the Growtokens, I'm not a greedy wizard.","","I am talented!","I will quest onward!"};
        case 7: return {"I need you to go pick up some groceries for me. Collect "," items from Providers.",provider_hint,"I'm a cow-puncher!",way};
        case 8: return {"Here's a freeform quest for you - I don't care what you do, just earn "," XP doing it!","","I have learned!",way};
        case 9: return {"Do some good for the world. Save "," ailing Growtopians by performing surgery!","","Saving lives is what I do","You haven't helped enough!"};
        case 10: return {"I do have this lovely carnival all around me. How about you win "," carnival games?","","I guess they weren't rigged!","Aren't those rigged?"};
        case 11: return ring?Text{"This town just isn't safe! Can you defeat "," villains?","","My hero!",way}
            :Text{"Save Growtopia by defeating "," villains in card battles!","","Victory is mine!","You haven't beaten enough!"};
        case 12: return ring?Text{"Let's see how good you are at finding stuff. Go collect "," radioactive items with a Geiger Counter. You can keep them!","","These feel warm!",way}
            :Text{"I seem to have lost some mystical energy. Could you go find "," radioactive items with a Geiger Counter? You can keep them, I just want the energy.","","Have some radiation","You haven't found enough!"};
        case 13: return {"I want you to achieve inner peace. Shatter "," crystals that are in harmonic resonance.","","Does your hand hurt?",way};
        default: return {"I hate fish. Could you go catch ","lbs of fish? You can keep them, I just wanna know they suffered.","","I caught em!","Get them no-good fish!"};
    }
}
inline std::string step_body(const Session& s,const Step& step,uint16_t item,int amount,int64_t progress,bool ring) {
    const auto n=money(amount);
    const auto current_progress=minor("(Current progress "+money(progress)+"/"+n+")");
    if(step.type!=life_goals::bring) {
        const auto t=step_text(step.type,ring);
        return "add_textbox|"+std::string(t.before)+n+t.after+"|left|\n"+(*t.hint?minor(t.hint):"")+"add_spacer|small|\n"+current_progress
            +(progress>=amount?button("turn_in",t.done):button("none",t.more));
    }
    std::string out;
    if(item==gems) out=ring?"add_textbox|It's traditional to grease the palm of an old carnie such as myself if you want to loosen up one of these rings in the hopes of it falling into your pocket...What I mean by that is, give me "+n+" Gems. Now.|left|\n"
        :"add_textbox|Look, it's not cheap being a Legendary Wizard. These aren't just purple robes, they're `9Legendary Purple Robes``! So if you could just spot me like "+n+" Gems, I swear I'll think about paying you back. I'll think hard. Whaddya say?|left|\n";
    else if(item==orb && !ring) out="add_textbox|And finally, I dare you to ascend to the peak of LEGENDARYMOUNTAIN and collect a Legendary Orb. This is the final challenge in any truly legendary quest.|left|\n";
    else out=ring?"add_textbox|Your task is to bring me "+n+" of them "+side::item_name(item)+" things!|left|\n"
        :"add_textbox|I challenge you to bring me "+n+" of those "+side::item_name(item)+" thingies!|left|\n";
    const int64_t need=std::max<int64_t>(0,amount-progress), have=std::min(life_goals::held(s,item),need);
    return out+"add_spacer|small|\n"+current_progress+(!need?button("turn_in","You've turned in enough!")
        :!have?button("none","You have none to deliver!"):button("turn_in","Deliver "+money(have)+" "+side::item_name(item)));
}
inline std::string quest_dialog(const Session& s,size_t tile) {
    const auto& q=s.progress.quests;
    const auto* step=current(q);
    if(!step) return "";
    const int n=quest_of(q);
    return head(table[n].name,wizard,tile,n)+minor("(Step "+std::to_string(step_of(q)+1)+"/20)")+"add_spacer|small|\n"
        +step_body(s,*step,step->item,step->amount,q.legendary_progress,false)
        +button("quit_quest","Give up this quest")+"end_dialog|wizard_turnin|Goodbye!||\n";
}
// OnRequestWizardDialog @008bc0e0.
inline std::string wizard_dialog(const Session& s,size_t tile) {
    if(s.progress.quests.legendary) return quest_dialog(s,tile);
    auto out=head("The Legendary Wizard",wizard,tile)
        +minor("Greetings, traveler! I am the Legendary Wizard.  Should you wish to embark on a Legendary Quest, simply choose one below.")+"add_spacer|small|\n";
    if(s.level<40)
        return out+minor("Oh wait, sorry... looks like you aren't yet legendary enough for Legendary Quests. You must be at least Level 40 to begin your journey!")
            +minor("But hey, since you can't do a quest, maybe there's something else you can do. Step a little closer...")
            +button("psst","`9Yes?``")+"end_dialog|wizard_quests|Darn It||\n";
    for(int i=0;i<quest_count;++i) out+=button("quest"+std::to_string(i),"`9"+std::string(table[i].name)+"``");
    return out+"end_dialog|wizard_quests|No Thanks||\n";
}
// OnRequestWizardARG @008b1790.
inline std::string riddle_dialog(size_t tile) {
    return head("Pssssttt!",wizard,tile)
        +"add_textbox|Okay, the Wizard's Council really has my hands tied on this. I can't actually tell you anything about it... buuuutt... well, they always let me say cryptic stuff, so here:|left|\nadd_spacer|small|\n"
        "add_textbox|`2Beneath verdant skies``|center|\nadd_textbox|`4Resting on molten scoria``|center|\nadd_textbox|`3A delicate sapling takes root``|center|\n"
        "add_textbox|`8Child of the heavens and the earth``|center|\nadd_textbox|`7In time it bears fruit -``|center|\nadd_textbox|`9WISDOM``|center|\nadd_spacer|small|\n"
        +minor("`1(The wizard then winks repeatedly and nudges you with his elbow, occasionally muttering, 'Get it? Do ya? Come on!')``")
        +"end_dialog|wizard_arg|Uh, okay...||\n";
}
// OnRequestStartQuest @008b0590.
inline std::string start_dialog(int quest,size_t tile) {
    return head(table[quest].name,wizard,tile,quest)
        +minor("This quest will challenge every fiber of your Growtopian being. It will cost you thousands of gems, weeks or months of time, and possibly your friends and family.")
        +minor("Every quest has 20 steps to complete, and each step alone is probably more than most Growtopians could manage.")
        +minor("But the rewards are also vast. If you complete this quest, you will earn the `9"+reward_name(quest)+"``! These quest rewards are `5Untradeable``, and you will truly be a Legendary Growtopian if you complete a quest.")
        +minor("You may turn in your quests at any Legendary Wizard you have access to (we're in a union), but I will vanish permanently if somebody turns in their final quest step to me, so don't let other people have access to me!")
        +minor("There's one last thing you should know before you begin. You can quit your quest at any time, but be aware that if you do, you'll lose all progress on this quest. So choose your quest wisely and see it through to the end!")
        +"add_spacer|small|\nadd_textbox|So... now that you've received the official disclaimer, are you truly prepared to embark on the "+table[quest].name+"?|left|\n"
        "end_dialog|wizard_begin|No!|Yes!|\n";
}
// OnRequestQuitQuest @008b0fa0.
inline std::string quit_dialog(int quest,size_t tile) {
    return head(table[quest].name,wizard,tile,quest)+minor("If you quit, any progress you've made will be lost forever.")
        +minor("There is no benefit to quitting a quest, except that you can then start a different quest. So only quit if you want to do a different quest!")
        +"add_spacer|small|\nadd_textbox|`4Are you absolutely sure you want to quit this quest?``|left|\nend_dialog|wizard_quit|No!|Yes!|\n";
}
inline std::string ring_quest_dialog(const Session& s,size_t tile) {
    const auto& q=s.progress.quests;
    if(!ring_active(q)) return "";
    return head("Quest For The Ring",ringmaster,tile)+minor("(Step "+std::to_string(q.ring_step%100+1)+"/10)")+"add_spacer|small|\n"
        +step_body(s,ring_tasks[ring_task(q)],ring_item(q),ring_amount(q),q.ring_progress,true)
        +button("quit_quest","Give up this quest")+"end_dialog|ring_turnin|Goodbye!||\n";
}
// OnRequestRingmasterDialog @008bb920.
inline std::string ringmaster_dialog(const Session& s,size_t tile) {
    if(s.progress.quests.ring_goal) return ring_quest_dialog(s,tile);
    auto out=head("The Ringmaster",ringmaster,tile)
        +minor("Come one, come all, to the most extraordinary show in Growtopia! I am the Ringmaster. That means I know a lot about Rings! For 10 Golden Tickets, I might even tell you how you can get a Ring of your own...")+"add_spacer|small|\n";
    if(s.level<20)
        return out+minor("Oh wait, sorry... looks like you aren't yet legendary enough to earn a Ring. You must be at least Level 20 to begin your journey!")+"end_dialog|ring_quests|Darn It||\n";
    out+=s.inventory.quantity(ticket)<10?minor("Oh wait, sorry... looks like you don't have 10 Golden Tickets! Come back and see me when you do!")
        :button("startringquest","`9Give 10 Golden Tickets``");
    return out+"end_dialog|ring_quests|Goodbye!||\n";
}
// OnRequestStartRingQuest @008b1b40.
inline std::string ring_start_dialog(size_t tile) {
    return head("Quest For The Ring",ringmaster,tile)
        +minor("You are about to embark on a magical journey! It won't be easy, but the reward is one of the fine rings from my vast collection. You don't get to pick which one, mind you.")
        +minor("I've got a lot of rings sitting in my bag, with a lot of magical properties. If you want one, picked randomly at my discretion, you'll need to complete 10 little tasks for me.")
        +minor("Doesn't sound so bad does it?")
        +minor("Remember that I travel with the carnival, so if you don't get your quest done this time, be sure to catch me again next month!")
        +minor("There's one last thing you should know before you begin. You can quit your quest at any time, but be aware that if you do, you'll lose all your progress, and you'll have to pay another 10 Golden Tickets to start again!")
        +"add_spacer|small|\nadd_textbox|So... now that you've received the official disclaimer, are you truly prepared to hand over 10 Golden Tickets and embark on the Quest For The Ring?|left|\n"
        "end_dialog|ring_begin|No!|Yes!|\n";
}
// OnRequestQuitRingQuest @008b1f90.
inline std::string ring_quit_dialog(size_t tile) {
    return head("Quest For The Ring",ringmaster,tile)+minor("If you quit, any progress you've made will be lost forever.")
        +minor("There is no benefit to quitting the Ring Quest, except that you can start over and hope for easier tasks (not likely!). You'll also have to pay 10 more Golden Tickets when you start again.")
        +"add_spacer|small|\nadd_textbox|`4Are you absolutely sure you want to quit this quest?``|left|\nend_dialog|ring_quit|No!|Yes!|\n";
}

// ---- turning in ----
// The BRING half of TurnInQuestStep @008af330 and TurnInRingQuestStep
// @008c1d60. Returns false when the step is still short or nothing was given.
inline bool deliver(ENetPeer* peer,Session& s,uint32_t& progress,uint16_t item,int amount) {
    const int64_t need=std::max<int64_t>(0,int64_t(amount)-progress), give=std::min(life_goals::held(s,item),need);
    if(!give && need) return false;
    if(give) {
        if(item==gems) {
            s.mock_gems-=unsigned(give);
            send_gems(peer,s);
            s.progress.gems_spent+=uint64_t(give);
            achievements::record(peer,s,achievements::gems_spent,int64_t(s.progress.gems_spent));
        } else { s.inventory.remove(item,unsigned(give)); side::send_inventory(peer,s); }
    }
    say(peer,"`9Delivered "+std::to_string(give)+" "+side::item_name(item)+"!"+(need>give?" "+std::to_string(need-give)+" to go!":""));
    playmod_manager::play(s,"audio/pop.wav");
    progress+=uint32_t(give);
    return int64_t(progress)>=amount;
}
inline void burst(const Session& s,uint8_t effect) { side::world_packet(consumable_effects::effect_packet(effect,s.x+10,s.y+15,0,0)); }
inline void step_done(ENetPeer* peer,Session& s) {
    side::overlay(peer,"`9Quest step complete!!``");
    burst(s,0x30);
    playmod_manager::play(s,"audio/achievement.wav");
}
// ToggleClothing(item, true) for a reward whose slot does not already hold it.
inline void wear(ENetPeer* peer,Session& s,uint16_t id) {
    if(id>=clothing_slots.size() || clothing_slots[id]>=9 || !s.inventory.quantity(id) || s.clothing[clothing_slots[id]]==id) return;
    s.clothing[clothing_slots[id]]=id;
    progress::on_equip(peer,s);
    side::each_player([&](ENetPeer* p,Session&) { social::appearance(p,s); });
}
// CompleteLegendaryQuest @008ae890.
inline void complete(ENetPeer* peer,Session& s,int quest) {
    auto& q=s.progress.quests;
    q.legendary=q.legendary_progress=0;
    if(const auto reward=table[quest].reward) { side::give(peer,s,reward,1); wear(peer,s,reward); }
    else { q.legend=true; name_state(s); }
    consumable_items::act(s,"/cheer");
    burst(s,0x5a);
    side::world_say("`9>> `#"+safe_name(s.name)+"`` has completed the `9"+table[quest].name+"`` and earned the `9"+reward_name(quest)+"``!!!");
    log("LEGENDARY "+printable(s.name)+" finished "+table[quest].name);
}
// TurnInQuestStep @008af330.
inline bool turn_in(ENetPeer* peer,Session& s) {
    auto& q=s.progress.quests;
    const auto* step=current(q);
    if(!step) return false;
    if(step->type==life_goals::bring?!deliver(peer,s,q.legendary_progress,step->item,step->amount):int64_t(q.legendary_progress)<step->amount) return false;
    q.legendary_progress=0;
    step_done(peer,s);
    const int done=step_of(q)+1;
    log("LEGENDARY "+printable(s.name)+" quest="+std::to_string(quest_of(q))+" step "+std::to_string(done)+" done");
    if(done<step_count) ++q.legendary;
    // Achievement event 14: families 67, 68, 69 raised to the finished step count.
    for(int id:{67,68,69}) achievements::announce(peer,s,achievements::credit(s.progress,uint8_t(id),done,true));
    return true;
}
// InitRingStep @008aedc0: amount = max(1, int(RandomRangeFloat(0.5, 1.5) * base));
// Dirt, Crystal Block and Fire Escape stand for a random item of a rarity range.
inline void init_ring(QuestState& q,int task) {
    const auto& t=ring_tasks[task];
    quests::CRandom r; r.seed(uint32_t(side::rng()()));
    const int amount=std::max(1,int(std::uniform_real_distribution<float>(.5f,1.5f)(side::rng())*float(t.amount)));
    int item=t.item;
    if(t.item==2) item=quests::random_item(quests::catalog(),5,20,r);
    else if(t.item==262) item=quests::random_item(quests::catalog(),70,100,r);
    else if(t.item==998) item=quests::random_item(quests::catalog(),40,60,r);
    q.ring_step=uint32_t(task*100+int(q.ring_step%100));
    q.ring_goal=uint32_t(std::max(item,0)*20000+std::min(amount,19999));
    q.ring_progress=0;
}
// CompleteRingQuest @008c11f0.
inline void complete_ring(ENetPeer* peer,Session& s) {
    auto& q=s.progress.quests;
    q.ring_step=q.ring_goal=q.ring_progress=0;
    const auto ring=rings[side::random(int(std::size(rings)))];
    side::give(peer,s,ring,1); wear(peer,s,ring);
    consumable_items::act(s,"/cheer");
    burst(s,0x5a);
    side::world_say("`9>> `#"+safe_name(s.name)+"`` has completed the `9Quest For The Ring`` and earned "+(ring==1904?"":"the ")+"`9"+side::item_name(ring)+"``!");
    achievements::announce(peer,s,achievements::credit(s.progress,75,1,true));
    log("RINGQUEST "+printable(s.name)+" prize "+side::item_name(ring));
}
// TurnInRingQuestStep @008c1d60.
inline bool turn_in_ring(ENetPeer* peer,Session& s) {
    auto& q=s.progress.quests;
    if(!ring_active(q)) return false;
    const int task=ring_task(q), done=int(q.ring_step%100);
    if(ring_tasks[task].type==life_goals::bring?!deliver(peer,s,q.ring_progress,ring_item(q),ring_amount(q)):int64_t(q.ring_progress)<ring_amount(q)) return false;
    q.ring_progress=0;
    step_done(peer,s);
    if(done+1>=ring_steps) { q.ring_goal=0; gain_xp(peer,s,100); complete_ring(peer,s); return true; }
    q.ring_step=uint32_t(task*100+done+1);
    int next=task; while(next==task) next=side::random(ring_count);
    init_ring(q,next);
    gain_xp(peer,s,100);
    return true;
}

// ---- tiles ----
// The wizard and the ringmaster turn towards the player (tile flag 0x20).
inline void face(const Session& s,size_t tile) {
    const bool left=float(tile%100*32+16)>s.x+10;
    const auto flags=consumable_items::flags_at(tile), next=uint16_t(left?flags|0x20:flags&~0x20);
    if(next==flags) return;
    consumable_items::set_flags(tile,next); consumable_items::publish(tile);
}
inline void show(ENetPeer* peer,const std::string& page) { if(!page.empty()) call(peer,{V::str("OnDialogRequest"),V::str(page)}); }
inline void talk_ringmaster(ENetPeer* peer,Session& s,size_t tile) {
    face(s,tile);
    if(!holidays::active(0)) { side::bubble(peer,s.id,"Don't bother the Ringmaster when he's resting."); return; }
    show(peer,ringmaster_dialog(s,tile));
}
// OnUseWizard @0063ebb0 needs edit access, so a stranger's wrench falls through to the lock message.
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(item!=32 || x<0 || y<0 || x>=100 || y>=60 || !within_reach(s,x,y)) return false;
    const auto tile=size_t(y*100+x);
    const auto fg=room().game.foreground[tile];
    if(fg==ringmaster) { talk_ringmaster(peer,s,tile); return true; }
    if(fg!=wizard || !consumable_items::access(s,tile)) return false;
    face(s,tile);
    show(peer,wizard_dialog(s,tile));
    return true;
}
// HandleTileActivateRequest @00598450: the orb and the Ringmaster.
inline bool activate(ENetPeer* peer,Session& s,unsigned x,unsigned y) {
    if(!social::near_tile(s,x,y)) return false;
    const auto tile=size_t(y*100+x);
    const auto fg=room().game.foreground[tile];
    if(fg==ringmaster) { talk_ringmaster(peer,s,tile); return true; }
    if(fg!=great_orb) return false;
    if(s.inventory.quantity(orb)) return true;
    if(!s.inventory.add(orb,1)) { side::bubble(peer,s.id,"You need more room to carry a Legendary Orb."); return true; }
    side::send_inventory(peer,s);
    side::overlay(peer,"`9You have claimed a Legendary Orb!``");
    burst(s,0x2e);
    return true;
}
// DidFuriousForRiddle @0059a1d0: /furious within 64 px of the Great Legendary
// Orb of LEGENDARYMOUNTAIN, holding an orb. X-Ray Specs, a Yeti Hat and
// Zombie-Stompin' Boots, each alone, have to follow within a second of each other.
struct Fury { uint64_t last=0; unsigned seen=0; };
inline Fury fury;
inline unsigned fury_bit(const Session& s) {
    const bool specs=s.clothing[4]==144, hat=s.clothing[7]==2234, boots=s.clothing[3]==788;
    return specs && !hat && !boots?1u:!specs && hat && !boots?2u:!specs && !hat && boots?4u:0u;
}
inline void furious(ENetPeer* peer,Session& s) {
    if(travel::world()!="LEGENDARYMOUNTAIN" || !s.inventory.quantity(orb)) return;
    const auto& g=room().game;
    const auto at=std::find(g.foreground.begin(),g.foreground.end(),great_orb);
    if(at==g.foreground.end()) return;
    const auto tile=size_t(at-g.foreground.begin());
    if(std::hypot(s.x+10-float(tile%100*32+16),s.y+15-float(tile/100*32+16))>64) return;
    const auto now=side::now_ms();
    if(fury.last+1000<now) fury.seen=0;
    fury.last=now; fury.seen|=fury_bit(s);
    if(fury.seen!=7) return;
    fury={};
    if(s.inventory.add(ouroboros,1)) {
        side::send_inventory(peer,s);
        call(peer,{V::str("OnTalkBubble"),V::sint(int32_t(s.id)),V::str("`9I got a Code Block: Ouroboros!``"),V::sint(0),V::sint(1)});
    } else side::give(peer,s,ouroboros,1);
    // KillEverybodyWithItem @0058a070.
    side::each_player([&](ENetPeer* p,Session& o) {
        if(moderation::is_mod(o) || !o.inventory.quantity(orb)) return;
        adventure::reset_checkpoint(p,o);
        begin_death(o,"the fury of the orb");
    });
    side::world_say("`4THE FURY OF THE ORB IS UNLEASHED!!``");
}
inline bool command(ENetPeer* peer,Session& s,const std::string& text) {
    const auto word=side::lower(text.substr(0,text.find(' ')));
    if(word=="/furious" && !s.respawn_at) furious(peer,s); // the emote itself follows
    if(word=="/legend" && moderation::is_mod(s)) { // OnInput 00541e45: moderators toggle the title
        s.progress.quests.legend=!s.progress.quests.legend;
        name_state(s);
        say(peer,s.progress.quests.legend?"toggling legendary name on":"toggling legendary name off"); // 0093ce06, 0093cdea
        return true;
    }
    return false;
}
// OnPunchedTreeWithFruit @005a83b0: a Legendary Wizard tree becomes the wizard and yields nothing.
inline bool harvested(gameplay::World& g,gameplay::Result& r,int x,int y,uint16_t seed) {
    if(seed!=wizard_seed) return false;
    const auto tile=size_t(y*100+x);
    consumable_items::set_tile(tile,wizard);
    consumable_items::set_flags(tile,uint16_t(side::random(2)?0x20:0));
    r.packets.push_back(g.lock_update(tile));
    r.packets.push_back(consumable_effects::effect_packet(0x30,float(x*32+16),float(y*32+16),0,0));
    side::world_sfx("audio/achievement.wav");
    return true;
}
// The Legen, Dary, star and Mutated trees give only their own seed back.
inline bool seed_only(uint16_t seed) { return seed==1787 || seed==1789 || seed==2035 || seed==2037 || seed==4455; }

// HandleWizardDialog @008b7450 and HandleRingmasterDialog @008c2cf0.
inline std::optional<size_t> dialog_tile(const Session& s,const std::map<std::string,std::string>& f) {
    const auto x=field(f,"tilex"), y=field(f,"tiley");
    if(!side::digits(x,2) || !side::digits(y,2) || std::stoi(y)>=60) return std::nullopt;
    if(!within_reach(s,std::stoi(x),std::stoi(y))) return std::nullopt; // [S] the reference does not re-check the distance
    return size_t(std::stoi(y)*100+std::stoi(x));
}
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    const bool wizards=which=="wizard_quests" || which=="wizard_begin" || which=="wizard_turnin" || which=="wizard_quit" || which=="wizard_arg";
    const bool ringers=which=="ring_quests" || which=="ring_begin" || which=="ring_turnin" || which=="ring_quit";
    if(!wizards && !ringers) return false;
    const auto tile=dialog_tile(s,f);
    if(!tile || which=="wizard_arg") return true;
    const auto fg=room().game.foreground[*tile];
    const auto click=field(f,"buttonClicked");
    auto& q=s.progress.quests;
    if(wizards) {
        if(fg!=wizard) { side::bubble(peer,s.id,"Huh? The wizard has vanished!"); return true; }
        if(!consumable_items::access(s,*tile)) return true;
        if(which=="wizard_quests") {
            if(click=="psst") show(peer,riddle_dialog(*tile));
            else if(click.rfind("quest",0)==0 && click.size()==6 && click[5]>='0' && click[5]<'0'+quest_count && !q.legendary && s.level>=40)
                show(peer,start_dialog(click[5]-'0',*tile));
            else if(!click.empty() && click!="Cancel") side::bubble(peer,s.id,"You've confused the poor old wizard.");
        } else if(which=="wizard_begin") {
            const auto n=field(f,"questnum");
            // [S] The reference trusts the reply; a running quest or a low level is refused here.
            if(!side::digits(n,1) || std::stoi(n)>=quest_count || q.legendary || s.level<40) return true;
            q.legendary=uint32_t(std::stoi(n)+1)*20; q.legendary_progress=0;
            show(peer,quest_dialog(s,*tile));
        } else if(which=="wizard_turnin" && current(q)) {
            if(click=="none") side::bubble(peer,s.id,"`9Good luck! You can do it!``");
            else if(click=="quit_quest") show(peer,quit_dialog(quest_of(q),*tile));
            else if(click=="turn_in") {
                const int quest=quest_of(q), step=step_of(q);
                if(!turn_in(peer,s)) side::bubble(peer,s.id,"`9Thanks! Keep it coming!``");
                else if(step+1<step_count) show(peer,quest_dialog(s,*tile));
                else {
                    complete(peer,s,quest);
                    consumable_items::set_tile(*tile,0);
                    side::smoke_poof(float(*tile%100*32+16),float(*tile/100*32+16));
                    consumable_items::publish(*tile);
                }
            }
        } else if(which=="wizard_quit" && q.legendary) {
            q.legendary=q.legendary_progress=0;
            side::overlay(peer,"`9Okay! You are no longer on this Quest! Good luck!``");
        }
        return true;
    }
    if(fg!=ringmaster) { side::bubble(peer,s.id,"Huh? The ringmaster has vanished!"); return true; }
    if(which=="ring_quests") { if(click=="startringquest" && !q.ring_goal) show(peer,ring_start_dialog(*tile)); }
    else if(which=="ring_begin") {
        if(q.ring_goal || s.level<20 || !holidays::active(0)) return true; // [S] re-checked, as above
        if(s.inventory.quantity(ticket)<10) { side::bubble(peer,s.id,"You don't have 10 Golden Tickets!"); return true; }
        s.inventory.remove(ticket,10); side::send_inventory(peer,s);
        side::bubble(peer,s.id,"The Ringmaster collects your Golden Tickets!");
        q.ring_step=0;
        init_ring(q,side::random(ring_count));
        show(peer,ring_quest_dialog(s,*tile));
    } else if(which=="ring_turnin" && q.ring_goal) {
        if(click=="none") side::bubble(peer,s.id,"`9Good luck! You can do it!``");
        else if(click=="quit_quest") show(peer,ring_quit_dialog(*tile));
        else if(click=="turn_in") {
            if(!turn_in_ring(peer,s)) side::bubble(peer,s.id,"`9Thanks! Keep it coming!``");
            else show(peer,ring_quest_dialog(s,*tile));
        }
    } else if(which=="ring_quit" && q.ring_goal) {
        q.ring_step=q.ring_goal=q.ring_progress=0;
        side::overlay(peer,"`9Okay! You are no longer on the Ring Quest! Good luck!``");
    }
    return true;
}
} // namespace legendary
