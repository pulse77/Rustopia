# Acid, bumpers, springs and other contact tiles

2026-12-17. Reported problem: walking into an Acid block did nothing.

## Cause

`hazard_contact` in `client/src/avatar.rs` only knew item actions 6 (lethal) and 16 (lava).
Acid (item 726) has action 136, so it was an ordinary wall. Cactus, Toxic Waste, bumpers,
mushrooms, Lemon Jelly and all switched traps were missing for the same reason.

## Recovered behavior

Windows 2.994 preflight `140255f80` predicts the next position and calls `140243f2c` for each
tile overlapped horizontally, then `1402442fc` vertically. Tiles are visited column by column.
5.62 has the same code at `140b01f10` and `140b02460`, plus Acid. Decompiled functions are in
`docs/evidence/knockback-tiles/` (2.994) and its `5.62/` folder.

| Tile | Condition | Effect | Movement flag |
|---|---|---|---|
| action 6; 45; item property bit 15 | the last two need tile flag 0x40 | death | existing |
| action 16, or tile flag 0x1000 | | hurt, `burn.wav` | 0x40 |
| action 25; 70 and 126 | the last two need flag 0x40 | hurt, `ouch.wav`, 8 particles | 0x10000 |
| action 136 (Acid) | 5.62 only | hurt, `ouch.wav`, 8 particles | 0x10000000 |
| action 24 | | bumper | 0x8000, 0x20000 |
| action 7, 108 | landing from above | spring | 0x8000 |
| item 3498 (Steam Launcher) | flag 0x40, landing | spring, closes, sends packet 7 | none |

* Hurt from the side reverses vx to at least 300. Hurt from above sets vy to -800, from below
  it reverses vy. Both vertical cases also push vx to at least 300 and weaken control until landing.
* A bumper throws the avatar at 500 px/s away from the tile centre, makes it slide, and drops
  a held jump until the next press.
* A spring sets vy to -800. Lemon Jelly uses `(fall speed / 400)^2 * 1200`, at least 531.25, and
  cancels part of gravity for the first updates.
* A wall multiplies vx by -0.01 while hurt, by -0.7 while sliding, otherwise by 0.
* State bit 9 blocks hurt, bit 10 blocks death, bit 0 (ghost) blocks everything.
* Bounced tiles show their next frame for `audio_volume` ms. The bounce sound is limited to
  one per 150 ms per avatar. Remote avatars show the same effects from their movement flags.

## Verification

* `client/src/knockback_replay.rs` replays 52 recorded scenarios of the original 2.994 client,
  one update at a time, and compares position, velocity, ground, hurt, slide, held jump, facing,
  jelly and death. The scenarios are in `docs/evidence/knockback-tiles/scenarios.py`.
  Result: 7,057 updates compared, 86 of them reporting a contact, none different. Seven updates
  were accepted as the original's own rounding at the speed cap, and 21 updates longer than
  19 ms were skipped (see below).
* Unit tests cover Acid, every switch condition, packet fields, remote effects, the tile frame,
  sound limit and particles.
* REA 7.1.0 (Ghidra 12.2) decompiled the bumper function `140250794` independently, on the
  executable with SHA-256 `924df8d5...6df`, and gave the same code as the Ghidra project.

## Not verified or not implemented

* Acid was recovered from the 5.62 code only. The 2.994 client does not know action 136 and
  treats Acid as a wall, so there is no native recording. No live 5.62 session was compared.
* Property bit 15 (Gravity Well, Cactus Pot Block, Mimic Chest): the native recording stopped
  with a client exit, so this branch is covered by decompilation and a unit test only.
* Particles, sounds and tile frames come from decompilation; they were not compared on screen.
* Steam network travel, the vent's own closing timer, climbing walls, punch knockback
  (`140248960`), the cancelled charged punch and the special death effect of item 6398.
* The client splits frames longer than 19 ms into smaller steps. Native does not.
