# Clothing effects

What 5.63 does with special clothes, and what `client/src/clothing/effects.rs` covers. The full
list of items with a class of their own is `coverage/clothing-classes.tsv` (1215 rows).

Evidence labels: **5.63** means the item IDs and the branch were checked in the 5.63 dump.
**5.43** means the number was only read in the 5.43 client. Later comparisons with the running game are
in the last sections and in [parity-handoff-2027-01-02.md](parity-handoff-2027-01-02.md).

## How an item gets its class

Slots, in the order of the clothing array: hat, shirt, pants, shoes, face, hand, back, hair,
chest, ances.

`AvatarRenderObjectCache::GetObjectByID` (5.63 `140488880`) returns the object for a worn item:

1. A map filled at start-up (5.63 `14047c380`, entries added by `140488690`): 739 items.
2. Otherwise the item's `GameData/ItemRenderers` XML file, as `ItemConfigRenderObject`
   (`1401ccd80`): 331 items. The client reads these in `item_renderer.rs` and `clothing/render.rs`.
3. Otherwise the render flags in items.dat: 145 items. They become a variant of another item,
   an overlay (`1402bd340`), a whole-figure replacement, a cape with a front half (`1401c7630`)
   or the generic animated item (`1401c8660`).

Everything else is an ordinary picture, apart from the ID checks inside `AvatarRenderer` and
`AvatarRenderData` listed below. Two full sets are swapped for one object: Rayman (5481) and the
Armored WinterBot (9173).

Between 5.43 and 5.63 only 16308 got a new class. New ID checks in 5.63 are 11384 (Matrix Visor),
11288 (Wyvern Wings) and 13258 in the jump, and 11306, 11750 and 14068 in the height offset.

## Render flags in items.dat

| Bit | Meaning | Client |
| --- | --- | --- |
| 0x1, 0x2 | Steps through the first frame list; 0x2 swings back and forth | yes |
| 0x4, 0x8 | Drawn over the whole figure; 0x8 moves it up | missing, exact place unsure |
| 0x10 | Two pictures at one place | yes |
| 0x20, 0x40 | Same as 0x1 and 0x2 for the second list | yes |
| 0x80 | Takes the skin colour | yes |
| 0x100, 0x200 | Takes the seed's colours | missing |
| 0x400 | First picture runs through the rainbow | missing |
| 0x800 | Second picture runs through the rainbow | yes |
| 0x1000 | Four faint additive copies that pulse once a second | yes |
| 0x2000 | Hides both arms | yes |
| 0x4000 | Hand item leaves the hand while punching | yes |
| 0x8000 | Second glove on the back arm, one cell to the right | yes |
| 0x10000 | Only animates while the back glider is open | yes |
| 0x20000 | Replaces the figure | Rayman only |
| 0x40000 | Two orbs over the shoulders | yes |
| 0x80000 | Cape: first list behind, second list in front | yes |
| 0x100000 | Looks like another item | missing |

A frame lasts the item's effect time, or 200 ms when it has none. 134 flagged items also have a
class that picks the frame itself, for example Monarch Butterfly Wings 7196 and the Laser
Scimitars 9116 to 9122. They keep their plain picture until those classes are ported.

## Hidden parts and stand-in pictures

`AvatarRenderer::IsAvatarPartHidden` (5.63 `1403fe450`) asks all nine worn items for the parts they
hide: the items.dat v20 byte at ItemInfo+0x78, bits head 1, face 2, body 4, front arm 8, back arm
16, legs 32. A hidden part takes its clothes along: head with hat and hair, face with the face item,
body with shirt, back and chest item, legs with pants and shoes, an arm with what it holds. Without
a head the body is `player_body_only`; without a body the head is `player_severedhead`. 5.63 also
asks each item's own class (vtable +0x198); those answers are not ported.

`RenderFaceItem` (5.63 `1404102a0`) draws nothing for items 1170 and 1336, nor for one with visual
effect 28. Many items with a class or a render file keep a stand-in in items.dat (a grey bust, a
question mark for No-Face 3774). It must not be drawn when the class or file draws the item.

