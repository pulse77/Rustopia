# Progressive block breaking

Implemented2026-10-10 in the existing Rust client and supplied private listener.
Static provenance: `block-breaking-research/README.md` and retained Ghidra results.
No original client was launched for this implementation.

## Behavior

The client accepts ordinary subtype8 tile-damage increments, keeps the tile solid,
caps damage at its modern item durability and renders the original
`game/crack.rttex` cells with native health-fraction selection and half opacity.
The damaged layer is foreground when present, otherwise background. Independent
tiles retain independent damage. Placement and removal clear damage.

The deadline is refreshed by each received increment using item reset seconds.
Session updates clear expired damage and invalidate the scene, restoring clean
pixels while idle without another punch or a reset packet. Expiry uses the
recovered strict `deadline < now` comparison. Damage is runtime state and is
not added to network world serialization.

The listener extracts durability/reset from the common prefix preserved by its
modern main `items.dat` adaptation, accumulates per-tile damage and broadcasts
subtype8 before removal. At the threshold it then broadcasts subtype3 removal
and the existing single matching-item drop. Inventory is unchanged by partial
damage. Its clock is monotonic and the next punch resets expired server damage.
Placement and removal also clear server damage. Missing or zero durability is
explicitly rejected; no one-hit fallback is invented.

The private fixture chooses fist increment6, consistent with the supplied wiki
counts and raw Dirt18/Rock60/Crystal90 thresholds. This is **fixture policy**,
not a recovered official server constant. No pickaxe multiplier/status effect
has been invented. Special extra/tree damage behaviors, authoritative late-join
damage synchronization, official server drop/equipment rules and native runtime
parity remain outside this implementation.

## Server source and build

`GrowtopiaServer/` is excluded from repository publication. Local changes to
`server/gameplay.hpp`, `items.hpp`, `main.cpp` and `self_test.hpp` are retained as
`block-breaking-research/private-server-progressive.patch`. For a matching
unmodified supplied server tree, run `git apply --check --ignore-space-change`
on that patch before applying it with the same whitespace option (the supplied
source uses CRLF). Do not apply it again to this workspace's already updated server.
Its hunks include the production handler, metadata plumbing, wire probe and
deterministic regression checks; no supplied database/assets are embedded.

The listener was built separately under
`title-client/validation/block-breaking-build/listener.exe`, tested and copied
to the ordinary local `GrowtopiaServer/server/login-listener-items.exe`.
The release client is rebuilt at `title-client/dist/Growtopia.exe`.
Restart an already-running private listener to load the changed executable.
Use the main modern database with `--gameDir ".../Growtopia v2-994"`.

## Verification

- Rust tests cover cumulative damage, caps, invalid increment/coordinates without
  partial mutation, foreground/background selection, reset/deadline refresh,
  expiry equality, removal/placement clearing and no predicted map/inventory edits.
- Original-asset rendering checks distinguish first/second damage pixels and
  require expiry to restore exactly the clean canvas. Captures are generated
  at `title-client/target/dirt-crack-first.png` and `dirt-crack-second.png`.
- C++ self-tests cover Dirt3, Rock10, Crystal15 hit thresholds, ordered final
  damage/removal/drop packets, no premature drops, timed recovery and layers.
- Production item startup check decodes modern v26/16,434 records and adapts its
  client-facing payload successfully.
- Isolated TCP/ENet interaction validation at
  `title-client/validation/world-8f592bf1d9384ac2a0d50fcadeb47dbf` logged
  Dirt6/18 then12/18 then third-hit removal, followed by successful movement,
  pickup, selection and placement. Inputs were the main modern `items.dat`;
  fixture validation replies were added only to a copied server source.

These are reconstruction/fixture checks, not official server interoperability
or original-client behavioral parity.
