# Windows avatar layers and limb composition

This pass is **static Windows 2.994 analysis**, performed on 2026-10-10. No original client or debugger was launched. Existing `GrowtopiaReversal-v2.994` programs were confirmed through Ghidra `list_open_programs`: `Growtopia.exe`, x86-64 Windows, image base `140000000`, supplied authoritative path `/WindowsGame/Growtopia v2-994/Growtopia.exe`. Android names corroborate function identity; no Android field offsets are transferred.

Raw current decompilations are retained in `evidence/layers/`, named by Windows address. Named Android corroboration files are explicitly prefixed `android-`. Previous lifecycle/animation work in `../avatar-parity-research/avatar-state.md` remains applicable. Decompiled extra `DAT_14040a8*` arithmetic is obfuscation noise and does not substitute for pose state.

## Why the prior renderer was visibly wrong

The ordinary native avatar uses separate eyes, pupil, facial overlay, two arms, stretchable leg strips and pants layers. `player_head.rttex` includes a combined base silhouette but is not a walk animation sheet. `1400e6794` is **RenderFace**, not a head draw: it composes four texture passes. `1400e6dc8` is **RenderPants**, not a generic body draw: pants ID zero uses item250's texture with item832's metadata. The two-texture Rust renderer omitted both arms and the stretchable leg extensions, omitted the native face passes and used the wrong head-frame selection model.

## Constructor bindings

`1400f0780` lazily returns a singleton; allocator `1400f07b0` allocates `0x110` bytes and invokes constructor `1400d9c78`, which invokes resources loader `1400e1a7c`.

| Renderer offset | Original resource | Windows setup |
|---|---|---|
| `+50` | `player_head.rttex` | frame size 32 x 32 |
| `+58` | `player_severedhead.rttex` | frame size 32 x 16 |
| `+60` | `player_arm.rttex` | frame size 6 x 10 |
| `+68` | `player_eyes.rttex` | 8 x 8 frame grid |
| `+70` | `player_eyes2.rttex` | 8 x 8 frame grid |
| `+78` | `player_face.rttex` | 8 x 8 frame grid |
| `+88` | `player_puncharm.rttex` | frame size 20 x 48 |
| `+90` | `player_extraleg.rttex` | grid 2 x 1, confirmed by atlas worker assembly; original 16 x 16 gives 8 x 16 cells |
| `+98` | `player_arm_thumbsup.rttex` | frame size 8 x 10 |
| `+a0` | `player_horsepants.rttex` | omitted decompiler arguments need assembly/asset corroboration |
| `+a8` | `player_sit.rttex` | omitted decompiler arguments need assembly/asset corroboration |
| `+e0` | `player_sleeve.rttex` | omitted decompiler arguments need assembly/asset corroboration |

Loader uses original resource resolution and original textures; all are set up with the same `140080d10(...,0)` render setting. Frame grid and frame size are different APIs (`1400824b0` and `1400824f4`). See the atlas report for original versus padded dimensions and row origin.

## Shared geometry and common order

Let `R` be the embedded Windows render data, `C=floor(R+1230)` the collision center x, `B=floor(R+1234)` the collision bottom y, `sx/sy` the product of visual scale `R+132c/+1330` and caller scale. `f` is facing (`0` normal/right, `1` flipped/left). Render offsets are applied before the component draws; camera projection is a later operation. Do not shift the entire avatar to the opaque bounds of an atlas cell: native code anchors full frames.

The ordinary zero clothing/zero modifier path in core `1400da838` runs rear arm `1400e4a9c`, base body and leg extensions `1400e60c8`, face `1400e6794`, pants `1400e6dc8`, later front arm through `1400ec798 -> 1400e0e6c`. Additional clothing and effect calls occur between these stages. Special render objects may suppress ordinary layers through virtual callbacks; that machinery is not covered by this base recipe.

The common rear arm predicate `1400efd84` permits the rear arm when no special item/pose forbids it. Common front arm predicate `1400efd04` permits `1400ec798` for item-zero. Late `1400efe28` may move the rear arm to the front for special poses; it returns false for ordinary idle/walk/air without the special falling flag `R+16bc`.

## Arms

| Pass | Helper | Frame | Anchor | Angle |
|---|---|---|---|---|
| Rear arm | `1400e4a9c` | `player_arm` (0,0) | `(C+(8-16*f)*sx, B-14*sy)` | `(1-2*f)*(R+12c4)` |
| Front arm | `1400ec798 -> 1400e0e6c` | `player_arm` (0,0) | `(C+(-7+14*f)*sx, B-14*sy)` | `(1-2*f)*(R+12c8)` |

Both use alignment enum 5, rotation pivot `(0,1)`, caller scales, facing flip and skin tint. Assembly at rear call `1400db5a7` puts renderer `+28` in R9 (helper parameter4, skin) and `+2c` on stack (parameter5, ordinary white). Front call `1400dc1c0` places skin `+28` on the corresponding stack argument which is forwarded to `1400e0e6c` parameter4. The retained `core-arm-call-arguments.json` disambiguates the incomplete decompiled call expressions. Parent sprite-backend investigation owns exact enum 5 interpretation and rotation convention. These are 6 x 10 cells, not 32 x 32 sprites. Back-arm normal branch is separate from the punch/state4/state5 arm sheet and thumbs-up/state10/state11 sheet. A shirt can add separate sleeve passes (resource `+e0`, frame index derived from item type, including paired-color sleeve cells).

