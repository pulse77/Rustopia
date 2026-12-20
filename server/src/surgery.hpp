// SPDX-License-Identifier: MIT
#pragma once
// Surgery: ClientSurgery::InitSickness @0070a790, CanUseTool @0070a4b0,
// IsDiagnosed @0070a450, UseTool @0070dd70, Update @0070d020, Header @00715140,
// Fail @0070ace0, GivePrize @0070b9e0, Abandon @0070a5a0, Exit @0070a6e0,
// illness table in the constructor @00711350; SurgeryManager::StartSurgery
// @00714e00; ClientDialog::OnRequestSurgeryDialog @00620250, HandleSurgeryItem
// @00620e70, HandleSurgE @00697ad0; GetSurgeryPrizeList @00709e20.
// See docs/research/server-parity/side-systems.md ("Surgery").

namespace surgery {
constexpr uint16_t bed=1256, robot=4296, sponge=1258, scalpel=1260, anesthetic=1262, antiseptic=1264,
    antibiotics=1266, splint=1268, stitches=1270, fix_it=1296, pins=4308, transfusion=4310,
    defibrillator=4312, clamp=4314, ultrasound=4316, lab_kit=4318, empty_tray=4320,
    caduceus=4298, golden_caduceus=4300, stethoscope=3130;
// Dialog order.
inline const std::pair<uint16_t,const char*> tools[]={
    {sponge,"Sponge"},{scalpel,"Scalpel"},{stitches,"Stitches"},{antibiotics,"Antibiotics"},{antiseptic,"Antiseptic"},
    {fix_it,"Fix It!"},{ultrasound,"Ultrasound"},{lab_kit,"Lab Kit"},{anesthetic,"Anesthetic"},{defibrillator,"Defibrillator"},
    {splint,"Splint"},{pins,"Pins"},{clamp,"Clamp"},{transfusion,"Transfusion"}};

struct Illness {
    const char* name; int incisions, broken, shattered, temp, bleed, fever, dirt, vis, blood_loss; bool scan, lab;
    const char* fixed; const char* opened; const char* diagnosis;
};
// Values from the constructor table. Only the herniated-disc texts are in the
// audit; the other fixed/opened/diagnosis sentences are private placeholders.
inline const Illness illnesses[18]={
    {"bird flu",0,0,0,100,0,25,15,-10,0,false,true,"","","Patient has a viral infection."},
    {"monkey flu",0,0,0,150,0,40,15,0,0,false,true,"","","Patient has a viral infection."},
    {"turtle flu",0,0,0,50,0,60,15,-10,0,false,true,"","","Patient has a viral infection."},
    {"a broken leg",0,1,1,0,5,0,10,0,0,true,false,"You set the leg!","You've exposed the leg bones.","Patient's leg is broken."},
    {"a broken arm",0,1,0,0,5,0,10,0,0,true,false,"You set the arm!","You've exposed the arm bones.","Patient's arm is broken."},
    {"a herniated disc",3,0,0,30,0,0,10,0,0,true,false,"You repaired the disc!","You've opened up the vertebrae.","Patient's spine is damaged."},
    {"a heart attack",2,0,0,0,0,0,10,0,0,true,false,"You repaired the heart!","You've exposed the heart.","Patient's heart is damaged."},
    {"kidney failure",2,0,0,50,0,20,10,0,50,true,false,"You repaired the kidney!","You've exposed the kidneys.","Patient's kidneys are failing."},
    {"a lung tumor",1,0,0,0,0,0,10,0,0,true,false,"You removed the tumor!","You've exposed the lung.","Patient has a mass in the lung."},
    {"a brain tumor",5,0,0,0,0,0,10,0,0,true,false,"You removed the tumor!","You've exposed the brain.","Patient has a mass in the brain."},
    {"serious trauma",2,2,1,0,15,0,16,-20,50,true,false,"You repaired the internal damage!","You've exposed the injuries.","Patient has internal injuries."},
    {"massive trauma",3,2,2,0,20,0,20,-20,50,true,false,"You repaired the internal damage!","You've exposed the injuries.","Patient has massive internal injuries."},
    {"self-esteem issues",1,0,0,0,0,0,10,0,0,false,false,"You gave the patient a new nose!","You've opened up the nose.","Patient doesn't like their nose."},
    {"a liver infection",2,0,0,100,0,10,15,0,50,true,false,"You cleaned out the liver!","You've exposed the liver.","Patient's liver is infected."},
    {"a serious head injury",1,0,0,0,20,0,15,-10,100,true,false,"You repaired the skull!","You've opened up the skull.","Patient's skull is fractured."},
    {"swallowed a World Lock",2,0,0,50,5,0,10,-10,0,true,false,"You removed the World Lock!","You've opened up the stomach.","Patient has a World Lock in their stomach."},
    {"appendicitis",3,0,0,100,0,20,15,0,50,true,true,"You removed the appendix!","You've exposed the appendix.","Patient's appendix is inflamed."},
    {"broken everything",2,0,4,33,6,0,10,-10,50,true,false,"You put the patient back together!","You've exposed the bones.","Patient's bones are shattered."},
};
enum Modifier { none, hemophiliac, resistant, filthy, hyperactive, tough_skin };
enum class Outcome { ongoing, cured, died, gave_up };

struct State {
    int illness=1;   // 1..18
    int blood=200, temp=0, sleep=0, dirt=10, vis=0, incisions=0, broken=0, shattered=0;
    int fix_stage=0, heart_stop=0, bleed=0, fever=0, tools_used=0;
    bool lab=false, scan=false;
    Modifier modifier=none;
    std::string last="The patient is prepped for surgery.";
    Outcome outcome=Outcome::ongoing;
    const Illness& info() const { return illnesses[illness-1]; }
    int needed() const { return info().incisions+(modifier==tough_skin?1:0); }
    bool diagnosed() const { return (!info().scan || scan) && (!info().lab || lab); }
};
// InitSickness.
inline State start(std::mt19937& rng) {
    auto roll=[&](int n){ return int(rng()%unsigned(n)); };
    State s;
    s.illness=roll(18)+1;
    const auto& i=s.info();
    s.blood=200-i.blood_loss; s.temp=i.temp; s.dirt=i.dirt; s.vis=i.vis;
    s.broken=i.broken; s.shattered=i.shattered; s.bleed=i.bleed; s.fever=i.fever;
    if(!*i.opened) s.fix_stage=1;
    if(!*i.fixed) s.fix_stage=2;
    if(roll(3)==0) s.modifier=Modifier(1+roll(5));
    if(s.modifier==resistant && s.illness==2) s.modifier=none;
    return s;
}
// CanUseTool.
inline bool can_use(const State& s,uint16_t tool) {
    if(s.vis<-19) return tool==sponge;
    switch(tool) {
        case fix_it: return s.fix_stage==1 && s.diagnosed();
        case antibiotics: return s.lab;
        case clamp: return s.incisions==(s.modifier==tough_skin?1:0);
        case transfusion: return s.blood<200;
        default: return true;
    }
}
inline void die(State& s,const std::string& why) { s.last=why; s.outcome=Outcome::died; }
inline std::string diagnosis_text(const State& s) {
    if(s.diagnosed()) return "discovering they are suffering from "+std::string(s.info().name)+".";
    if(s.info().scan || s.info().lab) return "discovering part of their diagnosis.";
    return "but didn't find any abnormal masses.";
}
// Per-turn Update.
inline void update(State& s,std::mt19937& rng) {
    auto roll=[&](int n){ return int(rng()%unsigned(n)); };
    std::vector<std::string> notes;
    if(s.heart_stop) {
        if(++s.heart_stop>3) { die(s,"The patient was not resuscitated in time."); return; }
    } else {
        if(s.sleep>0) {
            s.sleep=std::max(0,s.sleep-(s.modifier==hyperactive?2:1));
            if(!s.sleep) notes.push_back("The patient wakes up!");
        }
        if(!s.sleep && s.incisions) {
            notes.push_back("The patient screams and flails!");
            s.bleed+=10; s.vis-=5*s.incisions;
        }
        if(roll(20)==0) { s.heart_stop=1; notes.push_back("The patient's heart has stopped!"); }
    }
    s.dirt+=(s.bleed/3+1)*(s.modifier==filthy?2:1);
    if(s.dirt>=20) s.fever+=1;
    s.dirt=std::min(s.dirt,30);
    s.vis-=std::min(15,s.bleed/2+s.incisions*2);
    s.blood-=s.bleed+(s.modifier==hemophiliac?s.bleed/2:0);
    if(s.blood<=0) { die(s,"The patient has bled out!"); return; }
    s.temp=std::max(0,s.temp+s.fever);
    if(s.temp>=200) { die(s,"The patient has succumbed to infection."); return; }
    if(s.fever<0) s.fever=std::min(0,s.fever+5); // decay rate toward 0 not recovered
    if(s.diagnosed() && s.fix_stage==0 && s.incisions==s.needed()) { notes.push_back(s.info().opened); s.fix_stage=1; }
    if(s.diagnosed() && s.fix_stage==2 && !s.incisions && !s.broken && !s.shattered && s.temp<=30
       && s.bleed<=4 && s.fever<=9 && !s.heart_stop) s.outcome=Outcome::cured;
    for(const auto& n:notes) s.last+=" "+n;
}
// Skill failure roll: 30 - surgeon achievement level/4 (no achievements here),
// minus visibility/2 for every tool but the sponge, halved with a Stethoscope.
inline int fail_chance(const State& s,uint16_t tool,bool stethoscope) {
    int chance=30;
    if(tool!=sponge) chance-=s.vis/2;
    if(stethoscope) chance/=2;
    return chance;
}
// UseTool. The caller has already checked and consumed the item.
// fail_roll>=0 replaces the random 0..99 roll (tests).
inline void use(State& s,uint16_t tool,std::mt19937& rng,bool stethoscope=false,int fail_roll=-1) {
    const int chance=fail_chance(s,tool,stethoscope);
    const bool fail=(fail_roll>=0?fail_roll:int(rng()%100))<chance;
    const std::string prefix=fail?"[`4Skill Fail ("+std::to_string(chance)+"%)`` ":"";
    std::string text;
    ++s.tools_used;
    const auto& i=s.info();
    switch(tool) {
        case sponge:
            if(fail) text="You somehow managed to eat the sponge.";
            else if(s.vis<0) { s.vis=0; text="You mopped up the operating site."; }
            else text="Everything was already clean, you wasted a sponge!";
            break;
        case scalpel: {
            if(!s.sleep) { die(s,"You just stabbed someone who was fully awake!"); return; }
            const bool needed=(s.fix_stage<2 && s.incisions<s.needed()) || s.shattered>0;
            if(!needed) { s.bleed+=5; text="You stabbed the patient in a vital organ!"; }
            else if(fail) { ++s.incisions; s.bleed+=3; text="This will leave a nasty scar..."; }
            else { ++s.incisions; s.bleed+=1; text="You've made a neat incision."; }
            break;
        }
        case anesthetic:
            if(fail) { s.vis-=10; text="You end up inhaling all the anesthetic yourself."; break; }
            s.sleep+=10;
            if(s.sleep>16) { die(s,"You put the patient to sleep. Permanently."); return; }
            text="You put the patient to sleep.";
            break;
        case antiseptic:
            if(fail) text="You spilled the antiseptic.";
            else { s.dirt=std::max(0,s.dirt-15); text="You sanitized the operating site."; }
            break;
        case antibiotics:
            if(fail) { s.fever+=7; text="This is the wrong medication! The bacteria like it."; break; }
            s.temp=std::max(0,s.temp-(s.modifier==resistant?10:20));
            s.fever-=s.modifier==resistant?15:30;
            text="You gave the patient antibiotics.";
            break;
        case splint:
            if(!s.broken) text="Please don't slap patients with splints.";
            else if(fail) { s.bleed+=3; text="You fumbled the splint."; }
            else { --s.broken; text="You splinted a broken bone."; }
            break;
        case pins:
            if(!s.shattered) text="There are no shattered bones to pin.";
            else if(fail) { s.bleed+=3; text="You fumbled the pins."; }
            else { --s.shattered; ++s.broken; text="You pinned a shattered bone together. Don't forget to splint it!"; }
            break;
        case stitches:
            if(s.incisions) {
                --s.incisions; s.bleed=s.incisions?std::max(0,s.bleed-5):0; text="You stitched up an incision.";
            } else if(s.bleed>0) { s.bleed=std::max(0,s.bleed-5); text="You bandaged some injuries."; }
            else text="You can't stitch the patient's mouth shut.";
            break;
        case clamp: s.bleed=std::max(0,s.bleed-5); text="You clamped the bleeding."; break;
        case transfusion:
            if(fail) { s.dirt=30; text="You spilled blood everywhere."; }
            else { s.blood=std::min(200,s.blood+66); text="You gave the patient a transfusion."; }
            break;
        case defibrillator:
            if(fail) text="You electrocuted yourself!";
            else if(s.heart_stop) { s.heart_stop=0; text="You restarted the patient's heart!"; }
            else { s.heart_stop=1; text="You stopped the patient's heart!"; }
            break;
        case ultrasound:
            s.scan=true;
            text="You scanned the patient, "+diagnosis_text(s)+" Bones: "+std::to_string(s.broken)+" broken, "+std::to_string(s.shattered)+" shattered.";
            break;
        case lab_kit: s.lab=true; text="You performed lab work on the patient, "+diagnosis_text(s); break;
        case fix_it:
            --s.tools_used; // Fix It is virtual and costs nothing
            if(!(s.fix_stage==1 && s.diagnosed())) { text="You can't fix his problem right now."; break; }
            if(fail) text="You screwed it up! Try again.";
            else { s.fix_stage=2; text=i.fixed; }
            break;
        default: text="You can't use that tool right now."; break;
    }
    s.last=prefix+text+(fail?"]":"");
    update(s,rng);
}
// Header @00715140.
inline std::string header(const State& s) {
    std::string h;
    auto line=[&](const std::string& t){ h+="add_smalltext|"+t+"|left|\n"; };
    static const char* mods[]={"","`9The patient is a hemophiliac.``","`9The patient's infection is antibiotic-resistant.``",
        "`9The patient is filthy.``","`9The patient is hyperactive.``","`9The patient has tough skin.``"};
    if(s.modifier) line(mods[s.modifier]);
    if(!s.diagnosed()) line("`4The patient has not been diagnosed.``");
    else line("Diagnosis: "+std::string(s.info().diagnosis));
    line(std::string("Pulse: ")+(s.blood>150?"Strong":s.blood>100?"Steady":s.blood>50?"Weak":"Extremely Weak"));
    line(std::string("Status: ")+(s.heart_stop?"Heart stopped":!s.sleep?"Awake":s.sleep<4?"Coming to":s.sleep<12?"Unconscious":"Near coma"));
    line(std::string("Operation site: ")+(s.dirt<10?"Clean":s.dirt<15?"Not sanitized":s.dirt<20?"Unclean":"Unsanitary"));
    if(s.vis<-19) line("You can't see what you are doing!");
    else if(s.vis<-9) line("It is becoming hard to see your work.");
    line("Incisions: "+std::to_string(s.incisions));
    if(s.scan) line("Bones: "+std::to_string(s.broken)+" broken, "+std::to_string(s.shattered)+" shattered");
    if(s.bleed>=20) line("Patient is losing blood very quickly!"); else if(s.bleed>=10) line("Patient is losing blood!"); else if(s.bleed>=5) line("Patient is losing blood slowly");
    if(s.fever>=20) line("Temperature is climbing rapidly!"); else if(s.fever>=10) line("Temperature is climbing"); else if(s.fever>=5) line("Temperature is slowly rising");
    line(s.last);
    return h;
}
inline std::string dialog(const State& s,const std::string& patient,const gameplay::Inventory& bag) {
    std::string d="set_default_color|`o\nadd_label_with_icon|big|`w"+patient+"``|left|18|\n"+header(s)+"text_scaling_string|Defibrillator|\n";
    for(const auto& [id,label]:tools) {
        const unsigned have=id==fix_it?1:bag.quantity(id);
        if(have && can_use(s,id)) d+="add_button_with_icon|tool"+std::to_string(id)+"|"+label+"|noflags|"+std::to_string(id)+"|"+std::to_string(have)+"|\n";
        else d+="add_button_with_icon|nulltool||noflags|"+std::to_string(empty_tray)+"||\n";
    }
    return d+"add_button_with_icon||END_LIST|noflags|0||\nadd_button|cancel|Give up!|noflags|0|0|\nend_dialog|surgery|||\n";
}
// GetSurgeryPrizeList: total weight 25349.
inline const std::pair<uint16_t,int> prizes[]={
    {1494,2},{1252,2},{1274,20},{1506,30},{1242,690},{1244,690},{1246,690},{1248,690},{1256,690},{2586,690},
    {1282,690},{1284,690},{1286,690},{1288,690},{1290,1290},{1292,1290},{1294,1290},
    {1258,1850},{1260,1850},{1262,1850},{1264,1850},{1266,1850},{1268,1850},{1270,1850},
    {2976,100},{3172,300},{3536,200},{3790,50},{4176,100},{4080,50},{4322,125},{2992,200},{764,200},{782,200},{4990,50}};
inline std::pair<uint16_t,int> roll_prize(std::mt19937& rng) {
    int total=0; for(const auto& p:prizes) total+=p.second;
    int roll=int(rng()%unsigned(total));
    for(const auto& p:prizes) if((roll-=p.second)<0) return p;
    return prizes[0];
}
// Surgery Day swaps (AH_Surgery): 10% each.
inline uint16_t surgery_day_swap(uint16_t item,std::mt19937& rng) {
    static const std::pair<uint16_t,uint16_t> swaps[]={{1242,4328},{1244,4326},{1246,4330},{3536,4324}};
    for(const auto& [from,to]:swaps) if(item==from && rng()%10==0) return to;
    return item;
}
inline const char* flavour[]={"Hey, somebody left %s in this patient last time they operated!",
    "The Growtopian Hippocratic Society has awarded you %s for your surgical triumph!",
    "%p's parents are so glad you saved them, they gave you %s!",
    "After a surgery like that, you decide you deserve %s!"};
// Caduceus compaction: 100 Caducei become one Golden Caduceus past 200.
inline bool add_caduceus(gameplay::Inventory& bag) {
    if(bag.quantity(caduceus)>=200) {
        auto next=bag;
        if(!next.remove(caduceus,100) || !next.add(golden_caduceus,1)) return false;
        bag=next;
    }
    return bag.add(caduceus,1);
}
struct Active {
    State state;
    uint32_t surgeon=0, patient=0; // connection ids; patient 0 = Surg-E
    std::string patient_name, world;
    size_t robot_tile=0;
};
inline std::map<uint32_t,Active> active; // by surgeon connection id
inline bool involved(uint32_t id) {
    for(const auto& [surgeon,a]:active) if(surgeon==id || a.patient==id) return true;
    return false;
}
} // namespace surgery
