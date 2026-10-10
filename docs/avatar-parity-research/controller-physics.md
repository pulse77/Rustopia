# Controller and physics — Windows 2.994

Research date: 2026-10-09. **Static analysis, not observed gameplay parity.** This report extends [the prior movement pass](../player-movement-research.md). No original client or server was launched by this research agent. The main investigation owns all runtime observations; consult [validation and coverage](validation.md) separately. No gameplay source was changed.

## Evidence boundary and method

The live Ghidra target was explicitly confirmed as `Growtopia.exe`, Windows x86-64, image base `140000000`, project path `/WindowsGame/Growtopia v2-994/Growtopia.exe` in the existing project. Android `libgrowtopia.so` was used only as a named discovery map. Every field offset and concrete rule below comes from Windows. Addresses are static virtual addresses, not live pointers.

The REA skill was read; this agent reused the parent's target/session ownership and existing Ghidra project. Behavioral evidence here was returned by Ghidra decompilation, static byte reads and assembly listings, not by REA runtime tracing. Five verified bookmarks were saved under `Growtopia2.994-AvatarParity`; no speculative structure types or function renames were applied.

Raw evidence in [evidence/physics](evidence/physics/) is address-keyed pseudocode except the assembly and constants captures. The retained old [movement evidence](../evidence/player-movement/) remains the source for input, gravity, acceleration, jump and CheckMove assembly. The constructor evidence used by the avatar agent is [retained constructor evidence](evidence/avatar/windows-construction-reused.json).

## Findings that resolve earlier gaps

1. Constructor `14023cfa4` initializes effective gravity **1000**, acceleration **1200**, maximum horizontal speed **250**, underwater maximum **125**. These are defaults, not immutable world/server configuration.
2. NetMoving constructor `14025564c` starts width/height at **50×50**. Spawn overwrites them through `140255c50` using the received `colrect` dimensions. Do not use 50×50 as the normal spawned collider without checking the spawn packet.
3. Offsets `+18/+1c` (position divided by 6.6/1.3) and `+20/+24` (size divided by those divisors) are **integrity mirrors**, not camera scaling or collision insets. Validators `14025491c/1402548b4` compare them with tolerance 0.1; `140255c84` returns the full rectangle `[x,y,x+w,y+h]`.
4. Ground support is checked in `140242268` **before** the local controller's gravity/acceleration. It is not established by CheckMove's collision callbacks.
5. Special contacts modify velocities in a separate preflight pass. The per-pixel movement callbacks merely accept/reject candidate movement.
6. The previously uncertain preflight clamps are confirmed in Windows assembly: x **[-32,+32]**, y **[-32,+1]**, applied to predicted displacement `(velocity + externalContribution)*dt`. These do not clamp the subsequent actual collision displacement.

## Windows layout used by the controller

All offsets are relative to the avatar unless marked controller or tile. Encoded scalars occupy 16 bytes: effective value is `s[0] - 0.5*s[3]`; writes also maintain `s[2]=value+s[3]`. Directly sampling only the first float is invalid.

