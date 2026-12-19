# 5.63 audit: network protocol, game packets and tile extras

Started 2026-12-18. Static analysis of the Ghidra program
`Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin` (image base `0x140000000`), with
focused disassembly of the raw dump image (capstone). Status values follow `../5.63-audit.md`.
No original client was run and no live capture was compared in this pass.

**Evidence labels.** *Decompiled* means the 5.63 logic was read (pseudocode or assembly).
*Inferred* means a name or purpose taken from call structure, strings or Android names, without
reading every branch. Android `android-match-*` names are hypotheses.

## Game packet handler

`FUN_140564500` (the type-4 "game packet" handler) first calls `PacketWatcher::OnGamePacket`
(`0x140841100`), then switches on byte 0 of the 56-byte header (`cmp 0x2d; ja default`, jump
table at `0x1405683f0`, dword RVAs). Offsets below are relative to the header start, which is the
client's `Update::payload` (`payload[0]` = type, `+4` net ID, `+8`, `+0xc` flags, `+0x14` delay
or item, `+0x18..+0x28` floats, `+0x2c/+0x30` tile X/Y, `+0x34` extra-data length).

Types that reach the default label are not handled by this function. Most are client-to-server
requests (7, 10, 11, 21, 23-26, 30, 43, 44) or the status packet 2. Classic names are given in
parentheses where the 5.63 logic agrees with them; they are community names, not recovered strings.

