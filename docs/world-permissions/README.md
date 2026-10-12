# World permissions

Implemented 2026-10-12 in the existing Rust client and, at the user's explicit
request, its supplied private-server fixture. Original game binaries/assets
and supplied data files are unchanged. Server edits are retained in
`title-client/server-patches/world-permissions.patch`, since supplied server
source is excluded from the repository. The runtime remains standalone Rust.

## Implemented rules

- User ID governs breaking both layers, placement, seeds, special modifying
  requests and pickup. Rust refuses before requests, hand/seed feedback or
  pickup timers. The server checks before damage, harvesting, tile or inventory
  edits, object creation/removal, and `/drop`.
- Own lock, then parent lock, then world lock controls access. Owners, listed
  users and public locks permit building; unowned areas allow it. A public door
  permits passage without granting access under a private world lock.
- Bad parents or non-lock references fail closed. Server authority comes from
  the session identity, never the packet's claimed actor or guest name.
- Only owners can remove a lock or save its public/access settings. The private
  server's wrench dialog grants/revokes user IDs and broadcasts checked subtype5
  state. The dialog is private-server UI, not recovered official wording.
- World Lock242 placement sends complete lock state and an inventory snapshot.
  Other recognized lock IDs participate in resolution; their special placement,
  guild/rank behavior and small-lock region creation remain unimplemented.
- Rejected edits receive unchanged tile and inventory replies to reconcile
  native prediction. This fixture response policy was checked in the patched
  native runtime: denied punches and placement left the same connection alive.

The server has one in-memory TEST world and temporary, server-assigned guest
identities. Account/world persistence and production authentication are outside
this fixture. Local fixture/admin commands remain privileged test setup.
Full item-specific permission and native protocol parity are not established.

## Evidence

Windows authority is `/WindowsGame/Growtopia v2-994/Growtopia.exe` in Ghidra
project `GrowtopiaReversal-v2.994`. REA skill guidance was applied; retained
Ghidra results supplied behavior, not a new REA dossier. Existing Windows
[1402928b8](../door-collision-research/evidence/static/1402928b8.c),
[1402972f0](../door-collision-research/evidence/static/1402972f0.c), and
[14027c04c](../door-collision-research/evidence/static/14027c04c.c) establish
permission precedence, signed owner/public/access membership and lock IDs.
Android ABI offsets were not transferred. Three verified permission/reconnect
bookmarks were saved on that explicit Windows program; see
[annotation results](evidence/ghidra-annotations.json).

The user's [green-key screenshot](evidence/native-owner-green-key.png) was an
owner scene. [Server lines](evidence/native-owner-server-log.txt) record
owner702=user702 and an accepted dirt break, explaining that observation.

Only patched `Growtopia.debuggable.exe` was used for live comparison. The
read-only helper verifies process path, module identity and fresh ASLR base.
[Native denied snapshot](evidence/native-denied-state-after-user-test.json)
records PID33040, base0x7ff747520000, user704, owner999, empty access, and public
flag0x80 on the second vent. These addresses are historical, not constants.
App global RVA0x40a730=0x14040a730-0x140000000; runtime global0x7ff74792a730.
Pointers were read live; tile stride0x80 and catalog stride0x378/stored IDs were
checked by `docs/door-collision-research/read-native-collision.py`.

The user confirmed that only the public second vent allowed passage, and
reported reconnecting after denied punches. Refusal traces contain no malformed
packet errors or explicit application kicks. New schema-discovered Ghidra HTTP
decompilation is retained for [1401c8860](evidence/1401c8860.c) and
[1401c5c08](evidence/1401c5c08.c). The existing event loop1401c5778 schedules
2000ms **reconnection after a disconnect event**. This does not prove a two-second
per-edit response timeout. The underlying cause of the earlier disconnect is
not established by these static routines.

After adding unchanged subtype5 tile/subtype9 inventory replies, Computer Use
entered the already-authenticated TEST selector, punched dirt49,25 twice, gave
five Dirt blocks via the local fixture command, selected Dirt and tried placing
at49,24. Physical key events were needed for the native custom chat field;
Unicode `type_text` did not insert text. No authentication dialog was automated.
[Final frame](evidence/native-denied-after-reconciliation.png) shows the red key,
refusal, empty target and stack5. [Live raw state](evidence/native-denied-final.json)
confirms user701, owner999, unchanged dirt49,25=2 and empty49,24=0. The helper's
new bounded `--tile X,Y` option adds those exact targets to the existing probe.
[Server trace](evidence/native-reconciliation-server-log.txt) records both
refused punches and the placement, unchanged-state replies and further packets
on the same endpoint56191 through20:55:32 local server log time, over40seconds
after placement20:54:51. No disconnect/reconnect occurred in this tested slice.
This validates the observed fix; it does not prove a native edit-response timer
or complete native denial presentation, timing or long-session parity.

The user independently confirmed on2026-10-12 that the updated native fixture
refuses both placement and breaking, with no disconnect after punching a block.

## Checks and workflow

- `cargo test --locked`: 139 passed. Release build passed and
  `title-client/dist/growtopia-rs.exe` was refreshed.
- C++ policy checks pass for forged IDs, atomic denial, both layers, seeds,
  harvesting, pickup/drop, malformed references and lock lifecycle.
- [Two-peer result](evidence/network-result.json) and
  [stdout](evidence/network-stdout.txt) cover normal lock placement, forged
  edit/pickup/dialog rejection, grant/revoke/public, owner-only removal and
  unlock broadcasts against an isolated regular supplied server.
- [Door result](evidence/door-probe-result.json) and
  [stdout](evidence/door-probe-stdout.txt) cover all five modes and direct
  packets bypassing Rust's guard. These establish fixture interoperability.

Run against fresh disposable listeners:

```powershell
cargo test --locked --manifest-path title-client/Cargo.toml
cargo build --release --locked --manifest-path title-client/Cargo.toml
./title-client/scripts/validate-world-permissions.ps1
./title-client/scripts/build-door-fixture.ps1 -FixtureName door-fixture-permissions
./title-client/scripts/validate-doors.ps1 -FixtureName door-fixture-permissions
```

Native scene listener is at127.0.0.1:17091; regular gameplay listener is at
127.0.0.1:17330. `/doors denied` and `/doors owner` are controlled fixture commands
requiring a rejoin. Passed synthetic checks or one native snapshot cannot
establish complete native timing or protocol parity.