Android `AvatarRenderer::RenderArmAndSleeve` at `00ab0518` corroborates Windows `1400e0e6c`: resource `+60`, anchor x -7/+7, y -14, angle from the second arm field, cell0,0 and optional sleeve. Windows coordinates and fields above come from Windows evidence.

## Facial layers

`1400e6794` corroborates Android named `AvatarRenderer::RenderFace` at `00aa6828`. Ordinary expression `e=R+12d0`; cell column `e % 8`, row `e / 8`. All four passes use alignment2 (center-bottom), scale `(sx,sy)`, angle0, facing flip and position `(C+sx*(R+12ac), B+sy*(R+12b0))`.

1. `player_eyes` at expression cell, tint `R+1218`.
2. `player_face` at expression cell, tint renderer white/effect tint `+2c`.
3. `player_eyes2` at expression cell, tint `R+121c`.
4. `player_face` at column `e%8`, row `e/8 + 4`, tint skin `+28`.

Constructor `1400a813c` initializes eye whites `R+1218=ffffffff` and pupils `R+121c=000000ff`. Reset `1400a8798` initializes skin `R+1210=e6e6e6ff`, face offsets0, expression0, paired leg bobs0 and arm angles0. Core color preparation `1400da540` copies skin into renderer `+28`, initializes ordinary/equipment tint `+2c` to white and shirt color `+38` from `R+1214`. Nonzero effect/shadow color replaces skin and ordinary tint; modifier branches and render objects add overrides.

The native face supports blinking: when expression0 and `R+1324>=1`, it draws `player_face` cell(5,3), skin tint. The producer/timing of this timer is outside this layer pass. Other explicit expression overrides include mood `R+1358`, effect bits16/17, state20 jitter, and particular face-item IDs. Those should not be guessed from velocity alone.

## Zero-pants fallback and animation geometry

`1400e6dc8` retains the original requested pants ID for render-style predicates. When requested ID is zero, it fetches **item250's texture** but reads **item832's metadata** (`item table + 0xb4600`; `0xb4600 / 0x378 = 832`). This split is explicit in assembly: `1400e71e7` sets EBX to0xfa, `1400e71fa` fetches the texture, and `1400e720c` adds0xb4600 to the metadata base. See `evidence/layers/default-pants-split-source.json`. An earlier draft incorrectly equated the metadata offset to item250; that arithmetic error is corrected here. It does not draw nothing. The first pass uses item832's base texture column and twice its texture row on item250's texture; the second pass uses the adjacent column. Both are center-bottom aligned with white tint and facing flip in the ordinary path.

For ID zero with no special render objects, all special-item style predicates are false, passed min-bob offset is overwritten to0, divisor is1, and geometry simplifies to:

- First pants half: anchor `(C, B + sx*(R+12b4))`, scale `(sx,sy)`, item250 texture frame `(item832.texture_x, 2*item832.texture_y)`.
- Second pants half: anchor `(C, B + sx*(R+12bc))`, scale `(sx,sy)`, item250 texture frame `(item832.texture_x+1, 2*item832.texture_y)`.

The `sx` multiplier on vertical paired bob is in Windows decompilation; do not silently normalize it to `sy` when preserving behavior. Outfit-specific branches divide by2, change columns, offset y, swap paired values for extra trailing silhouettes or substitute alternative atlas sources. Zero-pants default texture cells depend on the loaded compatible item database; retain both item250 texture and item832 metadata provenance instead of inventing a replacement image. Android named `RenderPants` at `00ab3bdc` is supporting context, not evidence for Windows database layout.

## Native silhouette shadow

`NetAvatar` helper `14023dc70` invokes the same complete core renderer with x offset **-4**, y offset **+4**, caller scale1, final overlay flag0, and packed color equal to `trunc(alpha / 255 * 128)`. This is black RGB with alpha up to128 in the recovered RGBA packed convention. Main avatar helper `1400d9d1c` invokes core with offset0,0 and color0, final overlay flag1. Core `1400da540` makes nonzero caller color override ordinary/skin tints, so the shadow uses matching pose and texture silhouettes.

This statically explains the dark shape behind the player's left edge in the supplied original screenshot. The coordinating pass subsequently traced world renderer `1402a8484`: manager `1402566b4` invokes shadow vtable+8 before tile pass0; manager `140256624` invokes avatar vtable+10 afterward, followed by tile pass1 and overlays. See `evidence/render/world-render-1402a8484.c` and the shared README. Whether a particular screenshot used full128 opacity still requires the appearance-alpha lifecycle or deferred original comparison.

## Coverage and remaining questions

Strong static coverage: base resource binding; two ordinary arm cells, anchors and angular fields; four ordinary face passes and expression indexing; constructor eye/pupil defaults; zero-pants item250 texture/item832 metadata fallback and paired bob geometry; matching-pose shadow offset and tint input.

Partial: special pose arm/sleeve rendering, equipment render-object virtual hooks, alternate pants/vehicle/body replacements, all facial-expression producers and blink timing. Animation-state logic is owned by the animation worker and previous research; base resource cells must not be treated as an invented fixed-FPS walk animation.

The asset/backend pass subsequently established pivot conversion, alignment and clockwise rotation in Windows; see [assets.md](assets.md). Still needed before full avatar parity: native filtering/blending comparison; all clothing layers and per-item override predicates; death/respawn, punch/interact, emote, sit/swim/vehicle states; shadow opacity lifecycle and complete depth/special-tile ordering; first-spawn and corrected remote animation state; native screenshot/recording comparisons at matched poses and zoom. Direct measurement and recordings remain deferred at the user's request. This report does not claim full runtime parity.
