# Client seed splicing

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
