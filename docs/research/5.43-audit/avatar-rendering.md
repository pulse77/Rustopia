# 5.43 audit: avatar drawing, clothing layers, poses, animation, emotes, faces, skin colour

Static, read-only comparison of the Rust client (HEAD `f5dc72f`) with the decompiled Windows x64
**5.43** client in `references/growtopia-5.43-usable/` (Ghidra 12.2 output with real PDB names).
Nothing was run. The project target is **5.63**. Where 5.43 differs from the Rust code, the Rust
code is mostly recovered from **2.994** (its comments cite 2.994 addresses such as `1400e4a9c`) or
from 5.63 runtime traces, so a difference can be a version change rather than a bug. The
"Needs 5.63 confirmation" list says which ones to check before you change code.

## 1. Summary

The Rust avatar is a reduced version of 5.43 `AvatarRenderer::Render` (140a71f70): 9 clothing
slots, the base body/legs/face/arm sheets, sleeves, thumbs, punch arm, the 1-px-offset
silhouette and the ordinary locomotion and chat-emote state machine. The locomotion and emote
update code (`avatar_animation.rs`, `emotes.rs`) agrees with 5.43 in almost every constant checked:
rates, targets, timers, face numbers, random-draw order, head-offset keep mask, body-lift rules
and jump cancel set. The drawing side has more gaps. The most important difference is **layer
order**: 5.43 draws shoes, then pants, then shirt; Rust draws shirt, then pants, then shoes. Other
gaps: `SKINTINT` goes on the wrong slot; face-item ordering ignores `ItemGoesInFront` and
`UNDERFACE`; eye and pupil colours are fixed; the hurt tint is computed differently; and the
dead-body tint is missing. Most item-specific rendering is also missing: mounts, vehicles,
colorize and dye overlays, avatar render objects, pets, death and respawn animations, and
instrument dances.

Counts over the 69 rows of the table: **Match 45 / Partial 17 / Mismatch 5 / Missing in Rust 0
rows (21 missing feature groups, about 120 named 5.43 functions, are listed in §3) / Rust-only 2**.
The five mismatches are layer order, `SKINTINT` slot, hurt tint, dead tint and the front arm
drawn under `NO_ARMS` shirts.

## 2. Comparison table

Paths: Rust files are in `client/src/`. 5.43 files are in `references/growtopia-5.43-usable/code/game/`.
`ARD` = `AvatarRenderData.c` and `AR` = `AvatarRenderer.c`. The 5.43 action bytes are
`AvatarRenderData::action`. In 5.43 the back arm uses `arm1Angle` (Rust `angles[0]`) and the front
arm uses `arm2Angle` (Rust `angles[1]`). Feet: `foot1y/foot2y` = Rust `bob[0]/bob[1]`.
`face` = Rust `body_frame`. `faceOff` = Rust `head`. `m_offset.y` = Rust `lift`.

### 2a. Colours, tint and passes

| Rust item (file:line) | 5.43 counterpart | Status | What differs (concrete) | Priority |
|---|---|---|---|---|
| `color()` byte order, avatar_render.rs:59 | `ColorCombineMix` 141291930 util/RenderUtils.c:69; `CalcColors` 140a6d3a0 AR:311 | Match | Packed `0xRRGGBBAA`-style uint read as LE bytes `[A,R?..]`: Rust maps 0x6464ffff to (255,100,100); this agrees with how 5.43 constants are used (0x8080ffff = hurt red, 0xdcf0c8ff = pale dead tint). | – |
| Furious skin, avatar_render.rs:91-93 | `CalcColors` AR:311 (`action==0x1c` → skinTint 0x6464ffff) | Match | Same constant, same condition (5.43 action 0x1c = Rust `Emote::Furious`). | – |
| Skin = `player.skin`, avatar_render.rs:95 | `CalcColors` AR:311; default `m_skinColor=0xe6e6e6ff` ARD:10331 | Partial | Rust lacks every other override in CalcColors: pineapple state (0xffffff), AvatarRenderObject `m_tint`/`m_bForceColor`, painted colour with expiry (`m_charFlags2` bit 25), balloon faction tint, charFlags bit 12 or hair 0x4c0 → otherTint 0x808080ff, `charFlags&0x10000` → force 0x2dd96fff on all tints, separate `pantsTint=m_pantsColor`. Default skin matches (Rust avatar.rs:261 0xe6e6e6ff). | Med |
| Dead avatar tint (none), avatar_render.rs:81-83 | `CalcColors` AR:311 (action 10 & deathAnimID<1 & not airlock/gauntlet → skin/other/pants 0xdcf0c8ff; `m_deathStanding` alpha fade) | Mismatch | Rust draws the dying avatar in normal colours for its first second; 5.43 tints the whole body and clothes pale green (200,240,220). | Med |
| Hurt flash, avatar_render.rs:378-383; avatar.rs:416-427 | `OnDamage` 140a2dc60 ARD:11081 (`m_colorOverride=0x8080ffff`, timer +400 ms) + `CalcColors` AR:311 (`ColorCombineMix(skin, override, f)`, f=1 until the last 200 ms then t/200) | Mismatch | Rust multiplies G and B of **every** layer (incl. eyes, pants, face) by 128/255 for 0.4 s, no fade. 5.43 **lerps** skinTint and otherTint *to* (255,128,128) (so non-white skin becomes exactly 255,128,128), leaves `pantsTint` and eye/pupil colours alone, and fades back over the last 200 ms. Only `OUCH_POKED` sets it; `OnDamage` also switches to action 7 (pose, see Missing). | Med |
| Silhouette pass, avatar_render.rs:409-447 | `NetAvatar::OnShadowRender` 140b7e770 Net/NetAvatar.c:10491 → `Render(-4, +4, colour alpha=128·k/255)` with `RENDER_MOD_PLAYER_SHADOW` | Match | Offset (-4,+4) and 50 % black agree. Rust omits the world-lock condition (item 0x12c2 owner) that changes the alpha factor `k`, and coloured-shadow variants (0xa0ff8080, 0x283cdc80, 0x57ebffff) in `OnRender` AR:2965. | Low |
| Face skip in shadow, avatar_render.rs:269 | `RenderFace` AR:9862 (whole eye/face block skipped when `param_6`≠0, charFlags bit 4/12, ROFlags&8) | Match | Same effect for the shadow pass; charFlags/RO-flag cases absent. | Low |

