// SPDX-License-Identifier: MIT
#pragma once
// Pet battle engine: BattlePetDefList helpers and PetBattle as pure logic.
// Every rule names the historical function (references/server-binaries/...,
// Linux server build). The engine owns no sockets: it produces text lines
// (SendTextToPlayers), secret lines for one side and an end result; the glue in
// pet_battles.hpp sends them and grants rewards. The state payload and the
// events are the game packet 0x21 messages of GameWorld::SendPetBattlePacket
// @0058b440; the 5.63 client reads the same fields (HandlePetBattleEvent
// 0x140550660, ClientPetBattle::Init 0x14082ac10).
#include "pet_battle_defs.hpp"
#include <array>
#include <functional>

namespace pet_battles {
// ------------------------------------------------------------ definitions
// BattlePetDefList::GetPetByItemID @00846080: linear search.
inline const Def* find(int id) {
    for(const auto& d:defs) if(d.item==id) return &d;
    return nullptr;
}
// PetIsDisabled: unknown ids count as disabled.
inline bool disabled(int id) { const auto* d=find(id); return !d || !d->enabled; }
enum Type { attack=0, self_heal=1, self_status=2, passive=3, special=4, attack_self_status=5, weather_power=6, heal_partner=7, revive=8 };
enum Flag { no_block=1, no_dodge=2, after_hit=4, both_enemies=8, secret=0x10, auto_inactive=0x20 };
// PetBattleColorCode / PetBattleElementName.
inline std::string element_color(int e) {
    switch(e) { case 0: return "`2"; case 1: return "`4"; case 2: return "`9"; case 3: return "`1"; default: return "`w"; }
}
inline std::string element_name(int e) {
    static const char* names[]={"Earth","Fire","Air","Water"};
    return element_color(e)+(e>=0 && e<4?names[e]:"???")+"``";
}
// Element superiority (AdjustDamageForElementsAndStatus @0088a820): Fire beats
// Earth, Earth beats Air, Air beats Water, Water beats Fire.
inline int beats(int e) { switch(e) { case 1: return 0; case 0: return 2; case 2: return 3; case 3: return 1; default: return -1; } }

// ePetStatusType names, PetBattleStatusName @00846cf0.
inline std::string status_name(int s) {
    switch(s) {
        case 0: return "None"; case 2: return "Dodge"; case 3: return "Burning"; case 4: case 0x15: return "Thorns";
        case 5: return "Supercharged"; case 6: return "Stunned"; case 7: return "Bad Luck"; case 8: return "Possessed";
        case 9: return "Nightmares"; case 10: return "Reanimate"; case 0xb: return "Infected"; case 0xc: return "Disco Fever";
        case 0xd: return "Frozen"; case 0xe: return "Block"; case 0xf: return "Wall"; case 0x10: return "Grow";
        case 0x11: return "Critical"; case 0x13: return "Doomed"; case 0x14: case 0x21: return "No Swap"; case 0x16: return "Rush";
        case 0x17: return "Mired"; case 0x18: return "Chill"; case 0x19: case 0x1f: return "Might"; case 0x1a: return "Regeneration";
        case 0x1b: return "Corrosion"; case 0x1c: return "Melted"; case 0x1d: return "Enthralled"; case 0x1e: return "Absorb";
        case 0x20: return "Toasty"; case 0x22: return "Surprise"; case 0x23: return "Smoke Cloud"; case 0x24: return "Escape";
        case 0x25: return "Extra Life"; case 0x26: return "Dodge Chance"; case 0x27: return "Armor"; case 0x28: return "Fast Cooldown";
        case 0x29: return "Haze"; case 0x2a: return "Firestorm"; case 0x2b: return "Toxic Gas"; case 0x2c: return "Soothing Mist";
        case 0x2d: return "Counting Sheep"; case 0x2e: return "Bonus If Avoided"; case 0x2f: return "Bonus on Superior";
        case 0x30: return "Trauma"; case 0x31: return "Heal In Back"; case 0x32: return "Static Charge"; case 0x33: return "Ethereal";
        case 0x34: return "Dawn Of The Dead"; case 0x35: return "Bursting Spores"; case 0x36: return "Extend Cooldowns";
        default: return s>=0x37?"???":"Force Swap";
    }
}
// PetBattle::StatusIsWeather @0088c400, StatusIsPositive @0088c410, StatusIsPassive @0088d7f0.
inline bool status_weather(int s) { return s>=0x29 && s<=0x2d; }
inline bool status_positive(int s) {
    switch(s) {
        case 2: case 4: case 5: case 10: case 0xe: case 0xf: case 0x10: case 0x11: case 0x15: case 0x16: case 0x19: case 0x1a:
        case 0x1e: case 0x1f: case 0x20: case 0x22: case 0x23: case 0x24: case 0x25: case 0x26: case 0x27: case 0x28:
        case 0x31: case 0x32: case 0x33: case 0x34: case 0x37: case 0x38: return true;
        default: return false;
    }
}
inline bool status_passive(int s) { return (s>=0x25 && s<=0x28) || s==0x31 || s==0x34 || s==0x37 || s==0x38; }

// GetRandomPart @00721190: Random(50) into this table (index 0x22 is the default "Tor").
inline const char* const name_parts[50]={"Death","Gar","Lite","Wave","Rat","Zero","Grow","Mouse","Luck","Bucks","Cry","Board",
    "You","Flash","Banana","Einst","Azure","Grip","Punch","Laugh","Solid","Snake","Duck","Len","Sickle","Bill","Smile","Joy",
    "Shiny","Watch","Pie","Dawn","Brave","Head","Tor","Fairy","Smell","Dar","Tiny","Krazy","Bob","Burp","Tickle","Wiggle",
    "Squish","Fun","Good","Bad","Fire","Cake"};

// BattlePetDefList::FullPetName @008463a0: prefixes of the two lower DNA
// strands (smaller id first), then the suffix of the first strand. A "y" is
// inserted between two vowels at a joint. "???" for unknown ids.
inline bool vowel(char c) { c=char(std::tolower(static_cast<unsigned char>(c))); return c=='a'||c=='e'||c=='i'||c=='o'||c=='u'; }
inline std::string full_name(int a,int b,int c) {
    const auto *da=find(a), *d1=find(std::min(b,c)), *d2=find(std::max(b,c));
    if(!da || !d1 || !d2) return "???";
    std::string out=d1->prefix;
    auto join=[&](const std::string& next) {
        if(!out.empty() && !next.empty() && vowel(out.back()) && vowel(next.front())) out+="y";
        out+=next;
    };
    join(d2->prefix); join(da->suffix);
    if(!out.empty()) out[0]=char(std::toupper(static_cast<unsigned char>(out[0])));
    return out;
}
// BattlePetDefList::DescribePower @00847050.
inline std::string describe_power(int id) {
    const auto* d=find(id);
    if(!d) return "???";
    std::string out=element_color(d->element)+d->power+"``: ";
    if(!d->enabled) out+="`4DISABLED! Will be usable again in a future game update.`` ";
    if(d->type==weather_power) out+="`5Weather Effect``. ";
    out+=d->description;
    if(d->amount>0) {
        if(d->type==heal_partner || d->type==self_heal) out+=" Heals "+std::to_string(d->amount)+" life.";
        else if(d->type==revive) out+=" Restores "+std::to_string(d->amount)+"% life.";
        else out+=" Inflicts "+std::to_string(d->amount)+" "+element_name(d->element)+" damage.";
    }
    if((d->flags&3)==3) out+=" Can't be dodged or blocked.";
    else if(d->flags&no_block) out+=" Can't be blocked.";
    else if(d->flags&no_dodge) out+=" Can't be dodged.";
    if(d->flags&secret) out+=" Isn't visible to your enemy.";
    if(d->flags&auto_inactive) out+=" Is used automatically when you are inactive.";
    if(d->type==weather_power) out+="Replaces any other active Weather Effect.";
    if(d->cooldown>0) out+=" Cooldown: "+std::to_string(d->cooldown)+"s";
    return out;
}
// BattlePetDefList::ChooseRandomPet @00846770: rarity-weighted pick over the
// enabled defs (RandomRange(0,total)), repeated until the element matches
// (-1 = any) and the id differs from both exclusions.
template<class R> inline int choose_random(int element,int not1,int not2,R&& random) {
    int total=0;
    for(const auto& d:defs) if(d.enabled) total+=d.rarity;
    for(int tries=0;tries<100000;++tries) {
        int roll=random(total);
        for(const auto& d:defs) {
            if(!d.enabled) continue;
            if(roll<d.rarity) {
                if((element<0 || d.element==element) && d.item!=not1 && d.item!=not2) return d.item;
                break;
            }
            roll-=d.rarity;
        }
    }
    return defs[0].item;
}

// ------------------------------------------------------------ battle state
// PetBattle layout (per side p at +p*400): +0x08 name, +0x10 client,
// +0x18 trainer tile, +0x20 swap lock, +0x24 AI timer, +0x28 chosen action,
// pets at +0x30/+0x58 (name, life, max, 3 powers, 3 cooldowns), 10 status
// slots at +0x80 (type, remaining ms, value, element, tick ms, counter, stacks).
struct Status { int type=0, remaining=0, value=0, element=0, tick=0, counter=0, stacks=1; };
struct Pet { std::string name; int life=0, max=0; std::array<int,3> power{}, cd{}; };
struct Side {
    std::string name;
    uint32_t client=0;        // session id; 0 = Pet Trainer tile
    int trainer_tile=-1;
    bool trainer_present=true; // set by the glue before each update
    int swap_lock=0, ai_timer=0, action=0;
    std::array<Pet,2> pet;
    std::array<Status,10> st;
};
// One SendPetBattlePacket call. Header positions: event +0x03, a +0x04,
// b +0x08, c +0x30, d +0x14, f +0x28; the battle id is at +0x2c.
struct Event { uint8_t event=0; int a=0,b=0,c=0,d=0; float f=0; };
enum : uint8_t { ev_avatar=0, ev_state=1, ev_cancel=2, ev_swap=3, ev_power=4, ev_status=5, ev_damage=6, ev_heal=7,
                 ev_damage_back=8, ev_heal_back=9, ev_input=10, ev_weather=11, ev_fx=12, ev_power_back=13 };
inline wire::Bytes packet(uint32_t battle,const Event& e) {
    auto b=wire::update(0x21,{},e.a,e.d);
    b[7]=e.event;
    wire::put32(b,12,uint32_t(e.b)); wire::put_float(b,44,e.f);
    wire::put32(b,48,battle); wire::put32(b,52,uint32_t(e.c));
    return b;
}
struct Outcome { bool done=false; int winner=-1; bool forfeit=false; };

struct Battle {
    std::string world;
    uint32_t id=0;                            // +0x328, gNextPetBattleID
    std::vector<Event> events;                // game packet 0x21 broadcasts, in order
    bool active=false;
    uint64_t last=0;
    std::array<Side,2> side;
    int weather=0, weather_left=0, weather_value=0, weather_element=0, weather_tick=0; // +0x32c..+0x338
    int background=0, total=0;                // +0x33c, +0x340
    bool crit=false, resisted=false;          // +0x350, +0x351
    int modifier=0;                           // +0x354
    std::vector<std::string> lines;           // SendTextToPlayers (immediate)
    std::vector<std::string> queued;          // +0x358 log lines, flushed at the end of Update
    std::vector<std::pair<int,std::string>> secret_lines;
    std::function<int(int)> random=[](int n) { static std::mt19937 r{std::random_device{}()}; return n<=0?0:int(r()%unsigned(n)); };
    int range(int a,int b) { return a>=b?a:a+random(b-a); }

