# 5.63 audit: sound effects and music

Date: 2026-12-18. Static analysis of Ghidra program
`/Modern/Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin` (image base `0x140000000`),
with Android 4.13 `libgrowtopia.so` for names. No client was run for this note. Status values
follow `../5.63-audit.md`.

## Method

1. **Strings.** A scan of the raw image found 162 `audio/` strings, all in `.rdata`. None are in
   `.text`. Ghidra's decompiler shows some of them as immediates, as in `OnJump`. The disassembly
   loads them from `.rdata` with RIP-relative `movups`/`movsd`, so the `.rdata` list is complete
   for direct paths.
2. **References.** A brute-force scan for RIP-relative operands that point at each string found
   at least one code reference for all 162. Three (`airy01..03`) are referenced only through a
   pointer table at `0x141a5c9e8`.
3. **Packet cases.** The game-packet handler `0x140564500` dispatches on the first packet byte
   through a jump table at `0x1405683f0` (46 entries). Ghidra cannot recover the table, so the
   cases were read with capstone: 3 at `0x1405650c7`, 8 at `0x140564932`, 12 at `0x140566057`,
   14 at `0x140566fec`, 29 at `0x140564636`.
4. **Items.** Item IDs were named from the installed `items.dat` (version 27, 16622 items,
   SHA-256 `19d38a61…ea8625`).

## Playback functions

| 5.63 | Android name | Finding | Status |
| --- | --- | --- | --- |
| `0x140516a70` | `NetAvatar::PlayPositioned` | Plays at the avatar position (+8, +0xc) | Confirmed by decompilation |
| `0x140563e90` | `GameLogicComponent::PlayPositioned` | Volume = `min(1, 1 − ‖v‖)`. `v.x = (w/2 + cam.x − x) / (w/2 + 192)` and `v.y = (h/2 + cam.y − y) / (h + 192)`, where (w, h) is the viewable world rectangle. Silent at ≤ 0 | **Changed.** `sound::positioned_volume` |

Android `00f9d7e0` has the same formula, with the same asymmetric vertical denominator, and
multiplies the result by `sfx_vol`. Before this change the client played avatar sounds at full
volume wherever the avatar was. Every avatar sound in 5.63 goes through `0x140516a70`: jump,
ouch, burn, scream, splash, slap, whistle and pickup. The client now fades all of them. The
existing timer-driven tile sounds (`take_tile_sounds`) keep their viewport gate. Weather
`terraform.wav` (`0x14055ee10`) does not use `PlayPositioned`.

## Clothing arrays

`OnSetClothing` (`0x140511090`) writes the worn clothing to avatar+0x2d6 (9 × u16). It then calls
`0x140504f50`, which copies it to avatar+0x2c4 and replaces each item through a map at
avatar+0x37c0. That map is a display override. Slots are hat, shirt, pants, feet, face, hand, back,
hair and neck. The order was confirmed from the `clothing_type` of every item ID that `OnJump`
tests.

`OnJump` reads the shown array (+0x2c4) for everything except Mean Machine, which it reads from the
worn array (+0x2dc = feet). The client has one array, and the override map is not modelled (open).

## Sounds