| Offset | Established role | Evidence |
|---|---|---|
| +08,+0c | World x/y in pixels; positive y downward | CheckMove, jump, packet builder |
| +10,+14 | Collision width/height, floats | 140255c50,140255c84 |
| +18,+1c; +20,+24 | Position and size integrity mirrors | 140254880,14025491c,1402548b4 |
| +130 | Enables collision query wrapper | 140255e28 |
| +131 | Facing-left boolean | controller, sender, bounce |
| +134,+138 | Subpixel displacement remainders | CheckMove |
| +174 | Jump counter cleared on support, incremented by ordinary jump | 140242268,140244ee0 |
| +180 | Tracks maximum observed +174 at support | 140242268 |
| +184 | Supported/standing boolean | grounded getter140253c68, support check |
| +185 | Slippery/rebound-related state, not a generic hurt flag | support sets from item category0x1d/item0x15e2/equipment; acceleration and wall reflection |
| +186 | Support item category0x80 modifier | support, speed*0.6, jump*0.6 |
| +187,+188,+189 | Per-update equipment action/visual flags | gravity resets, equipment sets, packet receiver |
| +18c,+19c | Encoded vx,vy | integration and packets |
| +1ac | Gravity processed marker | controller and gravity |
| +1ad,+1d8 | Pending jump request, held jump | 14024294c,14024bcd8 |
| +1c0,+1c8,+1d0 | Controller, receiver, sender pointers | update and attachment routines |
| +1d9 | Hurt/bounce control modifier; cleared by landing | 14024465c,140242268, gravity/acceleration |
| +1dc | Accumulated outgoing action flags | jump, gliding, sender |
| +1e0 | Movement mode; 0 normal, 1 skips major integration | controller/update; other modes not fully named |
| +1e4 | Identity/filter supplied to collision permissions | query callers; avatar report names identity |
| +1e8 | One support-loss opportunity for jump eligibility | support check sets; ProcessJumpKey always clears |
| +230,+234 | State bitfields; individual tested bits below | controller/physics |
| +248 | Movement bypass/vertical-control gate | update/support, exact semantic unresolved |
| +249 | Underwater state | gravity, acceleration, jump, tile flag correspondence |
| +250,+260,+270 | Encoded gravity, acceleration, maximum run speed | constructor and integrations |
| +280 | Underwater speed cap (plain float; constructor125) | acceleration |
| +284 | Extra jump eligibility, consumed by aerial jump; support restores when +230 bit1 | support/jump |
| +1c00,+1c04 | Elastic-bounce gravity modifier enable/strength | vertical contact, gravity |
| +1604 | Earlier fall-speed value used for elastic impulse | vertical contact; producer still unresolved here |
| +1724 | Effective horizontal speed cap after environment modifiers | acceleration |

Collision record offsets, verified from CheckMove assembly: `+00` tile pointer, `+10` positive-direction byte, `+14` candidate integer x, `+18` candidate integer y. The record has zeroed leading 16 bytes before tile assignment; do not infer a complete public struct beyond accessed fields.

Tile fields used here: `+04` foreground ID, `+06` background ID, `+08` flags, `+0a/+0b` tile coordinates, `+12` collision-enabled byte, `+14` runtime collision classification, `+1c` float tile y, `+28` extra pointer. **Item category** at item-record `+04`, **item collision type** at `+6c`, and **tile collision classification** at tile `+14` are different fields.

## Input through one ordinary local frame

The following is the supported order within `14023e024`, not a guessed generic game loop. Upstream OS-to-arcade binding, event repeat/coalescing and the global tick producer still require further tracing.

1. Input callback `140254c28` handles arcade IDs: `0x7a126` left, `0x7a127` right, `0x7a124` and `0x7a158` jump. Pressing jump sets both held and pending; releasing clears both. Left/right update the direction state and controller timestamps at `+18/+1c`. The callback gates input when the controlled avatar's `+1bdc` is nonnegative or the separate game-logic disabled condition is active.
2. Avatar update skips entirely for `+4c`. Before the local/remote branch, `14024b4bc` refreshes the center tile (`+1bc8`) and underwater byte (`+249`) from tile flag10. For a local avatar (receiver pointer null), pre-controller logic updates timers and runs integrity/environment checks. `140242268` checks ground support unless mode1. Other pre-controller routines include `140251994`, an intermittently scheduled item-check chain, whose full effects are not normalized here.
3. Controller virtual update `140254e7c` reads directions, suppresses all for the `+1bdc` gate, and computes signed acceleration only in mode0 with `+230 bit11` clear. Reverse control is `+234 bit11`. Left is processed before right: simultaneous keys cancel acceleration but the right branch wins the facing assignment. Stale keys are cleared when unsigned elapsed/1000 is at least16; equipment/appearance ID `0x10a4` bypasses timeout and forces a direction according to facing. This is tick-based static evidence, not proof of OS key behavior.
4. If mode is not1: clear physics marker; run **gravity first**, then **horizontal acceleration**. Punch state processing follows in the controller.
5. Build collision rectangle, classify center tile, and calculate an additional motion contribution with `1402543e0` from the world-owned collection at `+24c8`. This contribution is separate from stored velocity; its full feature semantics remain unresolved.
6. For mode0 and `+230 bit11` clear: copy vx/vy to mutable locals; call special-contact preflight with clamped predicted displacements; write modified velocities back; run center tile effects `140248b8c`; process pending jump `14024bcd8`; then item overlap/pickup processing `14024f6d0`.
7. For mode not1 and `+230 bit0` clear: CheckMove with **unclamped** `(vx+externalX)*dt,(vy+externalY)*dt`, x axis before y. A special external-upward-motion/collision case zeroes descending vy afterward. With bit0 set, a separate movement bypass branch directly integrates some axes; its full privilege/state semantic is not assigned here.
8. Post-move tile processing `1402508f8`, common state/visual processing `14024f870`, renderer updates `1400a9a98/1400aada0`, sender `14023cab0`, bookkeeping `140254868`, and local position-mirror refresh `140254880`.

