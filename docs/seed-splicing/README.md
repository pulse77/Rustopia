# Seed splicing

Update2026-10-17: the current server now loads748 wiki-mapped seed pairings,
with33 unresolved/conditional rows retained for review. The launcher uses17350;
17340 is the preserved older one-recipe listener. See
[recipe import and current usage](../splicing-recipes/README.md). The original
single-recipe stage below is retained as historical evidence.

## Local server update (2026-10-17)

The local server now supports the captured recipe in either order:
**Lava Seed5 + Cave Background Seed15 -> Lava Rock Seed381**.
This is an explicit recipe table, not a complete official recipe database.
Other pairs receive an explanatory rejection without consuming seeds.

Run the normal `run-rust-2.994.bat` launcher. It starts/reuses the updated
`GrowtopiaServer/server/login-listener-splicing.exe` on **127.0.0.1:17340**
(media17341), and launches the already rebuilt Rust client against it.
`title-client/run-seed-test.cmd` uses the same current listener now.
An already open client on17330 must reconnect by relaunching with the updated
launcher. The old listener on17330 was left running so its in-memory world and
inventories are retained;17340 has a separate fresh TEST world.

To try the supported recipe in TEST, send `/give 5 1` and `/give 15 1` in chat.
Plant either seed above solid ground, then select the other and use it on that
tree before it matures (the two input seeds have31-second catalog growth).
The resulting Lava Rock tree uses the catalog's68-second duration.

The changes are applied to the supplied server source and retained as
`title-client/server-patches/splicing.patch`; the original stage is backed up
under `title-client/validation/splicing-before/`. The startup script applies the
patch idempotently, checks build freshness, runs the self-test, and refuses to
discard an older running splice server's in-memory state.

The handler validates access, tree identity, recipe/result metadata, growth
state and inventory before mutation. It consumes only the second seed, resets
age/damage, broadcasts a subtype5 tree replacement, and sends subtype13 removal
only to the actor. The existing full inventory snapshot reconciles the result.
Rejoin serialization and subsequent growth/harvesting use the replaced seed ID.
Four fruit matches the captured splice; rejecting mature trees and deterministic
harvest rewards are fixture policies, not recovered official server simulation.

The main modern `Growtopia v2-994/items.dat` was decoded directly: version26,
SHA256 `0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a`.
All ingredient words in that catalog are zero, so no recipe was inferred from
them. The recipe is instead bound to captured modern TX264/RX268-269. This does
not establish that every modern recipe exists in2.994.

Server self-tests pass both input orders, consumption and routing, result tile
bytes, growth reset/maturity/rejoin, repeat attempts, missing seeds/metadata,
locked tiles and mature/non-tree rejection. The explicit isolated Rust test
`splicing_live_two_clients_and_rejoin` passed over ENet on17342: planting,
unsupported-recipe rejection without consumption, successful splicing, both
clients seeing the result, the observer retaining their own seeds, and age and
inventory surviving leave/rejoin. Production media validation is deliberately
outside this headless protocol test. Server logs are retained locally under
`GrowtopiaServer/server/logs/session-2026-10-17T11-23-12.681Z-pid1760/`.
The Rust suite passes178 tests with5 opt-in tests ignored. The existing Rust
release needs no runtime code change for this server update; the new Rust test
is compiled only in test builds. Native runtime parity remains pending.

## Client implementation

Updated 2026-10-17. The default Rust 2.994 profile now permits action19 seeds
on a tile with a typed Tree extra, matching the existing modern-profile path.
Select a second seed and click the nearby planted tree. Existing lock access,
inventory availability, reach, frozen/dead state and 200ms reload checks apply.
The ordinary seed-flight feedback is reused.

The request is subtype3 with the selected seed ID and target tile coordinates.
It does not consume inventory, choose a recipe, replace the tree or reset growth
locally. Subtype13 inventory removal and subtype5 serialized tile replacement
remain independent authoritative responses. The replacement reader installs
the returned seed ID, elapsed age, flags and fruit count and rebases its clock.
Missing/rejected replies leave inventory and tree identity unchanged.

