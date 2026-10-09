# Camera, zoom and integration — Windows 2.994

Date: 2026-10-09. Research only. All findings in this report are **static**, unless a separately linked parent runtime report states otherwise. This agent did not launch a reference client or server and did not read live memory. Decompilation does not establish observed parity.

Read alongside [shared index](README.md), [existing movement research](../player-movement-research.md), [world loading](../world-loading-research.md) and the avatar/controller reports in this folder. The reverse-engineer-anything skill and native-artifacts guide were applied; existing Ghidra supplied the actual decompilation. REA session ownership and runtime work belong to the parent. No new REA dossier was obtained.

## Target and evidence

Explicit Windows program `Growtopia.exe`, project `GrowtopiaReversal-v2.994`, path `/WindowsGame/Growtopia v2-994/Growtopia.exe`, x86-64 image base `140000000`. Android `libgrowtopia.so` names guided discovery and matched call structure/formulas; no Android offsets were transferred without Windows inspection. All addresses are static virtual addresses; relocate before runtime use.

Raw results under [evidence/camera](evidence/camera/) preserve warnings and incorrect inferred types. The HTTP read-only xref endpoint was discovered from the configured bridge URL and its `/mcp/schema`; initial/followup/network xref JSON records retain the callers. This pass intentionally leaves uncertain types unnamed.

| Role | Windows | Android discovery | Raw evidence |
|---|---|---|---|
| WorldCamera update | 1402a6c60 | WorldCamera::OnUpdate 00a570b0 | windows-camera.json; android-camera.json |
| World -> screen | 1402a6e80 | WorldToScreen 00a572a0 | same |
| Screen -> world | 1402a6f54 | ScreenToWorld 00a57258 | same |
| Offset, view rectangles | 1402a6c4c, 1402a6fac, 1402a6fe0 | WorldCamera methods | windows-camera.json |
| Local visual center | 140246ed8 | named call from Android camera | windows-integration.json |
| GameLogic update | 1401aba60 | not required for Windows caller proof | windows-order.json |
| Entity update/removal | 1402564e8 | not required | windows-last-1.json |
| WorldRenderer update | 1402a8fac | not required | windows-followup.json |
| Server OnZoomCamera callback | 1401a9168 | 0097a53c | windows-camera.json; android1.json |
| Change existing zoom | 1401a9990 | ModExistingZoom 0098f1e8 | windows-followup.json |
| Best zoom / maximum | 1401ab2e8 / 1401aa934 | 0098f420 / 0098f524 | windows-integration.json; windows-maxzoom-assembly.json; windows-last-0.json |
| Incoming avatar packet entry / receiver | 140243b70 / 14023c47c | not required | windows-last-1.json; windows-order.json |
| Receiver update/interpolation/apply | 14023c1b0 / 14023c680 / 140243228 | not required | windows-integration.json; windows-followup.json |

Constructor `1402a7238` places the camera at renderer +0x78; existing constructor evidence is also retained in `../evidence/world-render-constructors.json`. Camera ctor `1402a6bd0` has WorldCamera RTTI and initializes scale to (1,1). Constructor scale is not final world-entry zoom.

## Recovered camera structure and transforms

All offsets below are relative to the Windows camera object.

| Offset | Type / established use |
|---|---|
| +00 | vtable |
| +08 | owning WorldRenderer pointer |
| +10, +14 | camera world origin x,y |
| +18, +1c | target center x,y |
| +20, +24 | scale x,y (screen units / world pixel) |
| +28, +2c | transform offset x,y, added before scaling |
| +30, +34 | viewport screen extent x,y |
| +38, +3c | viewport world extent, screen extent / scale |

`WorldToScreen` computes each axis as `float(int((world - origin + offset) * scale))`: **truncation toward zero**, not floor or round-to-nearest. `ScreenToWorld` computes `screen/scale + origin - offset`; it mutates its input temporary during division. Exact inversion loses up to a screen pixel because the forward transform quantizes. The view-world rectangle is origin to origin+worldExtent; view-screen rectangle is offset to offset+screenExtent.

