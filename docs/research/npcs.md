# World NPCs

`client/src/npcs.rs` ports `ClientNPCList`: ghosts, ghost jars, bees, tentacles, blaster shots, the
pinata and the turkeys. `client/src/projectiles.rs` holds the three types with a class of their own:
the turkey boss, its feathers and the beach enemy. The rules are the same in 5.43 and 5.63.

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
| 10 | Attack; only the turkey boss reacts |
| 11 | Preparing to attack; nothing reacts |

This list was previously read as "motion tracks" in `world.rs`.

## Contact and punches

- Blaster shots kill a vulnerable avatar. The client then sends `action|respawn_spike` without tile
  lines, because no tile was touched.
- Tentacles bump the avatar (`OnGrowgaBump`): hurt, and thrown away at the bumper speed.
- A fist reaches pinatas and turkeys within 64 px. Ghosts need the hand item 6086 with the back item
  3714. An NPC that takes a touch keeps it from the tile. A touch outside the map does nothing.

## Who decides what

Confirmed in 5.63 unless marked. The server creates, moves (by target and speed) and removes every
NPC and shot. The client decides only two things: that the **local** avatar touched something, and
that a punch reached an NPC (event 8). It never announces a catch, a hit on a block or a hit on
somebody else.

| Shot | Moves | Ends | Touching the local avatar |
|---|---|---|---|
| Blast (8), trickster (15), Update `140822a20` | angle = speed field, `int2` px/s | by the server | `action\|respawn_spike`, no tile lines |
| Turkey feather (17), `1409f4a40`, `1409f4420` | angle = speed field, `int2` px/s, turning `int1` x 45 degrees a second | after `target x` seconds, by itself | nothing |

No shot tests tiles. A hit by a feather, if any, is the server's to announce.

### Turkey boss (16), vtable `141676a90`

- GotPacket `1409f40e0`: events 2, 3, 5 and 10 set everything. Event 9 sets the target and speed, sends
  out emitter 0x80, flashes for 0.5 s, and moves a quarter of the way to the new place, or all of it
  when that is more than 32 px away (`14154bc50`, `14152aaf0`).
- Update `1409f4980`, Move `14081f7e0`. Render `1409f44d0`: `game/bb_page1.rttex`, 8 by 8 cells, pose
  from `int2`. The flash alternates every 100 ms between (235,255,255) and (235,52,52): the curve is
  built at `140033d70`, read by `1409f3f60`, and its wrap at 1.0 (`140cf9ac0`) keeps 1.0 as it is.
- Punch `1409f42f0`: any gear, within 64 px. Die `1409f3eb0`: emitter 0x80 at angle 5, particle 0x5a.

### Feather (17), vtable `141676a30`

GotPacket `1409f42a0` takes event 2 only. Render `1409f46e0`: emitter 0x5ba on every frame, and
`game/particles10.rttex` cells (18-19, 6) flying straight or (7-10, 8) curving. Another `int1` has no
pictures in the original (it would divide by zero); we draw nothing. It takes no punch (`1409f43e0`).

### Beach enemy (19), vtable `1416741e8`

Ten sprites swarm around it: constructor `14081f100`, GotPacket `14081f5e0`, Update `14081fa80`, Render
`14081f8f0`. While `int1` is above 0 it bumps an avatar whose centre is within 8 px. It takes no punch.

## Catching ghosts

Item names and types were read from the installed 5.63 `items.dat` (v27).

1. **Seeing them**: face item 3710 (Spectral Goggles) or 4552. Without it ghosts are nearly invisible.
2. **Pulling**: the Neutron Gun (3716) and the Neutron Power Glove (6086) need the Neutron Pack (3714);
   otherwise the client says "Equip a Neutron Pack!" and sends nothing. The beam is particle 0xc0.
   The gun sends an ordinary fist tile change, and is the one hand item for which it is sent on
   empty tiles too (`14057d49b`). That this is how the server learns of the beam is an inference.
   The glove also sends NPC punches (event 8) at any ghost but the boss (`140821550`).