No-Face 3774 and Makeup 2698 have effect 28. No client code names 3774: `RenderFace` leaves out the
eyes and mouth when avatar state bit 4 or 12 is set (5.63 `14040fa93`, `14040faad`). That the live
server sets one of them for No-Face is likely, not observed; our server sets neither for that item.

## Heights

`Render` adds the clothing height (`GetClotingAvatarOffset`) before it draws anything (5.63
`140402195`), so every part of a render file starts at the raised height, shoes included. Only
ordinary shoes and bare feet take it off again. `RenderBehind` gets 24 less (5.63 `140402a0f`,
`140402b14`), as does the whole Rayman figure. Two files agree: the back and front of
`Shiftcruiser.xml` (30 and 6) meet only then, and `RidinTruck.xml` lifts its rider by 14 and lowers
the truck by 14.

## Wings

Checked in `RenderBackpack` `14040af50` and `OnUpdate` `1403da160`; sizes and speeds are 5.43.

- **Da Vinci 8286, Legendary 1784, Shamrock 9422, Heartwings 7834, Dragon Knight 7734**: a two by
  two sheet of 64x64 frames, drawn once per side with the right side mirrored. They look the same
  whichever way the wearer faces. On the ground the wings are open. A jump snaps them down and up
  again, after which they fold. While gliding, Legendary Wings keep beating. Shamrock Wings beat
  on the ground too.
- **Angel of Mercy 8552**: a pack that follows the pose, with a pair of 64x64 wings behind it.
- **Golden Razor 4534 and 8620, 8862, 9172, 9182, 9394**: two mirrored pictures that switch
  between an up and a down pose.
- **8302 and 8308**: mirrored pairs with the ordinary animation; 8302 also puffs.
- **9088**: a glowing pair whose halves swing in opposite order.
- **820, 1934, 7670**: orbs that float over both shoulders.
- **1958**: two swaying rings behind the body and two in front.
- **8586 Robotic Tentacles**: 64x64 frames for standing, walking, jumping, falling and punching.
- **Teeny Golden Wings 2392**: no special case, only the ordinary two-frame animation, which the
  client already had.

Back items 3134, 6004, 7304, 7910, 9732 and 9956 are not drawn by this function. Some of them are
auras drawn elsewhere, which the client does not draw yet.

## Parasols and gliding

Checked in `RenderFrontArm` `140410d40`. The glide rules themselves are in `swimming.rs`.

- **Parasol 1020, Oil-paper Umbrella 7034, Giant Falling Shamrock 9424**: while gliding and
  falling, the open picture (next cell) stands upright eight pixels along the raised arm.
- **Ring of Winds 1876**: next cell while gliding, a whirl around the wearer, and the wearer
  hovers.
- **Draconic Rocket Parasol 7696**: opens on every jump, and drops yellow sparks while gliding.
  It also plays `audio/burn.wav` then, which the client does not do yet.
- **Yellow Umbrella 13694**: next cell while gliding (5.43). Its fixed arm pose is missing.
- While a hand glider is open, the arms swing to 200 degrees when falling instead of 330, so the
  parasol stays overhead.

Missing: the frame lists of Darkest Skull Parasol 10186, Lightning Umbrella 11292 and Pineapple
Parasol 11988. The double-jump smoke of 7696 is a ParticleV2 emitter (0xbc).

## Jetpacks and trails

Checked in `OnJump` `1403c2b40` and `AddClothingParticles` `1403a90f0`. Particle motion is 5.43.

- **Soda Jetpack 1762**: two streams for half a second after a jump and while gliding.
- **Hot Sauce Rocket Pack 9610**: the same, but only from the second jump or while gliding.
- **Super Squirt Gun Jetpack 4880, its pants 4946, Space Thruster Boots 6372**: two water or
  thruster streams under the same rule as the soda pack.
- **One effect per jump**: Vampire Capes 1166 and 3112 (bats), Crystal Cape 1738, Autumn Wings
  1824, Shamrock Wings 9422, Golden Razor Wings 4534, Diamond Rocket Shoes 1940, Ride'O'Gold 2574.
- **Trail after a jump**: backs 1550, 1674, 1824, 1936, 1938, 1970, 3104, 6334, 9114, 9394, 9422,
  shoes 2216, shirt 1780. It lasts half a second, or a second for 1550 and 1938.
