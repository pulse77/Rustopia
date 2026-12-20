# 5.43 audit: world data, tiles, tile extras, item metadata, dropped items

Scope: `client/src/world.rs`, `client/src/modern_extra.rs`, `client/src/items.rs`,
`client/src/dropped_items.rs`, the object packet handler `client/src/interaction.rs:332`
and the callers in `client/src/network/session.rs` (lines 835, 983, 1013, 1046).
Reference: decompiled Windows x64 **5.43** with PDB names (`references/growtopia-5.43-usable/`).
The project target is **5.63**. A 5.43/Rust difference may be a 5.43->5.63 change, not a Rust bug.
This was a static read only. No game, server, Ghidra or runtime was used.

Reference paths below are relative to `references/growtopia-5.43-usable/code/game/`.
"net" means the client-side network read path: `param_3 == false` (read) and `param_5 == true` (network) in
`Tile::Serialize` / `TileExtra::Serialize` / `ItemInfo::Serialize`.

## 1. Summary

I compared the Rust world-map, tile-record, tile-extra, item-catalog and dropped-object code with the 5.43
originals. The **byte layouts match closely**. Every tile-extra kind from 1 to 82 that Rust reads from the network
has the same field sizes and gates as the network branch of `TileExtra::Serialize`. That includes the item-type
gates on sub-records (49, 72, 88, 109, 111, 125, 133) and the 5712/10044 char-flag rule. The world header,
tile record, object table, weather trailer, guild trailer, starship trailer and component (CBOR) framing also
line up. Item records v1..v24 match `ItemInfo::Serialize` field for field, apart from v19..v23 naming and gating
(see below).

The real gaps are elsewhere:

- **(a) Wrong constants.** The world-lock ID list is incomplete: 11 of the 23 5.43 IDs are missing. The pickup-box
  "no frame" list has 615 where 5.43 has 611, and it lacks 12250 and the per-item `dontDrawFrame` flag.
- **(b) Missing load-time side effects** of `Tile::Set` / `WorldTileMap::Serialize`. Lock tiles keep paint
  flags `0xe000`, the fire count is never kept, and darkened backgrounds are not marked.
- **(c) Robustness policy.** 5.43 clamps bad item IDs to 0 or 2 and continues. Rust rejects the whole world.
- **(d) Missing semantics.** Rust has no guild-key branch, no non-tree growth clocks, no bloom-progress special
  cases, no container-hidden objects, no semantic splice-ingredient field, and no chance-based sprite replacement.

**Counts (52 compared items):** Match 34 · Partial 12 · Mismatch 4 · Missing in Rust 1 row (plus 15 entries in
section 3) · Rust-only 6 (section 2, end of table).

## 2. Comparison table

