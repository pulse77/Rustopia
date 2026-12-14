# Ordinary punch/build particles, Windows 2.994

**Corrected after the user's visual rejection:** the initial implementation used the wrong normalized update branch and held the atlas at column0. The authoritative correction is [the lifecycle/renderer audit](../punch-particle-correction/README.md). This report's lifecycle and render interpretation below has been updated; raw earlier evidence/comment-write records remain historical.

Static analysis performed 2026-10-11 in the existing GrowtopiaReversal-v2.994 project. Explicit program `Growtopia.exe` was confirmed at `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`, x86-64 Windows, base `140000000`; supporting Android calls explicitly used `libgrowtopia.so` (arm64). This worker did not launch a game or inspect process memory. The parent investigation separately observed the patched reference runtime.

## Confirmed ordinary behavior

| Event | Windows provenance | Particle |
| --- | --- | --- |
| Build pose update | `1400aada0` state 5 calls `1400bfb88` | Every 0.05 s, type 1 at target center randomized independently +/-16 px in X/Y, scale 1. Accumulator capped at 0.2 s; pose clears after >0.5 s. Suppressed by byte at avatar render data +0x1266. |
| Authoritative tile damage (type 8 packet) | Existing `docs/evidence/server-connection/next-1401a66b8.c` lines 537 onward, avatar wrapper `1402457e8`, effect helper `1400b7360` | Ordinary branch emits one type 1 at exact tile center `(x*32+16,y*32+16)`, scale 2. Requires existing actor and successful world packet handling. This is separate from the input/hand animation. |
| Authoritative tile destruction (type 3, action type 0) | Same dispatcher lines 189 onward calls actor wrapper `1402457d4` before world mutation; helper `1400b66f4` | Ordinary branch emits type 1 at exact tile center, scale 2, when old foreground/background is nonzero. |

`1400b7360` includes equipment overrides. Action type 0x23 uses four type 0x18 fragments; item 0x344 uses three type 0x29 particles. Destruction helper `1400b66f4` emits 32 additional type 0x18 fragments for action type 0x23. Those special cases are not represented by the ordinary puff module. The dormant 0x18FE branch can suppress the ordinary puff. Building item 0x6F4 uses type 0x58 and a different cadence path; this specialized item is also outside the ordinary module.

## Particle appearance and timing

`140199ef4` constructs ParticleSystem and loads `game/particles.rttex`, sets 32x32 cells, and allocates 512 old-style particles. `14019a410` forwards ordinary particle creation to initializer `14015f718`. Type 1 initializes random rotation 0..360 degrees, lifetime 0.5 s, zero velocity, source column 0. The native initializer's switch is an indexed jump-table translation rather than a normalized type switch; the first branch corresponds to type 1. Android named `Particle::Init` at `00951b24` corroborates the type and rotation/lifetime.

`140163b38` translates type-minus-one through a byte table. Type1 maps to normalized case0: rotation adds `dt*360`, and source column +0x34 becomes `8-trunc(remaining*16)` after lifetime +0x28 is decremented. Initial column0 advances through1..8 until the0.5s expiry. Scale +0x20 stays unchanged; +0x24 is untouched. The former claim of counterclockwise720-degree rotation and +0x24 growth described type2, not type1.

Native render function `140169e74` is large and its existing Ghidra body omitted most switch branches. Full decompilation timed out; see retained failures `decompile-140169e74.json` and `decompile-render.json`. The raw first jump-table entry at `14017785c` is RVA `16a484` (type 1). Focused static disassembly at `14016a484..14016a523` confirms **dynamic source column from +0x34**, row0, both scales +0x20, alignment1, white tint, rotation +0x1c, and wrapper `1402a70d8`. Wrapper projects the point and multiplies scales by camera scale before calling the sprite routine. The focused disassembly only changes Ghidra instruction definitions; supplied executable bytes remain unchanged. Historical annotations are retained in before/write records; the incorrect fixed-column render comment is corrected in the follow-up pass.

## Reconstruction API

`client/src/interaction_effects.rs` provides `InteractionEffects` (`Default`, `Clone`, `Debug`), `jitter()`, `emit_build(position)`, `emit_punch(position)`, `tick(dt)`, and `draw(canvas,textures,camera)`. `ASSET` names the native atlas. Build emission expects the caller to apply `jitter()` to the target before emission. Punch emission expects exact target center. The corrected ordinary512-slot pool reuses the first free slot, otherwise first equal-priority slot, and renders in slot order. The xorshift generator preserves random ranges but does not reproduce native RNG sequence. Rendering uses the existing Canvas sprite rotation implementation.

## Remaining validation

The initial three particle tests passed but repeated the incorrect branch interpretation; they did not establish native visual parity. The correction replaces that expectation and adds atlas-frame/render/pool regressions. See the correction report for current validation.

Compare the reconstructed ordinary puff with reference runtime recordings, especially alignment, interpolation, alpha/blending, and disappearance. Native software's general update/render functions cover many types; only ordinary type 1 is implemented here. Breaking debris, specialized equipment, special tile actions, tree effects, and full particle pool parity remain outside this pass. Static decompilation is not proof of observed runtime parity.

Raw JSON and extracted C files in this folder retain explicit program/address requests. Read-only HTTP fallbacks used the live bridge schema advertised at `/mcp/schema`, at the configured localhost bridge. Parent-owned punch/arm evidence is stored alongside these files.
