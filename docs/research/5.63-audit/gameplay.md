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

### Still to re-verify

These need Ghidra, which closed during the pass:

- The move helper `1405325a0`.
- The touched-tile loop.
- The tile-change (packet 3) and tree-change (packet 12) handlers.
- The inventory snapshot reader (packet 9).
- The equipment getter used for consumable reach.
- The hazard draw pass, covered in rendering.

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
