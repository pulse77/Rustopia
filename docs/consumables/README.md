# Windows2.994 consumable handling

Implemented2026-10-17 in the existing Rust client. Consumables now use the
metadata action8 path, replacing the four-ID fertilizer exception and ordinary
placement targeting. Sending a use attempt does not predict inventory, growth
or map changes. Per-item success rules are server decisions.

## Recovered behavior and implementation

| Rule | Windows evidence | Rust behavior |
|---|---|---|
| Classification | Cursor1401bb140, ItemInfo action at+4 | All catalog action8 items can send use attempts; no spray-ID whitelist. |
| Targeting | Empty/occupied foreground branches in1401bb140 | Empty, solid, growing-tree and mature-tree targets all reach the server. No local fertilizer-only eligibility check. World bounds, inventory, frozen/dead and reach checks remain. |
| Permissions |14029a7e4 ends XOR AL,AL; cursor has a separate consumable restriction branch | Ordinary tile edit authorization does not suppress consumable requests. This does not grant successful use: the server validates permissions. The native restriction getter is constant false in this supplied build. |
| Repeat delay |1401bc6c8 assembly: component+104 deadline=tick+0x14d;1401bc688 separate+100=tick+0x50 | Shared333ms consumable deadline across item switches, separate80ms basic deadline after consumable use. General ordinary-tool cadence remains its existing200ms approximation. |
| Reach exceptions |1401bb140;140246ce0 returns avatar+33c | Base rectangle expansion64; IDs4844..4848 use96, or160 when clothing slot5 is4840. IDs3704/4284/6326 bypass the range test, while still requiring valid world coordinates. Other equipment/role reach modifiers remain incomplete. |
| Wire request |1401a9668; fresh native228/822 packets | Reliable subtype3, selected ID at header+14, avatar position+18/+1c, tile+2c/+30, left-facing flag0x10. Same meaningful60 bytes as recorded native requests; framing trailer sanitized to0. |
| Immediate feedback |OnBuild1400b626c | Action8 returns before ordinary hand pose. One effect1 puff at exact tile center; Water Bucket822 instead expands effect36 into ten type35 water droplets and queues splash.wav. Shared local/remote dispatcher. |
| Server feedback |1401af6a4,1401ad2ec | OnParticleEffect selectors1/36 render their recovered visuals; unknown selectors are explicitly reported without substitution. OnTalkBubble also works in legacy mode, with absent optional flags default0. |
| Consumption/state |Inventory140289e74/140289cac; dispatch1401a66b8; tile14029a1c4 | Independent subtype13 inventory,12 tree and5 tile replacement updates remain authoritative. Actual subtype3 responses are placement, even with action8, and retain native placement/debit semantics. They are not invented for successful use. |

Implementation is in `title-client/src/interaction.rs`, `avatar.rs`,
`interaction_effects.rs`, `network/session.rs` and `network/modern.rs`.
[Animation recovery](animation.md) and [receiver findings](receiver-findings.md)
retain the detailed contracts and remaining effect families.

## Authority and saved analysis

Authoritative static program: `/WindowsGame/Growtopia v2-994/Growtopia.exe`,
x86-64 Windows, image base140000000, project `GrowtopiaReversal-v2.994`.
Original SHA256 `924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`.
Fresh decompilation and focused assembly are retained in `evidence/windows-*`.
Ghidra MCP returned the actual evidence; the REA skill supplied the investigation
workflow. No REA dossier or Android layout is claimed. Verified bookmarks were
saved for the333ms gate, constant-false restriction getter, callbacks and water
renderer. The original executable and supplied assets were unchanged.

Metadata authority: `Growtopia v2-994/items.dat`, version26,16434 records,
SHA256 `0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a`.
The native fixture adapts this input to a version3 wire database, checksum
2788548286; modern offline bytes are not assumed native network-compatible.
Live native records3/228/822/1404 verified stored IDs,0x378 stride and actions
19/8/8/8 before use-state sampling. No legacy items file supplies metadata.