A normal accepted jump happens **after gravity and contact preflight**, so it replaces vy with -450 before actual displacement that same frame. A landed avatar can have movement blocked at the floor on one update and acquire its supported state at the next support-check phase. Do not add an invented universal "collision => vy=0 and grounded=true" response.

## Timing, defaults and integration

`140007814` reads the application integer at `+308`; physics divides this delta by the encoded 1000 scalar. The unit is milliseconds by the conversion and corresponding named Android GetDeltaTick path. Therefore position is world pixels, velocity pixels/second and acceleration pixels/second². The 32px tile scale is explicit throughout collision and world bounds. No fixed simulation frequency, accumulator policy, maximum dt or substep timing has been proven in this scope.

| Quantity | Default | Provenance |
|---|---:|---|
| Avatar gravity | 1000 | constructor14023cfa4, encoded+250 |
| Horizontal acceleration | 1200 | constructor, encoded+260 |
| Maximum horizontal speed | 250 | constructor, encoded+270 |
| Underwater speed cap | 125 | constructor plain+280 |
| Jump impulse | -450 | global14040b818 literal140361890 |
| Released-upward-jump extra gravity | 5000 | global14040b7c8 literal1403380f0 |
| Terminal fall speed | 400 | global14040b7b8 literal1403380ac |
| Drag | 1200 | global14040b808 literal140352280 |
| Reduced jump multiplier | 0.6 | OnJump branch literal |
| Hurt control multiplier | float32≈0.15 | global14040b828 |
| Parasol/glide gravity factor | float32≈0.3 | global14040b888 |
| Water gravity and falling cap factor | float32≈0.3 | global14040b898 |
| Mars/world modifier | 0.75 | global14040b8a8 |
| Hurt horizontal minimum magnitude | 300 | global14040b838, literal14032b214 |
| Hurt vertical impulse magnitude | 800 | global14040b848, literal1403380c8 |
| Spring-like vertical impulse magnitude | 800 | global14040b858, same literal |
| Radial-bounce magnitude | 500 | global14040b868, literal140322914 |
| Conveyor branch scalars | 1000 and100 | globals14040b7d8/7e8 |
| Bit0 movement-cap override | 330 | global14040b8c8, literal14033808c |

Additional byte reads are in `windows-additional-constants.json`; initializer-to-global mappings come from the prior `windows-initializer-bytes.json`. Constants are initialized through encoded scalar setup, so zero-filled static globals do not mean zero gravity.

Normal dry gravity: if supported, zero positive vy and return when gravity is positive. Otherwise start with player gravity; while rising with jump released add5000. While held/not rising and `+1d9` is set, add `(1-0.15)*5000`. Apply equipment/world/water modifiers in the order below, integrate `vy += g*dt`, cap downward speed, and cap upward magnitude only for negative effective gravity.

Horizontal acceleration: multiply requested acceleration by0.15 for `+185 && vy<=0`, and again for `+1d9`. Derive effective cap from player max, underwater cap, `+186 *0.6`, center-tile flag11 with no background `*0.5`, or bit0 override330. Store at `+1724`. Integrate only when moving toward the requested sign's cap, then clamp. If already at/beyond that sign's cap, set acceleration to zero; absent `+185/+1d9`, approach vx toward zero by `1200*dt`. Thus the exact-cap branch can apply drag even while a direction remains held. Preserve it for testing; do not silently replace it with an ideal constant-speed model. After drag, center item category0x3c applies a directional conveyor-style velocity rule using the1000/100 scalars and cap. Full item-name mapping remains unresolved.

Encoded arithmetic entails float rounding/cancellation not present in a plain-float rewrite. Exact numerical reproduction should be judged against traces, particularly cap equality.

## Grounding, jumping and special contacts

