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

## Not ported

- 0xbf and 0xd0 (paper airplanes), 0xdc, 0xc6, 0xef and 0xf0 (ghost machine).
- The camera shake of 0x49, and the avatar-animation offset of 0x84 and 0x94.
- `ParticleV2` emitters (`AddEmitter`, `OnParticleEffectV2`).

## Tests

`client/src/particle_tests.rs` runs every ported type to its end and checks the firework, splat
limit, carved mark, homing heart and colour order.