### 2b. Layer order and body

| Rust item (file:line) | 5.43 counterpart | Status | What differs (concrete) | Priority |
|---|---|---|---|---|
| Overall order, avatar_render.rs:177-377 | `AvatarRenderer::Render` 140a71f70 AR:3524, ordinary path AR:4250-4766 | Mismatch | 5.43 ordinary (no vehicle) order: Backpack(6) → ChestItem back pass(8) → BackHat(0) → BackHair(7) → BackArm (if `CheckIfRenderBackArmInTheBack`) → Body+legs → FaceItem if UNDERFACE → Face → **Shoes(3, non-foreground) → Pants(2) → Shoes (foreground) → Shirt(1)** → Frontpack(6) → ChestItem(8) → face/hair/hat group → Accoutrements → FrontArm(+hand item) → BackArm if `…InTheFront` → ShoeWings. Rust: back → back arm → body → legs → face → **shirt → pants → shoes** → neck → face/hair/hat → front arm → held → folded arm. Rust has shirt below pants and shoes; 5.43 has it above. This is visible with long shirts or tucked pants. | High |
| Back item first, avatar_render.rs:177 | `RenderBackpack` 140a7af50 AR:7620 | Partial | Position matches (first, feet-centre anchor). Missing: per-item y offsets before the call (AR:4180-4246, e.g. 0x2f8 −2, 0x1b46 −4), wing animations (COLORIZE_ANIM ×2 frames, 4-frame cycles), Frontpack second pass, back hat/back hair passes. | Low |
| Back arm in back vs front, avatar_render.rs:215-222, 375-377 | `CheckIfRenderBackArmInTheBack` 140a6d8c0 AR:509; `CheckIfRenderBackArmInTheFront` 140a6d930 AR:532; `IsHoldingItemNeedToRenderArmInTheBack` 140a6e9a0 AR:1497 | Partial | Fold (5.43 0x1e) and dab-without-guitar (0x1f) → front: matches. Rust guitar list 1570/1710/1712/6044 lacks **10526 (0x291e)**. Missing: ShakeMyHead (0x15) never draws the back arm behind (it is drawn inside `RenderFrontArm`); shirt `NO_ARMS` (effect 8) hides the back arm unless building or punching; floss, march and dance-instrument rules; vehicle/riding-bird exclusions. | Med |
| Body cell column, avatar_render.rs:223-232 | `RenderBody` 140a7d800 AR:8777 | Match | Column = shirt?1:0 \| pants?2:0, same as 5.43 (0/1/2/3). | – |
| Body cell row (always 0), avatar_render.rs:231 | `RenderBody` AR:8777 (row 1 for vehicles/riding render objects and pants 0xd88/0x1896/0x26de/0x18f0, feet 0x1f52/0x234a …) | Partial | Rust never selects row 1. Also missing: head/body hidden (`IsAvatarPartHidden` → body-only or severed-head surface, −16 y), charFlags bit 2/5 hide, mannequin/shiny/XML body overrides. | Low |
| Legs, avatar_render.rs:233-256 | `RenderBody` AR:8777 (extra-leg loop at end) | Match | First quad uses foot2y+2 at x−8+8f, frame 0; second uses foot1y+2 at x−8f, frame 1; y−4, upper-left alignment, height scale, skipped when ≤0. All the same. Missing: +1 height on skateboards/surfboards. | Low |

### 2c. Face

| Rust item (file:line) | 5.43 counterpart | Status | What differs (concrete) | Priority |
|---|---|---|---|---|
| `face_cell`, emotes.rs:219-230 | `RenderFace` 140a7f880 AR:9862 | Partial | Same: emotion≠0 & action≠sleep → cell = emotion+7 unless face ∈ {3,5}; TALKING→TALKING2 when `tick%300<100`. Missing: emotions 25-28 (WORRIED/NEUTRAL/SHY/GRUMPY) use **alternate sheets** (`m_pEyes3Surf`, `m_pFace2Surf`, `m_pIris1Surf`) with cell = emotion−25; LOOKLEFT/LOOKRIGHT (29/30) shift the eyes ±7 px and use cell 0; charFlags bit 17 → face 11, bit 16 → face 5, `m_pukeTimer>0` → face 11. | Med |
| Face-item expression, avatar_render.rs:257-266 | `RenderFace` AR:9862 (`puVar10[4]==0x492/0x538/0xa8a` → 23/24/7) | Match | Same items (1170/1336/2698), same condition (no emotion, not sleeping, face≠5). | – |
| Eye/face/pupil tint, avatar_render.rs:269-286 | `RenderFace` AR:9862 loop `iVar17` 0..2 | Partial | Rust: eyes WHITE, face lines WHITE, pupils black. 5.43: eyes `m_eyeColor` (default 0xffffffff), face lines `otherTint`, pupils `m_pupilColor` (default 0xff = black) from `UpdateFromNetAvatar` ARD:22600-22609. Dyed eyes and pupils (`HasDyedEyes`/`HasDyedPupil`) and the death-standing alpha are missing. Face lines lose the tint overrides (hurt, force colour). | Med |
| Rolling pupils (cell 30), avatar_render.rs:278-285 | `RenderFace` AR:9862 (`uVar6==0x1e`) | Match | Angle (360−ticker·180)°, radius 2, x mirrored when facing left, frame (7,row), drawn for each of the three sheets. | – |
| Skin face layer + blink lids, avatar_render.rs:287-300 | `RenderFace` AR:9862 (frame (cell%8, cell/8+4) skinTint; frame (5,3) when cell 0 and `m_eyeDryness≥1`) | Match | Same cells, tint and condition. | – |
| Blink timer, emotes.rs:206-209 | `OnUpdate` ARD:17050-17055 | Match | +dt; >1.1 and `Random(2)≠0` → `RandomRangeFloat(-3,0.6)`. 5.43 seeds the initial value with `RandomRangeFloat(0,1)` (ARD:10254); Rust starts at 0. | Low |
| Face position = centre+head, avatar_render.rs:268 | `RenderFace` AR:9862 (`param_1 + faceOff.x·scale`) | Match | Full faceOff. Missing: ±1 px random shake while burping, puking or `shouldShakeFace`; +2 y for sniper/customized punch. | Low |

