# The ParticleV2 emitter system

The client's version of the original's newer effects system is `client/src/particle_v2/`. It was
parked on 2026-12-22 and written on 2026-12-24. Findings are from 5.63 unless marked 5.43. Nothing
was compared with the running game yet: 2.994 has no ParticleV2, so only live 5.63 can show it.

## What exists

- `mod.rs`: what callers use. `Emit` describes an emitter, `Outbox` collects one avatar's calls and
  `System` runs everything. A one-off effect is added; a lasting one is held on every update and
  stops when a frame passes without the call.
- `settings.rs`: the original's emitter and particle settings with their defaults, and `Recipe` for
  emitters the original describes with callbacks.
- `kinds.txt`: what each kind sets, as formulas of random draws and emitter inputs. It holds
  numbers and file names only. `table.rs` reads a line when its kind is first used.
- `engine.rs`: emitters, particles, curves, motions, sounds and drawing.
- `tools/analysis/particle_v2/`: `trace.py` runs 5.63's own Init and settings code in unicorn and
  records formulas; `table.py` writes `kinds.txt` from it in under a minute. The image and name file
  come from the environment, see the top of each script.
- `WorldRenderer::load_effects` loads a sheet when a kind that uses it first appears.

`table.py` runs each of the 1818 kinds with two sets of sample values, and the results agree:

| Result | Kinds |
| --- | --- |
| In the table | 1816 |
| Written by hand in `table.rs` (0x589, three of four stars copy another particle) | 1 |
| Written by hand in `table.rs` (0xde, the tracer stops at the item catalogue) | 1 |

204 kinds write no particle settings: their callers supply them. Without a `Recipe` they do nothing.

## Drawn without the table alone

- 0x7d and 0xe0 draw one of three hats at random (items 7314, 7316, 7318 and 8070, 8072, 8074, 5.43).
- 0xde draws the item whose number is the emitter's angle (5.63 `140922854`).
- 0x1dd draws the avatar a second time at the emitter's place (5.43 only).
- 0xfe and 0xd2 add kind 303 and kind 168 to the older system (5.63 `140963859`, `140924e73`).

Partly done or approximate:

- 0x169, 0x15e and 0x15f draw a cell of `vilpix` that the caller chooses with `Emit::frames`.
- Blending 2, the default, is drawn as normal alpha blending. No kind uses 3 (multiply) or
  4 (darken).
- Ordered particles are drawn by their caller in the original. Here `Emit::behind` picks the layer.
- Five kinds ask for smoothed pictures, which is ignored.
- For 0x589 the emitter, sheet, life, blending and scale are 5.63; the directions, speeds, cells and
  alpha are from 5.43 only.
- Drawing in screen space (5.43 only) and the avatar's shadow (`useAvatarShadow`) are missing.

## How it runs

- Update: all particles, then all emitters. A particle is drawn from its first update on.
- Emitter: delay; then elapsed time and timer; emit when the timer is out; re-roll the interval.
  It ends when no emissions are left (unless infinite) or its life is over (unless infinite).
- Emission: the toggle changes with every particle, nothing comes while the alive count is at the
  maximum, the callback runs first and the kind's settings go over it.
- A particle that moves with its emitter needs an active emitter of its kind in the same place of
  the pool (`1409d7b02`), not the very one that sent it. An effect that starts a one-particle
  emitter again on every update takes the same place, so its particles live on. Gravity adds by age and is not accumulated.
- The position offset at +0x1cc is stored by many kinds and never read in Update or EmitParticle,
  so it moves nothing.
- Curves: the constructor sorts the points by time and keeps the order of equal ones; the value is
  flat outside of them, and the time wraps after 1. Four kinds give their points out of order:
  0x39d, 0x39e and 0x3a9 fade from 1 to 0, and 0x3c3 rises to .5 and stays there, because its last
  point has the time 0.
- An emitter counts its life down even when it is endless. 101 kinds give what is left of the life,
  the number of emissions left or the interval to their particles.
- A full pool gives up its first particle, or its emitter with the lowest priority.

## Kinds that are rightly blank

A plain `Emit` with angle 0 and variant 0 shows nothing for these, as in the original:

| Reason | Kinds |
| --- | --- |
| The delay or timer is longer than a few frames | 0x5b-0x5e, 0x1a2, 0x1a5, 0x1a6, 0x1a8, 0x1a9, 0x1ab, 0x1ac, 0x1c7, 0x210, 0x2ce |
| The caller gives the life: a `Recipe` that sets `life_time` | 0x1fc (2 s in 5.43), 0x1fd (.5 s in 5.43), 0x278, 0x279, 0x499 |
| The emitter is over after one emission and its particles move with it: hold it, or give it a number and a life | 0x1ff, 0x3fe, 0x4b5, 0x52d-0x52f, 0x537-0x539, 0x54e, 0x594, 0x5cc, 0x5f8, 0x5f9, 0x618 |
| By chance: one particle in 8 (0x56) or 5 (0xae) has a life, the others none | 0x56, 0xae |
| Its life is (distance to the target - 60) / 400, so the target must be over 60 px away | 0xa5 |
| The angle is a packed colour, and 0 is black, which adds nothing | 0x61 |
| The angle is the scale | 0x26f |
| Variant 0 has alpha 0 | 0x53e |
| Visible only from .4 to .6 s | 0x166 |
| Alpha 0, and the emitters it adds use cells that are empty in the shipped sheet | 0x1e2 |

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

All other values are in `kinds.txt`.

## Addresses

- System: AddEmitter `1409d1650` (tint and offset `1409d17e0`, callback `1409d18c0`), AddV2
  `1409d1940`, GetEmitterSafe `1409d1b60`, ToggleEmitter `1409d36a0`, UpdateEmitterVars
  `1409d3b60`.
- Emitter: Init `140862b80` (jump table `140868a18`, kinds 1-0x71a), InitVars `14086a680`, Update
  `1409cda40`, EmitParticle `140862070`.
- Particle: InitSettings `1409d55b0`; parts 1-4 `14086ac20` (first kind 0x37b), `1408c8110`,
  `14091e1c0`, `14096b390`.
- Particle Update `1409d6840` and RenderV2 `1409d5c00`; system Update `1409d37c0`, Render
  `1409d2430` and RenderBackground `1409d2510`; motions `1409d66c0` (sine) and `1409d67e0` (to the
  moving target); sine of the game clock `140d0f9c0`; paintball colours `140862a30`; rainbow colour
  `1403fd390`.
- Texture loaders: `14086ab10` (width only), `14086a740` (width and height), `14086a860` (`gd_dth`,
  64 px), `14086a9b0` (`particles2`).
- AddCurve: `14003ff90` (float), `1400400a0` (Vec2). Keyframes are time then value, linear between
  keys; the first value is written at once. Constructor `140045ad0`, sort `140044360` (float),
  value `14005f5b0` (float) and `140050100` (Vec2), WrapAround `140cf9ac0`.
- Lives that callers write on every update: `140243a10` (0x499: 1.15-1.45 s, .6 s in a punch) and
  `14010e310` (0x278 and 0x279: 2 s, .5 s while moving).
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

5.43 only: LaunchPetParticleV2 (`140fe9b10`: emitter at the first point, target at the second, no
sound).

## What remains

1. Compare a few kinds with a live 5.63 recording: size, blending and timing.
2. No caller starts 0x1fc and 0x1fd (fried wings) yet. 5.43 `FriedWingsRenderObject.c` has their
   places, targets and lives.
