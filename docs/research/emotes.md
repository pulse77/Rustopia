# Chat emotes and faces

Implementation: `client/src/emotes.rs`, drawing in `avatar_render.rs`, particles in `interaction_effects.rs`.
Reference: Windows 2.994, read statically and then measured in the running patched client on an isolated
private server. Live 5.62 was not run. Its binary contains exactly the same emote words, which says
nothing about whether their behavior changed.

## How an emote starts

The client sends `/dance` as ordinary chat. The server answers with `OnAction(text)` for the avatar's net
ID, handled by 14024fde8. Unknown words do nothing.

| Word | State | Update | Ends |
|---|---|---|---|
| /wave | 7 | 1400c0fd4 | 2 s |
| /dance | 8 | 1400c10f0 | moving or jumping |
| /sleep | 9 | 1400c2bf0 | moving |
| /yes, /no | 10, 11 | 1400c2e54, 1400c3588 | 3 s |
| /cheer | 12 | 1400c2628 | 3 to 4 s |
| /shower | 13 | 1400c285c | 21 arm swings |
| /fp | 15 | 1400c3724 | 3 s |
| /omg | 16 | 1400c3a44 | 3 s |
| /idk | 18 | 1400c3084 | about 1.3 s |
| /rolleyes | 21 | 1400c45d8 | 1 s |
| /furious | 22 | 1400c4748 | 2 s |
| /fold | 24 | 1400c329c | 9 to 10 s |
| /dab | 25 | 1400d5f8c | moving or jumping |

5.63 adds five body emotes (static recovery from the 5.63 runtime dump, `AvatarRenderData::OnUpdate`
1403da160; not compared with a running client). The state column is the 5.63 byte.

| Word | 5.63 state | Start / update | Ends |
|---|---|---|---|
| /sassy | 0x20 | 1403d9810 / OnUpdate case (the /no shake, arm at 270) | 3 s |
| /dance2 | 0x21 | 1403bf760 / UpdateDanceFloss 1403fab20 | moving |
| /march | 0x23 | 1403bf790 / UpdateDanceMarch 1403fb090 | moving |
| /dance3 | 0x24 | 1403bf810 / 1403fb380 | moving |
| /smh | 0x15 (protocol > 0x6a) | 1403d9870 / OnUpdate case at 1403dc620 | 3 s |

Item effects inside them (dance-equipment particles and sounds, the 1780 launch on /smh) are not drawn.

Moving ends all of them except /wave. A jump (1400b5394) ends dance, dab, wave, cheer and shower at once.

## Faces

A face override is independent of the body: avatar+1b4 is its number, +1b8 the seconds left. `/love` is 14,
`/lol` 8, `/troll` 15 and `:P` 3, each for 3 s. Spoken text is searched for smileys by 1402459fc, first match
in the order of `Mood::from_speech`. Without a smiley the mouth moves for 3 s, open for 100 of every 300 ms.
Eyes blink at random (+1324).

While the face is 14 a sparkle appears every 0.1 s and a drifting heart with every second one. While it is 9
(crying, `:'(`) a tear falls every 0.2 s. Both come from the end of 1400c50c4 and run during any body state.

## Drawing

- /yes and /no use `player_arm_thumbsup.rttex` for the arm. It takes the sleeve color when the shirt's
  material is 2.
- /fold and /dab draw the far arm last, over the chest. /fp draws the near hand 1.8 times larger.
- /furious replaces the skin color with 255,100,100. Its random head jitter is computed and then discarded.
- Face layers move by the whole head offset, hair and hats by half of it.
- The fold's head sway follows the game tick (app+2f4), the talking mouth the application tick (app+2ec).

Particles start in 14015f718, move in 140163b38 and are drawn in 140169e74:

| Type | Cell in particles.rttex | Use |
|---|---|---|
| 4 | 13,0 | tear |
| 5 | 14,0 | sleeping Z |
| 6, 7 | 15,0 | love sparkle, heart |
| 8 | 0,1 | soap bubble |
| 11 | 3,1 additive | slap flash |
| 20 | 8,1 mirrored | shower steam, stomping dust |
| 57 | 8,1 additive | steam from the ears |

## Evidence and results

Files are in `docs/evidence/emote-animation/`. The helpers take the automation virtual environment; set
`PARITY_ROOT` when running from a worktree.

- `record.py` and `scenarios.py` record the pose before and after each native update, every random number it
  drew and every particle it added. `pack.py` writes `native.json`: 50 scenarios.
- `emotes::tests::native_emote_replay` restarts from the native state on each update and feeds it the recorded
  random numbers. **All 8653 compared updates and all 579 particle starts match** (tolerance 0.01). Covered:
  all 14 body emotes to their natural end, each interrupted by walking, four by jumping, facing left, repeated,
  chained, in mid-air, an unknown word, hearts while standing, walking, nodding, dancing and sleeping, and
  tears while standing and walking.
- `moods.py` records faces. All 30 words and smileys match in number and duration (`native_moods_match`).
- `frames.py` saves a native screenshot with the pose behind it. `POSE=... parity_scene` draws the same pose.
  27 pairs were compared by eye, six of them facing left. This found the thumbs and the dab's missing arm.
  Pictures are not retained; they support layout, not timing.

REA 7.1.0 confirmed the executable's hash and function table. Its own Ghidra import exceeded the 330 s limit,
so the function evidence comes from the project's existing Ghidra database.

## Known gaps

Not implemented. With these items or places our client plays the plain emote, or nothing:

- **Instrument dances:** guitars 1570, 1710, 1712, 6044 (1400c1a24), tambourine 1714 (1400c1d14), saxophone
  4644 (1400c1f1c), lyres 7246 and 7996 (1400c2338). All but the tambourine add note particles 22 or 23;
  7996 also sets face 21. 1400d6708 picks the dance from the held item.
- **Item effects:** sparks (particle 163, 1400d64bc) and lights while dancing or dabbing with hand 3300, feet
  6780 or back 7670, the beat sounds of hand 3594 (1400d62f8), and the facepalm rockets of shirt 1780.
- **Automatic poses:** dancing after 3 s near tile 6300, sitting on chairs after 2 s (14027ba8c, 1400de030)
  and lying in a bed (1400dd354).
- **States 3, 17, 19, 20 and 23:** not all of their triggers are known.
- **Equipment motion:** spinning hats (+131c) and the bobbing of special equipment (1400ac9f4).

Implemented from the code, but not measured against the running client:

- **Particle movement** after the first frame (140163b38), compared only in stills.
- **Tears:** their timing and start are measured, their drawing is not.
- **Sounds** of /fp and /furious.
- **Clothes:** every recording used an avatar without clothes. The sleeve color of the thumbs, head offsets
  of hats and face items, and the held-item rules for /dab and /fp are unconfirmed.
- **Punching and building:** we cancel the emote, because they are states 4 and 5. No recording.
- **Other players:** they use the same code, and `network/trade.rs` has one test. Native was recorded for the
  local avatar only.

Live 5.62 is unchecked. Timing, drawing and item effects may differ, and emotes it starts by another route
would have been missed. This needs a capture of `OnAction` and a recording from that client.

Suggested order: instrument dances and chairs first. Their native functions are known, so they can be recorded
with `record.py` and replayed like the others.