Support check `140242268` operates when vy>=0. It asks `140255e28 -> 14029fb48` about the full avatar rectangle displaced **down one pixel**; query is enabled by `+130`. The query filters permissions through `14028e780`, ignores type7 for this call, and treats type2 as a **one-pixel-high top strip**. Type2 support additionally requires integer avatar y plus integer height to equal float tileTop; normal collision mode floors y on success.

On no support, prior supported=true sets `+1e8=1`, then support is cleared. ProcessJumpKey clears `+1e8` even if there was no request. This establishes a single **processed update opportunity** after support loss on this path, not an assumed millisecond coyote-time constant. On success support=true, `+1d9=0`, jump count=0, category0x80 sets `+186`; state bit1 grants `+284`. Surface/equipment logic sets `+185`, including category0x1d or item0x15e2, a clothing pair0x1cf0/0x1cf2 or item0x20b6, with shoe exclusion0x152a. Do not label all these "hurt".

ProcessJumpKey first requires pending. Direct eligibility is grounded, `+1e8`, `+284`, or `+230 bit0`. Otherwise it requires descending vy or `+162f`, plus underwater, center item0x1a5c or active world gravity-jammer flag. The center item0x1f10 is separately tested but does **not** replace every earlier airborne eligibility condition. Eligible water jump adds outgoing0x100000. Active jammer or center0x1a5c/0x1f10 grants extra-jump eligibility before OnJump. Local accepted request adds0x80. Both pending and ledge eligibility are always cleared.

OnJump has a remote branch: it runs audio/visual updates and returns **without applying the local impulse** when receiver pointer exists. Local negative gravity declines the ordinary impulse. For local accepted nonnegative-gravity jumps it consumes extra-jump eligibility when airborne, sets equipment visual flags, and assigns -450 or reduced -270. Reduced cases include water, floor items0x13f4 or0x1514 (unless footwear0x152c), support modifier+186 and center item0x1f10. Jammer/center0x1a5c alter jump-count handling. The full gate should be taken from raw140244ee0; it is more than "grounded => jump".

Preflight `140255f80` rounds prediction plus stored remainder with floor(value+0.5), queries nonempty/flag12 tiles at predicted horizontal position, calls vtable+40 (`140243f2c`) until false, processes two world-owned effect collections, then queries predicted vertical position and calls vtable+48 (`1402442fc`) until false. If rounded vertical prediction is0 and the grounded getter returns true, it probes downward1. These callbacks receive mutable velocity pointers, not final position.

Ordinary horizontal contact uses permission/collision filtering; type5 lets through rightward motion for flag5clear and leftward for flag5set. Blocking contact sets vx=0 normally; +185 gives vx*=-0.7, +1d9 gives vx*=-0.01. Special wall-grip conditions can zero both components and set grounded.

Vertical special contact distinguishes item categories and flags: category6/death-like path calls140247398; hurt categories0x10/0x19, tileflag12 and enabled categories0x7e/0x46 call14024465c; category0x18 uses radial bounce140250794. Categories7/0x6c or enabled item0xdaa bounce when gravity positive, descending/nonascending, and avatar bottom is not already below tile top. Base vy=-800, clear grounded; category0x6c computes strength `(+1604 /400)^2`, multiplies impulse by `1.5*strength`, requires at least531.25 upward magnitude, and with jump held clamps upward to -10000. Gravity later decays its stored strength by0.5625 while rising and multiplies gravity by `1-oldStrength`. Runtime and source-of+1604 remain necessary to establish complete elastic behavior.

Hurt vertical response normally assigns -800 when descending, negates vy when rising, or -800*0.0625 for nonpositive gravity; gives horizontal magnitude at least300 in current/facing direction; sets+1d9 and clears grounded. These are category rules, not item-name guesses.

## Per-pixel collision and filtering

CheckMove `14025572c` must be read with its assembly: Ghidra's current pseudocode removes real vector/callback branches as unreachable.

For each axis add remainder; compute `steps=floor(sum+0.5)`, retain `remainder=sum-steps`. Process all x pixels first, then all y pixels. Candidate positions use integer conversions in the collision record and float rectangles in the tile query. Reject negative bounds or candidate+size beyond mapDimension*32. World-bound rejection does not write the same output collision boolean as a blocking tile callback. For each candidate tile, a true callback prevents that pixel and the rest of that axis; otherwise add the signed pixel to position. The precomputed remainder survives collision. This is a discrete sweep, not continuous collision detection.

