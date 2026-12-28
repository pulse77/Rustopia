# Action gaps: climbing, belts, timed hazards and machine looks

Measured on 2026-12-17 against the patched Windows 2.994 client (parity tool, instance `action-gaps`)
and read from the Windows 5.62 analysis build (`Growtopia 5.62/...analysis.bin` in the Ghidra project).
Raw scenarios, packed traces and the decompiled functions are in
[docs/evidence/action-gaps](../evidence/action-gaps). The catalog used for the action list below is the
installed modern `%LOCALAPPDATA%\Growtopia\cache\items.dat` (version 27, 16,606 records, SHA-256 starting `672786329ebeee82`); the 2.994 client loads its own version 26 catalog (16,434 records, `0482dec215c2a579`).

Actions 7, 24, 25, 45, 70, 108, 126, 136 and burning tiles were done in parallel by another
change (commit 03d7017, merged here) and are only listed.

## What was compared with the native client

| Replay | Native updates | Matched | Recorded branches |
| --- | ---: | ---: | --- |
| `climbing_matches_every_recorded_native_update` | 2,600 | 2,600 | All seven climbing items, Will of the Wild with and without its power, bare hands, a plain wall, a shaft, slick gear, double jump, ghost |
| `timed_hazards_match_every_recorded_native_update` | 3,000 | 3,000 (see Main Door) | Looming Shadows with and without Demented Cowl, Laser Grid, Triffid, Vapor Vent, Pineapple, Looming Plant, Hanging Bats, Murder Hole with and without a Main Door, Dunking Bucket on and off, immunity bit 10, ghost, Bubble Wrap, Zen Garden, empty tile |

The 943 climbing updates hold on to the wall in mid-air. Ten deaths and fifteen re-armed deadlines
occur in the hazard traces. Each update restarts from the native state, so one error cannot hide another.

The climbing traces found one bug in shared movement code: a ghost's jump press in mid-air reported a jump
but did not lift it (`1402451f4`). The client lifted it. Moderators (avatar `+221`/`+222`) may jump freely;
the client does not know who they are and treats everyone as an ordinary player.

Version differences, by design:
- 2.994 kills an avatar standing in a Main Door under a Murder Hole. 5.62 (`140b0ab70`) spares it and stops
  the pour at 400 ms. The replay checks the 5.62 rule against the 2.994 deadline only where the two agree.
- 2.994 has no collision type 13 and treats Friends Entrances as solid. The attachment replay maps them
  back to type 1; the client follows 5.62 (`140c85090`): public entrances are open.

Not recordable in 2.994, so checked against the 5.62 code and unit tests only: Conveyor Belt (action 144),
Ghost Block (135), Cracked Stone Slab and Dunking Bucket art (127), Morbid Hand, Friends Entrance and every
machine look below.

## Implemented

- **Climbing (145).** `swimming::climbs`, `Player::touch_tile`: after the wall rebound, a climber in a
  climbing tile with no floor is held (velocity, fall timer and landing pose as native). Gear: hands 3588
  and 8042, feet 3590, 5440, 7094, 8018, 9034, Will of the Wild 5712 with power bit 8 of the second state
  mask, and any item whose catalog `climbing` byte (v26) is set. The art faces the solid neighbour and fills
  a shaft.
- **Conveyor Belt (144).** `swimming::belt_step`: whole pixels each 17 ms update, `round(100 * t)`, left when
  mirrored. Native pushes without looking; the client stops at walls and the world edge because an avatar
  inside a solid tile cannot move at all (recorded in `inside_*`).
- **Ghost Block (135).** While standing on it, the client sends a reliable game packet type 46 with item 3728
  and the tile. The game does so on every update; ours is limited to 62 a second on faster displays. The server decides whether it opens.
- **Sliding gear and traction.** Shirt 9078 and feet 10404/14076 make the wearer slide, as do items with
  catalog traction 1; feet 5418 and traction 2 prevent it (`140b06b40`).
- **Timed hazards.** `hazards.rs`: the three-second family (Laser Grid 1001–1999 ms lethal, the looming
  family 1001–1499 ms), Hanging Bats (animation only), Morbid Hand (1500 ms cycle, 5.62 only), and the two
  pours from the tile above (Murder Hole always, Dunking Bucket only when switched on; lethal 251–1249 ms).
  Demented Cowl protects from Looming Shadows. Avatars that cannot die re-arm the deadline at 1500 ms
  inside 1001–1020 ms. Art: the heat ramp for the family, Morbid Hand columns, and both pours drawn over
  the tile below.
- **Bubble Wrap, chocolate and Zen Garden (22).** Ordinary ones pop for `audio_volume` ms, playing their
  sound once per pop; a Zen Garden keeps a footprint (client flag 0x100) after somebody walks in.
- **Cracked Stone Slab (127).** Broken look when open. The world lists that 2.994 keeps for slabs and buckets
  are only registered; nothing in the client reads them.
- **Friends Entrance (142, collision 13).** Open when public. Friends lists, guild members and the owner
  rule need the entrance's extra (kind 81), which the reader keeps opaque.
