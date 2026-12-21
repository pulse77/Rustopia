// SPDX-License-Identifier: MIT
#pragma once
#include <array>
#include <cstdint>
#include <map>
#include <string>
#include "quest_state.hpp"

// Per-player state of the historical server's PlayModManager, AchievementManager
// and DailyBonus systems (docs/research/server-parity/playmods-store.md 1, 6, 7).
// Saved with the player by player_store.hpp (version 4).

// PlayModManager slot (0x20 bytes at this+0x10): type, granting item, start
// time and duration in seconds. Clothing mods are derived from worn items and
// are not stored here; they still count against the 12 slots.
struct TimedMod {
    uint16_t mod=0, item=0;
    uint64_t start_ms=0;
    uint32_t duration=0;
};
struct PlayerProgress {
    std::array<TimedMod,12> mods{};
    uint64_t mods_ticked=0;            // PlayModManager::Update runs once per second
    std::array<int32_t,100> achievements{}; // progress, or -2 once earned
    uint32_t daily_bits=0;             // extra stat 0x8a
    int64_t daily_day=-1;              // day the bits belong to
    uint64_t gems_today=0;             // gems earned today (Gem Bonus)
    uint64_t gems_spent=0;             // store spending, achievement event 4
    unsigned awesomeness=0;            // extra stat 0x86 low 7 bits (ModAwesomeness @008823d0, cap 100)
    std::array<uint32_t,3> goals{};    // extra stats 0x87-0x89: goal index | progress << 13
    int64_t goals_day=-1;              // day LoadUpCrazyJimGoalsForPlayer last ran
    uint32_t hair=0;                   // extra stat 0x82: hair colour 0xBBGGRRAA (0 = never dyed)
    uint16_t artifact=0;               // equipped artifact (AchievementManager current artifact, version 6)
    std::map<uint16_t,int32_t> stats; // other extra stats by their old id, from 1000 our own (seasonal_holidays.hpp Stat, version 8)
    std::array<std::string,2> pet_names; // names of the two pets on the Battle Leash (version 9)
    QuestState quests;                 // Daily, Epic and Biweekly quests (version 5)
};
