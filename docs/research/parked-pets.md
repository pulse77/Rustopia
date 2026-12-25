# Parked: silkworms, XML pets and pets with their own drawing

Parked on 2026-12-22 to work on clothing and the shop first. This is what is needed to resume.
Findings are from reading 5.63 unless marked 5.43. Nothing here was run.

## State

Three files are written but **no module declares them**, so the build ignores them. They have
never been compiled and have no tests. The game still does not draw these pets.

| File in `client/src` | Content |
| --- | --- |
| `pet_silkworm.rs` | `DrawSilkworm`: `Pose`, `Worm`, `parts`, `draw`; sheet `game/selk.rttex`. Must be a child module of `pets.rs` (uses its private `Sprite` and `Anchor`) |
| `pet_objects.rs` | Cells of 11 pets with a render object of their own: 11460, 11764, 11788, 12284, 12372, 12382, 12416, 13168, 13374, 13402, 13496. Must be a child module of `pets.rs` |
| `item_renderer.rs` | Reader and player for the game's `GameData/ItemRenderers` XML files (`installed`, `Renderer`, `Play`, `Layer`, `Emission`), read in place from the installed game. Written for pets; the clothing work may change it |

## What remains, in order

1. Declare the modules in `pets.rs` with `#[path]` and compile.
2. `textures()`: add the silkworm sheet for class 0x15, the `extra_file` of `objects::of` items and
   `Renderer::files()`. Keep `sheet()` returning `None` for these pets; tests rely on it.
3. `Owner`: add `emote`, `ances: u16` and `chair: Option<[f32; 2]>`.
4. `setup`: scan `ances` last and create a `Play` for XML items. When pet 0x360a or 0x2d94 is
   removed, move it to the owner's heel before the puff (`14043fd59`).
5. `advance`: write the two XML movements below and call `Play::update` every frame. Its type 5
   result becomes `Puff` kind 5.
6. `draw` and `draw_fighter`: draw all three kinds. An XML twin is an extra copy drawn first at
   `twin` (x negated when the owner faces left). Skip an object's twin when `has_twin()` is false.
7. `pet_battle.rs`: `Style` needs `dead` and `shadow`; `fight` and `fighter` must drive `Play`
   without the XML movement.
8. UFO pet seat positions.
9. Tests: silkworm parts, object cells, XML parsing, bad XML, every installed pet file. Update
   `every_battle_pet_is_drawn`, which expects 16 missing pets.
10. Update the header comment of `pets.rs`.

Hooks elsewhere:

- `network/session/avatar_calls.rs`, `OnSetClothing`: keep the x value of the fifth argument on the player,
  checked like the other ids; `Owner::of` copies it to `ances`.
- `network/session/steps.rs`, after `Owner::of`: set `chair` once the client tracks sitting.
- The shadow pet's trail (particle 0x7f): `particles.rs` `Particles::shadows()` gives owner,
  position and opacity, but `pets.rs` has no draw call taking them, so the trail is not drawn.

## Findings not in code

**Silkworm** (`140406bb8`-`140406cf0` inside `RenderAPet` `1404056a0`; `DrawSilkworm` `14045c460`)

- Drawn at (x, y + bounce - 16), pet scale x 0.5, in the base colour of item + 1. A force colour
  replaces body and lines.
- Speed 0.5, or 1.5 when |steps[0].speed.x| > 20.
- Rise when the attack time is above 0 or speed.y < -80; Fall when speed.y > 80; Dance at 1.5 when
  the battle action is 0 and the owner dances.
- In battle, action 3 is dead (y + 16) and action 9 is sick.

**`SetPetWalkRunJump`** (`140a98040`)

- speed = max(minSpeed, distance to steps[0] x mult); velocity = direction x speed, taken before
  the move; each axis moves toward the target by speed x dt; left = steps[0].left.

**`SetPetFlyWalk`** (`140a97920`)

- Timer above 0: it counts down and sets `IsFlying`, `IsTakeoff` (timer > FlightTimeStart),
  `IsLanding` (timer < LandingTimeStart) and `IsPunching`. Landing moves each axis toward
  steps[0] at LandingSpeed. Flying aims for the heel + (dir x FlyingOffset.x, FlyingOffset.y - 40)
  and warps past WarpDistance. Beyond 16 px the velocity approaches direction x 2 x distance at
  FlySpeed x dt, otherwise 0 at 5 x dt, plus a random +-10 per axis.
- Timer at 0: walk to steps[0] + (dir x WalkOffset.x, WalkOffset.y) at WalkSpeed; `IsWalking` when
  |steps[0].speed.x| > 0.1.
- Always: owner speed.y > 0.1 resets the timer to FlightDuration (`140a97bf4`).

**Render objects** (5.43): 32x32 cells of `extra_file`, bottom centre at the pet, scale 1. With
`plain()`, bounce, rotation and force colour apply too.

**UFO pet** (`140443e50`, after 2 s idle): asleep, the centre of the tile under the owner, y - 6;
sitting, chair y - 40 and chair x - 10 facing right or - 2 facing left.

**Chair position** (`1403f9700`, then `1403b7b80`): tile left + 26 (+ 18 if flipped), tile top + 24,
then:

| Items | Adjustment |
| --- | --- |
| 0x28c | x + 6 if flipped, otherwise - 6 |
| 0x2b30 | y - 7 |
| 0xda, 0x1160, 0x1e3a, 0x2306, 0x23a8, 0x24d8, 0x2a18 | y + 1 |
| 0x1142, 0x1812, 0x1814, 0x183e, 0x2cfc | y + 2 |
| 0x23ec | y + 5 |
| 0x18b4, 0x2fa6 | y + 6 |
| 0x2a90, 0x2d08 | y + 8 |
| 0x2f1c | x - 2.5 (+ 2.5 if flipped), y + 2 |
| other `is_chair` items | `chair_offsets[0]`, x negated if flipped |

**10th clothing value**: the ancestral slot. `Setup` `14043fa40` reads NetAvatar+0x2e8 at
`14043fbe7`; `OnSetClothing` stores it at `1405112db`.

**Battle emitters**: 6 of the 398 V2 particle fields in `BattlePets.xml` are not 0 (1 twice, 11,
47, 53, 206). Start them beside `Reply::launch` in `pet_battle.rs` once the emitter system exists.

## XML pets the reader refuses

- MightyEagle and Slayer7sNevermore use `SetPetFlySit`.
- ShadowYou uses `RenderClone` and `SetTint`.
- CinderSprites does vector arithmetic inside `RenderPet`.
- MechasaurusRex mirrors its gun after a turn.
- BloatedBullfrogBalloon and LanternsChronoReaper have no `RenderPet`.

## Unsure

- The render objects' rules and most XML rules come from 5.43; cell tables of eight objects were
  also found in 5.63.
- Assumed for XML: `StopIf` and untyped conditions mean "or"; `UsePetForceFaceTime` defaults to
  true; curve scale multiplies the sprite's scale; a state change in any machine restarts every
  matching animation.
- Ignored: `PetUpdatesFacing`, `IsPetWithLight`, `IsPetBehind`. It is not known which two points
  `distanceToPet` measures.
- DiscoballPet (15278): movement class not decoded.
- The other 51 `OWN_RENDERER` pets are not started.