- **Machine looks.** `tile_visuals::timed_world_frame` now follows 5.62 `140a64df8` for:
  locks (yours, one you may use, someone else's, and the Builder's Lock restriction row), weather machines
  (lit and blinking when theirs is the active weather; Epoch and Infinity machines by switch), animals and
  other providers (busy after use, ready when grown), dice rolling, the Angry Adventure Gorilla, Solar
  Collector, Fossil Prep Station, Chemsynth Tank, ovens, Geiger Charger, Balloon-O-Matic team, CyBots,
  Howler and Trickster, Spirit Storage and Steam Organ, fossil rocks, Uranium and Ice Crust, World
  Architect, catalog frame lists (`flags2` bits 0, 1 and 5 with the v7/v8 strings, which 336 single-cell items use), the v19 second look, cave and stone backgrounds, lit Art Walls and Field Grass.

## Action table (5.62 catalog)

`Done` is implemented in the client, `Server` means the client only sends the request and shows what the
server answers, `Partial` names what is missing.

| Action | Examples | Status |
| ---: | --- | --- |
| 0, 1 | Fist, Wrench | Done |
| 2, 13, 26 | Doors, Main Door, portals | Done (door research) |
| 3 | Locks | Done; guild-rank access shows as closed |
| 4, 5, 35, 47 | Gems, mystery blocks, piñatas, gift boxes | Server; gift box looks done |
| 6 | Death Spikes | Done (spike support) |
| 7, 24, 108 | Mushroom, bumpers, Lemon Jelly | Done by the parallel change |
| 8, 37 | Consumables, chemicals | Server (use request) |
| 9, 14, 15, 17, 18, 21, 23, 28 | Ordinary blocks, platforms, backgrounds, Art Wall, sheet music | Done; sheet music playback is missing |
| 10 | Signs | Done |
| 11 | Toilet, Cannon, Slot Machine | Partial: look while the effect timer runs; who arms that timer in 5.62 was not found |
| 12, 27 | Switches, checkpoints | Done |
| 16 | Lava | Done |
| 19, 20 | Seeds, clothing | Done |
| 22 | Bubble Wrap, Zen Garden | Done |
| 25, 136 | Cactus, Acid | Done by the parallel change |
| 29, 128 | Ice, Mud, Quicksand | Done (swimming) |
| 31, 32, 39 | Dragon Gate, chests, Laboratory | Done; adventure item state is missing |
| 33, 34, 40, 42, 44, 50, 52–58 | Mailbox, bulletin board, achievement, scoreboard, profile, camera, game blocks, crystals, booths | Server dialogs; looks for 33 done |
| 36 | Dice | Done |
| 38 | Cow, Science Station, ATM | Done |
| 41, 81, 89, 134 | Weather machines | Done |
| 43 | Sungate | Partial: lights by counting active Obelisks, not tracked |
| 45, 70, 126 | Evil Eye, Steam Vent, Storm Cloud | Done by the parallel change; gorilla look here |
| 46 | Heart Monitor | Done |
| 49, 61, 62, 83, 87, 88 | Mannequin, display, vending, shelves, mounts, portraits | Approximate (item coverage note) |
| 51 | Bunny Egg | Done |
| 59 | Spotlight | Missing (light cone) |
| 60 | Fans | Done |
| 63, 64, 109 | Fish tank, fish, training port | Server; tank contents not drawn |
| 65, 82, 90, 91, 93, 96, 98, 100, 103, 110, 113, 119 | Machines above | Done (looks) |
| 66–68, 72–80, 84–86, 92, 94, 95, 97, 99, 101, 102, 104–107, 111, 112, 114–118, 120, 123–125, 129–132, 138, 140, 141 | Remaining dialog machines | Server; native looks already in the dynamic frame resolver where they have one |
| 69, 71, 79 | Steam blocks | Partial: the steam packet (`HandleSteamEvent`, 5.62 `140b3f2a0`) that runs pulses through pipes is missing |
| 122 | Animated decorations | Done |
| 127 | Cracked Stone Slab, Dunking Bucket | Done |
| 135 | Ghost Block | Done (request only) |
| 142 | Friends Entrance | Partial (public only) |
| 144 | Conveyor Belt | Done; the spare atlas cells 16–23 on row 10 of tiles_page17 are not drawn by any code found |
| 145 | Climbing Wall, Climbing Rocks | Done; Adventure Rope Piton (4700) and ancestral climbing items are missing |

## Unresolved

- Who arms the effect timer of actions 11 and 38 in 5.62. The look reads it; it is set nowhere the client
  knows yet. Measure it with a native trace of a Toilet (106) receiving flag 0x40.
- Steam network packets, step-on grass sway (visual effect 37, 720 ms) and step-on particles
  (5102, 7046, 7990, 7444, 5376).
- Ghost Block suppression by the third state mask (avatar `+0x198` bit 0x200), which the server sets through
  a status effect the client does not decode. The client always sends.
- Slab shake (extra `+0x7c` == 2) because that extra kind is not identified.
- None of this is compared with live 5.62. The 2.994 recordings prove 2.994 behaviour only.
