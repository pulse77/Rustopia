// SPDX-License-Identifier: MIT
// Item effects of the data-driven system: the item_effect / effect_flag lines of the
// historical item_definitions data (ItemInfoManager::Load @0077b450), checked by name
// against the installed catalog. Field meanings follow ItemEffectInfo.
#pragma once
#include "playmods.hpp"
namespace item_effects {
struct Effect {
    uint16_t item; const char* item_name;
    playmods::Mod mod;                       // state part, summed like a play mod (GetActiveEffects @004c4e80)
    int xp, xp_chance, block, block_chance, grow, grow_chance, gem, gem_chance; // GetModWithChance @004c6110
    int provider=0;                          // percent of a provider's time already done when it starts over
};
constexpr uint32_t none=0xffffffff;
// Mod ids from 1000 are local: the reference keys effects by name.
inline constexpr Effect table[]={
    {5020,"Prismatic Aura",{1000,"Prismatic Aura",0,2,0,0,0,0,0,0,0,0,0,5,none,"","Shiny rainbow fashion star growtopian!","Aw. Back to your usual, dull self."},0,0,0,0,0,0,0,0},
    {5322,"Zephyr Helm",{1001,"Zephyr Helm",0,2,0,0,0,0,0,0,0,0,0,5,none,"","Ha! You have a helm fit for a king!","You don't like to be the king?"},0,0,0,0,0,0,0,0},
    {5088,"Ghastly Robe",{1002,"Ghastly Robe",0,0,0,0,0,0,0,0,0,58,0,5,none,"","Whoooaaaa! You're a scary ghooooost! Boo!","You are back among the living."},0,0,0,0,0,0,0,0},
    {5206,"Cloak of Falling Waters",{1003,"Cloak of Falling Waters",0,0,0,0,0,300,0,1,0,79,0,5,none,"","Your back is a raging rapid!","You are a lot more dry, and a lot less cool."},0,0,0,0,0,0,0,0},
    {5264,"Neon Nerves",{1004,"Neon Nerves",0,0,60,0,0,0,0,0,0,0,0,5,none,"","Let the dazzling commence!","I'm all dazzled out!"},0,0,0,0,0,0,0,0},
    {5276,"Celestial Lance",{1005,"Celestial Lance",0,0,0,0,0,0,0,0,0,47,0,5,none,"","You're a demon slayer!","Seriously? Are you joking? You're totally joking!"},0,0,0,0,0,0,0,0},
    {5424,"Winter Frost Bow",{1006,"Winter Frost Bow",0,0,0,0,0,0,1,1,0,4,0,5,none,"","That is one cool looking bow, man!","You are no longer cool!"},0,0,0,0,0,0,0,0},
#define GT_XP(item,name,id,chance) {item,name,{id,"Extra XP... ",0,0,0,0,0,0,0,0,0,0,0,5,none,"","Effortless XP... ","Aw, no more bonus XP."},100,chance,0,0,0,0,0,0}
    GT_XP(5078,"Ancestral Totem of Wisdom",1010,5),GT_XP(5126,"Ancestral Totem of Wisdom : Level 2",1011,6),
    GT_XP(5128,"Ancestral Totem of Wisdom : Level 3",1012,7),GT_XP(5130,"Ancestral Totem of Wisdom : Level 4",1013,8),
    GT_XP(5132,"Ancestral Totem of Wisdom : Level 5",1014,9),
    // Level 6 is newer than the reference; its number is from the Growtopia wiki, not checked live.
    GT_XP(5134,"Ancestral Totem of Wisdom : Level 6",1015,10),
#undef GT_XP
#define GT_BLOCK(item,name,id,chance) {item,name,{id,"Extra Blocks... ",0,0,0,0,0,0,0,0,0,0,0,5,none,"","Effortless Blocks... ","Aw, no more bonus blocks."},0,0,1,chance,0,0,0,0}
    GT_BLOCK(5080,"Ancestral Tesseract of Dimensions",1020,5),GT_BLOCK(5144,"Ancestral Tesseract of Dimensions : Level 2",1021,6),
    GT_BLOCK(5146,"Ancestral Tesseract of Dimensions : Level 3",1022,7),GT_BLOCK(5148,"Ancestral Tesseract of Dimensions : Level 4",1023,8),
    GT_BLOCK(5150,"Ancestral Tesseract of Dimensions : Level 5",1024,9),
    // Level 6 is newer than the reference; its number is from the Growtopia wiki, not checked live.
    GT_BLOCK(5152,"Ancestral Tesseract of Dimensions : Level 6",1025,10),
#undef GT_BLOCK
#define GT_GROW(item,name,id,percent) {item,name,{id,"Reduced Growtime... ",0,0,0,0,0,0,0,0,0,0,0,5,none,"","Effortless Growth... ","Aw, no more extra growth."},0,0,0,0,percent,100,0,0}
    GT_GROW(5082,"Ancestral Seed of Life",1030,1),GT_GROW(5162,"Ancestral Seed of Life : Level 2",1031,2),
    GT_GROW(5164,"Ancestral Seed of Life : Level 3",1032,3),GT_GROW(5166,"Ancestral Seed of Life : Level 4",1033,4),
    GT_GROW(5168,"Ancestral Seed of Life : Level 5",1034,5),
    // Level 6 is newer than the reference; its number is from the Growtopia wiki, not checked live.
    GT_GROW(5170,"Ancestral Seed of Life : Level 6",1035,12),
#undef GT_GROW
#define GT_GEMS(item,name,id,chance) {item,name,{id,"Extra Gems... ",0,0,0,0,0,0,0,0,0,0,0,5,none,"","Effortless Wealth... ","Aw, no more bonus gems."},0,0,0,0,0,0,100,chance}
    GT_GEMS(5084,"Ancestral Lens of Riches",1040,5),GT_GEMS(5180,"Ancestral Lens of Riches : Level 2",1041,6),
    GT_GEMS(5182,"Ancestral Lens of Riches : Level 3",1042,7),GT_GEMS(5184,"Ancestral Lens of Riches : Level 4",1043,8),
    GT_GEMS(5186,"Ancestral Lens of Riches : Level 5",1044,9),
    // Level 6 is newer than the reference; its number is from the Growtopia wiki, not checked live.
    GT_GEMS(5188,"Ancestral Lens of Riches : Level 6",1045,10),
#undef GT_GEMS
// The Orb of Time is newer than the reference: numbers from the Growtopia wiki, texts ours.
#define GT_PROVIDER(item,name,id,percent) {item,name,{id,"Faster Providers... ",0,0,0,0,0,0,0,0,0,0,0,5,none,"","Effortless Time... ","Aw, no more faster providers."},0,0,0,0,0,0,0,0,percent}
    GT_PROVIDER(7166,"Ancestral Orb of Time",1050,1),GT_PROVIDER(7168,"Ancestral Orb of Time : Level 2",1051,2),
    GT_PROVIDER(7170,"Ancestral Orb of Time : Level 3",1052,3),GT_PROVIDER(7172,"Ancestral Orb of Time : Level 4",1053,4),
    GT_PROVIDER(7174,"Ancestral Orb of Time : Level 5",1054,5),GT_PROVIDER(9212,"Ancestral Orb of Time : Level 6",1055,6),
#undef GT_PROVIDER
};
inline const Effect* find(uint16_t item) {
    if(item) for(const auto& e:table) if(e.item==item) return &e;
    return nullptr;
}
}
