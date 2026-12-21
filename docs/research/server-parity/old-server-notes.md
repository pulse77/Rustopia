# Notes from the old server's files

Background on how the old official server ran, taken from the text files beside its programs
in `references/server-binaries/SomeSandboxGameBinary`: mainly the developers' comments in
`config.txt`, plus `local_config.txt`, `detailed_stats.txt`, `item_definitions.txt` and
`goal_definitions.txt`. Unless a line says the code was read, this is what the comments say,
not checked against the programs. The full list of config values is in
[playmods-store.md](playmods-store.md) (section 4); anti-cheat is in [anti-cheat.md](anti-cheat.md).
Database logins and server addresses in `config.txt` are left out on purpose.

## How it was laid out

- **Two programs.** `server` runs worlds and gameplay. `logon` is the master: it handles
  logins, picks which game server a player goes to, and runs anything shared across servers
  (daily challenge, World of the Day, holidays, broadcasts, admin commands). Many game servers
  ran at once on a few machines, with extra "helper" logon processes in front.
- **Ports.** Players connect to UDP `base_port + server id` (base 17000). Each game server
  keeps a TCP link to the master at `base_port + 1000 + id`, and staff could telnet into a
  single server at `base_port + 2000 + id`. The master listens on 16999.
- **Load balancing.** The master sends new players to the least busy server, with a penalty
  for servers with many players per world (`logon_busy_ratio_tax` 0.11).
- **Throttling.** Logins and world moves are limited per server per cycle (20 logins and 120
  world moves), so one event cannot swamp a single server. A world sending over 17,000 packets
  a second is closed to new visitors ("This server is too busy"). Servers moving players
  between each other themselves was tried and marked "not safe to use".
- **World files.** Worlds were stored on network storage in numbered folders, split at world
  ids 6,132,000 and 17,124,000, so there were over 17 million worlds.
- **Limits.** 75,000 players online in total and 65 per world by default.

## World behaviour

- **Busy worlds.** A world with more than 12 players is hidden from the world list ("they
  don't need discovery"). Above 16 players, "X entered" and "X left" messages stop.
- **Old locks.** Locks other than World Locks can be removed by punching once they are about
  six months old (179 days).
- **Saving.** Worlds are saved hourly, spread over 3 to 4 minutes to avoid lag. Empty worlds
  stay in memory for 2 minutes before being dropped.
- **Item stacking.** Two of the same item dropped on one spot merge into one stack. It can be
  turned off "if some bug was found".
- **Event worlds.** Busy event worlds such as CARNIVAL, WOLFWORLD and GROWCH send overflow
  players to copies like CARNIVAL_12. Those worlds are imported from prebuilt map files.
- **Random events** spawn every 720 to 1250 seconds.
- **Ghosts** may appear in worlds nobody has visited for 10+ days (20% chance), up to 25
  ghosts and 50 NPCs per world, "capped internally, client limitation".
- **Fossils** appear every 600 seconds, only on servers with at least 4 active worlds.
- **Game Generator** worlds can be switched off globally "if some serious bug was found".

## Social and chat

- Up to 400 friends and 100 ignored players. The friend list is refreshed every 10 seconds.
  Warping to friends can be switched off.
- `/sb` and `/cb` cost 0.60 gems for each player reached; a plain `/broadcast` costs 300 gems
  and reaches 1,000. One broadcast a minute. `/fc` (friend broadcast) also once a minute, or it
  can be disabled.
- Super Duper Broadcasts were switched off for normal players because "they freak people out"
  and could cause lag: everyone tries to visit the advertised world at once.

## Events and holidays

- **Auto-holidays** can be switched on and off one at a time (`autoholidays|111111111`), or all
  at once if a serious bug turns up.
- **Daily Challenge** lasts about 2 hours (7,220 s), with a gap of 82,780 s. The comment says it
  repeats "every 23 hours" so it eventually reaches all timezones; the two numbers actually add
  up to 25 hours.
- **Locke** appears in a random world for 10 minutes at a time and announces it to 500 players.
- **Comet:** day 28 of each month. **Grand Tournament:** from the 7th, for 5 days.
- **g-Virus pandemic:** starts after 5 million infections. Humans win at 4 million zombie
  kills; they lose at 2 million infections. Infection lasts 90 seconds, and each
  Chemsynth puzzle counts as 40 zombie kills.
- **Balloon Warz:** a 1-day preparation phase, 4 days of war, then 7 days to claim prizes, with
  hourly leaderboards. The first war is set to 5 December 2017.
- **Seasonal holidays** each have a commented block of settings, with their meaning:
  - Easter: seconds between egg spawns.
  - Summer: fireworks every 300 s, with a 1% chance of something rarer.
  - Harvest: the chance that a cake is a balance cake.
  - Halloween: settings for Growganoth NPCs; ending Halloween needs a server restart.
  - Winterfest: presents fed to the Growch before a server reports to the master, and the
    rarity donated in a world for each toy given out.
  - Anniversary: the chance of a tree dropping a skyrocket, multiplied by the tree's rarity.
  - Pineapple: a Super Pineapple spawn chance of 2.5.
  - A goblin needs at least 50 players on a server. A prize piñata takes 100 hits.
- **Menu music** changes with the season; the file lists themes for normal days, Halloween,
  carnival, Winterfest, Cinco de Mayo and harvest.

## Accounts, versions and staff

- Each platform has a required and latest client version (2.71 in this copy).
- `/beta` moves a player to the beta server, but only super mods with 1,000+ hours and level
  50+ could use it.
- An emergency shutdown message can keep everyone out "for some horrible catastrophe".
- Optional strict checks refuse Android players without an advertising ID and Windows players
  without a valid network address; a third Windows check (`strict_sid_checks_on_win`) is on.
- Purchases could be turned off, blocked by country for "high fraud regions" (offer walls
  still allowed), or multiplied for sales; one US dollar counted as 7,000 offer-wall gems.

## The other text files

- **`detailed_stats.txt`:** one block per day from 2 January 2015 to 11 December 2017 (1,078
  days): purchases by platform, unique logins, new users and a revenue estimate. The busiest day
  in the file had about 741,000 unique logins (20 August 2015). New accounts ran at roughly
  15,000 to 27,000 a day, and the late-2017 days show 530,000 to 580,000 logins.
- **`item_definitions.txt`:** the old item database as text, 2,660 items. Besides what the
  client's `items.dat` has, it holds server-only data: fruit amounts, recycle values, seeds and
  splices, extra drops, cooking, providers, pet names and lock sizes. This server generates
  `server/data/item_data.hpp`, `providers.hpp` and `item_effects.hpp` from it.
- **`goal_definitions.txt`:** the 523 Life Goals. The comment warns never to insert goals above
  existing ones, because accounts store the goal's line number.
- **`local_config.txt`:** the per-machine world storage paths and log file location.