| Type | 5.63 target | What 5.63 does | Client | Status |
| --- | --- | --- | --- | --- |
| 0 (state) | `1405645bc` | Finds the net object by `+4` (`1405334d0`/`140533530`) and calls its vtable `+0x28` with the packet | `Movement::read`, remote punch/build animation | **changed**: see *Movement in detail* |
| 1 (call function) | `1405659ca` | `VariantList::SerializeFromMem` over `+0x34` bytes. Logs "Error reading function packet, ignoring" on failure. Drops slot 0 (`140d183f0`, start 1). Net ID −1: delay −1 calls at once, otherwise `CallEntityFunction` (`140cdb750`) with delay `+0x14`. Other net IDs go to that object's component; unknown objects drop the call | `callback_for`, `pending` queue | confirmed; see open question 3 |
| 2 | default | — | — | not a client packet |
| 3 (tile change) | `1405650c7` | World `140ed7280` case 3: `WorldTileMap::SetTile(+0x2c,+0x30,item +0x14)`, seed/sapling flag `+0xc & 0x10`; inventory removal (`PlayerItems::RemoveItem`), break and place sounds | `tile_change_at` | confirmed dispatch; sounds missing |
| 4 (map data) | `140566b6f` | Map load. Logs "MapData is empty!" and "ERROR: Wrong world version: %d, dataSize %d" | `World::parse_for_profile` | confirmed dispatch |
| 5 (tile update) | `140566229` | `Tile::Serialize` of one tile at `+0x2c/+0x30`; `RobotSystem::Reset`; may emit `OnParticleEffect`; `WorldTileMap::UpdateVisuals` | `replace_tile_for_profile` | confirmed dispatch |
| 6 (multiple tiles) | `14056695d` | Loop of tile coordinates plus `Tile::Serialize` | `replace_tiles_for_profile` | confirmed dispatch |
| 8 (tile damage) | `140564932` | World `140ed7280` case 8: damage `+0x14`, flag `+0xc` bit 27, `+8`; item action 0x24 updates the extra with `+3`. Hit sounds and particles | `tile_damage` | confirmed dispatch |
| 9 (inventory) | `140566e20` | `PlayerItems::Serialize` from extra data | `Inventory::read_for_profile` | confirmed dispatch |
| 12 (tree state) | `140566057` | `NetAvatar::OnDestroyedTree`; world `140ed7280` case 12: harvest when `+8 == -1`, otherwise fruit count `+0x14`, flags `+2`/`+3`. Logs "Error handling tree state change" | `tree_change` | confirmed dispatch |
| 13 (modify inventory) | `140565ca9` | `PlayerItems::RemoveItem` / `AddItem` and quick-slot refresh | `Inventory::apply_delta` | **confirmed**: item `+0x14`, remove count byte 2, add count byte 3; an emptied stack refreshes the inventory UI (`140578530`) |
| 14 (object change) | `140566fec` | Dropped objects: world `140ed7280` case 14 → `1406b8e90`. Logs "Bad object change request: %d"; pickup goes to `AddItem`; spawn sound `object_spawn2.wav` | `object_change` | confirmed dispatch |
| 15 (lock) | `140565f9d` | `140ed7280` → `1406bc560`: lock at `+0x2c/+0x30`, item `+0x14`, owner `+4`; `+8` u16 tile indices in extra data each get the lock reference | `apply_lock_for_profile` | **confirmed** (decompiled) |
| 16 (item database) | `1405679bd` | `ItemInfoManager::LoadFromMem`, writes `items.dat` | `item_download::decode` | confirmed dispatch |
| 17 (particle effect) | `140567cde` → `140569a20` | Builds `OnParticleEffect(uint id, vec2 +0x18, float +0x28, float +0x20)` and schedules it with delay `+0x14`. `id` is `+4`, or `(int)` float `+0x24` when `NetGame+0xdc0 >= 44` | Ignored before this audit | **changed**: implemented, test `packet_17_schedules_a_particle_effect_from_header_fields` |
| 18 (icon state) | `140565fe1` | Avatar `+4`: stores int `+0x2c` at avatar `+0x18c` (`140511e40`) | Ignored | missing (needs typing/icon rendering) |
| 19 (item effect) | `140567ea3` → `140569590` | Byte `+3 == 7`: schedules `OnItemEffect(uint +3, int +0x2c, int +0x30, vec2 +0x18, string from extra data, int +8)` with delay `+0x14`. Otherwise it calls `140569840` directly | Ignored; no `OnItemEffect` | missing |
| 20 (character state) | `1405658f2` → `140521790` | See below | `apply_character_state` | **changed**: flag reset added, test `character_state_clears_extra_jump_mods` |
| 22 (ping request) | `140567613` | Builds a reply from local-player state and `SendPacketRaw` | `modern559_ping::reply` | **confirmed**, one clamp fixed; see *Ping reply* |
| 27 (battle join) | `140567ebe` | Battle team chat lines ("You joined the …", `BattleTeamName`) | Ignored | missing |
| 28 (battle event) | `1405682dd` | `GameLogicComponent::HandleBattleEvent` | Ignored | missing |
| 29 (use door) | `140564636` | Avatar `+4`: position from `+0x18`. For the local player, zoom camera (`GameLogicComponent::OnZoomCamera`). Sound by subtype: 0 `door_open.wav`, 1 `teleport.wav` | Ignored | missing |
| 31 (fishing) | `1405682f8` → `140550320` | Avatar `+4`: `AvatarRenderData::OnFishing(byte +3 == 0 start / 2 stop, +0x2c, +0x30)` | Ignored | missing |
| 32 (steam) | `140568313` | `GameLogicComponent::HandleSteamEvent` | Ignored | missing |
| 33 (pet battle) | `14056832e` | `GameLogicComponent::HandlePetBattleEvent` | Ignored | missing |
| 34 (NPC) | `140568361` → `140550390` | NPC list, switch on byte `+3` (0-11). 0 loads a list from extra data (`1408228f0`). 1-4, 6, 7 and 9-11 call `ClientNPCList::GotPacket(type +3, id +2, kind +1, from +0x18/+0x1c, to +0x20/+0x24, +0x28, +0x2c, +0x30)`. 5 is an NPC hit on avatar `+0x2c`: particle 0xcc and, for the local player in state 0x1a, `NetAvatar::OnTouchedDeadly`. 8 is ignored | `update_tracks` keeps byte-3 == 3 segments and extra-data tables as "motion tracks" | partly: the client's tracks are NPC records; other NPC types ignored |
| 35 (special event) | `140568379` | `GameLogicComponent::HandleSpecialEvent` | Ignored | missing |
| 36 (particle effect V2) | `140567dda` → `140569bc0` | Same shape as 17 with id `+4`: `OnParticleEffectV2(uint, vec2 +0x18, float +0x28, float +0x20)`, delay `+0x14` | Ignored; no `OnParticleEffectV2` | missing |
| 37 (arrow to item) | `140568391` → `1405502b0` | When `+4 != 0`: stores byte `+1` and `+4` in the world object (`+0x41e8`/`+0x41e4`), then toggles `1406ea020` | Ignored | missing |
| 38 (select tile index) | `1405683a9` → `140550d90` | World `+0x4240`: `14068d5c0(+4, …, now + 30000)`; with extra data, `14068d520` | Ignored | missing |
| 39 (player tribute) | `1405677f9` | `PlayerTributeManager::LoadFromMem`, writes `player_tribute.dat` | Ignored | missing |
| 40 (FTUE quick slot) | `140565ebd` | Item `+0x14`; unless its action is 0x14, puts it in the first empty quick slot 1-3 (`140688750`) | Ignored | missing |
| 41 (PvE NPC) | `1405683c1` → `140550930` | Byte `+3 == 0`: NPC `+0x14` update (`140625ba0`, `+0x28`, `+0x18/+0x1c`). `== 1`: `PVE_NPC_Manager::ToggleBossSwitch` | Ignored | missing |
| 42 (PvP card battle) | `140568349` → `1405509a0` | Switch on byte `+3` (0-0x63) into the card-battle UI (`ClientPvpCardVisualsBattle_Init` …) | Ignored | missing |
| 45 (extra mods) | `140565953` → `140521750` | Jump flags from extra-data byte 0 | `apply_jump_flags` | confirmed earlier (`../jump-5.63.md`) |

