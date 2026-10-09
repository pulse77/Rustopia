# End-to-end avatar, movement and camera model

Date: 2026-10-09. This reconciles the three specialist reports. It is a recovered specification with explicit gaps, not gameplay implementation or a declaration of parity. Start with [the index](README.md), then use [avatar state](avatar-state.md), [controller/physics](controller-physics.md), [camera/integration](camera-integration.md), and [coverage/validation](validation.md).

## What is established

Windows has an entity lifecycle and separate components for local control and remote playback. Network events are drained before the entity-update pass. Within an ordinary local avatar update, support/environment checks precede the controller; gravity precedes horizontal acceleration; special contacts precede pending jump and actual collision movement. Render state is refreshed and animation updated afterward, followed by the movement sender. The camera then uses the post-update local visual center.

This order is directly supported by Windows call chains, with assembly checks where decompilation is misleading. OS input delivery relative to the GameLogic callback, the global timestep producer, ScaleEntity scheduling and all draw callback ordering remain open. Runtime polling corroborates selected state and camera values; it cannot resolve instruction-level ordering.

## Interaction graph

Solid arrows below describe recovered calls/state dependencies. Dotted arrows identify scheduling boundaries that still need whole-loop/runtime validation. The graph describes one GameLogic update rather than a newly chosen engine schedule.

```mermaid
flowchart TD
    OS[Windows input and focus: mapping incomplete] -.-> I[Arcade input 140254c28]
    I --> D[Direction state and timestamps]
    I --> J[Held and pending jump]
    NET[ENet drain 1401c5778] --> DISP[Game dispatch / RPC lookup]
    DISP --> SPAWN[OnSpawn 1401ac03c]
    DISP --> REMOVE[OnRemove: mark for later deletion]
    DISP --> EQUIP[Clothing / modifier / action handlers]
    DISP --> CORR[OnSetPos: local or remote explicit correction]
    DISP --> RX[Subtype 0: avatar receiver if present]
    SPAWN --> MAN[Entity list and netID map]
    NET --> MAN
    MAN --> A[Avatar update 14023e024]
    REMOVE --> SWEEP[Removal sweep after entity updates]
    MAN --> SWEEP
    EQUIP --> STATE[Player position, encoded velocities, flags and equipment]
    CORR --> STATE
    RX --> R[Remote sample/interpolation and action replay]
    A --> FIRST{Receiver exists at update entry?}
    FIRST -->|Yes| R
    FIRST -->|No| ENV[Common environment; local support probe]
    R --> ENV
    ENV --> LOCAL{Receiver exists?}
    LOCAL -->|No: local controller| CTRL[Controller 140254e7c]
    D --> CTRL
    J --> CTRL
    CTRL --> G[Gravity then acceleration]
    G --> CONTACT[Special contact preflight: mutable velocity]
    LOCAL -->|Yes: remote actor| RMOVE[Received displacement: direct or collision-filtered]
    R --> STATE
    CONTACT --> JP[Pending jump / tile and pickup effects]
    J --> JP
    JP --> MOVE[Actual CheckMove: x pixels then y pixels]
    RMOVE --> STATE
    RMOVE --> POST
    TILES[World tiles / item classifications / permissions] --> ENV
    TILES --> CONTACT
    TILES --> MOVE
    STATE --> ENV
    STATE --> MOVE
    MOVE --> STATE
    MOVE --> POST[Post-move tile and visual processing]
    POST --> SNAP[Copy avatar into render state 1400a9a98]
    SNAP --> ANIM[Animation / equipment update 1400aada0]
    ANIM --> SEND[Local sender: flags, rounded top-left, decoded velocity]
    SEND --> OUT[Type 4 / subtype 0 outgoing state]
    SWEEP --> RENDER[WorldRenderer update 1402a8fac]
    ANIM --> RENDER
    RENDER --> CAM[Camera update 1402a6c60]
    STATE --> VIS[Local visual center 140246ed8]
    VIS --> CAM
    ZOOM[Manual / server zoom; different limits and durations] --> CAM
    UI[Inventory and console edge positions] --> CAM
    CAM --> TRANS[WorldToScreen / ScreenToWorld]
    TRANS --> DRAW[Layered avatar / labels / world rendering]
    ANIM --> DRAW
```

The remote branch samples its receiver at avatar-update entry, before common environment processing, and bypasses the local-controller path and local support probe. It consumes received displacement rather than locally integrating acceleration/gravity. Some remote displacements use the collision routine, while others apply directly; the common rendering tail does not make these actors locally controlled players. Every mode/action combination still requires the raw routines and validation.

## Shared structures and units

