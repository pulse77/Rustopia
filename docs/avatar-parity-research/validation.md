# Coverage, observations and implementation gate

Date: 2026-10-09. This stage produced a shared static knowledge base and a bounded patched-original runtime check. **Exact avatar/controller/camera parity has not been established.** Read the [overview and graph](overview.md) for the connected flows; detailed source-to-binary mappings are in the three specialist reports.

User direction, 2026-10-10: proceed with implementation from recovered evidence. Direct movement measurements and recordings are explicitly deferred to a later date; they are not prerequisites for this implementation slice. Preserve the scenarios below for that later comparison and keep implemented behavior distinct from measured parity.

## Actual runtime work

Only `patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe` ran. At most one reference client was present; attempts were sequential. The authoritative unpatched binary was used for static analysis and hashing. The reference SHA-256 values were:

| Artifact | SHA-256 |
|---|---|
| Unpatched Windows 2.994 EXE | `924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df` |
| Prescribed debuggable EXE | `fa718d125327c089f17bc07970d10e6dc807d178b34aeca916359fb3720e1a73` |

The existing server listener executable was copied into an ignored session directory under `title-client/validation`. It listened on loopback HTTP 80/UDP 17196. Existing hosts entries were inspected and left unchanged. No supplied server source or data was edited. The runtime used a synthetic guest name, with GrowID disabled in a temporarily prepared local save. The original local save and patched-folder items.dat were backed up and restored; the patched EXE's hash remained unchanged. A before/after hash check verified **2,300 supplied reference/server/data files unchanged**. The ordinary local log and downloaded cache are generated runtime artifacts, not evidence that every LocalAppData file was restored.

The Ghidra debugger proxy reported its standalone backend unavailable at loopback:8099. Its installed proxy points to a separate debugger-server repository; no working tracing backend was found or installed in this stage. Computer Use supplied window observation and inputs. Windows `ReadProcessMemory` supplied **read-only asynchronous polling**, approximately 100 Hz, of only verified player/camera/timing fields. No gameplay code injection, function-call injection or process-memory writes occurred. Polling cannot establish individual function entry/exit values or update order.

### First fixture attempt

The listener served a network-v3 item fixture with 834 records/81,127 bytes. The patched client completed guest login, item/media work and world selection. After the fixture queued map, inventory and OnSpawn, the client exited. Its native log reported missing IDs including 5020,6294,5322,5482,6758,6892,7044,6966,7080,7560 and7084. No exception address or exit code was captured, so **the missing items are a diagnostic clue, not an established crash cause**. There was no in-world controller observation from that attempt.

### Fuller converted fixture

The next listener run converted supplied version26 items.dat in memory to network-v3, preserving 16,434 IDs and producing 1,597,506 bytes/hash2788548286. Its report lists 5,560 missing nonessential texture omissions. This conversion drops modern extensions and some dependencies; these item values are **not established authentic2.994 data**. The native UI used a temporary tilesheet for item 7560. The fixture is adequate only for the observations below and is not an acceptance oracle for equipment, art or every collision classification.

The native client displayed TEST terrain, door, inventory and a local avatar. The fixture's retained transmission sequence is map -> inventory -> OnSpawn. Screenshot and polling corroborate the resulting state, but not first-frame function ordering.

| Observed quantity | Result | Evidence |
|---|---|---|
| Before world entry | Local avatar and renderer pointers null | `pre-world.json` |
| Local composition | Controller and sender nonnull; receiver null | `full-settled.json` |
| Spawn and resting rectangle | Fixture sends 1600,768 and colrect 0,0,20,30; samples settle at 1600,770 with 20×30 size and supported 1 | fixture sequence; full-settled |
| Effective scalar defaults | Gravity 1000, acceleration 1200, speed cap 250; decoded from all four scalar floats | full-settled; detailed-stationary |
| Resting motion | vx/vy 0; mode 0; modifier fields 0; pending/held jump 0; animation 0; input gate -1 | detailed-stationary |
| Timing samples | Delta 17 ms throughout the retained recordings; no controlled frame-rate sweep | retained sample files / runtime summary |
| Camera at scale 2 | Target 1610,785, origin 1354,522.6295, viewport 1024×768, world span 512×384 | full-settled |
| One wheel event | Computer Use scrollY=-120 over world; subsequent scale 2.2 on both axes, span 465.4545×349.0909 | wheel-after |
| Stationary camera equation | Observed origin agrees with recovered formula within 0.00004 world pixels using live UI edge values | runtime-summary comparison |

The pixel dimensions seen in the native screenshot and the internal 1024×768 viewport differ; this stage did not establish the full Windows display/DPI conversion chain.

Brief Right and Space inputs were sent while asynchronous samplers were active. The retained samples showed no displacement or nonzero velocity. Input mapping, focus, event duration and possible press/release coalescing were not resolved. This is **not a successful walking/jump validation**, nor proof that those physical keys cannot control the original game. The first file named `right-tap.json` in the private session finished sampling before its input and is excluded from movement evidence; the later `right-input.json` is the correctly overlapping probe.

On continuation after the session interruption, both owned processes were absent. No cause/exit code for that later termination was retained. Cleanup then restored backups and completed preservation verification. No reference process or fixture listener remains from this investigation.

## Retained evidence and reproduction

Shared noncredential records are under [evidence/integration](evidence/integration/): [runtime summary](evidence/integration/runtime-summary.json), [fixture sequence](evidence/integration/fixture-sequence.txt), and six named polling files. Full session logs, save/EXE/items backups and the screenshot remain in the ignored local directory `title-client/validation/avatar-parity-1791567168672644000`. No save or credential backup is part of the published documentation.