### 2d. Clothing items

| Rust item (file:line) | 5.43 counterpart | Status | What differs (concrete) | Priority |
|---|---|---|---|---|
| Hair/hat anchor −16, LOWHAIR 0, VERYLOWHAIR −6, avatar_render.rs:112-117 | `RenderHair` 140a862c0 AR:13221 (LOWHAIR/LOWHAIR_MASK +16, VERYLOWHAIR(_MASK) +10, then −16); `RenderHat` 140a86ba0 AR:13473 (−16) | Match | Effects 12/17 and 47/48 match. | – |
| Face/neck HIGHFACE −16, avatar_render.rs:115 | `RenderFaceItem` 140a803e0 AR:10185; `RenderChestItem` 140a7e3e0 AR:9142 (`effect−HIGHFACE<2` → −16) | Match | Effects 23/24 match. | – |
| Head-follow share, avatar_render.rs:119-125 | `RenderHair`/`RenderHat` (faceOff·0.5), `RenderFaceItem` (faceOff·1) | Match | – | – |
| 200 ms 2-frame animation, avatar_render.rs:130-134 | Hair bits 0x10090 (ANIM, PETANIM, ANIM_MASK) AR:13221; face bits 0x1000090 (ANIM, PETANIM, HIGHFACE_ANIM) AR:10185; chest ANIM/PETANIM/HIGHFACE_ANIM AR:9142; back COLORIZE_ANIM → frame+2·phase AR:7620; shirt and pants ANIM/PETANIM | Match | Effect sets per slot agree. Missing: special cases such as cowl 0x1472 (`m_cowlState`) and shirt 0x1cda with hat 0x1cdc (6-frame cycle). | Low |
| `SKINTINT` on slots 2 and 4, avatar_render.rs:126-128 | `RenderShirt` 140a8bf40 AR:15906 (line 16006: shirt uses skinTint only for effect 14) and `RenderFaceItem` AR:10391 | Mismatch | 5.43 applies the skin tint to the **shirt (slot 1)** and the face item. Rust applies it to **pants (slot 2)** and the face item. `RenderPants` (AR:15120) has no skin-tint parameter. | Med |
| Sleeves, avatar_render.rs:139-176 | `RenderArmAndSleeve` 140a78530 AR:6503; `SleeveHasTwoColors` 140ca2a20 Server/ItemInfoManager.c:18407 | Match | frame=material (%framesX 4), glass (1) skipped, second colour for materials {0,2,4,6,10} (mask 0x455), base/overlay colour of item+1, centre alignment, pivot (0,1). Missing: rainbow shift, shirt 0x25b4 and 0x13e0 exclusions, Sorcerer Tunic colour. | Low |
| Shoes / bare feet, avatar_render.rs:304-337 | `RenderShoes` 140a8cc60 AR:16292 (14.7 KB) | Partial | Two feet, rows frameY·2+1 / frameY·2, offset by foot1y/foot2y: same core. Missing: the colorize overlay frame (+1 column with item+1 overlay colour, or skin for COLORIZE_WITH_SKIN), foreground/background shoe split (`IsForeground`), mounts and vehicles (horse, bicycle, comet, riding bird, sharks, magic carpet, skateboard; dozens of item IDs) and their foot1y/foot2y swap. The bare-foot source (item 250 texture + item 832 cell) was not traced in 5.43. | Med |
| Pants, avatar_render.rs:303 | `RenderPants` 140a8a3d0 AR:15120 | Partial | Rust draws pants as a plain wearable. 5.43 adds the `pantsTint` path (`m_pantsColor`, AR:4672), row variants for riding (`param_7`: −1/0/1/2/3), colorize/pulse overlays and rainbow shift. | Low |
| Shirt, avatar_render.rs:302 | `RenderShirt` AR:15906 | Partial | Missing: pulse overlay (PULSE/LIGHTSOURCE_PULSE), colorize overlay (bits 0xc008500000 → item+1 base/overlay colour, second frame), rainbow shift, balloon tint. | Low |
| Hair colour, `wearable(7)` avatar_render.rs:107 | `RenderHair` AR:13221 | Partial | Missing: `m_hairDye` combine; colorize effects (20/22/27/38/39) tinted with item+1 seed base colour plus a second overlay draw; pineapple magenta; rainbow; balloon; per-item extras (0x1070 additive glow, 0x24ee). | Med |
| Face/hair/hat ordering, avatar_render.rs:339-347 | `Render` AR:4697-4731; `ItemGoesInFront` 140a6ea20 AR:1527 (item flags bit 13) | Partial | Hair effect 15..17 → hair before face item: matches 5.43 `uVar29==1`. Missing: if the face item `ItemGoesInFront` → hair, hat, **then** face item; if the face item is `UNDERFACE` (13) → it is drawn before the face (AR:4282-4286) and not in this group; hand item 0x28fe draws a second hat; chest item with flag bit 13 is drawn after the hat. | Med |
| Neck (slot 8) after shoes, avatar_render.rs:338 | `RenderChestItem` AR:9142, called at AR:4254 (back pass) and AR:4693/4734 | Partial | In 5.43 the neck item comes after shirt and frontpack (Rust: after shoes but before the shirt is irrelevant, because Rust draws the shirt earlier). The back pass (`param_7`) and the flag bit 13 "after hat" placement are missing. | Low |

