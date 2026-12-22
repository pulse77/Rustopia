# Parked: the ParticleV2 emitter system

Parked on 2026-12-22 to work on clothing and the shop first. **No client code exists yet.**
`balloon_warz.rs` draws kinds 1 to 7 with a small private version. Findings are from 5.63 unless
marked 5.43; none was compared with the running game.

What waits for it: weapon punch effects, card battle effects (0x161-0x170), pet battle
`PowerParticleV2`/`HitParticleV2`, mannequin sparkles (0x5e8), turkey deaths (0x80, 0x222, 0x223,
0xb2, 0xdf), other `OnParticleEffectV2` kinds, and the effects of ItemRenderers XML clothing.
Our server sends 0x17 when blocks drop (`server/src/item_effects.hpp`).

## What exists

A data extractor and its results, kept outside git in `references/particle-v2-trace/` of the main
checkout, because the results are read from the original game:

- `trace.py <hex kinds>` runs 5.63's own Init and settings code in unicorn, one kind at a time, and
  prints each field as a formula of the random draws and emitter inputs. Run it with `-I` and
  standard input closed. `trace_.py` is the copy `all.py` imports.
- `all.py <lo> <hi>` takes decimal kinds and writes `res_<lo>.pkl`. `stat.py`, `pathw.py` and
  `loss.py` summarise the results.
- 1719 of 1818 kinds are done; decimal 1001-1099 are missing (`all.py 1001 1100`).

| Result | Kinds |
| --- | --- |
| Clean | 1464 |
| No settings written (may be unused or set up elsewhere) | 203 |
| Partial | 28 |
| Differ between two test seeds | 22 |
| Failed | 2 (0xde, 0x589) |

Most seed differences are an unused texture height: for loader `14086ab10` use the cell width as
the height. Check 0x1f5, 0x20e, 0x286, 0x2e3 and 0x60e. These need app state or callbacks: 0x61,
0x7d, 0xd1, 0xd2, 0xe0, 0xfc, 0xfe, 0x134, 0x136, 0x137, 0x187, 0x18f, 0x1d7, 0x1e6, 0x20a, 0x283,
0x284, 0x286, 0x2df, 0x326, 0x340, 0x36b, 0x3a3, 0x3c8, 0x3df, 0x3e5, 0x452, 0x5ef, 0x604.
Kinds 1 and 6 match `balloon_warz.rs`, which supports the method.

## Values of the first kinds

p5 is `game/particles5.rttex`, p2 `particles2`, both in 32 px cells; times in seconds.

| Kind | Settings |
| --- | --- |
| 0x161 | p5 [3,0], scale .5, life .8; then 0x160 |
| 0x162 | p5 [6,0], velocity y -30, life .8 |
| 0x163 | p2 [9,9], otherwise as 0x162; then 0x162 |
| 0x164 | p5 [5,0], velocity y -30, life .8 |
| 0x165 | p5 [0,0], velocity y +30, starts 30 px higher, life .8 |
| 0x161-0x165 | alpha .2, 1, 1; ping-pong times .35/.45 |
| 0x168 | p5 [1,0], scale .5 to 1, times .2/.6, alpha 0 to 1 until .2, life .6; then 0x167 |
| 0x169 | `game/vilpix.rttex`, scale .5, alpha 1 to 0, life 1.2; drawn from an item (how the variant picks the picture is unknown) |
| 0x16a / 0x16b | p5, 8 frames [0-7,1] / [8-15,2], .1 s each, life .8, y -16 / -18 |
| 0x16c / 0x16d / 0x16e | p5, 8 frames [8-15,0] / [8-15,1] / [0-7,2], .125 s each, y -16, life 1 |
| 0x170 | p5 [4,0], scale 1 to .5, alpha .2, times .6/1, life 1.2 |
| 0x80 | p2, 3 bursts, velocity +-30 per axis (x angle if non-zero), scale .5, gravity 10, random flips, life .7 |
| 0x222 | p5 [12,6], 10 particles, random direction at 50, scale 1.4, spinning, fades |
| 0x223 | p5 [14-15,4], 10 particles, speed 50, scale .5, blending 1 |
| 0xb2 | p2, scale .5 to 1.2, fades, random angle, life 1.25 |
| 0xdf | p2 [14,8], 8 particles, speed 80-200, gravity 100, rotation rate 15 to 5, scale to .1-.4 |
| 0x5e8 | `particles10`, velocity y -25, blending 1, life 2, +0xbc = 840; scale curve a (.8-1) at 0 and .1, b (1-1.2) at .2, a at .3, c (.1-.2) at 1 |

