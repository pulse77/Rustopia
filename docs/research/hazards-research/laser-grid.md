# Laser Grid (item 5666) — recovered mechanism and client gap

Static pass only. No original client, private fixture or live server was run for
this note. Windows addresses come from the supplied 2.994 executable unless
stated otherwise. Android addresses come from the 2.994 arm64 `libgrowtopia.so`
(named symbols, discovery + corroboration). 5.62 was **not** statically
confirmed; see [Coverage and limits](#coverage-and-limits).

## Item metadata (authority: installed catalog)

| Field | Value |
| --- | --- |
| ID / name | 5666 `Laser Grid` (5667 `Laser Grid Seed`) |
| `action` | 17 (same action as Dirt: ordinary block) |
| `collision_type` | 0 (not solid) |
| item `flags` | 0x2001 (bit0 = tile carries extra data, bit13 = decorative/wall class) |
| `break_hits` / `reset_time` | 30 / 8 (generic block values; not the hazard cadence) |
| `extra_file` | `audio/switch2.wav` |
| `audio_volume` | 300 |
| `texture` / cell | `tiles_page10.rttex`, texture_x 0, texture_y 3, texture_type 1 |
| description | "…This is just a harmless frame with cool-looking lights on it, right? Huh. Now they're getting brighter. And hotter… maybe you should move… FASTER!" |

Identical in all three catalogs examined: `gameFiles/Growtopia v2-994/items.dat`
(v26, SHA256 0482dec2…30b2a), `gameFiles/items-5.59.dat` (v27, eff77596…1d921)
and the installed 5.62 cache `%LOCALAPPDATA%\Growtopia\cache\items.dat` (v27,
16606 records, 672786329ebeee823c8086b0742809ab852c8db7547015bc33064a279abd697b).

Because `action` is 17, the ordinary contact dispatch never treats a laser grid
as a hazard: the recovered Windows dispatch (`FUN_140243f2c` / `FUN_1402442fc`,
see [lava-contact.md](lava-contact.md)) only special-cases actions 6, 0x2d,
0x10, 0x19, 0x7e, 0x46, 0x18 and tile flag 0x1000. A laser grid therefore passes
straight to the geometric/permission path. This is exactly why implementing
"lethal action categories" cannot make laser grids kill.

## Where a laser grid is handled

The earlier search reported two immediate references. In the 2.994
Android build, a decoded-immediate search for `0x1622` (5666) returns:

- `NetAvatar::ProcessTileWeAreDirectlyOverForTileEffects` @ `00a95ff8`
  (immediate at `00a96290`)
- `NetAvatar::DrawTile` @ `00a61d10` (immediate at `00a631ec`)

The Windows 2.994 equivalent of the first is `FUN_1402508f8` (immediate at
`0x140250d80`), and the second is the tile pass `FUN_1402aed48` (immediate at
`0x1402b0ace`). Both functions carry the whole "timer-driven hazard" family:

| ID | Name (catalog) |
| --- | --- |
| 0x1476 | Looming Shadows |
| **0x1622** | **Laser Grid** |
| 0x1902 | Looming Triffid |
| 0x1bcc | Vapor Vent |
| 0x214e | Looming Pineapple |
| 0x2208 | Bountiful Growtopian-Eating Looming Plant |
| 0x1c76 | Murder Hole - Hot Liquid Tar |
| 0x1d64 | Dunking Bucket |

All of them have `action` 17, `collision_type` 0 and non-zero item `flags`
bit13 — i.e. the generic "non-solid decorative wall" shape. So the hazard is
keyed on **item identity**, in two dedicated routines, not on the action/category
dispatch and not on the network tile flags.

## Recovered mechanism

Per-tile runtime state is a single 32-bit **effect deadline** at `Tile+0x3c`
(Windows and Android layouts agree on this offset for these families):

- `Tile::SetEffectTimer(ms)` (Android `00942694`, Windows `FUN_140292ab0`)
  stores `GetTick() + ms`. It is a plain client-local absolute tick.
- `NetAvatar::ProcessTileWeAreDirectlyOverForTileEffects` runs on the tile the
  avatar's collision rect centre is over (plus the tile above it), each frame.

Windows 2.994 decompiled branch (`FUN_1402508f8`, `remaining = Tile+0x3c - now`,
`0` when expired):

```
if (remaining != 0) {
    if (remaining > 1999) return;                  // safe
    if (remaining < 1001) return;                  // safe
    if (avatar+0x1c8 == 0) {                        // no packet receiver (local)
        FUN_140246e7c(avatar, tile);               // overlap test + death request
        return;
    }
    if (remaining <= 1020) FUN_140292ab0(tile, 1500);// remote: reschedule 1.5 s
    return;
}
FUN_140292ab0(tile, 3000);                          // expired: restart 3 s cycle
tile+0x4c = 1;                                      // one-shot "state changed"
```

`FUN_140246e7c` takes the avatar collision rect (`FUN_140255c84`), tests it
against the tile rect (`FUN_14028f840`) and, only on a real overlap, calls
`FUN_140247398` — the already-recovered immediate death request that sets
avatar state 2, runs `OnKilled` and sends
`action|respawn_spike\ntileX|<x>\ntileY|<y>\n`.

Android `00a95ff8` is the same structure with the rect test inline
(`Tile::DoesWorldRectCollide`) and the same constants.

Net effect: a 3000 ms per-tile cycle with a **~1 s lethal band** at
1001–1999 ms remaining, evaluated against the real tile/avatar overlap. The
death is client-reported, exactly like Death Spikes and Lava; the server only
resolves the respawn.

## Rendering and sound (Android `DrawTile`)

- Heat frame: `phase = remaining` when `remaining < 1501`, otherwise
  `3000 - remaining`, so it ramps up to the middle of the cycle and back down.
  The drawn cell is `(column 7 - phase / 188, row 3)` of `tiles_page10.rttex`:
  `BlitScaledAnim(x, y, 0, surface, column, row, ...)` takes the frame index
  first and the sheet row second, the base column for this item is 7 and the
  divisor recovered from the signed-division magic (`0x51b3bea3`, `>>32`, `-x`,
  `>>7` ≈ `/188`) yields exactly eight cells. Column 7 is the cool end of that
  row's cyan→green→red ramp and column 0 the hot end.
- When the cycle restarts the effect function sets `Tile+0x4c`; the next draw
  consumes it, clears it and plays the item's `extra_file`
  (`audio/switch2.wav`) positioned at the tile. This explains that catalog field.

## Evidence review (15 December 2026)

The [retained Windows routine](../../evidence/door-collision-research/static/1402508f8.c#L280)
confirms both thresholds, the 1500 ms remote reset and the 3000 ms restart.
[Avatar layout](../avatar-parity-research/avatar-state.md#L60) identifies +0x1c8
as the packet receiver. Dead state is a separate guard.
The [Windows draw assembly](../../evidence/seed-growth-research/windows-draw-assembly.json)
at 1402b0ace jumps to 1402b1006. The default row is 3. At 1402b10ae–1402b10df
the renderer folds the timer around 1500, divides by 188 using signed
0xae4c415d and subtracts from 7. At 1402b10e3 it checks the one-shot byte.
The Rust audio approximation drops offscreen requests and uses global SFX volume.

## Implementation (2026-12-14)

`client/src/hazards.rs` implements the recovered branch:

- `Tile::effect_timer` is the native `Tile+0x3c` deadline (absolute, never
  serialized) and `Duration::ZERO` means "expired", so a freshly received or
  replaced tile starts a cycle on its first processed frame.
- `process_center_tile` checks each avatar's collision-rect centre tile,
  runs the 3000 ms cycle and the 1001..=1999 ms hot window, requires the strict
  32x32 rect overlap the native `DoesWorldRectCollide` gate performs, and applies
  the death exactly like the spike path (freeze state 2, `killed`, then
  `action|respawn_spike` with `tileX`/`tileY`). Non-local avatars re-arm the
  deadline to 1500 ms inside 1001..=1020 ms instead of requesting death, which
  is what the native local-avatar guard leaves them with.
- `Session::step_players` runs the pass after each movement step and uses the existing contact-death queue before the movement packet.
- The restart one-shot is the `hazards::TileSound` the pass queues: the native
  `Tile+0x4c` flag is set when the cycle restarts and consumed by the next
  `DrawTile`, which plays the item's `extra_file`. `move_players` plays the
  queued sound only when the tile projects inside the viewport, matching the
  "played when drawn" behaviour.
- `tile_visuals::timed_world_frame` returns the heat cell for the tile
  (`row 3`, `column 7 - phase/188`) before any flag-driven branch, so tile flags
  never influence a laser grid.

Tests: eight `hazards` unit tests (arm/restart, both band boundaries, no
overlap, dead local actor, remote re-arm, a full two-cycle simulation, and the
heat ramp) plus a tile-draw test and a session-level test that asserts one
`action|respawn_spike` for tiles `(1,3)` and none without overlap.

## Remaining gaps

- The other members of the family use their own constants and extra state and
  are **not** implemented: `0x1476` Looming Shadows (byte-sum modifier in
  avatar `+0x19e4`, 1500/1000 ms), `0x1902` Looming Triffid, `0x1bcc` Vapor Vent,
  `0x214e` Looming Pineapple, `0x2208` Bountiful Looming Plant (1499/1001/1020 ms
  with `SetEffectTimer(0)`), `0x1c76` Murder Hole (Tar) and `0x1d64` Dunking
  Bucket (both keyed on the tile **above** the avatar, with 500/250/401 ms
  windows), and `0x125a` Locked Adventure Door.
- Atlas cells: corroborated. `tiles_page10.rttex` is 512x512 (16x16 cells) and
  its bottom-left row 3 (pixel row 12) holds eight grid frames in columns 0..7
  with a cool-to-hot colour ramp (cyan/blue at column 7 through green to red at
  column 0), which is exactly the cell the frame math selects. The catalog cell
  (`texture_x` 0, `texture_y` 3) is the hot end of that ramp.
- No matched native runtime comparison. The [historical fixture patch](../../../server/patches/hazards.patch#L93)
  requires action 6 for spike reports. Item 5666 has action 17, so this fixture
  can reject the report and leave the player frozen. Check the listener in use
  before relying on it for respawn validation. Live server behavior is unverified.
- The client resets the deadline on foreground replacement and keeps it on
  background edits. No timer field has been identified in the supported tile
  layouts. Synchronization across modern clients remains unverified.

## Coverage and limits

Observed (2.994 Android + Windows 2.994): contact categories, the two item-ID
sites, the 3000/1999/1001/1500/1020 constants, the rect-overlap gate, the
`respawn_spike` message, the `Tile+0x3c` / `Tile+0x4c` fields, the heat-frame
math and the `switch2.wav` consumption.

Inferred: that 5.62 uses the same code family. Justification: item 5666's
`action`, `collision_type`, `flags`, `extra_file` and `audio_volume` are
byte-identical across the v26, 5.59 and installed 5.62 catalogs, and the
tile-update/tile-flag layout used here is unchanged in the 5.59 captures.

Not established:

- The 5.62 Windows client could not be read statically in this session. The
  local Ghidra program `/Growtopia 5.62/Growtopia.exe` (image base 140000000)
  exposes no decoded strings (`Growtopia`, `audio/burn.wav`, `respawn_spike` all
  return 0) and instruction searches scan only a small fraction of the image,
  consistent with a packed/protected build. REA's Windows Ghidra profile only
  admits PE targets for the supplied 2.994 build.
- Whether any 5.62 item was added to this family after 2.994 (the ID list above
  is 2.994), and the exact audio throttling for the restart sound.
- Runtime verification: no matched native comparison was performed.

## Reproduce

- Catalog: parse `items.dat` with the recovered reader (`client/src/items.rs`
  layout) and print record 5666.
- Android: decode `lib/arm64-v8a/libgrowtopia.so` from
  `com.rtsoft.growtopia_2.994.apk`, then decompile `00a95ff8` and `00a61d10`;
  search decoded immediates for `0x1622`.
- Windows 2.994: decompile `FUN_1402508f8`, `FUN_140246e7c`, `FUN_140247398`,
  and search decoded immediates for `0x1622` (hits `0x140250d80` in
  `FUN_1402508f8` and `0x1402b0ace` in `FUN_1402aed48`).
