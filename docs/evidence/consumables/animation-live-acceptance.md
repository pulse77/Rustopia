# Native consumable particle checks

2026-10-17. Positive read-only samples now corroborate the implemented common
consumable feedback. This report analyzes279 complete JSONL records from
`native-particles-repeat.jsonl` (12:19:43.762615 through12:20:29.912710UTC),
including278 changed-state samples. The sampler may remain open after its
last change; this is a bounded complete-record analysis, not its duration.
`analyze-native-particles.py` reproduces the checks and writes
`animation-live-numeric-checks.json`.

Process identity is retained in the capture: PID24720, approved patched2.994
reference path, current module base7ff62aeb0000, static base140000000. The
recovered pointer chain is described in `animation-live-layout.md`. This
capture follows refreshed live pointers: game90e28f0, renderer90a9620,
system90a96e8, pool ea6f018,512 records of64 bytes. The renderer and pool have
changed from the earlier idle captures. Earlier empty observations therefore
cannot establish use-time behavior of this current scene.

## Observed and checked

| Property | Native observation | Comparison |
| --- | --- | --- |
| Spray228 effect | Three separate type1 births at12:20:12.845783,13.252621,13.649162UTC; each exactly one puff at(2000,784), tile(62,24) center | Matches single center emission, with no ordinary held-build jitter cloud |
| Puff state |86 observations; velocity(0,0), scale1, lifetime first observed0.483s after one17ms update, last0.007s | Consistent with recovered0.5s lifetime |
| Puff animation | All86 source columns exactly `8-trunc(remaining*16)`;83 consecutive angle comparisons match360deg/s within0.00000656degrees | Matches implemented lifecycle |
| Water822 effect | Six births between12:20:26.278474 and28.933175UTC; each adds exactly10 type35 particles | Matches effect36 expansion; up to30 live droplets are overlapping bursts, not30 particles per use |
| Water lifetime | Each birth first observed at0.983s after one17ms update; live values reach0.001999s before removal | Consistent with recovered1s lifetime |
| Water initial speed |3220 observations give59.999797..60.000049px/s after removing gravity accumulated since birth | Matches60px/s |
| Water gravity |3160 consecutive updates give119.999572..120.000376px/s² | Matches120px/s² |
| Water horizontal integration | `next_x-old_x-vx*dt` absolute error at most0.0001764px | Matches velocity integration before gravity update |
| Water rotation |3220 angles match atan2(vy,vx) within0.00002481degrees | Matches implemented orientation |
| Water birth offsets | Reversing the first17ms position step gives X/Y jitter within-7.83691..7.47163px of the nearest tile center | Consistent with recovered independent±8px random bounds |
| Pool records | All observed puffs/droplets priority100; water frame0, stored scale0, auxiliary0 | Matches native allocation/child parameters |

Gravity uses `dt=old_remaining-new_remaining`; initial velocity is reconstructed
as `(vx,vy-120*(1-remaining))`. Birth detection tracks slot and type, treating
a renewed lifetime as a new particle. First samples of every retained burst
are after exactly one17ms native update, allowing their initial position to
be reconstructed without assuming multi-step integration. Counts are changes
in particle identities, not the number of rows repeating those particles.

## Acceptance boundary

These observations establish the native particle types, burst counts,
position centers/ranges, lifetime, velocity/gravity, orientation and puff
frame/scale behavior under the user's performed actions. The user separately
reported spray puffs on empty space, tree growth on trees and water splashes
anywhere; that report is broader than this sampler's particle fields.

No functional implementation discrepancy was found. Native type35 stores
scale0 because effect36 supplies child parameter6=0. The rewrite's internal
Particle.scale remains1 from its pool initializer, but water rendering
explicitly uses remaining lifetime instead, and this field has no effect on
water motion or drawing. This is an internal representation difference,
not a claim of matching native object memory.

The native live records do not contain final source atlas coordinates or
tint. Cell(7,2), lifetime-scaled drawing and lifetime alpha remain supported
by the separately retained Windows renderer assembly, not by these memory
records. Exact rendered pixels, native RNG sequence, sound attenuation,
render suppression byte+1266 and frame-exact scheduling are not established
by this capture. No source change was required following these checks.
