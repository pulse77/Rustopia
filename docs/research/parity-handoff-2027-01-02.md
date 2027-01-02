# Worn items against the running game: where the work stopped (2027-01-02)

The user asked to stop and write this down. Parity is **not complete**. Everything is committed on the
branch `claude/game-parity-matching-7286b6`, which is not pushed and starts from `5cb3dac` on `main`.

## What was done

- About 50 commits close gaps in clothing, pets, punches, shots, mounts, particles, weathers, names and poses.
  `git log 5cb3dac..` lists them by what a player sees.
- 515 outfits were filmed on the original 5.63 and on ours with the same inputs, and most visible
  differences were fixed.
- The live particles of the same 515 outfits were counted on the original:
  [native.json](../evidence/5.63-worn-particles/native.json). Ours is in
  [ours.json](../evidence/5.63-worn-particles/ours.json).
- State of our counts: 231 of the 518 outfits of
  [outfits.txt](../evidence/5.63-worn-particles/outfits.txt) were counted with the build of `3410916`. 114
  more entries in `ours.json` come from an older build of the same day. The remaining outfits must be
  counted again. The fixes of `07c93fc` and later have **not** been counted or filmed.
- The server's punch list (`server/data/punch_slots.hpp`) lost 11768 and 12392: their classes have type 0.

## How to go on

1. Count all outfits on ours with the current build and compare with `native.json`. The commands are in
   [tools/parity-563/README.md](../../tools/parity-563/README.md), "Worn items". About 45 minutes, and the
   original client is not needed for it.
2. For each difference take a timeline on both clients (`timeline.py`), read the class in 5.43, confirm in
   5.63, fix, add a test, count again.
3. Then the lists below, in order.

`tools/analysis/disasm.py` and `vtable.py` read the 5.63 image without Ghidra. The raw timelines, job files
and small helper scripts of this work are in
`%LOCALAPPDATA%\GrowtopiaRewrite\analysis\parity-2027-01-02`, on this computer only. They are not in the
repository; the films were not kept there.

## Differences still open

**In the last count** (kind: original / ours, average number alive):

| Outfit | Difference | What is known |
|---|---|---|
| 11306 Clam Cruiser | 944: .71 / .51 | only at the landing; probably where the script ends |
| 12186 Phoenix Feet | 1294: 1.12 / .66 | the same |
| 11132 Noodle Bowl Hat | old 390: 4.67 / 2.02, 852 | not examined |
| 11672 Stained Glass Crown | 1127: 6.41 / 3.78 | not examined |
| 12298 Typewriter Hat | 1305: .41 / .32, other place | not examined |
| 7100 | 115: 1.38 / 1.87 | not examined |
| 8018, 9034 | 221: 2.86 / 4.73, 4.07 / 2.82 | random start, probably noise |
| 9612, 13642, 13942 | same number, other place | probably left over from the jump to the start |
| 9132, 10332, 10426, 10500, 11588, 11662, 11766 | small | random or a shift in phase, as far as seen |
| 13460 | 1642: .18 / .36 | its twin 13458 matches; life and interval are both .3 s |
| 14260, 13964, 14028, 14144 | kind shown as 0 | ours reports recipes as kind 0, no fault |
| 11386, 12842 | 1020, 1454 | fixed after that count |

**From older counts, not checked again:** 9758, 11142, 11154, 11244, 11294, 11322, 11384, 11454, 11562,
11704/11706, 12182, 12884, 13428/13430, 13572 (several should be fixed now); 11292 924; 11326 968/969;
11480 1029; 11552 1082; 12402 1357/1358; 12642/12644 1384 and 10674 652 heights; 12850 1449; 13190 1551;
13566 1657; 13828 1698; 13962 1744/1745; 14028 1766-1768; 14050 1762; 14158 1793; 14220/14222 1800;
10250 528, 10284 534, 10888 old 390, and the heights of 13426 and 12632.

**No difference after all:** 5480 (the script never lets go of the charge), 7142, 9462, 12380-12390, 6892.

