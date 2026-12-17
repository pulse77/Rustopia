# Windows 2.994 map

Image base 0x140000000. RVA = address - base. These apply only to the pinned debuggable build, whose hash `tools/automation/client.py` checks. Android names help discovery, but Android offsets are never Windows offsets.

## Ghidra

Prefer the ghidra-mcp tools. The bridge also answers read-only HTTP on `http://127.0.0.1:8089`, for example `/decompile_function?address=1402418a4&program=…`. Always pass the full program path, because 5.62 has the same file name:

* `/WindowsGame/Growtopia v2-994/Growtopia.exe`
* `libgrowtopia.so` (Android ARM64, has names)

## Pointers

| Root | Path |
|---|---|
| app | [base + 0x40a730]; tick +0x2ec (u32), frame ms +0x308 (u32); items +0xb28, 0x378 each |
| logic | [app + 0xb10] |
| world | [logic + 0x128]; width +0x18, height +0x1c, tiles [+0x28], 0x80 each |
| renderer | [logic + 0x130] |
| avatar | [logic + 0x180] |

Tile: foreground +4, background +6, flags +8 (all u16), x +0xa, y +0xb (u8).
Item: id +0, action +4, name +0x10, collision +0x6c.

## Avatar

| Offset | Meaning |
|---|---|
| +8, +0xc | x, y |
| +0x134, +0x138 | fractional remainder |
| +0x18c, +0x19c | velocity x, y (enc) |
| +0x184 | grounded |
| +0x185, +0x186 | last landed on slippery, sticky ground |
| +0x1ad, +0x1d8 | jump pending, jump held |
| +0x1dc | pending packet flags |
| +0x1e8 | just left a ledge |
| +0x230, +0x234 | character state masks |
| +0x249 | center tile is water |
| +0x250, +0x260, +0x270 | gravity, acceleration, speed cap (enc) |
| +0x280 | swim speed cap (f32) |
| +0x284 | extra jump available |
| +0x33c … +0x34c | clothing u16 in slot order: hat shirt pants feet face hand back hair neck |

## Functions

| Address | Role |
|---|---|
| 14023e024 | avatar update; the default hook |
| 140242268 | ground support |
| 1402418a4 | gravity, gliding, buoyancy, antigravity, Mars |
| 140240ecc | horizontal acceleration, caps, friction, fans |
| 14024bcd8, 140244ee0 | jump gate, jump |
| 14024b4bc | water and center-tile environment |
| 1402468c8 | character state packet |
| 14024294c, 140254c28 | native jump and direction setters used as input |
| 1402bd8e4 | draw-time tile visual choice |
| 1401b1350, 1401b11dc | current and base weather callbacks |
| 1402508f8 | tile under the avatar's centre: timed hazards, pours from the tile above |
| 140243f2c | climbing gear check |
| 1402451f4 | mid-air jump press (ghosts only raise flag 0x80) |
| 1400aada0 | pose update; first argument is avatar+0x3c8. Offsets and emotes: `docs/research/emotes.md` |
| 14024fde8, 1402459fc | OnAction, and the smiley search in spoken text |
| 14015f718, 140163b38, 140169e74 | particle start, update and drawing |
| 1402d3d58 | C rand(); record its results to replay random behavior |

Add to these tables when a new function or field is confirmed at runtime.
