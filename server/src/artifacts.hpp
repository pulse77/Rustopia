// SPDX-License-Identifier: MIT
#pragma once
// Ancestral artifacts and the Ancient Goddess upgrade ritual (Ancient Altar).
// Reference (references/server-binaries/.../by_class/ArtifactDB.c, decomp.c):
//   ArtifactDB::Init @004b90a0            the 16 upgrade recipes (4 artifacts x levels 2-5)
//   ArtifactDB::SetRecipeOfTheDay @004b7870 the daily 5x ingredient appended to every recipe
//   ArtifactDB::GetCurrentDay @004b77a0   day = (unix time / 86400) % 34 (beta items: / 120)
//   ArtifactDB::ResetOrNot @004c14c0, GetAllRecipe @004c1180, GetRecipeFromResultId @004c17f0
//                                          rebuild the cache when the day index changes
//   ArtifactDB::CreateArtifactCache @004c0cc0 recipe list order: artifact by artifact
//   HasItemsForCrafting @004b6e50, CraftItem @004b7050  the upgrade transaction
//   GameClient::CheckIfUpgradeAbleArtifactIsInInventory @0051ae60,
//   GameClient::CheckIfArtifactUpgradeAlreadyDone @0051ab10
//   ClientDialog::OnRequestEditTile @00624d50  wrench on tile 0x13de (Ancient Altar) opens
//   ClientDialog::OnRequestDialogArtifactUpgrade @00681ff0  the goddess dialog
//   ClientDialog::RequestArtificatUpgradePage @00680670     "upgrade-<id>" / "completecraft-<id>"
//   ClientDialog::OnDialogReturn @0062ff30   dialog name "artifact_upgrade" (string 0094bd4d)
// The cache is per process (Init only rebuilds when the day changes), so the
// state here is just the cached day and its recipe list.

