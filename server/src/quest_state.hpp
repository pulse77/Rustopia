// SPDX-License-Identifier: MIT
#pragma once
#include <array>
#include <cstdint>

// Per-player state of Crazy Jim's Daily, Epic and Biweekly (Soul) quests
// (quests.hpp). Saved with the player by player_store.hpp (version 5).
// Historical storage: extra stats 0x85 (epic bits), 0x8f (biweekly period),
// 0x94-0x96 (biweekly slots: goal index | progress << 13) and the settings
// bits 0x100000 (daily quest done) and 0x2000000 (biweekly reward taken).
struct QuestState {
    uint32_t epic=0;                    // extra stat 0x85: bit n-1 = Epic Quest n done
    int64_t daily_done_day=-1;          // settings bit 0x100000, cleared by the daily maintenance
    int32_t weekly_period=0;            // extra stat 0x8f
    std::array<uint32_t,3> weekly{};    // extra stats 0x94-0x96
    bool weekly_done=false;             // settings bit 0x2000000
    // Version 7: legendary_quests.hpp.
    uint32_t legendary=0;               // extra stat 0x6c: (quest+1)*20 + step, 0 = no quest
    uint32_t legendary_progress=0;      // extra stat 0x6d
    uint32_t ring_step=0;               // extra stat 0x6f: task*100 + finished steps
    uint32_t ring_goal=0;               // extra stat 0x70: item*20000 + amount, 0 = no quest
    uint32_t ring_progress=0;           // extra stat 0x71
    bool legend=false;                  // settings bit 0x80000: the Legendary Title
};
