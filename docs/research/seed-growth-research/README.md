# Seed and tree growth: first client slice

Recovered on 2026-10-10 in `GrowtopiaReversal-v2.994`, using explicit Windows
program `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe` and Android discovery
program `/com.rtsoft.growtopia_2.994.apk/lib/arm64-v8a/libgrowtopia.so`.
REA skill/session check established analysis availability; the existing Ghidra
MCP returned the behavioral evidence. No REA function dossier is claimed.
Neither the original/debuggable game nor the supplied server was launched in
this pass. Findings are static evidence; tests execute reconstructed logic.

## Confirmed Windows mechanics

| Behavior | Windows location | Recovered rule |
|---|---|---|
| Tree identification | `14028f024` | Extra exists and its type byte is4; odd item IDs alone do not identify planted trees. |
| Tree serialization | `14029404c`, case4 | Four-byte elapsed growth followed by one-byte fruit count. See prior `../evidence/world-extras.json`. |
| Growth clock | `1402979ec` | Add whole seconds from elapsed milliseconds; retain the subsecond remainder in the previous-tick value. Ordinary trees accumulate age even after maturity. |
| Age getter/setter | `1402970b0`, `14029723c` | Finalize elapsed time before reading or replacing the age. |
| Growth fraction | `140292610` | `min(age / item.grow_time, 1)`; zero duration uses denominator0.0001. IDs3200/3202 use a different field and are excluded from this ordinary rendering slice. |
| Planting | `14029f630` -> `1402900b8` | Item action19; create a tree only on empty foreground. Seed extra initialization sets age0. |
| Plant response | `14029a1c4`, subtype3 | Sets flag0x10; byte2 controls flag8; byte3 replaces fruit count. The wrapper can update an existing tree even when the placement helper ignores occupied foreground. |
| Tree response | `14029a1c4`, subtype12 | Header+8 replaces age; byte20 replaces fruit count; byte2 controls flag8 and byte3 controls flag0x10. Age-1 removes the tree; other values retain their native32-bit bit pattern. |
| Tree drawing | `1402ae2d8` -> `1402ba2ac` | Separate tree pass. Anchor `(16,32)` inside tile, bottom-center alignment2. Flag0x10 enables size `fraction+0.2`; otherwise size1. |
| Atlas and colors | `1402a7238`, `1402ba2ac` | `game/tiles_page1.rttex`,32px cells. Row19 uses tree_base/seed_color; row18 uses tree_leaves/seed_overlay_color. |
| Mature fruit | `1402ba2ac` -> `1402b8488` | At fraction1, draw item `seed_id-1`, centered at `(10,3),(22,3),(4,14),(15,14),(28,14)`. Passed scale0.6 is halved by DrawObject, yielding9.6px before camera zoom. Counts above5 reuse the last position. |
| Shadow | `1402ba620` | Anchor `(12,36)`, size `max(fraction,0.3)` with flag0x10; recovered but not implemented here. |

Offsets are relative to the56-byte update header, excluding its4-byte envelope.
Windows assembly corroborates the planting/tree-update flag masks where
decompiler argument recovery is incomplete. Raw results, including warnings and
the timed-out giant DrawTile decompile, are retained in `evidence/`.
Verified tree renderer/identifier annotations were saved to the Windows program.

Android names provided discovery and corroboration, not Windows layout authority.
Its `TimeToGrow` rarity polynomial is a separate helper; the reconstruction uses
the explicit catalog duration consumed by the Windows growth-fraction routine.

## Implementation and verification boundary

The existing client now decodes typed trees from network worlds, rebases their
clock on world receipt, advances age without losing fractional time, renders
growing trunk/leaves and mature fruit, accepts confirmed planting and subtype12
tree updates/removals, and can request seed placement on empty foreground.
Requests do not create trees or consume inventory locally. Server responses
control tree state, fruit count, inventory deltas and dropped rewards.

This is a client slice, not server-side crop simulation. No fixture/server data
or source was changed. Local support/permission checks, seed splicing requests,
fertilizer interactions, tree punch/damage feedback, seed-icon composition,
native tree shadows and the complete harvest/drop loop remain pending.
The existing ordinary damage path still rejects tree-specific subtype8 damage.
Native client acceptance/live packet comparison is also pending.

Meaningful checks cover serialized age/fruit and following-tile alignment,
truncated extras, fractional timer boundaries, rebasing, server-confirmed
placement/inventory consumption, occupied-tree updates, subtype12 age/flag/count
replacement, invalid coordinates, removal, and original-atlas growth/fruit pixels.
The three-stage reconstructed render is `client/target/tree-growth-stages.png`.
It is a synthetic rendering fixture, not a screenshot from the original game.

Validation: `cargo test --manifest-path client/Cargo.toml` passed all86
tests. `cargo build --release --manifest-path client/Cargo.toml` succeeded;
the release executable was copied to `client/dist/growtopia-rs.exe`.
Existing unused-field warnings remain. No native/runtime server parity is inferred.

## Source identities

- Behavior: `gameFiles/Growtopia v2-994/Growtopia.exe`, SHA256
  `924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`.
- Metadata used by the asset-backed render test: `gameFiles/Growtopia v2-994/items.dat`,
  header version26, SHA256
  `0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a`.
  Read directly with the existing modern decoder. Modern metadata does not
  establish2.994 network-reader compatibility; the existing session catalog
  correspondence gate still applies. No legacy item database was used as the
  metadata source.

## Next acceptance slice

Update 2026-10-17: ordinary seed-on-tree requests are now enabled for the default
2.994 profile as well as modern mode. Server-authoritative inventory/remapped
tree responses are covered in both orders. See [splicing](../seed-splicing/README.md)
for Windows cursor provenance and the pending native comparison. The earlier
pending-splicing statements above describe the original growth milestone.

Follow-up: the user subsequently authorized seed support in the private server.
The reconstructed-client planting/rejoin/natural-growth/harvest/pickup loop
now passes against that fixture. See [private server slice](private-server.md)
for scope, deterministic reward policy and usage. The limitations above describe
the original client-only slice; original-client runtime parity is still pending.
Seed icons, tree color channels, the placement grid and walk-over information
were subsequently corrected; see [seed UI follow-up](seed-ui.md).

Use only the patched debuggable executable for a controlled comparison. Capture
world entry with partially grown and mature trees, seed placement response bytes,
elapsed age at timer boundaries, tree updates after splicing/fertilizer, and a
mature-tree punch through removal and authoritative dropped-object/inventory
responses. Compare both clients in an isolated copied fixture before claiming
native runtime parity. Recover support and permission gates before broadening
seed interactions beyond this ordinary placement request.
