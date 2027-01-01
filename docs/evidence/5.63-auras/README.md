# Auras and other drawings around the wearer

Client 5.63, class code run in an emulator from the runtime memory image; names and particle
callbacks from the 5.43 Windows client. Not compared with the running original client.

## Why they were missing

The game passes tint 0 to `RenderAura`, `RenderBehind` and `RenderInFront` (`140402433` and after).
The first recording passed white, and many classes draw nothing then. With tint 0, 87 items draw
before the body and 62 after it. `every_class_that_draws_around_the_wearer_is_covered` in
`client/src/clothing/classes_tests.rs` lists them and fails when one has neither a drawing nor a
written reason.

Some were missing for a second reason: artifacts (items.dat action 107) are worn in a tenth place,
which the class drawings and particle rows did not read. This hid 11134's particles, 12224, 12432,
12434, 13268 and 13680. The coverage test now wears each item only where items.dat puts it.

## Where the numbers are

- `classes.rs`: pictures and curves from the recording.
- `orbits.rs`: things that circle (9712, 10496, 10886, 11714, 11724, 13632), as formulas.
- `emitters.rs`: particles. Kinds in `UNDER` lie behind the wearer. Callbacks are 5.43 only.
- `timed.rs`: items whose look depends on what their wearer did before (shawls, wings, crowns,
  the Steampunk Clock, the Helping Hand), with one state per player.
- `pet_sprites.rs`: the Legendary Owl (11142).
- `aimed.rs`: punches that follow the target (10626, 11312, 11718, 11762, 12172, 13188, 13552, 13554,
  13828). The class code was run with a target above, level and below, on both sides, and
  `aimed_tests.rs` holds what it drew. The same file has the Ultra Sportsball Bat (10250), which
  floats after its wearer; that is 5.43 only.
- 11134's picture, the sparks of 13112, and the thrown weapons and trails of 12176 and 13572 are
  5.43 only.
- 9954 is a null item and 10456 a block, so neither can be worn.

## Copies of the player

A copy draws every part of the player in one colour, then applies a saturation, brightness and contrast.

| What | Items | Evidence |
|---|---|---|
| Trail of fading copies (`AvatarSilhouetteRender`) | 14304, 16314 | 5.63 particle 395: start `140842795` (feet -4, +4; its value is the strength), update `14085c2c4` (loses 1 a second), draw `1408543f1` (opacity is the value + 0.2) |
| A copy beside the player (`RenderClone`) | 16384 | 5.63 `140a91570`: the offset is mirrored with the pet, drawn in the tint of the file (black, half see-through) |
| The player as a picture (`PlayerSpriteRender`) | 15612 | 5.43 `1410bad00` only: feet in the middle of a 128x128 picture, facing right, without shoes and trousers |
| Coloured outlines (`AvatarOutline`) | 14414, 14604, 15698, 15800, 15980, 15982, 15984 | 5.43 `1410a5a20` only: size and colour over time |
| Two built-in outlines of 11050 | 11050 | 5.63 `1404014a3` |

They were looked at in our client on the private server (14304, 16314 and 16384 also walking), not
beside the original.

## Known gaps

- The phases between throwing, sticking and returning of 13552, 13554 and 13828 are 5.43 only.
- The recording cannot show how fast frames change that advance once per update: 10148, 10714,
  10754, 10804, 11238, 11322, 11378, 11672, 11792, 11906, 11908, 12188, 12404, 12418, 13068, 13966
  (and 12224, 10726). The pictures are from the recording; the times and the order of the states
  are 5.43 only. Whether 5.63 kept them is open.
- The four glow rings that 5.43 draws for 10714 are not in the 5.63 recording and are not drawn.
- 14146 and 14148 have a trail emitter that 5.43 never switches on; it is not drawn.
- The owl's trails start with the wearer's speed, not the delayed one the pet follows.
- A back item and an artifact that both use punch type 246: only the artifact answers.