## Windows evidence

The existing `GrowtopiaReversal-v2.994` Windows program was confirmed through
Ghidra MCP on 2026-10-17: `/WindowsGame/Growtopia v2-994/Growtopia.exe`,
x86-64 PE, image base `140000000`. The original executable is the authority;
no Android or 5.59 layout was transferred to this legacy path.

- `1401bb140`: the occupied-foreground branch checks seed predicate
  `1401ab618` and planted-tree predicate `14028f024`, then reaches local build
  `140244d94` when the reload check permits it. See the retained raw
  [cursor decompilation](../interaction-research/evidence/windows-cursor-interaction.json)
  and the [focused excerpt](evidence/windows-cursor-interaction.c).
- `1401ab618`: fresh Ghidra decompilation confirms action `0x13` (19), plus
  a separate action112 seed-carrying sucker branch. This implementation covers
  ordinary seeds; sucker interactions remain outside this slice.
- `14028f024`: fresh decompilation confirms an existing extra pointer at
  tile+0x28 and type byte4 at extra+8. Odd item IDs alone are insufficient.
- The occupied branch also has a special foreground610 path. This change
  enables ordinary planted trees only; it does not implement that special case.
- Subtype5 replacement uses the recovered network tile reader; subtype13
  changes inventory independently. See [tree evidence](../seed-growth-research/README.md)
  and the existing replacement/inventory handlers.

A verified Seed splicing bookmark was saved at `1401bb140` in the explicit
Windows program. Ghidra supplied the fresh predicate evidence; REA did not
return a function dossier in this pass. The source executable was unchanged.

## Checks and limits

Session tests cover a synthetic legacy splice response in both inventory/tile
reply orders, last-seed selection reset, returned tree age/fruit, seed-flight
feedback, cooldown, no speculative mutations, same-seed requests, locked and
out-of-reach trees, and rejection of occupied non-trees (including odd seed IDs
without a tree extra). IDs3/5/7 in that test are synthetic protocol fixtures,
not a recovered splice recipe. The existing captured modern splice test remains.

No server source/data, recipes, metadata or proprietary assets were changed.
The documented private seed fixture rejects occupied placement, so it cannot
produce a successful splice without separate server work. A connected server
must support recipes and emit the authoritative responses.

No native client was launched and no live-memory probe or matched native splice
was performed in this pass. A splice-capable private endpoint and user-prepared
scene were initially requested for that legacy acceptance check; the user pointed
back to the available modern recordings. No new login/capture is needed to verify
the recorded modern splice. Static branch recovery and synthetic response tests
establish legacy client support, not full 2.994 gameplay parity.

## Recorded modern validation and build

The existing source recording was rechecked directly at
`%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.59-packets\20261014T225447848Z-pid24316`.
The SHA256s of `events.jsonl` and `packets.bin` still match the
[retained capture identities](../5.59-packets/20261014T225447848Z-pid24316/README.md).
TX264 requests Cave Background Seed15 on the existing Lava Seed5 tree at(57,22).
RX268 removes one seed; RX269 replaces the tile with Lava Rock Seed381,
elapsed age0 and fruit count4. These are modern observations, not a legacy recipe.

Validation on 2026-10-17:

- `cargo test --manifest-path title-client/Cargo.toml`: 178 passed,4 ignored.
- `cargo test --manifest-path title-client/Cargo.toml modern_full_capture_replay -- --ignored --nocapture`:
  passed with the existing private replay in the analysis directory:562 receive
  packets,2 worlds and the recorded planting/splice tree assertions.
- `cargo build --release --manifest-path title-client/Cargo.toml`: succeeded;
  copied the resulting executable to `title-client/dist/growtopia-rs.exe`.

Existing unused-code warnings remain. The replay opens no network connection
and does not validate native authentication, media or local physics.
