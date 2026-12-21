// SPDX-License-Identifier: MIT
#pragma once
// Superpower Card battles against villains, without any network code:
// ClientSuperhero @007a4800-007c2be0 of the historical server. The card and
// villain tables are InitSuperHeroGame @007b2770. [I] marks inferences where
// the decompiler lost an argument.
#include "side_packets.hpp"

namespace superhero {
enum Element { muscle, fire, lightning, ice, cosmic };
enum Buff { retaliation=1, unblockable, frozen, barrier, speed, enraged, storm, overcharged, revive, puddle, zombie_guard,
    taped, warned, regenerating, egg_shield, exhausted, alien_egg };
enum Effect { plain, counter_bonus, debuff_now, debuff_next, buff_now, buff_next, melt, counter_only, reflect, long_rest, lucky,
    backbreaker, spear, cosmic_first };
struct Card { uint16_t item; const char* name; int element, damage, effect, a, b, c; };
inline const Card cards[]={
    {0,"Not A Card",1,0,0,0,0,0},{2292,"Heat Vision",1,1,0,0,0,0},{2294,"Incinerate",1,1,1,1,0,0},{2296,"Flame On!",1,0,4,1,1,4},
    {2298,"Liquify",1,1,6,0,0,0},{2300,"Overheat",1,0,5,2,1,1},{2308,"Ice Shards",3,1,0,0,0,0},{2310,"Frost Breath",3,0,3,3,0,1},
    {2312,"Ice Barrier",3,0,4,4,2,99},{2314,"Puddle",3,0,3,10,2,3},{2316,"Frozen Mirror",3,1,8,1,0,0},{2320,"Super Strength",0,1,0,0,0,0},
    {2322,"Super Speed",0,1,5,5,0,1},{2324,"Enrage",0,0,5,6,1,99},{2326,"Crush",0,3,7,0,0,0},{2328,"Regeneration",0,0,4,14,1,2},
    {2332,"Shocking Fist",2,1,0,0,0,0},{2334,"Thunderstorm",2,0,3,7,1,2},{2336,"Overcharge",2,0,5,8,2,99},{2338,"Megawatt Pulse",2,2,9,2,0,0},
    {2340,"Resuscitate",2,0,4,9,1,4},{2304,"Death Ray",1,3,0,0,0,0},{2330,"g-Virus",0,0,5,11,1,99},{2342,"Duct Tape",2,0,3,12,0,3},
    {2318,"Ban Hammer",3,0,3,13,1,99},{2446,"Lucky Shot",0,3,10,0,3,0},{2518,"Egg Shield",3,0,4,15,1,4},{2628,"Atomic Backbreaker",1,1,11,0,0,0},
    {2726,"Pineapple Spear",2,3,12,0,0,0},{3148,"Comet Strike",4,0,13,0,0,0},{3150,"Star Burst",4,0,14,0,0,0},{3152,"Lunar Barrier",4,0,15,0,0,0},
    {3154,"Nebula Gas",4,0,16,0,0,0},{3842,"Life Harvest",4,0,17,0,0,0},{4696,"Alien Egg",3,0,3,17,5,4}};
constexpr int card_count=int(sizeof(cards)/sizeof(cards[0]));
struct Villain { const char* name; uint16_t item; int element, life; std::array<int,5> hand; int holiday; const char *intro,*win,*lose; };
inline const Villain villains[]={
    {"The Firebug",2344,1,8,{1,2,3,4,5},0,"You're gonna feel the burn!","You went down in flames!","But... I just wanted... to burn down... everything..."},
    {"Jimmy Snow",2346,3,8,{6,7,8,9,10},0,"You know, I'm not actually your nemesis.","Hey, maybe I should be your nemesis! I'm good at this!","That hardly seemed fair."},
    {"Shockinator",2350,2,8,{16,17,18,19,20},0,"BZZZTTT.","BZZ TZTZT BZZ ZZZ!!","BZZZzzz...."},
    {"Big Bertha",2348,0,8,{11,12,13,14,15},0,"Stupid bug, you go squish now!","Puny worm. Bertha not even break sweat.","No, Bertha strong! How?"},
    {"Generic Thug #17",2352,0,10,{11,13,10,11,9},0,"If da boss says I gotta take youse out, I'mma take youse out.","Hey boss? I whacked 'em.","Well, I can't say dis was unexpected."},
    {"Kat 5",2354,3,10,{17,6,19,7,8},0,"Winter is coming...","Cool cool cool.","This was an unfortunate turn of events."},
    {"Professor Pummel",2356,1,10,{4,2,13,15,12},0,"Force equals mass times acceleration. Let me give you a practical example...","You're just another data point.","That result didn't fit my hypothesis at all!"},
    {"Dragon Hand",2358,2,10,{18,19,19,2,2},0,"Dragon, I choose you!","My hand is the best hand! And it's not a lobster claw!","Way to go, Dragon. That was all you."},
    {"Ms. Terry",2362,4,14,{0,0,0,0,0},0,"You'll never know what hit you.","You didn't know what hit you.","I wish more things had hit you!"},
    {"Dr. Destructo",2360,4,16,{21,10,13,19,5},0,"Where's your precious `w@HeroMan`` now? BAHAHAH!","ALL TOO EASY.","I'll be back! And next time, we won't just play cards..."},
    {"Z. Everett Koop",2364,4,12,{22,22,16,8,6},0,"Good news, everyone! I'm going to test the latest strain of the g-Virus! On you!","Good news, everyone! The g-Virus works!","Bad news, everyone! I lost."},
    {"Almighty Seth",2366,4,18,{23,2,3,17,7},0,"Really, you're gonna take on the creator of the game?","Well that was fun. Now I'm gonna go delete your account...","What? How? It's un-possible!"},
    {"Devil Ham",2368,4,18,{24,10,14,2,20},0,"Witness the destruction of all that you know and love...","All of the universe bows before the infinite majesty of Devil Ham.","Only in this universe is this the outcome. Devil Ham is eternal!"},
    {"Paddy O'Malice",2448,0,15,{25,7,17,13,4},2,"Yer after me lucky charms!","Ah, me lucky charms got soggy while we was fightin'!","Do what ye will, ye'll never find me pot o' gold!"},
    {"Bunny Barko",2520,3,15,{26,7,12,14,10},3,"Why are you wearing that stupid human suit?","And what if you could go back in time and take all those hours of pain and darkness and replace them with something better?","Some people are just born with tragedy in their blood."},
    {"El Peligro",2626,0,15,{27,11,12,10,16},5,"Amigo, you stepped into the wrong ring...","This is why I am the champion!","It seems that it was I who was in peligro today!"},
    {"Pine-Fresh",2728,2,15,{28,18,12,7,3},12,"So sweeetttt.... so juicy.....","You just got FRESHED.","Please... stop eating... pinea...pp...les..."},
    {"The Harvester",3840,0,15,{33,14,2,19,10},7,"You'll reap what you sow!","Your parts should fetch a pretty penny.","I would've gotten away with it if it weren't for your meddling!"},
    {"H.R. Geiger",4694,3,15,{34,4,15,17,30},999,"You will make an excellent nest for my eggs!","Sssssssssssllurp!","Aiiiyyeeee... I'm meeellltttiinngg... the floor with my blood...."}};
constexpr int villain_count=int(sizeof(villains)/sizeof(villains[0]));

inline std::string colour(int element) { static const char* c[]={"`2","`4","`9","`1"}; return element>=0 && element<4?c[element]:"`w"; } // @007a54e0
inline std::string element_name(int e) { static const char* n[]={"Muscle","Fire","Lightning","Ice"}; return e>=0 && e<4?colour(e)+n[e]+"``":"`wNone``"; }
inline std::string villain_name(int v) { return colour(villains[v].element)+villains[v].name+"``"; } // GetColoredName @007a4ff0
inline std::string rank(int v) { return v<4?"`2Villain``":v<8?"`9Mastermind``":"`4Supervillain``"; }
inline int compare(int mine,int other) {                             // ElementCompare @007a6140
    static const int wins[]={lightning,muscle,ice,fire}, loses[]={fire,ice,muscle,lightning};
    return mine<0 || mine>3?0:int(other==wins[mine])-int(other==loses[mine]);
}

struct Status { int type=0, amount=0, turns=0; };
struct Held : Card { int rest=0; bool melted=false; };
struct Fighter {
    std::string name; int life=8, most=8, element=0;
    std::vector<Status> statuses; std::array<Held,5> hand{};
    bool struck=false; int bites=0; std::array<bool,4> used{};
    Status* find(int type) { for(auto& s:statuses) if(s.type==type && s.turns>0) return &s; return nullptr; }
    void remove(int type) { statuses.erase(std::remove_if(statuses.begin(),statuses.end(),[=](const Status& s) { return s.type==type; }),statuses.end()); }
    bool holds(int item) const { return std::any_of(hand.begin(),hand.end(),[=](const Held& c) { return c.item==item; }); }
};
enum class Stage { choosing, fighting, won, lost };
inline std::string n(int v) { return std::to_string(v); }
inline std::string line(const std::string& text) { return "add_smalltext|"+text+"|left|\n"; }

struct Battle {
    Fighter me, foe;                                                 // SuperPlayer +0x38 and +0x90
    int villain=0, planned=-1, turns=0, combo=0;                     // +4, +0xd8, +0, +0xe8
    Stage phase=Stage::choosing;
    std::string results;