### Packet 20 in detail (`0x140521790`, decompiled)

The handler finds the avatar by `+4` and then:

- **Stored fields.** `+0x14` → avatar `+0x190`. `+0xc` flags → `+0x194`; a change of bit 10
  calls `AvatarRenderData::OnClothingModified`. `+0x10` → `+0x204`, clamped to at least 0.01
  and at most a constant pair at `0x141b14770`. Floats `+0x18/+0x1c/+0x20/+0x24` set four
  `A + B/2` parameter pairs. Byte `+1` → `+0x1ac`. `+0x2c`, `+0x30` and `+8` → `+0x19c`,
  `+0x1a0` and `+0x1a4`. For the local avatar only, bytes `+3`/`+2` minus 0x80 become the punch
  and build reach modifiers.
- **Reset.** It zeroes `+0xc8` (jump charge), `+0x1b0` (8 bytes, including the packet-45 flags
  `+0x1b1`/`+0x1b2`), `+0x1b8..+0x1bb`, `+0x1bc` (8 bytes) and `+0x1c8`. So every packet 20
  cancels the extra mods of packet 45 until the server resends them. The client now clears
  `charge_jump` and the jump charge.
- **Clamps (re-read).** The constant pair at `0x141b14770` is 9143.66 − 16287.32 / 2 = 1000.
  `+0x10` and `+0x20` are both kept between 0.01 and 1000. The client capped only `+0x10`; it
  now caps the speed limit `+0x20` too (`character_state_clamps_speed_and_stops_rising_when_gravity_flips`).
- **Gravity flip.** When the stored gravity (`+0x1d4`) is positive and the new `+0x24` is
  negative, an upward velocity (`+0xfc`, the y half of the `+0xec`/`+0xfc` velocity pair) is
  zeroed. Fixed in the same commit.
- **Reach.** Bytes `+3`/`+2` update the reach modifiers only for an avatar without a packet
  receiver (`+0x128`). `OnSpawn` attaches a receiver (`1405223f0`, 0xc8-byte object) only to
  remote avatars, so this is the local player, as the client assumes.
