# Live private-server multiplayer

2026-10-10: the user explicitly requested multiple connected clients seeing and
interacting with each other, and smoke tests that enter gameplay directly. This
authorizes a bounded extension of the supplied private server, superseding the
previous client-only restriction for this feature. Existing game assets, item
data, world/save files and account data remain unchanged.

## Implemented server behavior

The supplied server already accepted eight simultaneous ENet peers, assigned
distinct IDs and broadcast gameplay tile/object updates and chat. It lacked
player replication. `session.hpp` now exchanges remote `OnSpawn` records between
the entering player and existing TEST players, using current positions. A
late joiner also receives each actor's latest velocity/facing/grounded snapshot;
transient movement action bits are cleared in that initial snapshot.

Subtype-0 movement is validated for finite position/velocity and world bounds,
retained for subsequent arrivals, and relayed to other players. The server writes
the actor's connection-assigned netID, replacing any client-provided identity.
The sender continues local simulation. Relaying retains ordinary animation and
action flags. The existing reliable channel-0 transport is retained.

`OnRemove` is broadcast when an actor exits to the selector, explicitly quits,
or disconnects. The world roster is erased before broadcasting and before the
session is destroyed. Rejoining sends fresh spawns without duplicate actors.
Map changes, drops, placement and chat remain shared; each actor has its own
inventory and only the collecting/placing actor receives the inventory change.
The server serializes competing pickup requests so one UID is awarded once.

This is the deterministic private TEST fixture, not a recreation of official
server rules. Listener binding remains loopback, capacity eight; accounts,
world persistence, additional worlds, anti-cheat, trading and player combat are
outside this change. Client equipment and special action parity retain their
previous limitations. No original Growtopia client was launched in this pass.

## Source and normal launch

`GrowtopiaServer/server` is supplied separately and excluded from Git. The authored
server changes are retained in `title-client/server-patches/multiplayer.patch`,
with an idempotent, context-checked application script. Only `session.hpp` and
`main.cpp` are patched; server data are not reset. Fresh-checkout setup:

```powershell
.\title-client\scripts\apply-multiplayer-server.ps1
.\GrowtopiaServer\server\build.ps1
.\GrowtopiaServer\server\run.cmd --http-port 17092 --gameDir ".\Growtopia v2-994"
```

The local server executable was rebuilt. Start two instances of
`title-client/dist/Growtopia.exe` with `--server 127.0.0.1:17091 --assets` pointing
at the supplied game folder, use distinct guest names, and join TEST. They see
each other and share ordinary world edits, drops and chat.

## Focused smoke test

`--multiplayer-probe` runs three independent real ENet connections through the
normal Rust Connection/Session paths. It skips UI navigation and selector visual
checks, directly issuing the TEST join when the protocol reaches the selector.
Necessary login, item and media gates still execute. Use only a fresh isolated
fixture because the probe deliberately changes TEST terrain:

```powershell
.\title-client\scripts\multiplayer-smoke.ps1 -ClientExecutable .\title-client\dist\Growtopia.exe -ServerExecutable .\GrowtopiaServer\server\login-listener-items.exe
```

Omit `-ServerExecutable` to build an isolated patched source copy. With an explicit
server executable the script copies it into a new validation directory; it never
connects to an existing listener or alters existing server data. Cold item/media
caches and captured frames are confined to that directory. Only processes owned
by the script are stopped. Optional port arguments select free loopback endpoints.

Live smoke acceptance covers mutual discovery, settled movement from the first
player before the second joins, relayed walking/facing, shared chat, damage6 and
damage12 before a third-hit break, shared object creation, simultaneous requests
for one pickup, placement with collector-only debit, a third client's current
world/roster snapshot, world exit/rejoin, and actual ENet disconnect cleanup.
Interpolation is stepped after transport polling, as in the real client. Only
interaction setup uses deterministic local position corrections; these are
test setup, not native movement observations. The capture uses original assets.

Completed live validation: `title-client/validation/multiplayer-82cc2e15f11e4daeb44db810348176e0/`
reported all three PASS markers and its three-avatar frame was inspected. That
run used an isolated compiled source copy. Source patch forward application and
idempotence were separately verified in an isolated roundtrip. Later production
binary validation is recorded in the final verification note below.

Metadata came directly from `Growtopia v2-994/items.dat`, modern version26,
16,434 records, SHA256 `0482DEC215C2A579E1DAB182016D0D11C7FE24EC73F53243E871795A66230B2A`.
The server's existing conversion supplies a compatible network catalog and the
client retains the checked modern gameplay catalog. No legacy file was used as
metadata authority. Windows 2.994 remains the behavior/protocol reference; these
live fixture checks do not claim original runtime parity.

Final verification: all 77 Rust tests passed; the release client and normal
server both built. The copied production server's `--self-test` passed. The
packaged `title-client/dist/Growtopia.exe` and copied normal server executable
passed the complete focused smoke in
`title-client/validation/multiplayer-85697bad40bb4484a408c503f26c5a08/`.
This second run used the normal listener without the synthetic validation reply;
the probe enters TEST directly and never waits for selector validation.