- **While walking**: Crystal Cape 1738 leaves sparkles.

Streams stop under water. Nothing is added for invisible players.

## Rayman

Checked: hair vtable `1415a64b0`, `RenderBackArm` `1404089f0`. Frames are 5.43.

- **Fist 5480** hides both arms. One fist hangs at each side; the front one is gone while it flies.
- **Hair 5482** has its own frames for rising and falling and spins while gliding.
- **All five parts** (5480, 5482, 5484, 5486, 5488): the whole avatar is replaced by a 64x64 figure
  from `game/transmografication.rttex` with its own standing, walking, punching, jumping, falling
  and gliding frames. Ghosts keep the ordinary figure. The client picks blinks from the clock
  instead of the shared random numbers, at the same one-in-four rate.

Missing: the arm that winds up while the punch charges (5.43 `UpdatePunchRayman`).

## Hovering and vehicles

`GetClotingAvatarOffset` `1403b9d70` moves the whole avatar. Floating items bob around five pixels
up: 1876, shoes 1496, 1740, 1758, 3074, 6372, 8834, 9252 and 11628, pants 4946, chest 6064, hats
8496 and 10016. Mounts and cars use a fixed height from 8 up to 3 down. The order of the checks
and the extra movement of some vehicles were not fully read. The three IDs new in 5.63 are missing.

## Pacifiers, and clothes that change when put on again

- Pacifier 1768 is an ordinary two-frame face item. Phoenix Pacifier 2854 is a hand weapon. Neither
  has a special case in these classes.
- No class picks a new look when an item is put on. 26 classes react to it, but they restart an
  animation. The only random one is Band Leader's Baton 14050, which picks the time of its next
  throw. A look that changes on re-equipping must therefore come from the server, as a new item
  ID or a transmuted look, and the client already draws what it is sent. This is a conclusion from
  the code, not something seen in the live game.

## Only listed: ParticleV2

These need the parked emitters (`parked-particle-v2.md`): Mercy Wings 8552 (0xfb), Robotic
Tentacles 8586 (0xdd), Rayman's Hair 5482 (0x38), Rayman's charge (0x37), Draconic Rocket Parasol
7696 (0xbc), 5020 (0xe, 0xf), 9760 (0x18a), 10180 (0x1fe).

## Still missing

- XML render files: 208 have particle systems that are not drawn (`parked-particle-v2.md`), 11 use
  copies or outlines of the avatar, 10 music and 9 colour effects. They are drawn as far as they are
  understood while sitting or lying in a bed, and not at all in the robot and kangaroo poses.
  `RenderTransform`, `ShouldHover`, `DisableWalkAnimation`, `Head.Sprite`, the arm-in-front options,
  face and emotion values and the punch sound are read but not used. `onIce` and
  `onMud` are always false; no installed file asks for them.
- The classes in `clothing-classes.tsv` with source `code`, other than the items named above. That
  is the work list.
- Special cases seen but not ported: Cape of Shadows 2642 (jump shadow), sparkles of hats 2486 and
  4626, shoes 3696, chest 8924 and hands 2450, 7574 and 7760, comet hair 8306, idle splashes of
  4946 and 6372, back item 7416, Matrix Visor 11384, and the jump cases of 11288 and 13258.
- Vehicles, hats, faces, shirts and pants were checked for the IDs they test, not for every
  drawing detail.

## Items drawn from recorded classes (2026-12-22)

`client/src/clothing/classes.rs` draws 309 items from 270 classes. Its table was recorded by running
the 5.63 classes' own code from the memory image, not by watching the running game. A few were seen in
the Rust client on the private server: the wings Garuda, American Eagle, Pegasus, Archangel,
Bloodmoon, Heartbreak and Royal Spirit; the mounts 13258, 12042, 11468, 13120 and 10688; the auras
11352 and 10502. The rest have only the table's own tests.

- 5.63 `AvatarRenderer::Render` calls `RenderAura` once (`140402433`), before the body, then
  `RenderBehind` (`140402a4c`). Render-file auras follow the same order now.
- Heights (`lift`) come from running `GetClotingAvatarOffset` (`1403b9d70`) for every item in the table.

Still missing or doubtful:

