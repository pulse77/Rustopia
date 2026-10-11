# Avatar limbs and animation recovery

2026-10-10 follow-up to the user's Rust/native screenshot comparison. The original implementation drew only head and one facial sheet and incorrectly treated head clothing cells as walk frames. That was an implementation gap, not a native limitation. This pass recovers the missing ordinary limb composition and replaces that shortcut. Full avatar parity remains incomplete.

Subsequent correction: the first implementation still selected adjacent feet-atlas columns, drawing a brown shoe. The two bare feet share the same column and use different rows. [Modern item integration](../modern-items-integration.md) records the corrected selection and the move to the full version26 catalog. No legacy fixture is used by the current smoke scripts; earlier test results below are historical.

## Shared findings and provenance

- [Atlas inspection](assets.md): immutable supplied-file hashes, original/padded dimensions, alpha extents, Windows resource/grid bindings and sprite backend.
- [Layer composition](layers.md): rear/front arms, face layers, pants, shadow, anchors, tints and special rendering boundaries.
- [Animation](animation.md): ordinary idle/walk/air update order and degree helper, plus fourteen verified action-state names and partial special-state behavior.
- [Previous player research](../avatar-parity-research/README.md): lifecycle, controller, network and camera context remains applicable.

Windows program `/WindowsGame/Growtopia v2-994/Growtopia.exe` in the existing `GrowtopiaReversal-v2.994` project is authoritative. Addresses are static VAs at base `0x140000000`. Workers retained raw tool responses and pseudocode under `animation/` and `evidence/{assets,layers,render}/`; parent pseudocode is explicitly Windows unless named Android. Android names guided discovery and corroboration only. New Ghidra bookmarks at `1400e60c8` and `14008297c` were saved in the existing program; original executable bytes were not edited. REA live session reported no open target; the existing Ghidra bridge supplied behavioral evidence. No duplicate REA analysis project was opened.

Source entry points: `title-client/src/avatar_animation.rs`, `avatar_render.rs`, the post-movement call in `avatar.rs`, `world_view.rs` and the rotated sprite primitive in `render.rs`.

## Reconciled ordinary draw

Native common anchor is `floor(collider center x), floor(collider bottom y)`. Visual scale, camera zoom and collider size are distinct quantities. The new common renderer uses normal visual scale1 and camera zoom independently.

1. Draw the rear 6x10 arm with its own angle and shoulder anchor.
2. Draw body/head cell(0,0), centered at collider bottom. Head columns encode clothing combinations; walking does not cycle them.
3. Draw two separate 8x16 extra-leg cells. Each has only one opaque pixel row; scaling its height by paired bob+2 produces the leg extension. A nonpositive extension is omitted.
4. Draw eye whites, facial detail, black pupils and the skin-colored facial mask using the expression selector. Rising/falling selectors change expression without swapping the body cell.
5. Draw two independently displaced bare feet from item250's atlas and item832's default frame metadata: the same column, first row `2*y+1`, second row `2*y`. The prior "default pants" label and adjacent-column selection were incorrect and have been superseded.
6. Draw the front arm with the other angle and shoulder anchor.

The shadow is the matching silhouette at world offset(-4,+4), black with alpha derived from native appearance alpha (up to128). Facial detail is skipped for the nonzero shadow-color pass. Native world renderer `1402a8484` calls manager `1402566b4` (vtable+8 shadow) before tile pass `1402ae2d8(...,0)`, then manager `140256624` (vtable+10 avatar), then tile pass1 and overlay manager `140256668`. The current renderer puts shadows between background and foreground tiles, then avatars after ordinary foreground tiles. This reproduces the common occlusion relationship; native depth buffer, special foreground/effect passes and world ordering are not fully reproduced.

Sprite wrapper `14008297c` assembly adds the supplied pixel pivot offset to the sprite screen anchor. Alignment5 is center-top; alignment2 is center-bottom; alignment0 is top-left. Positive angles rotate clockwise under the native top-left orthographic projection. Native packed colors are `0xBBGGRRAA`, which is used when unpacking avatar skin.

## Update and integration

```mermaid
flowchart LR
  N[Spawn / clothing / correction / remote packet] --> P[Player state]
  I[Local input] --> M[Local controller and collision]
  M --> P
  P --> A[Post-movement ordinary animation state]
  A --> L[Paired leg values, arm angles, expression]
  L --> S[Shadow layers]
  L --> D[Main avatar layers]
  S --> F[Ordinary foreground tiles]
  F --> D
  C[Camera position and zoom] --> S
  C --> D
  D --> R[Screen anchor, flip and pivot rotation]
  R --> B[CPU canvas presented by Bevy]
```