### 2e. Arms and held item

| Rust item (file:line) | 5.43 counterpart | Status | What differs (concrete) | Priority |
|---|---|---|---|---|
| Back arm geometry, avatar_render.rs:178-186 | `RenderBackArm` 140a78a80 AR:6621 | Match | x = centre+8−16f, y −14, upper-centre alignment, angle (1−2f)·arm1, pivot (0,1). | – |
| Punch arm, avatar_render.rs:187-194 | `RenderBackArm` AR:6864 (`m_pPunchArmSurf` frame 9, scale `punchScale`) | Match | Normal punch frame and scale match. Missing: every other punch type (sniper, force, customized, pet punch …). | Low |
| Thumbs up/down, avatar_render.rs:195-207 | `RenderBackArm` AR:6972-7040 (action 0xf/0x10) | Match | Frame 0 pivot (2f−1,1) / frame 1 pivot (0,2), x +8−16f, ROCK shirt → overlay colour. Missing: Sassy (0x20) thumbs and its x wobble (AR:6725), rainbow shirts. | Low |
| Shrug / fold shoulder offsets, avatar_render.rs:209-214, 351 | `RenderBackArm` AR:6717-6724 | Match | Shrug y −4·faceOff.y; fold x −(1−2f)·2·faceOff.y, y +faceOff.y. | – |
| Front arm geometry, avatar_render.rs:348-356 | `RenderArmAndSleeve` AR:6503 / `RenderFrontArm` 140a80e80 AR:10586 | Match | x = centre−7+14f, y −14, upper-centre, angle (1−2f)·arm2. | – |
| Front arm always drawn, avatar_render.rs:370 | `Render` AR:4738-4747 | Mismatch | 5.43 skips `RenderFrontArm` when the shirt has `TILE_VISUAL_EFFECT_NO_ARMS` (8), unless charFlags&0x10000. Rust always draws both arms and sleeves. | Med |
| Facepalm hand ×1.8, avatar_render.rs:357-360 | `RenderFrontArm` AR:10734-10741 | Partial | Same exclusion list except that 5.43 also excludes **10526 (0x291e)** and skips the scale while sitting. ShakeMyHead (0x15) ×1.5 and its back-arm draw are missing. | Low |
| Held item on front arm, avatar_render.rs:361-374 | `RenderFrontArm` AR:10586 (15.6 KB) | Partial | Rust only places the hand tile at the arm pivot with the arm angle and scale. 5.43 has item-specific hand offsets (`GetHandSpot` 140a2c520 ARD:9965, `CalculateDefaultHandSpotRoot`, `CalulateHandPos(V2)`), long-hand items, Mage's Orb, offhand, render objects and stretch arms (`ShouldRenderPunchBuildStretchArm` 140a93b00). | Med |

### 2f. Pose and emote update

