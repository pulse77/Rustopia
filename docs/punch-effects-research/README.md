# Ordinary punch/build particles, Windows 2.994

Static analysis performed 2026-10-11 in the existing GrowtopiaReversal-v2.994 project. Explicit program `Growtopia.exe` was confirmed at `/WindowsGame/Growtopia v2-994/Growtopia.exe`, x86-64 Windows, base `140000000`; supporting Android calls explicitly used `libgrowtopia.so` (arm64). This worker did not launch a game or inspect process memory. The parent investigation separately observed the patched reference runtime.

## Confirmed ordinary behavior

| Event | Windows provenance | Particle |
| --- | --- | --- |
| Build pose update | `1400aada0` state 5 calls `1400bfb88` | Every 0.05 s, type 1 at target center randomized independently +/-16 px in X/Y, scale 1. Accumulator capped at 0.2 s; pose clears after >0.5 s. Suppressed by byte at avatar render data +0x1266. |
| Authoritative tile damage (type 8 packet) | Existing `docs/evidence/server-connection/next-1401a66b8.c` lines 537 onward, avatar wrapper `1402457e8`, effect helper `1400b7360` | Ordinary branch emits one type 1 at exact tile center `(x*32+16,y*32+16)`, scale 2. Requires existing actor and successful world packet handling. This is separate from the input/hand animation. |
| Authoritative tile destruction (type 3, action type 0) | Same dispatcher lines 189 onward calls actor wrapper `1402457d4` before world mutation; helper `1400b66f4` | Ordinary branch emits type 1 at exact tile center, scale 2, when old foreground/background is nonzero. |

`1400b7360` includes equipment overrides. Action type 0x23 uses four type 0x18 fragments; item 0x344 uses three type 0x29 particles. Destruction helper `1400b66f4` emits 32 additional type 0x18 fragments for action type 0x23. Those special cases are not represented by the ordinary puff module. The dormant 0x18FE branch can suppress the ordinary puff. Building item 0x6F4 uses type 0x58 and a different cadence path; this specialized item is also outside the ordinary module.

## Particle appearance and timing

`140199ef4` constructs ParticleSystem and loads `game/particles.rttex`, sets 32x32 cells, and allocates 512 old-style particles. `14019a410` forwards ordinary particle creation to initializer `14015f718`. Type 1 initializes random rotation 0..360 degrees, lifetime 0.5 s, zero velocity, source column 0. The native initializer's switch is an indexed jump-table translation rather than a normalized type switch; the first branch corresponds to type 1. Android named `Particle::Init` at `00951b24` corroborates the type and rotation/lifetime.

`140163b38` updates type 1 by subtracting `dt*720` degrees. The update also advances field +0x24 by `2*dt*initial_scale`; it does **not** enlarge the drawn particle: render case 1 reads +0x20 for both scales. Lifetime field +0x28 counts down and clears type +8 at zero.

Native render function `140169e74` is large and its existing Ghidra body omitted most switch branches. Full decompilation timed out; see retained failures `decompile-140169e74.json` and `decompile-render.json`. The raw first jump-table entry at `14017785c` is RVA `16a484` (type 1). Focused static disassembly at `14016a484..14016a523` confirms source column +0x34=0, source row 0, both scales +0x20, alignment 1, white tint, rotation +0x1c, and wrapper `1402a70d8`. Wrapper projects the point and multiplies scales by camera scale before calling the sprite routine. The focused `disassemble_bytes` call created instruction definitions for 160 bytes in the analysis database; it did not modify the supplied executable. Verified repeatable comments were added at `1400bfb88`, `1400b7360`, `1400b66f4`, and `140169e74`; before/write records are retained and the Windows program was saved.

## Reconstruction API

`title-client/src/interaction_effects.rs` provides `InteractionEffects` (`Default`, `Clone`, `Debug`), `jitter()`, `emit_build(position)`, `emit_punch(position)`, `tick(dt)`, and `draw(canvas,textures,camera)`. `ASSET` names the native atlas. Build emission expects the caller to apply `jitter()` to the target before emission. Punch emission expects exact target center. Particle storage is bounded to the recovered 512 capacity; overflow evicts oldest instead of emulating the native pool-selection algorithm. The xorshift generator preserves the recovered random ranges but does not reproduce native RNG sequence. Rendering uses the existing Canvas sprite rotation implementation.

## Remaining validation

`cargo test interaction_effects --manifest-path title-client/Cargo.toml` passed all three particle tests: native action sizes/rotation/lifetime, bounded burst/jitter handling, and absent atlas draw preservation. This does not establish native visual parity. Parent integration handles the full test suite and runtime checks.

Compare the reconstructed ordinary puff with reference runtime recordings, especially alignment, interpolation, alpha/blending, and disappearance. Native software's general update/render functions cover many types; only ordinary type 1 is implemented here. Breaking debris, specialized equipment, special tile actions, tree effects, and full particle pool parity remain outside this pass. Static decompilation is not proof of observed runtime parity.

Raw JSON and extracted C files in this folder retain explicit program/address requests. Read-only HTTP fallbacks used the live bridge schema advertised at `/mcp/schema`, at the configured localhost bridge. Parent-owned punch/arm evidence is stored alongside these files.
