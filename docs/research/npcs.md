# World NPCs

`client/src/npcs.rs` ports `ClientNPCList`: ghosts, ghost jars, bees, tentacles, blaster shots, the
pinata and the turkeys. The rules are the same in 5.43 and 5.63.

5.63 addresses: Add `140820370`, Die `140820770`, GotPacket `140820fc0` and `140821220`,
HandlePlayerPunch `140821550` and `140821870`, Render `140821910`, Update `140822a20`,
SendNPCPacket `14056a7c0`, HandleNPCEvent about `140550390`.

## Game packet 34

Header bytes: +1 NPC type, +2 NPC ID, +3 event. Body: position +0x18, target +0x20, speed +0x28,
two integers +0x2c and +0x30.

| Event | Meaning |
|---|---|
| 0 | Full list. Rows of type, ID, position, target, two integers, speed; type 0 ends it. |
| 1, 7 | Removed, died |
| 2 | Added |
| 3 | New target; the NPC keeps its place |
| 4 | Ghost captured; the type byte holds the jar's ID |
| 5 | Effect on a player |
| 6 | Moved at once |
| 8 | Sent by the client: a punch, with the hit point and the avatar's centre |
| 9 | Hit |

This list was previously read as "motion tracks" in `world.rs`.

## Contact and punches

- Blaster shots kill a vulnerable avatar. The client then sends `action|respawn_spike` without tile
  lines, because no tile was touched.
- Tentacles bump the avatar (`OnGrowgaBump`): hurt, and thrown away at the bumper speed.
- A fist reaches pinatas and turkeys within 64 px. Ghosts need the hand item 6086 with the back item
  3714. An NPC that takes a touch keeps it from the tile. A touch outside the map does nothing.

## Not ported

- The pow stones do not kill a local avatar that is burping (action 26) yet. The other kinds of
  event 5 are in `npc_effects.rs`: popcorn (`1403dfc00`, `1403e73c0`), puke (`1403dfc30`,
  `1403dfc50`), burps (`1403dfb60`, `1403e0e90`) and swimming, dispatched at `1405504bb`-`140550611`.
  The puke's mouth position, the sick face and the popcorn bag come from 5.43 only.
- The turkeys' emitters ([parked-particle-v2.md](parked-particle-v2.md)). The ghost machine's
  suction (`1408232b4`) is drawn.
- A comparison with the running original. In our client on the C++ server the jar and pinata were seen
  drawn and the ghost slimed the player; the ghost's own sprite was not seen.

## Server notes

`/ghost` on our C++ server sends no packet because its character-state bit was unconfirmed. In the
client it is bit 0 of packet 20's state (`NetAvatar::m_flags & 1`), which makes deadly tiles harmless.

## Tests

`client/src/npc_tests.rs`, `npcs_arrive_take_punches_and_kill`, and the live case
`a_pinata_arrives_and_takes_a_punch` in `server/integration.py`.