| Collision classification | Horizontal callback140255d74 | Vertical callback140255db8 |
|---|---|---|
| 2 | pass | upward pass; downward block only if candidateY+int(height)==int(tileTop)+1 |
| 7 | pass | downward pass; upward block |
| 5 | block when positiveDirection equals flag5; otherwise pass | ordinary result, but tile query eligibility matters |
| Other eligible | block | block |

Candidate query14029fd34 checks tile permission/collidability and strict 32×32 overlap; type5 horizontal eligibility additionally depends on direction and flag5. Type7 is excluded when yDirection>=0, included for upward direction. Do not run the callback on all world tiles without this prior filter.

Permission predicate14028e780 is a separate policy layer: disabled byte+12 rejects; types2/7 can be excluded by a query flag; type5 is not generally collidable; type3 uses permission/access and tile flag7; type6 delegates extra-specific access; type4 is inverse flag6, type9 is flag6, type12 checks extra+134>0. Types8/10/11 include inventory/world-switch/team/rank/access-dependent branches. Raw code is retained; those policy dependencies are not fully recovered. A private server's item table is not authority for the client classification.

### Ordinary ceiling contact retains upward velocity (2026-10-10 follow-up)

**Finding, high static confidence:** When an unequipped local avatar jumps into an ordinary solid ceiling, Windows 2.994 blocks the upward **position step** without clearing negative vertical velocity. While jump remains held, normal gravity continues to integrate `vy` (default +1000 pixels/s²). If the avatar walks beyond the ceiling edge before `vy` becomes nonnegative, the remaining upward motion becomes visible again. This explains the "glued to the roof" behavior reported in `BACKLOG.md`; it is collision-constrained motion, not an additional roof-adhesion state. Releasing jump while rising adds +5000 pixels/s² gravity, ending that opportunity much sooner.

Read-only checks against the live Ghidra bridge, project `GrowtopiaReversal-v2.994`, explicitly targeted Windows `Growtopia.exe`:

- `14024294c` sets held jump at avatar `+1d8` and pending jump at `+1ad` on press; release clears both. `140244ee0` supplies the ordinary local jump impulse `vy=-450` (encoded scalar at `+19c..+1a8`).
- `1402418a4` integrates gravity into encoded `vy` without relying on ceiling contact. Its ordinary upward path adds the extra gravity when jump is released; support handling at `140242268` runs when `vy>=0` and concerns the **floor** probe, not a roof hit.
- `140255f80` calls the avatar's special vertical-contact virtual slot `+0x48`, which the Windows vtable at `1403615c0` resolves to `1402442fc`. The ordinary tile path returns without altering the mutable vertical velocity. Special hazard/bounce tile categories can alter it independently and must remain separate.
- `14025572c` performs its pixel sweep **X before Y**. The upward tile callback is invoked at `140255b62` through vtable slot `+0x58`, resolving to `140255db8`. When it reports a blocking tile, instruction `140255b67` branches to `140255bd8`, sets the vertical collision output flag, and exits the Y sweep. The assembly contains no `vy=0` assignment on that ordinary blocking path; remaining upward displacement is discarded for this step only. Ghidra's pseudocode omits this callback branch, so the disassembly is essential evidence.

**Reconstruction mismatch:** `title-client/src/avatar.rs`, in `Player::step()` near the `prediction` preflight (`self.velocity[axis] = 0.` for any blocking predicted axis), erases `vy` before `self.sweep()`. For a ceiling, the broad predicted-displacement check can also cancel movement before the avatar reaches the roof. Keep ordinary geometric blocking in the per-pixel sweep without cancelling upward velocity; reserve preflight velocity changes for the confirmed special-contact effects. Do not simply remove all preflight effects, since horizontal wall responses and special tiles have distinct native rules.

**Acceptance scenario:** Jump from a known floor under a low, ordinary solid ceiling while holding jump; capture position, decoded `vy`, subpixel remainder, input, delta time and collision flags at each frame. Verify the avatar stops rising spatially but retains `vy<0`, then moves up again when walking sideways out from under the roof before the normal apex. Repeat with early jump release, different roof-edge alignments and 30/60/120 Hz. These are proposed checks, **not original-client runtime observations**. No gameplay source or Ghidra annotations were changed during this research follow-up.