    static std::string card_name(const Card& c) { return colour(c.element)+c.name+"``"; }
    Fighter& other(Fighter& f) { return &f==&me?foe:me; }
    static Held held(int index) { Held h; static_cast<Card&>(h)=cards[index]; return h; }
    static int random_card(bool no_cosmic) {                         // PickRandomCard @007a6080
        for(;;) {
            const int i=side::random(card_count-1)+1, item=cards[i].item;
            if(item==2446 || item==2518 || item==2628 || item==2726 || item==4696 || item==3842) continue;
            if(no_cosmic && item>=3148 && item<=3154) continue;
            return i;
        }
    }
    void begin(int which,const std::string& player,const std::array<int,5>& picks,int life) { // InitBattle @007b1f80
        me=Fighter{}; foe=Fighter{}; villain=which; planned=-1; turns=0; results.clear();
        me.name=player; me.life=me.most=life;
        for(size_t i=0;i<5;++i) me.hand[i]=held(picks[i]);
        const auto& v=villains[which];
        foe.name=villain_name(which); foe.element=v.element; foe.life=foe.most=v.life;
        bool has_cosmic=false;
        for(size_t i=0;i<5;++i) {
            const int index=v.hand[i]?v.hand[i]:random_card(has_cosmic);
            has_cosmic|=cards[index].element==cosmic;
            foe.hand[i]=held(index);
        }
        phase=Stage::fighting;
    }
    bool usable(Fighter& f,int i,bool careful=false) {               // CardUsable @007a4800
        const auto& c=f.hand[size_t(i)];
        if(c.melted || c.rest || c.effect>=cosmic_first) return false;
        if(f.find(frozen) && c.element!=fire) return false;
        if(f.find(exhausted) && c.element!=lightning) return false;
        if(c.item==4696 && other(f).find(alien_egg)) return false;
        if(auto* t=f.find(taped);t && t->amount==c.element) return false;
        if(careful && f.find(alien_egg)) return f.life>5 || c.item==2340 || c.element>3 || !f.used[size_t(c.element)];
        return true;
    }
    // ------------------------------------------------------------ villain
    int choose(int known) {                                          // ChooseCardToPlay @007a61f0, a hand index or -1
        std::vector<int> open;
        for(int i=0;i<5;++i) if(usable(foe,i,true)) open.push_back(i);
        if(open.empty()) return -1;
        const int seen=known<0?-1:me.hand[size_t(known)].element;
        if(foe.life<4 && seen!=muscle)
            for(int i:open) if(foe.hand[size_t(i)].item==2340 && foe.life<side::random(5)) return i;
        int target=seen;
        std::array<int,4> have{};
        if(known<0) {
            if(!side::random(3)) {
                std::vector<int> pool;
                for(int i:open) if(foe.life<=3 || foe.hand[size_t(i)].item!=2340) pool.push_back(i);
                if(pool.empty()) pool=open;
                return pool[size_t(side::random(int(pool.size())))];
            }
            for(int i=0;i<5;++i) if(usable(me,i,true) && me.hand[size_t(i)].element<4) ++have[size_t(me.hand[size_t(i)].element)];
            for(int e=0;e<4;++e) if(have[size_t(e)] && (target<0 || have[size_t(e)]>have[size_t(target)]
                || (have[size_t(e)]==have[size_t(target)] && side::random(2)))) target=e;
            if(target>=0 && !side::random(2)) do target=side::random(4); while(!have[size_t(target)]);
        }
        if(target<0 || target>3) {                                   // the strongest card
            int best=-1;
            for(int i:open) {
                const int d=best<0?1:foe.hand[size_t(i)].damage-foe.hand[size_t(best)].damage;
                if(d>0 || (!d && !side::random(2))) best=i;
            }
            return best;
        }
        const bool by_damage=side::random(3)==0;
        int best=-1, score=-2;
        for(int i:open) {
            const auto& c=foe.hand[size_t(i)];
            const int s=compare(c.element,target);
            if(best>=0 && s<score) continue;
            if(best>=0 && s==score) {
                const int d=c.damage-foe.hand[size_t(best)].damage;
                if(by_damage && d<0) continue;
                if(!(by_damage && d>0) && !side::random(2)) continue;
            }
            best=i; score=s;
        }
        return best;
    }
    int choose_carefully(int known) {                                // ChooseCardCarefully @007a6b10: one second thought
        const int pick=choose(known);
        if(pick<0) return pick;
        const auto& c=foe.hand[size_t(pick)];
        bool doubt=known>=0 && compare(c.element,me.hand[size_t(known)].element)!=1;
        if(c.item==2340) doubt|=foe.most/2<foe.life || foe.find(revive);
        if(c.item==2328) doubt|=foe.life==foe.most || foe.find(regenerating);
        if(c.item==2336) doubt|=foe.find(overcharged)!=nullptr;
        if(auto* b=foe.find(barrier)) doubt|=compare(c.element,b->amount)==-1;
        if(auto* u=foe.find(unblockable)) doubt|=c.element!=u->amount;
        if(foe.find(storm)) doubt|=c.element!=muscle;
        if(c.item==2518) doubt|=foe.find(egg_shield)!=nullptr;
        else if(!foe.find(egg_shield)) for(int i=0;i<5;++i) doubt|=foe.hand[size_t(i)].item==2518 && usable(foe,i,true);
        // The player's own troubles limit their next element.
        if(me.find(storm)) doubt|=c.element!=fire;
        if(me.find(frozen)) doubt|=c.element!=ice;
        if(me.find(exhausted)) doubt|=c.element!=muscle;
        if(auto* b=me.find(barrier)) doubt|=c.element!=b->amount;
        if(auto* o=me.find(overcharged)) doubt|=compare(c.element,o->amount)!=1;
        if(foe.find(alien_egg) && c.element<4) doubt|=foe.used[size_t(c.element)];
        return doubt?choose(known):pick;
    }
    // ------------------------------------------------------------ effects
    std::string apply(Fighter& f,int element,int type,int amount,int turns_) { // ApplyBuff @007bc720
        auto it=std::find_if(f.statuses.begin(),f.statuses.end(),[=](const Status& s) { return s.type==type; });
        if(it!=f.statuses.end()) {
            if(type==alien_egg) return "There's only room for one alien egg in "+f.name+".";
            if(type==warned || type==zombie_guard) amount+=it->amount;
            it->amount=amount; it->turns=turns_;
        } else f.statuses.push_back({type,amount,turns_});
        const std::string span=turns_==1?" for 1 turn":turns_<99 && turns_>1?" for "+n(turns_)+" turns":"";
        const auto c=colour(element); const auto& w=f.name;
        switch(type) {
            case retaliation: return w+" gains "+c+"Retaliation``"+span+".";
            case unblockable: return w+"'s "+element_name(amount)+" cards are "+c+"Unblockable``"+span+".";
            case frozen: return w+" is "+c+"Frozen``"+span+".";
            case barrier: return w+" will the block the next non-"+element_name(amount)+" hit"+span+".";
            case speed: return w+" is so fast, they will get to see their opponent's card before choosing theirs"+span+".";
            case enraged: return w+" enrages, increasing their next attack by "+n(amount)+" damage"+span+".";
            case storm: return "Black clouds swirl above "+w+"'s head. They'll be zapped for "+n(amount)+" damage"+span+".";
            case overcharged: return w+"'s "+element_name(amount)+" cards deal +1 damage"+span+". Ends if struck by a `2Muscle`` card.";
            case revive: return w+" will be revived with 1 Life if defeated"+span+".";
            case puddle: return "A puddle forms under "+w+"'s feet"+span+".";
            case zombie_guard: return amount==1?"A zombie shambles up at "+w+"'s command.":"Another zombie joins "+w+"'s army!";
            case taped: return w+" is Duct Taped, and can't use "+element_name(amount)+" cards"+span+".";
            case warned:
                if(amount==1) return w+" has received an official warning.";
                if(amount==2) return w+" has received their second official warning.";
                f.life=0;
                return w+" `4HAS BEEN PERMANENTLY BANNED FROM THIS GAME!``";
            case regenerating: return w+" is regenerating"+span+".";
            case egg_shield: return w+" hides inside an Egg Shield"+span+".";
            case exhausted: return w+" is exhausted"+span+".";
            case alien_egg: return "An alien egg nests inside "+w+". It will burst out if they repeat any elements during the next "+n(turns_)+" turns.";
        }
        return "HUH? Illegal buff.";
    }
    // PreApplyCard @007be510: `after` is the call at the end of the turn.
    std::string pre_apply(Fighter& f,const Card& c,const Card* theirs,bool after) {
        auto& o=other(f);
        if(c.effect==(after?debuff_next:debuff_now)) {
            if(c.a!=taped) return line(apply(o,c.element,c.a,c.b,c.c));
            // [I] The tape takes the element of the card just played.
            return line(theirs?apply(o,c.element,taped,theirs->element,c.c):o.name+" evaded Duct Tape!");
        }
        if(c.effect==(after?buff_next:buff_now)) return line(apply(f,c.element,c.a,c.b,c.c));
        if(after && c.effect==spear) return line(apply(f,c.element,exhausted,0,1));
        return "";
    }
    std::string hurt(Fighter& f,int amount,int element,const std::string& how) { // TakeDamage @007ac400
        if(!amount) return "";
        std::string out;
        if(auto* z=f.find(zombie_guard)) {
            const int dead=std::min(z->amount,amount);
            amount-=dead;
            if((z->amount-=dead)<1) f.remove(zombie_guard);
            out=dead==1?"1 `2Zombie`` was killed":n(dead)+" `2Zombies`` were killed";
            if(!amount) return f.name+" was "+how+" and "+out;
        }
        auto join=[&](const std::string& text) { return out.empty()?text:out+" and "+text; };
        const auto dealt=colour(element)+n(amount)+" damage``";
        bool broken=false;
        if(auto* e=f.find(egg_shield)) {
            if(e->amount>=amount) return join(f.name+"'s Egg Shield blocked "+dealt);
            f.remove(egg_shield); broken=true;
        }
        if(f.life<=f.most/4 && f.holds(3152) && side::random(100)<=24) return join(f.name+"'s Lunar Barrier blocked "+dealt);
        auto& o=other(f);
        bool harvest=amount>1 && o.holds(3842);
        if(harvest && ++o.life>o.most) { o.life=o.most; harvest=false; }
        f.life-=amount;
        auto text=f.name+" was "+how+" for "+dealt;
        if(broken) text+=", shattering their Egg Shield";
        if(harvest) text+=", and "+o.name+" `2healed`` 1 life with Life Harvest";
        return join(text);
    }
    std::string use(Fighter& f,Held& c,Held* theirs) {               // UseCard @007ad5c0
        auto& o=other(f);
        if(!c.damage && c.effect==lucky) return line(f.name+" wasn't so lucky with "+card_name(c)+", it did no damage!");
        const bool against=theirs && compare(c.element,theirs->element)==1;
        bool counters=against;
        if(against) if(auto* u=o.find(unblockable);u && u->amount==theirs->element) counters=false; // [I] their element, as in turn()
        if(c.effect==counter_only && !counters) return line(f.name+"'s "+card_name(c)+" completely misses!");
        std::string hit, extra;
        if(int damage=c.damage;damage>0) {
            if(theirs && theirs->item==2324 && !against) { hit=o.name+" blocked "+colour(theirs->element)+"1 damage``. "; --damage; }
            if(auto* u=f.find(unblockable);u && u->amount==c.element) { hit+="`4(Overheated)`` "; ++damage; }
            if(auto* e=f.find(enraged)) { hit+="`2(Enraged)`` "; damage+=e->amount; f.remove(enraged); }
            if(auto* v=f.find(overcharged);v && v->amount==c.element) { hit+="`9(Overcharged)`` "; ++damage; }
            damage=std::max(0,damage);
            if(auto* b=o.find(barrier)) {
                const int through=b->amount; o.remove(barrier);
                if(through==c.element) hit+=hurt(o,damage,c.element,"shocked through their Ice Barrier");
                else { hit+=o.name+" blocked "+colour(ice)+n(damage)+" damage``"; damage=0; }
            } else if(c.effect==counter_bonus && against) { damage+=c.a; hit+=hurt(o,damage,c.element,"counter-hit"); }
            else hit+=hurt(o,damage,c.element,"hit");
            if(auto* r=o.find(retaliation)) {
                f.life-=r->amount;
                hit+=" but "+f.name+" took "+colour(fire)+n(r->amount)+"`` damage from Retaliation";
                o.remove(retaliation);
            }
            if(damage>0) {
                o.struck=true;
                if(damage>1 && o.holds(3150)) { --f.life; hit+=" but "+f.name+" took 1 damage from Star Burst"; }
            }
        }
        if(c.effect==melt) {
            if(theirs) {
                extra=o.name+"'s "+card_name(*theirs)+" card `4melted``! It can't be used again for the rest of the battle.";
                for(auto& h:o.hand) if(h.melted) { h.melted=false; extra+=" But they regain their "+card_name(h)+" card."; }
                theirs->melted=true;
            } else extra=f.name+" tried to liquify "+o.name+"'s card, but there's no card to melt!";
        }
        if(c.item==2296) { extra+=f.name+" `2healed`` 1 Life."; ++f.life; }
        if(auto* p=f.find(puddle);p && p->amount==c.element) extra+=" "+hurt(f,1,lightning,"electrocuted")+".";
        if(counters && f.holds(3148) && side::random(100)<25) { --o.life; extra+=" Suddenly, a comet smashed "+o.name+" for 1 damage!"; }
        if(hit.empty() && extra.empty()) return "";
        return line(hit.empty()?extra:extra.empty()?hit+".":hit+" and "+extra); // [I] the joining word
    }
    // CleanUpCardEffects @007af630 for f after both cards; a follow-up strike
    // skips the effects that tick once per turn.
    void clean_up(Fighter& f,const Card* c,const Card* theirs,bool again) {
        auto& o=other(f);
        if(o.bites>0 || (theirs && theirs->damage>0 && theirs->element==muscle && f.struck && (!c || compare(muscle,c->element)!=0))) {
            if(o.find(storm)) { o.remove(storm); results+=line("The "+colour(lightning)+"Thunderstorm`` over "+o.name+" is canceled!"); }
            if(f.find(overcharged)) { f.remove(overcharged); results+=line(f.name+"'s "+colour(lightning)+"Overcharge`` ends!"); }
        }
        if(!again) {
            if(auto* s=f.find(storm)) {
                int amount=s->amount;
                if(auto* v=o.find(overcharged);v && v->amount==lightning) ++amount;
                results+=line(hurt(f,amount,lightning,"struck by lightning")+".");
            }
            if(auto* r=f.find(regenerating)) { f.life+=r->amount; results+=line(f.name+" `2healed`` "+n(r->amount)+" Life."); }
            if(o.bites>0) results+=line(hurt(f,o.bites,muscle,"chewed by zombies")+".");
        }
        if(f.life<1 && f.find(revive)) {
            f.remove(revive); f.life=1;
            results+=line(f.name+" falls down... but is jolted back to life for another chance!");
        }
    }
    std::string describe(Fighter& f,const Card& c,const Card& theirs,bool nebula) { // DescribeCounter @007a7590
        auto& o=other(f);
        const auto mine=f.name+"'s "+card_name(c);
        if(c.effect==reflect && theirs.element==c.a) return mine+" reflected "+o.name+"'s "+card_name(theirs)+"!";
        static const char* verbs[]={"pummels ","scorches ","shocks ","freezes "};
        const auto out=mine+" "+(c.element<4?verbs[c.element]:"")+o.name;
        if(nebula) return out+", but "+o.name+"'s Nebula Gas lets "+card_name(theirs)+" work anyway!";
        if(theirs.effect==spear) return out+", partially deflecting "+card_name(theirs)+".";
        return out+", stopping "+card_name(theirs)+" from working.";
    }
    static void rest(Held& c) { if(!c.rest) c.rest=c.effect==long_rest?c.a:c.item==2322?2:1; }
    void strike_again(Fighter& f) {                                  // Atomic Backbreaker
        auto& o=other(f);
        std::vector<int> open; for(int i=0;i<5;++i) if(usable(f,i)) open.push_back(i);
        if(open.empty()) { results+="add_textbox|"+f.name+" has no cards left to follow up the `4Atomic Backbreaker``!|left|\nadd_spacer|small|\n"; return; }
        auto& c=f.hand[size_t(open[size_t(side::random(int(open.size())))])];
        results+="add_textbox|While "+o.name+" is dazed, "+f.name+" strikes again with "+card_name(c)+"!|left|\nadd_spacer|small|\n";
        results+=pre_apply(f,c,nullptr,false);
        results+=use(f,c,nullptr);
        clean_up(o,nullptr,&c,true);
        results+=pre_apply(f,c,nullptr,true);
        rest(c);
    }
    static void roll(Held* c) { if(c && c->effect==lucky) { c->element=side::random(4); c->damage=side::random_range(0,c->b+1); } }
    static void unroll(Held* c) { if(c && c->effect==lucky) { c->element=c->a; c->damage=c->b; } }
    void combo_step(int item) {                                      // the secret at the top right corner
        static const int steps[]={0,2292,2308,2320,2332};
        if(combo>=1 && combo<=4 && item==steps[combo]) ++combo; else combo=0;
    }
    // ProcessNextTurn @007be900; pick is an index of the player's hand or -1.
    bool turn(int pick) {
        if(phase!=Stage::fighting || (pick>=0 && (pick>4 || !usable(me,pick)))) return false;
        for(auto* f:{&me,&foe}) { f->struck=false; const auto* z=f->find(zombie_guard); f->bites=z?z->amount:0; }
        if(planned<0) planned=choose_carefully(foe.find(speed)?pick:-1);
        Held* a=pick>=0?&me.hand[size_t(pick)]:nullptr; Held* b=planned>=0?&foe.hand[size_t(planned)]:nullptr;
        const std::array<std::pair<Fighter*,Held*>,2> played{{{&me,a},{&foe,b}}};
        results="add_textbox|";
        if(a) combo_step(a->item);
        roll(a); roll(b);
        int edge=a && b?compare(a->element,b->element):0;
        Fighter* kept=nullptr;                                       // whose Unblockable card ignores a counter
        if(edge==-1) { if(auto* u=me.find(unblockable);u && u->amount==a->element) { edge=0; kept=&me; } }
        else if(edge==1) { if(auto* u=foe.find(unblockable);u && u->amount==b->element) { edge=0; kept=&foe; } }
        for(auto [f,c]:played) if(c) {
            if(c->element==fire && f->find(frozen)) { results+=f->name+" thaws out by using a `4Fire`` card! "; f->remove(frozen); }
            if(c->element==lightning && f->find(exhausted)) { results+=f->name+" recovers by using a `9Lightning`` card! "; f->remove(exhausted); }
        }
        if(edge) {
            Fighter& winner=edge==1?me:foe; Fighter& loser=other(winner);
            Held& strong=edge==1?*a:*b; Held& weak=edge==1?*b:*a;
            const bool nebula=loser.holds(3154) && side::random(100)<25;
            results+=describe(winner,strong,weak,nebula);
            if(!nebula && weak.effect==spear) results+=" "+hurt(winner,1,weak.element,"still impaled")+".";
            if(nebula) edge=0;
        } else if(!a && !b) results+=me.name+" and "+foe.name+" just stare at each other.";
        else if(!b) results+=foe.name+" stares slack-jawed as "+me.name+" uses "+card_name(*a)+".";
        else if(!a) results+=me.name+" stares slack-jawed as "+foe.name+" uses "+card_name(*b)+".";
        else {
            results+=me.name+" uses "+card_name(*a);
            if(kept==&me) results+=" which "+foe.name+"'s "+card_name(*b)+" is unable to counter!";
            else if(kept==&foe) results+=" which fails to counter "+foe.name+"'s "+card_name(*b)+"!";
            else results+=" while "+foe.name+" uses "+card_name(*b)+".";
        }
        results+="|left|\nadd_spacer|small|\n";
        const bool mine=a && edge!=-1, theirs=b && edge!=1;
        const bool i_mirror=edge==1 && a->effect==reflect && b->element==a->a;
        const bool foe_mirrors=edge==-1 && b->effect==reflect && a->element==b->a;
        auto statuses=[&](bool after) {
            if(mine || (after && edge==-1 && a->effect==spear)) results+=pre_apply(me,*a,b,after);
            if(theirs || (after && edge==1 && b->effect==spear)) results+=pre_apply(foe,*b,a,after);
            if(foe_mirrors) results+=pre_apply(foe,*a,a,after);
            if(i_mirror) results+=pre_apply(me,*b,b,after);
        };
        statuses(false);
        if(mine) results+=use(me,*a,b);
        if(theirs) results+=use(foe,*b,a);
        if(foe_mirrors) { Held copy=*a; results+=use(foe,copy,nullptr); }
        if(i_mirror) { Held copy=*b; results+=use(me,copy,nullptr); }
        clean_up(me,a,b,false); clean_up(foe,b,a,false);
        unroll(a); unroll(b);
        for(auto* f:{&me,&foe}) {
            for(auto& c:f->hand) if(c.rest) --c.rest;
            for(auto& s:f->statuses) if(s.turns<99) --s.turns;
            f->statuses.erase(std::remove_if(f->statuses.begin(),f->statuses.end(),[](const Status& s) { return s.turns<1; }),f->statuses.end());
        }
        for(auto [f,c]:played) if(c && c->element<4) if(auto* egg=f->find(alien_egg)) {
            auto& used=f->used[size_t(c->element)];
            if(!used) { used=true; continue; }
            const int amount=egg->amount;
            f->remove(alien_egg);
            results+=line(hurt(*f,amount,ice,"burst open by an alien")+"!");
        }
        statuses(true);
        if(a) rest(*a);
        if(b) rest(*b);
        if((mine && a->effect==backbreaker) || (i_mirror && b->effect==backbreaker)) strike_again(me);
        if((theirs && b->effect==backbreaker) || (foe_mirrors && a->effect==backbreaker)) strike_again(foe);
        for(auto* f:{&me,&foe}) f->life=std::min(f->life,f->most);
        results+="add_spacer|small|\n";
        const auto& v=villains[villain];
        auto says=[&](const char* words) { results+="add_textbox|"+foe.name+" says, \"`w"+words+"``\"|left|\n"; };
        if(me.life<1) {
            phase=Stage::lost;
            if(foe.life<1) results+="add_textbox|`8DOUBLE KO!!!`` Both of you knock each other unconscious. Nobody is a winner today.|left|\n";
            else { says(v.win); results+="add_textbox|`8You are defeated!``|left|\n"; }
        } else if(foe.life<1) { phase=Stage::won; says(v.lose); results+="add_textbox|`8You have defeated "+foe.name+"!!``|left|\n"; }
        for(auto* f:{&me,&foe}) f->life=std::max(f->life,0);
        planned=-1; ++turns;
        return true;
    }
    // ------------------------------------------------------------ screens
    static std::string status_text(const Fighter& f) {               // RenderStatus @007ab750 and @007aa4e0
        std::string out="add_textbox|"+f.name+" - Life: "+n(f.life)+"/"+n(f.most)+"|left|\n";
        for(const auto& s:f.statuses) {
            const auto a=n(s.amount), e=element_name(s.amount); std::string t;
            switch(s.type) {
                case retaliation: t="`2Retaliation``: If hit, the attacker will take "+a+" damage."; break;
                case unblockable: t="`2Unblockable``: Your "+e+" cards cannot be blocked and do +1 damage."; break;
                case frozen: t="`4Frozen``: You can't move a muscle. Fire cards can thaw you."; break;
                case barrier: t="`2Shielded``: You are immune to all attacks except "+e+"."; break;
                case speed: t="`2Super Speed``: You choose your card after your opponent chooses theirs."; break;
                case enraged: t="`2Enraged``: Your next attack does +1 damage."; break;
                case storm: t="`4Thunderstorm``: Lightning will strike you for "+a+" damage every turn. Hit with a `2Muscle`` card to remove this."; break;
                case overcharged: t="`2Charged Up``: Your "+e+" cards deal +1 damage."; break;
                case revive: t="`2Resuscitation``: If defeated, you'll recover with "+a+" Life."; break;
                case puddle: t="`4Puddle``: You suffer 1 damage each time you use a "+e+" card."; break;
                case zombie_guard: t=s.amount==1?"`2Zombies``: A Zombie is defending you. Damage you take hits the zombie, and it will bite your opponent for 1 damage per turn."
                    :"`2Zombies``: "+a+" Zombies are defending you. Damage you take hits them instead, and they bite your opponent for "+a+" damage per turn."; break;
                case taped: t="`4Duct-Taped``: You can't use "+e+" cards."; break;
                case warned: t=s.amount>2?"`4BANNED``: You're banned. Game over.":"`4Warned``: You have "+a+" warning"+(s.amount==1?"":"s")+". 3 warnings results in an immediate ban from the game."; break;
                case regenerating: t="`2Regeneration``: Healing "+a+" life each turn."; break;
                case egg_shield: t="`2Egg Shield``: You are immune to attacks of less than "+n(s.amount+1)+" damage. Stronger attacks will break the shield."; break;
                case exhausted: t="`4Exhausted``: You can't move a muscle. Lightning cards will give you a second wind."; break;
                default: t="`4Alien Egg``: If you repeat an element, the alien will burst out for "+a+" damage.";
            }
            out+=line("   "+t+(s.turns>=99?" (permanent)":s.turns==1?" (this turn)":" ("+n(s.turns)+" turns)"));
        }
        return out;
    }
    std::string news() const {                                       // RenderResults @007a5b30
        return turns?results:"add_textbox|"+me.name+" and "+foe.name+" stand face to face on an empty street. "+foe.name+" says, \"`w"
            +villains[villain].intro+"``\"|left|\nadd_spacer|small|\n";
    }
    std::string options() {                                          // RenderOptions @007a9960
        std::string out;
        if(me.find(speed)) {
            if(foe.find(speed)) out=line("Both players are moving with super speed! Nobody can see what the other is going to pick!");
            else {
                planned=choose_carefully(-1);
                out=line("Thanks to your Super Speed, you can see that "+foe.name+(planned<0?" is not going to play any cards this turn..."
                    :" is going to play "+card_name(foe.hand[size_t(planned)])+" this turn..."));
            }
        }
        std::string widest;
        for(const auto& c:me.hand) if(std::string(c.name).size()>widest.size()) widest=c.name;
        out+="text_scaling_string|"+widest+"|\n";
        for(int i=0;i<5;++i) {
            const auto& c=me.hand[size_t(i)]; const auto id=n(c.item);
            out+="add_button_with_icon|"+(usable(me,i)?"c"+id+"|"+card_name(c)+"|noflags|":"|"+card_name(c)+"|disabled|")+id+"||\n";
        }
        return out+"add_button_with_icon||END_LIST|noflags|0||\nadd_button|passturn|Do Nothing|noflags|0|0|\nadd_spacer|small|\n";
    }
};
} // namespace superhero