- **Not used by the client.** Byte `+1` (stored at `+0x1ac`; `HandleTouchAtWorldCoordinates`
  treats `+0x1ac == 18` as a special empty-hand touch), `+8`, `+0x2c` and `+0x30`.

### Ping reply (packet 22, `0x140567613`, re-read)

The 0x38-byte reply struct (type 21) holds: `+2` avatar `+0xdc`, the most air jumps, kept as
`max(+0xdc, +0xd0)` on landing (`0x140517ded`); `+3` avatar `+0x290` when positive; `+4`
avatar `+0x190`; `+8` the string hash of the decimal challenge `+0x14`; `+0x14` a clock from
`14081d340`; `+0x18`/`+0x1c` the punch and build reach (`(modifier + 2) * 32`); `+0x20` the
gravity; `+0x24` the clamped speed limit. The avatar fields stay zero without a local player.
The client matched all of this except the speed clamp, which is fixed.

### Movement in detail (packet 0 and the local sender, re-read)

- **Receive.** `AvatarPacketReceiver::OnNetPacket` (`1404f1f90`) drops a packet whose type byte
  is not 0. It stores the packet as the latest state and its arrival time. With flag 4 it also
  makes the packet the previous state and places the avatar. Otherwise the previous state
  becomes the avatar's current visual state (`GetVisualState` `14050aea0`, position rounded
  with `floor(x + 0.5)`), keeping only the packet's flags and tile.
- **Interpolate.** `AvatarPacketReceiver::OnUpdate` (`1404f2220`) lerps the position from the
  previous state toward the packet with t = elapsed / 200 ms (100 ms when world `+0x220` is
  25, `14054e3d0`). Past 100 px or t > 1.2 the previous state becomes the packet (`1404f1c80`).
  `SetVisualState` (`140522900`) stores the offset to the target in `+0x14c`/`+0x150` and takes
  the packet's velocity only while the packet is under 1000 ms old.
- **Move.** At `0x140516196`, a remote avatar whose rectangle overlaps the camera view moves by
  that offset through the pixel mover (`1405325a0`, sub-pixel remainder cleared first), so walls
  stop it, and then runs `ProcessTileWeAreDirectlyOverForTileEffects`. Ghosts (state bit 1) and
  off-screen avatars move by the offset directly.
- **Client before.** It set the position straight to the lerped value, took the previous
  y velocity between packets, used the unrounded position and snapped on flag 0x100 as well (5.63
  places the avatar on 0x100 in `SetVisualState`, so that part was equivalent). **Changed**:
  remote avatars now follow through `sweep` on screen, with the rounded previous state and the
  packet velocity (`on_screen_remotes_follow_through_the_pixel_mover`). The session gets the
  camera rectangle from the runtime each frame.
- **Send.** `AvatarPacketSender::OnUpdate` (`1404f2600`) waits for the 200 ms slot unless the
  pending avatar flags hold 0x800 (punch, build, death, respawn) or `+0x8f` is set. It always
  takes `GetVisualState`, which clears the pending flags, tile and item. An unchanged state
  without flags 0x40, 0x100, 0x200, 0x400, 0x2000, 0x4000, 0x10000, 0x400000, 0x800000 or
  0x10000000 is sent once more, reliably, then not again. A changed state is unreliable unless
  it is the first one (`+0x8c`, set by the constructor `1404f2560`, adds flag 4). `+0x8f` is set
  by `ProcessTileWeAreOverLocalOrNot` (`0x14051c3e0`) 2000 ms after the last changed state when
  the item below the centre tile has collision type 0 (ItemInfo `+0x6c`, read by
  `ItemInfo::Serialize` `140674440`) or action 6, 7, 24 or 108, or the centre tile is 3498 with
  flag 0x40. **Changed**: the client sent hurt, pickup and spring flags at once, resent
  unchanged moving states every slot, and resent idle states every 2 s everywhere
  (`modern_idle_pair_resends_and_reliability_preserve_recorded_shape`,
  `modern_unchanged_moving_state_is_duplicated_once`).


