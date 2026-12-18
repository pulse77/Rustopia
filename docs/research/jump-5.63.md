# Jump: 5.63 `NetAvatar::OnJump` compared with the client

Date: 2026-12-18. Static analysis of the 5.63 runtime dump. No client was run for this note.

## Source

- **Function.** `NetAvatar::OnJump` = `FUN_14050e240` in Ghidra
  `/Modern/Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin` (image base `0x140000000`).
- **Identification.** Confirmed by decompilation. It plays the same five sounds as Android 4.13
  `NetAvatar::OnJump`, and its branches match the 5.62 function recorded in
  `docs/evidence/5.62-exe/README.md`.
- **Constants.** They are stored as pairs `A` (at X) and `B` (at X+0xc). The value is `A − B/2`,
  read from the dump bytes:

| Address | Value | Use |
| --- | --- | --- |
| `0x141b146b0` | −450.0 | Base jump velocity (negative y is up) |
| `0x141b146c0` | 1.5 | Vertical multiplier on tile `0x4072` |
| `0x141b146d0` | 1.5 | Horizontal multiplier on tile `0x4072` |

## Velocity logic (5.63)

```
scale = 1.0
if avatar[+0x1b1]: scale = avatar[+0xc8] * 1.25          # charged jump
if weak (+0x1a9 set, +0xe2 set, held item 0x13f4/0x1514 unless +0x2dc == 0x152c,
         or standing tile 0x1f10):
    vy = -450 * 0.6 * scale
elif avatar[+0xe0] and standing tile == 0x4072:
    avatar[+0xe3] = 1
    vy  = -450 * scale * 1.5
    dir = -1 if tile flags & 0x20 else 1
    vx  = speed_limit(+0x1f4/+0x200 pair) * dir * 1.5
else:
    vy = -450 * scale
standing tile 0x1a5c skips the jump-counter increment at +0xd0
```

## Client status (`client/src/avatar.rs`)

| Behavior | Client | Status |
| --- | --- | --- |
| Base velocity 450 | `tuning.jump_speed = 450` | Matches |
| Weak jump 0.6× (270) | `tuning.weak_jump_speed = 270` | Matches |
| Charged jump (`+0x1b1`, charge `+0xc8` × 1.25) | Not implemented | **Gap** |
| Tile `0x4072` launch (1.5× up, 1.5× speed limit sideways by mirror bit) | Not implemented | **Gap** |
| Sounds: `lb_sfx1` (item `0x6f4`), `bell` (`0x23ae`), `gunshot`, `chicken2`, thruster | Not checked | Open |

## Open questions

- **The charge.** Where `+0xc8` accumulates, and what sets `+0x1b1`. The 5.62 note records
  `deltaMs/1000` clamped to 1.0. Trace this in 5.63 `ProcessJumpKey` or `OnUpdate`, the callers
  and callees of `FUN_14050e240`.
- **Item 16498 (`0x4072`).** Its name and action type need decoding from the installed modern
  `items.dat`.
- **Native parity.** Neither branch exists in 2.994, so it cannot be traced there. A live 5.63
  capture is the only runtime check.