| File | 5.63 function / address | Trigger | Client status |
| --- | --- | --- | --- |
| `jump.wav` | `OnJump` `0x14050eb5b` | Any accepted jump not matched below | **Missing → added** (`sound::jump`) |
| `bloop.wav` | `OnJump` `0x14050e2e3` | Jump while avatar+0x1a9 (in water) | **Missing → added** |
| `lb_sfx1.wav` | `OnJump` `0x14050e330` | Shirt Legendbot-009 (1780), state bit 0x10000 clear | **Missing → added** |
| item `extra_file` | `OnJump` `0x14050e387` / `0x14050e433` | Feet Riding Turkey (7348), then hat Turkey Hat (9132), if the item has audio (`gobble.wav`) | **Missing → added** |
| `bell.wav` | `OnJump` `0x14050e941` | Feet Riding Bell (9134), bit 0x10000 clear | **Missing → added** |
| `chicken2.wav` | `OnJump` `0x14050e9a9` | Feet 5018, 5022, 5210 or 5212, bit 0x10000 clear | **Missing → added** |
| `startopia_jump_thruster.wav` | `OnJump` `0x14050eba2` | Feet 6372, or hand 7696 or 10186 | **Missing → added** |
| (silent) | `OnJump` `0x14050ea5c` | Back 7734 (Dragon Knight's Wings) on its own mid-air jump | Added, simplified (see open questions) |
| `gunshot.wav` | `OnJump` `0x14050eae0` | Worn feet 13258 or 13260 (Mean Machine), bit 0x10000 clear | **Missing → added** |
| — | `OnJump` `0x14050e2bf` | No sound if avatar+0x180 (invisible, via the 2.994 `OnInvis` offset) or state bit 0 | Added |
| (remote jump) | `SetVisualState` `0x140522b17` | Movement flag 0x80 runs `OnJump` for the remote avatar. Flag 0x20 sets +0xe0 (grounded) first | **Missing → added** |
| `glass_hit` / `rock_hit` / `metal_hit` / `wood_damage` | Packet 8, `0x140564e17` | Tile damage, by item material (+8): 1 / 2 / 3 / other. Item is the foreground, or the background when the foreground is 0. Only if the packet's avatar exists | **Missing → added** (`sound::tile_hit`) |
| `switch.wav` | Packet 8, `0x140564d49` | Actions 12, 23 and 122 while tile damage (+0x80) < 8, instead of the hit sound | **Missing → added** |
| (silent) | Packet 8, `0x140564d2a` | Actions 11 and 38 with tile flag 0x40 skip the hit sound | Added |
| `blorb.wav` | Packet 8, `0x140564aed` | Starship Airlock (6398) with flag 0x40, plus 10 particles (not drawn) | Sound added; particles open |
| `punch_glass` / `rock_destroy` / `metal_destroy` / `wood_break` | Packet 3, `0x1405653aa` | Fist (action 0) tile change, if the background changed (otherwise the foreground), by the broken item's material | **Missing → added** (`sound::tile_change`) |
| `tree_plant.wav` / `tile_created.wav` | Packet 3, `0x1405656e3` | Placement: seeds (action 19) plant, anything else creates | **Missing → added**. MAGPLANT remote (action 112) is open |
| `wood_damage.wav` | Packet 12, `0x1405660d2` | Tree packet +8 == 1, at the tile | **Missing → added** |
| `tree_harvest.wav` | Packet 12 → `NetAvatar::OnDestroyedTree` `0x14050d7d0` | Tree packet +8 == −1, at the packet's avatar | **Missing → added** |
| `object_spawn2.wav` | Packet 14, `0x140567401` | Object change by net ID −1 (spawn) or −3 (modify), at packet +0x18. One global 150 ms gap (`0x141b14b48`) | **Missing → added** |
| `object_collect.wav` | `GameLogicComponent::OnActivateObject` `0x140553300` | Local pickup request the backpack accepts, at object + 8 | **Missing → added** |
| `object_collect.wav` | `SetVisualState` `0x140522c4d` | Remote movement flag 0x4000 | **Missing → added** |
| `ouch.wav` | `SetVisualState` `0x140522a7a` (flag 0x10000), `0x14050bb60` (flag 0x10000000) | Hurt and acid | Confirmed, same as client |
| `burn.wav` | `0x14050dc40` (flag 0x40) | Fire hurt | Confirmed |
| `male_scream.wav` | `NetAvatar::OnKilled` `0x14050ee60` (flag 0x100) | Death | Present; branches inside `OnKilled` not re-read |
| `splash.wav` | `AvatarRenderData::OnUpdate` `0x1403da160`, `0x1403df730`, `0x1403e4aa0`, `0x1403d9cc0` | Water crossing | Present; conditions not re-read against 5.63 |
| `whistle.wav` | `AvatarRenderData::OnFurious` `0x1403c29a0` | Emote | Present; not re-read |
| `slap.wav` | `0x1403e47c0` | Emote | Present; not re-read |
| `terraform.wav` | `GameLogicComponent::OnSetCurrentWeather` `0x14055ee10` | Weather change | Present; not re-read |
| `punch.wav` | `AvatarRenderData::OnGotPunched` `0x1403c2a60` | Remote flag 0x1000. Silent when a world tile from `0x140ed71f0` has flag 0x40 (probably a punch jammer). Plays the avatar string at +0x240 instead when it is non-empty | **Missing, open** |
| `door_open.wav` / `teleport.wav` | Packet 29 (`USE_DOOR`), `0x1405647b7` | Packet +0x14 = 0 / 1, at packet +0x18. The client does not handle packet 29 at all | **Missing, open** |
| `punch_miss.wav` | `0x1403d61d0`, `0x1403c42d0` | Weapon and punch-effect visuals | Open |
| `cant_place_tile.wav`, `click.wav` | `LevelTouchComponent::HandleTouchAtWorldCoordinates` `0x14057c170`, `ToolSelectComponent`, `InventoryComponent::OnTouchEnd` | UI feedback | Open (`click.wav` only on the title) |
| `tile_removed.wav` | `0x14057f7b4` (no function in Ghidra) | Unknown | Open |
| `gem_pickup.wav` | `RenderBuxComponent::UpdateTextValues` `0x140587b30` | Gem counter change | Open |
| `change_clothes.wav` | `NetAvatar::OnSetClothing` `0x14051184e` | OnSetClothing argument 5, y component non-zero | Open: the argument layout needs a capture |
| `dialog_open` / `dialog_close` / `dialog_cancel` | `GenericDialogMenuCreate` `0x140741bb0`, `KillGenericDialogMenu` `0x140746e50`, store, help and hub menus | Dialog UI | Open |
| `explode.wav` | `NetAvatar::CheckBombDetonation` `0x1405047d0` | Bombs | Open |
| `gate_open` / `gate_close` / `dry_tick` / `scream` | `WorldRenderer::PickVisualOnTheFly` `0x14046f970` | Tile visuals | Open |
| `door_open` / `door_shut` | `PlayerAdventure::FlipTombGates` `0x14062b780` | Adventure tomb gates | Open |
| Particle sounds (`pop`, `bigboom`, `firework*`, `splat`, `slap`, `wood_damage`…) | `ParticleSystem::Add` `0x1409cf270`, `Particle::Init` `0x1408416b0`, `Particle::Update` `0x140858220` | Particle effects | Open |
| `notes/<instrument>_*` | `0x140455fb0`, `0x140471f30`, `0x14068bde0`, `MusicalWingsRenderObject::PlayNotes` `0x140180e40` | Music blocks, instruments | Open |
| Battle, pet battle and NPC sounds | `HandleBattleEvent` `0x14054e5f0`, `ClientPetBattle::*`, `ClientNPCList::*`, `HandleSteamEvent` `0x140551040` | Minigames | Open |

## Music and ambience

| File (5.63 string) | Function | Client | Status |
| --- | --- | --- | --- |
| `audio/mp3/theme.mp3` | `0x1400397d0`, `0x140b07fa0`, `0x140b399d0`; `AudioManager::IsMainMenuMusic` `0x140c0c0d0` checks `/theme.mp3` and `/theme.ogg` | `audio/ogg/theme.ogg` on the title | Confirmed in substance. The install ships only `audio/ogg/`, so the MP3 path maps to OGG |
| `audio/rain_loop.wav` | `Background_City::Background_City` `0x14025a480` | Weather 5 | String and owner present; the weather-ID mapping was not re-read |
| `audio/wind_loop.wav` | `0x14025bb10`, `Background_Maw` `0x14025e980` | Weather 9 and 12 | Same |
| `audio/mp3/digital_rain.mp3` | `0x14026a540`, `0x140296280` | Weather 42 when music is on | Same |
| `audio/mp3/paddys_day_loop.mp3` | `Background_StPatricks::Init` `0x14027da00` | Weather 37 | Same |
| `audio/mp3/battle_theme_loop.mp3`, `theme4.mp3`, `about_theme.mp3` | Battle, pet battle, about screen | Not implemented | Open |

## Client changes

- `client/src/sound.rs` (new):
  - `positioned_volume`
  - `jump`
  - `tile_hit`
  - `tile_change`
  - `tree`
  - `OBJECT_SPAWN_GAP_MS`
- `avatar.rs`:
  - `pending_sounds` now holds `Cow<'static, str>`, so item audio files can be queued.
  - `Player::jump_sound` runs on every accepted local jump.
  - Remote flag 0x4000 queues `object_collect.wav`.
- `network/session.rs`:
  - New `positioned_sounds` queue.
  - Hooks for packet 0 (remote jump), 3, 8, 12 and 14, and for the local pickup.
- `runtime.rs`: avatar and packet sounds are scaled by `positioned_volume` over the viewable world
  rectangle (camera origin, viewport / zoom).

Tests in `sound::tests` cover:

- The volume formula.
- Every `OnJump` branch.
- Tile hit and break selection.

## Open questions

1. **Dragon Knight's Wings (7734).** The silence test also reads:
   - avatar+0xea (the wings' used flag), +0x148, +0x181/+0x182, +0x208 and +0x1a9;
   - a float pair at +0x1d4 that is "< 0" (unknown).

   The client only silences a 7734 jump that is not from the ground. This is inferred.
2. **Shown-clothing override map** (avatar+0x37c0). It is not modelled. Where it substitutes an
   item, the shown and worn sounds differ.
3. **Remote in-water flag.** For remote jumps the client derives +0x1a9 from the avatar's centre
   tile. That 5.63 maintains +0x1a9 for remote avatars this way is inferred, not traced.
4. **Item fields.** ItemInfo+8 is assumed to be the `items.dat` material byte, and +4 the action
   type. This is inferred from Glass Pane = 1, Rock = 2 and Steel Block = 3 giving
   glass/rock/metal, and from the action values tested.
5. **MAGPLANT 5000 Remote (action 112).** It plants when its stored item is a seed
   (`0x1405529d0` reads `GameLogic+0xdc`). The client always uses `tile_created.wav` for it.
6. **Unread packets and branches.** Packet 29 (`USE_DOOR`) and `OnGotPunched` need packet and
   field captures.
7. **Native comparison.** No native 5.63 run compared the triggers or the fade. All of the above
   is static.