These facts separate three units: map tiles (32 world pixels), avatar positions/velocities (world pixels and their time derivatives), and zoomed screen coordinates. Input targeting calls the inverse transform: held-touch processing `1401ba744` calls `1402a6f54` before `1401bb140`.

## Tracking and bounds

`1402a6c60` copies viewport and scale and recomputes world extent each update. When a local avatar exists, it obtains `140246ed8` visual position:

- ordinary result = (avatar.x + avatar.width/2, avatar.y + avatar.height/2);
- when byte avatar+0x165c equals 6, result is avatar floats +0x1654/+0x1658. The semantic name and all writers of this special visual state remain the avatar investigation's responsibility.

Let `V = screenExtent/scale`, `P = visualPosition`, `H = GetScreenSizeYf()`, and `U = float[14040b598] + float[14040b59c]`. Exact recovered centering is:

```text
origin.x = P.x - V.x * 0.5
origin.y = P.y - (V.y * 0.5 - (1 / scale.y) * (H * 0.5 - (U * 0.5 - 32)))
if origin.x < 0: origin.x = 0
if origin.y < 0: origin.y = 0
if origin.x > mapWidth * 32 - V.x: origin.x = mapWidth * 32 - V.x
if origin.y > mapHeight * 32 - V.y: origin.y = mapHeight * 32 - V.y
```

This is a direct assignment, with no velocity, easing or delta-time interpolation inside this camera routine. Apparent smoothness may originate in avatar visual position, zoom interpolation or UI positioning; do not add a generic camera lerp and call it recovered behavior.

The lower clamp occurs **before** the upper clamp. If the visible world extent exceeds the map extent, the final origin can be negative. A conventional clamp with reordered or normalized limits would change this behavior; validate small-map/extreme-zoom cases.

The vertical correction is tied to UI boundaries: `1401b6f2c` obtains InventoryBGMenu position and writes `14040b598`; `14020b614` obtains ConsoleGrab y and writes `14040b59c`. GUI reset `1401de84c` initializes inventory-related state at 0.7*screen height. Exact nested entity-coordinate semantics and animated UI layout need runtime confirmation. Calling both globals “UI heights” would be imprecise: the observed writers use positions.

## Zoom paths

Best zoom `1401ab2e8` chooses 2.0 normally, 1.0 for 320x480 or 480x320, forces 2.0 for diagonal device PPI >300, then 4.0 for screen width >1600, and finally 0.8 for 320x240 or 240x320. Branch order matters. Whether Windows physical/display scaling reports those dimensions/PPI requires observation.

`1401a9990` adds a supplied delta to current GameLogic scale at pointer +0x138, clamps the result, writes both entity scale axes, and stores float `zoomSave` in app VariantDB. Ordinary minimum is half best zoom. Local-avatar flags +0x221/+0x222 permit a special minimum 0.16 (0.1 for 320x240 or portrait equivalent); their authority/role semantics are not established here. Maximum is **8.8**. The decompiler mis-infers `1401aa934` as returning an integer PRNG residue; assembly proves `MOVSS XMM0,[14034c7e0]` before return, and bytes `cd cc 0c 41` decode to float32 8.8. This is an explicit assembly correction, not an Android assumption.

Immediate=true sets scale directly. Otherwise it calls ScaleEntity `140029b60` with duration 400 and trailing arguments 1,2. Exact easing type is not yet recovered; do not label it linear.

Server callback `OnZoomCamera` is registered in `1401a33a4` to `1401a9168`. Callback argument 0 is a float scale and argument 1 an integer duration (after callback-name removal). Scale sentinel 10000 selects best zoom; if rememberZoom is enabled and nonzero zoomSave exists, saved zoom is substituted with a half-best lower bound. It also raises an existing too-small scale to half-best before scaling, then calls ScaleEntity with supplied duration and trailing 1,1. **This callback does not show the same universal target clamp as ModExistingZoom**; do not apply the manual-zoom limit indiscriminately.