| Quantity | Reconciled Windows meaning | Evidence owner |
|---|---|---|
| Avatar `+8/+c`, `+10/+14` | Pixel top-left and collision width/height | avatar and physics |
| Avatar `+18/+1c`, `+20/+24` | Position/size integrity mirrors divided by 6.6/1.3; not drawing scale or collider insets | physics validators |
| Avatar `+134/+138` | Fractional displacement retained by pixel sweep | physics assembly |
| Avatar `+18c/+19c` | 16-byte encoded vx/vy scalars; decode first minus half fourth float | prior movement, physics |
| Avatar `+184`, `+1ad`, `+1d8` | Supported, pending jump, held jump | physics |
| Avatar `+1c0/+1c8/+1d0` | Controller / remote receiver / local sender | avatar and camera |
| Avatar `+3c8` | Embedded render and animation state | avatar |
| Avatar `+165c` | Render animation byte, also read by visual-position helper | avatar and camera |
| GameLogic `+128/+130/+180` | World / renderer / local avatar pointers | lifecycle and camera |
| Renderer `+78` | Embedded camera object, not a pointer to another allocation | camera constructor |
| Camera `+10/+14`, `+20/+24` | Pixel world origin and screen-units-per-world-pixel scale | camera |
| BaseApp `+308` | Integer delta converted to seconds by division by encoded 1000 | physics |

Map tiles are 32 world pixels. Positive y points down. Normal velocity has pixels/second units and acceleration pixels/second². Camera zoom, visual scale and collision dimensions are separate quantities. NetMoving's constructor 50×50 is overwritten by server `colrect` differences; the observed fixture's 20×30 is one supplied spawn rectangle, not a universal client default.

The first movement report's broad semantic guesses are refined here: avatar `+185` is support/slippery/rebound-related, while `+1d9` is a hurt/bounce control modifier; ground support is established by a pre-controller downward probe, not simply by a blocked collision step. Android names helped identify functions but do not establish Windows layouts or all item meanings.

## One complete ordinary local movement frame

Assume an already spawned, dry, unequipped local actor in normal mode, a normal floor, no disable/privilege/hurt flags, no external motion and a valid direction state. These assumptions select the recovered normal branch; they are not claims about every world or equipment combination.

1. **Receive first.** GameLogic `1401aba60` drains ENet. Any immediately dispatched spawn, clothing update, position correction or removal can change the state used by this frame. Entity manager `1402564e8` skips actors already marked removed and invokes avatar virtual update on the others.
2. **Prepare support and environment.** Avatar `14023e024` updates environment/timers. `140242268` probes the full rectangle one pixel down when descending/nonascending, updates supported/surface state and jump opportunities. Support loss can create `+1e8`; the pending-jump routine clears this opportunity on its next processed invocation, even if no jump was requested. This is not an established duration in milliseconds.
3. **Read the controller.** `140254e7c` takes left/right state, timeout and reverse-control gates. Left is considered before right. Both directions can cancel acceleration while right wins facing assignment. OS key bindings, event timing and focus are a separate input boundary.
4. **Integrate velocity.** Convert `delta_ms/1000`. Run gravity `1402418a4` before acceleration `140240ecc`. Normal constructor values are gravity 1000, acceleration 1200, cap 250, drag 1200. Supported positive gravity clears positive vy and returns. Otherwise rising with jump released adds 5000 to gravity; terminal normal fall speed is 400. Horizontal acceleration clamps toward the selected cap; at the exact cap the acceleration branch can become zero and permit drag in that update. Float encoding and branch equality need measured validation.
5. **Preflight and jump.** Compute external contribution separately from stored velocity. Predicted contact displacement is clamped x[-32,32], y[-32,1] for the special-contact pass; callbacks can zero or reflect velocity, hurt/bounce or apply equipment/tile effects. Process center effects, pending jump and pickup effects. An eligible ordinary local jump replaces vy with -450 after gravity in this frame; release-shortening applies on later gravity calls. The full gate includes more than supported state.
6. **Move and collide.** Actual CheckMove uses the unclamped `(velocity+externalContribution)*dt`. Add each axis's remainder, calculate `floor(sum+0.5)`, retain the fraction, then step all x pixels before y. Tile queries apply permissions/classification before axis callbacks. A blocking result stops that axis, but these callbacks do not universally zero velocity or establish supported state. Do not merge this stage with special-contact responses.
7. **Publish visual/action state.** Post-move effects run, `1400a9a98` snapshots avatar state, then `1400aada0` updates animation and equipment. Common idle/walk/air transitions use supported and velocity state; walking cadence depends on speed and dt. Sprite layering/atlas geometry and special poses remain incomplete.
8. **Send and track.** Local sender `14023cab0` may emit state after animation, subject to deadline/change/forced-action gates. Builder `1402430c0` rounds top-left position with `floor(pos+0.5)`, decodes velocities, consumes pending action flags and resets action coordinates. After all entities update and marked entities are swept, renderer/camera follows the local visual center. Normal center is `(x+w/2,y+h/2)`; camera y also depends on console/inventory positions and viewport/scale. It assigns and clamps directly; there is no recovered camera lerp in that routine.

