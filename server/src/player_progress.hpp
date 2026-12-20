// SPDX-License-Identifier: MIT
#pragma once
#include <array>
#include <cstdint>

// Per-player state of the historical server's PlayModManager, AchievementManager
// and DailyBonus systems (docs/research/server-parity/playmods-store.md 1, 6, 7).
// Kept in memory on the session; only backpack slots are persisted.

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
    unsigned awesomeness=0;            // Life Goals are not implemented, so this stays 0
};
