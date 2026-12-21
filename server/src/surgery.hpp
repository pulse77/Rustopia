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
// Values and texts from the constructor table.
inline const Illness illnesses[18]={
    {"bird flu",0,0,0,100,0,25,15,-10,0,false,true,"","","Patient is showing signs of the bird flu."},
    {"monkey flu",0,0,0,150,0,40,15,0,0,false,true,"","","Patient is showing signs of the monkey flu."},
    {"turtle flu",0,0,0,50,0,60,15,-10,0,false,true,"","","Patient is showing signs of the turtle flu."},
    {"a broken leg",0,1,1,0,5,0,10,0,0,true,false,"","","Patient broke his leg."},
    {"a broken arm",0,1,0,0,5,0,10,0,0,true,false,"","","Patient broke his arm."},
    {"a herniated disc",3,0,0,30,0,0,10,0,0,true,false,"You repaired the disc!","You've opened up the vertebrae.","Patient's spine is damaged."},
    {"a heart attack",2,0,0,0,0,0,10,0,0,true,false,"You grafted in some nice new arteries!","The heart is now exposed for operating.","Patient had a heart attack."},
    {"kidney failure",2,0,0,50,0,20,10,0,50,true,false,"You popped in a fresh new kidney!","You now have access to the bad kidney.","Patient suffers from kidney failure."},
    {"a lung tumor",1,0,0,0,0,0,10,0,0,true,false,"You excised the tumor!","The lungs are now exposed.","Patient has a tumor in their lung."},
    {"a brain tumor",5,0,0,0,0,0,10,0,0,true,false,"You excised the tumor!","You've finally found the tumor!","Patient has a brain tumor, deep inside."},
    {"serious trauma",2,2,1,0,15,0,16,-20,50,true,false,"You repaired it.","You found the lung puncture.","Patient suffered serious trauma with a punctured lung."},
    {"massive trauma",3,2,2,0,20,0,20,-20,50,true,false,"You cauterized it.","You found the internal bleed.","Patient suffered massive trauma with internal bleeding."},
    {"self-esteem issues",1,0,0,0,0,0,10,0,0,false,false,"You rearranged their face!","You have cut into the nasal area.","Patient wants a nose job."},
    {"a liver infection",2,0,0,100,0,10,15,0,50,true,false,"You treated the source of the infection!","You've accessed the liver.","Patient has a liver infection."},
    {"a serious head injury",1,0,0,0,20,0,15,-10,100,true,false,"You reduced the swelling!","You've opened the skull.","Patient has a serious head injury."},
    {"swallowed a World Lock",2,0,0,50,5,0,10,-10,0,true,false,"You got the lock out! (You don't get to keep it)","You've opened the stomach.","Patient has swallowed a world lock."},
    {"appendicitis",3,0,0,100,0,20,15,0,50,true,true,"You yanked out the appendix!","You now have access to the appendix.","Patient suffers from appendicitis."},
    {"broken everything",2,0,4,33,6,0,10,-10,50,true,false,"You removed the gravel!","You've found gravel in the knees.","Patient was run over by a truck."},
};
enum Modifier { none, hemophiliac, resistant, filthy, hyperactive, tough_skin };
enum class Outcome { ongoing, cured, died, gave_up };

