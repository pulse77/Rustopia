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
- `pet_sprites.rs`: the Legendary Owl (11142).

## Known gaps

- Punch looks that follow the target: 10626, 11312, 11718, 11762, 12172, 13188, 13552, 13554, 13828.
  They show the plain punch. 12176 and 13572 draw theirs with particles.
- Not drawn: 10250 (absolute place in the recording), 10456 (fox tails), 11134 (cell unknown),
  9954 (hammer glow).
- Frames that advance once per update in the recording, so their speed is not known: 10148, 10754,
  10804, 11238, 11322, 11378, 11672, 12188, 12418, 13068, 13966. 12224 and 10726 had the same fault
  and use the rates in the 5.43 code.
- 10714 uses its standing look for every pose. 11906 and 11908 show only the settled frame.
  12404's moon appears without its fade.
- 14146 and 14148 have a trail emitter that 5.43 never switches on; it is not drawn.
- The owl's trails start with the wearer's speed, not the delayed one the pet follows.
- 15612 and 16384 show a see-through copy of the player (`PlayerSpriteRender`, `RenderClone`).
  `item_renderer.rs` does not draw copies of the avatar.
- 13112 has shown nothing, standing or punching; not investigated.
- A back item and an artifact that both use punch type 246: only the artifact answers.
