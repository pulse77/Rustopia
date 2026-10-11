# Ordinary movement and wall collision cleanup

2026-10-10. Addresses below are static Windows VAs. This pass used live
Ghidra static analysis and reconstruction tests; original-client movement
recordings remain deferred by the user's earlier direction.

## Reported problem and reproduced failures

Walking near a block could stop early or become stuck against a wall. The old
controller integrated one Bevy rendering-frame delta, capped at 100 ms, and
used the full resulting displacement in its predictive contact query.

A regression harness compiled the **pre-change HEAD avatar source** separately
under `title-client/validation/collision-cleanup/`. With a 20x30 collider at
x=98, y=98, rightward speed 250 and a solid wall beginning at x=128, five
seconds of held-right input at 100 ms/frame left the old controller at x=98:
**10 pixels short of the wall**. Prediction first cancelled speed250; later
updates accelerated from zero to120 and predicted12 pixels, cancelling again
without ever closing the ten-pixel gap. This is an observed reconstruction
failure, not a measured original-client failure.

A second old-source regression placed a right-blocking type5 wall at x=128.
Starting at x=106 and speed200 with a 1/60-second update stopped at x=106.
The native directional sweep permits the two free pixels to x=108.
The old-source harness failed both assertions as expected. Retained generated
output: `title-client/validation/collision-cleanup/before-results.txt`.

## Verified original mechanics

Target confirmed by `get_current_program_info`: `Growtopia.exe`,
`/WindowsGame/Growtopia v2-994/Growtopia.exe`, x86-64 PE, image base140000000,
in the existing `GrowtopiaReversal-v2.994` project. All calls specified the
program explicitly. REA session status reported no open target; behavioral
evidence here came from the existing Ghidra project, not a REA dossier.
Reference executable SHA256:
`924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`.

Raw tool results are retained in [the collision evidence](evidence/collision-cleanup/).

- `14023e024` performs support/controller updates, predictive contacts, jump
  processing, then the actual X/Y movement sweep. Assembly at14023f1ff calls
  `140255f80` with predicted displacement and mutable velocity pointers;
  modified velocity is written back before actual movement. Thus ordinary
  native **predictive wall stopping is real**, not a branch to delete.
- `140255f80` computes floor(predicted displacement + remainder +0.5), then
  queries `14029ff40` using float position and dimensions. The horizontal
  query is performed even when the rounded displacement is zero. Assembly
  confirms float argument loads where the decompiler inferred integers.
- `14029ff40` uses strict rectangle overlap; its 32-pixel padded enumeration
  bounds are not an enlargement of the final collision rectangle.
- `140243f2c` cancels ordinary horizontal velocity when
  `14028e780(..., excludePlatforms=1)` accepts the tile. Slippery/hurt and
  equipment wall-grip branches are separate, still unsupported in the rewrite.
- `14028e780` rejects classifications2,7 and5 for that contact predicate.
  Type5 enters the **actual sweep** through `14029fd34`'s separate directional
  eligibility clause. It must not stop predictive movement or provide floor
  support. The rewrite previously conflated these queries.
- `14025572c` adds each axis remainder, uses floor(sum+0.5), preserves the
  precomputed remainder even on collision, and processes all X pixels before
  Y. It truncates the candidate to an integer for **world bounds**, but uses
  float candidate positions/sizes for tile overlap. The rewrite had used a
  float candidate for bounds instead.
- `140255d74/140255db8` preserve the previously recovered platform and
  upward-only rules. An ordinary roof blocks position without clearing vy.
  No generic wall/floor/ceiling velocity cancellation was added to the sweep.
- `140007814` merely reads the native delta-milliseconds field. This does not
  prove a native fixed tick, a 60-Hz loop, or a native frame-time clamp.

Verified bookmarks were saved under `Growtopia2.994-CollisionCleanup` at
`140255f80` and `14025572c`.

## Implementation and timing distinction

