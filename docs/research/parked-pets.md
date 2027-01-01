# Silkworms, XML pets and pets with their own drawing

Parked on 2026-12-22, connected on 2026-12-25. Findings are from reading 5.63 unless marked 5.43.
Nothing here was compared with the running original.

## State

| File in `client/src` | Content |
| --- | --- |
| `pet_silkworm.rs` | `DrawSilkworm`: `Pose`, `Worm`, `parts`, `draw`; sheet `game/selk.rttex` |
| `pet_objects.rs` | Cells of 17 pets whose render object only picks cells |
| `pet_sprites.rs` | 23 more with rules of their own, and what all 40 draw, second pet included |
| `pet_own.rs` | 27 whose object remembers something: followers with their own trail, balloons, state machines, pairs |
| `pet_files.rs` | Pets an ItemRenderers XML draws: movement, state, particles, drawing |
| `item_renderer.rs` | Reader and player for the XML files, shared with clothing |

## Not drawn

- 16384 Shadow-You: its file draws a copy of the avatar (`RenderClone`).
- The Food Replicator's clouds and the Avocado Advocate's punch effects.
- The shadow pet's trail (particle 0x7f): `Particles::shadows()` gives owner, position and opacity,
  but `pets.rs` has no draw call taking them.

## Findings

**Pets with a state of their own** (`pet_own.rs`, added 2027-01-01)

- Recorded by running each item's 5.63 constructor, `Init`, `Update`, `UpdatePet` and `RenderPet` on
  made-up avatars: cells, cell times, offsets, and the follow settings of `FollowPlayerBehaviour`.
- Read in 5.43: the order of the conditions, the flights, and what the twin hat adds.
- 7648, 12304 and 6756 were not run. Their rules are 5.43; the constants of the owls' `RenderPet`
  (`1401959e0`) were compared with 5.63.
- Nothing here was compared with the running game.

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

**`SetPetFlySit`** (`140a97710`; body read in 5.43)

- Until the timer reaches FlyTime the pet flies as class 1 does. Then each axis moves toward the
  owner + (dir x Offset.x, Offset.y) at Speed; within one pixel it stops and faces as its owner.
- An owner action other than 0 restarts the timer.

**`ItemConfigRenderObject::RenderPet`** (`1402246a0`)

- `UsePetForceFaceTime`: without a forced side the pet faces as steps[0].
- `PetUpdatesFacing` (not in 5.43) mirrors the file's movements by the pet's side, not the owner's.
- The twin hat's second pet comes first, at the pet + `PetOffsetDuplication`, negated when the
  owner faces left. It does not lag behind.
- `UpdatePet` runs only for class 0x26 (5.43). `distanceToPet` is the distance from the owner's to
  the pet's bottom centre (`140a959b0`).

**Pet battles** (5.43): `ClientPetBattle` calls `PetRenderer::Render`, which knows neither render
objects nor files, so every pet shows its item's sheet by class, or its `BattleAnimation`.

**Render objects** (5.43): 32x32 cells, bottom centre at the pet, scale 1. The cell tables also
found in 5.63 are listed in the headers of `pet_objects.rs` and `pet_sprites.rs`.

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

## Unsure

- Assumed for XML: `StopIf` and untyped conditions mean "or"; `UsePetForceFaceTime` defaults to
  true; curve scale multiplies the sprite's scale; a state change in any machine restarts every
  matching animation.
- Ignored: `IsPetWithLight`, `IsPetBehind`, and a `StopIf` before a movement in `UpdatePet`
  (Hugo, 14710, keeps moving while its owner is transformed by an item).
- Item tags come only from the pet's own file. Wings of Ahool (14632) asks for tags no file sets.
- The clothes' own player of a pet's file (`clothing/render.rs`) does not know the pet's speed and
  side, so what `Update` starts there may follow the wrong state.
