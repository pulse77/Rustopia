# Synthetic modern 5.59 private-server validation fixture

`title-client/scripts/modern559-build-fixture.ps1` copies the supplied C++ listener's
source and item-decoder headers into a **new** `title-client/validation/modern559-*`
directory. `modern559-patch-fixture.py` checks each insertion point occurs exactly
once and only accepts that isolated `fixture-source` path. It does not modify
`GrowtopiaServer/server`, its data, either original client, or either catalog.
The executable links the supplied ENet sources and preserves their license.

This is a test fixture for the Rust implementation's modern wire handling. It is
not the modern official server, recovered server logic, or native-client parity.
Existing legacy fixture serializers and probes are not acceptance tests for this
patched modern dialect; their fixed legacy expectations deliberately differ.

## Build and run

From the workspace root in PowerShell:

```powershell
./title-client/scripts/modern559-build-fixture.ps1 -OutputDirectory "$PWD/title-client/validation/modern559-my-run"
./title-client/scripts/modern559-run-fixture.ps1 -FixtureDirectory "$PWD/title-client/validation/modern559-my-run"
# Later, stop only that script's verified executable/PID:
./title-client/scripts/modern559-run-fixture.ps1 -FixtureDirectory "$PWD/title-client/validation/modern559-my-run" -Stop
```

The listener binds UDP127.0.0.1:17236 and HTTP127.0.0.1:17237, with CRC and ENet
compression on. The runner checks both ports before starting, uses a hidden
window, records the owned PID, and checks executable identity before cleanup.
Default join stage is `all` (map, inventory and avatar). The root task owns Rust
client launch and end-to-end results; starting this fixture alone verifies only
startup/binding.

The read-only assets directory and catalog source are
`GrowtopiaServer/GrowtopiaGame` and its main `items.dat`. The patched listener
sends original modern catalog bytes rather than its legacy adapter's payload.
For this source: version26,23617 records,6685188 bytes,native hash3865452893,
SHA-256 `8002e037237735170ebc0d5b6210d8e4904cf9f460006db38d9494b570cdce3c`.
That is intentionally distinct from the native captured catalog's advertised
hash966734738. Required-media validation must use the selected catalog's real
assets; this fixture does not disable the Rust media gate or substitute hashes.

A newly built fixture also accepts version 27. Pass `-Items` and `-Assets`
to the runner to select the catalog and server media root. For example,
`-Items ./gameFiles/items-5.59.dat -Assets "$env:LOCALAPPDATA/Growtopia"`
serves the workspace v27 catalog (16,434 records, hash966734738). Use
protocol 5.59 and that same item file in the Rust client. The sampled v27
setup passed item validation but stalled on media validation. Its matching
archived texture and weather files got the probe as far as the missing
`audio/mp3/choir2.mp3`, which the local listener returned as HTTP 404.

## Source changes and synthetic policies

- Guest login advertises5.59/protocol227 on the Rust side. The listener accepts
  its existing guest fields and selects
  `OnSuperMainStartAcceptLogonHrdxs47254722215a` for5.59. Internal `proto=15`
  acceptance metadata remains the supplied listener's setting; it is distinct
  from the advertised client protocol227.
- Inventory snapshots serialize a u16 stack count instead of u8.
- World version27 uses flags64,5 opaque zero pre-tile bytes,ordinary tile streams,
  then36 opaque zero suffix bytes. These values are fixture policy: byte shapes
  match the captured layout without claiming the unknown fields' meanings.
- Locks serialize8 additional opaque bytes after their access list (`u32 1,u32 0`)
  and recognize captured ID9640 as a world-wide lock. Native captured dialogs call
  that ID My First World Lock; the selected offline catalog labels it differently.
- World-entry resets the fixture's ephemeral object ledger to empty/UID0, with an
  explicit diagnostic log. This intentionally limits map entry to the supported
  captured-empty-world model. New spawned drops then use the existing sequential
  UID logic. Initial nonempty modern object tables and persistence across world
  entry are not tested or claimed.
- Each entry gives up to20 Dirt,4 Lava Seeds,4 Cave Background Seeds and1 Cargo
  Shorts,subject to the existing inventory limits. A lock at(49,24) is assigned
  to the joining guest and a Sign at(52,24) contains fixture text. The client
  initially spawns around(50,24). This single-client scene is regenerated at entry.
- `validate_world` returns TEST existing/available0; other names unavailable-1.
  Only TEST is joinable. This fixture does not validate arbitrary new worlds.
- Existing deterministic breaking, placing, collection, seed planting, chat/admin
  commands, death/respawn and authoritative inventory reconciliation remain.
  Their server timing/drop/growth policies remain synthetic.
- Modern-style sign editing returns a serialized tile update for the fixed sign.
  Lock dialogs use `lock_edit`/`checkbox_public` and map to the existing permission
  handler; Public/Private means build/break permission, not ownership removal.
- Drop/trash dialogs map to the supplied listener's inventory commands. Self
  wrench returns a minimal dialog. Clothing subtype10 returns the captured
  all-zero clothing vectors plus final vector[0,1,0] pattern; it is a narrow
  removal fixture,not a general equipment server.
- Updated fixture builds support `action|store` and category `action|buy` with a
  minimal `OnStoreRequest`. No product purchase, payment,gem deduction or external
  browser flow is implemented. No transactions leave localhost.

All server traffic captures remain in the ignored validation directory. They can
contain guest names and chat; do not publish them wholesale. The retained source
hash manifest identifies copied/modified translation units. The source patch
script is the exact reproducible record of fixture changes.

## Validation status

The isolated listener compiled successfully with GCC/G++ and started on the two
loopback endpoints. Startup reported the raw modern catalog version26/hash3865452893.
Rust-client media/download checks and action-by-action end-to-end results belong
to the root task's validation report and must be reported separately from this
fixture's successful build/start. No original Growtopia client was launched by
this fixture task.
