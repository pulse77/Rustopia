# Seed planting animation, Windows 2.994

Traced on 2026-10-11 after the user reported missing seed placement feedback.
The native client deliberately bypasses the ordinary extended build hand for
seeds: it launches the seed item sprite toward the planting position.
The reconstruction previously routed all non-fist items through the ordinary
build pose and omitted the placed item ID from movement packets.

## Confirmed call chain

| Stage | Windows source | Finding |
| --- | --- | --- |
| Cursor planting | `1401bb140` | A permitted seed attempt reaches local avatar build, followed by the tile request. Native support/permission checks precede this. |
| Seed predicate | `1401ab618` | Item action19; also a sucker(action112) carrying a seed. Android `GameLogicComponent::IsSeedOrSuckerPlantingSeed` at00984b18 corroborates the names and action checks. |
| Avatar build | `140244d94` | Local flags0xc00, target tile and selected item saved; forwards tile/item intact to the renderer. Focused assembly corrects omitted decompiler arguments. |
| Render build | `1400b626c` | Seed branch creates a flight and returns before ordinary hand state5. It cannot run the ordinary hand's50ms puff emission. |
| Flight factory | `1401c4960` | Source `(collider center x-20, collider top y)`, destination `tile origin+(16,28.8)`, quantity1, scale1 and2500ms expiry. |
| Movement sender | `1402430c0` | Copies selected item to header+20 and clears it after sending. |
| Remote receiver | `140243228` | Build flag0x400 invokes the same build wrapper using header+20 item and header+44/+48 tile. Punch uses0x200 independently. |

Header offsets exclude the4-byte outer envelope. See
[flight lifecycle](flight-lifecycle.md) for verified update, timing and original
sprite drawing formulas. The normalized `windows-*.c` files and raw JSON
retain provenance. Cursor evidence is extracted from the earlier retained
`../interaction-research/evidence/windows-cursor-interaction.json`; other
entry/receiver results were fetched in this pass.

## Implementation and checks

`Player::begin_build` separates seed flight from ordinary hand feedback.
`InteractionEffects` updates and draws the original two-layer seed sprite,
accelerating toward the target and shrinking/fading on arrival. Leaving the
world resets these effects. Inventory and tree changes remain server-authoritative.
Movement packets carry the selected build item so remote seeds take the same
route. Ordinary block placement and punching retain their existing hand poses.

All 103 Rust tests passed, including local/remote seed routing, movement item
serialization/reset, authoritative inventory/tree updates and actual-asset
flight movement/fade rendering. The reconstructed 0/100/200/300ms render sheet
is `client/target/seed-placement-flight.png`; it is not a native screenshot.
The release executable was rebuilt at `client/dist/growtopia-rs.exe`.

The rebuilt release also passed a fresh isolated copied seed-listener fixture:
give -> flying sprite/arrival fade -> authoritative planting -> rejoin ->
31-second natural growth -> harvest -> collect. Logs and map capture are in
`client/validation/seed-animation-506f6d5256b94e57a2dca6f899e9669d/`.
The initial connection attempt preceded the listener's UDP bind; retrying
after verifying its owned port passed. The harness stopped its own listener.
This is private-fixture interoperability, not original-client runtime parity.

## Evidence boundary

Explicit Ghidra project `GrowtopiaReversal-v2.994`, Windows program
`/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`; Android discovery program
`/com.rtsoft.growtopia_2.994.apk/lib/arm64-v8a/libgrowtopia.so`.
The Windows EXE SHA256 is
`924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`.
Rendering/probe metadata uses the original main modern
`gameFiles/Growtopia v2-994/items.dat`, version26,16434 records, SHA256
`0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a`.
Original binaries/assets and supplied server data were unchanged.

This pass establishes static native behavior and reconstructed execution.
No original client launch or matched native seed-flight recording occurred.
The flight equations use `dt_seconds*50`, matching native milliseconds/20
units; native eight-observation timer smoothing and tick compensation remain
unimplemented. Existing local planting support/permission checks, splicing,
sucker planting and action56 special placement remain outside this ordinary
seed slice. No native frame-pacing parity is claimed.