struct State {
    int illness=1;   // 1..18
    int blood=200, temp=0, sleep=0, dirt=10, vis=0, incisions=0, broken=0, shattered=0;
    int fix_stage=0, heart_stop=0, bleed=0, fever=0, tools_used=0;
    bool lab=false, scan=false;
    Modifier modifier=none;
    std::string last="The patient is prepped for surgery.", note; // the tool line and what Update added
    Outcome outcome=Outcome::ongoing;
    const Illness& info() const { return illnesses[illness-1]; }
    int needed() const { return info().incisions+(modifier==tough_skin && info().incisions?1:0); }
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
        case splint: return s.scan;
        case pins: case clamp:
            return (tool==clamp || s.scan) && s.incisions && !(s.modifier==tough_skin && s.incisions==1);
        case defibrillator: return s.heart_stop!=0;
        case ultrasound: return !s.scan;
        case lab_kit: return !s.lab;
        case transfusion: return s.blood<200;
        default: return true;
    }
}
inline void die(State& s,const std::string& why) { s.last=why; s.outcome=Outcome::died; }
inline std::string diagnosis_text(const State& s,bool lab_work) {
    if(s.diagnosed() && (lab_work?s.info().lab:s.info().scan)) return "discovering they are suffering from "+std::string(s.info().name)+"!";
    if(s.info().scan && s.info().lab) return "discovering part of their diagnosis.";
    return lab_work?"and have antibiotics at the ready.":"but didn't find any abnormal masses.";
}
// Per-turn Update: `note` holds the event line, the last event winning.
inline void update(State& s,std::mt19937& rng) {
    auto roll=[&](int n){ return int(rng()%unsigned(n)); };
    const int vis_before=s.vis;
    bool dead=false;
    s.note.clear();
    if(!s.heart_stop) {
        if(s.sleep>0) {
            s.sleep-=s.modifier==hyperactive?2:1;
            if(s.sleep<1) { s.sleep=0; s.note="`4The patient wakes up!``"; }
            if(roll(20)==0) { s.heart_stop=1; s.note="`4The patient's heart has stopped!``"; }
        } else if(s.incisions>0) {
            s.note="`4The patient screams and flails!``";
            s.bleed+=10; s.vis-=5*s.incisions;
        }
    }
    if(s.heart_stop && ++s.heart_stop>3) { s.note="`4The patient was not resuscitated in time.``"; dead=true; }
    s.dirt+=(s.bleed/3+1)*(s.modifier==filthy?2:1);
    if(s.dirt>=20) s.fever+=1;
    s.dirt=std::min(s.dirt,30);
    const int haze=std::min(15,s.bleed/2+s.incisions*2);
    s.vis=s.vis-haze<-20 && !vis_before?-15:s.vis-haze;
    s.blood-=(s.heart_stop?s.bleed/2:s.bleed)+(s.modifier==hemophiliac?s.bleed/2:0);
    if(s.blood<1) { s.note="`4The patient has bled out!``"; dead=true; }
    s.temp+=s.fever;
    if(s.temp>=200) { s.note="`4The patient has succumbed to infection.``"; dead=true; }
    s.temp=std::max(0,s.temp);
    if(s.fever<0) s.fever/=2;
    if(s.diagnosed() && s.fix_stage==0 && s.incisions==s.needed()) {
        s.note+=(s.note.empty()?"":" ")+std::string(s.info().opened);
        s.fix_stage=1;
    }
    if(dead) { die(s,s.note); return; }
    if(s.diagnosed() && s.fix_stage==2 && !s.incisions && !s.broken && !s.shattered && s.temp<=30
       && s.bleed<=4 && s.fever<=9 && !s.heart_stop) s.outcome=Outcome::cured;
}
// Skill failure roll: 30 - surgeon skill/4 (2 once achievement 51 is earned), minus
// visibility/2 for every tool but the sponge, halved with a Stethoscope.
inline int fail_chance(const State& s,uint16_t tool,bool stethoscope,int skill=0) {
    int chance=skill<0?2:30-skill/4;
    if(tool!=sponge) chance-=s.vis/2;
    if(stethoscope) chance/=2;
    return chance;
}
// UseTool. The caller has already checked and consumed the item.
// fail_roll>=0 replaces the random 0..99 roll (tests).
inline void use(State& s,uint16_t tool,std::mt19937& rng,bool stethoscope=false,int fail_roll=-1,int skill=0) {
    const int chance=fail_chance(s,tool,stethoscope,skill);
    const bool fail=(fail_roll>=0?fail_roll:int(rng()%100))<chance;
    const std::string failed="[`4Skill Fail ("+std::to_string(chance)+"%)``] `6";
    std::string& text=s.last;
    ++s.tools_used;
    const auto& i=s.info();
    switch(tool) {
        case sponge:
            if(fail) { text=failed+"You somehow managed to eat the sponge.``"; break; }
            text=s.vis<0?"You mopped up the operating site.":"`6Everything was already clean, you wasted a sponge!``";
            s.vis=0;
            break;
        case scalpel:
            if(s.sleep<1) { die(s,"`4You just stabbed someone who was fully awake!``"); return; }
            if(s.incisions>=s.needed() && !(s.shattered && s.incisions<(s.modifier==tough_skin?2:1))) {
                s.bleed+=5; text="`4You stabbed the patient in a vital organ!``";
            } else if(fail) { ++s.incisions; s.bleed+=3; text=failed+"This will leave a nasty scar, but you managed to cut the right place.``"; }
            else { ++s.incisions; s.bleed+=1; text="You've made a neat incision."; }
            if(s.incisions==1 && s.modifier==tough_skin) text+=" With such tough skin, it'll take another cut to get through.";
            break;
        case anesthetic:
            if(fail) { s.vis-=10; text=failed+"You end up inhaling all the anesthetic yourself. You feel woozy.``"; break; }
            s.sleep+=10;
            if(s.sleep>16) { die(s,"`4You put the patient to sleep. Permanently.``"); return; }
            text="The patient falls into a deep sleep.";
            break;
        case antiseptic:
            if(fail) text=failed+"You spilled the antiseptic on your shoes. They are very clean now.``";
            else { s.dirt=std::max(0,s.dirt-15); text="You disinfected the operating site."; }
            break;
        case antibiotics:
            if(fail) { s.fever+=7; text=failed+"This is the wrong medication! The bacteria like it.``"; break; }
            s.temp=std::max(0,s.temp-(s.modifier==resistant?10:20));
            s.fever-=s.modifier==resistant?15:30;
            text="You used antibiotics to reduce the patient's infection.";
            break;
        case splint:
            if(fail) { s.bleed+=3; text=failed+"You somehow just cut the patient with a splint.``"; }
            else if(!s.broken) text="Please don't slap patients with splints.";
            else { --s.broken; text="You splinted a broken bone."; }
            break;
        case pins:
            if(fail) { s.bleed+=3; text=failed+"You jabbed the pin through an artery!``"; }
            else if(!s.shattered) text="We're not impressed with your pin-juggling.";
            else { --s.shattered; ++s.broken; text="You pinned a shattered bone together. Don't forget to splint it!"; }
            break;
        case stitches:
            if(fail) text=failed+"You somehow tied yourself up in stitches.``";
            else if(s.incisions) { --s.incisions; s.bleed=s.incisions?std::max(0,s.bleed-5):0; text="You stitched up an incision."; }
            else if(s.bleed>0) { s.bleed-=5; text="You bandaged some injuries."; }
            else text="You can't stitch the patient's mouth shut.";
            break;
        case clamp:
            if(fail) text=failed+"You clamped your nose shut.``";
            else if(!s.incisions) text="The blood vessels are inside.";
            else { s.bleed=std::max(0,s.bleed-5); text="You clamped some blood vessels."; }
            break;
        case transfusion:
            if(fail) { s.dirt=30; text=failed+"You spilled blood everywhere!``"; }
            else { s.blood=std::min(200,s.blood+66); text="You transfused several pints of blood into your patient."; }
            break;
        case defibrillator:
            if(fail) text=failed+"You electrocuted yourself!``";
            else if(s.heart_stop) { s.heart_stop=0; text="You shocked the patient back to life!"; }
            else { s.heart_stop=1; text="You stopped the patient's heart."; }
            break;
        case ultrasound: {
            if(fail) { text=failed+"You scanned the nurse with your ultrasound.``"; break; }
            s.scan=true;
            text="You scanned the patient, "+diagnosis_text(s,false);
            auto bones=[](int n,const char* kind){ return std::to_string(n)+kind+(n>1?"s":""); };
            if(s.broken || s.shattered) text+=" You found "+(s.broken?bones(s.broken," broken bone"):"")
                +(s.broken && s.shattered?" and ":"")+(s.shattered?bones(s.shattered," shattered bone"):"")+".";
            break;
        }
        case lab_kit:
            if(fail) text=failed+"You contaminated the sample.``";
            else { s.lab=true; text="You performed lab work on the patient, "+diagnosis_text(s,true); }
            break;
        case fix_it:
            --s.tools_used; // Fix It is virtual and costs nothing
            if(!can_use(s,fix_it)) text="You can't fix his problem right now.";
            else if(fail) text=failed+"You screwed it up! Try again.``";
            else { s.fix_stage=2; text=i.fixed; }
            break;
        default: text="You can't use that tool right now."; break;
    }
    update(s,rng);
}
// Header @00715140.
inline std::string header(const State& s) {
    std::string h;
    auto line=[&](const std::string& t){ h+="add_smalltext|"+t+"|left|\n"; };
    if(!s.diagnosed()) line("`4The patient has not been diagnosed.``");
    else {
        line(s.info().diagnosis);
        if(s.fix_stage==1 && *s.info().opened) line(s.info().opened);
        if(s.fix_stage==2 && *s.info().fixed) line(s.info().fixed);
    }
    if(s.modifier==hemophiliac && s.lab) line("`9The patient is a hemophiliac.``");
    if(s.modifier==resistant && s.lab) line("`9The patient has an antibiotic-resistant infection.``");
    if(s.modifier==filthy) line("`9The patient is absolutely filthy.``");
    if(s.modifier==hyperactive) line("`9The patient is hyperactive.``");
    if(s.modifier==tough_skin && s.scan) line("`9The patient exhibits very tough skin. Possibly a superhero.``");
    line(std::string("Pulse: ")+(s.blood>150?"`2Strong``":s.blood>100?"`3Steady``":s.blood>50?"`6Weak``":"`4Extremely Weak``")
        +"    Status: "+(s.heart_stop?"`4Heart stopped!``"
            :s.sleep<1?(!s.incisions && (!s.needed() || s.fix_stage==2)?"`3Awake``":"`4Awake``")
            :s.sleep<3?"`6Coming to``":s.sleep<14?"`2Unconscious``":"`4Near coma!``"));
    const float degrees=float(s.temp)*12/200+98.6f;
    std::ostringstream shown; shown<<degrees;
    line("Temp: `"+std::string(degrees<100?"2":degrees<103?"3":degrees<108?"6":"4")+shown.str()+"``    Operation site: "
        +(s.dirt>=20?"`4Unsanitary``":s.dirt>=15?"`6Unclean``":s.dirt>=10?"`3Not sanitized``":"`2Clean``"));
    if(s.vis<-19) line("`4You can't see what you are doing!``");
    else if(s.vis<-9) line("`6It is becoming hard to see your work.``");
    const char* cut_colour=!s.info().incisions?"2":s.fix_stage<2?(s.incisions<s.needed()?"3":"2"):s.incisions?"6":"2";
    std::string wounds="Incisions: `"+std::string(cut_colour)+std::to_string(s.incisions)+"``    ";
    if(s.scan && (s.broken || s.shattered)) {
        wounds+="Bones: ";
        if(s.broken) wounds+=(s.broken>1?"`4":"`6")+std::to_string(s.broken)+" broken``";
        if(s.shattered) wounds+=(s.broken?", ":"")+std::string(s.shattered>1?"`4":"`6")+std::to_string(s.shattered)+" shattered``";
    }
    line(wounds);
    if(s.bleed>=20) line("Patient is losing blood `4very quickly!``");
    else if(s.bleed>=10) line("Patient is `6losing blood!``");
    else if(s.bleed>=5) line("Patient is losing blood `3slowly.``");
    if(s.fever>=20) line("Patient's fever is `4climbing rapidly!``");
    else if(s.fever>=10) line("Patient's fever is `6climbing.``");
    else if(s.fever>=5) line("Patient's fever is `3slowly rising.``");
    h+="add_spacer|small|\n";
    if(!s.last.empty()) line("`3"+s.last+"``");
    if(!s.note.empty()) line("`3"+s.note+"``");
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
// GivePrize lines; %p is the patient, %s the prize with its article.
inline const char* flavour[]={"Hey, somebody left %s in this patient last time they operated!",
    "The Growtopian Hippocratic Society has awarded you %s for your surgical triumph!",
    "%p's parents are so glad you saved their child that they give you %s!",
    "After a surgery like that, you decide you deserve %s."};
constexpr const char* robot_flavour="%p's programmers are so glad you saved their robot that they give you %s!";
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