Both local and remote avatars use the same ordinary pose update after their respective position updates. Local movement supplies controller/collision state; remote movement supplies interpolated velocity and standing/facing flags. The jump-frame pose uses the existing rising-velocity predicate to avoid treating the accepted jump as standing for its first frame. Explicit position correction selects the air state while preserving paired values, matching the recovered distinction between changing state and resetting the whole animation object.

The recovered walking state uses paired targets and speed-dependent approach, not a sine wave or constant sprite FPS. It preserves native old-target-before-new-target order, alternating step phase and angular wrap behavior. Native animation receives seconds; the existing controller's separate variable-delta cap remains a reconstruction policy.

## Coverage and remaining parity work

| Area | Status |
|---|---|
| Ordinary base resource cells and geometry | Windows static, implemented and rendered with supplied assets |
| Idle/walk/rise/fall/landing paired animation | Windows static, implemented; sequence tests |
| Face whites/pupils, facing, skin packing | Default common branch implemented |
| Default pants split source, shadow offset, shoulder pivots | Static including focused assembly; implemented |
| Sprite rotation convention | Windows backend + Android correspondence; implementation transform test |
| Full clothing/equipment rendering | Resource slots and hook architecture mapped; individual catalog and overrides pending; stored clothing does not yet produce a complete equipped avatar |
| Ordinary punch/build | Implemented original arm atlas, local/remote triggers and puffs; see [current slice and limits](../punch-effects-implementation.md) |
| Swim, sit, death, respawn, vehicles and all emotes | Several identities/formulas recovered; complete triggers, rendering and effects pending |
| Blink and temporary expressions | Timer and conditional draw identified; random lifecycle and all producers need integration |
| Scale/growth, invisibility privileges, alpha lifecycle | Partial native evidence; common scale1 and shadow alpha128 remain bounded implementation choices |
| Native graphics sampling/blending/depth | Current nearest CPU sampling and /255 tint quantization differ from native GL state, including recovered normal /256 channel conversion; no pixel-equivalence claim |
| Remote action replay and correction-specific poses | Common motion connected; complete action/age/correction sequences pending |
| Original-runtime comparison | User's supplied screenshots only for this pass; direct measurements/recordings deferred |

Direct original-client measurements and recordings can be done at a later date, as requested. No original client, debugger attach or reference recording was launched for this follow-up. Validation fixtures run copied supplied listeners with isolated logs/cache; they establish reconstruction behavior, not full native parity.

Next acceptance scenarios: matched-zoom idle facing both directions; walk start/stop/reversal and speed changes; rising/apex/falling/landing; correction during walk/jump; two remote actors with different movement/actions; blink timing; every recovered emote with interruption; representative shirt/pants/shoes/sleeves and skin colors; growth/swim/vehicle/death/respawn; alpha fade and shadow occlusion around tiles. Retain native and Rust frames plus fields/timing for each, rather than treating decompilation or one screenshot as completion.

## Verification

Final checks after the common shadow-pass ordering adjustment:

- `cargo test --locked`: **43 passed**, zero failures. Includes walking cadence, jump/apex/landing settle, separate body/limb cells, clockwise rotation/flip around a pivot and an optional supplied-atlas pose-sheet render.
- `cargo build --release --locked`: succeeded. Refreshed `title-client/dist/Growtopia.exe` from that release build.
- Packaged `world-smoke.ps1 -MovementProbe`: local ID1 walked x1600 ->1867, reached minimum y671, landed at y770 and reported grounded true; TEST100x60/6000 tiles decoded. Generated logs and inspected frame: `title-client/validation/world-f57306706ac444c99150a786bc9ce381/`.
- Packaged `network-smoke.ps1 -WindowSmoke -ClientExecutable title-client/dist/Growtopia.exe`: item/media download and cached gates passed; the visible Bevy client entered TEST, moved using held D keyboard messages, left, and rejoined. Logs: `title-client/validation/network-d864392039704cf3a4c8c51c7c042b0b/`.
- Inspected idle/facing/walk/rise/fall pose sheet and world frame. Corrected the discovered split pants metadata before final packaging. The shadow now falls behind foreground ground tiles; arms and legs are present and do not change clothing cells while walking.

The generated sheet is ignored at `title-client/validation/avatar-atlas/reconstructed-poses.png`; it is reconstruction output using proprietary assets and is not part of published source. These tests/screenshots verify the reconstruction and fixture flow, not equivalence to native timed recordings. Existing unused-world-field compiler warnings remain; no new failed checks remain.
