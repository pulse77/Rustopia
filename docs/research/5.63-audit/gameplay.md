# 5.63 audit: gameplay rules

Date: 2026-12-18. This is a static pass only. No client was run.

- **5.63 program.** Ghidra `/Modern/Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin`
  (image base `0x140000000`). Addresses below are 5.63 unless marked 2.994 or 5.62.
- **Catalog.** Installed `items.dat` v27 (16622 records, SHA-256 prefix `19d38a61529fe774`).
- **Status values.** As in `../5.63-audit.md`.

**Method.** The first functions were read through Ghidra MCP decompilation:
`ProcessTileWeAreDirectlyOverForTileEffects`, `OnTileTouchedHorizontally`, `OnTileTouchedVertically`,
`NetControllerLocal::OnUpdate`, `ProcessJumpKey`, `OnJump` and the gravity step. The Ghidra bridge
then stopped responding. The rest was read as assembly with capstone over the dump bytes. Where 5.62
decompilations exist under `docs/evidence/action-gaps/decompiled/`, the 5.63 code was compared
with them line by line.

Names come from the Android round-1 and round-2 matches. They are trusted only where noted.

## Hazards and death contact

| 2.994 | 5.63 | Topic | Status | Notes |
| --- | --- | --- | --- | --- |
| `1402508f8` (5.62 `140b0ab70`) | `14051b730` ProcessTileWeAreDirectlyOverForTileEffects | Timed hazards under the centre tile and the tile above | confirmed | Same as 5.62, branch for branch. It checks every ID, cycle, lethal band, the 1021 ms remote re-arm, the Demented Cowl hair check (`+0x2e4 == 0x1472`), the Murder Hole and Main Door rule, the Dunking Bucket switch, and the background `+0xb8` reaction (Bubble Wrap, Zen Garden on entry via `+0x36d0`). See the open questions for three details the client skips. |
| (contact death) | `1405134f0` OnTouchedDeadly | Spike or lava death request | confirmed | Freeze state 2, `OnKilled`, then `action\|respawn_spike` with the tile. Native gates on freeze state `+0x140 == 0`; the client gates on `dead`, which is the same during play. An extra effect for Starship Airlock 6398 is visual only and not modelled. |
| `1402aed48` (5.62 `140a55894`) | — | Hazard frames in DrawTile | open | Not re-read. The draw pass was not located in this session. |
| `1402bf59e` (5.62 `140a65fc9`) | `14051b730` tail | Bubble Wrap and Zen Garden reaction | confirmed | Flag `+0xb8` unless it is a texture-type-5 garden that is still the last tile (`+0x36d0`). |

## Collision, support and touched tiles

| 2.994 | 5.63 | Topic | Status | Notes |
| --- | --- | --- | --- | --- |
| `140243f2c` (5.62 `140b01f10`) | `140512ac0` OnTileTouchedHorizontally | Side contact | confirmed | Identical to 5.62. It covers the deadly, hurt and bumper order; one-way type 5 by mirror; the 0, −0.7 or −0.01 rebound; and the climbing list (hand 3588 and 8042; feet 3590, 5440, 7094, 8018 and 9034; Will of the Wild 5712 with power `0x100`; catalog climbing byte). Missing pieces are listed under open questions. |
| `1402442fc` / `14024465c` / `1402447dc` | `140513010` OnTileTouchedVertically | Knockback from above or below, springs, jelly | confirmed, plus one cap | Knockback values: −50 at gravity ≤ 0, else −vy or −800; sideways at least 300; sets `+0x139`. Springs (actions 7 and 108, or an open Steam Launcher 3498) need gravity > 0, vy ≥ 0 and the feet above the tile top. Jelly: ×1.5 of (fall/400)², at most −531.25. **New:** with jump held, jelly is capped at −10000. That speed is unreachable under the 400 fall limit, so it is not coded. |
| `140242268` (5.62 `140b06b40`) | `1405176f0` (named NetControllerLocal::OnUpdate; actually the landing pass) | Landing, footing, slick and sticky, belt, Ghost Block | confirmed | Identical to 5.62, except that the belt now calls the move helper `1405325a0` instead of adding to `+8`. Belts were already confirmed elsewhere. It also sets `+0x1b9` (see packet 45). |
| `14028e780` (5.62 `140c71070`) | `140699970` | Collision type predicate (`World::solid_for`) | confirmed | The item constants match 5.62: 0x125a, 0x1262, 0x1266, 0x1288, 0x32b6 and 0x6a0. The match is by constants and call shape; it was not decompiled, because Ghidra was unavailable. |
| `140255f80` | — | Iterating the touched-tile rectangle | open | The caller of the two touch functions was not traced. |
| `1402504f0` (5.62 `140b03240`) | `140513df0` (named OnTrampoline) | Bounce effects | confirmed | Actions 7, 108 and 24; effect timer = item `+0x164` (`audio_volume`); splash on 1002 and 7882; sound throttle `1405045a0`. |