    Pet& active_pet(int s) { return side[size_t(s)].pet[0]; }
    Pet& back_pet(int s) { return side[size_t(s)].pet[1]; }
    int slot(int s,int type) const {
        for(int i=0;i<10;++i) if(side[size_t(s)].st[size_t(i)].type==type) return i;
        return -1;
    }
    bool has(int s,int type) const { return slot(s,type)>=0; }
    int value(int s,int type) const { const int i=slot(s,type); return i<0?0:side[size_t(s)].st[size_t(i)].value; }
    std::string label(int s,bool back=false) { return side[size_t(s)].name+"'s "+side[size_t(s)].pet[back?1:0].name; }
    void text(const std::string& line) { lines.push_back(line); }
    // Fast Cooldown passive (status 0x28) shortens every cooldown by value s.
    int fast_cooldown(int s) const { return value(s,0x28)*1000; }

    void emit(uint8_t event,int a,int b,int c,int d,float f=0.f) { events.push_back({event,a,b,c,d,f}); }
    // PetBattle::EndStatus @0088a0e0 / RemoveStatusByType @0088a780.
    void end_status(int s,int i) {
        auto& st=side[size_t(s)].st[size_t(i)];
        if(st.type) emit(ev_status,s,st.type,-1,0);
        st=Status{};
    }
    void remove_type(int s,int type) { for(int i=0;i<10;++i) if(side[size_t(s)].st[size_t(i)].type==type) end_status(s,i); }
    // PetBattle::GetOldestStatusSlot @0088c470: the negative non-passive
    // status with the least time left (stand-in for "oldest": the slot has no
    // start time, so the smallest remaining time is used; inferred).
    int oldest_negative(int s) const {
        int best=-1;
        for(int i=0;i<10;++i) {
            const auto& st=side[size_t(s)].st[size_t(i)];
            if(!st.type || status_positive(st.type) || status_passive(st.type) || st.remaining<0) continue;
            if(best<0 || st.remaining<side[size_t(s)].st[size_t(best)].remaining) best=i;
        }
        return best;
    }