### Packet 17 and `server_data.php` `proto`

The effect ID source depends on `NetGame+0xdc0`, which is 0 at construction (`14038ee18`). Its
only writer is `14039b820`. That writer is called from the discovery-response parser
(`140b08c6c`, near "Using beta files"), when the key is the five-byte string `proto`. The private
discovery path now parses `proto` (`discovery::Located::proto` → `ConnectionOptions::server_proto`).
The live official-login route does not forward it yet, so live sessions use 0, the native default
when the key is absent.

## Variant callbacks

Inside a type-1 packet, slot 0 names the function and is dropped before the call. Strings in
the dump's `.rdata` and `movabs` immediates name about 260 `On…` functions. Many are UI events
(`OnTouchStart`, `OnOverMove`, …) and not network callbacks. **Inferred:** the list was not split
by the function map that registers network callbacks.

The client handles these callbacks: `OnSuperMainStartAcceptLogon…`, `OnSendToServer`,
`OnRequestWorldSelectMenu`, `OnFailedToEnterWorld`, `OnDialogRequest(RML)`, `OnConsoleMessage`,
`OnTextOverlay`, `OnAddNotification`, `OnTalkBubble`, `OnSpawn`, `OnRemove`, `OnSetPos`,
`OnSetClothing`, `OnSetFreezeState`, `OnKilled`, `OnInvis`, `OnNameChanged`, `OnChangeSkin`,
`OnSetCurrentWeather`, `OnSetBaseWeather`, `OnParticleEffect`, `OnPlayPositioned`, `OnZoomCamera`,
`OnSetBux`, `OnAction`, `OnEquipNewItem`, `OnSetItemTransform`, `OnClearItemTransforms`,
`OnBillboardChange`, `OnGuildDataChanged`, `OnSetFriendOfWorldOwner`, `OnSetRoleSkinsAndIcons`,
`OnSetRoleSkinsAndTitles`, `OnSetNpcXMLIndexes`, `OnOverrideGDPRFromServer`, `OnCountryState`,
`OnTransmutateLinkDataModified`, `OnStartTrade`, `OnTradeStatus`, `OnForceTradeEnd`,
`OnStoreRequest`, `OnStorePurchaseResult`, `SetHasGrowID`, `GrowIDChanged`.

5.63 names with plausible server origin that the client ignores (**missing**, per-callback
logic not read): `OnParticleEffectV2`, `OnItemEffect`, `OnSetMissionTimer`, `OnCountdownStart`,
`OnCountdownEnd`, `OnEndMission`, `OnRaceStart`, `OnRaceEnd`, `OnDisguiseChanged`,
`OnChangeDeathAnim`, `OnChangeRespawnAnim`, `OnChangePureBeingMode`, `OnChangeRoleIcon`,
`OnChangeRoleSkin`, `OnEmoticonDataChanged`, `OnFactionDataChanged`, `OnSetFeatureEnableFlags`,
`OnSetSpikeCheck`, `OnSetPearl`, `OnSetVouchers`, `OnSetDungeonSouls`, `OnSetDungeonToken`,
`OnSetDungeonWorldInfo`, `OnSetDungeonXMLIndexes`, `OnDungeonRankData`, `OnPersistentNPCMessage`,
`OnClearNPCMessage`, `OnCorrectNPCPos`, `OnNPCDamageFromServer`, `OnUpdatePVENPC`,
`OnActivatePVENPCManager`, `OnDeactivatePVENPCManager`, `OnTutorialArrow`,
`OnClearTutorialArrow`, `OnClearAllTutorialArrows`, `OnStatusUpdate`, `OnTodaysDate`,
`OnDataConfig`, `OnSDBroadcast`, `OnPlayerLeveledUp`, `OnAchievementCompleted`,
`OnAchievementProgress`, `OnAchievementListLogon`, `OnWorldLockStorageResponse`,
`OnRedirectServer`, `OnUpdateRespawnTimeout`, `OnDisabledParticleList`, `OnSetBetaMode`,
`OnEquipTag`, `OnAddRemoveItemTag`, `OnFavItemUpdated`, `OnSendFavItemsList`,
`OnWeatherMachineChanged`, `OnPaintTile`, `OnTileBePaintballed`, `OnAvatarBePaintBalled`.

