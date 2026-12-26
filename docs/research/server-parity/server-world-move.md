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

## Rust client

`client/src/network/session.rs` (update 4) now loads a map it did not request while a world is
open: the old world's players, windows and callbacks are dropped, then the spawn follows as after
a join. On the world menu, where the original has no game GUI, the map is ignored.
Checked by the unit test `a_server_can_move_the_player_to_another_world_without_a_request` and by
`curse_moves_player_to_hell` against the C++ server (2026-12-21). Not compared with the running
original.

## Joining the world the player is already in (live 5.63, 2026-12-26)

Measured by sending `join_request` packets by hand while the client kept its world.

| `name|` | Result |
|---|---|
| `WORLD|ID` (any case, with or without `invitedWorld`) | `OnSetPos` to that door after about 0.17 s; no map |
| `WORLD` | `OnSetPos` to the main door; no map |
| `WORLD:ID` | "Sorry, spaces and special characters are not allowed in world or door names." |
| `|ID` | another world (START1) |

From the world menu `WORLD|ID` loads the world and starts the avatar at that door.

`door_edit` replies: on an existing door a new ID was ignored without a message 1.0 to 1.6 s after
the last saved one, and saved after 2.05 s or more. Another door could be saved 1.0 s later. The
delay between the window and the reply did not matter. A door placed 0.2 s earlier took no ID and
one placed 4.5 s earlier did; that this is the same 2 s limit is inferred. Replies without an open
window were mostly ignored.
