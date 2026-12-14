# From the title menu to a playable 2.994 client

## Scope and validation target

The full Rust/Bevy client is the goal. Implement it as bounded, verified slices,
continuing the existing title runtime. The next research passes cover the local
player controller and the path from Connect to server login; their reports are
`player-movement-research.md` and `server-connection-research.md`.

The first networking implementation is now in the existing client: explicit
private ENet endpoint -> application hello -> guest login -> verified 2.994
acceptance callback -> item/media validation -> enter_game -> world-selection
response. Headless and Bevy menu runs passed against the supplied C++ fixture.
World selector UI/validation/join and checked initial map loading are now
implemented; see [world loading](world-loading-milestone.md). Original-client
runtime comparison, complete tile rendering and avatars remain pending. See [the media gate](media-gate-milestone.md),
[item validation](item-validation-milestone.md) and
[the earlier handshake slice](networking-milestone.md).

The user selected a controlled/private server for the first playable milestone
and supplied `GrowtopiaServer/server` in this workspace. They confirm that this
server has limited working login, world entry and block breaking, and authorize
starting it later for validation. It was not started in this research pass.
The server is a test fixture, not the authority for original client behavior or
proof of full protocol compatibility. Preserve it and its existing data.

## Current progress (2026-10-10)

The existing client now includes ordinary avatar movement/rendering plus a
bounded inventory and block interaction loop. Checked inventory snapshots and
deltas, completed foreground/background tile changes, dropped-object updates,
local pickup awards, item selection and punch/place/pickup requests are connected
to the existing session and world renderer. See
[interaction milestone](interaction-milestone.md) and
[Windows interaction recovery](interaction-research/README.md).

The isolated server break -> walk -> pickup -> select -> place test passed.
Native input/timing and visual comparison remain deferred; this does not establish
original-client parity. The next gameplay expansions are damage/crack feedback,
specialized punch/placement poses and audio, special tile/seed behavior, equipment and
gem state, and broader interaction/permission rules. Avatar/world gaps in the
existing parity reports also remain active.

Ordinary punch/build hands and puffs are now implemented, with Windows evidence and supplied native screenshot comparison. See [punch/build feedback](punch-effects-implementation.md) for validation and remaining specialized effects/timing gaps.

## Recommended implementation order

Update2026-10-12: Air Vent/access-controlled door collision, wrench markers,
Public-door dialogs and World Lock permissions are implemented with bounded
native checks. The [inventory dialog completion](inventory-dialog-completion/README.md)
now exercises Drop/Trash/Info authoritative replies, confirmation/cancel, spacers
and named buttons. The old capture queue below is historical. Next gameplay slices
are native seed splicing/harvesting validation, equipment effects and poses, and unexplained packet
subtypes18/24/25. Exact generic-dialog autosizing and full native text editing
remain separate parity gaps.

The 2026-10-11 native play traffic is analyzed in
[messaging parity gaps](server-traffic-analysis/README.md). Its immediate queue
is Air Vent collision3, wrench targeting and server-driven dialogs, followed by
World Lock/Door Mover state and inventory dialog completion. It also separates
already implemented request formats from fixture rejections and unidentified
binary subtypes. Use its packet references and coverage limits when selecting
the next implementation slice.

The first seeds/growth slice is implemented. See
[seed growth recovery](seed-growth-research/README.md) for Windows provenance,
typed tree state, growth rendering and authoritative planting/tree updates.
Ordinary splicing requests now work in both protocol profiles; see
[splicing coverage](seed-splicing/README.md). Native splicing comparison, full
support-rule recovery, tree damage and full harvesting remain open. Permission
gates are implemented. Continue other tile/item categories as separate slices.
Grow sprays also have a user-requested instant-maturity private fixture shortcut;
see [fertilizer shortcut](fertilizer-shortcut.md). Native fertilizer rules remain
unrecovered.

