# Anti-cheat in the old server

A plain summary of how the old server checked players, and how much of it this server does.
Numbers in **bold** are settings from the old `config.txt`; the reasons in quotes are the old
server's own log text. The step-by-step detail, with function addresses, is in
[player-session.md](player-session.md) (movement packets, "Type-0 validation") and
[world-tiles.md](world-tiles.md) (punches and pickups).

Sources: the old game server export (`HandleClientPacket @005b9050`,
`OnMovementPacket @0051ebf0`, `PlayerCanTravel_AStar @00597350`) and the comments in
`config.txt`. The labels say which: **code** means read in the decompiled server, **config**
means only the setting and its comment were read.

## The basic idea

The client tells the server where the player is, how fast they move, and what they punch.
A hacked client can lie, so the server checks each claim. Most failed checks do not ban at
once: they add **suspicion points**, and too many points in a short time gives a ban.
Honest players can look odd because of lag, so the old server tolerated a few hits.

## Movement and rubber-banding (code)

For each movement packet, measured from the last accepted position:

| Check | Result |
|---|---|
| NaN position or speed | Ban for 24 hours |
| Speed above **8001** | Logged as suspicious |
| Speed above **9000** | Ban for 24 hours, packet dropped |
| Player overlaps a solid block | Suspicion points ("on solid tile"), moved back |
| Step over **300** px (about 9 blocks) | Moved back, even when a path exists |
| Step over **700** px (about 22 blocks) | Moved back plus suspicion points ("moved too far") |
| No clear line and no walkable route | Moved back plus suspicion points ("astar shows move is bad") |

- "Moved back" means the server sends the client a position correction to its last accepted
  position: the rubber-band effect. If that position is solid too, the player is killed instead.
- The route check first tries a straight line of sight. Only if that is blocked does it search
  for a walkable route (A*), giving up after **300** steps. Walls therefore stop a player even
  on short moves.
- No suspicion points are given if a solid block was placed recently, so players are not
  punished for someone building in front of them.
- A dead player's position is checked the same way from where they died ("astar ghost fail").
- Mods are exempt from most of these checks.
- `max_movement_before_forced_jump_back` **18** is read from the config, but nothing in the
  server code was found to use it.

### Live check of single hops (2026-12-26, live 5.63 server, one world)

The route check was repeated outside the server and compared with hops sent to the live server.
The search goes left, up, down and right only, never down into a platform or against a one-way
block. It takes the first waiting tile with the least distance to both ends together, and it does
not drop tiles that wait twice, so open space uses up the 300 steps quickly.

The check explains 111 of 112 different hops, sent alone or inside instant flights:

| Hop | Live result |
|---|---|
| Clear line, or up to 297 steps | all let through |
| No clear line and 304 to 520 steps | 8 refused, 1 let through (351 steps; why is open) |
| No way at all, for example behind a locked door | 6 of 6 refused |

Refused hops only moved the avatar back to the last accepted position.

A diagonal step between two blocks that touch at a corner was refused too. There the straight line
runs exactly through the corner, so rounding decides; the client counts such a line as blocked.
With these rules an instant flight of 55 hops (about 1,000 blocks on foot), sent in one burst, was
let through completely.

Two later bursts of 45 and 34 unreliable hops stopped halfway, at hops accepted in other flights.
The server sent 32 and 5 corrections where 34 and 6 hops were left, so some hops never arrived. The
counts fit ENet's own throttle on the sending side (30 of 32: hops 12 and 44, and hop 29); this is
inferred from the counts, not observed. Bursts are sent reliably since; that is not checked live yet.

A pickup sent between the hops there and the hops back worked live (3 Big Locks collected).

## Packet counts (code for movement, config for the rest)

| What | Log | Ban |
|---|---|---|
| Movement packets per minute | over **400** | over **550** (24 hours) |
| "As soon as possible" packets per 10 s | over **120** | at **5000**, client told to reconnect |
| Punches per minute | over **300** | over **400** |
| Death or respawn packets | | over **12** |
| Packets while on a bouncy block at the same height | | **28** |

Going over the movement log limit only writes a hack log; it does not move the player back.

## Punching and using tiles (code)

- One punch per **150** ms, and one punch animation per 200 ms.
- The target tile must be within **10** tiles (`max_distance_to_use_tile`).
- The position the player claims must be within **260** px of the target.
- Punching more than **8** tiles away gives suspicion points; more than **100** is logged.
- Route check from the player to the target tile, as for movement (`punch_astar_active`).
- Mod-only items used by a normal player are logged and refused.

## Pickups (code)

- The item must be within 10 tiles, with a walkable route to it.
- The claimed position must be close to the item; the config allows **80** px
  (`self_reported_dist_to_pickup_to_ban`), otherwise a 24-hour ban.

## Other detectors (config only; their code was not read)

- **Floating** in the air with no reason: logged after **15** packets, two-month ban after
  **24**. A 10-second version logs at **3** and bans at **8**. Fast sideways movement over
  **290** is ignored, because bouncing between pinballs looks like floating.
- **Lava and spikes:** standing on spikes too long bans after **6**; new spike hits after
  **20**. Lava is effectively off (**1999999**).
- **Water:** claiming to be in water where there is none warns at **4**, bans at **14**.
- **Double jumps:** a client reporting **3** double jumps is logged and banned.
- **Clock changes:** the client's clock moving more than **10** s warns; more than **40** s
  bans. Very large jumps are treated as daylight saving and ignored.
- **Line of sight:** checked from **8** tiles, jump back from **20**, logged from **30**;
  door entries over **100** are logged.
- **Cheat apps:** a list of known Android cheat apps is refused.

## Suspicion points (code)

Per minute: logged at **40**, ban at **45**. Per 10 seconds: logged at **5**, ban at **11**.
Players with **13** or more hours played are "veterans" and their thresholds are multiplied
(2.0 per minute, 1.5 per 10 s), to avoid false bans. An automatic ban is announced to the
world as an auto-ban by the system.

## The Cosmic Rain glitch (config comments)

Several detectors have spare, commented-out copies with their limit raised to about 20
million, which switches them off in practice. The comments say they were disabled because of
the Cosmic Rain glitch, on May 1, 2 and 8 (no year given): lava, spikes, bouncy blocks and
floating. The glitch itself is not described. Most of those detectors are back on in this
copy of the config; the lava one is not.

## What this server does

Only part of the above (`session_rules.hpp`): the NaN and speed checks, the 700 px step, one
punch per 150 ms, and the 10-tile pickup reach. It does not yet have the 300 px snap-back, the
solid-block check, the line-of-sight and route checks, the packet counters, the suspicion
points, or the float, water and spike detectors.

## Possible temporary block after fast door saves (live, 2026-12-26)

Suspected, not confirmed. About 20 `door_edit` replies were sent within roughly 5 seconds, most of
them without an open window, with several same-world joins and wrenches in the minutes around
them. The server dropped the connection about 45 seconds after that burst, during slower tests.

For at least 11 minutes afterwards the login was still accepted, but the game server did not
answer a connection (each try ended after 10 s without a reply). The internet connection was fine.
There was no ban or kick message. A server outage would look the same: the official client was not
tried at the time.

Until this is settled, space live tests by a few seconds and do not repeat ignored packets quickly.
