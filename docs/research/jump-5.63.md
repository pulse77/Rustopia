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

## Charge and slingshot, traced (2026-12-18)

All addresses are in the 5.63 dump.

**Enabling charged jumps.** Game packet **type 45** carries the flag.

- The packet handler `FUN_140564500` switches on the packet's first byte. Case 45 (`0x140565953`)
  finds the avatar by the header's net ID, and only proceeds if the packet has extra data.
- It then calls `0x140521750` with that data. The setter stores the first byte at `+0x1b0` and
  splits out three bits:

| Bit | Field | Meaning |
| --- | --- | --- |
| 0 | `+0x1b1` | Charged jumps |
| 1 | `+0x1b2` | Double-tap dash (`m_HasDoubleTapDashMove`; read only by `ProcessDoubleTapInput` `0x140517520`) |
| 2 | `+0x1b8` | Drop jump |

**`NetAvatar::ProcessJumpKey`** (`0x140517ee0`, round-2 name confirmed by its logic):

- **Charging.** While jump is held (`+0x138`) and vertical speed is 0, the charge at `+0xc8` grows
  by the frame time in seconds, up to 1.0.
- **Firing.** With charged jumps off, a press fires as before. With them on, a press does nothing;
  releasing with a charge above 0 fires the jump.
- **Reset.** Every attempt sets the charge back to 0, even when the jump itself is refused.
- **No release penalty.** The gravity function `FUN_140530170` adds the early-release term only
  while rising with jump not held *and* `+0x1b1` clear. Charged jumps fire on release, so they
  keep their full height.

**Slingshot Block**, item 16498, read from installed `items.dat` v27 (SHA-256 prefix `19d38a61529fe774`):

| Property | Value |
| --- | --- |
| Action | 17 |
| Collision | 0 (the avatar stands *inside* it) |

- **Launch.** `OnJump` launches only from the ground (`+0xe0`, cleared by `OnJump`) when the
  centre tile is the block and the jump is not weak.
  - Vertical: `−450 × 1.5`.
  - Horizontal: `speed limit × 1.5`, negated when the tile's mirror flag `0x20` is set.
  - It records the direction at `+0xe4` and sets `+0xe3`.
- **Steering.** In `FUN_140516c90`, while `+0xe3` is set and the input points along `+0xe4`, the
  horizontal speed limit is ×1.5.
- **End.** Landing clears `+0xe3`: the test at `0x140517dc0` is inside the landing pass
  (`0x1405176f0`), so the limit also holds during the fall. Confirmed on the running 5.63 client
  (`docs/evidence/parity-563/blocks.json`, `slingshot`). `OnKilled` also clears it.

## Client status (`client/src/avatar.rs`)

| Behavior | Client | Status |
| --- | --- | --- |
| Base velocity 450 | `tuning.jump_speed = 450` | Matches |
| Weak jump 0.6× (270) | `tuning.weak_jump_speed = 270` | Matches |
| Packet 45 bit 0 → charged jumps | `Player::apply_jump_flags`, `network/session/avatar_updates.rs` | Implemented |
| Charge accumulation and fire on release, ×1.25 | `jump_charge`, `trigger` | Implemented, tested |
| Slingshot launch and 1.5× steering limit | `SLINGSHOT_BLOCK`, `slingshot` | Implemented, tested |
| Packet 45 bit 1 → double-tap dash (700 px/s for 250 ms, `0x140515902`) | `Player::double_tap_dash`, `DoubleTap` | Implemented, tested (`avatar_movement_563_tests.rs`) |
| Packet 45 bit 2 → drop jump | `Player::drop_jump` | Implemented |
| Sounds: `lb_sfx1` (item `0x6f4`), `bell` (`0x23ae`), `gunshot`, `chicken2`, thruster | Not checked | Open |

## Private-server check (2026-12-18)

The test ran on an isolated copy of the modern fixture, under `client/validation/` (not tracked).
It served the installed 5.63 `items.dat` and media, with a test-only `/jumpflags N` chat command
that sends packet 45.

- **Slingshot Block.** It was given with `/give 16498 5` and placed in TEST. It renders with its
  real texture. Jumping from inside it launched the player up and to the right.
- **Charged jumps.** The first try gave a tiny jump on release, because the client applied the
  early-release gravity; that is fixed above. After the fix the user confirmed that the jump
  waits for release and gains height.
- **Limits.** This checks the client against its own recovered rules, not against the native
  5.63 client.

## Open questions

- **Packet 45 sender.** Which items or events send it on live servers. No capture has it yet,
  and the private server never sends it, so charged jumps are untested end to end.
- **`+0x1b2` and `+0x1b8`.** Resolved (2026-12-20): bit 1 is the double-tap dash. `ProcessDoubleTapInput`
  (`0x140517520`, same logic as 5.43 `NetAvatar::ProcessDoubleTapInput`) runs for the left and
  right keys after `ProcessJumpKey`; a second press within 0.5 s of a tap shorter than 0.5 s
  sets the dash, and `0x140515902` holds the x speed at ±700 (`0x1415f15c0`) while
  `GetTick() - tick < 250`, then zeroes it. Bit 2 is the drop jump. Dash particles were not
  reproduced.
- **Native parity.** Neither feature exists in 2.994, so it cannot be traced at runtime. A live
  5.63 capture standing on a Slingshot Block is the check.
- **Jump-key edge cases.** The client reads the held key after bumper drops. Native reads `+0x138`,
  whose relation to the drop flag was not traced.