`title-client/src/avatar.rs` now subdivides each finite, capped render delta
into equal local updates no longer than1/60 second. Every substep runs support,
gravity, acceleration/drag, native ordinary horizontal prediction, jump,
X-then-Y pixel movement and animation. A jump press is consumed only on the
first substep; held input applies throughout. Network sending remains once per
outer frame, preserving the existing200ms gate and accumulated action flags.

**Subdivision is an explicit reconstruction timing policy.** It prevents slow
CPU-rendered frames from enlarging the predictive stop zone and trapping the
avatar short of a wall. It is not recovered evidence of a fixed60-Hz original
loop, nor a promise of identical trajectories at every frame rate. Rendering
and camera output remain once per frame; this does not increase display FPS.

Collision queries now distinguish support, ordinary horizontal contact and
per-axis sweep. Directional walls use the verified sweep-only path. Zero-step
horizontal contact is checked, native integer world-bound tests are preserved,
and missing item collision metadata returns an error instead of indexing past
the catalog. Server-provided collider dimensions remain unchanged.

## Verification and remaining limits

Eight avatar tests cover wall approach from both sides at10/30/60/120Hz,
integer and fractional starting positions, five-second approach, two-second
stable contact, reversing away, wall jump/landing, consumed jump presses,
type5 sweep/pass-through/support, normal acceleration/cap/drag, platform
support, ceiling momentum, X-before-Y roof-edge escape and existing packets.
Wall approaches finish within one world pixel of contact; fractional starting
positions remain fractional as in the recovered discrete sweep.

`cargo test --locked`: **80 passed**. `cargo build --release --locked` succeeded.
The release `world-smoke.ps1 -MovementProbe` passed against an isolated copy of
the supplied server: TEST100x60/6000tiles, x1600->1870, apex y672, final y770,
grounded=true. Logs and generated world capture:
`title-client/validation/world-7062184f77734372b7cade6b225c0de5/`.

The first window smoke timed out at45 seconds; a90-second retry established
that this was an outdated smoke assumption, not merely slow rendering. Both
reached TEST and confirmed keyboard movement, then sent only one punch at dirt
(damage6/18) and waited indefinitely for pickup. The smoke-only stage15 in
`runtime.rs` now repeats the ordinary cooldown/request path while that tile
still exists, matching the current multi-hit fixture. Initial logs:
`title-client/validation/network-cec2b8bf51d141b6a3f2e67ed3f8922a/` and
`title-client/validation/network-138c4f7d396d4030b28cdaace69fd633/`.
After repeating punches, the next window run confirmed BREAK and PICKUP but
hit a second stale smoke assertion: it checked the inventory hit regions in
the same update that the network awarded the stack, before draw had rebuilt
the HUD. Stage15 now waits for the actual selectable slot on a subsequent
frame, still bounded by the window smoke timeout. This is a smoke ordering
fix, not a change to inventory or interaction behavior. That failed run is
retained at `title-client/validation/network-b913cf8bfe824a29b1a3e6da13278650/`.

With both smoke fixes, the final release window check passed at the original
45-second timeout: item/media gates, TEST entry, world HUD/options, held keyboard
movement, inventory selection, break/pickup/place, return to selector and rejoin.
Logs: `title-client/validation/network-b09c9f633cd044cdaaa33ca78ac73bcc/`.
`title-client/dist/growtopia-rs.exe` was refreshed from the final release output;
SHA256 `3b1d9d7ffa42bb97acb9685dcb30e571de9faef980aa6821a47d42cfbdb98749`.

Update: ordinary access-door collision3 and VIP collision6 are now implemented
with native denied/owner endpoint checks. See
[access-door evidence](door-collision-research/README.md) for scope and limits.

Full native runtime parity remains unverified. Special contacts, equipment,
water, slipperiness, external motion and access-dependent collision types are
still pending. The ordinary support and permission coverage retains the limits
in [controller research](avatar-parity-research/controller-physics.md).
The supplied original executable/assets and server data were not edited.
