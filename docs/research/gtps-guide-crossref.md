# Cross-reference: independent gtps-guide (2026-12-17)

Source: `references/gtps-guide` (clone of github.com/voidkle/gtps-guide, commit 0db2467; ignored by git).
Its license allows unmodified redistribution only, so this note records facts and pointers, not copied text.

## What the guide is

- Static analysis of the **5.60 Android arm64** `libgrowtopia.so` (build 426, protocol 227), plus the
  gurotopia and GrowServer private servers. No Windows build and no live capture.
- Covers 215 server functions, 47 game packet types, 87 client actions, items.dat v27, world data
  up to version 27, 83 tile extra types, the official login flow, dialog elements and server text commands.
- Android addresses in it are not Windows layout evidence. Wire formats are platform-independent but
  5.60 → 5.63 drift is possible, so each item below is a **hypothesis until matched against a 5.62/5.63
  capture** (status: unverified against our captures unless stated).

## Status

The world parser fix (2026-12-17) applied the tile extra, guild trailer, starship and component findings below;
see item-coverage.md for evidence status. The ping reply and packet 0x14 reach were applied the same day
(see "Ping reply status"). Packets 0x06 and 0x0f were added the same day (see "Tile list and lock
status"). The other unhandled packets and functions are still open.

## Findings that fill our gaps

### Tile extras (client/src/modern_extra.rs, docs/research/item-coverage.md)

item-coverage.md lists kinds 5-7, 12-13, 29, 46, 64, 70-71, 76, 78 and >81 as unresolved. The guide gives all:

| Kind | Guide layout from the server |
|---|---|
| 5, 17, 29, 46, 65, 82 | no own bytes (29 Giving Tree Stump; 46 unused; 65 fallback type; 82 accepted, no case) |
| 6, 7, 12, 13 | mailbox / bulletin / donation / toybox: str, str, str, u8 |
| 64 Lucky Token | str |
| 70 Heart of Gaia | same 16 bytes as 69 |
| 71 Techno-Organic Engine | 16 + (u32, u32, u8, u8 only if fg action 125) + u32, u32 |
| 76 PvE NPC | 3 × (25 × u32, u32 n, n × (u32,u32)), only if fg action 133 |
| 78 Completionist | u32 |
| >82 | client logs "Bad type" |

Conflicts and missing conditions in our layouts (ours came from GrowtopiaBot):

- **65 = guild trailer, not a fixed 17-byte type.** Guide: items with flags2 `0x200` (GUILD_ITEM) get a common
  trailer after *any* extra: u8 (omitted for Guild Lock 5814) + 4 × u32 = 17 bytes. Type 65 has no own bytes,
  so "65 → 17" is that trailer. Our modern path applies the trailer only for kind 65; the legacy path already
  applies it generally. Guild doors, signs, flags and the Guild Lock on 5.62 likely desync.
- **Data Starship Hull 6546** (kind 42): 6 × u32 (world ≥ 5) + u32 (world ≥ 15) trailer. Not handled.
- **75 Angelic Counting Cloud:** guide reads u32 + u16-length string; ours/GrowtopiaBot reads a state-dependent
  2 or 3 bytes, which only agrees for strings of length 0 or 1.
- **63 Robot:** each command entry ends with a u16-length string; ours assumes a fixed 15-byte stride (empty string).
- **81 Friends Entrance:** guide 5.60 reads 2 × u32; ours reads u32, 2 bytes, u16-counted u32 list. These agree only
  for an empty list. Possibly a post-5.60 change; needs a populated capture.
- **9 Provider:** extra u32 also for Winterfest Calendar 2017 (5318), not only Well of Love 10656.
- **14 Mannequin / 48 Portrait:** extra 2 × u32 when a slot holds 5712 or 10044 (world ≥ 4 / > 3). Not handled.
- **31 Silkworm:** last 16 bytes only when the tile's item is Silkworm 3316.

### Tile components (world version ≥ 21)

After the extra, items with a component carry `u32 len` + CBOR JSON (`nlohmann::from_cbor`), regardless of the
extra flag. We only special-case Auction Block 15546 when it has no extra. Guide list: Battle Pet Cage 3548 (v24+),
Operating Table 14662, Auto Surgeon 14666, Party Projector 15376, Auction Block 15546, Concert Lights 16094,
Bountiful roots 8624..8714 step 6 (v25+). Offering Table 12598 and Reception Desk 14668 are saved-copy only.
Our parser would mis-step on any of the others.

### World footer

Our 16-byte suffix matches: base weather, **terraform type** (+2), current weather, u16, u32, and u32 for v ≥ 27.
Terraform type 25 makes the client send movement every 100 ms instead of 200 ms. The guide also names tile flag bits
(0x04 WAS_SPLICED … 0x8000 PAINTED_BLUE) and 70+ weather ids. Our v28 6-byte tail is newer than the guide.

### Ping reply (client/src/network/modern559_ping.rs)

Guide's decompiled 0x16 handler disagrees with our capture-derived reply:

| Reply field | Guide | Ours |
|---|---|---|
| byte 2 | most air jumps without landing this world visit (avatar+0xcc) | `dialog_open` (inferred) |
| byte 3 | last failed integrity-check code (1-28) | 0 |
| netID | state bits = itemID of the last 0x14 for us | 0 |
| posX / posY | (punch bonus + 2) × 32 / (build bonus + 2) × 32 from the last 0x14 | constant 64 |
| speedX / speedY | last 0x14 speedY / speedX | same (agrees) |

Our five captures probably all had zero air jumps and default reach, so they could not separate these.

#### Ping reply status (2026-12-17)

Implemented in `client/src/network/session/modern559_ping.rs` and `avatar_updates.rs`: byte 2 is the avatar's air-jump record
(`Player::air_jump_record`), byte 3 an integrity code (always 0 here), netID the local avatar's state bits, and
posX/posY (server modifier + 2) × 32. Checked against the October 2026 capture (pid24316):

- Both type-20 packets for the local avatar (seq 79, 849) carry header bytes 2 and 3 = 0x80 and itemID 0. All five
  replies have netID 0 and reach 64/64, which agrees.
- **Unresolved:** the reply at seq 471 has byte 2 = 1 while a store dialog was open (OnStoreRequest at 465/468).
  No jump in the movement packets clearly starts in mid-air before it. This was the basis of the old
  `dialog_open` reading; under the guide's reading the native client must have counted one jump that our rule
  does not (a ledge or coyote jump is a candidate). The 5.63 Windows handler has not been located: Ghidra
  scripting is disabled and the runtime snapshot is unnamed. Confirm with a fresh capture that jumps off a
  ledge with no dialog open, and one with a dialog open and no jumps.
- Counting rule used (5.60, `0x13045d4`/`0x12f9fd0`): a jump that starts off the ground and off a ledge, is not a
  water stroke, is not granted by state bit 2 (worn double-jump items) or a reset block, adds to the run; landing
  keeps the maximum. Jumps added by the mod menu's extra air jumps are counted, as the native client would.

### Packet 0x14 (set character state) reach bytes

Byte 3 − 0x80 is extra Fist reach and byte 2 − 0x80 extra reach for all other items, both in tiles over a base of 2.
We use a fixed 2 tiles (`network/diagnostics.rs`) and ignore those bytes, so server-granted reach is lost.
Bit 0x400 of `flags` rebuilds the look; `targetNetID`, `tileX`, `tileY` are colour values.

### Packet types we ignore

We handle 0, 1, 3, 4, 5, 8, 9, 12, 13, 14, 16, 20, 22, 34. The guide documents handlers for, among others:

- **0x06** multiple tile updates (`i32 x, i32 y, tile record` until x = −1). Missing means lost tile changes.
- **0x0f** lock placed: owner, foreground and a u32 list of covered tile indices.
- **0x11 / 0x24** particle effects, **0x13** item effect, **0x1d** use door (position, sound 0 door / 1 teleport, camera),
  **0x1f** fishing start/stop, **0x12** icon state (busy_chatting / busy_brb over the head).
- **0x2d** extra mods byte: bit 0 charged jump (charge up to 1 s, jump × 1.25), plus more bits: movement-relevant.
- **0x22** is NPC control (ghosts, beach enemies, XML NPCs; commands 0-11). This likely identifies our
  unidentified "subtype-34 motion tracks" in `world.rs`.
- Client-sent: **0x17** (another player's punch hit you), **0x2e** (landing on a Ghost Block, action 135).

#### Tile list and lock status (2026-12-17)

`World::replace_tiles_for_profile` (0x06) parses every `x, y, tile record` up to `x = -1` before committing any
of them and rejects out-of-world positions, a missing terminator and trailing bytes. Native has no such checks
and would desync or freeze. `World::apply_lock_for_profile` (0x0f) replaces the lock extra only when the owner
differs, releases the lock's old area (parent 0, flag 0x02 off) and claims the listed u16 indices (parent = lock,
flag 0x02 on). A bad index rejects the whole packet. Both run on both profiles; the session logs
`tile list updated` and `lock placed` events.

Live check, 2026-12-17, live 5.63 server, this client: BUYWINGS (about 30 players, 60 s), START (sent to START3)
and the user's world-locked JJNYO all loaded with no parser errors and no rejected maps. Neither packet arrived
during those visits. 0x06 still has synthetic-test evidence only.

0x0f confirmed live the same day: the user placed a Small Lock (202) in a new unlocked world, and the client
logged `lock placed tile=[93, 22] item=202 area=10` with no error and stayed in the world. A Small Lock covers
10 tiles, which matches the area count. The native client then draws a border around the locked area
(Android 4.13 symbol `WorldRenderer::DrawLockAreas(std::vector<Tile*>&)`); this client has no such drawing yet.

### Server functions, actions, dialogs, text commands

- Our code references about 46 of the 215 functions. Notable unhandled ones with gameplay or session effect:
  OnRedirectServer, OnReconnect, OnInitNewWorld, OnPaintTile, OnTileBePaintballed, OnSetSpikeCheck,
  OnUpdateRespawnTimeout, OnWeatherMachineChanged, OnEmoticonDataChanged, OnDisguiseChanged, OnLogout,
  OnThrowToStartMenu, OnSetFeatureEnableFlags, OnDataConfig, OnCountdownStart/End, OnRaceStart/End, and the
  equipment visuals (OnInfinityCrown/Aura/Weapon, OnRiftCape/Wings, OnEqAura …).
- 64 of 87 actions are not sent by us; mostly menus (mailbox, auction, wardrobe, dungeon, daily reward,
  trade_lock/trade_cancel, setRespawn/setDeath, update_weather_machine).
- 44 of 70 dialog elements are not referenced in client/src (e.g. add_progress_bar, add_text_box_input,
  add_searchable_item_list, add_custom_textbox, start_custom_tabs, set_bg_color).
- Server text commands: `add_notification` (imageFile, msg, audioFile, delayMS) and `request_captcha`
  (url, silentRequest) are not handled by us.

## Where we are ahead

- Windows 5.62/5.63 live captures, protocol 228, world v28, live login and update flow.
- Variant type 8 (rect, 4 × f32), which the guide's variant table omits.
- Native runtime comparison tooling for 2.994 and runtime-verified movement, collision and animation.

## Suggested validation order

1. Ping reply fields (air jumps, reach, state bits) against a capture with a double jump and a reach item.
2. Guild trailer on modern worlds, then components (any world with roots, cages or a Party Projector).
3. Missing extra kinds 6/7/12/64/70/71 from worlds with mailboxes, bulletin boards, donation boxes, lucky tokens.
4. Packets 0x06, 0x0f, 0x2d, 0x1d and 0x22 handlers.
