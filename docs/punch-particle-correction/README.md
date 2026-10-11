# Corrected ordinary punch/build puff

2026-10-11. The user rejected the first particle implementation. This follow-up rechecked the Windows selector tables and instruction operands instead of relying on normalized decompiler case numbers. [Lifecycle evidence](lifecycle-audit.md) supplies the full type1 field audit, assembly/table reads, exact frame boundaries and original EXE hash. No original-client launch, debugger attachment or process-memory reading occurred in this follow-up. Visual evidence consists of the user's previously supplied native screenshots and direct original atlas inspection.

## Mistake and correction

The first code kept `particles.rttex` at cell(0,0), rotated -720 degrees/second and removed it at0.5 seconds. That was a combination of type1 initialization/rendering and type2's update branch. Tests repeated the mistaken interpretation and therefore did not catch the visual error.

Type1 indexes `1401639fc[0]` and `140169d38[0]`; both bytes are0. Its updater is `140167f1a`, which adds360*dt to the angle and writes source column `8-trunc(remaining*16)` after decrementing the remaining0.5-second lifetime. Before any update column0 is used; positive updates use columns1..8. The final live interval still draws column8. There is no separate opacity ramp, expanding scale or particle velocity in this ordinary path.

## Renderer audit

Fresh focused Windows assembly is retained in [render-type1.json](render-type1.json) and [render-tail.json](render-tail.json). At `14016a51a`, R8D loads **`[R14+0x34]`**, while R9D is zero: source column comes from the current frame and source row is0. `14016a492` and `14016a4a0` read +0x20 for both scale axes. The draw forwards white tint, rotation from+0x1c, zero pivot offset and center alignment1 to `1402a70d8`; existing Windows alignment helper `14008b718` establishes the centered anchor. The common camera wrapper projects world position and scales sprite dimensions by zoom.

The supplied `Growtopia v2-994/game/particles.rttex` is512x512 RGBA, SHA256 `c4da2a70134f6c9eecb1f2b9bf382eebbe16970bccd7453f830b6cf0ebc926fb`. Row0 cells0..8 visibly grow from a tiny puff into a four-lobed cloud, separate and shrink. Their alpha bytes are exclusively0/255 (6913 transparent pixels,2303 opaque), so disappearance comes from the shrinking shapes rather than a per-pixel opacity fade. [inspect_atlas.py](inspect_atlas.py) reads original bytes and exports only the inspected row to a separate validation PNG, preserving source bytes. Existing `Canvas` sampling converts original lower-left row storage to logical top-left crops.

The ordinary puff is drawn by final ParticleSystem pass `14019a338` after avatars/tiles and before HUD, with native pool index ordering. The correction preserves the existing pass and now recovers first-free-slot reuse; all ordinary puffs initialize priority100, so a full ordinary pool replaces slot0. Native premultiplied blending and texture filtering are still engine/backend differences; no pixel-equivalence claim is made.

## Implementation and verification

`interaction_effects.rs` now stores remaining lifetime and current frame, uses the recovered update equation/rotation, and selects the corresponding32x32 crop. Build keeps scale1 and emits every50ms at a jittered target. Server-confirmed ordinary hit/break keeps scale2 at tile center. Those emission facts were independently supported in the first pass and are unchanged. The atlas loader now requires all nine puff cells.

Regression checks cover initial frame0, the first positive update, exact1/16-second boundaries, final live frame8, expiry, rotation sign/rate, actual atlas-column drawing and native ordinary pool reuse. Original-asset rendering generates `title-client/validation/punch-particle-correction/corrected-puff-timeline.png` (top: build; bottom: punch) and `corrected-build-cloud.png` (ten50ms emissions, independent ages). These demonstrate the corrected renderer; they are reconstruction captures, not recordings of the original executable. Native comparison uses the user's build/punch screenshots retained in `validation/punch-reference-images/`.

Exact global RNG stream, integer-millisecond scheduling, all specialized particle types, shared priority interactions with other particle types and native filtering/blending remain outside this ordinary puff correction.

## Validation result

All101 Rust tests passed, including7 focused particle checks. The optimized standalone `title-client/dist/growtopia-rs.exe` was rebuilt. The final package passed `scripts/world-smoke.ps1 -InteractionProbe -ClientExecutable ./dist/growtopia-rs.exe` against an isolated copied fixture: TEST loading, damage6/12/final break, walking/pickup, selection and placement. Outputs are retained in `title-client/validation/world-cd0506a2a6374b078a8f910afdbbf8f2`. This validates reconstruction rendering/protocol paths, not a matched original-runtime recording. Corrected repeatable Ghidra comments at140163b38 and140169e74 were saved to the explicit Windows program; before/after records are retained here.