- 45 "other" items were not reached. Hand items: see below.
- No sprite was captured in the first round for these (eight are drawn since, see below): 5088, 5200, 5206, 5266, 6144, 6754, 7104, 7582, 7762, 7950, 9134, 9376,
  9420, 9470, 9612, 9648, 10044, 10066, 10132, 10248, 10504, 10686, 10720, 10878, 10914, 10990, 11306,
  11704, 11706, 11904, 12180, 12186, 12878, 14048, 14076, 14146, 14148, 14240 and 14960.
- Auras 9428, 9712, 10644, 10726 and 11050 only lose their icon; nothing is drawn for them.
- Bad samples: 10390, 11456, 11548, 11552. Orbiting charms are missing on 11714 and 13632.
- 13898 and 13900 always use the air pose; 10424 and 11478 are untinted; so are the balloons. The
  sheet name of 9006 is inferred.
- About 50 items restart their motion after roughly 8.25 s. A replayed opening animation was removed
  from 11352 and nine others; 11908, 12190, 12238, 12298, 12304 and 13406 could not be checked.
- The changed wearers of 11554-11560, 12646-12650, 12866-12874, 13196, 13220, 13892-13896, 14028, 14068
  and 14070 are in `clothing/guests.rs` (unit tests only).
- Parts drawn by the newer effects system (ParticleV2) are left out.

## Particles of worn items (2026-12-22)

`client/src/clothing/particles.rs` gives off the particles of about 120 items, mostly recorded by
running the 5.63 code from the memory image.

- 5.43 only: 288, 602, the Saturday Wings while dancing, the picture of kind 0x7e, the rules of kind
  0x174 and the mud and juice splashes, details of 2574. Effects made "every update" assume 60 updates
  a second.