## Water and floating

| 2.994 | 5.63 | Topic | Status | Notes |
| --- | --- | --- | --- | --- |
| `14024b4bc` | `14051bc90` ProcessTileWeAreOverLocalOrNot (`14051c435`–`14051c5e3`) | Water entry, splash, boards | **changed** | Water is centre-tile flag `0x400` and sets `+0x1a9`. Entering records the time and takes a board from the hand or feet slot via `140669d60`. The 3 s limit is the `A − B/2` constant at `0x141b14790` (= 3000 ms, previously "not identified"). Only *feet* 6996, 7518 and 7530 last. 5.63 adds seven boards (see below). Fixed in `swimming::floats` and `Footing::enter_water`. |
| `1402418a4` | `140530170` (water part) | Buoyancy: water wings and floaties | confirmed | Neck 1666 or 7516, hand 1668 or 6320: −12, or −320 with vy capped at 40 while sinking. Floating (`+0x28b9`) zeroes gravity and the fall limit. Water and Gravity Well 0x1f10 scale by 0.3. |
| `140246228` | `14050e240` | Weak jump surfaces | confirmed | The weak jump (0.6×) applies in water, on Hay 5108, on Snow 5396 unless wearing feet 5420, on sticky ground, or in the 0x1f10 centre tile. |
| `140243f2c` | `140512ac0` | Climbing wall hang | confirmed | See the collision table. |

The 5.63 board list (`140669d60`): 4822, 4824, 4826, 4828 and 6996, plus Go Anywhere Surfboard
9648, Jet Ski Chariot 10390, Cardboard Nessie 10688, Swan Boat 11670, Boots of Deepest Winter
12888, The Oillipheist 13322 and Wind Surfer 13604. Jet Ski 7518 and Golden Jet Ski 7530 are
checked separately.

## Jumping, ghost and noclip

| 2.994 | 5.63 | Topic | Status | Notes |
| --- | --- | --- | --- | --- |
| `1402451f4` | `14050e240` OnJump `14050e5ef`–`14050e60f` | Ghost mid-air jump | confirmed | Airborne with no ledge, air jump, water or drop jump: no velocity, unless `+0x181`/`+0x182` (moderators, 2.994 `+0x221`/`+0x222`) with state bit 1. |
| `14024bec9` | `140517ee0` ProcessJumpKey | Jump permission gate | confirmed, plus `+0x1b9` | The gate passes on vfunc `+0x40`, ledge `+0x148`, air jump `+0x208`, **drop jump `+0x1b9`** or ghost state. Otherwise it needs falling or floating, plus water, the 0x1a5c tile or an active gravity jammer. |
| `14023e024` | `140514910` OnUpdate `140515e8a` | Ghost free movement | open | Ghosts (state bit 1) move x freely, and y freely while jump is held; without jump, y goes through the move helper. 5.63 clamps ghost x to [−32, width × 32], not the client's [0, width × 32 − size]. Not changed: the client's tile lookups and camera were not checked for off-map positions. |
| — | `140521790` setter; `1405176f0`; `14050e646`; `140530a2c` | **Packet 45 bit 2** (`+0x1b8`) | **changed** (implemented) | Every landing sets `+0x1b9` while `+0x1b8` is set. Any airborne jump, including ledge jumps, strokes and double jumps, clears `+0x1b9` and sets `+0x1ba`. While `+0x1ba` is set, the final gravity is ×15, with the fall limit unchanged. The gravity step clears it on the ground. A ground jump does not spend it. Clearing bit 2 does not revoke a granted jump. In short, it is a server-granted extra air jump that ends in a fast drop. Client: `Player::drop_jump*`. |

