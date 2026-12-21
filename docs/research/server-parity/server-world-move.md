# Server-initiated world moves

Rule (user decision, 2026-12-20): the C++ server follows the reference server and the real
5.63 client. It does not work around limits of the Rust client; Rust-client gaps are fixed in
the client.

## What the reference server sends

A mod curse (`GameServer::ApplyPlayModToPerson @004fb950`, playmod 0xd), a mod `/pull`
(`ProcessMODCommands @0053fa60`) and similar moves on the same server go through
`EnterLocalWorld @0053ba10` -> `GameWorld::CanEnterWorld` -> `GameWorld::AddClient`
(player-session.md section 4). That is the ordinary join sequence (world map, spawn and the
entry lines), sent without a `join_request` from the client. A different server would use
`OnSendToServer` (`TransitionToWorld @0053bf50`); this server is one process.

## What the 5.63 client accepts

- 5.43 (named decompile, `GameLogicComponent::ProcessTankUpdatePacket` case 4,
  `GameLogicComponent.c` 16396+577): `KillGenericDialogMenu`, server time, then
  `InitNewWorld(world exists)` and `World::LoadFromMem`. The only guard is that the game GUI
  (`ConsoleLogParent`) exists; there is no check that the client requested a join.
- 5.63 runtime dump (`Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin`, objdump, Ghidra
  MCP timed out): case 4 at `0x140566b6f` sets the server time from the peer RTT, reads the
  extended data (empty -> "MapData is empty!" and exit), logs a version below 28 and then calls
  `0x1405470f0` with the packet. That function is a generic event dispatcher (FNV lookup of one
  event id, every listener called with the packet). No branch tests join state.

Confirmed: the 5.63 dispatch loads map data whenever it arrives. Inferred, not traced: the
listener behind `0x1405470f0` performs the 5.43 `InitNewWorld`/`LoadFromMem` steps.

## Known Rust-client gap

`client/src/network/session.rs` rejects a map it did not request ("unsolicited world data").
Server-started moves (curse, cross-world `/pull`) therefore disconnect the Rust client. Rust
tests that reach them are marked as known client gaps until the client is fixed.