Input paths: `1401bb0c0` handles message value 0x2e, tests a gating helper, reads a signed amount and invokes `1401bc4b4` with magnitude 0.1 and sign. That helper scales the delta by current zoom, so the accepted event changes zoom by +/-10% before clamping. The platform mapping of 0x2e to wheel input needs completion before naming it conclusively. Held flags at input component +0xfc/+0xfd in `1401ba744` scale app float +0x30c by 0.05 and feed the same proportional helper; the units of +0x30c and key-binding writers remain unresolved. `1401ad9ac` scales another input float by current scale*3 then applies immediate zoom.

## End-to-end update integration

Windows `1401aba60` establishes a consequential order:

1. Update scheduled work through `1402986fc`.
2. Drain ENet events `1401c5778`, which may synchronously load a world, spawn/remove avatars, or receive state/callbacks.
3. If renderer/world exists, call entity manager `1402564e8` at GameLogic+0x148.
4. Entity manager iterates its ordered list: avatars not marked at +0x4c receive virtual +0x20 update. It then makes a second removal pass, deletes net-ID map entries and destroys marked entities.
5. If integrity gate global `14040b384` is zero, copy scale from GameLogic+0x138 and extent from +0x140 and call renderer `1402a8fac`.
6. Renderer immediately calls embedded camera update, before its background/particle/environment updates. Thus ordinary camera tracking uses the avatar position **after** this entity-update pass.

Avatar agent maps virtual avatar update to `14023e024`; physics report supplies its internal normal local order. The outgoing sender runs within avatar update, before camera update. Camera and network position must not be conflated: camera targets a center/visual position; packet positions encode avatar top-left position rounded to nearest pixel.

App/global input-signal scheduling relative to this GameLogic callback, ScaleEntity interpolation scheduling, and actual draw callback ordering remain unresolved. The proven sequence above is within one GameLogic invocation, not a claim about every event in the main loop.

## Remote receiver versus local correction

Receiver constructor `14023c09c` initializes a Windows object with:
- +08 avatar pointer;
- +10 latest received 56-byte state;
- +48 current sampled/interpolated 56-byte state;
- +80 interpolation start 56-byte state;
- +b8 interpolation start tick;
- +bc consumed/update marker;
- +c0 most recent receive tick.

Avatar entry `140243b70` forwards only if avatar+0x1c8 (receiver pointer) is nonnull. Thus ordinary subtype-0 packet receive is **not evidence for local-player authoritative correction** when local avatar lacks a receiver.

`14023c47c` stamps receive time, requires state subtype 0, copies latest state, starts interpolation at current tick, and resets +bc. If packet flags bit2 (0x4) is clear, it builds the start state from the current avatar via `1402430c0`, then takes received flags/action coordinates. If bit2 is set it copies latest to start and directly writes received avatar x/y.

At the start of avatar update, `14023c1b0` samples:
```text
alpha = (app.tick - receiver.startTick) / 200
sample = interpolate(start, latest, alpha)
apply(sample, latest)
clear transient flags from start and latest with mask 0xfbfe083b
receiver.marker = 1
```
`14023c680` computes endpoint positional distance via vector length helper. When distance >100 world pixels or alpha >1.2, it copies latest into start, resets start tick and returns latest. Otherwise positions use `a - (a-b)*alpha` from `14008c4c4`; alpha is **not clamped to 1**, permitting short extrapolation until 1.2. Other fields are a deliberate mix: flags/action fields mostly start, vx latest and vy start in the returned pseudocode. Preserve this asymmetry and validate it; do not replace with uniform vector interpolation. If endpoints are exactly equal, receiver update directly sets avatar position to latest before apply.

Apply `140243228` ordinarily stores sample-position minus avatar-position at avatar+0x1ec/+0x1f0. With latest bit2 it directly writes latest position. If packet age from `14023c658` is < encoded1000, it writes decoded velocities and facing/grounded/motion bits. It also executes action callbacks, including jump bit7, separately from position handling, and bit8 has an additional direct-position branch. The complete action bit taxonomy remains unproved. Exact remote movement consumption of correction displacement is covered by the avatar/physics report.