| Rust item (file:line) | 5.43 counterpart | Status | What differs (concrete) | Priority |
|---|---|---|---|---|
| Foot clamp before dispatch, avatar_animation.rs:101 | `OnUpdate` 140a4ae80 ARD:17280-17294 | Match | [-2, 1]. | – |
| Head reset outside listed states, avatar_animation.rs:121-125 | `OnUpdate` ARD:17976-17978 (keep mask 0xbc131a000 = actions 13,15,16,20,21,24,30,31,32,33,35) | Match | Rust's list = the subset it implements (dance, yes, no, facepalm, shrug, fold, dab). Furious (0x1c) is correctly reset. | – |
| Underwater face 28, avatar_animation.rs:127-129 | `OnUpdate` ARD:17980-17990 | Partial | Same rule. Missing the surfing exception (face 0 for 0x1b54/0x3258, else 8). | Low |
| Body lift, emotes.rs:211-215 | `OnUpdate` ARD:17202-17211 | Match | Dance/dab/floss and sleep: −foot1y; cheer with arm1 in [180,330): −(330−arm1)/25. Missing: `m_bWavey` sin bob, charFlags2 bit 10 halving, `GetClotingAvatarOffset` (see §3). | Low |
| Idle, avatar_animation.rs:244-264 | `UpdateIdle` 140a568e0 ARD:22877 | Match | foot step 20·dt, arms →0 at 900 if \|a\|>20 else 100. Many hand-item idle poses missing (§3). | – |
| Start walk, avatar_animation.rs:266-278 | `StartWalk` 140a50810 ARD:19777 | Match | `lastFootLifted` → targets [0,−2]/[−2,0], phase, foot y snapped to the targets. Shoes 0x2896 (no foot motion) missing. | – |
| Walk, avatar_animation.rs:280-302 | `UpdateWalk` 140a62860 ARD:28181 | Match | step `|vx|·dt·20/maxSpeedX`, phase swap, arm target (foot+1)·20 at 900. Missing: half-speed feet on horses, shirt 0x6f4 and shoes 0x29ac; ice; march hand item 0x36e2; machine-gun and other held-item arm poses. | Low |
| Air, avatar_animation.rs:340-365 | `UpdateJump` 140a57260 ARD:23098 | Match | feet 30·dt; vy≥0 → face 2, targets −2, arms 330 at 200; vy<0 → face 1, targets 1, arms 200 at 900. Missing: arms 200 while falling when the hand item is active, slippery fall (face 3, 115/245), 0x1cb6/0x260e arm logic, zombie arms. | Low |
| Swim, avatar_animation.rs:306-324 | `UpdateSwim` 140a62190 ARD:27982 | Match | kick 20·dt·speed/max, arm1 += kick·30, arm2 = arm1+180. Note: 5.43 swim action = 0x13, Rust native state 14 (2.994). | – |
| Dead, avatar_animation.rs:112-119 | `UpdateDead` 140a54900 ARD:21993 | Match | face 5, arms ±720°/s with wrap, hidden after 1 s (scale 0). Rust zeroes `bob` at once; 5.43 sets only the targets to 0. 5.43 leaves the dead state after 2.5 s; Rust waits for respawn. | Low |
| Hand action, avatar_animation.rs:159-242 | `UpdatePunch` 140a583a0 / `UpdateBuild` 140a513d0 | Partial | Not re-audited line by line (interaction area). Normal-punch arm frame and scale are consumed as in 5.43 (row above). | Low |
| Emote start values, emotes.rs:135-172 | `OnWave` ARD:18866, `OnDance` ARD:12313, `OnSleep` ARD:16588, `OnCheer` ARD:10785, `OnShower` ARD:16558, `OnFurious` ARD:13957, `OnFoldArms` ARD:13942, `OnOMG` ARD:14638, `OnShrug` ARD:16573, `OnDanceDab` ARD:12331 | Match | Foot targets (1 dance/dab/cheer/shower, −1 sleep, [0,−1] furious, 0 others), `RandomRange(0,4)` dance figure, sleep ticker `RandomRangeFloat(0,1)`, whistle sound. Missing: `OnFacePalm` with shirt 0x6f4 fires two missiles plus smoke and `audio/mlaunch.wav` (ARD:13811). | Low |
| Jump cancels emotes, emotes.rs:184-189 | `OnJump` 140a33730 ARD:14160 | Match | Dance actions, wave (0xc), cheer and shower (0x11/0x12). | – |
| Wave, emotes.rs:307-319 | `OnUpdate` case 0xc ARD:17590-17611 | Match | face 8, arm1→0 @180, arm2 225/135 @720, ±1 band, ends at 2 s, no speed check. | – |
| Dance (no equipment), emotes.rs:343-361 | `UpdateDance` 140a52880 ARD:21044 | Match | 560/1000 step, facing = sub>1, feet 10·dt. Instrument and dance-item branches missing (§3). | – |
| Dab, emotes.rs:364-382 | `UpdateDanceDab` 140a6ac50 AvatarRenderData_LightningDance.c:473 | Match | targets 100/135, `Random(8)` then two discarded float draws, face 17/8. | – |
| Sleep, emotes.rs:385-398 | `OnUpdate` case 0xe ARD:17616-17647 | Match | face 18+sub, PE_Z at ±8,−23 on sub→1, angle = facingLeft. | – |
| Yes/No, emotes.rs:401-409 | cases 0xf / 0x10 ARD:17649-17685 | Match | 270@300 / 290@300, sin 500 ms (y) / 400 ms (x), 3 s. | – |
| Cheer, emotes.rs:412-425 | case 0x11 ARD:17686-17720 | Match | 180/4 and 330/−1, 860, feet 20, end rules 3 s/4 s. | – |
| Shower, emotes.rs:428-453 | `UpdateShower` 140a61480 ARD:27616 | Match | 135/225 at 420; bubble then puff random order; ends when count >20. 5.43 skips the particle random draws when `m_bNoParticles`. | – |
| Facepalm, emotes.rs:456-473 | `UpdateFacePalm` 140a55300 ARD:22302 | Match | face 17/19, 230 at 800, PE_LASERBURST + `audio/slap.wav`, faceOff (0.75·sin600, ≤1.5). | – |
| OMG, emotes.rs:476-489 | case 0x16 ARD:17762-17796 | Match | `RandomRange(0x80,0x94)` / `(0,0x14)` every 0.06 s. | – |
| Shrug, emotes.rs:502-517 | case 0x18 ARD:17846-17892 | Match | arm2 40@200, arm1 320, shoulders ±3·dt, 1 s / 2 s. | – |
| Fold, emotes.rs:520-556 | `UpdateFoldArms` 140a557f0 ARD:22423 | Match | 275/100 long-way turn at 600, sin 1000 ms ×0.5, 9 s / 10 s. The decompiled body ends with an unconditional `StartWalk` (ARD:22503), which is almost certainly a decompiler artefact of an early-exit `else`. | – |
| Roll eyes, emotes.rs:559-567 | case 0x1b ARD:17899-17911 | Match | face 30, −20/20 at 60, 1 s, speed check after. | – |
| Furious, emotes.rs:570-598 | `UpdateFurious` 140a56370 ARD:22781 | Match | face 12, ±5 at 120, faceOff random (discarded by the reset mask), stomps at 35·dt with PE_PUFF ±8, PE_ICETHROWER every 0.1 s (cap 0.5). Missing: nest hat 0x24e4 steam; the ice-thrower offsets use `m_desiredScale` (Rust uses fixed 10/24). | Low |
| Smileys, emotes.rs:64-81 | `NetAvatar::CheckTextForEmotions` 140b71b40 Net/NetAvatar.c:1662 | Partial | The 13 Rust patterns, order and times match. 5.43 adds `0-0` → WORRIED (25) and `-_-` → NEUTRAL (26), which use the alternate face sheets, and returns "message is only the smiley" (size check). | Med |
| Love/cry particles, emotes.rs:237-259 | `AddClothingParticles` 140a1a390 ARD:5435-5480 (`cryTimer`) | Match | Tears every 0.2 s (cap 0.4) at random side ±10, hearts every 0.1 s (cap 0.2) alternating eye + fly-heart. A third branch (bubbles every 0.8 s, cap 1.6, ARD:5484) is not in emotes.rs; check `swimming.rs`. | Low |
| Emote enum values, emotes.rs:10-25; `AnimationState::native` avatar_animation.rs:22-31 | 5.43 action bytes (switch ARD:17547) | Rust-only | Rust uses 2.994 state numbers (wave 7, dance 8, sleep 9, yes 10, no 11, cheer 12, shower 13, facepalm 15, omg 16, shrug 18, roll eyes 21, furious 22, fold 24, dab 25). 5.43 uses 0xc,0xd,0xe,0xf,0x10,0x11,0x12,0x14,0x16,0x18,0x1b,0x1c,0x1e,0x1f. They are used only by tests and replays, so rendering is not affected. Re-label them before 5.63 traces are compared. | Low |
| Unified 200 ms phase from `visual_time`, avatar_render.rs:459 | `m_gameTimer.m_timeMS/200&1` (BaseApp game timer) | Rust-only | Equivalent idea; Rust derives it from its own visual clock. | – |