namespace artifacts {
constexpr uint16_t altar=5086;          // Ancient Altar (0x13de)
constexpr uint8_t artifact_type=107;    // ItemInfo type 0x6b checked in RequestArtificatUpgradePage

struct Resource { uint16_t id; uint8_t count; const char* riddle; };
struct Recipe { uint16_t result; std::vector<Resource> needs; };

// Artifact lines as listed by CheckIfUpgradeAbleArtifactIsInInventory @0051ae60:
// base, then levels 2..10. The reference's level 7-10 ids (e.g. 5190-5196)
// are null_item placeholders in the 5.63 catalog, so only base..level 6 are
// kept. The Orb of Time is newer than the reference.
inline const uint16_t families[5][6]={
    {5084,5180,5182,5184,5186,5188},   // Ancestral Lens of Riches     (ArtifactModel 0x13dc)
    {5080,5144,5146,5148,5150,5152},   // Ancestral Tesseract of Dimensions (0x13d8)
    {5082,5162,5164,5166,5168,5170},   // Ancestral Seed of Life        (0x13da)
    {5078,5126,5128,5130,5132,5134},   // Ancestral Totem of Wisdom     (0x13d6)
    {7166,7168,7170,7172,7174,9212},   // Ancestral Orb of Time
};
// Top results whose ownership selects the "maximum level" text. The reference
// (OnRequestDialogArtifactUpgrade @00681ff0) has the level-5 ids 0x1442,
// 0x1430, 0x141e, 0x140c; level 6 is the top now.
inline const uint16_t max_levels[5]={5188,5170,5152,5134,9212};

// Riddles shared by the fixed recipes (ArtifactDB::Init @004b90a0).
namespace riddle {
constexpr const char* soul1="The breath of life is meaningless to me. I solely desire that which is eternal - seek it from the madman. One will do.";
constexpr const char* soul2="The breath of life is meaningless to me. I solely desire that which is eternal - seek it from the madman. Two are needed.";
constexpr const char* mirror1="Reflect on this: what is the roll of the mirror? I want one.";
constexpr const char* mirror2="Reflect on this: what is the roll of the mirror? I want two.";
constexpr const char* mirror3="Reflect on this: what is the roll of the mirror? I want three.";
constexpr const char* storm1="Bind a storm within a sphere, and place it in my grasp. Once.";
constexpr const char* storm2="Bind a storm within a sphere, and place it in my grasp. Twice.";
constexpr const char* chimes1="The Anemoi will play their song for you with this, and with one, so shall I.";
constexpr const char* chimes2="The Anemoi will play their song for you with this, and with two, so shall I.";
constexpr const char* wealth1="You mortals all desire more of one thing. Find it, wrap it again in riches, and bring it to me, but only once.";
constexpr const char* wealth2="You mortals all desire more of one thing. Find it, wrap it again in riches, and bring it to me, at least twice.";
constexpr const char* reality1="That from which all things spring, yet forever buried. Bring me one.";
constexpr const char* reality2="That from which all things spring, yet forever buried. Bring me two.";
constexpr const char* nature1="In a world of growth, this is forever locked, and all the dearer for it. I'd like one.";
constexpr const char* nature2="In a world of growth, this is forever locked, and all the dearer for it. I'd like two.";
constexpr const char* brilliance1="If you're smart, you probably have plenty of this to spare. Just make sure you package it nicely - a well-wrapped gift to brighten my day, but only once.";
constexpr const char* brilliance2="If you're smart, you probably have plenty of this to spare. Just make sure you package it nicely - a well-wrapped gift to brighten my day. Twice.";
// Not in the reference: our own wording in the same style.
constexpr const char* storm3="Bind a storm within a sphere, and place it in my grasp. Three times.";
constexpr const char* chimes3="The Anemoi will play their song for you with this, and with three, so shall I.";
constexpr const char* time1="It flies but has no wings, and nobody has ever held on to it. Catch what was, what is and what will be for me, once.";
constexpr const char* time2="It flies but has no wings, and nobody has ever held on to it. Catch what was, what is and what will be for me, twice.";
}
// ArtifactDB::Init @004b90a0, in push order. The first ingredient is the
// previous level; its "riddle" string is that item's name. Ids: Soul Stone
// 5202, Celestial Kaleidoscope 5104, Plasma Globe 5204, Harmonic Chimes 5106,
// Crystallized Wealth 5072 / Reality 5070 / Nature 5076 / Brilliance 5074.
struct Fixed { uint16_t result; Resource needs[4]; };
inline const Fixed fixed[16]={
    {5180,{{5084,1,"Ancestral Lens of Riches"},{5202,1,riddle::soul1},{5104,2,riddle::mirror2},{5072,1,riddle::wealth1}}},
    {5182,{{5180,1,"Ancestral Lens of Riches : Level 2"},{5202,1,riddle::soul1},{5204,2,riddle::storm2},{5072,1,riddle::wealth1}}},
    {5184,{{5182,1,"Ancestral Lens of Riches : Level 3"},{5202,2,riddle::soul2},{5106,2,riddle::chimes2},{5072,1,riddle::wealth1}}},
    {5186,{{5184,1,"Ancestral Lens of Riches : Level 4"},{5202,2,riddle::soul2},{5104,3,riddle::mirror3},{5072,2,riddle::wealth2}}},
    {5144,{{5080,1,"Ancestral Tesseract of Dimensions"},{5202,1,riddle::soul1},{5204,1,riddle::storm1},{5070,1,riddle::reality1}}},
    {5146,{{5144,1,"Ancestral Tesseract of Dimensions : Level 2"},{5202,1,riddle::soul1},{5104,1,riddle::mirror1},{5070,1,riddle::reality1}}},
    {5148,{{5146,1,"Ancestral Tesseract of Dimensions : Level 3"},{5202,2,riddle::soul2},{5106,1,riddle::chimes1},{5070,1,riddle::reality1}}},
    {5150,{{5148,1,"Ancestral Tesseract of Dimensions : Level 4"},{5202,2,riddle::soul2},{5204,2,riddle::storm2},{5070,2,riddle::reality2}}},
    {5162,{{5082,1,"Ancestral Seed of Life"},{5202,1,riddle::soul1},{5106,1,riddle::chimes1},{5076,1,riddle::nature1}}},
    {5164,{{5162,1,"Ancestral Seed of Life : Level 2"},{5202,1,riddle::soul1},{5204,1,riddle::storm1},{5076,1,riddle::nature1}}},
    {5166,{{5164,1,"Ancestral Seed of Life : Level 3"},{5202,2,riddle::soul2},{5104,1,riddle::mirror1},{5076,1,riddle::nature1}}},
    {5168,{{5166,1,"Ancestral Seed of Life : Level 4"},{5202,2,riddle::soul2},{5106,2,riddle::chimes2},{5076,2,riddle::nature2}}},
    {5126,{{5078,1,"Ancestral Totem of Wisdom"},{5202,1,riddle::soul1},{5104,1,riddle::mirror1},{5074,1,riddle::brilliance1}}},
    {5128,{{5126,1,"Ancestral Totem of Wisdom : Level 2"},{5202,1,riddle::soul1},{5106,1,riddle::chimes1},{5074,1,riddle::brilliance1}}},
    {5130,{{5128,1,"Ancestral Totem of Wisdom : Level 3"},{5202,2,riddle::soul2},{5204,1,riddle::storm1},{5074,1,riddle::brilliance1}}},
    {5132,{{5130,1,"Ancestral Totem of Wisdom : Level 4"},{5202,2,riddle::soul2},{5104,2,riddle::mirror2},{5074,2,riddle::brilliance2}}},
};
// Newer than the reference: the Orb of Time and every level 6. Ingredients from
// growtopiawiki.com (its level-5 rows equal the table above). Crystallized Time
// 7186. The live game unlocks level 6 for 9,000 Royal Winter Seals; this server
// has no seals to spend, so level 6 is open to everyone.
inline const Fixed newer[9]={
    {7168,{{7166,1,"Ancestral Orb of Time"},{5202,1,riddle::soul1},{5106,1,riddle::chimes1},{7186,1,riddle::time1}}},
    {7170,{{7168,1,"Ancestral Orb of Time : Level 2"},{5202,1,riddle::soul1},{5104,1,riddle::mirror1},{7186,1,riddle::time1}}},
    {7172,{{7170,1,"Ancestral Orb of Time : Level 3"},{5202,2,riddle::soul2},{5204,1,riddle::storm1},{7186,1,riddle::time1}}},
    {7174,{{7172,1,"Ancestral Orb of Time : Level 4"},{5202,2,riddle::soul2},{5106,2,riddle::chimes2},{7186,2,riddle::time2}}},
    {9212,{{7174,1,"Ancestral Orb of Time : Level 5"},{5202,2,riddle::soul2},{5104,3,riddle::mirror3},{7186,2,riddle::time2}}},
    {5188,{{5186,1,"Ancestral Lens of Riches : Level 5"},{5202,2,riddle::soul2},{5204,3,riddle::storm3},{5072,2,riddle::wealth2}}},
    {5152,{{5150,1,"Ancestral Tesseract of Dimensions : Level 5"},{5202,2,riddle::soul2},{5104,3,riddle::mirror3},{5070,2,riddle::reality2}}},
    {5170,{{5168,1,"Ancestral Seed of Life : Level 5"},{5202,2,riddle::soul2},{5204,3,riddle::storm3},{5076,2,riddle::nature2}}},
    {5134,{{5132,1,"Ancestral Totem of Wisdom : Level 5"},{5202,2,riddle::soul2},{5106,3,riddle::chimes3},{5074,2,riddle::brilliance2}}},
};
// ArtifactDB::SetRecipeOfTheDay @004b7870: case = day index, always count 5.
inline const Resource daily[34]={
    {872,5,"A creature of roads and rubber. It is dangerous to go alone, but even moreso where beasts such as this are concerned."},
    {866,5,"Time to get low. Perhaps this choice will cheese you off, but I suggest you move along."},
    {1044,5,"It's worth more than a nickel, has nothing to do with chickens, and up to eight of them are correct, which I find baffling."},
    {786,5,"Sorry, I can't quite racal what I wanted for this one. Call it a sign of the times."},
    {1420,5,"Don't blink."},
    {970,5,"Ag! You woke me up. I dreamt of when I was a smaller, simpler goddess. Perhaps you could remind me of that time?"},
    {260,5,"Find me a shimmery thing of wonder - I don't care what, so long as it's ausome!"},
    {186,5,"Bessie's a good name for a cow. Put it together with the sea in France, and you have the first step in getting me what I want..."},
    {780,5,"2623. You'll know what to do, though there are alternates."},
    {298,5,"Actually, I can't think of anything. Therefore, the opposite must do."},
    {926,5,"Steel yourself, for I grow weary (or is it hungry?) and must set this discussion aside."},
    {688,5,"These are spooky. I know every body has one, but getting it to me is the key."},
    {1002,5,"Hercules never defeated one of these, though flames are still involved."},
    {982,5,"I see you wish to acquire greatness. I'd never block your efforts."},
    {598,5,"This is part of a fantasy, but I wouldn't want to be around when it comes to a close."},
    {320,5,"1812 is over, sure, but there's a way to bring it back. I can go on, but you should know how by now."},
    {756,5,"Bring me a bandit. I don't even need all of him."},
    {824,5,"I could never tell you what I want, because I'm not a fan of spoilers, and I'd prefer to keep things cool."},
    {456,5,"My paradise is lost, but perhaps you can bring me halfway there."},
    {480,5,"If you're a record-breaker, stay away from this."},
    {784,5,"I'd like a huckleberry. Know where I can find one?"},
    {658,5,"If you shoot this, would it be redundant? At the very least, I'll know you're bored."},
    {1430,5,"Everyone asks the gods for these. Just once, I'd like to get one."},
    {114,5,"You can silence this, but it will never die."},
    {596,5,"A store full of wonders, none of which are for sale, is exactly the mark I'd like to spot."},
    {334,5,"What's your favorite color? I can't decide between pink and yellow, so you'll have to bring me both."},
    {286,5,"I'd like to remove some underlings from my employ. Give me a place to put them."},
    {1048,5,"Spark my memories of the open range."},
    {992,5,"I'd like a bright idea, but remember that I'm a city girl at heart."},
    {1046,5,"I'm undecided, but I think the cowboy life calls to me on this one."},
    {220,5,"Block out a little time to tune this the right way and that's what you'll have."},
    {64,5,"If you've ever had to use the bathroom in a dungeon, there's a chance you'll put this together."},
    {666,5,"Don't make an assumption, presume, or suppose - just take this for what it is and igneore the distractions."},
    {684,5,"There aren't any drinks to be found here, but if there were, they'd be good for your blood."},
};
// The switch's default branch (unreachable for a non-negative day index).
inline const Resource daily_default{988,5,"Take one down from its perch and bring it here - just make sure you don't sluice it!"};

// ArtifactDB::GetCurrentDay @004b77a0 (non-beta items).
inline int day_index(int64_t unix_seconds) { return int((unix_seconds/86400)%34); }
inline const Resource& of_the_day(int day) { return day>=0 && day<34?daily[day]:daily_default; }
// Init @004b90a0 + SetRecipeOfTheDay + CreateArtifactCache: every recipe gets
// the day's ingredient appended; list order is the Init order.
inline std::vector<Recipe> build(int day) {
    std::vector<Recipe> out;
    auto add=[&](const Fixed& f) {
        Recipe r{f.result,{f.needs,f.needs+4}};
        r.needs.push_back(of_the_day(day));
        out.push_back(std::move(r));
    };
    for(const auto& f:fixed) add(f);
    for(const auto& f:newer) add(f);
    return out;
}
// ResetOrNot @004c14c0 / GetAllRecipe @004c1180: rebuild when the day moved.
struct Db { int day=-1; std::vector<Recipe> all; };
inline Db& db() { static Db d; return d; }
inline const std::vector<Recipe>& all_recipes(int64_t unix_seconds) {
    auto& d=db();
    const int day=day_index(unix_seconds);
    if(d.day!=day) { d.day=day; d.all=build(day); }
    return d.all;
}
// GetRecipeFromResultId @004c17f0 (map keyed by result id).
inline const Recipe* find(const std::vector<Recipe>& list,int result) {
    for(const auto& r:list) if(r.result==result) return &r;
    return nullptr;
}

// HasItemsForCrafting @004b6e50: each ingredient must be held in full.
inline bool has_items(const gameplay::Inventory& inv,const Recipe& r) {
    for(const auto& n:r.needs) if(inv.quantity(n.id)<n.count) return false;
    return true;
}
// CraftItem @004b7050: ModItemNetworked(-count) per ingredient, then +1
// result. The reference never fails the final add; here a full backpack
// refuses the whole craft instead of losing items (stand-in).
inline bool craft(gameplay::Inventory& inv,const Recipe& r) {
    if(!has_items(inv,r)) return false;
    auto next=inv;
    for(const auto& n:r.needs) if(!next.remove(n.id,n.count)) return false;
    if(!next.add(r.result,1)) return false;
    inv=next;
    return true;
}
inline int family_of(uint16_t id) {
    for(int f=0;f<5;++f) for(auto v:families[f]) if(v==id) return f;
    return -1;
}
// CheckIfUpgradeAbleArtifactIsInInventory @0051ae60: any level of any line.
inline bool owns_any(const gameplay::Inventory& inv) {
    for(const auto& f:families) for(auto id:f) if(inv.quantity(id)) return true;
    return false;
}
// CheckIfArtifactUpgradeAlreadyDone @0051ab10: only the level-2 results
// (0x143c, 0x142a, 0x1406, 0x1418, and here the Orb's) check the line's levels 2+; any other id
// returns false.
inline bool already_done(const gameplay::Inventory& inv,uint16_t result) {
    const int f=family_of(result);
    if(f<0 || families[f][1]!=result) return false;
    for(int i=1;i<6;++i) if(inv.quantity(families[f][i])) return true;
    return false;
}

inline const char* header="add_label_with_icon|big|`9Ancient Goddess``|left|5086|\nadd_spacer|small|\n";
inline const char* footer="end_dialog|artifact_upgrade|Return|\n";
using Namer=std::function<std::string(uint16_t)>;
// OnRequestDialogArtifactUpgrade @00681ff0 (closing texts 0095bfe8, 0095c018, 0095c050).
inline std::string main_dialog(const gameplay::Inventory& inv,const std::vector<Recipe>& list,const Namer& name) {
    std::string out=header;
    if(!owns_any(inv))
        return out+"add_textbox|Greetings, mortal! Oh dear... you don't seem to have any ancient relics on which I might work my wonders. *sigh* Perhaps another time...|left|\n"+footer;
    out+="add_textbox|Greetings, mortal! It seems you have some ancient thing I can enhance through magic old. Tell me: Which would you like to mold? Choose wisely, for once I work my wonders, it will be bound to you for eternity...|left|\n";
    out+="add_spacer|small|\nadd_textbox|Choose an upgrade:|left|\nadd_spacer|small|\n";
    bool offered=false, blocked=false;
    for(const auto& r:list) {
        if(r.needs.empty() || !r.needs[0].id || !inv.quantity(r.needs[0].id)) continue;
        if(!inv.quantity(r.result) && !already_done(inv,r.result)) {
            out+="add_small_font_button|upgrade-"+std::to_string(r.result)+"|Upgrade to "+name(r.result)+"|noflags|0|0|\n";
            offered=true;
        } else blocked=true;
    }
    bool max=false;
    for(auto id:max_levels) max=max || inv.quantity(id);
    if(!offered) out+=max?"add_textbox|Your artifacts are already at the maximum level.|left|\n"
                         :"add_textbox|You don't have any artifacts to upgrade.|left|\n";
    if(blocked) out+="add_textbox|You can only upgrade one of each artifact! All artifacts are untradable.|left|\n";
    return out+footer;
}
// RequestArtificatUpgradePage @00680670, "upgrade-<id>" branch.
// Missing ingredient: "`8- <riddle> (<have>/<need>)``". Held ingredient:
// "`2- <item name> (OK!) ``" (0095742a). The "untradable" line (@0068125a) is
// for results with ItemInfo+0x42 bit 15, which every upgraded artifact has.
inline std::string upgrade_page(const gameplay::Inventory& inv,const Recipe& r,const Namer& name) {
    std::string out=header;
    out+="add_textbox|`9You are upgrading to "+name(r.result)+"``|left|\nadd_spacer|small|\n";
    out+="add_textbox|I will gift a part of my power to enhance your miraculous device, but in exchange, you must bring me the answers to my riddles:|left|\nadd_spacer|small|\n";
    for(const auto& n:r.needs) {
        const unsigned have=inv.quantity(n.id);
        if(have<n.count) out+="add_textbox|`8- "+std::string(n.riddle)+" ("+std::to_string(have)+"/"+std::to_string(n.count)+")``|left|\n";
        else out+="add_textbox|`2- "+name(n.id)+" (OK!) ``|left|\n";
    }
    out+="add_smalltext|`3 The upgraded item will be untradable``|left|\nadd_spacer|small|\n";
    if(has_items(inv,r)) out+="add_button|completecraft-"+std::to_string(r.result)+"|Complete the Ritual|noflags|0|0|\n";
    else out+="add_button|artifact_upgrade_return|I will get these items |noflags|0|0|\n";
    return out+footer;
}
// "completecraft-<id>" branch @006809eb (success) and @0068164c (fail).
inline std::string result_dialog(bool ok) {
    return std::string(header)+"add_textbox|`8"+(ok?"You've pleased me, clever one.":"You've displeased me!")
        +"``|left|\nadd_spacer|small|\n"+(ok?"end_dialog|completecraft_success|Return|\n":"end_dialog|completecraft_fail|Return|\n");
}
// "<prefix>-<id>" -> id, 0 when malformed (strtol semantics of the reference).
inline int button_id(const std::string& button,const std::string& prefix) {
    if(button.rfind(prefix,0)!=0 || button.size()<=prefix.size()+1) return 0;
    return std::atoi(button.c_str()+prefix.size()+1);
}

inline const std::pair<uint16_t,const char*> catalog_names[]={
    {altar,"Ancient Altar"},
    {5084,"Ancestral Lens of Riches"},{5180,"Ancestral Lens of Riches : Level 2"},{5182,"Ancestral Lens of Riches : Level 3"},
    {5184,"Ancestral Lens of Riches : Level 4"},{5186,"Ancestral Lens of Riches : Level 5"},{5188,"Ancestral Lens of Riches : Level 6"},
    {5080,"Ancestral Tesseract of Dimensions"},{5144,"Ancestral Tesseract of Dimensions : Level 2"},{5146,"Ancestral Tesseract of Dimensions : Level 3"},
    {5148,"Ancestral Tesseract of Dimensions : Level 4"},{5150,"Ancestral Tesseract of Dimensions : Level 5"},{5152,"Ancestral Tesseract of Dimensions : Level 6"},
    {5082,"Ancestral Seed of Life"},{5162,"Ancestral Seed of Life : Level 2"},{5164,"Ancestral Seed of Life : Level 3"},
    {5166,"Ancestral Seed of Life : Level 4"},{5168,"Ancestral Seed of Life : Level 5"},{5170,"Ancestral Seed of Life : Level 6"},
    {5078,"Ancestral Totem of Wisdom"},{5126,"Ancestral Totem of Wisdom : Level 2"},{5128,"Ancestral Totem of Wisdom : Level 3"},
    {5130,"Ancestral Totem of Wisdom : Level 4"},{5132,"Ancestral Totem of Wisdom : Level 5"},{5134,"Ancestral Totem of Wisdom : Level 6"},
    {7166,"Ancestral Orb of Time"},{7168,"Ancestral Orb of Time : Level 2"},{7170,"Ancestral Orb of Time : Level 3"},
    {7172,"Ancestral Orb of Time : Level 4"},{7174,"Ancestral Orb of Time : Level 5"},{9212,"Ancestral Orb of Time : Level 6"},
    {7186,"Crystallized Time"},
    {5202,"Soul Stone"},{5104,"Celestial Kaleidoscope"},{5204,"Plasma Globe"},{5106,"Harmonic Chimes"},
    {5070,"Crystallized Reality"},{5072,"Crystallized Wealth"},{5074,"Crystallized Brilliance"},{5076,"Crystallized Nature"},
    // Recipe-of-the-day ingredients, day 0..33 then the default branch.
    {872,"Chicken"},{866,"Cow"},{1044,"Buffalo"},{786,"Military Radio"},{1420,"Mannequin"},{970,"Silver Idol"},
    {260,"Golden Block"},{186,"Steel Block"},{780,"Biohazard Sign"},{298,"The Darkness"},{926,"Steel Table"},
    {688,"Skeleton"},{1002,"Fire Hydrant"},{982,"Achievement Block"},{598,"Dragon Gate"},{320,"Cannon"},
    {756,"Slot Machine"},{824,"Refrigerator"},{456,"Dice Block"},{480,"Victrola"},{784,"Tombstone"},
    {658,"Bulletin Board"},{1430,"Shop Sign"},{114,"Disco Ball"},{596,"Treasure Chest"},{334,"Art Wall"},
    {286,"Fireplace"},{1048,"Campfire"},{992,"Streetlamp"},{1046,"Rustic Fence"},{220,"Note Block"},
    {64,"Olde Timey Radio"},{666,"Granite Block"},{684,"Iron Bars"},{988,"Gargoyle"},
};

// Wrench on the Ancient Altar (OnRequestEditTile @00624d50, tile 0x13de).
inline bool tile_action(ENetPeer* peer,Session& s,uint32_t item,int x,int y) {
    if(item!=32 || x<0 || x>=100 || y<0 || y>=60 || room().game.foreground[size_t(y*100+x)]!=altar) return false;
    social::dialog(peer,main_dialog(s.inventory,all_recipes(side::wall_seconds()),side::item_name));
    return true;
}
// OnDialogReturn @0062ff30 -> RequestArtificatUpgradePage @00680670.
inline bool handle_text(ENetPeer* peer,Session& s,const std::string& which,const std::map<std::string,std::string>& f) {
    if(which!="artifact_upgrade") return false;
    const auto button=field(f,"buttonClicked");
    const auto& list=all_recipes(side::wall_seconds());
    if(button.rfind("upgrade",0)==0) {
        if(const auto* r=find(list,button_id(button,"upgrade"))) social::dialog(peer,upgrade_page(s.inventory,*r,side::item_name));
        return true;
    }
    if(button.rfind("completecraft",0)==0) {
        const auto* r=find(list,button_id(button,"completecraft"));
        if(!r) return true;
        const uint16_t previous=r->needs.empty()?0:r->needs[0].id;
        const bool ok=craft(s.inventory,*r);
        social::dialog(peer,result_dialog(ok));
        if(!ok) return true;
        log("[track] [ARTIFACT_UPGRADE] "+side::item_name(r->result));
        // The upgraded artifact replaces the equipped previous level
        // (GameClient::ToggleArtifact when both are type 107 and the old one
        // is worn).
        if(side::item_action(previous)==artifact_type && side::item_action(r->result)==artifact_type)
            for(auto& worn:s.clothing) if(worn==previous) worn=r->result;
        side::send_inventory(peer,s);
        for(auto& player:room().players) social::appearance(player.first,s);
        return true;
    }
    return true; // artifact_upgrade_return and Return: nothing further (reference returns 0).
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
    auto check=[](bool ok,const char* what) { if(!ok) test_failed(std::string("artifacts self-test: ")+what); };
    const Namer name=[](uint16_t id) { return "#"+std::to_string(id); };
    // Rotation: GetCurrentDay.
    check(day_index(0)==0 && day_index(86399)==0 && day_index(86400)==1,"day boundaries");
    check(day_index(int64_t(86400)*34)==0 && day_index(int64_t(86400)*35+5)==1,"34-day rotation");
    check(of_the_day(0).id==872 && of_the_day(33).id==684 && of_the_day(34).id==988,"recipe of the day table");
    // Init: 16 recipes and the 9 newer ones, previous level first, daily ingredient last.
    const auto list=build(4);
    check(list.size()==25 && list[0].result==5180 && list[15].result==5132,"recipe count and order");
    for(const auto& r:list) {
        check(r.needs.size()==5 && r.needs[4].id==1420 && r.needs[4].count==5,"daily ingredient appended");
        const int f=family_of(r.result);
        check(f>=0 && family_of(r.needs[0].id)==f && r.needs[1].id==5202,"previous level and soul stone");
    }
    // GetRecipeFromResultId and ResetOrNot.
    check(find(list,5186) && find(list,5186)->needs[2].id==5104 && find(list,5186)->needs[2].count==3,"lookup lens level 5");
    check(!find(list,0) && !find(list,5084) && !find(list,7166),"no recipe for a base artifact");
    for(const auto& f:families) for(int i=1;i<6;++i)
        check(find(list,f[i]) && find(list,f[i])->needs[0].id==f[i-1],"every level grows from the one below");
    db()={};
    check(all_recipes(86400*7)[3].needs[4].id==186 && db().day==7,"cache built for day 7");
    check(all_recipes(86400*8)[3].needs[4].id==780 && db().day==8,"cache rebuilt next day");
    db()={};
    // HasItemsForCrafting / CraftItem transaction.
    const auto& r=*find(list,5162);
    gameplay::Inventory inv;
    inv.add(5082,1); inv.add(5202,1); inv.add(5106,1); inv.add(5076,1); inv.add(1420,4);
    check(!has_items(inv,r) && !craft(inv,r) && inv.quantity(5082)==1,"missing daily ingredient refuses");
    check(upgrade_page(inv,r,name).find("`8- Don't blink. (4/5)``")!=std::string::npos,"missing line shows have/need");
    check(upgrade_page(inv,r,name).find("add_button|artifact_upgrade_return")!=std::string::npos,"return button when short");
    inv.add(1420,2);
    check(upgrade_page(inv,r,name).find("add_button|completecraft-5162|Complete the Ritual")!=std::string::npos,"ritual button");
    check(upgrade_page(inv,r,name).find("`2- #5202 (OK!) ``|left|")!=std::string::npos,"held ingredient by name");
    check(craft(inv,r) && inv.quantity(5162)==1 && !inv.quantity(5082) && !inv.quantity(5202) && inv.quantity(1420)==1,"craft takes and gives");
    // Goddess dialog states.
    gameplay::Inventory none;
    check(main_dialog(none,list,name).find("don't seem to have any ancient relics")!=std::string::npos,"no relic text");
    check(main_dialog(inv,list,name).find("upgrade-5164|Upgrade to #5164")!=std::string::npos,"offers next level");
    gameplay::Inventory base; base.add(5082,1); base.add(5164,1);
    check(already_done(base,5162) && !already_done(base,5164),"already done only for level 2");
    const auto blocked=main_dialog(base,list,name);
    check(blocked.find("upgrade-5162")==std::string::npos && blocked.find("You can only upgrade one of each")!=std::string::npos,"base blocked after upgrade");
    gameplay::Inventory top; top.add(5186,1);
    check(main_dialog(top,list,name).find("upgrade-5188|Upgrade to #5188")!=std::string::npos,"level 5 is not the top");
    top={}; top.add(5188,1);
    check(main_dialog(top,list,name).find("already at the maximum level")!=std::string::npos,"maximum level text");
    check(button_id("upgrade-5180","upgrade")==5180 && button_id("upgrade","upgrade")==0,"button ids");
    check(result_dialog(true).find("completecraft_success")!=std::string::npos && result_dialog(false).find("displeased")!=std::string::npos,"result dialogs");
}
} // namespace artifacts