    // PetBattle::AdjustDamageForElementsAndStatus @0088a820.
    int adjust(int damage,int element,int attacker,int defender,bool back,int power) {
        crit=false;
        int pct=100-value(defender,0x27);
        const auto* d=find(power);
        if(power==4254 && attacker>=0) {
            const auto& p=active_pet(attacker);
            if(p.max>0) pct+=(p.max-p.life)*100/p.max;
        }
        const auto* target_def=find(side[size_t(defender)].pet[back?1:0].power[0]);
        const int target_element=target_def?target_def->element:-1; // pet element = first strand (inferred)
        if(element>=0 && target_element>=0) {
            if(beats(target_element)==element) pct-=25;
            else if(beats(element)==target_element) pct+=25+(d && d->status==0x2f?d->status_value:0);
        }
        if(attacker>=0) {
            if(power!=-1) pct+=value(attacker,5);
            pct+=value(attacker,0x19);
            if(const int i=slot(attacker,0x1f);i>=0) pct+=side[size_t(attacker)].st[size_t(i)].value*side[size_t(attacker)].st[size_t(i)].stacks;
            pct-=value(attacker,7);
        }
        if(d && d->status==0x2e && (has(defender,2) || has(defender,0x23) || has(defender,0xe) || has(defender,0xf))) pct+=d->status_value;
        pct+=value(defender,7);
        if(const int i=slot(defender,0x1b);i>=0) pct+=side[size_t(defender)].st[size_t(i)].value*side[size_t(defender)].st[size_t(i)].stacks;
        pct+=value(defender,0x1c);
        pct-=value(defender,0x33);
        if(weather==0x29) pct+=element==1?weather_value:-weather_value;
        pct=std::max(pct,0);
        modifier=pct-100;
        int out=(damage*pct+50)/100;
        if(attacker>=0) if(const int c=value(attacker,0x11);c && random(100)<c) { out*=2; crit=true; }
        return out;
    }

    // PetBattle::Heal @0088d820 and HealBackGuy @0088e810.
    void heal(int s,int amount,const std::string& source,bool back=false) {
        auto& p=side[size_t(s)].pet[back?1:0];
        const std::string by=source.empty()?"":" by "+source;
        if(!back && has(s,0x30)) { text("Trauma prevented "+label(s)+" from healing for "+std::to_string(amount)+by+"!"); return; }
        p.life=std::min(p.max,p.life+amount);
        emit(back?ev_heal_back:ev_heal,s,0,amount,p.life);
        text(label(s,back)+" is healed for "+std::to_string(amount)+by+"!");
    }
    // PetBattle::DoDamage @00896d60 (dot=true is the "suffers" form) and
    // DoDamageToBackGuy @0088df90. Returns true when the pet is knocked out.
    // fx is their float argument: 0, 1 for Retaliation, 4 for Thorns.
    bool damage(int s,int amount,const std::string& source,bool dot=false,bool back=false,float fx=0.f) {
        auto& p=side[size_t(s)].pet[back?1:0];
        if(p.life<1) return true;
        if(!back && has(s,0x1e)) { crit=false; heal(s,amount,"Absorb"); return false; }
        p.life=std::max(0,p.life-amount);
        emit(back?ev_damage_back:ev_damage,s,0,amount,p.life,fx);
        const std::string number=crit?"`9"+std::to_string(amount)+"!!``":std::to_string(amount);
        std::string pct;
        if(modifier) pct=std::string(" (")+(modifier>0?"+":"")+std::to_string(modifier)+"%)";
        std::string line=label(s,back)+(dot?" suffers ":" is hit for ")+number+" damage"+pct;
        if(!source.empty()) line+=(dot?" from ":" by ")+source;
        bool knocked=false;
        if(p.life<1) {
            const int r=back?-1:slot(s,10);
            if(r>=0) {
                const int v=side[size_t(s)].st[size_t(r)].value;
                p.life=p.max*v/100;
                line+=", `4knocking it unconscious``... `2but it gets back up with "+std::to_string(v)+"% life``!";
                end_status(s,r);
                emit(ev_heal,s,0,p.life,p.life);
            } else { line+=", `4knocking it unconscious!``"; knocked=true; }
        } else {
            line+="!";
            // Static Charge (4294): each hit adds a charge, up to 10, for 30 s.
            if(std::find(p.power.begin(),p.power.end(),4294)!=p.power.end() && !back) apply_status(s,0x32,2,5,30,1);
        }
        text(line);
        crit=false; modifier=0;
        if(knocked && !back) dawn_of_the_dead(s);
        return knocked;
    }
    // Dawn of the Dead (4332) in DoDamage: once per battle, a dead partner rises with value% life.
    void dawn_of_the_dead(int s) {
        auto& p=active_pet(s);
        for(size_t i=0;i<3;++i) {
            if(p.power[i]!=4332 || p.cd[i]>2000) continue;
            if(back_pet(s).life>=1) return;
            const auto* d=find(4332);
            p.cd[i]=d->cooldown*1000;
            back_pet(s).life=0;
            heal(s,back_pet(s).max*d->status_value/100,"Dawn of the Dead",true);
            return;
        }
    }

