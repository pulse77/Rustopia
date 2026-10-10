# First playable avatar/controller slice

Implementation date: 2026-10-10. The user explicitly asked to implement from the recovered evidence and defer direct native measurements/recordings to a later date. The earlier debugger blocker is not an implementation prerequisite. No original client is launched for this slice.

Avatar visual follow-up: [limbs and animation recovery](avatar-rendering-research/README.md) replaces the provisional head-cell walking and feet-alpha anchor described below with recovered separate limbs, facial layers, ordinary pose updates and shadow composition. The earlier visual approximations are historical; full equipment/special-pose parity remains incomplete.

Other-player follow-up: [remote players](remote-players.md) adds name/visibility callbacks,
correction and reused-ID lifetime protections, and multiplayer packet/render fixtures.
It also records the supplied server's missing multiplayer broadcasts.

Wall-collision follow-up: [collision cleanup](collision-cleanup.md) reproduces
and fixes slow-frame wall stalling, distinguishes predictive contact from
directional sweep rules, and retains exact Windows rounding/bounds evidence.
Local simulation now subdivides rendering frames into updates no longer than
1/60 second; this is a reconstruction timing policy, not recovered native cadence.

## Scope and provenance

The existing Rust/Bevy client now owns local and remote player state rather than using only a spawn coordinate. `title-client/src/avatar.rs` supplies checked spawn geometry/identity, movement state, ordinary local controller, pixel collision sweep, sender and camera transforms. Session dispatch connects this to the existing world reader and private ENet connection. Rendering continues through the existing CPU canvas presented by Bevy, using the original `player_head.rttex` and `player_face.rttex` assets; no generated artwork or proprietary assets are included in source.

Source-to-binary references remain in [avatar state](avatar-parity-research/avatar-state.md), [controller/physics](avatar-parity-research/controller-physics.md), [camera/integration](avatar-parity-research/camera-integration.md), and [input follow-up](avatar-movement-validation/README.md). This is a bounded implementation of the normal branch, not full native parity.

| Implemented operation | Windows evidence |
|---|---|
| Spawn parser, final colrect differences, local/remote distinction | `1401ac03c`, constructors `14023cfa4/14025564c` |
| Input directions and jump state | `140254c28`, `1401fc3ac/1401fc524`, `14024294c` |
| Support before gravity/acceleration, jump afterward | `14023e024`, `140242268`, `140254e7c`, `14024bcd8` |
| Ordinary gravity1000, acceleration1200, cap250, drag1200, jump-450, release gravity+5000, fall cap400 | Constructors and initializer literals retained in research |
| Fractional remainder and x-then-y pixel sweep using floor(sum+0.5) | `14025572c` assembly |
| Solid, one-way platform, directional and flag-gated collision cases | `140255d74/140255db8`, queries `14029fd34/14028e780` |
| Correction zeros velocity and preserves remainder | `140243b90` |
| Remote position interpolation200ms, snap distance100 / alpha1.2 and warp flag4 | `14023c47c/14023c680/140243228` |
| Rounded outgoing position, decoded velocity, facing/standing/jump flags and change suppression | `1402430c0/14023cab0` |
| Direct camera center/UI equation, sequential bounds, truncated screen projection | `1402a6c60/1402a6e80` |
| Manual proportional zoom and normal bounds | `1401a9990/1401bc4b4`, max8.8 assembly |

## User flow

Connect to the explicit private endpoint, select a world and enter. A valid local OnSpawn creates the controlled actor. Hold A/D or Left/Right to walk; press/hold W, Up or Space to jump. Releasing jump while rising increases ordinary gravity and shortens the jump. Use the mouse wheel to zoom. Back returns through the existing world-exit flow. Loss of window focus supplies released input rather than continuing held direction.

Bevy systems are chained as input -> network drain -> movement/animation/state sending -> smoke checks -> draw -> optional save export. Local state packets are queued and flushed on the same movement update. Native whole-loop event timing has not been measured, so this Bevy scheduling is an explicit integration choice based on the recovered causal order.

Global spawn/remove callbacks and per-netID position, freeze and clothing callbacks are dispatched independently. Delayed callbacks retain their target ID. Local subtype0 receive is ignored; explicit OnSetPos performs corrections. Nine clothing IDs and color are retained, but their complete rendering/physics catalog is not implemented. Avatar collections clear on selector/join/leave/disconnect/failure; delayed callbacks are discarded at world boundaries to avoid stale actors being applied to a later world. Immediate Rust removal after network dispatch replaces native mark/sweep because no actor references remain across that boundary in this ownership model.

