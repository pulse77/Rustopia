# Consumable reply channels — Windows 2.994

Static pass, 2026-10-17. Explicit Ghidra target `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`, image base `140000000`, in project `GrowtopiaReversal-v2.994`. Ghidra MCP returned the fresh callback decompilations in `evidence/receiver-*.c`. Existing dispatcher and registration evidence is `../interaction-research/evidence/windows-dispatch.c` and `../evidence/server-connection/accept-1401a33a4.c`. This pass did not launch or inspect the original runtime. Decompiler float/int casts are unresolved bit representations where noted.

## Inventory and tile updates

`1401a66b8` subtype 13 is an inventory delta, with item ID at header+0x14; nonzero byte2 removes that amount, otherwise byte3 adds. It is independent of particles, item animations, dialog callbacks and map changes. Removing the last stack refreshes inventory UI. The native removal helper does not implement special consumable semantics.

Subtype 3 is a **tile mutation**, not generic use acknowledgement. `14029a1c4` invokes `14029f630`. Nonzero action8 has no exception in that setter: it would set the consumable ID as foreground. Therefore a successful consumable must not be represented by locally inventing a subtype3 acknowledgement. Likewise, sending a request alone must not decrement inventory: the server decides success and sends the authoritative delta. Native subtype3 does debit a stack for a local actor and nonzero action when max-stack != 0 and header float+0x28 == 0, because that channel is placement.

## Feedback callbacks

Registration at `1401a33a4` binds these names to Windows functions. Public wire slot numbers below include slot0 callback name; native handler `param_2` points at the first argument, because callback dispatch removes the name before invoking it.

| Callback | Function | Wire arguments and observed routing |
|---|---|---|
| OnTalkBubble | 1401ad2ec | slot1 actor/netID (int32), slot2 text, slot3 int32 flag, slot4 int32 flag. Resolves actor; missing actor logs and returns. Updates actor emotion through 1402459fc, sanitizes/transforms text, then calls bubble manager 1402a4188 if world rendering exists and text is nonempty. |
| OnParticleEffect | 1401af6a4 | slot1 effect ID int32; slot2 Vec2 pixel position; slot3 and slot4 float values default zero. Requires world renderer and signed effect ID <309, then calls 14019a410. Per-effect visual meaning remains unrecovered. |
| OnParticleEffectV2 | 1401af7fc | slot1 effect ID int32; slot2 Vec2 pixel position; slot3 float copied to created effect record+0x14; slot4 float interpreted as nonzero boolean. Requires renderer and effect ID <259, calls 14019c228. The decompiler's integer-to-float notation requires assembly checks before reproducing numeric conversion. |
| OnItemEffect | 1401afd90 | slot1 mode int32, slot2 and slot3 uint32, slot4 and slot5 Vec2, slot6 uint32. Mode2 looks up an existing dropped object by slot2 UID and obtains itemID/quantity from it; mode3 calls 1401c4d04; mode4 calls 1401c4c4c; mode5 calls 1401c4f40; mode6 calls 1401c4960 with both positions. Other modes use 1401c4960 when slot6 == -1, otherwise 1401c4c4c. These functions animate item visuals; the inspected handler does not alter inventory. Do not infer complete effect semantics from callback name. |

The current rewrite's `network/modern.rs` gates OnTalkBubble behind `profile.modern()`, even though Windows 2.994 has the same callback. Moving the shared handler outside that gate is directly supported. Current five-second Rust bubble expiry is a rewrite choice; this investigation did not recover the bubble manager's lifetime/geometry.

## Compact particle packet

Dispatcher subtype17 routes to helper `1401af2fc`, which synthesizes OnParticleEffect with effect ID, Vec2 position from header+0x18/+0x1c and float from header+0x28. Its effect ID comes from byte3, or from truncating float+0x24 when the app state int+0x1358 >43. Helper includes another float parameter and callback delay parameter which the dispatcher decompiler omitted; inspect assembly before implementing those fields. Subtype19 has a distinct `1401afaf8` effect handler; its semantics were not investigated in this bounded pass.

## Acceptance limits

This establishes receiver channel separation and callback argument contracts, not the successful reply sequence for every consumable. Capture a matched native use with known item IDs and prepared scene to establish which effect IDs/dialogs/deltas the private server emits. Particle renderer implementations, precise item-effect trajectories and bubble lifetime remain separate work; routing an unknown callback to an invented generic puff would not establish parity.