    // PetBattle::OnStatusApply @0088a1a0: Stunned, Disco Fever, Enthralled and
    // Frozen lock the skills; Frozen also blocks swapping and ends status 2,
    // Burning and Disco Fever.
    void on_status_apply(int s,int type,int seconds) {
        if(type!=6 && type!=0xc && type!=0xd && type!=0x1d) return;
        if(resisted) return;
        auto& sd=side[size_t(s)];
        for(auto& c:sd.pet[0].cd) c=std::max(c,seconds*1000);
        if(type!=0xd) return;
        sd.swap_lock=std::max(sd.swap_lock,seconds*1000);
        remove_type(s,2); remove_type(s,3); remove_type(s,0xc);
    }
    // PetBattle::ApplyStatus @00895090.
    void apply_status(int s,int type,int element,int value_,int seconds,int stacks) {
        if(!type || !seconds) return;                                    // ApplyStatus @00895810
        if(!status_positive(type) && resisted) return;                   // Duck's Back
        if(seconds>=2 && !status_positive(type) && !status_passive(type) && type!=0x13)
            if(const int e=value(s,0x37)) seconds=std::max(1,seconds-e);   // Exoskeleton
        if(type==0x12 || type==1) { if(back_pet(s).life>0) swap(s,1000,type==0x12); return; }
        if(type==0x36) { for(auto& c:active_pet(s).cd) if(c>0) c+=value_*1000; emit(ev_status,s,0x36,1,0,float(value_)); return; }
        if(type==0x2e || type==0x2f) return;
        auto& sd=side[size_t(s)];
        int i=slot(s,type);
        if(i<0) {
            i=slot(s,0);
            if(i<0) return;
            auto& st=sd.st[size_t(i)];
            st=Status{type,seconds==-1?-1:seconds*1000,value_,element,0,0,stacks};
            emit(ev_status,s,type,1,stacks,float(seconds*1000));
        } else {
            auto& st=sd.st[size_t(i)];
            st.remaining=seconds*1000;
            if(type==0x10) { st.stacks+=stacks; while(st.stacks>0x11) st.stacks-=3; }
            else if(type==0x1f || type==0x20 || type==0x1b) st.stacks=std::min(20,st.stacks+stacks);
            else if(type==0x32) st.stacks=std::min(10,st.stacks+stacks);
            const bool stacking=type==0x10 || type==0x1f || type==0x20 || type==0x1b || type==0x32;
            emit(ev_status,s,type,1,stacking?st.stacks:stacks,float(seconds*1000));
        }
        on_status_apply(s,type,seconds);
    }

    // PetBattle::DoSwap @008946f0.
    void swap(int s,int cooldown,bool keep_statuses) {
        auto& sd=side[size_t(s)];
        if(sd.pet[1].life==0) return;
        std::swap(sd.pet[0],sd.pet[1]);
        for(int i=0;i<10;++i) {
            const auto st=sd.st[size_t(i)];
            if(!keep_statuses || st.remaining==-1) end_status(s,i);
            else if(st.type) on_status_apply(s,st.type,st.remaining/1000);
        }
        apply_passives(s,true);
        const int lock=std::max(0,cooldown-fast_cooldown(s));
        for(auto& c:sd.pet[0].cd) c=std::max(c,lock);
        sd.swap_lock=3000; sd.action=0;
        emit(ev_swap,s,0,sd.pet[0].power[0],lock,3000.f);
        queued.push_back("`9"+label(s)+" leaps into action!``");
        const int e=1-s, i=slot(e,0x22);
        if(i>=0) {
            const auto st=side[size_t(e)].st[size_t(i)];
            damage(s,adjust(st.value,st.element,e,s,true,-1),"a `4SURPRISE!``",false,true);
            damage(s,adjust(st.value,st.element,e,s,false,-1),"a `4SURPRISE!``");
            emit(ev_fx,0,s,0,0);
            end_status(e,i);
        }
    }
    // PetBattle::ApplyPassives @00895830.
    void apply_passives(int s,bool announce) {
        auto& p=active_pet(s);
        for(size_t i=0;i<3;++i) {
            const auto* d=find(p.power[i]);
            if(!d || d->type!=passive || !d->status) continue;
            apply_status(s,d->status,d->element,d->status_value,-1,1);
            if(announce && (d->item!=4332 || p.cd[i]<=2000)) text(label(s)+describe_status(s,d->status,d->status_value,d->status_seconds,d->amount));
        }
    }

    // PetBattle::DescribeStatusApply @00891880 (value/seconds from the power).
    std::string describe_status(int s,int type,int v,int seconds,int amount) {
        const auto n=[](int x) { return std::to_string(x); };
        if(seconds>=2 && !status_positive(type) && !status_passive(type))
            if(const int e=value(s,0x37)) seconds=std::max(1,seconds-e);
        switch(type) {
            case 1: return ", knocking it out of the fight!";
            case 2: case 0x23: return ", dodging attacks for the next "+n(seconds)+"s.";
            case 3: return ", setting it on fire for "+n(v)+" damage per second for "+n(seconds)+"s!";
            case 4: return ", retaliating for "+n(v)+" damage when hit for the next "+n(seconds)+"s.";
            case 5: return ", making its next attack hit for "+n(v)+"% more damage.";
            case 6: case 0x1d: return ", disabling all skills for "+n(seconds)+"s.";
            case 7: return ", making it suffer "+n(v)+"% more damage, and inflict "+n(v)+"% less damage, for "+n(seconds)+"s.";
            case 8: return ", making it use a random skill on the wrong target.";
            case 9: return ", making it fail with skills "+n(v)+"% of the time for "+n(seconds)+"s.";
            case 10: return ", it will resurrect with "+n(v)+"% life if beaten within "+n(seconds)+"s.";
            case 0xb: return ", infecting it for "+n(v)+" damage per second for "+n(seconds)+"s.";
            case 0xc: return ", making it dance uncontrollably for "+n(seconds)+"s, and suffering "+n(v)+" damage per second.";
            case 0xd: return ", freezing it solid for "+n(seconds)+"s.";
            case 0xe: case 0xf: return ", blocking attacks for the next "+n(seconds)+"s.";
            case 0x11: return ", granting a "+n(v)+"% chance of doing double damage for "+n(seconds)+"s.";
            case 0x12: return ", swapping its spirit!";
            case 0x13: return ". It will die in "+n(seconds)+"s!";
            case 0x14: case 0x21: return ", blocking it from swapping for "+n(seconds)+"s.";
            case 0x15: return ", retaliating for "+n(v)+" damage against the next hit within "+n(seconds)+"s.";
            case 0x16: return ", doubling ability speeds for "+n(seconds)+"s.";
            case 0x17: return ", halving ability speeds for "+n(seconds)+"s.";
            case 0x18: return ", adding "+n(v)+"s to the cooldown of any skill used in the next "+n(seconds)+"s.";
            case 0x19: return ", increasing damage dealt by "+n(v)+"% for "+n(seconds)+"s.";
            case 0x1a: return ", healing "+n(v)+" every second for "+n(seconds)+"s.";
            case 0x1b: case 0x1c: return ", making it suffer "+n(v)+"% more damage for "+n(seconds)+"s.";
            case 0x1e: return ", absorbing damage for "+n(seconds)+"s.";
            case 0x1f: return ", enraging it to inflict "+n(v)+"% more damage for "+n(seconds)+"s.";
            case 0x20: {
                const int i=slot(s,0x20);
                if(i>=0 && side[size_t(s)].st[size_t(i)].stacks+1!=1)
                    return ", summoning another Toasty for a total of "+n(v*(side[size_t(s)].st[size_t(i)].stacks+1))+" damage every 3s for "+n(seconds)+"s.";
                return ", summoning a Toasty that attacks for "+n(v)+" damage every 3s for "+n(seconds)+"s.";
            }
            case 0x22: return ". It will surprise opponents with "+n(v)+" damage if they swap within "+n(seconds)+"s.";
            case 0x24: return ", ready to escape in a cloud of smoke if struck within "+n(seconds)+"s.";
            case 0x25: return " has "+n(v)+"% more life for the whole battle.";
            case 0x26: return " has "+n(v)+"% to dodge attacks for the whole battle.";
            case 0x27: return " takes "+n(v)+"% less damage from all attacks.";
            case 0x28: return " recharges all skills "+n(v)+"s faster.";
            case 0x2e:
                if(has(s,2) || has(s,0x23)) return ", which suffered "+n(v)+"% extra damage by trying to dodge!";
                if(has(s,0xe) || has(s,0xf)) return ",which suffered "+n(v)+"% extra damage by trying to block!";
                return "";
            case 0x30: return ", preventing it from healing for "+n(seconds)+"s.";
            case 0x31: return " heals "+n(v)+" life every 5s when inactive.";
            case 0x33: return ", making it suffer "+n(v)+"% less damage for "+n(seconds)+"s.";
            case 0x34: return " resurrects a dead partner on its own death.";
            case 0x35: return ", infecting it with spores that will burst for "+n(v)+" damage after "+n(seconds)+"s.";
            case 0x36: return ", extending its active cooldowns by "+n(v)+"s.";
            case 0x37: return " suffers negative effects for "+n(v)+" fewer seconds.";
            case 0x38: return " resists any negative effect, once every "+n(seconds)+"s.";
            case 0x39: return ", webbing it for "+n(v)+" damage per second for "+n(seconds)+"s, and keeping it from swapping out.";
            default: (void)amount; return "";
        }
    }