**Timers that may run at the wrong speed** (see the double-speed rule below): Greg 9732, 9956, 10502,
10722/11120, 10998, 11292/11326, 11314, 10182, 12180, 12658, 13114/13136/13970, 13940, 11012, 7648, 13162
bike feet, 11724, 10496 aura pulse, 11232.

**Seen in films:** 11750/11752 ground mist; 11660/11662, 14048 flames too low or late; 9064 sparkles; 10390
ski places; 3696/10246 and 10166 to film again; 11288/11462/11544/13608 wing timing; 11748/12892/12878
phase; 12378 sleeve; wind surfer arm angles. The outfits whose speed changed (10714, 11238, 11322, 12432,
11878) and 222 outfits changed since the last films need new films.

**Never compared live:** facing left, swimming after the last fixes, death and respawn, names over tall
outfits, sitting poses, the other player's sliding pose and arms, open sky, weather physics. Then trade,
surgery, tutorial and panels, listed in [rust-client-gaps.md](rust-client-gaps.md).

**Smaller leftovers:** pet battle layer; Koi Kite glow while dead; Galaxy Skin dust and outline; petals while
sitting or lying; Lion cape's dance bob; dancefloor 5398 colours; Lightning Horns and Guitar drum loops;
swaying front of 1958; curse and seat jitter ghosts; face alone when there is no body; eye tint; particles of
disguised avatars; sounds of 0xe0a, 0x1f04, 0x1d06/0x1d08 and hats 0x2484/0x2608 at the punch; XML items
14084-15850; 14666/14668 auto actions; 15802 (weather 82); fountain 10682.

**Left out on purpose:** Infinity items 12958/14086/15022, Seed Diary, card and pet battles (future work);
Anzu billboards, shop, ads and telemetry; Beastformer wings and trail; special name styles (document only).

## Rules found while counting

They explain most of the differences, so check them first. Read in 5.43 and confirmed by the counts.

- **Double speed.** The original draws an avatar twice a frame, for the shadow and in colour, and each pass
  calls `Update` of every worn class. Timers and random draws in `Update` or a `Render` method run twice as
  fast, unless the method compares the last tick or asks for the render pass. `clothing::draws(player)` gives
  the factor. Pants 10914 and shirt 14414 have no shadow. `AddClothingParticles` runs once.
- **A timer that counts up to its limit sends on the update after.** So .1 s is seven updates, not six.
- **`AddEmitter` always starts one. `ToggleEmitter(true)` only if the last is gone**: `waits` in
  `particle_v2::Emit`, `.waits()` on a row of `emitters.rs`.
- **`UpdateEmitterVars` writes its values on every update**, so a life time given there only starts to run
  when the calls end. An emitter that nobody switches off burns out afterwards: `.over(seconds)`.
- **The action leaves PUNCH for a moment between quick punches.** Classes that compare it with the last state
  act on every punch (`EachPunch`). `OnPunchStop` comes 250 ms after the last punch. Flashes that come once
  for a row use `PunchStart`.
- **Type 0.** `OnPunchStart` goes to every worn class whose type equals the player's. Classes of type 0 (11768,
  12392, 12834/12836, 13168, 13402, 14144) answer ordinary punches only.
- **An emitter without `infParticles` or `infLifeTime`** ends at once and starts again on the next frame.
- **Velocity towards a target** (kinds 392, 519, 640) starts at the emitter's place without `m_offset`.
- **Crowns** 11116, 12182, 12884 and 13068 count from where the hat was drawn, not from the feet.
- **Followers** write the pet's place as their own place plus 16 or 32 down.
- **Steps** (10678, 11244, 12888) remember the last tile; landing on the same one again sends nothing.
- **Blending.** Additive and normal multiply the colour by alpha twice, premultiplied does not. XML sprites
  without `blend` are normal.

What misleads in a count: leftovers of the outfit before, random kinds (up to a third between two runs of
the original), kind 1675 of the original itself, and everything in the last 100 ms.