## 3. Missing in Rust

Behaviour and families from 5.43 that Rust does not implement at all:

1. **Ouch pose**: action 7 in the `OnUpdate` switch (ARD:17557-17580). Face 3, arms to 180 at 600, feet 1, PE_FIRE every 0.05 s when `OUCH_BURNED`. Started by `OnDamage` 140a2dc60 (ARD:11081).
2. **Extra emotes / actions**: Sassy 0x20 (`OnSassy` 140a4a530), ShakeMyHead 0x15 (`OnShakeMyHead` 140a4a590 / `UpdateShakeMyHead` 140a612b0), Squish 0x22 (`OnSquish` 140a4a9b0), Fishing 0x17 (`OnFishing` 140a33480 / `UpdateFishing` 140a55610), WallHang 0x19 (`UpdateWallHang` 140a634c0), Burp 0x1a (`StartBurp` 140a50700 / `UpdateBurp` 140a51810), Popcorn 0x1d (`UpdatePopcorn` 140a57eb0), Floss 0x21 (`UpdateDanceFloss` 140a6b190), March 0x23 (`UpdateDanceMarch` 140a6b7d0), puke (`StartPuke` 140a507d0), on-ice walking (`UpdateOnIce` 140a57b00), `UpdateSquish` 140a61c00.
3. **Instrument and dance-item dances**: `UpdateDanceGuitar/Bongo/Lyre/PanFlute/Saxamaphone/Tambourine/Trumpet` (140a538a0 … 140a545b0), `TryUpdateSpecialDance` 140a6a9b0, music sources (`CheckAddHumanMusicSource` 140a6a270), DanceMaster/BandLeader/RoyalMonsterTruck auras (`AvatarRenderData_DanceMaster.c`), `StopDancingIfTimerIsUp` 140a50920.
4. **Alternate face sheets** for WORRIED/NEUTRAL/SHY/GRUMPY and LOOKLEFT/LOOKRIGHT (`RenderFace` AR:9862), and the `0-0`/`-_-` smileys (NetAvatar.c:1662).
5. **Eye/pupil dye** (`m_eyeColor`, `m_pupilColor`; `HasDyedEyes` 140a6e710, `HasDyedPupil` 140a6e720) and **hair dye** (`m_hairDye`, `RenderHair`).
6. **Colorize / pulse / rainbow overlays** on every clothing slot (`CalculateRainbowShift` 140a6d670, effect bitmask 0xc008500000, PULSE/LIGHTSOURCE_PULSE second frames).
7. **`NO_ARMS` shirt** handling (front arm hidden, back arm rules) and **`UNDERFACE` / `ItemGoesInFront`** face-item placement (AR:4282, 4697-4731).
8. **Dead tint** 0xdcf0c8ff and the death-standing alpha (`CalcColors` AR:311).
9. **Custom death animations**: `CheckUpdateDead` 140a68d10, `UpdateDead_Airlock` 140a54a40, `_PVE` 140a54e30, `_RadiantDoomstaff` 140a54f00, `_Gauntlet` 140a690d0, `_MAW` 140a69290; **respawn renders**: `DeathRespawnRender` 140e38d30, `OnRespawned` 140a4a240 and `OnRespawned_CheckNeedRespawnEffect` 140a4a4c0.
10. **Clothing-based whole-body offset** `GetClotingAvatarOffset` 140a2ac40 (ARD:8970, 5.3 KB; mounts, tall shoes), `m_bWavey` float bob, avatar scale (`m_desiredScale`/`m_scaleAdjust`, `smallerScales`/`biggerScales`, ARD:22590).
11. **Mounts, vehicles, surf/skate, bed/chair sitting**: `RenderSitting` 140a905f0, `RenderInBed` 140a87af0, `RenderSittingInBurritoBroncho` 140a91f30, `RenderSittingInTheater` 140a92a10, `RenderInRobot` 140a891e0, `RenderInPineapple` 140a88960, `RenderInOldSockKangaroo` 140a88430, `RenderDumbRock` 140a7f250, `RenderHorsePants` 140a875b0, `RenderShoeWings` 140a8c510, `CalculateChairPos` 140a28c00, `GetChairOffset` 140a2a8e0.
12. **Accoutrements / extras**: `RenderAccoutrements` 140a78050, `RenderFrontpack` 140a84e40, `RenderBackHat` 140a7ad50, `RenderBackHair` 140a7a470, `RenderForceShield` 140a80c00, `RenderBillboard` 140a7d4b0, `RenderOrbitGhost` 140a89c80, `RenderOrbitPineapple` 140a8a050, `RenderEnchantedRobe` 140a7f5d0, `RenderPresentGoblin` 140a8b6f0, `RenderStarFighter` 140a93100, `RenderTacticalStealthEspionageDevice` 140a936c0, `RenderPulse` 140a8b9d0, `RenderStaticBeachBall` 140a93340.
13. **AvatarRenderObjects (XML/logic item renderers)**: `AvatarRenderObjectCache` (AvatarRenderObjects/AvatarRenderObjectCache.c), `GenericAvatarRenderObject` (AvatarRenderObjects/GenericAvatarRenderObject.c), `AnimatedAvatarRenderObject`, `AvatarRenderObject::OnAvatarRenderDataUpdate` 140a6c5d0, `UpdateAvatarRenderObjectLogics` 140a50f80, `Render_AvatarRenderObjects_RenderInFront` 140a93930. These override tints, arm and jump angles (vtable +0x1b0), and walk and pose behaviour. Commit f5dc72f binds items to 5.63 ItemRenderers XML, but none of it reaches `avatar_render.rs`.
14. **Pets**: `PetRenderer::Render` 140a75450, `PetRenderer::RenderAPet` 140a756f0, `PetRenderData::Update` (PetRenderData.c), pet render objects in `AvatarRenderObjects/*Pet*`.
15. **Clothing particles**: `AddClothingParticles` 140a1a390 (44 KB) and its ~25 `_Check*` helpers, `AddCharFlagParticles` 140a19860, `UpdateCharFlagRenderers` 140a51cc0.
16. **Body overrides**: shiny/snowtopian/sandtopian/XML mannequin arm, body and leg surfaces (`GetArmToRender` 140a6e1e0, `LoadShinyMannequinResources` 140a70470, `SetXMLMannequinData` 140a93a50), role skins (`SetRoleSkin` 140a4fbf0), disguise (`IsDisguised` 140a6e840), hidden parts (`IsAvatarPartHidden` 140a6e740, `CheckTSEDForHideBodyParts` 140a6e0a0).
17. **Coloured shadows and transforms** in `OnRender` AR:2965 (0xa0ff8080 jitter shadow, shirt 0x2128 shadow, transform pulse renders AR:3285-3335), `AvatarSilhouetteRenderAction`, `AvatarOutlineRenderAction` and `AvatarTransformRenderAction` (Client/ItemRenders/RenderActions/).
18. **Held-item poses**: `SetAvatarMachineGunPose` 140a4f870 and per-item arm targets in idle, walk and jump (e.g. 0x2be8, 0xb4a, 0x10b6, 0xce4 → arm1 220, 0x24fe → arm1 270, 0x2826 → arm2 180; ARD:17993-18015).
19. **Hand spot system**: `GetHandSpot` 140a2c520, `CalulateHandPos` 140a290e0, `CalulateHandPosV2` 140a69ac0, `RecalculateHandPos*` (AvatarRenderData_HandSpotCalculation.c), `AvatarRenderer_HandSpotTesting.c` (debug, compiled empty).
20. **Skeletal inflatable avatar** `Experimental::SkeletalAnimator` (SkeletalAnimator.c, 140aae460-140ab05c0).
21. **Portrait / GUI renders**: `RenderPortrait` 140a8b040, `RenderGUIStuff` 140a85210.