    // PetBattle::CalculateHit @0088c960: 1 hit, 2 dodged, 3 blocked,
    // 4 failed, 5 escaped. Failure text is appended to line.
    int calculate_hit(int s,int target,const Def& d,std::string& line) {
        resisted=false;
        if(target!=s) {
            auto& tp=active_pet(target);
            for(size_t i=0;i<3;++i) if(tp.power[i]==4608 && tp.cd[i]<=2000) resisted=true; // Duck's Back
        }
        if(const int nm=value(s,9);nm && random(100)<nm) { line+=", but it messed up!"; return 4; }
        if(d.item==4510) {
            for(int i=0;i<10;++i) {
                const auto& st=side[size_t(s)].st[size_t(i)];
                if(st.type && status_positive(st.type) && !status_passive(st.type)) {
                    line+=", consuming its \""+status_name(st.type)+"\" effect";
                    end_status(s,i);
                    return 1;
                }
            }
            line+=", but failed without a positive effect to consume";
            return 4;
        }
        if(d.item==3238 && back_pet(s).life<1) { line+=", but it has no friend to freeze!"; return 4; }
        if((d.type==revive && back_pet(target).life>0) || (d.type==heal_partner && back_pet(target).life<1)) { line+=", but it doesn't work!"; return 4; }
        if(target==s || d.type==self_heal || d.type==self_status || d.type==heal_partner || d.type==revive || d.type==weather_power) return 1;
        if(has(target,0x24)) {
            if(back_pet(target).life>0 && !has(target,0x14) && !has(target,0x21) && !has(target,0x39)) {
                line+=", but the victim `wESCAPED`` in a cloud of smoke!";
                remove_type(target,0x24);
                return 5;
            }
            line+=", and a `wTrick Escape`` failed!";
            remove_type(target,0x24);
        }
        if(!(d.flags&no_dodge)) {
            const int chance=value(target,0x26);
            if(has(target,2) || has(target,0x23) || has(target,0xc) || (chance && random(100)<chance)) { line+=", but it was `wDODGED!``"; return 2; }
        }
        if(!(d.flags&no_block) && (has(target,0xe) || has(target,0xf))) { line+=", but it was `wBLOCKED!``"; return 3; }
        return 1;
    }

    // Shared cooldown rules of UsePower @00899db0.
    void start_cooldowns(int s,int index,const Def& d) {
        auto& sd=side[size_t(s)];
        const int fast=fast_cooldown(s);
        const int global=std::max(1000,2000-fast);
        for(auto& c:sd.pet[0].cd) c=std::max(c,global);
        sd.swap_lock=std::max(sd.swap_lock,2000);
        sd.pet[0].cd[size_t(index)]=std::max(1000,(d.cooldown+value(s,0x18))*1000-fast);
    }
    void retaliate(int s,int target) {
        if(const int i=slot(target,4);i>=0) {
            const auto st=side[size_t(target)].st[size_t(i)];
            damage(s,adjust(st.value,st.element,target,s,false,-1),"Retaliation",false,false,1.f);
        } else if(const int j=slot(target,0x15);j>=0) {
            const auto st=side[size_t(target)].st[size_t(j)];
            damage(s,adjust(st.value,st.element,target,s,false,-1),"Retaliation",false,false,4.f);
            end_status(target,j);
        }
    }
    void send(int s,const Def& d,const std::string& line) {
        if(!(d.flags&secret)) text(line);
        else if(side[size_t(s)].client) secret_lines.emplace_back(s,"`bSecret:`` "+line);
    }