Coordinated avatar-agent recovery separately establishes `OnSetPos 140243b90` (avatar evidence `windows-correction-manager.json`): direct vec2 copy to avatar +8/+c; zero both encoded velocities; refresh +0x304 from current tile's u16+0xc or -2; clear +0x185/+0x186 and +0x1d9; set visual state +0x165c to2; force sender +0x8c when present; run local integrity/controller reset `140254880` when receiver is absent. It does **not visibly clear fractional remainders +0x134/+0x138**, jump-held/pending or grounded in the callback. There is no explicit camera-snap call there; the subsequent camera update follows the newly assigned position. Audit helper effects and runtime ordering before expanding this to a complete correction contract.

Coordinator follow-up: [overview](overview.md) and [Windows reconciliation evidence](evidence/integration/windows-remote-consumption.json) now close part of the displacement-consumption gap. Receiver sampling occurs at avatar-update entry. Remote offscreen/low-threshold motion adds displacement directly; the overlapping enabled path resets fractional remainders, then uses either direct bit0 movement or collision filtering of the received displacement. This is static recovery, not remote-runtime acceptance. Explicit local OnSetPos is separately traced in the avatar report.

## Spawn integration and unresolved boundaries

Reuse Windows map subtype4 and `OnSpawn 1401ac03c` evidence rather than inventing a new protocol. World data constructs/prepares the renderer and deserializes map before a spawn can succeed. The spawn handler requires existing world, uses posXY directly as world pixels, creates an avatar/controller or receiver, registers it by netID, and assigns local pointer GameLogic+0x180 for type local (avatar report owns detailed fields/order). Next GameLogic entity update integrates it, then camera sees the new local visual center. A remote spawn does not become the camera target through this ordinary path.

Map arrival, callback order, whether spawn and first motion occur in the same ENet drain, server zoom arrival order, and first-frame visible scale are runtime questions. Static code does not prove the supplied fixture's exact live schedule.

## Coverage and validation before implementation

**Strong static coverage:** camera layout, center/viewport formula, UI dependency, bounds order, forward/inverse transforms, outer network/entity/camera ordering, manual/server zoom distinction, receiver state buffers and interpolation thresholds.

**Partial:** zoom input mapping and timing, visual-state6 target, transient receiver actions, current-sample velocity asymmetry, receiver correction consumption, local correction policy, ScaleEntity easing and scheduling, renderer draw order, no-local-player camera state.

**Unresolved:** actual PPI/scaling reported by Windows, all role-related zoom flags, exact first-spawn/respawn/warp camera behavior, world smaller than viewport, whether parental runtime can reach a playable fixture, and observed parity.

Required controlled runtime scenarios:
1. At ordinary floor movement and jump, sample avatar position/visual state and camera 0x40 bytes each frame. Verify camera uses post-collision position and quantized screen projection.
2. Resize and vary zoom at center and every edge; include world smaller than viewport. Preserve sequential clamp behavior.
3. Drag/open/close console and inventory while stationary and moving; correlate globals14040b598/59c to camera y.
4. Exercise accepted zoom events, held controls, sentinel10000, rememberZoom on/off, different resolutions and both immediate/animated paths. Record actual ScaleEntity easing.
5. Spawn remote actor; inject positions at <=100 and >100px separation, delays just below/above200 and240ticks and packet age1000. Check extrapolation, mixed velocities, once-only jump/action events and bit2/bit8 warps.
6. Apply local position correction independently of remote subtype0; trace registered callback, velocity/fractional-remainder clearing, animation and camera result.
7. Join, remove local/remote actor, respawn and change world; confirm pointer/list lifetimes, first camera update and zoom order.

Use only prescribed patched reference executable and one reference instance, with isolated private fixture and sanitized traces. These scenarios are a verification gate, not completed runtime observations by this agent.