1. **Connection and application handshake.** Recover endpoint selection, ENet
   host/peer configuration, event handling, application greeting, login payload,
   acceptance, rejection, timeout and reconnect. First implement packet readers
   and writers against sanitized fixtures. Then compare the rebuilt and patched
   original clients against the supplied server. Success means the observed
   sequence and bytes match the 2.994 reference for the tested scenario, rather
   than merely establishing a UDP peer.
2. **Minimal world and avatar state.** Recover the required item metadata reader,
   world/tile serialization, initial player spawn and position/state fields.
   Establish compatibility of the supplied item database before using it as a
   collision fixture. Render one small, known world and the local avatar. Keep
   parsing failures explicit instead of guessing missing tile payload sizes.
3. **Ordinary movement.** Port recovered input, horizontal acceleration/drag,
   gravity, grounded/jump gates, jump release behavior and solid-tile collision.
   Use a tiny world with a floor, wall and ceiling; compare timed position and
   velocity traces to the original client. Confirm frame-time units and update
   order before choosing a Bevy schedule or timestep.
4. **One interaction loop.** Extend the vertical slice to selecting, breaking and
   placing a block, inventory update and rendering the server's result. This
   uses the supplied server's confirmed limited functionality while revealing
   remaining client/server state distinctions.
5. **Expand deliberately.** Add special tiles, items/equipment modifiers, remote
   avatar interpolation, reconnect/world transitions and additional UI in small
   slices. Each needs its own original-client acceptance scenarios.

Investigate networking and movement in parallel, but preserve their interface:
network handlers may supply physics modifiers, authoritative positions and
corrections that the local controller consumes. A working basic controller does
not establish parity for all equipment and tile types.

## Static analysis versus runtime evidence

Static analysis is useful immediately. Android names locate candidate routines;
Windows decompilation, assembly, call references and data readers establish the
target's branches, formulas, serializers and parameters. Correct signatures and
resolved indirect calls matter more than mechanically translating a large
decompiler listing.

For networking, static evidence can support an initial implementation, but
captured application payloads and a controlled server run are needed to validate
the actual ordering, accepted protocol settings, response-dependent branches
and error paths. Upstream ENet distinguishes transport CONNECT events from
received application packets; its tutorial is background documentation, not
proof that the game's bundled transport is interchangeable with another ENet
version or Rust implementation.

For movement, use static evidence to recover formulas and state access first.
Then observe the original avatar in a known world. Record input, frame time,
decoded position/velocity, grounded/jump state, collision results and incoming
server corrections before and after the relevant update functions. A main-menu
process alone does not provide in-world controller observations. Screenshots
help compare appearance but cannot establish velocity integration or update
ordering.

Cheat Engine is one possible discovery tool. A debugger with targeted
breakpoints and register/memory reads can provide the required observations;
Cheat Engine is not a required dependency. Ghidra's documented debugger workflow
combines static code with observations of execution and machine state. Prefer
targeted reads over repeatedly dumping the whole process. Translate static VAs
using the actual module base and preserve reference binary/patch identities.

This session's Ghidra MCP exposed debugger tools, but its read-only status call
reported that the debugger backend was not running. This does not block static
research; enable an appropriate backend when dynamic validation is needed.
There was no original-game launch, debugger attachment, live-memory reading or
server connection in this research pass.

## Primary documentation consulted

- [ENet upstream tutorial](https://github.com/lsalzman/enet/blob/master/docs/tutorial.dox),
  also fetched through Context7 library `/lsalzman/enet` for the connection/event
  lifecycle and packet ownership.
- [Ghidra debugger breakpoints](https://ghidra.re/ghidra_docs/GhidraClass/Debugger/A3-Breakpoints.html)
  and [machine-state inspection](https://ghidra.re/ghidra_docs/GhidraClass/Debugger/A4-MachineState.html).

Specific game findings and confidence belong in the two research reports and
their retained evidence, not in upstream library documentation.
