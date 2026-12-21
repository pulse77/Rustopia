// SPDX-License-Identifier: MIT
#pragma once
// Secrets of Growtopia (item 1050 "Secret Of Growtopia", consumable).
// GameWorld::OnUseConsumableItem @005bf910 (item 0x41a branch @005c5298):
// console "`6The mysterious secret is...``\n`2  <secret>``", one item consumed
// (ConsumableConsume @005bf600). Secrets::WhisperMeOne @006e5260 picks the
// secret; the static tips are the two lists of the constructor @006e5d70.
// Branch sources: GetCookingSecret @0063b9b0 (tables of InitCooking @00638af0),
// Laboratory::PrintRandomRecipe @006dcd90, AchievementSystem::SayARandomOne
// @0087d710, SewingMachine::SayARandomOne @008f90f0, ClientFishing::
// GetFishingSecret @007c4700, BattlePetDefList::GetPetBattleSecret @00847ac0.
#include "../data/store.hpp"

namespace secrets {
constexpr uint16_t secret_item=1050, mutated_seed=4455;
constexpr uint16_t flag_beta=0x100, flag_mod=0x400, flag_holiday=0x4000;

inline const std::pair<uint16_t,const char*> catalog_names[]={
    {1050,"Secret Of Growtopia"},{2,"Dirt"},{4455,"Mutated Seed"},
    // Never picked for item facts (replaced by Dirt).
    {610,"Bunny Egg"},{4490,"Mutated Cell"},{4454,"Mutated Seed Core"},{980,"Profile"},{660,"Letter"},
    {3916,"Illuminati Stone"},{244,"UPDATE_STORE"},
    // Laboratory wildcards and special outputs.
    {1742,"Puppy Leash"},{2702,"MickeyMay Leash"},{2684,"Fashion Purse - Blue"},{2686,"Fashion Purse - Red"},
    {2688,"Fashion Purse - Pink"},{2690,"Fashion Purse - Green"},{2692,"Fashion Purse - Purple"},
    {2694,"Fashion Purse - Yellow"},{910,"Reanimator Remote"},{2072,"Xenonite Crystal"},{2918,"Cryptic Scroll"},
    {2866,"Wizard's Staff"},{2910,"Emerald Staff"},
    // Cooking tables.
    {962,"Tomato"},{712,"Habanero Pepper"},{4560,"Salsa"},{822,"Water Bucket"},{4562,"Flour"},{956,"Dough"},
    {4592,"Homemade Fish Taco"},{3468,"Fish Chunk"},{4564,"Lettuce"},{4594,"Apple Strudel"},{676,"Apple"},
    {874,"Egg"},{3836,"Honey"},{1474,"Eggs Benedict"},{4586,"Bacon"},{868,"Milk"},{4596,"Berry Crepes"},
    {196,"Blueberry"},{4598,"BBQ Bacon Burger"},{4580,"Ground Beef"},{4600,"Beer-Battered Fish And Chips"},
    {3428,"Potato"},{540,"Green Beer"},{4604,"Arroz Con Pollo"},{4588,"Chicken Meat"},{3472,"Rice"},
    {4602,"Onion"},{3240,"Hot Chocolate"},{4610,"Baking Chocolate"},{4624,"Marshmallow"},
    {4674,"Chips And Guacamole"},{4670,"Corn Meal"},{4672,"Avocado"},{4666,"Lemon"},{4768,"Pineapple Turnover"},
    {4764,"Pineapple Slice"},{3622,"Pineapple Daiquiri"},{4766,"Cherry"},{4578,"Beef"},{954,"Sugar Cane"},
    {3406,"Sweet Lollipop"},{3404,"Sour Lollipop"},{4584,"Pepper Tree"},{4566,"Salt Block"},{1004,"Hedge"},
    {192,"Bush"},{880,"Wheat"},{326,"Magic Bacon Wallpaper"},{2564,"Chocolate Block"},{4422,"Chocolate Heart"},
    {2566,"Dark Chocolate Block"},{4668,"Corn"},{2734,"Pineapple"},{4982,"Orange"},{4984,"Orange Juice"},
    {4568,"Salt"},{4570,"Pepper"},{4572,"Sugar"},
};

// ---- Static tips (Secrets::Secrets @006e5d70) -------------------------------
// List at +0x08 (89 entries): rolls 80..99.
inline const char* const tips[]={
    "You should never run with scissors.",
    "Never tell anyone your password!!",
    "Seth is okay, but Hamumu is AWESOMETACULAR!",
    "Always listen to Joss Whedon.",
    "Not even Dr. Destructo would grief worlds. Are you more evil than Dr. Destructo?",
    "Z. Everett Koop has your best interests at heart, he just doesn't think ahead very well.",
    "Dinosaurs have been extinct for a pretty long while.",
    "This page intentionally left blank.",
    "Every time you buy Gems, an angel gets its wings.",
    "I like croissants.",
    "Rate Growtopia 5 stars on whatever App Store you got it from! Come on, be a pal.",
    "This game is fun.",
    "@Heroman has great power, but with it comes great responsibility.",
    "Cold water+eggs+heat to boil. Remove from heat. Sit for six minutes for soft boiled, twelve minutes for hard boiled.",
    "Have you seen our Facebook page?  Facebook.com/Growtopia is very likeable...",
    "The amazing Transmog Crystal lets you turn ordinary items into extraordinary. If you know the recipes.",
    "There are always Password Door quizzes in MODSOFFICE.",
    "Growganoth is older than all the worlds.",
    "The worshippers of Growganoth never speak its full name.",
    "Growganoth is a very hungry beast. They say he will one day devour all of Growtopia.",
    "Humans are ugly bags of mostly water.",
    "Help, I'm trapped in a Secret of Growtopia factory!",
    "You've got to fight for your right to party.",
    "If presented with two roads in a yellow wood, go with the crowd!",
    "It is dark in here. You are likely to be eaten by a grue.",
    "Don't download files from places you don't trust.",
    "You can't lick your own elbow. Growtopians can't even lick their own hands.",
    "Growtopia's server is powered by an entire team of extremely athletic gerbils.",
    "Type /mods to see which mods are online.",
    "You level up by gaining XP. You gain XP by doing stuff!",
    "You gain XP for every block you break, and you get more the rarer it is!",
    "You get 100 XP for every achievement you complete.",
    "You get more XP the rarer a tree is when you harvest it.",
    "You gain XP for fishing, surgery, fighting villains, and just about everything else!",
    "You can protect a world with a single Small Lock. Just put it above the door and surround the door with dirt!",
    "Holidays repeat every year, just like in real life. Yes, Angel Wings are coming back!",
    "You need to make your Door IDs impossible to guess, or people can sneak into your world while you're gone and steal your stuff!",
    "Never ever drop any item. EVER. For any reason! Mods can't get it back for you if somebody takes it.",
    "If somebody says they want to borrow an item, they're lying. They will pretend to have low battery and then log off, keeping it forever.",
    "Even your best friend will be tempted to steal from you if you give them access.",
    "If you buy Gems with real money, or earn 3,500 of them through Tapjoy, you'll gain the Recycle tool and bonus skin colors!",
    "The worlds ITEMS and SEEDIARY contain lots of handy recipes and info!",
    "The START world is available in several languages, thanks to bilingual players.",
    "Growtopian holidays almost always last a week.",
    "Moderators do not get unlimited items.",
    "Being taped or cursed isn't actually fun, don't try to get taped or you will be very sad.",
    "You can type /news to see the latest news in Growtopia.",
    "Type /rules to see the rules you should be following.",
    "In surgery, Sponges are used to mop up the work area so you can see what you're doing.",
    "In surgery, Scalpels are used to cut open incisions and get to the organs you need to fix.",
    "In surgery, you may need to cut several incisions with Scalpels to reach the problem.",
    "In surgery, Anesthetic is used to knock patients out. Stabbing patients who are awake is unwise.",
    "In surgery, Antiseptic is used to clean up bacteria, preventing more infection.",
    "In surgery, Antibiotics are used to reduce the patient's temperature by fighting infection.",
    "In surgery, Splints are used to set broken bones.",
    "In surgery, Stitches are used to close incisions, as well as bandage up bleeding.",
    "In surgery, you're not done until you've fixed the problem, stopped any bleeding, set any broken bones, and cured any infection.",
    "In surgery, you make fewer mistakes the more times you've practiced. Check your Achievements to see how good you are.",
    "In surgery, the \"Fix It!\" button will appear once you have cut in far enough to reach the problem area.",
    "Ask the wizard, young fellow!",
    "You can temper Yellow Firefighter clothing with fire to turn it red somehow.",
    "You can temper a Pickaxe with fire to make it into a Fire Ax.",
    "If somebody says they're quitting the game, but they are asking for you to drop or give items to get theirs, they're trying to rob you.",
    "In case of crazy emergency, dial 12345.",
    "Just like in real life, the only way to increase your Awesomeness is by completing Life Goals.",
    "Crazy Jim offers everyone the same Daily Quest every day, and he'll pay you a Growtoken to do it!",
    "If you buy $25 (usd) worth of gems, or earn the equivalent from TapJoy, you become a Super Supporter, with bonus skin colors, the /warp command, and an enhanced nametag.",
    "Ratings on your own worlds, even using alt accounts, don't count.",
    "We don't tell you whether your World Rating was actually recorded or not, to prevent people from gaming the system.",
    "/Reporting a scam world has no immediate effect, but it adds it to a list for the mods to check later.",
    "Winning World of the Day gets you 10 Growtokens!",
    "Winning Video of the Week gets you 20 Growtokens!",
    "Raise both your level and your Awesomeness to unlock new Daily Bonuses you can earn every day.",
    "Type /rate to give the world you're in a rating. It's the nice thing to do!",
    "Type /report in a scam world to report it to the mods. Don't threaten to do it - just do it and leave!",
    "Some Epic Quests aren't really all that epic, but we wanted to ensure you were a well-rounded Growtopian by including every aspect of the game!",
    "The full list of Epic Quests will take you literally thousands of hours to complete. We're not messing around!",
    "Life Goals, Daily Quests, and Daily Bonuses all reset at midnight in Growtopia time. You can type /time to check the current time.",
    "The Top 100 Worlds lists update every hour, but each world's individual ratings are only recalculated once a day. A world's rating can shift when other worlds update.",
    "Ratings on worlds expire over time, so no world will remain on top forever.",
    "Typing /top lets you check a lot of different top lists, including lists of all the past WOTD and VOTW winners.",
    "Everybody knows phone numbers are 5 digits long.",
    "SUPPORT 210539847650273629974695874057936539069309368616987872152937432690489047863987682946093729601",
    "Growtopia is definitely NOT Illuminati. Just don't worry about it. Everything's cool, it's just a game.",
    "The deeper you place a Lobster Trap, the bigger the creatures it can catch.",
    "Look closely at the rocks in your world. You may spot a fossil!",
    "Once you expose a fossil with a Rock Hammer, hitting the rock with anything but a Rock Chisel will destroy the fossil.",
    "Polishing a fossil ensures you get better items from it.",
    "Certain fossil items have a chance to contain ancient DNA you can extract with a DNA Extractor.",
};
// List at +0x20 (4 entries): rolls 100..101.
inline const char* const ancestral_tips[]={
    "When you upgrade the Ancestral Totem of Wisdom, try wearing it with a winter item for a special reaction...",
    "When you upgrade the Ancestral Tesseract of Dimensions, try wearing it with a very advanced piece of eyewear for a special reaction...",
    "When you upgrade the Ancestral Seed of Life, try wearing it with an intrepid hand item for a special reaction...",
    "When you upgrade the Ancestral Lens of Riches, try wearing it with an upscale piece of eyewear for a special reaction...",
};

// ---- Cooking tables (InitCooking @00638af0) --------------------------------
struct Combo { uint16_t a, b, out; };                 // CookingCombo
inline const Combo combos[]={{962,712,4560},{822,4562,956}};
struct Grind { uint16_t item; unsigned count; uint16_t out; }; // GrindingFood
inline const Grind grinding[]={
    {4578,1,4580},{954,100,4572},{3836,20,4572},{3406,10,4572},{3404,20,4572},{712,1,4570},
    {4584,100,4570},{4566,100,4568},{1004,50,4564},{192,50,4564},{880,50,4562},{326,50,4586},
    {2564,20,4610},{4422,20,4610},{2566,20,4610},{4668,50,4670},{2734,50,4764},{4982,100,4984}};
// CookingRecipe: output, five ingredients (0 = none), three seasonings
// (Salt/Pepper/Sugar; not used by the secret).
struct Dish { uint16_t out; uint16_t in[5]; uint16_t spice[3]; };
inline const Dish dishes[]={
    {4592,{3468,956,4564,4560,0},{4568,4570,0}},
    {4594,{956,676,874,3836,0},{4572,4572,4568}},
    {1474,{956,4586,874,868,0},{4568,0,0}},
    {4596,{4562,874,868,196,0},{4572,4572,0}},
    {4598,{956,4580,4586,4564,962},{4568,4570,4572}},
    {4600,{3468,4562,3428,540,0},{4568,4570,0}},
    {4604,{4588,3472,962,4602,0},{4568,4570,4570}},
    {3240,{4610,868,3836,4624,0},{4572,4572,4572}},
    {4674,{4670,822,4672,4666,4560},{4568,4568,0}},
    {4768,{4764,956,3622,4766,0},{4572,4572,0}}};

// ---- Branches ----------------------------------------------------------------
// Catalog view so the rules can run on synthetic data in the self-test.
struct Catalog {
    std::function<std::string(uint16_t)> name;        // "" = no such item
    std::function<size_t()> count;
    std::function<uint16_t(uint16_t)> flags;
    std::function<unsigned(uint16_t)> rarity;
    std::function<uint8_t(uint16_t)> action;
    // Splice ingredients (seed ids) of a seed; {0,0} when none.
    std::function<std::pair<uint16_t,uint16_t>(uint16_t)> splice;
};
using Rand=std::function<int(int)>; // Random(n): [0,n)
inline int range(const Rand& r,int a,int b) { return a>=b?a:a+r(b-a); }

// WhisperMeOne item pick: an even id, some ids replaced by Dirt.
inline uint16_t pick_item(const Catalog& c,const Rand& r) {
    const int u=range(r,0,int(c.count()));
    int id=(u-1)+((u&1)==0?1:0);
    if(id==610 || id==4490 || id==4454 || id==0 || id==980 || id==660 || id==3916 || id==244) id=2;
    return uint16_t(id);
}
inline std::string splice_fact(const Catalog& c,uint16_t id) {
    const auto name=c.name(id);
    const auto [a,b]=c.splice(uint16_t(id+1));
    if(!a && !b) return name+" can't be created by splicing seeds!";
    if(a==mutated_seed && b==mutated_seed) return name+" seems to be strangely mutated!";
    if(c.flags(id)&flag_holiday) return name+" can only be spliced when the time is right.";
    return name+" can be spliced from "+c.name(a)+" and "+c.name(b)+".";
}
inline std::string rarity_fact(const Catalog& c,uint16_t id) {
    const auto rarity=c.rarity(id);
    if(rarity==999) return c.name(id)+" is so rare, it has no rarity at all!";
    return c.name(id)+" has a rarity of "+std::to_string(rarity)+".";
}
// GetCookingSecret @0063b9b0.
inline std::string cooking_secret(const Catalog& c,const Rand& r) {
    const int n=int(std::size(combos)), g=int(std::size(grinding)), d=int(std::size(dishes));
    const int u=range(r,0,n+g+d);
    if(u<n) { const auto& x=combos[u]; return c.name(x.a)+" and "+c.name(x.b)+" combine in an Oven to make "+c.name(x.out)+"."; }
    if(u<n+g) { const auto& x=grinding[u-n]; return "Grind up "+std::to_string(x.count)+" "+c.name(x.item)+" to make "+c.name(x.out)+"."; }
    const auto& x=dishes[u-n-g];
    int i=range(r,0,5);
    for(int tries=0;tries<5 && !x.in[i];++tries) i=(i+1)%5;
    return "You can't cook "+c.name(x.out)+" without "+c.name(x.in[i])+".";
}
// Laboratory::PrintRandomRecipe @006dcd90. lab_data uses -1 for the CHEM
// wildcard and -2 for the X wildcard (the reference constructor has them the
// other way round; LabRecipe::Matches @006dba80 confirms which is which).
inline std::string lab_secret(const Catalog& c,const Rand& r) {
    const auto& x=lab_data::recipes[size_t(range(r,0,int(std::size(lab_data::recipes))))];
    if(x.out==910) return "It is possible to craft your own undead monster in a Laboratory! Or an E-Z Cook Oven, if you're classy.";
    if(x.out==2072) return "It takes massive amounts of highly exotic chemicals to create a Xenonite Crystal.";
    if(x.out==2918) return "There are many mysteries to be solved before you can get your own personal Wizard's Staff.";
    if(x.out==2866 || x.out==2910) return "Wizard's Staffs can be transmogrified into an emerald form!";
    auto part=[&](int want) {
        if(want==-2) return uint16_t(r(2)==0?1742:2702);
        if(want==-1) return uint16_t(2684+2*r(6));
        return uint16_t(want);
    };
    const uint16_t in[3]={part(x.in[0]),part(x.in[1]),part(x.in[2])};
    if(c.name(uint16_t(x.out)).empty() || c.name(in[0]).empty() || c.name(in[1]).empty() || c.name(in[2]).empty())
        return "I'm very confused right now.";
    if(c.flags(uint16_t(x.out))&flag_holiday) return c.name(uint16_t(x.out))+" is a special WinterFest surprise!";
    return "To make "+c.name(uint16_t(x.out))+", mix "+std::to_string(x.count[0])+" "+c.name(in[0])+", "
        +std::to_string(x.count[1])+" "+c.name(in[1])+", and "+std::to_string(x.count[2])+" "+c.name(in[2])
        +" in a Laboratory or E-Z Cook Oven.";
}
// AchievementSystem::SayARandomOne @0087d710.
inline std::string achievement_secret(const Rand& r) {
    const auto& a=store_data::achievements[size_t(range(r,0,int(std::size(store_data::achievements))))];
    return std::string("The ")+a.name+" achievement is earned by "+a.description;
}
// SewingMachine::SayARandomOne @008f90f0 (recipe: bolt, stitch, bolt, stitch, bolt).
inline std::string sewing_secret(const Catalog& c,const Rand& r) {
    const auto& x=sewing::recipes[size_t(r(int(std::size(sewing::recipes))))];
    if(r(2)==0) return c.name(x.out)+" is made by sewing "+c.name(uint16_t(x.parts[0]))+" with some other stuff.";
    return c.name(x.out)+" is made by sewing silk with a "+sewing::stitch_name(x.parts[1])+" stitch.";
}
// ClientFishing::GetFishingSecret @007c4700 over the fish table (gFishables:
// item, min, max weight, bait bits).
inline std::string fishing_secret(const Catalog& c,const Rand& r) {
    static const char* baits[10]={"Wiggly Worms","Shiny Flashy Things","Salmon Eggs","Fishing Flies","Shrimp Lures",
        "Whizmo Gizmos","Otherworldly Bait","Candy Cane Bait","a Lobster Trap","only in total darkness"};
    const int n=int(std::size(fishing::table));
    const int roll=r(100);
    for(int tries=0;tries<10000;++tries) {
        const auto& f=fishing::table[size_t(r(n))];
        if(roll<55) {
            if(!f.mask) continue;
            for(int k=0;k<10000;++k) {
                const int b=r(10);
                if(f.mask&(1u<<b)) return c.name(f.item)+" can be caught "+(b<9?"with ":"")+baits[b]+".";
            }
            return c.name(f.item)+" can be caught ."; // unreachable for non-zero masks
        }
        if(roll<95) {
            if(c.action(f.item)!=64) continue;
            return "A Perfect "+c.name(f.item)+" weighs "+std::to_string(f.max)+"lbs.";
        }
        if(!f.mask) return c.name(f.item)+" is sometimes the Catch of the Day.";
    }
    return "I dunno man, whatever.";
}
// BattlePetDefList::GetPetBattleSecret needs the battle-pet definitions, which
// this header cannot see (pet_battles.hpp is included later). A pet-battle
// system may set this hook; until then that third of the roll falls back to
// a fishing secret (stand-in).
inline std::function<std::string()> pet_battle_secret;

// Secrets::WhisperMeOne @006e5260: RandomRange(0,102); MOD/BETA items re-roll.
inline std::string whisper(const Catalog& c,const Rand& r) {
    for(int guard=0;guard<10000;++guard) {
        const int roll=range(r,0,0x66);
        if(roll<35 || (roll>=50 && roll<60)) {
            const auto id=pick_item(c,r);
            if(c.name(id).empty()) return "I'm a little confused right now.";
            if(c.flags(id)&(flag_beta|flag_mod)) continue;
            return roll<35?splice_fact(c,id):rarity_fact(c,id);
        }
        if(roll<40) return cooking_secret(c,r);
        if(roll<50) return lab_secret(c,r);
        if(roll<65) return achievement_secret(r);
        if(roll<67) return sewing_secret(c,r);
        if(roll<80) {
            if(r(3)>0 || !pet_battle_secret) return fishing_secret(c,r);
            return pet_battle_secret();
        }
        if(roll<100) return tips[size_t(range(r,0,int(std::size(tips))))];
        return ancestral_tips[size_t(range(r,0,int(std::size(ancestral_tips))))];
    }
    return "I'm a little confused right now.";
}
inline std::string message(const std::string& secret) { return "`6The mysterious secret is...``\n`2  "+secret+"``"; }

// ---- Server glue ---------------------------------------------------------------
inline Catalog live_catalog() {
    Catalog c;
    c.name=[](uint16_t id) { const auto& n=worlds.base.item_names; return id<n.size()?n[id]:std::string(); };
    c.count=[] { return worlds.base.item_names.size(); };
    c.flags=[](uint16_t id) { return worlds.base.flags_of(id); };
    c.rarity=[](uint16_t id) { return worlds.base.rarity_of(id); };
    c.action=[](uint16_t id) { return side::item_action(id); };
    // items.dat v27 carries no splice data (see gameplay.hpp); the loaded seed
    // recipes (wiki table) stand in for the item record's ingredients.
    c.splice=[](uint16_t seed) {
        for(const auto& [pair,result]:worlds.base.splice_recipes) if(result==seed) return pair;
        return std::pair<uint16_t,uint16_t>{0,0};
    };
    return c;
}
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(item!=secret_item || x<0 || x>=100 || y<0 || y>=60 || s.respawn_at) return false;
    if(!s.inventory.remove(secret_item,1)) return false;
    side::send_inventory(peer,s);
    say(peer,message(whisper(live_catalog(),side::random)));
    return true;
}
inline bool handle_text(ENetPeer*,Session&,const std::string&,const std::map<std::string,std::string>&) { return false; }
inline bool command(ENetPeer*,Session&,const std::string&) { return false; }
inline bool use_door(ENetPeer*,Session&,unsigned) { return false; }
inline std::string wrench_extra(const Session&,const Session&) { return ""; }
inline void on_enter(ENetPeer*,Session&) {}
inline void on_leave(ENetPeer*,Session&) {}
inline void on_death(Session&) {}
inline void on_pickup(ENetPeer*,Session&,uint32_t) {}
inline void tick(uint64_t) {}