3. **Movement**: the server answers with event 3 or 6. `int1` and `int2` pick the ghost's picture.
4. **The trap**: a Ghost Jar (3720) is NPC type 2, the Ghost Trap (6082) type 10. It shakes for 2 s, opens,
   sucks for 5 s, and breaks (`audio/punch_glass.wav`).
5. **Caught**: event 4 removes the ghost and the jar, with particle 0x2c unless `int2` is 4. The boss
   ghost stays. The full jar (3722, 6080) and any message come from the server as for any item.

The two suction helpers are GetSuckDotParticleTypeForNPCID `140680090` and GetSuckBarParticleTypeForNPCID `14067ffc0`.
They take an **NPC type**, not an item: 2 gives 0xc1 and 0xc2, 10 gives 0xef and 0xf0 (maps built at
`1406670e0` and `140666eb0`). They are only called from `140822a20` and `1408235a0`, so jar and trap
are the whole family. The Ecto Pack (1960) and the Ghost Charm (3750) have no part in this code.

## The hit sound

OnGotPunched `1403c2a60` is called by OnNPCHit `14050f2a0` and OnProjectileHit `1405103a0`. Those are
called only from the PVE_NPC and PVE_Projectile code (`140624970` to `140627ca0`), whose manager does
nothing below server protocol 999999. No shot of packet 34 reaches it, so there is no missing sound.

## Type 21, NPCs described by files

XmlClientNPC (vtable `141676fe0`) draws a file of `GameData/NPCRenderers`. `npc_renderers.rs` reads
the files; `npcs.rs` connects them to the packet. No protocol check stands in front of it: the factory
`140823d20` makes one for any Add or list row of type 21.

- The low byte of the first integer is the file's number (UpdateRenderOptions `140a03d00`,
  GetNPCTypeStringById `140a1e320`). An unknown number draws nothing.
- `OnSetNpcXMLIndexes` (`140b0d6a0`) brings the numbers: names split by `|`, counted from 1, laid over
  the numbers known so far (SortIndexFromServer `140b0c310`). The live server sent this call in the 5.59
  capture. From server protocol 214 on (`140a1ecd1`) the client first numbers its own files by name in
  byte order (SortIndexByName `1405a9790`).
- Update `140a039c0` runs the list `Update`, Render `140a03730` the list `Render` (and `OnHit` after event
  9), Die `140a03360` the list `OnDie`. `RenderInFront` is never run.
- The packet names no state, and machines marked `ServerOnly` never advance in the client
  (`140a14280`), so animations and sprites bound to a state do not show.
- `HiddenObject` draws the item in the variable `intval2`, the packet's second integer. Filling that
  variable, `ItemIdRender` and the health bar were read in 5.43 only, unverified in 5.63.

No capture of a type 21 packet exists, so which files the live server uses this way is unknown.

## Not ported

- Type 21: the particle systems of its files (`HealingAura`, `PlayerShield` and others draw nothing
  else), and event 9, which only matters to a file with an `OnHit` list. None has one.
- The deaths of the small turkeys and the trickster use the newer emitters
  ([parked-particle-v2.md](parked-particle-v2.md)).
- Read in 5.43 only: the puke's mouth position, the sick face and the popcorn bag of event 5. Its
  kinds are in `npc_effects.rs`: popcorn (`1403dfc00`, `1403e73c0`), puke (`1403dfc30`, `1403dfc50`),
  burps (`1403dfb60`, `1403e0e90`) and swimming, dispatched at `1405504bb`-`140550611`. Pow stones
  (`1405504e2`) kill the local avatar while it burps.
- A comparison with the running original. In our client on the C++ server the jar and pinata were seen
  drawn and the ghost slimed the player; the ghost's own sprite was not seen. The boss, feather and
  beach enemy have unit tests only.

## Server notes

`/ghost` on our C++ server sends no packet because its character-state bit was unconfirmed. In the
client it is bit 0 of packet 20's state (`NetAvatar::m_flags & 1`), which makes deadly tiles harmless.

## Tests

`client/src/npc_tests.rs`, `client/src/projectiles_tests.rs`,
`pow_stones_kill_only_the_local_avatar_while_it_burps`, `npcs_arrive_take_punches_and_kill`, and the live case
`a_pinata_arrives_and_takes_a_punch` in `server/integration.py`.