The research helpers [runtime_session.py](evidence/integration/runtime_session.py), [poll_reference.py](evidence/integration/poll_reference.py) and [summarize_session.py](evidence/integration/summarize_session.py) retain orchestration/polling/summary mechanics. The prepare helper records its owned PIDs and protected hashes; cleanup requires those PIDs to be stopped first. Its initial item fixture reproduces the limited first attempt. The second attempt explicitly restarted the copied listener with `--items` pointing to `Growtopia v2-994/items.dat`, retaining loopback ports, full join stage and patched assets. Do not automatically launch the unpatched client or infer item authenticity from the conversion.

Before future runs, recheck port availability, no existing reference instance, executable hashes, pointer layout and current schema/tool access. Inputs must target a freshly observed native window. Sustain actual key states or use a functioning debugger/tracer for timed movement; the short-key API calls used here do not provide that validation.

## Coverage assessment

| Requested area | Static coverage | Runtime coverage | Remaining consequential gap |
|---|---|---|---|
| Player creation/spawn/load | Allocation, defaults, callback setup, local/remote composition, registration and final geometry traced | One local fixture flow displayed | First visible frame, duplicate IDs, auxiliary object, malformed fields, respawn/world transitions |
| Player state and removal | Verified structure slices, deferred mark/sweep/destruct, explicit position correction | Local composition and default fields measured | Complete class types, lifecycle races, local/remote correction and removal execution |
| Avatar animation/rendering | Snapshot chain, common idle/walk/air behavior, speed/dt cadence, equipment object architecture | Stationary local avatar visible; idle state sampled | Atlas/frame geometry, exact layer order, special poses, colors/equipment/invisibility combinations |
| Input/controller | Arcade IDs, direction/facing/timeout, gates, jump held/pending handoff | Brief-key probes inconclusive | Windows physical key bindings, focus/repeat/coalescing, whole-loop scheduling |
| Physics and collision | Units/defaults, gravity/acceleration/jump order, support probe, preflight and pixel sweep, directional rules | Scalars and supported resting position measured | Timed trajectories, cap equality/encoding, ceilings/corners/permissions, timestep production |
| Equipment/special tiles | Many category/flag branches and modifier ordering traced with raw IDs | No acceptance scenarios | Compatible historical item/category table, complete predicates, overlapping contacts, bounce/water/environment matrix |
| Networking | Local sender and remote receiver chain, interpolation thresholds, explicit correction path | Fixture login/map/local-spawn sequence | Remote playback/actions, local corrections, sender cadence, delayed callbacks/reordering |
| Camera/zoom/transforms | Layout, direct center/UI formula, bounds order, integer projection, manual/server distinction | Stationary formula and one wheel zoom corroborated | Edges/small worlds, moving target, visual state 6, zoom easing/limits/roles and display transforms |

No category receives an “exact parity” mark. Static coverage is strongest for recovered structures, normal branch order and camera math. Runtime coverage is narrow and uses transformed fixture item data. Large decompilations remain evidence even where their branches have not been completely understood.

## Validation scenarios before implementation

Every scenario should retain binary/patch/fixture hashes, native input events, delta tick, before/after position and encoded scalars, support/pending/action flags, collision results, network records and matching visual/camera observations. Blocking breakpoints can prove state transitions but distort timing; use nonbreaking traces or frame-synchronized observations for cadence. Test the original reference first, then compare any future Rust implementation against the same fixture/scenario.

| Priority | Scenario and required result | Resolves |
|---|---|---|
| P0 | Establish OS key -> arcade event -> direction/jump state, including short/held inputs, focus loss and both directions | Currently inconclusive input boundary |
| P0 | Frame traces for dry walking/release/reversal, held/tapped jump, ceiling, landing and ledge departure at 30/60/120 Hz | Time units/producer, exact-cap drag, jump shortening and supported-state timing |
| P0 | Tiny verified floor/wall/ceiling/platform fixture, fractional starts, corners and map edges; trace queries and callbacks | Collision sizes, rounding/remainders, type2/7/5 directionality and velocity response |
| P0 | Spawn local and remote actors, remove, respawn, change world, explicit OnSetPos while airborne with residual fractions/held jump | Ownership, first-frame snapshot, correction and deletion behavior |
| P0 | Two remote actors with packets at distance 100±epsilon, delays 200/240±epsilon ticks, age 1000 boundary, bit2/bit8 and jump action; move in/out of view and across the app+1320 threshold | Remote interpolation/extrapolation, displacement collision bypass/remainder reset, mixed velocity fields and once-only actions |
| P0 | Correlate local update and outbound records, jumps/landings/forced corrections, no-change periods and different cadences | Actual send deadline units and force/change suppression |
| P0 | Recover or establish a compatible historical item metadata fixture for every tested item/category | Prevents modern conversion from defining historical mechanics |
| P1 | Camera during movement/jump/warp and at every world edge; map smaller than viewport; console/inventory movement | Post-collision tracking, sequential clamps, UI offset and visual state 6 |
| P1 | Manual wheel/held zoom, server sentinel 10000, immediate versus animated changes, rememberZoom, resolutions and privilege flags | Zoom limits, ScaleEntity easing/scheduling, device/DPI input transforms |
| P1 | Matched idle/walk/air/landing/invisibility/equipment visual captures; atlas measurements and layer occlusion | Exact avatar appearance/animation, independent from physics |
| P1 | Single modifier then combinations: water, jammer/weather, glide/parasol, slipperiness, conveyors, hurts, spring/elastic/radial bounce and wall grip | Full modifier order/category/permission matrix |

Implementation can be scoped later from the verified normal specification, but the P0 questions are still acceptance gates. Do not choose guessed Bevy timing, generic lerp, conventional collision cancellation or current-server item constants to silently close these gaps.