## Tile extras (`TileExtra::Serialize`, `0x1406adc70`, decompiled per case)

The type byte is at extra `+8`. Types above 0x52 log an error. The switch covers `type − 1` in
0..0x50 (jump table `0x1406b3790`, types 1-81). Type 82 and anything unmapped fall to the
shared tail. A sixth argument (stack `+0x5d8`) skips server-only fields. Types 34, 45, 51, 52,
58, 59 and 74 write nothing on the network path, and 20, 24, 37 and 55 write less. That matches
the client's zero-length network layouts.

Field widths were read from the serializer helpers: `1404da530`/`1404da5c0` u8, `1405474a0` u16,
`1405474d0`/`140673af0`/`140673b20` u32, `MemorySerialize` u16-length string. Vectors are a u32
count with elements.

| Type | 5.63 network layout | Client (`modern_extra.rs` / `world.rs`) | Status |
| --- | --- | --- | --- |
| 81 Friends Entrance | u32 (`+0xc`) + u32 (`+0x7c`) | u32, 2 bytes, u16-counted u32 list | **changed**: now 8 bytes. Test case updated in `modern_extra_boundaries_and_replacements` |
| 8, 16, 66 | u8 | 1 | confirmed |
| 10, 18, 26, 30, 60 | u32 + u8 (order varies) | 5 | confirmed |
| 15, 23, 27, 38-41, 50, 57, 73, 78, 79 | u32 | 4 | confirmed |
| 21, 47 | string, u32, u8 | text + 5 | confirmed |
| 22, 29, 46, 65, 82 | nothing (29 only stamps a time) | 0 | confirmed |
| 24 | u32 (`+0x70`) + u32 (`+0xc`) | 8 | confirmed |
| 25 | u8 + u32 vector, any count | 1 + list | **changed**: the client rejected odd counts; 5.63 does not |
| 28 | u8, u32, u8 | 6 | confirmed |
| 31 | u8, string, u32 ×3, u8; then u32 ×4 from the `+0xc0` record, which Init creates only for action 72 (Silkworm 3316) | 1 + text + 13, +16 for action 72 | **changed**: was 29 for every action |
| 32 | u32 vector | list | confirmed |
| 33 | string only for one foreground | text if fg 3394 | confirmed (item check not re-read) |
| 34, 45, 51, 52, 58, 59, 74 | nothing on network | 0 | confirmed |
| 35, 75 | u32 + string | 4 + text | confirmed |
| 36 | string + 3 × u32 | text + 12 | confirmed |
| 37 | string, u32 count, u32 `+0x74`, then the count's words; another string only off-network for world > 0x17 | text + list + 4 | length confirmed. **Gap:** the client keeps the word after the list, 5.63 puts it before the elements; nothing reads type-37 bytes yet |
| 42 | u8; then u32 ×3 if world > 18, u32 ×2 if world > 19 (network) | 21 | confirmed for world 27/28 |
| 43, 69, 70 | 4 × u32 | 16 | confirmed |
| 44 | u8, u32, vector | 5 + list | confirmed |
| 49 | u32, u32, u8 | 9 | confirmed |
| 53, 80 | 2 × u32 | 8 | confirmed |
| 54, 64 | string | text | confirmed |
| 56 | string + u32 | text + 4 | confirmed |
| 61 | Only with the `+0xc8` record (Init: action 109, Training Port 5530): u32, u8, u8, u32, 6 × u32, u8 | 35 for action 109, else 0 | **changed**: was 35 for every action |
| 62 | Only with the `+0xd0` record (Init: action 111, MAGPLANT 5000 / Gaia's Beacon / Unstable Tesseract): u32, u32, u8, u8, then u32 on the network path | 14 for action 111, else 0 | **changed**: was 14 for every action |
| 63 | Vector of {u32, u8, u32, u32, string}, then u32 + u32 | 13 + text per entry, then 8 | confirmed |
| 67, 77 | u32 + vector | 4 + list | confirmed |
| 68 | u32, string, string, vector | same | confirmed |
| 71 | 3 × u32, u32 (world ≥ 8), then u32, u32, u8, u8 only with the `+0xd0` record (Init: action 125, Techno-Organic Engine 6954), then 2 × u32 | 16 + (10 if action 125) + 8 | confirmed |
| 72 | 3 × u32 | 12 | confirmed |
| 1 | Network: one string (`+0x30` for doors 1682, 4718, 11136, else `+0x10`), u8 | text + u8 | confirmed |
| 2 | string (`+0x50` instead for one item check `14069a4b0`), u32 | text + 4 | confirmed |
| 3 | u8, u32, u32 vector, u32 (world > 11), u32 (world > 12) | u8, u32, list, 8 | confirmed |
| 4 | u32, u8 | 5 | confirmed |
| 6, 7, 12, 13 | three strings, u8 | 3 texts + 1 | confirmed |
| 9 | u32; a second u32 for 5318, or 10656 when world > 16 | 4, 8 for 5318/10656 | confirmed |
| 11 | u32 + string | u32 + text | confirmed |
| 14 | string, u8, u32, 18 bytes of nine u16 IDs, then u32 ×2 when the `+0xb0` look record exists (Init: action 49, mannequins) and an ID is 5712 or 10044 (`1406adba0`, world ≥ 4) | text + 5 + 18 + 8 if action 49 and a look ID | **changed**: the look words were read for every action |
| 19 | 18 bytes | 18 | confirmed |
| 20 | string; the vector only off-network | text | confirmed |
| 48 | string, u32 ×4, three u16 IDs (slots 4, 0, 7), u32 ×2 when the action-88 look record exists and an ID is 5712/10044, u32 (world > 8), string when world > 22 and slot 0 is 12958 (look record required) | same, gated on action 88 | **changed**: the look words and hat-12958 text were read for every action |
| 55 | u32, u32 vector (any count), u32, u64 (world > 13) | 4 + list + 12 | confirmed |
| 76 | Only with the `+0xf0` record (Init: action 133): three forms of 25 words (100 bytes) and a vector of 8-byte pairs | 3 × (100 + list) for action 133 | confirmed; no item has action 133 in the current items.dat |
| 5, 17, 46, 65, 82 | not in the switch | 0 | confirmed |
| Others (21-81 not listed above) | read case by case on 2026-12-19 | `modern_extra.rs` | confirmed; every case of `1406adc70` has now been compared |

**`param_8`.** The tile serializer `14069bde0` passes its own stack word `[rsp+0xb0]` (the
caller's `[rsp+0x30]`). On world load (`0x140566aeb`) that is world `+0x110 → +2`, the world
version, the same value as `param_5+2`. The client accepts only versions 27 and 28, so every
version gate above is satisfied. **Gap:** on the tile-change path (`0x14056646d`) the word comes
from the packet handler's `[rsp+0xb2]`, which was not traced.

**Init (`TileExtra::Init`, `0x1406acb90`).** Its argument is the item action. It maps actions to
types and allocates the optional records: `+0xb0` for actions 49, 55 and 88, `+0xc0` for 72,
`+0xc8` for 109, `+0xd0` for 111 and 125, `+0xf0` for 133. Actions and items were checked in the
local native `items.dat` (v27, 16622 records). **Gap:** the client does not create default
extras from Init when a tile is placed locally; it only parses server data.

**Shared tail (`0x1406b3384`, decompiled).** For a tile whose item has flag `0x200` (checked by
`1406ac700`), the guild trailer follows: a u8 (except item 5814), then 4 × u32. Otherwise Data
Starship Hull 6546 writes 6 × u32 when world > 4, plus one u32 when world > 14; that is 28 bytes
on v27/v28. A type-42 extra adds `1406aa550` only off-network. Both trailers match the client
(`world.rs` guild trailer and hull block).

## Open questions

1. **Live `proto`.** Does live `server_data.php` send `proto`, and with what value? If it is
   44 or more, live packet 17 reads its effect ID from `+0x24`, and the official-login route must
   forward the key (`official_login::discover` → `Route`).
2. **Sub-object gate of types 62 and 71 (resolved).** `TileExtra::Init` allocates `+0xd0` only
   for actions 111 and 125; types 14, 31, 48, 61 and 62 are now gated the same way (see the
   table).
3. **Callback delay semantics (resolved).** 5.63 calls a type-1 callback at once only when the
   delay is −1; any other delay, 0 included, goes through the message manager. The modern
   client now queues every other delay and runs it in `tick`, after the poll's received
   packets (`modern_callbacks_run_at_once_only_for_delay_minus_one`). **Gap:** a callback for
   an unknown net ID is dropped in 5.63; the client still routes some (`OnSpawn` with −1 is
   unaffected). The exact message-manager ordering against other per-frame work was not traced.
4. **Packet 34 NPC semantics.** The client's "motion tracks" are `ClientNPCList` records. Their
   rendering and the other NPC subtypes (hit, load list, removal) are not implemented.
5. **Packet 45 bits 1-2 and packet 20 fields** `+1`, `+8`, `+0x2c`, `+0x30`: still not identified.
6. **Re-read in the second pass:** movement (0), the ping reply (22), the inventory delta (13)
   and tile change (3). The "seed flag" `+0xc & 0x10` of packet 3 is the flip bit for flippable
   items; see `gameplay.md`.
7. **Movement gaps (not implemented).**
   - World `+0x220` = 25 halves the interpolation time to 100 ms and disables the local sender
     (`1405522c0`). The world field is not identified.
   - When `140552a30` holds, remote packets bypass interpolation (`140522d20`). The condition
     (`140ed7680`) is not identified.
   - The on-screen test also requires App `+0xd80` ≥ 0.1. The field is not identified; the
     client assumes it holds.
   - Remote avatars do not run tile effects (`ProcessTileWeAreDirectlyOverForTileEffects`
     `14051b730`), and the client has none of its per-item effect timers (items 4698, 5238,
     5666, 10208, 6402, 7116, 8526, 8712, 5240, 7286 and 7524).
   - The 5.62 capture shows a pair of idle states every ~2 s while grounded (`#353..389`). 5.63
     forces that only over a non-solid or special tile below the avatar. The floor under the
     captured position is not known, so a live 5.63 capture should confirm the rule.
   - The sender returns while avatar `+0x1aa` is set and `+0x140` is non-zero; neither field is
     identified.
   - Header `+0x10` comes from `140dd0290`, which is 0 unless an input mode and a flag at
     `+0x8c` of the App sub-object `+0xe88` hold. The client always sends 0.
   - OnSetPos in the client still sends at once with flag 4. The 5.63 OnSetPos send path was
     not traced.
   - Each `ProcessTileWeAreOverLocalOrNot` particle and timer (items 5102, 7046, 7990, 7444, 13138, 9614 and others) is
     missing.

## Reproduction

Read the jump tables as dword RVAs added to `0x140000000`. Map virtual addresses to file
offsets with the PE section headers of the private dump image under
`%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.63-runtime\snapshot-20261217T153153340Z\`. Name
callees from `match\matches-apply.tsv` and `match\round2.tsv`. The scripts used are private
scratch helpers, not kept in the repository.