- Missing: 10534 (its code failed when run), 7750, 8488 and 13398 (they need the avatar's shadow), cars
  known only by a class flag, BoogerGrossBean and FlamingPepperGrossBean (not examined).
- 1958, 2048 and 2064 should stop while sitting, and do not.
- ParticleV2, parked: 5088, 7350, 7650, 7734, 7912, 8834, 9132, 9136, 9138, 9174, 9176, 9254, 9342,
  9742, 10184.

## Hand items (2026-12-22)

`client/src/clothing/hands.rs` draws 143 hand items that have a class of their own, recorded like the
clothes above and turned with our arm. 78 more draw only their ordinary picture. It also draws eight of
the leftovers: 5088, 5200, 5206, 10044, 11306, 14048, 14068 and 14070.

- The table against the recordings: 1849 of 118763 comparisons differ, mostly fades, 9410's free float
  and punches aimed along our arm. Not explained: 11542 and 12860 facing left (10 to 40 px) and the
  punch of 9606 (23 px).
- 5.43 only: the front rockets of 14048. 5088's tassels snap instead of easing.
- Missing: 15022 (needs its config file), the strings
  of yo-yos, balloons and kites, thrown states, punch-start animations, small arm recoil, the seated
  legs of 11306 and 14048, 5266 (depends on nearby tiles), and 10686 (off by 1 px).
- Changed wearers (`clothing/guests.rs`): missing are the Beastformers' wings and trail.
- Hand items that also need ParticleV2 (parked):
  6866, 6868, 6870, 6872, 6874, 6876, 6878, 7098, 7142, 7696, 8360, 9116, 9118, 9120, 9122, 9410,
  9424, 9606, 9654, 9716, 9738, 10186, 10250, 10278, 10406, 10454, 10494, 10498, 10578, 10600,
  10602, 10604, 10606, 10608, 10610, 10612, 10614, 10626, 10652, 10670, 10714, 10888, 10922,
  10952, 10954, 10956, 10958, 10960, 11006, 11158, 11248, 11292, 11298, 11312, 11316, 11326,
  11358, 11380, 11438, 11440, 11464, 11620, 11668, 11710, 11718, 11762, 11786, 11874, 11994,
  12172, 12176, 12350, 12384, 12404, 12410, 12420, 12628, 12846, 12850, 12870, 12880, 13064,
  13118, 13188, 13332, 13410, 13426, 13484, 13572, 13578, 13638, 13828, 13834, 13936, 14050,
  14072, 14144, 14188, 14220, 14222, 15022, 15148.
- Leftovers that also need ParticleV2 (parked):
  5088, 5200, 5206, 6144, 7104, 7582, 7762, 7950, 9420, 9470, 9612, 10044, 10248, 10504, 10686,
  10720, 10878, 10914, 10990, 11904, 12186, 14048, 14076.

## Surfing and trails (2027-01-01)

`clothing/surfing.rs` and `clothing/trails.rs`. What floats was read in 5.63 (`14051c465` and the
classes' +0x290); poses, heights, pictures and trails are from 5.43 only. Nothing was compared with the
running game yet.

- A class replaces the ordinary picture of an item only when its object knows the item's number
  (`m_id`, 5.63 +0x24). The constructors of 752 registered objects were searched for that write. 9648
  and 9610 never get it, so their ordinary pictures stay and 9610's front half is never drawn.
- Trails: water behind surfers, mud, figure skates on ice, jet skis, star fighters, and the punches of
  the narwhal staffs 7470 and 9738. Ice blocks take their colour from their seed; the five colours that
  tile 5398 cycles through are not followed.
- Inferred: a board held on land shows nothing at the feet, because that cell lies outside its sheet.
- `client/src/clothing/stances.rs` has the arms and feet that about sixty other items set in their
  `Update` (hand items, bikes, boards, wings, hair and the Crescent Charm). Every class with such
  code was found by scanning the 5.63 vtables, and its numbers and conditions agree with 5.43. Item
  by item the order is that of the slots, so the charm wins over the hand. Unit tests only.
  Missing: an Axe of Ragnarok (14072) that is stuck in a block or flies back, and the rest angles
  some classes have on mannequins. 14050 sets arms only where no player is behind the figure.

## Compared with the running game (2027-01-01)

515 worn items were filmed on the original 5.63 and on ours with the same inputs: standing, walking,
punching, jumping and falling. The same timeline was also played to the 5.63 classes themselves, run
from the memory image, and compared with ours frame by frame. Films settle what the second method gets
wrong: tables that the game fills on first use read as zero there, timers kept by the avatar stand
still, and the clock of an item starts when it is put on, so a constant shift in phase is no difference.

- `clothing/animated.rs` holds items that keep a state over several poses: petals, Wings of Glory, the
  Cloak of Hoveration, jellyfish, circling signs, scarves, capes that close, halos and others. Its
  numbers were read in 5.43 and checked against the 5.63 timeline.
- A season crown has no outline around its jewels. Cloak of Hoveration flares after its wearer stands
  still. Both were seen in the original.
- Not ported: the other heights of the petals while sitting or lying.
- Known differences: ground mist of 11750 and 11752 is too low and bright, 9730 is too bright, and
  13458 and 13460 have too much ground smoke. The films were made before the last fixes and have to be
  repeated. Only facing right was compared.

## Found by filming both clients side by side

- **Slot emitters.** Whatever place a class gives one of the `clothingParticleEmitters`, `AvatarRenderData`
  (5.43 `140a24cd0`) moves it each update to the wearer's feet plus the lift, or to 8 below the middle of the
  tile while sitting or in bed. Only `m_offset` survives. Classes that override
  `NeedParticleEmitterPositionOverride` (5.63 slot `+0x200`) keep their own place: 7950, 7696, 10186, 9606,
  8954, 7196, 6866-6878, 8486, 9344, 9326, 7098, 7762, 7256, 9210, 9410, 6756, 7142, 8360, 8374, and 9654 and
  7748 through `m_ignoreClothingPos`. Emitters made with `AddEmitter` are not affected.
- **Background particles** (`isBackgroundParticle`) lie behind the foreground tiles and need detail above 0.5.
- **Lines** are always one smoothed device pixel: `DrawLine` (5.43 `140b488f0`) ignores its width.
- **Cars that smoke** also come from classes (5.63 slots `+0x230` and `+0x2b8`): 11306, 11308, 11700, 13258, 13260.
- **Jet Ski Chariot 10390** has a jet ski on a rope ahead and holds its back arm at 270 degrees.
- **Skateboards 13334 and 14024** sit 6 lower than the sole, and are in the hand during a jump.