| # | Rust item (file:line) | 5.43 counterpart (name, address, file:line) | Status | What differs | Priority |
|---|---|---|---|---|---|
| 1 | `World::parse_for_profile` header: u16 version, u32 flags, u16-len name (world.rs:547-557) | `World::LoadFromMem` 140d0bb50, Server/World.c:2240 | Match | Same order and widths. 5.43 accepts any version and only logs when it is >25 (`0x19 < m_version`). Rust accepts only 27/28 (modern) or 1..11 (legacy). The stricter check is acceptable. | Low |
| 2 | width, height, count; `count >= 0xfe02` rejected (world.rs:558-570) | `WorldTileMap::Serialize` 140d207e0, Server/WorldTileMap.c:5630 | Match | 5.43 aborts on `0xfe01 < count`, the same limit. 5.43 does **not** check `width*height == count`; Rust does (Rust-only strictness). | Low |
| 3 | 5 opaque `pre_tiles` bytes (world.rs:578-582) | same, net branch (`param_4`): u32 zero + u8 zero, WorldTileMap.c ~5690-5710 | Match | 5.43 writes zeros and skips them on read, so they carry no meaning in 5.43. | Low |
| 4 | `read_tile`: fg, bg, parent, flags, then a second parent u16 if `flags&2` (world.rs:711-719) | `Tile::Serialize` 140cced70, Server/Tile.c:8810 | Partial | Order and widths match, including the duplicate parent when `TILE_FLAG_HAS_PARENT`. **Out-of-catalog fg/bg:** 5.43 logs "Illegal item", sets the ID to 0 and continues (Tile.c ~8871-8885). Rust fails the whole map (world.rs:704-714). | Med |
| 5 | Tile load side effects (absent in `read_tile`/`parse_for_profile`) | `Tile::Serialize` calls `Tile::Set(this,id,visual,world,true)` per tile (Tile.c ~8905); `WorldTileMap::Serialize` post-steps (WorldTileMap.c:5761-5776) | Partial | Not done in Rust: (1) lock-type tiles get `m_flags &= ~0xe000` (painted RGB) on load (WorldTileMap.c:5770). Rust strips 0xe000 only in `apply_lock_for_profile`. (2) `m_firesLit` counts tiles with flag 0x1000 (`TILE_FLAG_ON_FIRE`). (3) `IsDarkened(bg)` sets `m_darkness`/`m_nextDark` to 1.0. (4) `Tile::Set` side effects such as `World::OnAddLock`, visuals and robots. (5) flag 0x4 triggers a seed-diary notification. (6) An extra whose type decodes as 0 is deleted and flag 1 cleared (Tile.c ~8925-8933). | Med |
| 6 | Component: u32 length + bytes when `has_component(fg)` (world.rs:690-696, 866-871) | `Tile::DeserializeExtraData` 140cc6180, Tile.c:1142; `TileExtraDataFactory::CreateData` 140c3d5e0, Common/TileExtraDataFactory.c:2; `IsShortRootBlock` 140c9a4f0, Server/ItemInfoManager.c:12772 | Match | Gate is `world version > 20` (`0x14 < param_6`, Tile.c ~8946), then a factory object exists, then `IsForServerOnly()==false` on net, then `GetRequiredMapVersion() <= version` (BattleCage 0x18, Roots 0x19). Client items: 3548, 14662, 14666, 15376, 15546 and roots 8624..8714 step 6. That is exactly Rust's set minus 16094, which is not in 5.43. Server-only (never on the wire): 12598 Offering Altar, 14668 Reception Desk. This agrees with the Rust comment. Length 0 means no data. Rust keeps the CBOR opaque; see Missing. | Low |
| 7 | Extra 1 Door: string + u8 (world.rs:724-729) | `TileExtra::Serialize` 140ce0760, Server/TileExtra.c:2037, case 0 (line 2233) | Match | Net read is `m_text` then `m_flags`. The offline form is 3 strings + u8. On the server write side, kinds 6/7/12/13 can be downgraded to kind 2, and kind 64 to kind 56 (TileExtra.c ~2196-2213). | Low |
| 8 | Extra 2 Sign: string + i32 (world.rs:730-735) | case 1 (TileExtra.c:2282) | Match | Text (or path-marker ID) then `m_ownerID`. | Low |
| 9 | Extra 3 Lock + 8-byte `modern_tail` (world.rs:742-762) | case 2 (TileExtra.c:2309) | Match | 5.43 names the tail fields: `m_playerMinEntryLevel` (v>11) and `m_sessionTimeLimit` (v>12). Rust should name them instead of calling them unknown. | Low |
| 10 | Extra 4 Tree: u32 growth + u8 fruit (world.rs:767-772) | case 3 (TileExtra.c:2330) | Match | — | — |
| 11 | Extra 9 Provider: u32, plus u32 for 5318 and 10656 (world.rs:763-766; modern_extra.rs:40) | case 8 (TileExtra.c:2347) | Match | 5.43 reads `m_otherData` for 0x14c6 always and for 0x29a0 only when version >16. Correct for v27/28. | Low |
| 12 | Extra 11 Heart Monitor: i32 + string (world.rs:736-741) | case 10 (TileExtra.c:2359) | Match | — | — |
| 13 | `modern_extra::consume` fixed-size kinds: 5,17,22,29,34,45,46,51,52,58,59,65,74,82 (=0); 8,16,66 (=1); 15,23,27,38-41,50,57,73,78,79 (=4); 10,18,26,30,60 (=5); 28 (=6); 24,53,80,81 (=8); 49 (=9); 72 (=12); 43,69,70 (=16); 19 (=18); 42 (=21) (modern_extra.rs:37-55) | cases 4..0x50 (TileExtra.c:2334-3223) | Match | Every size equals the 5.43 net branch. 5, 17, 46, 65 and 82 have no `case`. 34, 45, 51, 52, 58, 59 and 74 are offline-only, so net reads nothing. Kind 42 is u8 + 3 guild words (v>18) + 2 words (v>19). Kind 24 is m_timer + m_ownerID; growth and otherData are offline only. | Low |
| 14 | Text-bearing kinds 20,21,35,36,47,54,56,64,75; list kinds 25,32,44,55,67,68,77; robot 63 (modern_extra.rs:74-169) | cases 0x13,0x14,0x22,0x23,0x2e,0x35,0x37,0x3f,0x4a; 0x18,0x1f,0x2b,0x36,0x42,0x43,0x4c; 0x3e | Match | Same order. Kind 55 is otherData, count, list, growth, then i64 when v>13: 4+list+12 in Rust. Robot entries are i32 + bool + i32 + i32 + string, then timer + otherData. | Low |
| 15 | Kind 14 Mannequin: text, 5, 18 clothing, then 8 if action 49 and an item is 5712/10044 (modern_extra.rs:63-73) | case 0xd (TileExtra.c:2363); `NeedToStoreCharFlags` 140ce0690, TileExtra.c:1973; `Init` 140cdf6c0, TileExtra.c:1167 (MANNEQUIN=49 creates AvatarData) | Match | `NeedToStoreCharFlags` also needs world version >= 4. That is always true for modern maps. | Low |
| 16 | Kind 48 Portrait (modern_extra.rs:121-137) | case 0x2f (TileExtra.c:2715) | Match | Read order is name, otherData, timer, growth, skin u32, face (slot 4), hat (slot 0), hair (slot 7). Char flags follow for 5712/10044 (v>3, needs AvatarData so action 88). Then role-skin u32 (v>8), then text when `param_7>0x16` and hat==0x329e and AvatarData exists. Rust matches. | Low |
| 17 | Kinds 31 (action 72 → +16), 61 (109 → 35), 62 (111 → 14), 71 (125 → +10), 76 (133 → 3 forms) (modern_extra.rs:51-56, 89-95, 157-179) | cases 0x1e, 0x3c, 0x3d, 0x46, 0x4b; Init allocates Tamagotchi / Fishgotchi / ItemSucker / PVE_NPC for item types 72/109/111+125/133 | Match | Sizes check out. Fishgotchi is 4+1+1+4+6·4+1 = 35. Sucker is 4+4+1+1 plus 4 more on net = 14. PvE form is 25 dwords + count + count·8. | Low |
| 18 | Kind 37 (Battle Cage / `'$'`): `text, list, +4` (modern_extra.rs:116-120) | case 0x24 (TileExtra.c:2622) | Partial | 5.43 order is **name, count, growth u32, then count·4 list** (+id string offline when v>23). Rust reads count, then list, then 4. The total length is the same, so parsing is unaffected. Any future decoding of this body must use the 5.43 order. | Low |
| 19 | Unknown kind / kind 0 → hard error (modern_extra.rs:180-185, world.rs:805-808) | TileExtra.c:2216-2228 (logs "Bad type" when >0x52, no-op `default`); Tile.c ~8925 (type 0 → extra deleted, flag 1 cleared) | Mismatch | 5.43 treats kind 0 as "no extra". It still reads the guild/starship trailer, then clears `TILE_FLAG_HAS_EXTRA_DATA`. Rust rejects the map. For kinds >82 both sides desync; Rust's explicit error is the safer choice. | Low |
| 20 | Guild trailer: u8 flags (except 5814) + 4 words when flags2 & 0x200 (world.rs:822-855) | TileExtra.c:3235-3244 | Partial | Fields are `m_flags` (skipped for 0x16b6=5814), `m_guildID`, `m_guildEmblem`, `m_guildLevel`, `m_displayGuildEmblem`. 5.43 reads them after **any** extra kind. Rust errors for Tree/Provider/HeartMonitor guild items (world.rs:850-852). Rust's `fields[4]` should get these names. | Low |
| 21 | Data Starship Hull 6546: 28 bytes (world.rs:857-863) | TileExtra.c:3245-3257 (`else if` 0x1992, v>4) | Match | 6 dwords (sector, fuel, last update, space weather, star miles, growlactis), then `m_startopiaPostCount` (v>14). `m_AddressChangeTime` (i64) is offline only. Rust errors when the extra is not `Known`; 5.43 has no such constraint. | Low |
| 22 | Object table: 12 opaque bytes, count, last UID, 16-byte records (world.rs:587-616) | `World::LoadFromMem` (`iStack_68 += 0xc` on net, World.c ~2340); `WorldObjectMap::Serialize` 140d17d40, Server/WorldObjectMap.c:632; `WorldObject::Serialize` 140d16fb0, Server/WorldObject.c:115 | Partial | Layout matches: u16 item, f32 x, f32 y, u8 count, u8 flags, u32 id. Differences: (1) An item ID beyond the catalog becomes **2** in 5.43 (WorldObject.c ~165); Rust rejects the map. (2) 5.43's 300000 check uses the list size *before* reading, so it never limits a read. (3) Rust rejects modern UIDs that are 0, above the counter or duplicated (Rust-only). 5.43 renumbers objects 1..n only when not network (`!param_4`). | Med |
| 23 | Weather trailer: modern 16 bytes, base at +0, current at +4 (world.rs:617-643); legacy `WorldEnvironment` 4×u16 + u32 (world.rs:647-653) | `World::LoadFromMem` (v>2), World.c ~2350: `m_baseWeatherType` u16, `m_terraformType` u16, `m_currentWeatherType` u16, `m_unused2` u16, `m_unused3` u32 | Partial | The 12-byte 5.43 trailer matches the legacy struct and the modern base/current positions. Modern carries 4 more bytes (16), plus the 6-byte v28 tail, neither of which exists in 5.43. Rust does not expose `m_terraformType` (+2). The comment "second and third u16 pairs" (world.rs:635) is misleading: these are u16 #1 and #3 after the object table. | Med |
| 24 | `active_weather` (world.rs:47-49) | `World::GetActiveWeatherType` 140d0aaa0, World.c (line 1638 in source) | Match | current if nonzero, else base. | — |
| 25 | `is_world_lock` / `is_world_lock_for_profile` (world.rs:238-247) | `IsWorldLock` 140c9b5e0, Server/ItemInfoManager.c:13447 | **Mismatch** | 5.43 list (23 IDs): 242, 1796, 7188, 2408, 2950, 4428, 4802, 5260, 5814, 5980, 8470, 9640, **10410, 11072, 11550, 11586, 14296, 14536, 14538, 11902, 12654, 13200, 13636**. Rust has the first 11 plus 9640 (modern) and is missing the 11 in bold. On worlds locked by those, `world_lock` stays `None`, so `can_edit`/`solid_for` treat the world as unlocked. | **High** |
| 26 | World-lock tracking in `commit_tile` / `refresh_world_lock_for_profile` (world.rs:463-481) | `World::OnAddLock` 140d0c890, World.c ~3003; `World::OnRemoveLock` 140d0d740, World.c ~4035 | Partial | 5.43 sets `m_pWorldLockTile` whenever a world-lock **item** is set (`Tile::Set`); the last one wins. It clears only when that tile is removed. Rust also requires a `TileExtra::Lock` body. Last-wins order matches (`rposition`). | Low |
| 27 | `World::can_edit` (world.rs:489-510) | `Tile::PlayerHasAccessToEdit` 140cce180, Tile.c:8217 | Match | Same resolution order: own type-3 extra, parent index, world lock, else true. Out-of-range parent → false in 5.43, `Err` in Rust. A non-lock parent → 5.43 still calls `HasKeyToLock` on that extra; Rust returns `Err`. | Low |
| 28 | `TileExtra::permits_user` (world.rs:223-235) | `TileExtra::HasKeyToLock` 140cdf520, TileExtra.c:1077; `HasActualKeyToLock` 140cdf4e0, TileExtra.c:1047 | Partial | Public flag 0x80 on the lock tile, owner and access list all match. **Missing guild branch:** when `RT_SERVER_PROTOCOL > 0x23` and `m_guildID != 0` matches the local player's guild ID, lock `m_flags` bit 0x40 set means flag 0x80 or role CO_LEADER grants access. Bit 0x40 clear means 0x80 plus role ELDER..ELDER+1 grants it. The Rust comment says this is not modelled. | Med |
| 29 | `apply_lock_for_profile` (world.rs:391-444) | `WorldTileMap::ApplyLockFromGamePacket` 140d190c0, WorldTileMap.c:464; `RemoveAllTilesFromThisLock` 140d20430, :5488; `Tile::SetTileParent` 140ccffa0, Tile.c:9772 | Partial | The logic matches. Edges: (1) `SetTileParent(0)` *clears* flag 2. Rust always sets flag 2, which is wrong only for a lock at map index 0. (2) 5.43 tests `Tile::IsLock` by item type, not by extra kind. (3) A new `TileExtra` starts with `m_playerMinEntryLevel = 1` (TileExtra.c:93), but Rust writes a zero tail. (4) 5.43 ignores the whole packet if x/y fall outside the map. | Low |
| 30 | `TreeGrowth::fraction` (world.rs:257-264) | `Tile::GetFruitBloomProgressPercent` 140cc6fc0, Tile.c:1931 | Partial | Base formula matches (`growth / secondsToBloom`, 0 → 0.0001, clamp 1). Missing special cases: items 0xc80/0xc82 (3200/3202) use `GetEffectTimeMS` as the denominator; 0x29a0 (10656) uses `otherData / (t/60)`. | Med |
| 31 | `TreeGrowth::advance` / `set_elapsed` / `rebase` (world.rs:272-292) | `TileExtra::FinalizeGrowth` 140cded90, TileExtra.c:624; `SetGrowth` 140ce6020; `GetGrowth` 140cdf320 | Match | Same algorithm: whole seconds, timer kept with remainder, finalize before set. See Missing for the other growth kinds. | — |
| 32 | `Tile::egg_size` (kind 15) (world.rs:126-132) | case 0xe; FinalizeGrowth skip mask `0x801128100104c000` | Match | The mask excludes kinds 14, 15, 18, 24, 36, 43, 45, 48, 52, 63 from time growth, so the raw count is correct. | — |
| 33 | `Tile::vending` / `vending_price` (world.rs:134-142; modern_extra.rs:256-261) | case 0x17 (TileExtra.c:2507) | Match | word0 = `m_timer` (item), word1 = `m_ownerID` (price). The server writes item 0 when the price is negative and stock < -price. Tile flag 0x200 = `TILE_FLAG_FG_ALT_MODE`, flag 0x40 = `TILE_FLAG_IS_ON`. Offline, these come from growth/otherData. | Low |
| 34 | `displayed_items`, `outfit`, `item_label` (modern_extra.rs:193-255) | cases 0x16, 0x17, 0x22, 0x2a, 0x2e, 0x44, 0x3d, 0xd, 0x12 | Match | The offsets match 5.43 fields: 47 → `m_otherData` before the trailing u8; 69 → bytes 8..12 = `m_otherData`; 23 → `m_ownerID`; 35 → `m_otherData`; 43 → 4 words; 62 → `m_suckedItem`, label count at 4..8, limit at 10..14 (`GetMaxSuckerItemCount`). | Low |
| 35 | `struct WorldObject` (world.rs:295-305) | types.h:168294 `WorldObject` (pos 0x8, item 0x10, count 0x12, flags 0x13, id 0x14, timeCreated 0x18, timeTouched 0x1c) | Match | `spawned_at`/`picked_at` correspond to `m_timeCreated`/`m_timeTouched`. | — |
| 36 | `interaction::object_change` (interaction.rs:332-397) | `WorldObjectMap::HandlePacket` 140d17a90, WorldObjectMap.c:465; `GameUpdatePacket` types.h:76414 | Match | -1 adds an object: count = `(u8)(int)m_rotation` (+0x10), item = `m_parm1` (+0x14), pos at +0x18, flags at +1, UID from the incremented counter, timeCreated = now. -3 modifies the object whose ID is `m_enemyPlayerID` (+8) and keeps the clocks. Any other value removes the object whose ID is `m_parm1`. Rust's range checks (count 1..255, inside the world, 65000 cap, duplicate UID) are Rust-only. | Low |
| 37 | `dropped_items::scale` (dropped_items.rs:37-53) | `WorldObject::GetScaleEffect` 140d16e10, WorldObject.c:44 | Match | Spawn growth `((now-created)/630)^2` up to 630 ms. Touched: flag 1 off → 0.995; on → 1-t/1 s; reset after >3000 ms. Edge: 5.43 returns 1.0 at the reset even if spawn growth is still running; Rust falls through to spawn growth until `expire_pickups` runs. | Low |
| 38 | `expire_pickups` (dropped_items.rs:14-24) | same function (clears flag bit 1 and `m_timeTouched`) | Match | — | — |
| 39 | `bob` and draw offsets (8,8)/(4,12) (dropped_items.rs:27-33, 86) | `WorldRenderer::DrawObjects` 140ac5860, WorldRenderer.c:6806-src; `DrawObjectShadows` 140ac5660 | Match | Period `(id*10)%600+1000`, phase `tick+id*10`, `SinToZeroToOneRange*3`. Shadow alpha 0x80. | — |
| 40 | `box_frame` (dropped_items.rs:56-65) | `GetPickupBoxFrameFromItemInfo` 140aa3830, ItemRendering.c:144 | Match | LOCK 6, CONSUMABLE 5, BACKGROUND/BACKGD_SFX_EXTRA_FRAME/BACK_BOOMBOX/MUSICNOTE 1, SEED 3, CLOTHES 8. | — |
| 41 | Pickup-box exclusion list `112\|615\|1626\|5996\|2034\|2036\|4455\|4490` (dropped_items.rs:157) | `DontDrawFrame` 140c8f1e0, Server/ItemInfoManager.c:4653 | **Mismatch** | 5.43: `dontDrawFrame` item flag, **or** ID in {0x70=112, **0x263=611**, 0x65a=1626, 0x176c=5996, 0x7f2=2034, 0x7f4=2036, 0x1167=4455, 0x118a=4490, **0x2fda=12250**}. Rust has 615 instead of 611, lacks 12250, and ignores the per-item `dontDrawFrame` flag (set from item config, ItemInfoManager.c:14971). Rust already uses 0x263 correctly for the seed exception (dropped_items.rs:99). | Med |
| 42 | Hidden objects inside closed containers (absent in `draw`) | `WorldRenderer::DrawObject` 140ac3510, WorldRenderer.c:5338 (first block) | **Missing** | 5.43 skips an object whose centre tile has `m_collisionType == TILE_COLLISION_IF_OFF`, flag 0x40 off, and fg type in mask `0x8900000000` = CHEST(32), PINATA(35), LAB(39). | Med |
| 43 | Item prefix: id, flags u16, type u8, material u8, encrypted name, texture, hash, visual effect, cook, frameX/Y, image storage, layer, collision, hp, secondsToHeal, body part, rarity, maxCanHold, extra string, checksum, effectTimeMS, 3/4 pet strings (v4/v5), grow info 4×u8 + 2×u32 (items.rs:151-202) | `ItemInfo::Serialize` 140ca4c60, Server/ItemInfo.c:447 | Match | Same order and widths. Rust names map as `action`=`m_type`, `texture_type`=`m_imageStorage`, `stripey_wallpaper`=`m_layer`, `break_hits`=`m_hp`, `reset_time`=`m_secondsToHeal`, `clothing_type`=`m_bodyPart`, `audio_volume`=`m_effectTimeMS`, `auxiliary_strings`=`m_petName[0..3]`. | Low |
| 44 | `ingredients: [u16;2]` read before `grow_time` (items.rs:203) | net branch writes **two zero u16s** (ItemInfo.c ~700-712); real `m_growInfo.m_seed[0..1]` come at v>22 (ItemInfo.c:1264) | Partial | On the wire this Rust field is always 0 in 5.43. The real splice pair is the v23 4-byte block that Rust discards (items.rs:270-272). | Med |
| 45 | v19 block → `second_look` (enabled u8, cells u32, skip 4) (items.rs:257-263) | v>18: `m_RandomSpriteReplacement {bool mShouldReplace; int mPosMod; float mChance}` (ItemInfo.c:1218) | Partial | Same bytes. 5.43 semantics are a *random* replacement with probability `mChance`; Rust ignores the chance and treats the block as a fixed second look. Needs a 5.63 check of how the renderer uses it. | Med |
| 46 | v20/v21: Rust skips 2 bytes only at v>=21 (items.rs:264-266) | v>19: `m_hideAvatarPartsFlag` u8 (ItemInfo.c:1241); v>20: `IsTransform` u8 (:1251) | **Mismatch** | Rust misparses a v20 catalog by 1 byte per record; v21+ totals agree. Both fields have names and should be read (hide-avatar-parts matters for clothing rendering). | Low (v27 only) / Med (semantics) |
| 47 | v12..v18, v22..v24 (items.rs:235-256, 267-273) | ItemInfo.c:1100-1290 | Match | v12 `m_numExtraSlots` + 9 slot bytes; v13 `m_lightsourceRange`; v14 `m_originalVersionItemID`; v15 chair info (1+8+8+8) + `armSpritePath`; v16 `configName` (Rust `item_renderer`); v17 `otherPlayerHitParticle`; v18 `configFileChecksum`; v22 `m_description`; v23 seed pair; v24 `mSlipType` (Rust `traction`). | Low |
| 48 | Name XOR with `"PBG892FXX982ABC*"` from `(id+i)%16`, v>=3 (items.rs:162-170) | `MemorySerializeStringEncrypted` 1412949d0, util/ResourceUtils.c:1261 | Match | — | — |
| 49 | `items::hash` (items.rs:348-352) | `HashString` 14128bb10, util/MiscUtils.c:3702 | Match | Seed 0x55555555, `h*32 + (h>>27) + byte`. | — |
| 50 | `is_guild_item` = v9 word0 & 0x200 (world.rs:682-688) | `ItemInfo::GetFlag2` 140cdf310; `ITEM_INFO_GUILD_ITEM = 512` (types.h:14950) | Match | v9 word0 is `m_flags2`; words 1..15 are `m_clientdata[0..14]`. v10 is `m_TileRange`/`m_PileSize`; v11 `m_CustomizedPunchInfoStr`; v7 `m_renderFx` + `m_animFrames`; v8 `m_secondaryTexture`, `m_animFrames2`, `m_layer2Coords`. | Low |
| 51 | `TileDamage::crack_frame` / `expire` (world.rs:150-166) | `Tile::GetHealthPercent` 140cc7950, Tile.c:2441 | Match | `1 - m_damage / m_hp` of fg, or bg if fg==0; expires when `m_lastDamageTimer < now`. Rust's clamp and the durability==0 guard are Rust-only. Whether callers pass the bg hp when fg==0 was not checked. | Low |
| 52 | `ItemDatabase::parse` limits: version 1..=26/27, count ≤ 65536, record-ID check (items.rs:135-157) | `ItemInfoManager::LoadFromMem` 140ca0660, ItemInfoManager.c:16398 | Match | 5.43 has no version cap, no count cap and no ID check; it simply resizes to the count. Rust's checks are stricter. | Low |
| R1 | `ModernWorldSerialization.v28_tail` 6 bytes (world.rs:27-29, 621-625) | — | Rust-only | Not in 5.43 (world v≤25). | — |
| R2 | Weather trailer bytes 12..16 (`suffix[32..36]`) (world.rs:618-620) | — | Rust-only | 5.43's trailer is 12 bytes; the extra 4 are post-5.43. | — |
| R3 | `MotionTrack` / `update_tracks` (world.rs:36-86) | not found in this area | Rust-only | Not compared. | — |
| R4 | `object_counter_verified`, modern UID validation (world.rs:483-487, 626-632) | — | Rust-only | 5.43 trusts the server counter (`m_uniqueNumberGen`). The 5.43 read order (count, counter) matches Rust, so the "unverified" flag could probably be lifted after a 5.63 check. | Low |
| R5 | `has_component` ID 16094 (world.rs:694) | — | Rust-only | Item not handled by the 5.43 factory (post-5.43). | — |
| R6 | items v25 string+4, v26 `climbing` u8, v27 string (items.rs:274-281) | — | Rust-only | Beyond the last 5.43 gate (v24 `mSlipType`). | — |