This is the complete recovered normal causal frame. Whole-loop input scheduling, exact numerical traces at varied cadence and omitted/decompiler-damaged branches still prevent an exact-parity claim.

## One complete spawn flow

1. A joined-world type-4/subtype-4 message prepares the world/renderer and deserializes the network map. Existing world research owns the reader. `OnSpawn` requires a world pointer already present.
2. A subtype-1 VariantList is dispatched to registered `OnSpawn 1401ac03c`. The handler parses its text. Successful required fields include netID, invis, mstate, smstate and colrect under `spawn=avatar`; optional posXY starts at zero if absent. This does not prove every malformed-field case is desirable protocol behavior.
3. Allocate avatar 0x1ca0, run constructor/base initialization, initialize identity/flags/callbacks/render state and auxiliary object. The auxiliary 0x30 object's complete ownership remains unresolved. Constructor initializes encoded velocities to zero and ordinary physics defaults.
4. Local type installs a local controller and sender and assigns GameLogic+180. Other type installs a packet receiver. Register the avatar in ordered entity list and netID map. Apply colrect width/height differences and pixel posXY afterward, refreshing integrity mirrors. The render state initialized earlier is refreshed during update; first-visible-frame effects need observation.
5. In subsequent entity update, support/physics and visual synchronization use this final spawn state; camera update targets the local actor's visual center. Remote spawns receive no ordinary local-camera assignment. Server zoom callbacks and first frame timing can change the visible outcome and must be tested independently.

The actual fixture transmitted map, inventory, then OnSpawn; the patched native client displayed TEST and its local avatar. Polling found controller/sender present, receiver null, dimensions 20×30, and settled top-left (1600,770) after supplied spawn (1600,768). This corroborates that bounded flow. It does not establish authentic item data, malformed spawn behavior, first-frame ordering, remote spawn or general server compatibility.

## Local and remote state ownership

| Behavior | Local actor | Remote actor |
|---|---|---|
| Input and ordinary impulses | Local controller; accepted local jump sets velocity | Receiver playback; OnJump runs visual/audio path without local impulse |
| Movement source | Stored physics state plus separate external contributions | Received displacement, interpolation and action replay; direct or collision-filtered application |
| Subtype-0 receive | Entry does nothing when receiver pointer is null | Receiver buffers/interpolates/apply |
| Explicit position correction | OnSetPos writes x/y, zeros velocities, signals sender | Same registered position handler, without local-only bookkeeping |
| Outbound movement | Sender attached at spawn | No ordinary local sender |
| Camera | Local visual center | Ordinary remote actor does not replace the local target |
| Clothing | Render rebuild plus local inventory/equipment side effects | Render rebuild without local inventory side effects |

Remote interpolation uses a 200-tick interval, snaps for distance >100 pixels or alpha >1.2, and permits short extrapolation because alpha is not clamped at 1. Mixed velocity fields and action masks must be retained rather than replaced with a generic uniform lerp. Explicit OnSetPos is separate: it zeros velocities but does not visibly clear fractional remainders, pending/held jump or supported state, and does not directly call the camera. The next update connects correction to animation/camera.

Coordinator reconciliation of retained Windows `14023e024` adds a concrete remote-consumption rule: after receiver sampling and common environment processing, an actor outside the camera's world rectangle, or with app float `+1320 <0.1`, directly adds `+1ec/+1f0` to position. An overlapping actor with that threshold satisfied clears movement remainders through `140255d5c`, then either applies displacement directly for state bit0, or sends it to `140255704 -> CheckMove`. Assembly `14023fb8a..14023fba4` explicitly loads XMM1/XMM2 from `+1ec/+1f0`, with no dt multiplication at that call. The app float's full meaning is unresolved. This visibility-dependent collision policy and remainder reset need dedicated remote tests; do not apply the local velocity×dt path uniformly to all actors. See [retained reconciliation evidence](evidence/integration/windows-remote-consumption.json).

An integration inference follows from the outer call order: this remote visibility test reads the camera rectangle available during the entity pass, before that pass's later renderer/camera update. Ordinarily it therefore uses the preceding camera-update state; earlier callbacks could change relevant state. This temporal consequence is not independently observed and should be tested while the local camera and remote actor move across the same edge.

## Reconciliation and implementation gate

The three reports agree on shared pointer/layout slices, constructor defaults, network-before-entity ordering and physics-before-animation-before-sender-before-camera. Where semantic labels remain incomplete, this overview preserves raw offsets/categories rather than inventing item names or player modes. The [validation matrix](validation.md) identifies the remaining evidence needed. A future Bevy schedule must reproduce verified causal behavior after the open scheduling/timing questions are closed; the current CPU canvas renderer is not an authoritative model of native gameplay rendering.