inline void self_test() {
    auto check=[](bool ok,const char* what) { if(!ok) throw std::runtime_error(std::string("secrets self-test: ")+what); };
    check(std::size(tips)==89 && std::size(ancestral_tips)==4,"tip counts");
    check(std::string(tips[0])=="You should never run with scissors." && std::string(ancestral_tips[3]).rfind("When you upgrade the Ancestral Lens",0)==0,"tip order");
    // Synthetic catalog: id 10 "Rock" (seed 11 from 3+5), 12 holiday, 14 no recipe, 16 MOD, 18 rarity 999.
    Catalog c;
    c.name=[](uint16_t id) { return id<5000?"I"+std::to_string(id):std::string(); };
    c.count=[] { return size_t(5000); };
    c.flags=[](uint16_t id) -> uint16_t { return id==12?flag_holiday:id==16?flag_mod:0; };
    c.rarity=[](uint16_t id) -> unsigned { return id==18?999:7; };
    c.action=[](uint16_t id) -> uint8_t { return id==3000?64:0; };
    c.splice=[](uint16_t seed) {
        if(seed==11 || seed==13) return std::pair<uint16_t,uint16_t>{3,5};
        if(seed==21) return std::pair<uint16_t,uint16_t>{mutated_seed,mutated_seed};
        return std::pair<uint16_t,uint16_t>{0,0};
    };
    check(splice_fact(c,10)=="I10 can be spliced from I3 and I5.","splice text");
    check(splice_fact(c,12)=="I12 can only be spliced when the time is right.","holiday splice");
    check(splice_fact(c,14)=="I14 can't be created by splicing seeds!","no splice");
    check(splice_fact(c,20)=="I20 seems to be strangely mutated!","mutated");
    check(rarity_fact(c,10)=="I10 has a rarity of 7." && rarity_fact(c,18)=="I18 is so rare, it has no rarity at all!","rarity");
    // Scripted Random: each call returns the next value.
    struct Script { std::vector<int> values; size_t at=0;
        int operator()(int n) { const int x=values[at++ % values.size()]; return n>0?x%n:0; } };
    std::vector<Script> scripts; scripts.reserve(64);
    auto script=[&](std::initializer_list<int> v) { scripts.push_back(Script{v}); return Rand(std::ref(scripts.back())); };
    check(pick_item(c,script({11}))==10 && pick_item(c,script({10}))==10 && pick_item(c,script({0}))==2 && pick_item(c,script({611}))==2,"item pick");
    // whisper: roll 10 -> splice fact of item 10; MOD item re-rolls.
    check(whisper(c,script({10,11}))=="I10 can be spliced from I3 and I5.","whisper splice");
    check(whisper(c,script({10,17,55,11}))=="I10 has a rarity of 7.","MOD re-roll then rarity");
    check(whisper(c,script({80,0}))==tips[0] && whisper(c,script({100,3}))==ancestral_tips[3],"static tips");
    check(whisper(c,script({35,0}))=="I962 and I712 combine in an Oven to make I4560.","cooking combo");
    check(cooking_secret(c,script({2}))=="Grind up 1 I4578 to make I4580.","grinding");
    check(cooking_secret(c,script({20,4}))=="You can't cook I4592 without I3468.","dish skips empty slot");
    check(achievement_secret(script({0}))=="The Builder achievement is earned by placing 100 blocks of any type.","achievement");
    check(sewing_secret(c,script({0,0}))=="I3356 is made by sewing I3348 with some other stuff.","sewing bolt");
    check(sewing_secret(c,script({0,1}))=="I3356 is made by sewing silk with a Triple Stretch stitch.","sewing stitch");
    // Laboratory: first table row and the wildcard mapping.
    check(lab_secret(c,script({0})).rfind("To make I4742, mix 10 I2038, 10 I4444, and 10 I2206 in a Laboratory or E-Z Cook Oven.",0)==0,"lab recipe");
    size_t dog=0; for(size_t i=0;i<std::size(lab_data::recipes);++i) if(lab_data::recipes[i].out==2696) dog=i;
    check(lab_secret(c,script({int(dog),0,5}))=="To make I2696, mix 1 I1742, 20 I2694, and 1 I1052 in a Laboratory or E-Z Cook Oven.","lab wildcards");
    // Fishing: the bait branch, the weight branch and the catch of the day.
    size_t worm=0, day=0, heavy=0;
    for(size_t i=0;i<std::size(fishing::table);++i) {
        if(fishing::table[i].item==3012) worm=i;
        if(fishing::table[i].item==3434) day=i;
        if(fishing::table[i].item==3000) heavy=i;
    }
    check(fishing_secret(c,script({0,int(worm),0}))=="I3012 can be caught with Wiggly Worms.","fishing bait");
    check(fishing_secret(c,script({99,int(day)}))=="I3434 is sometimes the Catch of the Day.","catch of the day");
    check(fishing_secret(c,script({60,int(heavy)}))=="A Perfect I3000 weighs 15lbs.","fish weight");
    check(message("x")=="`6The mysterious secret is...``\n`2  x``","console line");
}
} // namespace secrets
