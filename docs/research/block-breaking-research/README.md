# Windows 2.994 block breaking research

Static Ghidra research on 2026-10-10 in project `GrowtopiaReversal-v2.994`.
Windows target `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`; Android names from
`/com.rtsoft.growtopia_2.994.apk/lib/arm64-v8a/libgrowtopia.so` are corroboration.
No original-client launch, live memory observation or packet capture occurred.
The supplied server and client gameplay code were not changed by this research.

## Modern metadata

Main modern `items.dat` files were decoded directly, with sequential IDs and exact
whole-file consumption. See `modern-metadata.md`, `modern-item-records.json` and
the reproducible `decode_modern_items.py`. Both main files agree on these values:

| ID | Block | Durability byte | Reset seconds | Screenshot fist / pickaxe hits |
|---:|---|---:|---:|---:|
| 2 | Dirt | 18 | 8 | 3 / 3 |
| 10 | Rock | 60 | 5 | 10 / 8 |
| 262 | Crystal Block | 90 | 4 | 15 / 12 |

The primary serialized byte at offset14 is durability, followed by a little-endian
u32 reset duration. Windows serializer `1402753f4` maps them to native
`ItemInfo+0x70` and `ItemInfo+0xb8`, independently of Android layouts. A raw
durability byte is not the number of punches. The screenshot counts fit integer
damage6 / damage8, but also other arithmetic conventions; the native online
damage constant and equipment multiplier must not be inferred uniquely from them.
The earlier proposed fist5/pickaxe6 explanation was unverified and does not fit
these screenshots.

## Server request, damage and removal are separate

Windows `1401a9668` zeroes a56-byte header, builds subtype3 using selected item
(fist18), avatar position and tile coordinates, and sends it reliably online.
It does not calculate online damage. Its separate local/offline branch applies
damage1 for action0; that is not proof of the official server's punch strength.

Windows world dispatch `14029a1c4` routes subtype8 to `14028fcd8`, passing the
integer at header+0x14 as a **damage increment**, not a replacement cumulative
value. Coordinates are header+0x2c/+0x30; offsets exclude the4-byte application
envelope. Tile selection uses width*y+x with Windows tile stride0x80.
Subtype3 is separately dispatched to `14029f630` for placement/removal.

The supplied private server `gameplay.hpp` immediately clears foreground first,
otherwise background, on fist18 and sends subtype3 removal plus a subtype14 drop.
There is no tile damage accumulator, timeout policy or intermediate subtype8.
Its item loader keeps the primary metadata bytes but exports only item actions
to `gameplay::World`. These are the precise missing server mechanisms.

## Damage accumulation and inactivity restoration

`14028fcd8` is corroborated by named Android `Tile::ApplyDamage(int)`0093c8d4.
Ordinary Windows behavior, omitting item-specific toggle branches:

```text
if tile.expiry < current_tick:
    tile.damage = 0
    tile.expiry = 0
item = foreground != 0 ? foreground : background
tile.damage = min(tile.damage + incoming_integer_damage, item.durability)
tile.expiry = current_tick + item.reset_seconds * 1000
```

Damage is Tile+0x30 u8, deadline Tile+0x34 u32. Foreground/background IDs are
Tile+4/+6. Each accepted damage update refreshes the deadline. Restoration clears
all accumulated damage after inactivity, rather than gradually regenerating it.
`14028ffcc` also performs expiry checks during health queries/rendering, so an
idle tile's cracks disappear without requiring another punch. Both checks use
strict expiry<tick. Native item718 overrides incoming damage to1; other special
item/state branches remain outside this ordinary-block reduction.

## Crack frames

The decompiler incorrectly declares Windows `14028ffcc` void. Its retained
assembly proves a float return in XMM0:

```text
health = damage == 0 or expired ? 1.0 : 1.0 - damage / durability
```

Named Android `Tile::GetHealthPercent()`0093cc40 corroborates this.
Windows renderer constructor `1402a7238` loads `game/crack.rttex` into
WorldRenderer+0x10 and configures32x32 cells. DrawTiles `1402ae2d8`, call site
1402ae953, computes the crack frame in assembly:

```text
if health < 1 and item.action != 35:
    frame = 4 - trunc(health * 4 + 1)
    draw crack texture column=frame, row=0, tint=0xffffff80
```

The constants1.0 (`140322900`) and4.0 (`140327b00`) were read from the static
Windows image. The texture has four stages selected by damage fraction, not one
stage per punch. At ordinary damage6, Dirt's first and second punches yield
frames1 and2; Rock's first punch yields frame0. Reaching maximum damage yields
frame3 if rendered before the separate removal update. This is static behavior,
not a measured timing claim. Named Android DrawTiles00a6debc independently
corroborates the frame calculation, texture slot and tint.

## Evidence and remaining limits

Raw current Ghidra results are retained under `evidence/`, including warnings and
the failed DrawTile decompilation. Windows bookmarks in category
`Growtopia2.994-BlockBreaking` were saved for damage application, health query,
crack rendering and the request builder. See the separate pickaxe and screenshot
metadata reports for effect assignment, chi, seed/growth and gem-drop boundaries.

The user-supplied current wiki screenshots are comparison evidence, not binary
instructions or2.994 acceptance fixtures. The current
[Pickaxe wiki](https://growtopia.fandom.com/wiki/Pickaxe) calls the granted mod
Enhanced Digging; that naming does not establish a2.994 executable enum or
server damage multiplier.

This establishes the client-side damage display, reset behavior, and the modern
catalog's durability/reset values. It does not establish official server damage
increments, equipment rounding, drop distribution or original runtime parity.