## 3. Missing in Rust

1. `TileExtra::FinalizeGrowth` 140cded90 for all non-tree kinds. Time accumulates in `m_growth` for every kind outside the mask {14,15,18,24,36,43,45,48,52,63}, e.g. 21 crystal, 26 solar, 27/28 forge/giving tree, 37, 38, 39, 50, 57, 79. It also handles Fishgotchi food/starvation/death and Tamagotchi food/water/sick decay. Rust has clocks only for kinds 4 and 9.
2. `TileExtra::ModGrowth` 140ce0600: negative deltas for kinds 27, 38, 50 *subtract*; others clamp at 0; result capped at `param_2`.
3. `Tile::GetFruitBloomProgressPercent` 140cc6fc0 special denominators for 3200/3202 (effect time) and 10656 (otherData).
4. `IsWorldLock` 140c9b5e0: 11 missing IDs (row 25).
5. `TileExtra::HasKeyToLock` 140cdf520 guild-role branch.
6. `TileExtra::IsAllowedThroughFriendsEntrance` 140ce0480 (TileExtra.c:1852): the Rust collision type 13 is reduced to `!public` (world.rs:523-525).
7. Load-time post-processing in `WorldTileMap::Serialize` 140d207e0: strip 0xe000 on lock-type tiles, `m_firesLit`, `IsDarkened` darkness (WorldTileMap.c:5761-5776).
8. `Tile::Set` 140ccf430 called for every loaded tile (lock registration, visuals, robots, fish tanks), and `World::LoadFromMem`'s containment-node reset (otherData=0, clear flag 0x40 for 6084 tiles, World.c ~2365).
9. Clamping of bad IDs: tile fg/bg → 0 (Tile.c ~8871), object item → 2 (WorldObject.c ~165).
10. Component semantics: `AuctionBlockData`, `BattleCageData`, `RootsData`, `PartyProjectorData`, `OperatingTableData`, `AutoSurgeonStationData` deserialize (vtable slot +0x10) from CBOR (Common/TileExtraData/*.c). Rust keeps the bytes opaque.
11. `WorldRenderer::DrawObject` 140ac3510 hiding objects inside closed chest/pinata/lab tiles (row 42).
12. `DontDrawFrame` 140c8f1e0: per-item `dontDrawFrame` flag and ID 12250 (row 41).
13. `ItemInfo` v20 `m_hideAvatarPartsFlag`, v21 `IsTransform`, v23 `m_growInfo.m_seed[2]`, v19 `mChance` as fields (rows 44-46).
14. `NetWorldSnapshotFunctions::*` (Net/NetWorldSnapshot.c, e.g. `DeSerialize` 140b9e420) and `NetWorldSnapshotClientFunctions::ProcessStatePacket` 1410c7a50 / `ProcessEventPacket` 1410c7590 (Client/Net/NetWorldSnapshotClient.c:1779, 1964): a state/event snapshot system (NetStateObject arrays of 100, NetStatePlayer of 4, AddObject, DeleteObject, MovePlayer, AddRenderObject, AddSpecialAbility, interpolation). Rust has no equivalent. Whether 5.63 servers send these packets still needs checking.
15. `Tile::SetTileParent` 140ccffa0 rule "parent 0 clears flag 2" (row 29).

## 4. Needs 5.63 confirmation

- **World version.** 5.43 logs above v25; 5.63 sends v27/v28. Confirm in the 5.63 `World::LoadFromMem` / `WorldTileMap::Serialize`:
  - the 4 extra trailer bytes (Rust `suffix[32..36]`);
  - the meaning of the v28 6-byte tail;
  - that the post-tile 12-byte net skip is still 12;
  - that `m_terraformType` is still at +2.
- **World-lock ID list:** 5.63 likely has more world locks than 5.43. Take `IsWorldLock` from the 5.63 dump rather than copying the 5.43 list blindly; the 5.43 list is at least a lower bound.
- **Tile-extra kinds above 82.** 5.43 tops out at 0x52 (82); 5.63 may add kinds, and their layouts must come from 5.63 `TileExtra::Serialize` (the Rust comments cite 1406adc70). Re-check that kind 81 (Friends Entrance, 2 u32) and kind 37's field order did not change.
- **Component list:** 16094 and any newer `TileExtraDataFactory` entries; `GetRequiredMapVersion` and `IsForServerOnly` values per class.
- **items.dat v25–27 fields** (beyond 5.43) and whether the v19 random-sprite chance or the v20/v21 flags are used by the 5.63 renderer.
- **`DontDrawFrame` ID list** and the hidden-object container-type mask in 5.63 `WorldRenderer::DrawObject`.
- **`HasKeyToLock` guild branch:** the `RT_SERVER_PROTOCOL > 0x23` gate and role values in 5.63.
- **Lock tail defaults** (`m_playerMinEntryLevel = 1`) in the 5.63 `TileExtra` ctor.
- **Item-type numbers** used in gates (49, 72, 88, 109, 111, 125, 133). Rust already cites 5.63 Init 1406acb90 for these, and they agree with 5.43, which is good evidence they are stable.

## 5. Caveats

- Known decompiler issue: arguments of indirect/virtual calls can be missing. This affects the vtable calls in `Tile::DeserializeExtraData` (`+0x10`, `+0x18`, `+0x20`, `+0x28`) and `TileExtraDataFactory::CreateData` (`+0x20`). I identified the callees through `vtables543.tsv` (slots 0x18 `IsForServerOnly`, 0x20 `GetRequiredMapVersion`) and did not rely on argument lists. `DrawObject` argument order was also taken from the decompile and is not verified in the disassembly.
- Line numbers inside `TileExtra::Serialize` cases are the decompiled-file lines; the "source line" values in the function header comments refer to the original source.
- Not compared:
  - the legacy 2.994 `read_tile` fallback (world.rs:779-809), which is out of scope for 5.43;
  - the type-5/type-6 tile-update and type-15 lock packet dispatch in `network/session.rs` beyond the `World` methods they call; the 5.43 handlers for SEND_TILE_UPDATE_DATA(_MULTIPLE) were not located, so damage preservation in `commit_tile` (world.rs:457-461) is unverified against 5.43;
  - `World::solid_for` (world.rs:517-534) against the 5.43 collision code;
  - `MotionTrack`;
  - the full 8.5 KB `WorldRenderer::DrawObject` (seed, gem and quantity-label paths).
- The ingredient zeroing, the "Illegal item" clamping and the object-item → 2 clamp are read from the decompile and were not checked in the disassembly.
- 5.43 is neither the target (5.63) nor the runtime-traceable reference (2.994). None of the "Match" rows establishes 5.63 parity on its own.

## Implementation status (world data)

Static 5.63 verification used the runtime dump (`Growtopia-5.63-runtime-*.analysis.bin`, file offset = RVA)
with capstone; no game, server or live connection was run. Metadata authority:
`%LOCALAPPDATA%\Growtopia\cache\items.dat`, read in place: version 27, 16,622 items, 5,812,246 bytes,
SHA-256 `19d38a61529fe774ebd31355ec2c7459e9b76f830dd9aa4f833c276503ea8625` (2026-12-17 cache).

| # | Item | Status | 5.63 verification |
|---|---|---|---|
| 1a | Unknown tile fg/bg → 0, keep loading; logged per tile (`world::take_load_notes`, drained and logged by `network/session.rs` for map loads and tile updates 5/6; first 8 kept, rest counted) | done | confirmed: Tile::Serialize 14069bde0 → SetItemID(0) 14069ce00, "Illegal item %d in %s" |
| 1b | Unknown dropped-object item → 2, logged with uid | done | confirmed: WorldObject::Serialize 1406b50a0 (native does not log) |
| 1c | Tile-extra kind 0 = no extra (flag 1 cleared; guild/starship trailer still read) | done | confirmed: TileExtra::Serialize 1406adc70 default case; Tile::Serialize deletes type-0 extra. Kinds > 82 and kinds with no recovered body stay explicit errors |
| 2a | Tile::Set flag rewrite on received tiles: empty fg clears 0x4/0x40/0x80/0x200; locks and doors (types 3, 13) keep 0x1fff (covers the 0xe000 lock strip); extra-owning types / guild items force flag 1 (logged when the server left it clear) | done | confirmed: Tile::Set 14069c340, jump table 0x69cab8/0x69cac4, IsMainDoor 1406695e0, IsDataBedrock 1406689c0 (adds 16208) |
| 2b | Burning-tile count (`World::fires_lit`, computed from flag 0x1000) | done | confirmed: WorldTileMap::Serialize 1406c4020 |
| 2c | Darkened tiles (`Tile::darkened`: fg or bg visual effect 33/41) | done (state exposed; renderer not wired) | confirmed: IsDarkened 1406688d0, WorldTileMap::Serialize |
| 2d | Containment Field Node (6084) post-load reset: flag 0x40 off, otherData 0 | done for kind-67 bodies | loop confirmed in 5.63 World::LoadFromMem (140ed7aac); node membership (6084 via OnTileCreated) is 5.43 only, unverified in 5.63 |
| 2e | Rest of Tile::Set (damage reset, effect timer, collision, per-type OnAdd hooks) | partial | Tile::Set confirmed; only the flag/extra effects above are modelled at load |
| 3a | Guild branch of HasKeyToLock (`TileExtra::permits_viewer`, `AccessViewer`) | done | confirmed: 1406aca00 identical to 5.43. Client has no guild id/role source yet, so `AccessViewer::user` uses native defaults -1/-1 |
| 3b | Friends Entrance (`friends_entrance_admits`, collision type 13 in `solid_for_viewer`, world owner from the world lock) | done | confirmed: 1406ad990. Friend-of-owner flag (NetAvatar +0x37e0) has no client source yet; defaults to false |
| 4a | FinalizeGrowth for Known extras (`TileExtra::finalize_growth`, `Tile::extra_at`): skip set, count-down kinds 27/38/50, Tamagotchi (31/action 72), Fishgotchi (61/action 109), kind 55 payout, others count up | done (pure functions; nothing renders them yet) | confirmed: 1406abf10 and ModGrowth 1406adb10 match 5.43. Applied once over the whole interval since receipt; kinds whose growth is not on the wire report none |
| 4b | Bloom progress with 3200/3202 (EffectTimeMS = `audio_volume`) and 10656 (otherData/(denominator/60)) (`Tile::fruit_bloom_progress`) | done (not yet called by tile_visuals) | confirmed: 140695720, SecondsToBloom 140697d00 (+0xd4), EffectTimeMS 140694ec0 (+0x164) |
| 4c | Kind 37 body order: name, count, growth, list | done | confirmed in TileExtra::Serialize case 37 |
| 5a | v19 random sprite swap incl. chance; v20/v21 one byte each (fixes the v21 two-byte read for v20 catalogs); v22 description; v23 splice pair now fills `ingredients`; v24 slip type; v25/v26/v27 | done (`ItemInfo::modern_fields`, `ModernItemFields`) | confirmed: ItemInfo::Serialize 140674440 offsets; installed v27 catalog cross-check test lines all fields up. Renderer use of mPosMod confirmed (140470069/140470931); mChance is read elsewhere (14072a926 etc., unexamined) |
| 5b | Named v12..v18 fields (extra slots, light range, original item ID, chair info, config name, hit particle, config checksum) | done (names from 5.43) | layouts confirmed by the same function; v25 string+u32 and v27 string have no 5.43 names |
| 5c | Lock tail names (`m_playerMinEntryLevel`, `m_sessionTimeLimit`) | not done in code (still `modern_tail` bytes) | 5.43 only, unverified in 5.63 |
| 6a | Pickup-box exclusion: 611 (not 615) and 12250 (`dropped_items::dont_draw_frame`) | done | confirmed: DontDrawFrame 14065be50. Per-item dontDrawFrame flag (+0x134) comes from the server's NOFRAME config in 5.43, not items.dat; treated as clear |
| 6b | Objects inside closed chest/pinata/lab tiles not drawn (`hidden_in_container`) | done | confirmed: DrawObject 14045a39f..14045a3df (tile collision 4, flag 0x40 clear, types 32/35/39) |
| 7a | CBOR component decoding (`world::component::Cbor`, `Tile::component_value`, 5.43 key lists per class) | partial | bytes kept as before; decoder generic. Key names are 5.43 only, unverified in 5.63; roots and 16094 have no recovered key list; no component drives behaviour yet |
| 7b | World snapshot packets (types 9/10) | partial | decoders in `world::snapshot` follow 5.43 DeSerialize (140b9e640/140b9e420). 5.63 still dispatches both types (140429120 → 140abc290 / 140abc3f0) but the record layouts are 5.43 only, unverified in 5.63; not wired into the session and nothing consumes them |

Tests: `world_data_tests.rs` (repairs and logging, kind 0, Tile::Set flags, darkness, containment
nodes, guild/Friends Entrance access, growth clocks, bloom progress, kind 37), items.rs
`modern_field_tests` (fixtures v12..v26 and the installed catalog, skipped when absent),
`dropped_items` exclusion and container tests, `world_component`/`world_snapshot` decoder tests.

Still open: guild/friend state sources for the viewer, wiring bloom progress and darkness into
rendering, the remaining Tile::Set side effects, guild trailers after tree/provider/heart-monitor
extras (still an explicit error), the 5.63 use of mChance, and 5.63 confirmation of the CBOR keys
and snapshot layouts.
