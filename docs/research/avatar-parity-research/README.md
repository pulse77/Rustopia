# Avatar, controller and camera parity research

Research stage opened 2026-10-09. No gameplay implementation belongs to this stage.

Implementation follow-up: [initial playable avatar/controller slice](../avatar-implementation.md), dated 2026-10-10. By user direction, direct movement measurements and recordings are deferred to a later date. The follow-up records fixture tests and explicit approximations separately from this research evidence.

Visual correction follow-up: [avatar limbs and animation](../avatar-rendering-research/README.md) traces the previously unresolved common limb geometry, corrects clothing-cell animation and records the remaining equipped/special-state parity gaps.

## Shared index

| Report | Owner | Scope |
|---|---|---|
| [Avatar and player state](avatar-state.md) | avatar agent | Lifecycle, Windows fields, animation, equipment, network-driven state |
| [Controller and physics](controller-physics.md) | physics agent | Input, integration, jump, collision, constants, modifiers |
| [Camera and integration](camera-integration.md) | camera agent | Tracking, zoom, transforms, world/spawn/correction integration |
| [End-to-end overview](overview.md) | coordinating agent | Reconciled graph, movement frame, spawn flow, local/remote split |
| [Validation and coverage](validation.md) | coordinating agent | Observations, unresolved questions, pre-implementation acceptance scenarios |

Reports and raw evidence are in this folder. Each specialist owns its report and its `evidence/avatar`, `evidence/physics`, or `evidence/camera` subtree. The coordinator owns the index, overview, validation and `evidence/integration` subtree.

## Evidence rules

- **Windows static:** code, assembly, bytes or references from the authoritative Windows binary. Decompiled expressions retain their type/aliasing limitations.
- **Corroborated correspondence:** Android names match Windows strings, calls, constants or data accesses. Android layout is never Windows layout.
- **Runtime observation:** only an actually executed scenario with process/binary/fixture identity and retained measurements.
- **Inference/hypothesis:** explicitly marked; never used to fill a missing rule.
- **Unknown:** an unresolved branch, field, order or measurement. A planned scenario is not an observation.

Static VAs use image base `0x140000000`. Runtime VA is `module_base + static_VA - 0x140000000`. Windows identity confirmed in live project `GrowtopiaReversal-v2.994`, program `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`, x86-64 Windows. Use explicit program arguments. Android discovery target is the arm64 program under `/com.rtsoft.growtopia_2.994.apk/lib/arm64-v8a/`.

Only the coordinator may launch the reference client/server; at most one reference process. Only `gameFiles/patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe` may run. Supplied binaries, assets, server data and existing uncommitted research are preserved. Fixture changes must be separate and identified as synthetic.

## Existing knowledge reused

- [Initial movement recovery](../player-movement-research.md): encoded scalars, controller/update chain, packet builder, collision assembly caveat.
- [Connection research](../server-connection-research.md): callback dispatch and world boundary.
- [World loading research](../world-loading-research.md), [world selection](../world-selection-research.md), [implemented milestone](../world-loading-milestone.md).
- [Title reconstruction](../title-reconstruction.md), [assets](../title-assets.md), [saves](../title-save.md).
- Existing avatar evidence predates this turn and is supporting material to review, not automatically a finding of this stage.

Status: three specialist reports and the reconciled overview are complete for this bounded research pass. The validation report records limited patched-original observations, incomplete areas and the implementation gates. Exact parity remains unestablished.

The specialists saved eleven verified Ghidra bookmarks across avatar, physics and camera scopes. The original executable was not changed in Ghidra. The coordinator retained measured noncredential polling evidence and verified supplied-file preservation. No gameplay source was edited.