## Tile interactions

| 2.994 | 5.63 | Topic | Status | Notes |
| --- | --- | --- | --- | --- |
| `14028fcd8` (Android 2.994 `Tile::ApplyDamage` `93c8d4`) | `140693de0` | Hit reactions | **changed** | The match uses the Android constant set: 718, 1908, 3616, 4884, 4992, 5000, 5246 and 10682. The client had only the switch families. Now added: Ultra Pinata 718 counts one per hit; actions 11, 36 and 38 switch at most once per `audio_volume` ms (Totally Harmless Doll +0–5000 ms); background Art Wall (23) toggles `0x100`; Zen Garden (22, texture type 5) loses its footprint; 1314 and e20 skip everything after the first hit. **New in 5.63:** action 138 (Waving Inflatable Arm Guy) switches and stamps the time. Green Fountain 10682 setting a 1 ms timer while on is not modelled (visual). |
| `14029f630` → `1402900b8` | — | Tile change (type 3) | open | The packet switch `140564500` was not followed. Ghidra was unavailable. |
| `14029a1c4` | — | Tree change (type 12) | open | Same reason. |
| `140246ce0` | — | Equipment getter for consumable reach | open | |

## Inventory

| 2.994 | 5.63 | Topic | Status | Notes |
| --- | --- | --- | --- | --- |
| `140289cac` | `1406855f0` PlayerItems::AddItem | Add | **changed** | The name is confirmed by the log string `PlayerItems::AddItem() nullptr == pItemInfo`. Currencies are skipped before the lookup. A new stack is refused once the list holds 477 (`0x1dd`, "inventory overload"). A zero-max item with amount 1 is set to 1. The sum is capped at the item maximum. |
| `140289e74` | `140687f00` PlayerItems::RemoveItem | Remove | **changed** | Currencies are skipped. The removal is clamped to what is held. An emptied stack also clears matching quick slots at `+0x50`–`+0x56`; the client has no quick slots. |
| — | `140668800` | Currency list | **changed** | {112 Gems, 12250 Pearls Currency}. 2.994 skipped Gems only. Fixed in `inventory::currency`. |
| `140289590` | — | Snapshot reader | open | |

## Re-verification pass (2026-12-19)