    // PetBattle::UsePower @00899db0 (from_back: UsePowerBack @0089e460, the
    // automatic power of the inactive pet, which then acts as the attacker's
    // back pet; its text and targeting follow UsePower; inferred).
    void use_power(int s,int index,bool from_back=false) {
        auto& sd=side[size_t(s)];
        auto& user=sd.pet[from_back?1:0];
        if(user.cd[size_t(index)]>0) return;
        const auto* dp=find(user.power[size_t(index)]);
        if(!dp) return;
        const Def& d=*dp;
        if(from_back) user.cd[size_t(index)]=std::max(1000,d.cooldown*1000-fast_cooldown(s));
        else start_cooldowns(s,index,d);
        const std::string me=sd.name+"'s "+user.name;
        int target=1-s;
        if(has(s,8)) { remove_type(s,8); target=s; }               // Possessed
        if(d.type==heal_partner || d.type==revive || d.type==self_heal || d.type==self_status) target=1-target;
        int grow=0;
        if(const int g=slot(s,0x10);g>=0) grow=sd.st[size_t(g)].stacks;
        const int stage=grow%3;                                     // Punch, Build, Grow (1400)
        if(d.item==1400 && stage!=0) target=s;
        int element=d.element;
        if(d.item==4476) element=range(0,4);                        // Taste The Rainbow
        std::string line;
        if(d.type==weather_power || (d.type==self_status && d.status==0)) line=me+" used "+element_color(element)+d.power+"``";
        else {
            std::string power=d.power;
            if(d.item==1400) power=stage==0?"Punch":stage==1?"Build":"Grow";
            line=me+" used "+element_color(element)+power+"`` on "+(target==s?std::string("itself"):label(target));
        }
        if(d.type==weather_power) resisted=false;
        const int hit=calculate_hit(s,target,d,line);
        if(d.type==attack_self_status) send(s,d,line+".");
        else if(hit!=1 && !(d.flags&after_hit)) send(s,d,line+".");
        else if(d.item==1400) {
            std::string desc;
            if(stage==1) { desc=describe_status(s,0xf,0,grow/3+1,0); apply_status(s,0xf,element,0,grow/3+1,1); }
            else if(stage==2) desc=", growing `2Punch`` to "+std::to_string((grow/3+1)*4+8)+" damage and `2Build`` to "+std::to_string(grow/3+2)+" seconds, for 20s.";
            apply_status(s,0x10,element,0,20,1);
            send(s,d,line+(desc.empty()?".":desc));
        } else if(d.type!=special) {
            std::string desc=describe_status(target,d.status,d.status_value,d.status_seconds,d.amount);
            if(desc.empty()) desc=".";
            if(d.status && d.type!=attack_self_status && d.type!=weather_power) {
                if(d.status_seconds) apply_status(target,d.status,element,d.status_value,d.status_seconds,1);
                if(resisted && !status_positive(d.status)) desc+=" But it was resisted!";
            }
            send(s,d,line+desc);
        } else send(s,d,line+".");

        // Punch, Build, Grow adds 100 or 200 to the hit code for its later stages.
        const int phase=d.item==1400 && d.type!=attack_self_status && (hit==1 || (d.flags&after_hit))?stage*100:0;
        emit(from_back?ev_power_back:ev_power,s,target,d.item,hit+phase,float(user.cd[size_t(index)]));

        // Damage for attacks (types 0 and 5).
        int amount=d.amount;
        if(d.item==1400) amount=stage==0?(grow/3)*4+8:0;
        if(d.item==3238) amount=back_pet(s).life/2;
        if(d.item==3430) amount=range(1,0x29);
        if(d.item==4294) { const int i=slot(s,0x32); amount=i<0?0:sd.st[size_t(i)].stacks*5; remove_type(s,0x32); }
        if(d.item==4110) {
            amount=15;
            for(int i=0;i<10;++i) {
                const int t=sd.st[size_t(i)].type;
                if(t && status_positive(t) && !status_passive(t) && sd.st[size_t(i)].remaining>=0) { end_status(s,i); amount+=15; }
            }
        }
        if(d.item==3636) {
            amount=0;
            if(hit!=4) for(int i=0;i<10;++i) {
                const int t=sd.st[size_t(i)].type;
                if(t && !status_positive(t) && !status_passive(t)) { end_status(s,i); amount+=10; }
            }
        }
        if((d.type==attack || d.type==attack_self_status || d.item==1400 || d.item==3238) && amount>0 && hit==1) {
            const int dealt=adjust(amount,element,s,target,false,d.item);
            const bool knocked=damage(target,dealt,"");
            if(d.item==1998) heal(s,dealt,"Deathfire");
            if(target!=s) retaliate(s,target);
            if((d.flags&both_enemies) || (d.item==3632 && knocked))
                damage(target,adjust(amount,element,s,target,true,d.item),"",false,true);
        }
        if(d.item==4508 && hit==1) {
            const int i=oldest_negative(target);
            if(i>=0) {
                const auto st=side[size_t(target)].st[size_t(i)];
                damage(target,adjust(d.status_value,element,s,target,false,4508),"the expulsion of \""+status_name(st.type)+"\" effect");
                end_status(target,i);
            }
        }
        if(d.item==3640) damage(s,4,"Backlash");
        switch(d.type) {
            case self_heal: if(d.amount>0 && hit==1) heal(target,d.amount,""); break;
            case special:
                if(d.item==3238 && hit!=4 && back_pet(s).life>0) damage(s,back_pet(s).life,"An Evil Snowman",false,true);
                if(d.item==3678 && hit==1 && target!=s) mind_swap(s,target);
                break;
            case attack_self_status:
                if(hit==1 || (d.flags&after_hit)) {
                    std::string desc=describe_status(s,d.status,d.status_value,d.status_seconds,d.amount);
                    if(d.status && d.status_seconds) apply_status(s,d.status,element,d.status_value,d.status_seconds,1);
                    if(!desc.empty()) send(s,d,me+desc);
                }
                break;
            case weather_power:
                weather=d.status; weather_value=d.status_value; weather_tick=0; weather_left=d.status_seconds*1000;
                weather_element=element;
                emit(ev_weather,0,0,weather,weather_left);
                if(weather==0x2d) for(auto& p:side) {                // Counting Sheep
                    p.swap_lock=std::max(p.swap_lock,weather_left);
                    for(auto& pet:p.pet) for(auto& c:pet.cd) c=std::max(c,weather_left);
                }
                break;
            case heal_partner: if(d.amount>0 && hit==1 && back_pet(target).life>0) heal(target,d.amount,"",true); break;
            case revive: if(d.amount>0 && hit==1 && back_pet(target).life<1) heal(target,d.amount*back_pet(target).max/100,"",true); break;
            default: break;
        }
        if(d.status!=5) remove_type(s,5);                           // Supercharged is spent
        if(resisted && d.status && !status_positive(d.status)) {
            auto& tp=active_pet(target);
            for(size_t i=0;i<3;++i) if(tp.power[i]==4608 && tp.cd[i]<=2000) tp.cd[i]=find(4608)->cooldown*1000;
        }
        resisted=false;
        if(hit==5) { swap(target,1000,false); apply_status(target,0x23,3,0,4,1); }
    }
    // Mind Swap (3678) in UsePower: take the target's positive effects and
    // hand over the user's negative ones.
    void mind_swap(int s,int target) {
        int stole=0, gave=0;
        for(int i=0;i<10;++i) {
            const auto theirs=side[size_t(target)].st[size_t(i)];
            if(theirs.type && !status_passive(theirs.type) && status_positive(theirs.type)) {
                if(theirs.remaining/1000) apply_status(s,theirs.type,theirs.element,theirs.value,theirs.remaining/1000,theirs.stacks);
                end_status(target,i); ++stole;
            }
            const auto mine=side[size_t(s)].st[size_t(i)];
            if(mine.type && !status_passive(mine.type) && !status_positive(mine.type)) {
                if(mine.remaining/1000) apply_status(target,mine.type,mine.element,mine.value,mine.remaining/1000,mine.stacks);
                end_status(s,i); ++gave;
            }
        }
        text(label(s)+" stole "+std::to_string(stole)+" positive effect"+(stole!=1?"s":"")+", and gave "+std::to_string(gave)+" negative effect"+(gave!=1?"s":"")+".");
    }