The cells of 0x80, 0xb2, 0x5e8 and 0x169 were not printed; the result files hold frame 0 of every
kind.

## Addresses

- System: AddEmitter `1409d1650` (tint and offset `1409d17e0`, callback `1409d18c0`), AddV2
  `1409d1940`, GetEmitterSafe `1409d1b60`, ToggleEmitter `1409d36a0`, UpdateEmitterVars
  `1409d3b60`.
- Emitter: Init `140862b80` (jump table `140868a18`, kinds 1-0x71a), InitVars `14086a680`, Update
  `1409cda40`, EmitParticle `140862070`.
- Particle: InitSettings `1409d55b0`; parts 1-4 `14086ac20` (first kind 0x37b), `1408c8110`,
  `14091e1c0`, `14096b390`.
- Texture loaders: `14086ab10` (width only), `14086a740` (width and height), `14086a860` (`gd_dth`,
  64 px), `14086a9b0` (`particles2`).
- AddCurve: `14003ff90` (float), `1400400a0` (Vec2). Keyframes are time then value, linear between
  keys; the first value is written at once.
- Wrong names in the match file: `1412111e0` is cosf, `141239930` atan2f, `14140e6e0` strlen,
  `1411fe240` the static-init guard.

## Layouts

- Emitter 0x358 bytes, particle 0x320; at most 128 emitters and 512 particles.
- Emitter position and timing: +0x84 active, +0x85 sound, +0x88 position, +0x90 offset, +0x98
  angle, +0x9c priority, +0xa0 emissions left, +0xa4 maximum alive (new since 5.43), +0xa8 infinite
  particles, +0xac life, +0xb0 infinite life, +0xb4 timer, +0xb8 interval, +0xbc/+0xc0 min/max,
  +0xc4 randomise.
- Emitter appearance and state: +0xc8 tint, +0xd4 per emission, +0xd8 target, +0xe0 scale, +0xe8
  variant, +0xf4 kind, +0xf8 check count, +0xf9/+0xfc speed-up, +0x100 delay, +0x104 toggle, +0x114
  net ID, +0x118 elapsed, +0x11c facing left, +0x120 emission count, +0x320 auto-emitter, +0x350
  alive count.
- Particle: settings from +0x80 with the 5.43 internal offsets, kind +0x290, override sheet +0x2a0.
- Update order: delay, elapsed and timer, emit, re-roll the interval, stop when emissions or life
  run out. Nothing is emitted while the alive count is at the maximum.
- Sounds, only with the sound flag: kinds 1-5 squish; 0x2e `cracker_bang`; 0x21 `ch_start` on the
  first emission; 0x1d8 `boom` on the tenth.

5.43 only: particle Update and Render, LaunchPetParticleV2 (`140fe9b10`: emitter at the first
point, target at the second, no sound), background and specific-order drawing. Particle animations
and callbacks that follow an owner are not decoded.

## What remains, in order

1. Finish kinds 1001-1099.
2. Survey the fields, inputs and secondary-emitter data the table uses.
3. Generate a compact table of formulas and branches.
4. Write the emitter, particle and drawing code with tests (`particle_v2`).
5. Confirm particle Update and Render in 5.63.
6. Collect the emitter ids of weapon punches and pet powers, then connect the callers.
7. Handle the partial kinds and replace the private version in `balloon_warz.rs`.

Callers to connect: `session.rs` (`OnParticleEffectV2` for kinds above 7, `card_battle_reply`, the
per-frame update beside `balloon_warz.advance`), `avatar.rs` `Players`, `world_view.rs` (beside
`balloon_warz.draw`, with a background pass earlier, and the asset list), `weapon_punch.rs` (guns,
bows, dragon shoes), `npcs.rs` (turkey deaths), `tile_figures.rs` (item 13000), `pet_battle.rs`.