## Explicit approximations and limits

- Timing uses Bevy's variable frame delta, capped at0.1 seconds and subdivided into local updates no longer than1/60 second as reconstruction policies. It does not reproduce an established native fixed tick or encoded-scalar rounding/cancellation. The sender uses a200ms deadline and forces jump/correction sends; native cadence/immediate branches remain unmeasured. Current transport sends these packets reliably on channel0 through the existing fixture connection.
- The ordinary support/contact/sweep rules are implemented. Water, hurt/reflection, slipperiness, external motion, gravity jammer/weather, conveyors, wall grip, extra jumps, privilege movement, equipment modifiers and the complete permission predicate remain pending. Unsupported collision classifications fail explicitly rather than becoming guessed solids or allowing traversal silently.
- Walking/airborne state and speed-dependent animation phase are present. Base atlas cells are composed from inspected original artwork; exact native cell selection, limb rotation, occlusion, skin/equipment layers and special poses remain approximate or absent. Clothing updates retain state without claiming visual/equipment parity.
- Remote interpolation is connected to incoming packets. Full remote action replay, age handling and camera-visible versus offscreen collision policy are pending; the initial renderer directly displays the interpolated position. Local physics is not run on remote actors.
- The camera follows the local collider center using recovered math with this milestone's actual HUD boundaries (bottom and zero; console/inventory panels are absent). Manual zoom changes immediately rather than using recovered400ms ScaleEntity interpolation. Server OnZoomCamera accepts a scale immediately; duration/easing, rememberZoom and special role/device branches remain pending. Sentinel10000 chooses2.0 until device zoom policy is integrated.
- Duplicate IDs replace prior state and the collection is bounded to256 actors; these are rewrite policies. Geometry/position values are checked and malformed protocol data fail without indexing arbitrary item records. Native auxiliary spawn objects, all mstate/smstate meanings and death/respawn effects remain incomplete.

These distinctions must remain visible in future coverage notes. Compiling and passing Rust/fixture tests establish implementation behavior and limited interoperability, not measured equivalence to the original client.

## Verification and deferred comparisons

Deterministic fixtures cover walking/drag/cap equality, wall sweeps, held versus released jump, landing, one-way support, camera bounds when viewport exceeds world, correction/remainder preservation, packet layout/action gating and remote interpolation. Session tests cover targeted delayed corrections and removal. The existing asset, save, item, media and world tests remain required.

`--movement-probe TEST` performs login/items/media/selector/join, waits for a real local spawn from the copied private fixture, runs scripted walking and held/released jumping, checks displacement/apex/landing, sends movement records and can capture the resulting composed frame. `title-client/scripts/world-smoke.ps1 -MovementProbe` isolates server executable/logs/cache and stops only its owned processes. This is reconstruction-only validation. Original binaries, assets, supplied server data and saves remain separate.

Completed checks on 2026-10-10:

- `cargo test --locked`: 38 passed, zero failures.
- `cargo build --release --locked`: succeeded; generated standalone binary refreshed at `title-client/dist/Growtopia.exe`.
- Packaged release `world-smoke.ps1 -MovementProbe`: TEST decoded as 100x60 / 6000 tiles; local ID1 moved x1600 ->1867, apex y671, final y770, grounded true. Movement packets were sent. Retained local logs/capture: `title-client/validation/world-82099a4099f3459095692fd626a402ee/` (generated, excluded from published source).
- `network-smoke.ps1 -WindowSmoke`: download/cache item and media gates passed. The actual Bevy window reached TEST, a held D keyboard message moved the local actor, then exit/rejoin passed. This exercises Bevy's input/event path, not physical keyboard timing in the original client. Logs: `title-client/validation/network-3f374c11b6b0495cb6a94dccf1cf9b71/`.
- Inspected the release frame: base avatar, name and controls rendered; feet aligned to the fixture floor after accounting for transparent atlas padding. This asset-derived anchor is provisional and does not prove native animation geometry.

Direct original-client measurements/recordings are deferred to a later date by user direction. Retain the [validation matrix](avatar-parity-research/validation.md), particularly physical input delivery, frame timing, corners/ceilings/platform permissions, remote actions/corrections, equipment combinations and exact visual/camera comparisons. Do not restart the debugger or request manual native recordings to gate this implementation.