    // PetBattle::IsRemotelyWiseToUseThisNow @0088c660 (trainer AI).
    bool wise(int s,int index) {
        const auto* d=find(active_pet(s).power[size_t(index)]);
        if(!d) return false;
        const auto& p=active_pet(s);
        if(d->type==revive && back_pet(s).life>0) return false;
        if(d->item==3238 && back_pet(s).life<1) return false;
        if(d->type==self_heal && p.life>=p.max) return false;
        if(d->type==heal_partner && back_pet(s).life>=back_pet(s).max) return false;
        if(d->type==passive) return false;
        if(d->item==4294) { const int i=slot(s,0x32); if(i<0 || side[size_t(s)].st[size_t(i)].stacks<=2) return false; }
        if(d->item==4510) {
            bool any=false;
            for(const auto& st:side[size_t(s)].st) any=any || (st.type && status_positive(st.type) && !status_passive(st.type));
            if(!any) return false;
        }
        return true;
    }
    bool can_swap(int s) const { return !side[size_t(s)].swap_lock && !has(s,0x14) && !has(s,0x21) && !has(s,0x39); }

    // PetBattle::StatusExpired @00898c50.
    void status_expired(int s,int i) {
        const auto st=side[size_t(s)].st[size_t(i)];
        if(st.type==0x13) damage(s,999,"`6DEATH``");
        if(st.type==0x22) secret_lines.emplace_back(s,"`bSecret:`` Your surprise expired.");
        if(st.type==0x24) secret_lines.emplace_back(s,"`bSecret:`` Trick Escape expired.");
        if(st.type==0x35) { damage(s,adjust(st.value,st.element,1-s,s,false,-1),"Bursting Spores"); emit(ev_fx,0,s,1,0); }
    }
    // PetBattle::PlayerUpdate @0089d270 (status ticks, Heal In Back, input and AI).
    void player_update(int s,int dt,bool background_tick) {
        auto& sd=side[size_t(s)];
        for(int i=0;i<10;++i) {
            auto& st=sd.st[size_t(i)];
            if(!st.type || st.remaining<0) continue;
            st.tick+=dt;
            while(st.tick>=1000 && st.type) {
                st.tick-=1000;
                const int dmg=adjust(st.value*st.stacks,st.element,1-s,s,false,-1);
                switch(st.type) {
                    case 3: damage(s,dmg,"Burning",true); break;
                    case 0xb: damage(s,dmg,"Infection",true); break;
                    case 0xc: damage(s,dmg,"Disco Fever",true); break;
                    case 0x39: damage(s,dmg,"Webs",true); break;
                    case 0x1a: heal(s,st.value,"Regrowth"); break;
                    case 0x20:
                        if(++st.counter>=3) {
                            st.counter=0;
                            const int e=1-s;
                            std::string line=sd.name+"'s `4Toasties`` attack "+label(e);
                            const Def toasty{3680,0,"","","","","",st.element,0,0,attack,0,0,0,0,0,{0,0,0,0},"","",true};
                            const int hit=calculate_hit(s,e,toasty,line);
                            text(hit==1?line+"!":line+".");
                            if(hit==1) { damage(e,adjust(st.value*st.stacks,st.element,s,e,false,-1),"`4Toasties``"); retaliate(s,e); }
                        }
                        break;
                    default: break;
                }
            }
            if(!st.type) continue;
            st.remaining-=dt;
            if(st.remaining<=0) { status_expired(s,i); end_status(s,i); }
        }
        // ProcessBackgroundSkills @0088ed80: Heal In Back (0x31) of the back pet every 5 s.
        if(background_tick && back_pet(s).life>0)
            for(int id:back_pet(s).power) if(const auto* d=find(id);d && d->type==passive && d->status==0x31) heal(s,d->status_value,"",true);
        if(sd.client) {
            if(const int f=slot(s,1);f>=0) { if(back_pet(s).life>0) sd.action=4; end_status(s,f); }
            if(has(s,8)) { const int i=random(3); if(!active_pet(s).cd[size_t(i)]) sd.action=i+1; }
        } else {
            sd.action=0;
            if(sd.ai_timer>0) return;
            for(int i=0;i<3;++i)
                if(!active_pet(s).cd[size_t(i)] && wise(s,i) && (!sd.action || random(2))) sd.action=i+1;
            if(!sd.swap_lock) {
                if(!sd.action && !random(6)) sd.action=4;
                const int diff=back_pet(s).life-active_pet(s).life;
                if(diff>2 && random(100)<diff) sd.action=4;
            }
            if(!sd.action) { sd.ai_timer=range(100,500); return; }
        }
        if(sd.action==4) {
            if(can_swap(s) && back_pet(s).life>0) { swap(s,1000,false); sd.ai_timer=range(500,1500); }
            sd.action=0;
        } else if(sd.action>=1 && sd.action<=3) {
            if(!active_pet(s).cd[size_t(sd.action-1)]) { use_power(s,sd.action-1); sd.ai_timer=range(500,1500); }
            sd.action=0;
        }
    }
    // PetBattle::UpdateWeather @00899860.
    void update_weather(int dt) {
        weather_left-=dt; weather_tick+=dt;
        if(weather_left<1) { weather=0; weather_left=0; emit(ev_weather,0,0,0,0); return; }
        const int period=weather==0x2a?2000:5000;
        if(weather!=0x2a && weather!=0x2b && weather!=0x2c) return;
        while(weather_tick>period) {
            weather_tick-=period;
            for(int s=0;s<2;++s) {
                if(weather==0x2c) {
                    if(active_pet(s).life>0) heal(s,weather_value,"Soothing Mist");
                    if(back_pet(s).life>0) heal(s,weather_value,"Soothing Mist",true);
                    continue;
                }
                const std::string name=weather==0x2a?"Firestorm":"Toxic Gas";
                if(const int dmg=adjust(weather_value,weather_element,-1,s,false,-1);dmg>0) damage(s,dmg,name);
                if(back_pet(s).life>0) if(const int dmg=adjust(weather_value,weather_element,-1,s,true,-1);dmg>0) damage(s,dmg,name,false,true);
            }
        }
    }

