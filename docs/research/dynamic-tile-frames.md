# Dynamic foreground frames

## Evidence and call order

The local Ghidra project GrowtopiaReversal-v2.994 contains the supplied Windows Growtopia.exe (SHA256 924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df). The local decompilations are under docs/evidence/tile-prompts, excluded from publication. Android libgrowtopia.so has named DrawTiles at 00a6debc and DrawTile at 00a61d10. Those names guide identification. The branches below come from Windows.

* 1402ae2d8 iterates the visible tiles. 1402aed48 calls 1402bd8e4 for an atlas index (lines 557 and 657 of 1402aed48.c). It also handles orientation, tint and additional draws. Keeping [vending overlays](tile-prompts.md) separate avoids animating the stock icon as part of the machine casing.
* 1402bd8e4 selects frames from topology, action and common visual effects. Rust keeps [connected variants](tile-connections.md) in world_frame and composes timed_world_frame over them. A horizontal carry uses the loaded atlas width. The clock is the existing session visual time in milliseconds, truncated to 32 bits. Native clock origin and pauses have not been matched.
* 1402aed48 lines 701–705 and 1303 use tile bit 0x20 with item flags bit zero or IDs 3586 and 4700. ItemInfo+0x72 is the flags word in 1402753f4. Modern Heart Monitor flags are 541, so the generic check includes the old special case. Rust limits mirroring to foreground.

## Resolver branches

Offsets are relative to the connected frame. Active means tile flags & 0x40. Phase is the low bit of elapsed milliseconds divided by ItemInfo+0x10c (word 0x43, serialized as audio_volume). Zero intervals hold the base frame for interval-driven effects. This field has other meanings for other actions.

| Windows branch in 1402bd8e4.c | Rust behavior |
| --- | --- |
| 12 and 27, lines 787–799 and 853–879 | Active frames alternate +2 and +1. Torch uses 100 ms, Punch Jammer 150 ms. Item 4380 has a separate 800 ms cycle with transitions at 75, 175 and 250 ms. |
| 21, lines 802–811 | Free-running phase even when inactive. |
| 31 and 32, 1402bec71 | Opening moves one column or a row for texture types 3 and 7. Effect 4 adds phase here and again in the common pass. Adventure state overrides remain unresolved. |
| 33, 47, 48, 75, 1402beb31 | Active advances one cell. |
| 36, lines 942–947 | Use the settled extra 8 face. Rust bounds the index to six cells. Rolling timers are separate. |
| 46, lines 990–1002 | Two banks of two frames. Both tick every 500 ms. |
| 92, 94, 95, lines 631–685 | Four 200 ms frames, idle phase then fixed +2, or active 200 ms alternation respectively. |
| Common pass, 1402bf764 | Effect 42 advances when active. Effects 4 and 10 skip actions 11 and 39. Types 3, 4 and 7–9 move one row, type 5 moves two rows, others one column. |

## Validation scope

The local offline database at %LOCALAPPDATA%/Growtopia/cache/items.dat is v27 with 16,606 records, SHA256 672786329EBEEE823C8086B0742809AB852C8DB7547015BC33064A279ABD697B. Run cargo test installed_dynamic_frames -- --ignored from client to regenerate target/dynamic-frames.png using the installed art. Columns sample inactive then active at time zero and one step. Rows show Torch, Punch Jammer, Heart Monitor, Dragon Gate, Evil Bricks, Steel Wolf, Valhowla Treasure, Chemsynth Processor, Candy Cane Fence, Giant Candle, Marquee Block and Venus Guytrap.

This is a Rust rendering check against modern artwork. It does not establish live 5.62 timing or state parity. Background animation, provider readiness, transient dice rolls, particle emitters, proximity audio and player-specific adventure switches need separate observations. Compare the same tiles and state transitions in a matched 5.62 runtime before claiming parity.

## Confirmed hits and passage frames

The live session logs show two punch requests against Signal Jammer 226 at (43,21) and repeated punches against Treasure Chest 596 at (7,41) and (15,43). Earlier logging only showed requests for these hits. The screenshot confirms the server changed jammer status. It cannot establish the incoming packet sequence. The client now logs special tile state after subtype 8.

Ghidra Android 2.994 Tile::ApplyDamage at 0093c8d4 increments the crack counter and separately flips flags bit 0x40. The same routine handles actions 12 and 122, 31 and 32, 39 and 45 with exclusions and first-hit constraints. IsAdventureItem at 00b9b3a4 excludes collectible adventure items. Windows 2.994 static assembly at 14028fdb4, 14028fdba and 14028fe71 confirms the mask and action checks in 14028fcd8. The current Ghidra Windows program is 5.62, so these older addresses were checked with objdump against the supplied 2.994 executable. The Rust receiver applies this transition once per damage message, regardless of increment size. Map and single tile updates still replace flags. Clicking or submitting an edit alone never flips a switch.

Android ProcessSpecialTilesWereTouching at 00a9e8fc gathers overlapping tiles. Windows 1402bd8e4 lines 368–421 consume a contact flag and select the next frame for collision classes 3, 6 and 11. Windows assembly 1402be205 loads 200 ms before calling 140292ab0, which stores tick plus interval at tile+0x3c. Rust approximates the contact flag with visible avatar bounds and keeps deadlines per world and foreground. This is independent of permissions. Ordinary action 2 destination doors have collision 0. In the installed database Door 12 at (14,1) has Rock 10 at (15,1), so blindly advancing this family would be incorrect. A separate destination-door effect, special adventure variants, sound, and exact 5.62 contact timing remain unverified.

The local Android exports are in docs/evidence/tile-prompts. Run cargo test installed_switch_sequence -- --ignored from client for target/switches.png. Columns show initial, first hit and second hit for Treasure Chest, Refrigerator, Signal Jammer, Punch Jammer and Dragon Gate. Hidden Door uses outside, overlap and departure. This uses synthetic incoming payloads and the installed modern database. It does not establish live packet ordering or closed chest object visibility.

## 5.62 machine states (2026-12-17)

Locks, weather machines, providers, ovens, chemsynth tanks, catalog frame lists, the v19 second look and
the other machine looks were added from the 5.62 resolver `140a64df8`/`140a657b0`. The list of rules,
what each needs from the tile extra and what stays unresolved is in [action gaps](action-gaps.md).
