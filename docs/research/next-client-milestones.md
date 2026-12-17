# Next client milestones for Windows 5.62

Reviewed 15 December 2026 against committed source through `c065311`.
The goal is a standalone Rust/Bevy client for live Windows 5.62 (protocol 228).
Use Windows 2.994 for historical comparisons and the private server for controlled
regressions. Record the client build, catalog and environment with each result.

## Next acceptance run

**First establish a repeatable live session on the current build.** The
[connection report](login-flow/5.62-connection-milestone.md) records one
user-reported silent-mode success before the refactor. It does not identify
a world or confirm gameplay. Offline replay covers incoming data only.

1. Build from a clean checkout. With audio disabled, sign in with cold and warm
   caches, log out and sign in again. Check cancellation during a retry and
   confirm the next attempt starts clean. Record sanitized stages and timings.
2. From selection, join world A, leave, join B and return to A. Check spawn,
   inventory, players and tiles after each change. Include a door or portal
   transfer. On the fixture, interrupt a transfer and supply an unreadable map.
   Confirm selection remains usable and no stale join or timer fires.
3. In a permitted test world, break a block, collect the drop, place it and
   rejoin. Compare inventory counts and tile state with server replies.
   Record the first divergence and add a regression case before expanding scope.

## Implementation priorities

| Priority | Existing behavior | Next check or change |
| --- | --- | --- |
| World entry blockers | [Modern map reader](item-coverage.md) accepts 69 extra kinds at this revision. Direct destination maps, transferred joins and recovery from unreadable destinations have handling. | Give any live join failure priority. Identify the version, tile index and kind. Verify the layout on both full maps and single-tile updates, including truncated input. Keep unknown boundaries explicit. |
| Audio-enabled login | Silent mode skips audio downloads. | Reproduce the choir2.mp3 mismatch with audio enabled. Compare response format, length and hash with the requested file before changing playback or caching. Keep hash checks enabled. |
| Equipment and dialogs | Clothing selection, repeat activation, equipped indicators, [player wrench targets](player-wrench.md) and the [backpack picker](vending-inventory-activation.md) exist. | Compare equip and unequip on both peers after rejoin. Verify picker field names and parent dialog data against 5.62. Cancel must send nothing. Check confirmation pickers and filters separately. |
| Populated devices | [Catalog audit and fixture results](item-coverage.md) cover placement routes and selected empty devices. | Compare empty and populated Display Block, shelf, mannequin and vending state. Check owner and visitor views, cancellation and persistence before expanding machine behavior. |
| Gameplay fidelity | Server character state, jumping, [dynamic tile frames](dynamic-tile-frames.md), checkpoints and [Laser Grid](hazards-research/laser-grid.md) have implementations. [Emotes](emotes.md) match recorded 2.994. | Capture emotes on live 5.62, then add instrument dances and sitting on chairs ([gaps](emotes.md#known-gaps)). Match movement corrections, camera zoom, remote poses and hazard timing under identical conditions. Compare [splicing](seed-splicing/README.md), harvest drops and inventory deltas without the [fixture shortcut](fertilizer-shortcut.md). |

Track unsupported events that leave stale state ahead of cosmetic differences.
Keep fixture passes, historical native comparisons and live 5.62 observations
separate. Update this queue when a regression case lands or a live check passes.

## Earlier milestones

The [handshake](networking-milestone.md), [item validation](item-validation-milestone.md),
[media gate](media-gate-milestone.md), [world loading](world-loading-milestone.md)
and [interaction loop](interaction-milestone.md) describe the original private
milestones. Their pending lists reflect those revisions. The October
[traffic analysis](server-traffic-analysis/README.md) was followed by
[permission handling](world-permissions/README.md), [inventory dialogs](inventory-dialog-completion/README.md)
and [punch feedback](punch-effects-implementation.md).

The following methodology and tool status belong to the original static
[movement](player-movement-research.md) and [connection](server-connection-research.md)
research passes. See the [current workflow](reverse-engineering-workflow.md)
for later runtime work.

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