The first pass read most functions as assembly because the Ghidra bridge stopped responding, and
compared them with 5.62. This pass decompiled them in full, using decompile timeouts of up to
15 minutes. The decompiled C is kept privately under
`%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.63-runtime\decomp\` and is not committed.

| 5.63 | Function | Result |
| --- | --- | --- |
| `140699970` | Collision predicate | **Confirmed from decompilation.** `Tile+0x5c` is "collision type is not 0 or 5", and `Tile+0x60` is the item's collision type. Types 4, 9, 3, 6 and the no-state paths of 8, 10, 11 and 13 match `World::solid_for`. Dancing Reindeer 13014 (`0x32b6`) has collision type 0, so its branch is never reached. See the gaps below. |
| `14051b730` | Timed hazards | **Changed.** It is branch for branch as before, with one exception: both tile lookups happen first, and the function returns before any effect when the tile above the head is outside the world. Fixed in `hazards::process_center_tile`, with a test. |
| `140530170` | Gravity step | **Changed.** Zero or negative gravity skips the release, hurt, jelly, glide and Mars/antigravity terms, and it still applies on the ground. Only positive gravity returns early there. The Leaf Propeller hat (`0x352a`) glides without the state bit 16 gate. Fixed, with a test. The `+0x3708`/`+0x370c` damper is the client's jelly term (×0.5625 per step while rising). `+0x194 & 0x40000` is the client's `state[1]` bit 18. |
| `1405134f0` | OnTouchedDeadly | **Confirmed.** It does nothing while frozen, then sets freeze 2 and calls `OnKilled`. It sends `action\|respawn_spike\ntileX\|X\ntileY\|Y\n`, or the bare first line without a tile, which is the same format as the client. It also stamps the GameLogic death time (`+0x314`) and a per-item tile field (`+0x88`); neither is modelled. |
| `140513df0` | OnTrampoline | **Confirmed.** The splash positions, timer, sound throttle and packet fields (`+0x13c` bits `0x8000` and `0x20000`, item `+0x184`, tile `+0xd4`/`+0xd8`) match. A bumper also clears ledge `+0x148` and jump-held `+0x138`, and sets `+0xe1`. |
| `140693de0` | Tile hit reactions | **Changed.** Balloon Jammer and Guardian Pineapple toggle whenever they do not return early, including on a hit that reaches the damage cap by itself. The client only toggled on the first hit. Fixed, with a test. The rest matches. `FUN_14062b930` is the adventure-item test, the same as the client's exclusion. |
| `1406855f0` / `140687f00` / `140668800` | AddItem, RemoveItem, currencies | **Changed.** AddItem inserts the stack before computing its amount, so a result of zero stays listed. Fixed, with a test. RemoveItem and the currency list {112, 12250} match. |
| `14051bc90` | ProcessTileWeAreOverLocalOrNot | **Water part confirmed.** The board list `140669d60` matches the client exactly. Water entry, the 3000 ms limit and the lasting feet items 6996, 7518 and 7530 match. The function does much more than water; see the gaps below. |
| `140514910` | NetAvatar::OnUpdate (ghost) | **Changed.** A ghost's x is clamped to [−32, width × 32]. Its y is free with no bound while jump is held, and goes through the move helper otherwise. Fixed for server ghosts, with a test. Client-only noclip keeps the map bounds. |

### Gaps found in this pass (not implemented)

- **Collision state.** The client tracks none of these, so it uses the native result for a player
  without the state:
  - Adventure items: Locked Adventure Door 4698 opens with item 1696 in the player's adventure list
    (`+0x2f0`), and the gates 4706, 4710 and 4744 invert when the player flags `+0x320`, `+0x321`
    and `+0x322` are set.
  - Team gates: type 10.
  - Guild gates: type 11.
  - Friends Entrance (type 13, `IsAllowedThroughFriendsEntrance` `1406ad990`). It admits the
    public, guild members with enough rank on protocol version > 35, user IDs in the extra's list
    `+0x98`, and the world owner when extra `+0x7c` is 1.
  - The Storm Cloud counter: type 12, extra `+0x140`.
- **Tile enter and leave.**
  - Tile components (`Tile+0x40`/`+0x48`) receive enter (0), stay (1) and leave (2) callbacks
    through `FUN_1409f5c80`.
  - Entry particles: Leaves 5102, Cherry Blossom Tree 7046, Money Tree 7990, Snow Crust Block 7444
    and Pile of Hearts 13138.
  - Burrito Broncho Chair 9614 clears or sets its flag `0x40` by avatar `+0x2a69`.
  - The Doppelganger Projector 7580 sparkles.
- **Below-tile reactions.**
  - Chocolate Sprinkles 5376 shows a landing particle.
  - **Rolling blocks** with visual effect 37 (Funtime Block, Pineapple Ring, Hour Glass and Wagon
    Wheel) set or clear mirror flag `0x20` by the direction of travel when the speed is above half
    the speed limit, and start a 720 ms timer.
  - Dance floors 5398 and 5470 to 5478 restart their timer from item 5398's `audio_volume`.
- **"solid" report.** A local, unfrozen avatar that stands on an action-6 tile sends a `solid`
  action with its position (`FUN_1405328b0`). The packet's exact form was not read.
- **Safe-position timer.** Avatar `+0x130` is reset after 2000 ms on actions 6, 24, 7 and 108,
  on an open Steam Launcher, or on a non-colliding tile.
- **Ghost `+0x1a8`.** While this flag is set, a ghost's y always moves freely and its grounded flag
  is cleared. The flag's source is unknown.
- **Timing.** Native integrates with an integer-millisecond frame delta divided by 1000. The client
  uses float seconds with sub-steps.
- **Unknown items: no stack.** `AddItem` logs an unknown item ID and adds nothing. The client
  rejects the packet instead, following its explicit-failure policy.
- **Quick slots.** `RemoveItem` clears quick slots `+0x50` to `+0x56` when a stack empties. The
  client has no quick slots.

### Second batch (Ghidra back)

| 5.63 | Function | Result |
| --- | --- | --- |
| `0x1405650c7` | Packet 3 case | **Changed.** For the local player's echo with float `+0x28` = 0, one non-fist item is spent through `RemoveItem` *before* the change. The tile's state doesn't matter, so a seed thrown at an occupied tile still costs one. The client spent it only when the placement took. Fixed, with the seed test corrected. The break and place sounds (material at `ItemInfo+8`: 1 glass, 2 rock, 3 metal, otherwise wood; `tree_plant` for `1405529d0` seeds; `tile_created` otherwise) match. A punch with a known actor calls `AvatarRenderData::OnDestroyedTile` (`1403bf840`). |
| `140ed7280` | World tile handler for packets 3, 8, 12, 14 and 15 | **Changed.** After `SetTile`, a tile holding a tree extra takes flag 8 from byte 2, flag 0x10, and its fruit from byte 3. Then a flippable item (`ItemInfo+0x72` bit 1) sets or clears tile flag 0x20 from packet flag bit 0x10. The client ignored the flip. Fixed. For packet 8, Dice Block 456 and Roshambo Block 1300 (action 36) store byte 3 in the extra; not modelled (gap). For packet 12 with −1, flags 0xe000 are cleared, then `Tile::Set(0)` runs. Otherwise the fruit is byte `0x14`, flags 8 and 0x10 come from bytes 2 and 3, and the age comes from `FinalizeGrowth` followed by `+0x74`. This matches, except the harvest now also restarts the effect timer. |
| `1406c44e0` | `WorldTileMap::SetTile` | **Changed.** Out-of-world coordinates return early. A seed (19) is planted only on an empty foreground. Background actions 18, 22, 23 and 28 go through the background setter. Every other non-zero action goes through `Tile::Set`, without the client's old "unsupported placement" error. A fist clears the foreground, or else the background, or else nothing; the client used to clear flag 0x100 even with no background. Fixed. Fish Tank 3004, Fish Tank Port 3002 and Training Port 5530 update a world system at `+0x3680`, and action 113 registers robots; both unmodelled (gaps). |
| `14069c340` | `Tile::Set` | **Changed.** A placement drops the extra (unregistering a lock) and resets damage and the effect timer. Removing the foreground clears flags 4, 0x40, 0x80 and 0x200. Doors (13) and locks (3) clear flags 0xe000. Flag 1 is cleared, then set again when the action is in the extra list or the item has flag 0x200. Angry Adventure Gorilla 4712 gets flag 0x40 (in `SetTile`). Fixed. **Gap:** native also builds the default `TileExtra` (with special starts for 5000, 5958 and 10058, and for actions 133 and 141). The client keeps no extra until the server's next tile update. |
| `14069cd40` | Background setter | **Changed.** Transdimensional Vaporizer Ray 3156 (a background action) sets the background to 0. An empty background clears flag 0x100, and the step-on reaction and damage reset. Fixed. |
| `1406bc560` | Packet 15 (lock) | **Changed.** It matches the client's 5.60-based handler, except that re-placing the lock through `Tile::Set` clears flags 0xe000 and restarts the effect timer. Fixed. The area release `1406c3c80` and `14069cef0` (parent and flag 2) match. |
| packet 13 case `0x140565ca9` | Inventory change | **Confirmed.** Byte 2 removes and byte 3 adds. **Gap:** adding an action-112 item (MAGPLANT remote) puts it in quick slot 1 and selects it. |
| packet 9 case `0x140566e20` | Inventory snapshot | **Changed.** After `PlayerItems::Serialize`, the list is sorted (`1406888c0` → `1405739f0`, with comparator `140685510`: `GetInventorySortPriority` `140660ea0`, then the item name). Quick slots holding missing items are then cleared (`140687d60`), empty quick slots are refilled from the list (`140686200`), and the packet's `+0x14` is stored in GameLogic `+0xd8`. A pickup that opens a new stack sorts again (`0x1405672cd`); packet 13 appends. The client listed stacks by ID; it now keeps the native order (`Inventory::order`, `sort_priority`). **Gaps:** the quick-slot clearing and refill rules; GameLogic `+0xd8`. |
| `140532000` | Pixel mover (ghost y, collision sweep) | **Changed.** It floors the sub-pixel remainder (`+0x64`/`+0x68`) and steps one pixel at a time. It stops at the world edge, testing `(int)x + step` for x but `(int)(y + step)` for y, then runs the per-tile blocking callback. The client truncated `x + step`. Fixed, with a test. |
| `14057c170` | `LevelTouchComponent::HandleTouchAtWorldCoordinates` | **Reach confirmed.** The fist uses the punch range (`14054e2e0`). Rays 4844–4848 add 96 when hand clothing (`14050a300(avatar,1)+10`) is 4840, otherwise 32. Items 3704, 4284 and 6326 skip the range test, as does avatar `+0x182`. Everything else uses the build range (`14054dca0`). **Gap, large:** the client's `edit_tile` gating still follows 2.994 `1401bb140`. See the list below. |

### Gaps from the second batch (not implemented)

- **5.63 touch gating (`14057c170`)**, absent from `edit_tile`:
  - It returns while the local avatar's `+0x36e4` ≥ 0, or while worn item `+8` is 4260.
  - Frozen players (avatar state bit 0x800) get the `` `!(Can't, you are frozen!)`` `` bubble.
  - It ignores repeat touches of the same tile index (`+0xb8`).
  - It uses the door when the touched tile is the avatar's centre tile and a door that is not action 43.
  - It opens Angry Adventure Gorilla 4712 and item 7962 when the player holds adventure items 1700 or 7960.
  - An empty hand picks the wrench (on wrenchable tiles) or the fist.
  - Action 37, 64 and 129 items only work on a fixed set of tiles.
  - 3156 needs a background.
  - Fish Tank items need a Fish Tank background.
  - `audio/cant_place_tile.wav` plays on refusals.
  - `(Can't plant a tree in the air!)` comes from `1406bc6f0`.
  - `(Not allowed to use consumables here!)` comes from `140ed6110`, with exemptions for rays and items 4842 and 1220.
  - Items 3716/6086 and 1748/3274 in clothing slots 5 and 6 cancel punches.
  - Punching an empty tile first checks the floating objects and the avatar under the cursor (`140533570`).
- **Destroy effects (`1403bf840`):** about 40 hand items (slot 5), and some hair, back and feet items, have their own punch-break particles and sounds, such as `thunderclap.wav` for 7650. Block-break particles are 24 by default, or 32 (particle 0x185) for 10826. The client shows one generic punch effect.
- **Default tile extras** after a local placement (see `Tile::Set` above).
- **Dice and Roshambo faces** from packet 8.
- **Fixture rule:** `tile_change_at` still toggles water for packet 3 with Water Bucket 822 on modern worlds. 5.63 has no such branch and would place item 822. This was kept for the supplied server; a live 5.63 capture of bucket use should settle it.
- **Quick slots** (`PlayerItems+0x50..+0x56`): the snapshot clearing and refill rules, and the action-112 slot.
- `FUN_140696020` returns tile `+0xd8` instead of the foreground when `FUN_14046c9c0` holds and the foreground is empty. The meaning of `+0xd8` is unknown.

### Touched-tile loop and blocking callbacks (re-verified 2026-12-19)

- **`1406bbf10` (candidate tiles).** It gathers tiles around the rectangle, then keeps those that
  strictly overlap `[x, x+w] × [y, y+h]`. A tile is kept when the collision predicate `140699970`
  says it collides. A tile that does not collide but has no item or collision type 5 is kept by
  direction `param_8`: > 0 when the flip bit is set, < 0 when it is clear, 0 never. With
  `param_9 ≥ 0`, collision type 7 is dropped.
- **Callers (`140532000`, assembly at `0x14053216e` / `0x1405322f8`).** The x sweep passes
  floats `x + step, y, w, h` with `param_8 = step`, `param_9 = 0`. The y sweep passes
  `x, y + step, w, h` with `param_8 = 0`, `param_9 = step`. A record `{tile, …, +0x10 step > 0,
  +0x14 (int)x(+step), +0x18 (int)(y+step)}` goes to the avatar's virtual callback.
- **NetAvatar vtable `0x1415f6750` `+0x58` = `1405329a0` (x).** Types 2 and 7 never block. Type 5
  blocks when (moving right) equals the flip bit. Anything else blocks.
- **`+0x60` = `1405329d0` (y).** Moving up, type 2 does not block and everything else does, type 7
  included. Moving down, type 7 does not block, and type 2 blocks only when
  `(int)h + (int)(y + step) == (int)tile+0x68 + 1`. Anything else blocks.
- **Client (`avatar.rs` `contact`).** Matches on every point. Type 5 is only a candidate in x
  sweeps, where the step is never 0; type 7 only in upward y sweeps; the type-2 landing test
  is `trunc(y + step) + trunc(h) == top + 1`. **Gap:** a tile whose foreground has no item
  record is a candidate in 5.63; the client returns an error instead (unreachable with a
  validated item database). **Gap:** `tile+0x68` was read as the tile's top in pixels from
  its use here, not from the tile constructor.

## Tests added

- `avatar_controls::tests::drop_jump_grants_one_air_jump_then_falls_fifteen_times_faster`
- `swimming::tests::boards_follow_the_5_63_list_and_feet_slot`
- `interaction::tests::timed_hit_reactions_follow_5_63_apply_damage`
- `interaction::tests::hits_switch_art_walls_and_clear_zen_garden_footprints`
- `inventory::tests::pearls_are_a_currency_and_the_list_stops_at_477_stacks`
- `hazards::tests::nothing_runs_when_the_tile_above_the_head_is_outside_the_world`
- `avatar_controls::tests::negative_gravity_lifts_off_the_ground_without_the_release_term`
- `interaction::tests::jammers_switch_once_unless_a_capped_hit_leaves_no_earlier_damage`
- `inventory::tests::add_lists_the_stack_even_when_its_amount_stays_zero`
- `avatar::tests::ghosts_pass_the_map_edges_like_5_63`
- `avatar::tests::the_left_edge_uses_the_truncated_position_plus_the_step`
- `interaction::tests::tile_changes_follow_5_63_set_tile`
- `inventory::tests::the_list_follows_the_5_63_sort_and_append_rules`
- `network::interaction_tests::seed_placement_is_authoritative_and_occupied_foreground_is_ignored` (now expects the 5.63 debit)

## Open questions

- **Morbid Hand restart.** The hand does not restart while the avatar's visual state `+0x2988` is 10.
  `+0x2988` is read by GetVisualState `14050aea0` and written by SetVisualState `140522900`. The
  meaning of value 10 is unknown. A spring bounce clears value 7.
- **Looming Shadows.** These store `(sum of world-name bytes mod 3) + 1` at `+0x32b4`, probably as
  an art variant. The use was not traced.
- **Sound one-shot `+0xb0`.** It is set for Locked Adventure Door 4698, and for tiles whose `+0x60`
  kind is 3, 6, 11 or 13, or Team Entrances 4834, 4836 and 4838, when `140699970` reports them open.
  It is not modelled.
- **Climbing gaps.**
  - **Adventure Rope Piton 4700.** It hangs only when Adventure Item - Rope 1694 is held. The client
    has no adventure-item list.
  - **Item at `+0x2e8`.** The climb check also reads it, possibly a tenth clothing slot. It is not
    modelled.
- **Boards by render object.** Boards also float when the hand or feet render object says so
  (vtable `+0x290`). That is per-class and not modelled.
- **Ghost x bounds.** See the jumping table.
- **Air-jump record.** It is unclear whether a drop jump counts toward the air-jump record (5.60
  `0x13045d4`). The client does not count it.
- **No native comparison.** Nothing here was compared with the running 5.63 client. Packet 45 is not
  in any capture yet.