## Equipment, water and world ordering

Gravity clears+187..189 first. The positive-gravity path applies released-jump/hurt acceleration, then elastic-bounce attenuation, then held-jump gliding/parasol predicates. Gliding requires falling, held jump, dry state and +230 bit16clear; listed clothing IDs across+33c..34c or +234 bit18 produce factor0.3. Multiple qualifying clothing branches guard against applying that factor twice, while setting packet0x40000/0x80000 and visual flags. The raw predicate lists remain in old `windows-physics.json`; item names were not inferred from modern items.dat.

Next, active gravity jammer or center0x1a5c gives gravity*0.75*0.5; otherwise weather/type query result7 gives*0.75. Water or center0x1f10 then gives gravity*0.3 and cap400*0.3=120. Water+162f zeroes both; buoyancy equipment IDs0x682/0x684/0x18b0/0x1d5c changes gravity to -12 normally, or -320 while descending, reducing vy to at most40. These literal results derive from400, not the current player gravity. Finally integrate and clamp. Runtime configuration may change the encoded globals; the values here describe initializer defaults.

Early environment update14024b4bc samples the rectangle center, updates +1bc8, then derives underwater state from tile flag10 before the controller runs. Missing center tile clears water. Entry records tick at+14c and may set+162f for matching equipment; elapsed time beyond encoded3000 clears+162f except the explicit equipped checks0x1b54/0x1d5e/0x1d6a. Grounded or +1627 also clears it. This links the gravity/jump water gate to actual tile state instead of an assumed server flag. Raw evidence is in windows-environment-animation.json.

Center effects140248b8c and post-effects1402508f8 are retained in full but only partially interpreted. They include tile timers, hazards, equipment-triggered interactions and UI effects. The complete environmental matrix is not closed by the core movement formulas.

## Confidence, remaining gaps and required scenarios

**Answered statically:** Windows defaults, key-to-controller handoff, local update call order, encoded fields, units conversion, preflight clamps, support probe, ledge-request lifetime on normal path, simple acceleration/gravity/jump, pixel sweep and basic directional callbacks.

**Partially answered:** item collision policies, equipment modifiers, center effects, mode/flag meanings, incoming server configuration, tile-pair ordering when multiple contacts overlap, external-motion collection, gravity inversion and elastic bounce. Large retained decompilations are evidence, not a claim that every branch has been understood.

**Unresolved before implementation parity claims:** OS input/repeat and focus timing; tick source/clamping and frame cadence; spawn colrect variation across server/entity cases (there is no established universal spawned collider; the server supplies it, and fixture measurements belong in the validation report); setter chain for server physics and changes to encoded globals; full special-tile ID/category semantics; which current decompiler omissions hide further branch behavior; local authoritative corrections versus remote playback (see integration report); stable runtime traces.

Required controlled scenarios, capturing decoded vx/vy, position, remainders, delta, input, support, pending, modifiers and packet flags:

- Fresh spawn over floor and in air; record actual colrect/defaults before/after server state.
- 30/60/120Hz walking, release, reversal, both directions, key held beyond16s; inspect exact-cap drag oscillation.
- Held and tapped jump, release while rising, ceiling contact, landing, ledge jump requested in successive updates, jump release before processing.
- Flat wall, floor, ceiling, corners, world bounds, fractional starting positions; verify ordinary ceiling velocity and next-frame grounding rather than assuming velocity cancellation.
- Type2 platform from below/above/side; type7 from both vertical directions; type5 both flag orientations; permissions/doors with allowed and denied identities.
- Water enter/exit, dry item0x1f10, jammer, weather7, slippery/category0x80 floor, conveyor both orientations.
- One modifier at a time, then glide+world+water combinations; hurt reflection, spring/category0x6c at varied fall speed, wall grip and radial bounce.
- Remote movement/action replay, packet gaps and correction while airborne, linked to camera/animation observations.

Only run the prescribed patched Windows reference, with a separate fixture and at most one reference process. Blocking breakpoints can establish state transitions but distort timing; compare non-breaking samples or traces for cadence claims. No test results are implied by this scenario list.
