# Ordinary inventory and block interaction milestone

Date: 2026-10-10. Continues the existing Rust/Bevy runtime in `title-client/`.
The standalone executable still reads separate original assets; it does not
launch, call into, or depend on the reference executable.

## Implemented behavior

- Checked subtype9 inventory snapshots and subtype13 additions/removals,
  retaining equipped flags and applying native amount limits for additions.
- Original item icons, quantities, selected item name and paginated inventory
  slots. Only confirmed nonzero stacks become selectable. Fist18 and Wrench32
  are separate; wrench actions return an explicit unsupported hint.
- Held left mouse over a nearby world tile queues reliable subtype3 requests.
  Original base200ms reload and ordinary64-pixel collider expansion are used.
  Cursor inversion shares the rendering camera and excludes HUD panels.
- Server subtype3 updates foreground/background using recovered action types,
  clears recovered flag bits, and consumes one item only for the local actor,
  nonzero max-stack and zero packet float at header+40.
- Subtype14 creates, modifies and removes dropped objects with native implicit
  spawn UID increment. Objects render from their original item atlases.
- Walking into a drop queues subtype11 with recovered position/checksum and
  movement flag0x4000. Collection rewards the matching local actor once;
  duplicate removals cannot award a second item. Basic stack/capacity and clear
  center-tile checks gate pickup. Gem pickup is withheld while gem state is pending.
- Tiles and quantities are changed on server replies, with no request-side
  prediction. Loaded tile state feeds the existing movement/collision code.
  Session boundaries clear inventory, cooldowns and pending pickup state.

## Source-to-binary provenance

The authoritative Windows target is `/WindowsGame/Growtopia v2-994/Growtopia.exe`
in `GrowtopiaReversal-v2.994`. Android names guided discovery; Windows strings,
decompilation, constructors and raw initializer bytes establish the transferred
claims. Full results and uncertainties are retained in
[interaction research](interaction-research/README.md).

| Rust surface | Windows evidence |
|---|---|
| `inventory.rs` | `140289590`, `140289cac`, `140289e74`; dispatch `1401a66b8` |
| `interaction.rs` tile changes | `14029a1c4`, `14029f630`, `14028db88`, `14028e164` |
| `interaction.rs` objects | `14029e7bc`, `14029e22c`, `14029df5c` |
| Session outgoing requests | `1401a9668`, `1401a9bfc` |
| Ordinary reach/reload | `1401bb140`, `1401aa994`, `1401aa8f4`, initializer `1400035f8` |
| Automatic pickup and movement flag | `14024f6d0`, `1401a9bfc` |
| Bevy input | Context7 `/websites/rs_bevy`, ButtonInput mouse state docs; local Bevy0.18.1 build |

## Verification

`cargo test --locked`: **57 passed**. Includes inventory framing/malformed data,
amounts/flags, authoritative requests/replies, local versus remote inventory
changes, tile layers/flag masks, objects, cooldowns, strict pickup overlap,
capacity, absent local spawn, world cleanup and mouse/camera inversion. Existing
asset, save, item, networking, avatar and rendering checks also passed.

`world-smoke.ps1 -InteractionProbe` passed against a fresh isolated copy of the
supplied listener: TEST100x60,6000tiles; break49,25 -> walk into drop -> one dirt
pickup -> select dirt -> place49,24 -> quantity0. Server logs independently
record BREAK, PICKUP and PLACE. Full authoritative snapshots after pickup/place
did not duplicate the inventory award/debit. Logs and inspected frame:
`title-client/validation/world-725702c14732412e9341711967d42f30/` (generated).

`cargo build --release --locked` succeeded. The release Bevy window smoke
passed; item/media gates, keyboard walking, the interaction loop, exit and rejoin
are recorded under `title-client/validation/network-2a57e7c17a2e4849934a3c69ebf79faf/`.

The acknowledged Bevy frame was inspected, including the placed block, local
avatar and inventory panel. It is retained as `bevy-interaction.png` in the same
validation directory. `title-client/dist/Growtopia.exe` was refreshed from this
release build and its SHA256 matches the build output:
`dc676d75b3e8561ef0299edac638eb561bfdc8ac60caadc0eb35e631042e41d4`.

The window smoke adds inventory HUD selection, shared cursor targeting,
server break/pickup/place, return and rejoin to the prior Bevy keyboard/menu
checks. Its scripted interaction setup aligns the collider inside one tile
before punching. A first straddling-cell setup correctly remained supported by
the neighboring floor and timed out; this is not evidence of a pickup failure.
The window smoke calls the selection/request path programmatically. It does
not establish physical mouse input timing or native runtime parity.

## Deliberate differences and remaining gaps

The inventory panel, camera HUD boundaries, immediate zoom and static drop
presentation are reconstruction UI choices, not recovered native layout or
animation. Selection survives replacement snapshots while its stack exists;
native resets selection to18 on snapshot. Depleted selection falls back to18.
Malformed/duplicate snapshot records fail rather than being silently skipped.

Ordinary placement covers a bounded list of actions without tile extras.
Unsupported seeds, doors, locks, machines and special actions fail explicitly.
Later passes implemented damage packets, crack timing and ordinary punch/build hands and puffs; see [current feedback slice](punch-effects-implementation.md). Punch/placement audio,
equipment reach/reload, display-box/permission pickup paths, illegal-item
filters, equipment application, gem balance and full inventory operations
(drop/trash/dialogs) are pending. Unknown object modifications/removals are
ignored without reward; requested unknown UID is an explicit error.

Unacknowledged pickup requests retry after one second; this is a rewrite
policy. At most16 overlapping candidates are considered per movement update.
Native object scale/appearance gating and full eligibility are not reproduced.
The private listener's immediate breaks, drops, protection and notification
order remain fixture rules, not historical client authority.

Original assets, reference executable, saves and supplied server source/data
were left unchanged. New source remains MIT; no dependency changes were needed.
Original client runtime comparison remains deferred by prior user direction.
