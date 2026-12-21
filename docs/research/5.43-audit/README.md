# 5.43 source audit: Rust client vs the original client

Date: 2026-12-19. Static comparison only: no game, server or Ghidra run, no Rust code changed.

Reference: the 5.43 Windows client decompiled with its matching PDB (real function and type
names), kept privately under `references/growtopia-5.43-usable/` (git-ignored). The project
target is 5.63, so every 5.43 difference is a **lead to confirm in the 5.63 dump or a capture**,
not a proven bug. Known reference limit: arguments of indirect/virtual calls can be missing or
wrong in the 5.43 decompile; each report notes where that blocked a check.

## Per-area reports

| Area | Report | Compared | Match | Partial | Mismatch | Missing | Rust-only |
|---|---|---|---|---|---|---|---|
| World data, tile extras, items.dat, dropped items | [world-data.md](world-data.md) | 52 | 34 | 12 | 4 | 1 (+15 fns) | 6 |
| World/tile rendering, camera, weather | [world-rendering.md](world-rendering.md) | 64 | 27 | 22 | 9 | 2 (+35 features) | 4 |
| Movement, physics, collision | [avatar-movement.md](avatar-movement.md) | 52 | 28 | 16 | 3 | 1 (+14 features) | 4 |
| Avatar drawing, clothes, animation, emotes | [avatar-rendering.md](avatar-rendering.md) | 69 | 45 | 17 | 5 | 21 feature groups | 2 |
| Networking, login, packets, variant calls | [networking.md](networking.md) | 56 | 22 | 22 | 4 | 6 (+~120 handlers) | 2 |
| Interactions, inventory, dialogs, trade, HUD | [interaction-ui.md](interaction-ui.md) | 56 | 15 | 22 | 7 | 5 | 3 |
| Title, assets, save, sound | [title-assets-save.md](title-assets-save.md) | 48 | 14 | 25 | 6 | 18 features | 3 |
| **Total** | | **397** | **185** | **136** | **38** | | **24** |

## What already matches (keep as is)

- File formats: RTPACK, RTTEX, RTFONT, save.dat records, password cipher/checksum.
- World binary layout: header, objects, weather trailer, tile extras 1–82, ItemInfo v1–v24.
- Wire layer: ENet settings, message types, 56-byte GameUpdatePacket, variant tags 1–9, login key order and `fhash`.
- Physics constants, gravity, glide lists, acceleration/drag, one-way/jump-through rules.
- Emote/pose update logic, camera formula and clamping, inventory sort priority, dialog sizes at 1024×768.

## Alignment priority list

### High: visible or breaking differences

1. **World-lock ID list** lacks 11 of 23 IDs, so locked worlds can act unlocked (`world.rs:238`; 5.43 `IsWorldLock` 140c9b5e0). Take the list from 5.63.
2. **Clothing layer order**: 5.43 draws shoes → pants → shirt; Rust draws shirt → pants → shoes (`avatar_render.rs:302-337`).
3. **Background dimming**: Rust dims all backgrounds to 180/255 (`world_view.rs:1092`); 5.43 and the 5.63 decompile don't.
4. **Animated backgrounds** stay still: frame selection returns early for backgrounds (`tile_visuals.rs:358`).
5. **Dialogs with unbuilt commands are dropped whole**; about 30 commands affected (`dialog.rs:565`).
6. **No reconnect**: no handling of `OnReconnect`/`OnRedirectServer`/`OnLogout`, and a disconnect is final. Bad packets also end the session, where 5.43 ignores them.
7. **App-check packet 24** is hard-coded; 5.43 computes it from acceptance slot 4.
8. **Stuck-in-block death** (`respawn_spike`) is missing.
9. **Quick-slot rules** (excluded types, FIFO shift, clear on removal) are missing.
10. **Missing tile-touch checks**: open dialog, punch reload, door tap, Water Bucket, no-item fallback.
11. **Fire overlay** for burning tiles is missing, though the flag is already parsed.
12. **Title version** shows V2.994 and uses the 2.994 flow; 5.63 uses an RML start screen.

### Medium

- Unknown tile/object IDs should be replaced (tile → 0, object → 2), not rejected; extra kind 0 means "no extra".
- items.dat v19–v23 field meanings: random sprite swap, a v20/v21 one-byte split, and the splice pair in v23.
- Skin tint goes on the shirt, not the pants; a hurt tint with fade; a pale-green dying avatar; the "no arms" shirt flag.
- Item flag `0x2000` (`ITEM_INFO_FLAG_FOREGROUND`): front pass after players. Dropped items drawn after players.
- Weather 48 is Warp, not Night; weathers 49–73 are missing; the sky colour is (96,215,242).
- Double-tap dash (packet 45 bit 1), Gravity Well pull, falling physics in freeze state 2, no lift on a jump under negative gravity.
- Glide/wing/double-jump state flags are never sent to others.
- Login values: `platformID`, `fz`/`zf`, omitting empty keys, the `enter_game` condition.
- Dialog replies: `embed_data` order and the missing value types; link buttons (`OPENWORLD` …); `add_smalltext` height.
- `atol` cap on the volume serial for old `_chk` passwords; the double-backtick colour rule; Start Music volume.
- Trade: the `trade_lock` sender and looser state parsing.