## 4. Needs 5.63 confirmation

1. **Layer order shirt vs pants/shoes**: 5.43 draws shoes, then pants, then shirt (AR:4303-4390). Confirm against the 5.63 dump's `AvatarRenderer::Render` before reordering `avatar_render.rs:302-337`. 2.994 may have had the Rust order.
2. **`SKINTINT` slot**: shirt and face in 5.43 (AR:16006, 10391) against pants and face in Rust (avatar_render.rs:126). Check the 2.994 provenance in the Rust comment and 5.63 `RenderShirt` / `RenderPants`.
3. **Hurt tint**: lerp to 0x8080ffff with a 200 ms fade (5.43) against a G/B multiply on all layers (Rust). Check the 5.63 `CalcColors` and `OnDamage`, and sample one hurt frame with non-white skin.
4. **Dead tint 0xdcf0c8ff** while dying: confirm it in 5.63, then add it.
5. **Hair/hat/face ordering**: `ItemGoesInFront` uses item flags bit 13; check that the modern items.dat flag bit is the same in 5.63.
6. **Guitar list**: 10526 (0x291e) is new in 5.43 for the dab and facepalm exclusions. 5.63 may have added more instrument IDs.
7. **Emote and action numbering**: 5.43 action bytes differ from the Rust 2.994 numbers. Use 5.63 numbers in any new native replay fixtures.
8. **New smileys** `0-0` and `-_-`, and the alternate face sheets (`player_eyes3`, `player_face2`, `player_iris1`, or whatever `LoadResources` 140a6ec00 loads in 5.63).
9. **Eye and pupil colours**: confirm the 5.63 packet field and the default handling (0 → white eyes / 0xff black pupils, ARD:22602-22609).
10. **Back-arm and front-arm decision functions** (`CheckIfRenderBackArmInTheBack/InTheFront`): confirm the 5.63 argument list. These are direct calls, but the decompiled boolean argument order should be checked in the disassembly.
11. **`TurnAngleToward_Degrees`** (Rust `approach_angle`, avatar_animation.rs:383) was verified against 2.994 only. It was not re-read in 5.43.
12. **Falling arm target 200 with an active hand item** (`UpdateJump` ARD:23150-23160): the condition list contains `puVar5[3] != 0x18e4`, which makes it true for nearly any active hand item. Check the 5.63 build before copying it.

