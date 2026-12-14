# Ordinary type-1 particle lifecycle correction

Static analysis, 2026-10-11. This audit used the existing Ghidra MCP project `GrowtopiaReversal-v2.994`, explicit program `Growtopia.exe`, confirmed path `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`, x86-64 Windows PE, base `140000000`. Authoritative artifact: `gameFiles/Growtopia v2-994/Growtopia.exe`, SHA-256 `924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`. No game launch, debugger attachment, or process-memory observation occurred in this worker.

## Confirmed correction

The earlier particle implementation applied the wrong normalized update switch branch. Both initializer `14015f718` and update `140163b38` index a byte table with **type minus one** and then use the byte as an index into a separate RVA branch table. The bytes at `1401639fc[0]` and `140169d38[0]` are both zero. Thus particle type 1 uses decompiled `case 0`, not `case 1`. `case 1` is type 2 and supplied the incorrect counterclockwise 720-degrees-per-second rotation previously used.

Retained raw evidence: `lifecycle-selector-tables.json` (fresh live table reads) and `lifecycle-focused-evidence.json` (fresh assembly listings, branch tables, constructor and constants). The preexisting decompiled functions under `../punch-effects-research/` support interpretation, but assembly and selector bytes establish which branch actually runs.

Initializer RVA table `14016379c[0] = 0x162910` sends type 1 to `140162910`; updater RVA table `140169ad0[0] = 0x167f1a` sends type 1 to `140167f1a`. Type 2 entries point elsewhere (`14016292d`, `140168196`).

## Windows 64-byte particle layout, ordinary type 1

| Offset | Meaning / behavior for type 1 | Evidence |
| --- | --- | --- |
| `+0x00..07` | Vtable pointer; constructor writes `140348590`. | `14015f6ec..14015f6fd` |
| `+0x08` | Integer type. Constructor writes zero; initializer writes 1; update clears zero on expiry. | `14015f6ec`, `14015f7df`, `140169a85..a8c` |
| `+0x0c` | X float, copied from arg 3. | `14015f7e3` |
| `+0x10` | Y float, copied from arg 4. | `14015f7e9` |
| `+0x14` | X velocity float, zeroed. | Qword zero write at `14015f813` |
| `+0x18` | Y velocity float, zeroed. | Same qword zero write |
| `+0x1c` | Rotation degrees. Generic arg 5 is overwritten by random float from 0 to 360. | `14015f7ee..7f4`, `140162910..920` |
| `+0x20` | Scale float copied from arg 6. Type-1 update leaves it unchanged. | `14015f7fa`, complete type-1 update branch |
| `+0x24` | **Not initialized or updated by type 1.** Contents may survive pool reuse. No type-1 lifecycle interpretation is justified. | Complete initializer and type-1 branch |
| `+0x28` | Remaining lifetime float, initialized to 0.5 seconds. Decremented each update before calculating frame. | `14015f9e0`, `140163c5a..c65` |
| `+0x2c`, `+0x30` | Untouched by the type-1 initializer/update. Other particle types use these slots. | Complete type-1 control path |
| `+0x34` | Integer source frame/column. Initialized 0; updated from remaining lifetime. | `14015f80d`, `140162925`, `140167f44..f5b` |
| `+0x38` | Extra integer arg 8, copied; unused by ordinary type-1 update. | `14015f810` |
| `+0x3c` | Byte initialized to 100; used by ParticleSystem pool selection as priority. Unchanged by type-1 update. | `14015f7bd`, existing `14019a410.c` allocation loop |
| `+0x3d..3f` | No assignment or type-1 use established. | Complete type-1 control path |

The object constructor initializes only vtable and type, so do not describe untouched fields as zero defaults. Generic initializer arg 7 does not write a type-1 field.

## Exact update equations and draw lifetime

`dt = float(BaseApp+0x308 integer milliseconds) / 1000.0f`, as loaded at `140163ba9..bc3`; float constant at `140333488` is 1000. Ordinary type 1 follows the generic position integration:

```text
x += dt * vx                  // vx is zero
y += dt * vy                  // vy is zero
remaining -= dt
rotation += dt * 360.0
if rotation >= 360.0:
    rotation -= 360.0          // one subtraction, not a modulo loop
frame = 8 - trunc_to_int((remaining * 8.0) * 2.0)
if remaining <= 0.0:
    type = 0
```

Rotation/frame branch: `140167f1a..140167f5f`. The frame conversion is the actual `CVTTSS2SI` instruction, truncating toward zero. The factor-8 float at `140327b08` is `0x41000000`. The 360 float at `140329d38` is `0x43b40000`. Expiry is after the branch at `140169a85..a8c`.

**This is not equivalent to `floor(age*16)`**. Before any update, the frame is 0. After any ordinary positive update, frame 1 occupies age `(0, 0.0625]`, frame 2 occupies `(0.0625, 0.125]`, continuing through frame 8 at age `(0.4375, 0.5)`. At exact half-second expiry the type clears and the particle no longer draws. Float rounding and millisecond tick quantization can shift exact boundary samples. At age 0.125 seconds, rotation has advanced +45 degrees and frame is 2. At age 0.25, rotation +90 and frame 4. At age 0.49, frame 8.

Neither scale nor a separate opacity field changes in this path. The particle stays at its emitted point, rotates forward, and advances the atlas column. Visual changes in size/opacity come from the selected atlas image and renderer, which the parent worker audits independently.

`14008c478` is a float range helper: it saves XMM0 low and XMM1 high, obtains `1402d3d58()` integer, divides by float 32767 (`14032d3d0 = 0x46fffe00`), multiplies `(high-low)`, adds low. Type-1 call at `140162910` supplies XMM0 = 0 and XMM1 = 360. This establishes the range and quantization formula, not exact session RNG sequence.

## Coverage and confidence

High confidence static Windows evidence establishes every write on the ordinary type-1 initialization/update path, dispatch mapping, frame conversion, rotation sign/rate, stationary position, half-second lifetime and unchanged scale. Android named `Particle::Init` (`00951b24`) has an actual `case 1` matching the initialization, but its ABI is not used to infer Windows layout.

The earlier report's claim that type-1 update advances `+0x24` by `2*dt*initial_scale` is false: that belongs to normalized update branch 1, type 2. Earlier tests verified that copied interpretation and must be replaced with expectations from the confirmed path.

No original runtime parity is claimed. Global tick scheduling, visibility of frame 0 between initialization and first update, exact RNG stream, renderer sampling/blending and every other particle type are outside this lifecycle audit. Native pool behavior also differs from oldest-first eviction: existing `14019a410.c` finds the first inactive slot, otherwise the first minimum-priority byte `+0x3c`; with all active ordinary particles at priority 100, it reuses the first slot.