    // PetBattle::Serialize @0088bba0, sent as event 1. A trainer has net id -1
    // and its tile; a player has tile bytes 0xff.
    wire::Bytes serialize() const {
        wire::Writer w;
        w.u32(uint32_t(weather));
        for(const auto& sd:side) {
            w.str16(sd.name);
            w.u32(sd.client?sd.client:UINT32_MAX);
            w.u8(sd.client?0xff:uint8_t(sd.trainer_tile%100)); w.u8(sd.client?0xff:uint8_t(sd.trainer_tile/100));
            w.u32(uint32_t(sd.swap_lock));
            for(const auto& p:sd.pet) {
                w.str16(p.name); w.u32(uint32_t(p.life)); w.u32(uint32_t(p.max));
                for(size_t i=0;i<3;++i) { w.u32(uint32_t(p.power[i])); w.u32(uint32_t(p.cd[i])); }
            }
            for(const auto& st:sd.st) { w.u32(uint32_t(st.type)); w.u8(uint8_t(st.stacks)); w.u32(uint32_t(st.remaining)); }
        }
        return w.data;
    }
    // PetBattle::SendBattleState @0088bdb0.
    wire::Bytes state_packet() const {
        auto b=wire::update(0x21,serialize(),0,0);
        b[7]=ev_state; wire::put32(b,48,id);
        return b;
    }

    // PetBattle::Init @00895c90 (after the distance and pet checks in the glue).
    // ids: per side the six strand ids (pet A = ids[0..2], pet B = ids[3..5]).
    void init(const std::array<std::array<int,6>,2>& ids,uint64_t now) {
        active=true; last=now; weather=0; weather_left=0; total=0; background=0;
        for(int s=0;s<2;++s) {
            auto& sd=side[size_t(s)];
            sd.ai_timer=range(500,2000); sd.swap_lock=0; sd.action=0;
            for(auto& st:sd.st) st=Status{};
            for(int p=0;p<2;++p) {
                auto& pet=sd.pet[size_t(p)];
                const int* id=&ids[size_t(s)][size_t(p*3)];
                pet.name=full_name(id[0],id[1],id[2]);
                pet.life=pet.max=150;
                for(int i=0;i<3;++i) pet.power[size_t(i)]=id[i];
            }
            int fast=0;
            for(auto& pet:sd.pet) for(int id:pet.power) if(const auto* d=find(id);d && d->type==passive && d->status==0x28) fast+=d->status_value*1000;
            for(auto& pet:sd.pet) {
                for(size_t i=0;i<3;++i) {
                    const auto* d=find(pet.power[i]);
                    if(d && d->type==passive) {
                        if(d->status==0x25) pet.max=(d->status_value+100)*150/100;
                        pet.cd[i]=2000;
                    } else pet.cd[i]=std::max(1000,std::clamp((d?d->cooldown:0)*500,2000,12000)-fast);
                }
                pet.life=pet.max;
            }
        }
        apply_passives(0,false); apply_passives(1,false);
    }
    // Cooldown countdown of PetBattle::Update for one pet. Passive powers stay
    // locked at 2 s; Duck's Back counts down to 2 s; a used Dawn of the Dead
    // (>= 900 s) keeps its value.
    void count_down(int s,bool back,int dt) {
        auto& p=side[size_t(s)].pet[back?1:0];
        for(size_t i=0;i<3;++i) {
            const auto* d=find(p.power[i]);
            if(d && d->type==passive) {
                if(d->item==4608) p.cd[i]=std::max(2000,p.cd[i]-dt);
                else if(d->item!=4332 || p.cd[i]<900000) p.cd[i]=2000;
                continue;
            }
            if(p.cd[i]<=0) continue;
            p.cd[i]=std::max(0,p.cd[i]-dt);
            if(back && !p.cd[i] && p.life>0 && d && (d->flags&auto_inactive) && active_pet(s).life>0) use_power(s,int(i),true);
        }
    }
    // PetBattle::Update @0089f910. Returns the end of the battle, if any.
    Outcome update(uint64_t now) {
        Outcome out;
        if(!active) return out;
        int dt=int(std::min<uint64_t>(now-last,2000));
        if(now<last+100) return out;
        last=now; total+=dt;
        if(weather_left>0) update_weather(dt);
        background+=dt;
        const bool bg=background>=5000;
        for(int s=0;s<2;++s) {
            auto& sd=side[size_t(s)];
            if(!sd.client && !sd.trainer_present) { out={true,1-s,true}; active=false; return out; }
            int speed=dt;
            if(has(s,0x16)) speed*=2;
            if(has(s,0x17)) speed/=2;
            sd.ai_timer-=dt;
            sd.swap_lock=std::max(0,sd.swap_lock-speed);
            count_down(s,false,speed);
            count_down(s,true,speed);
            player_update(s,dt,bg);
            if(active_pet(s).life<1 && back_pet(s).life>0) swap(s,2000,false);
        }
        // Boredom: after 120 s both active pets take (total-120000)/1000 every 5 s.
        if(bg) {
            if(total>=120000) {
                const int dmg=(total-120000)/1000;
                for(int s=0;s<2;++s) { modifier=0; damage(s,dmg,"boredom"); }
            }
            background%=5000;
        }
        lines.insert(lines.end(),queued.begin(),queued.end());
        queued.clear();
        const bool dead0=active_pet(0).life<1 && back_pet(0).life<1, dead1=active_pet(1).life<1 && back_pet(1).life<1;
        if(dead0 || dead1) { out={true,dead0 && dead1?-1:(dead0?1:0),false}; active=false; }
        return out;
    }
};
} // namespace pet_battles