### Low / later

- About 120 unhandled variant calls and packet subtypes are listed in `networking.md`. Implement them per feature.
- Missing emotes, mounts, pets, death/respawn animations, item render objects.
- Missing tile effects (wavy, glow, steampunk …), darkness and lighting, coloured water.
- Logout confirmation and clearing the login data; the Personal Settings 5.43 bit set.

## Next steps

1. Confirm each High item against the 5.63 runtime dump. Transferring 5.43 names into the 5.63
   Ghidra program would make this fast.
2. Fix the confirmed items one area at a time, adding a regression test for each.
3. Use native-runtime comparison where the AGENTS.md parity rules apply (physics, rendering order).

## 5.63 check and fix status (2026-12-19)

5.63 verdicts: [5.63-check-world-interaction.md](5.63-check-world-interaction.md),
[5.63-check-rendering.md](5.63-check-rendering.md), [5.63-check-networking.md](5.63-check-networking.md),
[5.63-check-dialog-title.md](5.63-check-dialog-title.md); pickaxe/icon investigation:
[item-rendering.md](item-rendering.md). Evidence: `docs/evidence/5.43-audit-5.63-check/`.

| High item | 5.63 verdict | Fixed in Rust |
|---|---|---|
| World-lock IDs | Changed: 24 IDs (5.43 list + 16014) | Yes, all profiles |
| Clothing order / skin tint | Confirmed (shoes, pants, shirt, neck; tint on shirt) | Yes |
| Background dimming / 1606 grey | Confirmed | Yes |
| Animated backgrounds | Confirmed | Yes |
| Fire overlay | Confirmed, all parameters from 5.63 DrawWater 14046a2e0 | Yes |
| Dialog commands | Rust's command set matches; unknown lines skipped | All 29 builders added; no whole-dialog rejection in 5.63 mode |
| `add_smalltext` height, picker reply order | Confirmed | Yes |
| Reconnect / bad packets / logon_fail | Confirmed | Yes (5.63 profile); 15 s store/ad case not modelled |
| Packet 24 | Confirmed algorithm | Computed from slot 4 |
| Login values (`platformID`, empty keys, `enter_game`) | Confirmed | Yes; `fz`/`zf` left at 5.62 values pending proof |
| Stuck-in-block death | Confirmed | Yes |
| Quick slots | Confirmed | Yes |
| Tile-touch checks | Confirmed | Dialog/4260/dead gates, door tap by item type, Water Bucket, no-item fallback |
| Title version | `V5.63` confirmed; Play flow changed (prelogin states) | Version text only; prelogin flow not done |
| Item icons (pickaxe) | `_icon` sheets used by the original | Yes, with shoe/offhand/type-10 cell rules |

All fixes are static-evidence based; none was compared against a running 5.63 client yet.

## Medium/Low implementation round (2026-12-20)

Each area report now ends with an "Implementation status" section listing every item as done, partial or
not done, with its 5.63 verification state. Summary of what remains open across areas:

- World data: guild/friend state from the server, wiring bloom progress, darkness and growth clocks into
  drawing, and connecting the world-snapshot decoder to the session.
- Movement: cloud/adventure/faction/friends/guild tile collision in `solid_for`, adventure climbing,
  dash particles; native capture of dash, frame timer and 16 s release.
- Avatar drawing: mounts, vehicles, pets, death/respawn animations, ItemRenderers objects, burp/popcorn,
  item-specific held items (Mage's Orb, katana, spears ...).
- World rendering: darkness/lighting simulation, adventure frames, weather 52 art, exact placement of the
  new weather scenes 49-73.
- Networking: 144 stored server calls whose features are not built; consumers for the redirect server,
  clear-login flag, FTUE quick item and type-5 text; `aat`, `fz`/`zf`.
- Interaction/UI: url prompt rule, whole-catalogue search, achievement icons, trade status texts, punch
  power-up, NPC/dungeon punches, remaining inventory panel pieces.
- Title/save/sound: location/consent services, RML start screen, GameRules screen, bubble opacity in
  talk bubbles, WorldAudio wiring.

None of this round was compared against a running 5.63 client.