## Native comparison

The user manually opened the approved patched reference client and entered
TEST on a separately started existing fertilizer fixture, UDP17091/TCP80.
The existing UDP17360 listener and its state were preserved. The reference
executable path, PID24720, current module base7ff62aeb0000 and module size5468160
were verified before read-only sampling. Patched SHA256 is
`fa718d125327c089f17bc07970d10e6dc807d178b34aeca916359fb3720e1a73`.
Historical addresses here are evidence, not reusable future probe inputs.

`read-native-consumables.py` verifies the process path and MZ image, follows
live app/game/avatar/world/inventory pointers, bounds traversals, and records
only relevant item counts, selected item, pose and nearby tile fields. No
credentials, writes, injection, debugger attach, suspension or UI actions were
used in these probes. Root RVA40a730 is static14040a730 minus140000000; every
runtime root read uses verified live base+RVA. Tile-map getters1401b4bb8 and
1401a89d8 prove world+10. The first probe stopped at an invalid dimension check
because it omitted that embedding offset; its identity-only output is retained
as a failed probe, not successful world evidence.

`native-use-samples-2.jsonl` records selection228/3/822 and two seed placements
and spray debits200→199→198 at12:16:19.595UTC and12:16:50.581UTC. Native tiles
remain seed3. Rejected empty/block/mature-tree uses do not debit spray counts.
The fixture's corresponding replies contain separate subtype12 growth and13
inventory packets. The user observed a puff on empty space, growth on a tree,
and a water splash anywhere. Pose samples do not establish frame-perfect
timing or prove every intermediate state.

`native-use-packets.json` retains only binary use requests and causal tile/tree/
inventory replies. Its extraction script excludes authentication, chat packets
and contextual personal fields. The live source capture remains local under
the server logs; its retained prefix length/hash identifies extraction input.
Native sample requests228/822 are also byte-comparison regression fixtures.
Observed request spacing is compatible with the static333ms gate; input and
network scheduling prevent deriving an exact gate from arrival timestamps.

The final particle probe captured active type1 and35 records. See
[numeric runtime acceptance](evidence/animation-live-acceptance.md), the raw
`native-particles-repeat.jsonl`, and the retained bounded read-only helper.
Earlier idle probes did not capture active particles and do not count as
positive effect acceptance. Runtime game/renderer/pool pointers can change
between world entries; the successful sampler rereads them each iteration.

## Verification and limits

Final checks: `cargo test --locked --quiet` passed187 tests, with6 opt-in
tests ignored; `cargo build --release --locked` passed. The generated standalone
executable is refreshed in `title-client/dist/growtopia-rs.exe` for the existing
launcher. No dependency or supplied asset change was needed.

The Rust suite covers arbitrary action8 targeting, shared repeat timing across
selection changes, range exceptions, locked-world request separation, unchanged
predicted state, server inventory deltas/selection fallback, local/remote visual
dispatch, native callback shapes, droplet physics and atlas/alpha rendering.
The existing isolated two-client fertilizer integration test passed again on
UDP17362: planting, actor-only debit, observer growth, leave/rejoin and harvest.
Its isolated listener was stopped afterward. It is fixture interoperability,
separate from the native observations above.

This implements the shared consumable client path, not every item-specific
effect family or an official server. The existing private fixture still has
the deliberately instant fertilizer rule documented in
`../fertilizer-shortcut.md`; Water Bucket and other consumables may receive a
fixture rejection while still showing native immediate use feedback.
OnParticleEffectV2, most particle selectors, OnItemEffect modes/trajectories,
full playmods/equipment effects, special dialogs, render suppression byte1266,
exact RNG stream, positioned attenuation, bubble timing/emotion and complete
held-pointer/drag policy remain incomplete. Lock/range exceptions have static
and synthetic evidence; they were not each exercised in the native scene.
Matching common request bytes, native particle state and this fixture's growth
does not establish complete consumable or full-client parity.