## 5. Caveats

- The audit is static and read-only. No game, server, Ghidra session or Rust test was run. The 5.43 code is decompiler output and is not authoritative for 5.63. The project rule is that 5.63 runtime evidence decides.
- Known decompiler issue (README): arguments of indirect/virtual calls may be missing or wrong. All `AvatarRenderObject` vtable calls (`vfptr + 0x228/0x230/0x268/0x278/0x290 …`) in `Render`, `RenderBody`, `CheckIfRenderBackArmInTheFront` and `UpdateJump` are affected. The conclusions above rely only on direct calls and constants.
- `UpdateFoldArms` ends with an unconditional `StartWalk` (ARD:22503). This is almost certainly a decompiler control-flow artefact, because otherwise fold could never persist. Rust's behaviour (walk only when moving) matches the evident intent and the 2.994 traces.
- "Match" means same constants, conditions and order for the paths Rust implements. Item-specific branches inside the same 5.43 function are reported in §3, not as mismatches.
- `UpdatePunch` (16 KB), `UpdateBuild`, `RenderFrontArm` (15.6 KB) and `RenderShoes` (14.7 KB) were only skimmed for the paths Rust uses. Their item-specific branches were not listed one by one.
- Line numbers for 5.43 are in the decompiled `.c` files. Addresses are the 5.43 image addresses from `functions543.tsv`. Rust line numbers refer to HEAD `f5dc72f` plus the uncommitted working tree at audit time. The avatar files were unmodified.

## Implementation status (avatar rendering)

Pass of 2026-12-19/20. Code: `client/src/avatar_render.rs`, `avatar_animation.rs`, `emotes.rs`,
tests in `client/src/avatar_render_tests.rs`; minimal wiring in `network/session.rs` (packet 20)
and `world_view.rs` (optional sheets). Item metadata authority:
`%LOCALAPPDATA%\Growtopia\cache\items.dat`, v27, 16,622 items, SHA-256
`19D38A61529FE774EBD31355EC2C7459E9B76F830DD9AA4F833C276503EA8625` (read in place).
"5.63" means the assembly/decompile of the 5.63 runtime dump was read; no native runtime
comparison was made, so none of this is pixel-verified.

| Item | Status | 5.63 verification |
| --- | --- | --- |
| Hurt tint | Done: skin and every clothing layer mix toward 0x8080ffff (255,128,128) for 400 ms, factor `remaining/200` over the last 200 ms; clothes take the mixed skin colour. Eyes/pupils untouched. Old G/B multiply removed. | CalcColors `1403fd0c0` (`1403fd23f`), ColorCombineMix `140d0e170` |
| Dying pale green 0xdcf0c8ff | Done while the ordinary death animation runs | `1403fd296`; deathStanding alpha fade and death-anim IDs not modelled |
| Furious red skin, hair 1216 greys clothes | Done | CalcColors |
| NO_ARMS (effect 8) shirts | Done: front arm and held item hidden; back arm only while building/punching | Render `140403413`, CheckIfRenderBackArmInTheBack `1403fd5e0` |
| Face item flag 0x2000 above hat, UNDERFACE (13) below face, hair 15..17 rule | Done | Render 140401f50 (face/hair/hat group) |
| Chest item flag 0x2000 after the hat | Done | Render `140403336`/`140403395` |
| Frontpack (back item flag 0x2000, frame+1 over the shirt) | Done for the ordinary case; 0x7a6 swaying variant and render objects not done | 5.63 `140414c60` call site; body is 5.43 RenderFrontpack 140a84e40 (5.43 only) |
| Pants/face item effect 21 from shirt+1 overlay colour | Done | FUN_1403fd040 |
| Eye, pupil colours; face lines in clothing colour; hair dye | Done (packet 20 +0x2c/+0x30/+0x08 → `PlayerAnimation::appearance`, kept over respawn) | handler `140521954`-`140521969`; zero defaults and the hair-dye combine are 5.43 only |
| Colourised hair/shirt (effects 20,22,27,38,39): seed colour + overlay frame | Done | 5.43 RenderHair AR:13380 (5.43 only) |
| Smileys 0-0 / -_-, /shy, /grumpy with alternate sheets eyes3/face2/iris1 | Done; sheets loaded optionally | strings `1415ef7a8`..`7d8`, OnAction word list; RenderFace body 5.43 only |
| LOOKLEFT/LOOKRIGHT (29/30) | Not done: no trigger found | — |
| Emotes ouch, sassy, smh, squish, fishing, wall hang, floss (/dance2), march | Done as pose handlers; /sassy /smh /dance2 /march typed; sassy pointer-up arm, smh back arm before front arm and ×1.5 | OnAction `14050bb00` (words, action bytes, floss/march start state); update bodies 5.43 only |
| Ouch/squish/fishing/wall hang triggers | Not wired: `avatar.rs` (movement agent's file) must call `pose.damaged(fire)` from `hurt_visual`; squish/fishing/wall-hang need their gameplay triggers | — |
| Burp, popcorn, /dance3 (0x24) | Not done: burp/popcorn need particle kinds the client lacks; /dance3 has no 5.43 body | — |
| Guitar 10526 in dab/facepalm exceptions | Done | RenderFrontArm `140410f1e`-`140410f87` |
| Mounts, vehicles, ShoeWings, horse block, clothing body offset, rainbow/pulse overlays, death/respawn animations, pets, ItemRenderers XML render objects | Not done (out of time; listed in the audit tables above) | — |
| Sitting checks (facepalm size, hand-to-face) | Not done: the client has no sitting state | — |
