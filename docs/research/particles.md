# Particles

`client/src/particles.rs` ports the original's `ParticleSystem` for the numbered types that the
server sends or that ported features use. Behaviour comes from the named 5.43 code and was checked
against the 5.63 memory dump: draw frames, start values and update rules. The look and timing have
not been compared with the running original.

## Rules shared by all types

- The pool holds a fixed number of particles. When it is full, a new one replaces a particle of
  lower priority. Some types also replace their own oldest once enough of them exist.
- `Add(type, x, y, angle, value, value2, hit)`: what `value` means depends on the type. It can be a
  speed, an item ID, a packed colour, a delay or the net ID of the player to follow.
- Packed colours have blue in the high byte, then green, red and alpha.
- Composite types (0x1d, 0x22, 0x5a, 0x61, 0xcc and others) only add other particles.

## How they arrive

| Source | Angle | Value |
|---|---|---|
| `OnParticleEffect` | third argument | fourth argument |
| Game packet 17 | float at body +0x28 | float at body +0x20 |
| Game packet 34 | set by the NPC event | see [npcs.md](npcs.md) |

Types 1 and 36 still use the older puff list in `interaction_effects.rs`. An unknown type is ignored.

## Pet battles and punches

Added for [pet-battles.md](pet-battles.md): 0x09, 0x0a, 0x12, 0x16, 0x17, 0x19, 0x1a, 0x34, 0x37,
0x39, 0x3b-0x3d, 0x3f, 0x44, 0x46, 0x4f, 0x51, 0x55, 0x57, 0x59, 0x5e, 0x63, 0x64, 0x66, 0x67,
0x6a, 0x6d, 0x6e, 0x73, 0x7a, 0x80, 0x86, 0x89, 0x8b, 0x8d, 0x8f, 0x93, 0x9b-0x9d, 0xa3, 0xa5,
0xab-0xbe, 0xc4, 0xc7, 0xd3, 0xe6 and 0xed.

- Beams (0x0a, 0x34, 0x3d, 0x3f, 0x67, 0x6d, 0x6e, 0x8b) stretch from their start to the target.
- 0x89, 0x9b and 0x9c splash where they land.
- The number kinds 0xab (hit), 0xac (heal), 0xad (critical) and 0xb5 (countdown) are simulated by
  the particle system and drawn as text by `pet_battle::draw_numbers`.

## Weapons and respawn

Added with `client/src/weapon_punch.rs`: the shots, flames, sparks and splashes of weapon punches
and the transporter respawn beam (0xfe), 82 kinds in all. They also use `particles4.rttex`,
`particles5.rttex`, `particles6.rttex` and `particles8.rttex`. Whips and yo-yos follow the arm
that holds them.

## The rest

`client/src/more_particles.rs` has every type left: clothes, trails, stink, bubbles, splashes, team
icons, fireworks (0x15c-0x162), card battle signs and the flying disc (0xf7). Starts, moves and
sheet cells were read in 5.63; sizes, opacity and the groups in 5.43, with their constants compared.
Assumed, not confirmed: additive sparks (0x15c, 0x160, 0x162), the start of the splashes 0x105,
0x123 and 0x12c, and the angle of 0x58. 0x124 and 0x146 do nothing in the original.

Stink is smelled by the first player it touches (`OnBadSmell`, `OnGoodSmell`, `OnReallyGoodSmell`):
0x0e and 0x11 pull a face, 0xdc makes happy, 0x186 makes nod. 0x11 and 0x186 leave out their owner.

## Given off by a state

`client/src/state_particles.rs`, read in `AddClothingParticles` 1403a90f0:

| When | Particle | Every |
|---|---|---|
| Under water, without snorkel 288 or hair 1518 | 0x21 | 2 s |
| State bit 14 (stink), 15 (sparkle), 16 (zombie) | 0x0e, 0x12, 0x1a | 0.3 s |
| State bit 18, shirt 8488 | copies 0x6f, 0x12e | 0.3 s |
| `OnFlagMay2019` bit 5 | 0x14c | 0.3 s |
| State bit 17 (fire) | 0x02 | 0.1 s |
| Owner of the world, with Rainbow World Lock switched on or item 13398 | copy 0xea | 0.1 s |

5.43 only: copies of the Spirit Wings 13458 and 13460 (0x18b), what the shoes 8356 drop (0x129)
and the steam of the hat 9444 (0x16f). The faction lights of protocol 999999 are left out.

## Not ported

- 0x10b: the projector's copies are drawn with their tile (`tile_extras_view.rs`).

- 0x166, and 0x17b and 0x17c do not follow the local player.
- The shadow pet's trail: 0x7f (`1408427e4`) is tracked, but `pets.rs` cannot draw it yet.
- The column 14 art that 0x8b uses for torso items 0x149c and 0x22f0.
- The clothing and sitting parts of the avatar offset (`m_adjustedPartOffset`) of 0x84 and 0x94.
- `ParticleV2` emitters (`AddEmitter`, `OnParticleEffectV2`): [parked](parked-particle-v2.md).

Where the later types start in 5.63: 0xbf and 0xd0 `140841d2c`, 0xdc `140844581`, 0xc6 `140841b2f`,
0xef `140841ce8` and `1408463d0`, 0xf0 `140841c76`, 0xce `140841a60`, 0xdb `1408418b5`, the trumpet and bongo
notes 0x172 and 0x173 `140844f4a` and `140847991`, the notes
0x4a-0x4c and 0xe0 `140844f86` with their pitch from `14046f8c0`.

## Tests

`client/src/particle_tests.rs` runs every ported type to its end and checks the firework, splat
limit, carved mark, homing heart and colour order.
