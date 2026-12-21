# Server parity audit: side systems

Scope: every side system of the historical server that is not core tiles, the player session, dialogs, playmods or the store.

- **Source**: Ghidra decompilation of the historical Linux game-server binary (with symbols), `references/server-binaries/ghidra_srv/out_server/by_class/<Class>.c`, plus `functions.tsv`, `strings.tsv` and `references/server-binaries/SomeSandboxGameBinary/config.txt` (git-ignored reference; credentials and hosts in it are deliberately not reproduced here).
- **Method**: static reading only. Nothing was run. String addresses in the decompilation were resolved against `strings.tsv`.
- **Protocol caveat**: the reference is an old protocol version and our target client is 5.63. Rules, strings and sequences below are evidence of the old server's behaviour; packet/byte layouts are not authoritative, and item ids must be checked against the 5.63 `items.dat` before use.
- **Labels**: *Confirmed* = read directly in the decompiled function named. *Uncertain* = inferred from strings, call structure or a function that failed to decompile.
- **Size**: S under 100 lines of C++, M 100–400, L more. Addresses are function entry points in the reference binary (`Class::Method @addr`).
- Our server (`server/src/`) currently implements none of these systems.


## Random world events (EventManager, Event, EventDB, EventInfo)

**Confirmed** (table, timer, lifecycle read directly); the interval scale constant and three functions that only show packets are *uncertain* as noted.

**Player terms.** Every few minutes the server picks one populated world and starts a short "special event" there: items or blocks rain into the world, everyone gets a big on-screen notification with a sound, and players race to collect the items before a timer ends. Not triggered by players. A moderator can also force one by id (`EventManager::SpawnRandomEventByID`, used by an admin/mod command; returns a status string such as `Spawning random event <id> (<name>) on world <world> (<n> events active)` or `Invalid event ID: `).

**Key functions.** `EventManager::Update @005e6bd0`, `ResetNextRandomEventTime @005e53f0`, `SpawnRandomEvent @005e68c0`, `SpawnRandomEventByID @005e58d0`, `NotifyClientOnEnter @005e5510`, `OnItemPickup @005e5650`, `OnSpecialTileSmash @005e56f0`, `OnPlayerKilled @005e5790`, `OnNPCKilled @005e5830`, `Kill @005e5360`; `Event::Init @005ea980`, `Event::Update @005e95d0`, `Event::OnItemPickup @005e98e0`, `Event::OnEndEvent @005e7b00`; `EventDB::EventDB @00806120` (the table), `EventInfo::EventInfo @0080d220` (defaults), `GetEventManager @0048b450`.

**State.**
- Manager: list of active `Event` records and one `nextEventTick`.
- Event: world id, event id, start tick, duration ms, a "success" flag, an NPC/tile id for boss-style events, a last-effect tick, the finder's name, and the list of dropped-object ids it spawned (so they can be counted and removed).
- World: an active-event counter (`GameWorld::ModActiveEventCount`).
- EventInfo (one table row): name, start message, end message, fail message, fail sound, start sound (default `audio/double_chance.wav`), end sound, loop music, duration seconds, music length, required legacy holiday id, required auto-holiday id, item id, item count, "tracked find" flag, "not in random pool" flag.

**Scheduling rules.**
- `nextEventTick = now + RandomRange(spawn_min_seconds × f, spawn_max_seconds × f) × 1000`, where `f = K / max(150, localPlayersOnline)`. Config values in the reference `config.txt`: `spawn_min_seconds|720`, `spawn_max_seconds|1250`. `K` is a float constant at `0x0093ed98` that the export does not show (*uncertain*; 150.0 would make `f = 1` at or below 150 players, which fits the clamp). So events get more frequent as population grows. Log line: `Next event spawning in %s`.
- On expiry: `SpawnRandomEvent`, then reset the timer. The timer is per server process, not per world: exactly one event starts per interval.
- World choice: `GameServer::GetRandomWorldBasedOnCurrentPopularity` (weighted by player count; error `Unable to locate an appropriate random world, aborting`). A small private server can simply pick a random world with at least one player.
- Event choice: up to 300 random draws from the 45 rows. A row is eligible when it is not flagged "not in random pool", its legacy holiday id is 0 or equals the active holiday, and its auto-holiday id is 0 or that auto-holiday is active (for id 7 the zombie *pandemic* phase must be active). While a legacy holiday other than 4 is active, a coin flip first tries a holiday-only draw. Failure string: `Unable to find a valid event!`.
- Special cases: during legacy holiday 1 (Valentine's) and auto-holiday 5 a second event is also started in the configured holiday world when one is set. Event 4 is refused in a world whose world lock the server cannot open (`Unable to spawn Heartstone event because of a world lock in `); event 35 is refused when the world has an active Ghost Charm (`Unable to spawn Haunted event because of active Ghost Charm in `).

**Start sequence (`Event::Init`).**
1. Store ids, `duration = seconds × 1000`, bump the world's active-event counter.
2. Run the per-event action (table below).
3. If the row has an item id: `GameWorld::SpawnRandomItemsOnGround(itemId, count, trackList)`; the dropped-object ids go into the event's list only when "tracked find" is set.
4. Replace `@WORLD@` in the start text with the world name; build the line `` `2<name>:`` `o<start message>`` ``; send `GameWorld::AddNotification("interface/large/special_event.rttex", text, <start sound>)` (the `OnAddNotification` variant) and `GameWorld::BroadcastMessage(text, 1500 ms delay)`; when there is no name only the sound is played with `PlaySFX`.
5. If the row has loop music: `GameWorld::PlayMusic(file, musicLength)`.
- A player who enters while the event runs gets the start message as a console line and the loop music again (`Event::NotifyClientOnEnter`).

**During.** `Event::Update` ends the event when `start + duration` passes. Event 3 pays gems every 2 s to players currently doing `/love` (`GameWorld::GemsFromClientsDoingAction`). Event 21 plays three random particle effects (ids 37–41) around the world centre every 2 s.

**Pickup (`Event::OnItemPickup`, tracked-find rows only).** Removing a tracked object from the list broadcasts `` `2<name>:`` <player> found a `p<item>``! (<found>/<total>) ``; the last one broadcasts `<player> found the last `p<item>``!` when the count is above 1, records the finder and ends the event at once.

**End (`Event::OnEndEvent`).**
- Tracked-find rows: with objects left, `` `2<name>:`` `oTime's up! Nobody found it!`` `` (count 1) or `` `oTime's up! <found> of <total> items found.`` ``, sound `audio/loser.wav`, and every leftover object is removed from the world. With none left, `` `2<name>: ```oSuccess! <player> found it!`` `` (count 1) or `` ```oSuccess! All items found.`` ``, sound `audio/choir.wav`.
- Other rows: the row's end message with its end sound, or its fail message with the fail sound when the success flag is clear.
- All of these use the same notification + broadcast pair. Loop music is stopped by `PlayMusic("")`. Events 16 and 20 also call `GameWorld::EndAllTheater`; event 16 success gives achievement credit 44 to everyone in the world.
- Untracked items simply stay on the ground as ordinary drops.

**Event table** (index = event id; item ids are from the old item database and need checking against the 5.63 `items.dat`).

| id | name | secs | holiday | action / item × count | tracked |
|---|---|---|---|---|---|
| 0 | Magical Seeds | 60 | – | item 121 × 4. `Four `wMystery Block Seeds`` have magically spawned here!  You've got `w60`` seconds to find them all.` | yes |
| 1 | Jackpot! | 10 | – | item 112 (gems) × 50 scattered. `Gems be everywhere!`, `audio/slot_win.wav` | no |
| 2 | Deathmatch | 60 | – | `Punch your friends and take their gems!` / end `ROUND COMPLETE`; `audio/gong.wav`, loop `audio/fight_loop.wav` (1800). Not started by the random path seen here beyond the table row (the PvP gem-stealing rule itself lives in the punch code) | no |
| 3 | Love-In | 60 | 1 | forces everyone to dance, pays gems to `/love` users every 2 s. `Can you feel the /love tonight?` / `Okay, back to hating everybody.` | no |
| 4 | Growtopia Loves You! | 10 | 1 | 3–8 random blocks of tile 392. `Heartstones have appeared all over!` | no |
| 5 | Luck Of The Growrish | 10 | 2 | items 528 × 5 and 540 × 5. `Lucky Clovers and Green Beer all around!` | no |
| 6 | Rabid Leprechaun Attack! | 30 | 2 | kills everybody, then item 542 × 1. `A Leprechaun played a trick on you and hid his pot of gold! Find it in `w30`` seconds!`, `audio/skel.wav` | yes |
| 7 | Egg Hunt! | 10 | 3 | item 611 × 20. `Go find them eggs!` | no |
| 8 | Beautiful Crystal | 30 | – | item 263 × 1. `You have `w30`` seconds to find the `w1`` `#Crystal Seed`` hidden in this world!` | yes |
| 9 | Piñata Bash! | 100 | 5 | NPC type 9 (piñata) spawned outside the map with life = `pinata_life` (100); punching it to zero = success. End `...ata is bashed!`, fail `...ata has escaped!`; `audio/cumbia_horns.wav` | no |
| 10 | Infected! | 10 | – | one random player gets the g-Virus playmod. `Someone in this world has been infected with the `pg-Virus``! `4RUN.``` — flagged not-random | no |
| 11 | Beach Party! | 30 | 6 | item 830 × 1 (`#Beach Blast`) | yes |
| 12 | Summer Celebration! | 30 | 6 | item 834 × 20 (`#Fireworks`), `audio/boom.wav` | yes |
| 13 | Beat The Heat! | 10 | 6 | item 822 × 10. `Cool off with some free `#Water Buckets``!`, `audio/splash.wav` | no |
| 14 | Chemical Spill! | 10 | – | 50 random blocks of tile 778. `` `#Toxic Waste`` has splattered everywhere! ``, `audio/wscream.wav` | no |
| 15 | Desert Blast | 30 | – | item 942 × 1 | yes |
| 16 | `4Dr. Destructo`` Attacks! | 90 | – | mod-run theater: succeeds when a moderator playing the villain is killed. `Defeat ...!` / `You defeated ...! But he'll be back...` / `... escaped!` — not-random | no |
| 17 | Spoiler Alert! | 30 | – | item 1050 × 10 (`#Secrets of Growtopia`), `audio/secret.wav` | yes |
| 18 | Mooncake Madness | 30 | 7 | item 1058 × 40 | yes |
| 19 | Songpyeon Hunt | 30 | 7 | item 1056 × 3 | yes |
| 20 | (unnamed theater event) | 45 | – | text supplied by the mod theater, `audio/oracle.wav` — not-random | no |
| 21 | Party With The Growch! | 10 | 9 | particle show, loop `audio/mp3/loop_disco.mp3` — not-random | no |
| 22 | Spirit of Giving! | 10 | 9 | item 1360 × 10 (`#Winter Gifts`), `audio/choir.wav` | no |
| 23 | Let it Snow! | 30 | 9 | item 1368 × 30 (`#Snowballs`) | yes |
| 24 | What's That? | 10 | – | item 1396 × 1 (`#Doohickey`) | yes |
| 25 | Anniversary Party! | 40 | 10 | 4 picks from a weighted list: items 1406, 1412, 1410, 1408, 1414, 1416, 1418, 2280, 2288, 2290, 4372, 4370, 4378 (weight 20 each) and 3274, 4366 (weight 1 each); loop `audio/mp3/you_row.mp3` | yes |
| 26 | Wild Unicorn Hunt | 20 | – | item 1636 × 1 (`#Awkward Friendly Unicorn`) | yes |
| 27 | Crime In Progress! | 10 | – | one random block of tile 2302 holding a random supervillain; extra line `` `2Crime in Progress!`` `o<villain> <crime> `` | no |
| 28 | Crime Wave! | 10 | – | 4 random blocks of tile 2302, `audio/siren.wav` | no |
| 29 | Free Gold! | 30 | – | item 2704 × 1 (`#Gold Choker`) | yes |
| 30 | Well, Well, Well... | 30 | – | item 2798 × 3 | yes |
| 31 | Howling At The Moon | 30 | – | item 2992 × 3 (`#Wolf Whistle`), `audio/snd037.wav` | yes |
| 32 | Wildfire! | 60 | – | ignites up to 4 random non-empty tiles (500 tries each), loop `audio/mp3/theme4.mp3` (1000), `audio/fire.wav` | no |
| 33 | Pet Showdown! | 10 | – | one random block of tile 3554 (Pet Trainer), `audio/race_start.wav` | no |
| 34 | Lock-Bot Malfunction | 10 | – | one random block of tile 3682 (Lock-Bot), `audio/keypad_hit.wav` | no |
| 35 | The Haunting | 10 | – | 5 ghosts at random positions, `audio/mp3/scary1.mp3` | no |
| 36 | That's Puzzling... | 20 | – | item 3786 × 20 (`#Jigsaw Wallpaper`) | yes |
| 37 | Surgical Supply Drop | 30 | auto 5 | item 1270 × 20 "assorted surgical supplies" | yes |
| 38 | Share The Love! | 10 | 1 | every living, non-idle (under 3 min) player in the world is handed item 3402 (thrown at them, or dropped when the backpack is full) | no |
| 39 | g-Virus Outbreak | 10 | auto 7 | each living player has a 5-in-6 chance of the g-Virus playmod. `It's a massive g-Virus outbreak!!` | no |
| 40 | Lucky Kitty! | 20 | 2 | item 4522 × 1 | yes |
| 41 | Unlucky Kitty! | 20 | 2 | item 4524 × 1 | yes |
| 42 | Jungle Blast | 30 | – | item 4774 × 1 | yes |
| 43 | Playful Sprite | 15 | – | item 5002 × 1. `A magical sprite is playing in this world! You have `w15`` seconds to go catch it!`, `audio/magic.wav` | yes |
| 44 | Creapy Candy! | 30 | 8 | item 5256 × 30 (`#pumpkin candys`) — not-random | yes |

Legacy holiday ids used by the table: 1 Valentine's, 2 St. Patrick's, 3 Easter, 5 Cinco, 6 Summer, 7 Harvest, 8 Halloween, 9 Winterfest, 10 Anniversary. With no holiday active the random pool is ids 0, 1, 2, 8, 14, 15, 17, 24, 26–36, 42, 43.

**Rewards.** The spawned items themselves (plain dropped objects), gems for Jackpot/Love-In, an achievement for Dr. Destructo.

**Size / dependencies.** M (manager + table + generic find flow ≈ 250 lines). Needs: dropped-object spawning at random free positions with ids returned, random block placement, a pickup hook, the notification variant, console broadcast, music/SFX variants, a server tick. Boss/NPC/theater/villain rows (9, 10, 16, 20, 21, 27, 28, 32–35, 39) depend on other systems and can be left out of the pool at first.

**Relevance: high** — it is the one side system every player in a normal world sees.

## NPCs: ghosts, blasts, bees, piñata (NPC, NPCList)

**Confirmed** for spawning, caps and hit rules; *uncertain* for movement, because `NPC::Update @008fcbf0` and `NPCList::AddGrowga @008fe9f0` failed to decompile.

**Player terms.** Server-driven moving objects inside a world, drawn by the client from a dedicated NPC packet: invisible ghosts that slime players (seen with Spectral Goggles, caught with Neutron Pack beams and Ghost Jars), blaster projectiles fired by a trap block, bee swarms, the Halloween boss tentacles, and the Cinco piñata.

**Key functions.** `NPCList::Add @008fe470`, `AddGhost @008fe790`, `AddBlast @008fe8e0`, `AddBeeSwarm @008feb00`, `AddGhostJar @008ff070`, `AddNeutronBeam @008fb7d0`, `GhostHitsBeams @008fb660`, `SuckUpGhosts @008fbae0`, `Update @008fed90`, `SendCurrentState @008fb300`, `ReceiveNPCPacket @008fe270`, `Serialize @008fb190`; `NPC::GhostSlime @008fc0d0`, `ChooseGhostDestination @008fbe00`, `BlastHit @008fc970`, `BeeSting @008fcaa0`, `GotPunched @008fe000`.

**State.** Per world: up to `max_npcs` (config 50, client limit) NPC slots, each with slot id, type, position, destination, a state/target field, a parameter and speed; 50 neutron-beam records; a last-update tick. NPCs are saved with the world (`Serialize`).

**Types seen.** 1 ghost, 2 ghost jar (attractor), 3 bee swarm (life 5000 ms, max 10 per world), 4 and 6–7 ghost variants (type 1 becomes 6 "ghost shark" during Halloween and 7 "Winterfest ghost" during Winterfest), 8 blast, 9 piñata; the Growganoth boss uses `AddGrowga`.

**Rules.**
- Ghost cap per world `max_ghosts` (config 25); blast cap from a second config field. `AddGhost` refuses when the world is ghost-jammed (Ghost Charm) unless forced.
- Ghost sources: event 35 (5 ghosts), lab mixing failures, and "ancient" worlds: on load, a world not visited for 10+ days gets ghosts with probability `ancient_ghost_spawn_ratio` (0.20), count scaled by `ancient_ghost_spawn_mod`.
- Ghosts wander to a random point within a fixed radius, clamped to the map, and steer toward a ghost jar within range. On touching a living, non-mod, non-invincible player: type 6 kills (`` `2GHOOOOST SHAAAARRRKK!!!`` `` / `` `2CHOMP CHOMP`` ``) unless the player stands on tile 6 (main door); type 7 applies the snowball-frozen playmod (item 1368) (`` `2I feel a chill in the air!`` `` / `` `2It's the ghost of Winterfest past!`` ``); other ghosts apply the "slimed" playmod (item 3728) unless the player wears item 3718 (`` `2I've been slimed!`` `` / `` `2AIYEE! A ghost!`` ``), refreshing its timer when already slimed.
- Two crossing neutron beams: `` `4We crossed our beams!`` ``. A ghost held by beams and under a jar is sucked up (`SuckUpGhosts`); jars are placed with `AddGhostJar`.
- Blaster tiles (tile type 0x5d with the right extra) fire a type-8 blast every N seconds (N from the tile extra, minimum 1.5 s between shots); `BlastHit` kills every player on the line except those on the main door.
- `BeeSting` kills players in a small box.
- Piñata: only punches within range count; each reduces life; at zero `EventManager::OnNPCKilled`, `Smash_Pinata_New` (loot burst) and remove packets.
- NPC packet sub-types used: 2 add, 3 move/target, 7 and 9 on piñata death; `SendCurrentState` replays all NPCs to a joining player.

**Size / dependencies.** L for the full set (the client-side NPC packet for 5.63 must be captured first); S for "ghosts only spawn and slime". Needs playmods, world tick, tile extras. **Relevance: low–medium.**

## Auto-holidays framework (AH_Base and the `AutoHoliday_*` dispatchers)

**Confirmed.**

Nine recurring mini-holidays share one interface. Order and ids (`AutoHoliday_Init @008e51a0`): 0 Carnival, 1 Night of the Comet, 2 Traveling Salesman (Locke), 3 Daily Challenge, 4 Grand Tournament, 5 Surgery Day, 6 All Howl's Eve, 7 g-Virus Pandemic, 8 Geiger Day. Config: `autoholiday_system|1`, `autoholidays|111111111` (one enable digit per holiday).

- Each holiday object has an id and an `active` flag and overrides hooks: `ServerUpdate`, `ClientLoggedIn`, `HolidayStarted`, `HolidayEnded`, `ClientUsedDoor`, `ClientEnteredWorld`, `ClientLeftWorld`, `IsHolidayWorld`, `WorldLoaded`, `WorldUnloaded`, `WorldLoadedOutsideHoliday`, `UpdateAll`, `UpdateWorld`, `ClientPunchedTile`, `NoClangWhenPunched`, `WelcomeMessage`, `DailyUpdate`, `GetName`. Free functions `AutoHoliday_LoggedIn @008e45f0`, `AutoHoliday_UsedDoor @008e48a0`, `AutoHoliday_LoadWorld @008e4970`, `AutoHoliday_ClientEntered @008e4af0`, `AutoHoliday_UpdateAll @008e4c70`, `AutoHoliday_UpdateWorld @008e4d00`, `AutoHoliday_ClientPunchedTile @008e4de0` fan each game hook out to all nine.
- Start/stop is decided centrally (the logon/master server keeps a per-holiday state byte; `AH_Base::DailyUpdate @008c95c0` turns the flag off on state 0 and on on state 3) and pushed with `AutoHoliday_ChangeState @008e4840`; the last known set is persisted in StatsDB key `AutoHolidays`.
- On login every active holiday's `WelcomeMessage` is sent as a console line; `AutoHoliday_ShowInfoToPlayer @008e4720` repeats them on request.
- Start and end are announced with `GameServer::BroadcastMessage` to everyone.

One-line holidays (flag + messages only; the effect is read by other systems through `AutoHoliday_IsActive(id)`):
- **Surgery Day (5)** `AH_Surgery @008e14f0`: start `` `3*** It's Surgery Day!`` Start cutting people open! ``, welcome `` `3Today is Surgery Day!`` `4Malpractice`` and `4Recovering`` effects only last a few minutes, and bonus items can be found doing surgery. ``, end `` `3*** Surgery Day has ended.`` Everyone return to your homes, nothing to see here. ``
- **All Howl's Eve (6)** `AH_Wolf @008e1840`: start `` `3*** It's All Howl's Eve!`` Blow a Wolf Whistle! ``, welcome `` `3Tonight is All Howl's Eve!`` The halls of Valhowla are open to the worthy! ``, end `` `3*** All Howl's Eve has ended.`` You should probably shave. ``
- **Geiger Day (8)** `AH_Geiger @008e3b50`: start `` `7*** It's Geiger Day!`` Geiger Counters recharge faster, among other surprises! ``, end `` `3*** Geiger Day has ended.`` Everyone return to your homes, nothing to see here. ``

Size S (framework ≈ 80 lines; each flag holiday ≈ 15). Dependencies: a calendar/scheduler in our single process, global broadcast. Relevance: medium as a framework (surgery, carnival, comet, Locke, tournament all hang off it), low per flag holiday.

## Night of the Comet (AH_Comet)

**Confirmed.** `AH_Comet::HolidayStarted @008ce720`, `UpdateAll @008ce8d0`, `SpawnDust @008ceac0`, `HolidayEnded @008ce5a0`.

- Monthly, 24 hours (config `comet_day|28`, `comet_spawntime|300`, `comet_antimatter_odds|1`).
- Start broadcast: `What's that in the sky?? `2A Comet is blazing a trail through the night!`` It will only be here for 24 hours...`; welcome: `It's the `2Night of the Comet!`` Stardust is sprinkling down from the sky, and you just might be able to get items that can only be spliced in the cosmic energy of the comet!`; end: `` `2The Comet has passed us by!`` It should return in a month! ``. On start and end every loaded world re-sends its weather (the comet sky is a weather override).
- Every `comet_spawntime` seconds, for each loaded world without world flag 0x8: count players farther than a fixed distance from the main door, halve it, and top the world up to that many dropped objects of item 2034 (Comet Dust; item 2036 Antimatter Dust counts toward the same cap). `SpawnDust` does the same once for a single world (on load/enter). The antimatter chance is applied inside the spawn call (*uncertain*: `comet_antimatter_odds` percent).
- Comet-only splices are gated in the splice code via `HolidaySpliceCheck` (not in this class).

Size S. Dependencies: auto-holiday framework, random ground drops, weather. Relevance: low.

## Locke the Traveling Salesman and Lock-Bot (AH_Locke, `GetLockeItems`, locke dialog)

**Confirmed** for placement, messages and the price table; dialog flow from strings (*uncertain* in detail, the handlers live in `ClientDialog`).

**Player terms.** Auto-holiday 2. For one day a salesman NPC tile hops between worlds; wrenching him opens a shop that sells special items for locks. A Lock-Bot tile (3682, from the "Lock-Bot Malfunction" event or the Lock-Bot Remote) opens the same shop outside the holiday for a limited time.

**Key functions.** `AH_Locke::HolidayStarted @008ced40`, `NewLockeLocation @008cef00`, `AddLocke @008cfbd0`, `RemoveLocke @008cf8e0`, `WorldUnloaded @008cecb0`, `HolidayEnded @008cfa00`; `GetLockeItems @008d1510`, `GetSoulStoneLockeItem @008d03a0`, `LockeBuyBox @00668df0`, `ClientDialog::OnRequestLockeDialog @00682a50`, `ClientDialog::HandleLockeDialog @0068d0e0`, `GameWorld::SetLockeIsHere @0058ac70`.

**Rules.**
- Config: `locke_worldtime|600` (seconds per world), `locke_broadcast|500` (how many players hear the announcement).
- The master picks a world id; `NewLockeLocation(worldId)` removes the tile from the old world (broadcast `` `9Well, I wouldn't be much of a traveling salesman if I didn't travel. I'll see you guys later!`` ``, tile cleared, smoke puff) and places tile 2398 in the new one: the cell left or right of the main door (random side first), else a random empty tile on the ground (500 tries). Worlds that are nuked, special, or flagged 0x8 are skipped.
- Announcements: in-world `` `9Hello everybody! It's me, Locke! Come buy stuff from me, quick!`` `` with `audio/cash_register.wav`; global (to up to `locke_broadcast` players) `` `9Locke has stopped by the world `#<WORLD>``! Go buy stuff from him!`` ``. In a signal-jammed world there is no global message and the local line is `` `9Pssst... hey guys! It's me, Locke! Since this world is jammed, my visit will just be our little secret. Come buy stuff from me, quick!`` ``.
- Holiday start `` `2A traveling salesman has come to Growtopia for the day!`` ``; welcome `A `2Traveling Salesman`` has come to Growtopia! Go trade him some of your Locks for fabulous items before he leaves town again!`; end `` `2The traveling salesman has moved on!`` Hope he comes back in a couple weeks! ``.
- Dialog `locke`: title `Locke The Traveling Salesman` (or `Lock-Bot` with `...I must leave to recharge in <time>.`), intro `Ho there, friend! Locke's my name, and locks are my game. ...`, a line counting the player's Big/Huge/World/Diamond Locks, one `add_button|buy<n>|Buy <item> for <price> <lock>|` per row, `add_button|askq|Ask Locke Something|`, `end_dialog|locke|Goodbye!||`. Buying opens a confirm box (`How many <item> do you want to buy, for <n> <lock>s each?`, `add_text_input|count||<n>|5|`), then `Are you sure you want to buy ...`; errors `You don't have <n> <lock>! You only have <m>.` and `Looks like Locke has moved on to another world.`; success plays `audio/cash_register.wav` and logs `LOCKE>%s bought %d %s for %d %s`. The "ask" branch is a text input answered with canned "Locke's Wisdom".

**Shop table** (item id, price, currency item id, "can buy several" flag). Currency ids: 202 Small Lock, 204 Big Lock, 206 Huge Lock, 242 World Lock, 1796 Diamond Lock.

| item | price | currency | multi |
|---|---|---|---|
| 204 (Big Lock) | 5 | 202 | yes |
| 206 (Huge Lock) | 3 | 204 | yes |
| 5262 | 2 | 206 | yes |
| 242 (World Lock) | 5 | 206 | yes |
| 2478 | 1 | 242 | no |
| 2724 | 1 | 242 | no |
| 3676 (Pet Trainer Whistle) | 5 | 242 | yes |
| 3684 (Lock-Bot Remote) | 10 | 242 | yes |
| 5258 | 10 | 242 | yes |
| 2480 | 20 | 242 | yes |
| 3560 | 20 | 242 | yes |
| 2992 (Wolf Whistle) | 20 | 242 | no |
| 3798 | 25 | 242 | no |
| 3314 | 30 | 242 | no |
| 3188 | 40 | 242 | no |
| 2476 | 50 | 242 | no |
| 2452 | 1 | 1796 | no |
| 1486 (Growtoken) | 1 | 1796 | yes |
| 2720 | 1 | 1796 | no |
| 2702 | 3 | 1796 | no |
| 2722 | 5 | 1796 | no |
| 4972 | 5 | 1796 | no |
| 4970 | 5 | 1796 | no |
| 5264 | 5 | 1796 | yes |
| 5260 | 10 | 1796 | yes |
| 4948 | 10 | 1796 | no |
| 3040 | 10 | 1796 | no |
| 3686 | 15 | 1796 | no |
| 2450 | 100 | 1796 | no |

Plus one monthly "Soul Stone" row (item 5202 for 30 World Locks, once per calendar month per player, tracked in an extra stat). Item names for unlabelled ids must be read from `items.dat`.

Size M (table + dialog + placement ≈ 250 lines). Dependencies: dialogs, inventory, tile placement and update, auto-holiday framework or a simple timer, lock conversion. **Relevance: medium** (lock conversion is something players expect; the wandering part is optional).

## Sales-Man phone shops (SalesmanDef, Telephone)

**Confirmed** for the price formula; the telephone dialog tree itself belongs to the dialog audit.

- Dialling the Sales-Man on a telephone offers four token shops, each a `SalesmanDef`: Caducei (surgery tokens, items 4298/4300), Wolf Tickets (4354/4356), Zombie Brains (4450/4452) and Mac n' Cheese Stars (cooking, 4612/4614). Each def holds a weighted item list (the same odds table that drops the prizes), a small-token id and a big-token id (the pair converts at a fixed ratio, e.g. 100:1), a minimum rarity, a rounding step and a multiplier.
- `SalesmanDef::GetSalesPrice @006eba70`: item 1486 (Growtoken) has a fixed price; otherwise `price = floor_to_step((totalOdds / itemOdds) × multiplier)`, refused when the ratio is below the def's minimum; in "direct" mode `price = floor_to_step(itemOdds × multiplier)`. Rarer drops therefore cost more.
- `Telephone::ListSalesmanOptions @006ee8f0` builds `add_smalltext|You currently have <n> <token name>.`, `text_scaling_string`, and one `add_button_with_icon|buy<id>|...` per affordable-category item, ending `add_button_with_icon||END_LIST|noflags|0||`. `Telephone::HandleSalesmanBuy @006ec360` (`buyID|`) converts big tokens to small ones when needed, takes the price, gives the item, plays `audio/cash_register.wav`, says `` `3You bought <item>... `` and, except for the brain and cooking shops, tosses a bonus random item (4358 or 4360): `<`9Sales-Man``> Thanks for the business! I'm gonna throw in a little Sales-Man shwag!`.

Size M. Dependencies: telephone dialogs, the prize odds tables of surgery/wolf/zombie/cooking. Relevance: low.

## Daily Challenge (AH_Challenge)

**Confirmed** for flow and messages; prize hand-out is done by the master server (*uncertain*, `FinalResults @008d5280` is empty here).

- Auto-holiday 3. Config `challenge_duration|7220`, `challenge_wait|82780` seconds (a 2-hour contest every 23 hours). State in StatsDB: `challengeStart`, `challengeType`, `challengeScores`, `challengeYesterday`.
- Sixteen challenge types, one per side system: Fish Frenzy (total fish weight), Doctor's Duel (50 pts per surgery, −1 per item used), Card Clash (50 per supervillain, −1 per turn), War of Wolves (1 pt per second left in Wolfworld), Carnie Contest (carnival wins, Brutal Bounce excluded), Cosmic Crown (comet dust, 20 for antimatter), Crystal Crusher (5 + 1 per white + 4 per black crystal), Growch Games, Patrick's Prize (BLARNEY1 = 10 … BLARNEY8 = 17), Bunny Battle, Growganoth's Game, Battler's Beatdown (pet battles vs trainers), Zombie Stomp, Chef Showdown, Chemical Conundrum (100 per chemical, −2 per tool, minimum 10), Radiation Race.
- Other systems call `AutoHoliday_ScoreChallenge` → `AH_Challenge::ScorePoints @008d7640`. Only supporters score (`` `2Daily Challenge:`` You must be a Supporter to earn points! ``); scoring stops 10 s before the end (`Too late to score points! Wait a bit for final results...`). The server keeps the top 5 and tells the player their place: `You are #1 with <n>pts! Second place has <m> points!`, `You are #<k> with <n>pts, you need <m> to move up!` (+ ` Only the top 3 get a prize!`), or `You have <n>pts, you need <m> to be ranked!`.
- Start broadcast `` `2The Daily Challenge has begun!`` `` + description with `audio/race_start.wav`; end `` `2Daily Challenge:`` Time is up! Figuring out the winners... `` with `audio/beep.wav`. A board text (`ChallengeBoardText @008d54a0`) lists `The top players today are:` (`Scores are updated every 20 seconds`) or `The next Daily Challenge is in <time>.` and yesterday's top 5.

Size M. Dependencies: every scored side system, supporter flag, a global timer. Relevance: low.

## Grand Tournament (AH_Tournament, TournamentManager, TournamentWorld)

**Confirmed** from strings and call structure; the rating formula itself was not read (*uncertain*).

- Auto-holiday 4: `tournament_day_of_month|7`, `tournament_length|5`, `allow_tournament|1`. World `TOURNAMENT` is auto-imported from `tournament.map` and balanced across copies. Start `` `8*** THE GRAND TOURNAMENT HAS BEGUN!!!`` Visit the world `8TOURNAMENT``! ``, end `` `8*** THE GRAND TOURNAMENT HAS ENDED!!!`` ``.
- Players join with a ticket item (4226; `AttemptToJoin @008e9380` inserts a row with a starting rating) and fight pet battles in arena slots managed by `TournamentWorld @008ddf00` (`Update @008db8b0`, `PetBattleWon @008dc330`). After each battle both ratings are updated Elo-style (`UpdateScoresFromBattle @008edbc0`), battles +1, and everyone is told `<name>'s Tournament Rating is now <n> (<±delta>)`. The loser gets a short playmod (item 4222) and both are moved back beside the door; fleeing gives `` `4You flee in shame!`` ``. Winners earn `Got 1 `2Tourney Token``.` up to a daily limit.
- Ranking page (`PopulatePage @008eb140`) needs 10 battles: `Nobody has battled enough yet! It takes 10 battles to be ranked.`
- Prizes after the event (`AttemptToAwardPrize @008e70e0`): a trophy item by place (4302 for 1st, 4304 for 2nd–3rd, 4306 below) and gems from `LastTourneyPrizePool / 20` × 7 (1st), × 4 (2nd), × 2 (3rd), × 1 (others in the prize band): `You won `$<n>`` gems and a <trophy> for coming in <place> in the `2Grand Tournament!```, `audio/achievement.wav`; with a full backpack `` `9Master Peng wants to give you your Tournament prize... clear some inventory space!`` ``. Mods can `TourneyBoot` a cheater (rating reset to 1).

Size L. Dependencies: pet battles, world import, SQL-like leaderboard, auto-holiday framework. Relevance: low.

## g-Virus Pandemic / Zombie Apocalypse (AH_Zombie)

**Confirmed** from strings and config; counters are aggregated by the master server (*uncertain* in detail).

- Auto-holiday 7, driven by global counters rather than the calendar. Infections (`InfectionOccurred @008e2f40`, key `zombies`) and zombie kills (`KillOccurred @008e30a0`, `zombiekills`) are batched per server (`infections_to_send|20`) and summed centrally. `infections_for_pandemic|5000000` starts the Pandemic; it ends in a cure at `zombie_kills_to_win|4000000` kills or in the Apocalypse at `infections_to_end_world|2000000` further infections. During the Apocalypse `SpawnMutatedSeeds @008e31f0` drops Mutated Cell seeds in worlds (`zombie_seed_ratio|0.2` per player) until `zombie_seeds_for_apocalypse|128000` have spawned. `chemsynth_zombie_kills|40` credits a chemsynth solve as 40 kills. News is re-broadcast every `seconds_to_update_zombie_news|300`.
- Messages: welcome `` `2It's a g-Virus Pandemic!`` Lock your doors and grab your guns! Or get infected and spread the plague yourself! `` or `` `2It's a Zombie Apocalypse!`` The world lies in ruins. Maybe we can rebuild with the `2Mutated Cells`` that are appearing all around... ``; ends `` `9*** The g-Virus Pandemic has been cured!`` Congratulations human race! `` / `` `9*** The Zombie Apocalypse has ended!`` The whole world is fixed now. Yay! ``. `EpidemicStats @008e2130` builds the Disease Center text with four risk levels (`Low Risk`, `Threatening`, `High Risk`, `Nightmare Scenario`) and the two percentages.
- The infection itself is the g-Virus playmod (random events 10 and 39 and player contact apply it).

Size M. Dependencies: g-Virus playmod, PvP hit hook, global counters, random ground drops. Relevance: low.

## World ratings and categories (WorldRatingManager)

**Confirmed** for rules and defaults; the replies to `/rate` are assigned from locals whose literals were not recovered (*uncertain* wording).

**Player terms.** A world owner picks a category for their world; visitors type `/rate 1`–`/rate 5`; the best-rated worlds of each category appear in a Top 100 list. `/report` files a scam report (stored as rating 0).

**Key functions.** `WorldRatingManager::WorldRatingManager @007cf520`, `PlayerRate @007d8ff0`, `StoreRating @007d7cc0`, `CalculateCategoryScore @007d0840`, `QueueWorldForCalculatingRating @007cf430`, `ProcessRatingQueue @007d3880`, `UpdateTopWorldList @007d4480`, `GetTop100String @007d5ce0`, `ChangeWorldCategory @007d7420`, `DeleteAllRatingsOrReportsForWorld @007d5f40`, `MakeWorldReportButtons @007d3a10`, `GetRankingOfWorld @007d6a00`; `/rate` handler in `GameClient` near the `"/rate"` compare; `ClientDialog::HandleReportDialog @00695e20`; dialog `worldcategory`.

**State.** Table `worldRating(playerID, worldID, rating, ratingDate)`; per world `category` and `categoryScore`; an in-memory write-behind cache of recent ratings (default 100 entries; when full the oldest is flushed); a per-category top-100 list cached for 3600 s.

**Categories** (index order): None, Adventure, Art, Farm, Game, Information, Parkour, Roleplay, Shop, Social, Storage, Story, Trade.

**Rules.**
- `/rate N`, N in 1..5, otherwise the help text `Type "/rate X" to rate a world. You can rate a world 1-5! A 1 or 2 means you don't like it. 3 is average. 4 or 5 means you liked it! You can't rate a world of your own, or use alts to rate up your world. Nobody will ever see how you rated, so don't pay people to rate your world!`.
- Refused when: the account is too new (an extra stat below 10 with an unverified flag) unless staff; the world's category is None; the player has access to the world's lock (owner/admin); the player has been in the world for fewer seconds than the configured minimum (setter clamps to 0..3600).
- One rating per player per world: a new rating replaces the old one (`UPDATE ... SET rating=..., ratingDate=NOW()`).
- Prompt: after 1920 s (32 min) in a categorised world without lock access, once per visit: `` `9Type /rate to give your opinion of this world!`` `4/rate 1`` if you hate it, `2/rate 5`` if you love it, or anywhere in between. Share your thoughts! ``.
- Score maintenance (queued when a world unloads; `set_ratings_world_maint_to_do`): delete ratings older than 30 days; delete ratings cast by accounts sharing a device/identifier with the owner or any admin of the world (up to `max_admins_to_process_for_alts|50` admins); then `votes = COUNT`, `avg = AVG(rating)` over ratings ≠ 0. With fewer than 10 votes the score is 0; otherwise `categoryScore = avg × (1 + votes × percentBonus / 100)` in outline (bonus default 0.1, config `ratings_percent_bonus|0`; exact expression *uncertain*).
- Top list: `categoryScore > 0` and visited in the last 10 days, best 100; each row `add_url_button||#<rank> <world> (<score>)|NOFLAGS|OPENWORLD|<world>|0|0|`; empty text `There are no worlds ranked in this category! Be the first!`.
- Category dialog: `Select a category for your world.`, buttons `cat<N>`, `Worlds in the category "None" can't be rated by players, and they are only listed on the normal World Select screen.`, `` `4Warning:`` Changing your category will delete all ratings on your world. ``, confirm `Are you sure you want to change your world's category to <name>?`; on change the world hears `This world has been moved to the '<name>' category! Everyone, please type `2/rate`` to rate it from 1-5 stars.`.
- `/report`: `Thank you for your report. Now leave this world so you don't get punished along with the scammers!`; refused for players with lock access, muted or taped players. Mods see `Reported Worlds` (20 most reported) and clear with `/unreport`.

Size M (≈ 250 lines with JSON/flat-file persistence instead of SQL). Dependencies: chat commands, world lock access, dialogs, world metadata persistence, world-select menu. **Relevance: medium.**

## World rankings and honors (WorldRankingManager, WorldRankRecord)

**Confirmed** in outline. `WorldRankingManager::UpdateRankings @007cdc90` periodically pulls four ranked lists from the world database (today, yesterday, overall — limited by `max_rankings_to_track|1000` — and World-of-the-Day winners, `max_wotds_to_track|2000`) into id-indexed maps. `GetHonorsForWorldID @007ccda0` builds the line shown on world entry: `` (`3Honors:`` `8#<n> today``, `5#<n> yesterday``, `w#<n> overall``, `$WOTD Winner``) ``. Ranks come from per-world visit counters (`Total`, `Yest`, `Today` in `WorldRankRecord::Dump @00765640`). Size S once visit counters exist. Dependencies: world metadata, daily rollover. Relevance: low–medium (cheap, visible on every join).

## Video of the Week (VOTWDB, VOTWEntry)

**Confirmed.** A table `votw(playerID, video, wonDate, videoName)` of YouTube ids. `GenerateVideoButtons @0080edc0` emits `add_url_button|b<n>|<name>|noflags|https://www.youtube.com/watch?v=<id>|Watch this video on YouTube?|0|0|` rows for a news/"Growie" dialog; admin functions add (`GrowieAwarded`), remove (`RemoveGrowie`) and list entries. Size S. Dependencies: dialogs. Relevance: low.

## World balancer for special worlds (WorldBalancer)

**Confirmed** in outline. Config `world_balance|1`, `auto_import|1`. A fixed list of event worlds — GROWGANOTH, GROWCH, CARNIVAL, BLARNEY and BLARNEY1–8, WOLFWORLD, TOURNAMENT, VALHOWLA, GEIGERHILLS — each has a map file to import (`growga.map`, `growch.map`, `carnival.map`, `blarney1.map`…, `tournament.map`, `valhowla.map`, `geigerhills.map`), a music track, a target population, a "reject" world used outside the holiday (NOTWORTHY, WHATVILLE, COUNTYFAIR, DISNEYLAND…) and an off-season map (`growga2.map`, `growch2.map`, `blarneyoff.map`).

- `BalancedWorldName @00902cf0` rewrites a join to `NAME` into `NAME_<n>` with a random n in the currently open range; `UpdateUserCount @00902480` grows or shrinks that range from reported populations; `LocalBalance @009033e0` picks the least-full local copy under the per-world cap (max clients − 10).
- `CantBuildHere @00901d30` blocks building in these worlds; `GetRejectWorldForThisWorldName @00901660` redirects out-of-season joins.

Size S for "import a template map and forbid building", M with instancing. Dependencies: world creation from a template file, join path. Relevance: low (needed only by carnival, tournament and seasonal worlds).

## Surgery (ClientSurgery, SurgeryManager, IllnessDef, AH_Surgery)

**Label: rules, constants, ids and strings confirmed from decompilation; the exact branch pairing of some success/failure messages and the top of `Update` is uncertain (decompiler dropped string arguments and the cleaned listing loses `else` nesting).** Relevance: **medium**. Size: **L** (about 500–700 lines with the dialog and string tables).

Key functions (`references/server-binaries/ghidra_srv/out_server/by_class/ClientSurgery.c`, `SurgeryManager.c`, `ClientDialog.c`, free functions):
`SurgeryManager::StartSurgery @00714e00`, `IsInSurgery @0070b6b0`, `TileIsInSurgery @0070b720`, `ClientLeft @0070b7e0`, `TilePatientLeft @0070b8f0`; `ClientSurgery::InitSickness @0070a790`, `CanUseTool @0070a4b0`, `IsDiagnosed @0070a450`, `UseTool @0070dd70`, `Update @0070d020`, `Header @00715140`, `Fail @0070ace0`, `GivePrize @0070b9e0`, `Abandon @0070a5a0`, `Exit @0070a6e0`, constructor with illness table `@00711350`; `ClientDialog::OnRequestSurgeryDialog @00620250`, `HandleSurgeryItem @00620e70`, `HandleSurgE @00697ad0`; `GetSurgeryPrizeList @00709e20`; `AH_Surgery::* @008e1220..008e1550`.

### Player-facing feature and triggers
- A surgeon operates on a patient through a turn-based dialog; each tool press is one turn.
- **Player patient**: wrench another player who is standing on tile id 1256 (hospital bed) within a short distance. The wrench dialog shows `add_smalltext|Surgeon Skill: <n>` and a surgery button when the patient lacks playmod type 0x35 ("Recovering") and the surgeon lacks playmod type 0x36 ("Malpractice"); otherwise `add_textbox|Recovering from surgery...|left|`.
- **Robot patient**: tile id 4296 ("Surg-E"). Dialog reply carries `tilex|`/`tiley|`; needs edit access (`That's not your robot!`), tile flag 0x40 clear (`Someone is already operating on that robot.`), surgeon without Malpractice, within range. Missing tile: `404: Robot not found.` Patient name is `Surg-E`; the tile gets flag 0x40 while in use and is destroyed (set to 0, effect broadcast) on `Exit`/`Abandon`. Smashing it mid-surgery: `Someone seems to have smashed your surgical robot.` (fail).
- World keeps a `SurgeryManager` (vector of `ClientSurgery`, one per surgeon). A client can be in only one surgery, as surgeon or patient. Leaving the world: `You abandoned your patient!`.
- Start broadcast (console + bubble to all): `<surgeon> is performing surgery on <patient>!`. Surgeon and player patient each receive an item-mod playmod for the duration.

### State (per surgery)
| field | meaning | start |
|---|---|---|
| illness | 1..18, `Random(18)+1` | |
| blood ("Pulse") | 0..200; death at ≤0 | 200 − illness.bloodLoss |
| temperature | death at ≥200 | illness.temp |
| sleep | anaesthetic level; 0 = awake | 0 |
| siteDirt | 0..30 | illness.dirt (default 10) |
| visibility | 0 good, negative bad | illness.vis |
| incisions | open cuts | 0 |
| broken, shattered | bone counts | illness values |
| fixStage | 0 not reachable, 1 "Fix It" available, 2 fixed | 0 (1 if illness has no "opened" text, 2 if it has no "fixed" text) |
| heartStop | 0 beating; ≥1 turns stopped | 0 |
| labDone, scanDone | diagnosis flags | false |
| bleedRate, feverRate | per-turn rates | illness values |
| toolsUsed | counter | 0 |
| modifier | 0 none, 1 hemophiliac, 2 antibiotic-resistant, 3 filthy, 4 hyperactive, 5 tough skin | 1-in-3 chance of `RandomRange(1,6)`; modifier 2 is cleared for illness 2 |
| lastMsg | shown in dialog | `The patient is prepped for surgery.` |

### Illness table (id: incisions needed / broken / shattered / temp / bleedRate / feverRate / dirt / visibility / bloodLoss / needsScan / needsLab)
1 bird flu 0/0/0/100/0/25/15/−10/0/n/y · 2 monkey flu 0/0/0/150/0/40/15/0/0/n/y · 3 turtle flu 0/0/0/50/0/60/15/−10/0/n/y · 4 a broken leg 0/1/1/0/5/0/10/0/0/y/n · 5 a broken arm 0/1/0/0/5/0/10/0/0/y/n · 6 a herniated disc 3/0/0/30/0/0/10/0/0/y/n · 7 a heart attack 2/… all 0, dirt 10/y/n · 8 kidney failure 2/0/0/50/0/20/10/0/50/y/n · 9 a lung tumor 1/…/y/n · 10 a brain tumor 5/…/y/n · 11 serious trauma 2/2/1/0/15/0/16/−20/50/y/n · 12 massive trauma 3/2/2/0/20/0/20/−20/50/y/n · 13 self-esteem issues (nose job) 1/… no diagnosis needed · 14 a liver infection 2/0/0/100/0/10/15/0/50/y/n · 15 a serious head injury 1/0/0/0/20/0/15/−10/100/y/n · 16 swallowed a World Lock 2/0/0/50/5/0/10/−10/0/y/n · 17 appendicitis 3/0/0/100/0/20/15/0/50/y/y · 18 broken everything 2/0/4/33/6/0/10/−10/50/y/n.
Each has four strings: fixed text, opened text, diagnosis sentence, short name (e.g. `You repaired the disc!` / `You've opened up the vertebrae.` / `Patient's spine is damaged.` / `a herniated disc`). The three flus have no opened/fixed text (cured by getting temperature down). Illness 12 completion grants an epic-quest credit.

### Tools (item ids), availability (`CanUseTool`) and effects (`UseTool`)
Dialog order: 1258 Sponge, 1260 Scalpel, 1270 Stitches, 1266 Antibiotics, 1264 Antiseptic, 1296 "Fix It!" (virtual, always count 1), 4316 Ultrasound, 4318 Lab Kit, 1262 Anesthetic, 4312 Defibrillator, 1268 Splint, 4308 Pins, 4314 Clamp, 4310 Transfusion.
- Each use consumes one item (except Fix It), increments `toolsUsed`, then runs `Update`.
- **Skill failure roll**: `chance = 30 − (achievement 0x33 status / 4)` (2 if the status is negative); for every tool but the sponge add `−visibility/2`; halved when wearing item 3130 on body part 8 or holding playmod 0xcb. `RandomRange(0,100) < chance` → failure text prefixed `` [`4Skill Fail (<chance>%)`` `` and patient sees `<surgeon> made a mistake.`
- Visibility < −19: only the sponge is usable.
- Sponge: success sets visibility 0 (`You mopped up the operating site.` or `Everything was already clean, you wasted a sponge!`); fail `You somehow managed to eat the sponge.`
- Scalpel: needs sleep > 0, else `You just stabbed someone who was fully awake!` (fatal). If more cuts are needed (incisions < needed, +1 for tough skin, or shattered bones remain): incisions +1, bleedRate +1 (`You've made a neat incision.`); fail: incisions +1, bleedRate +3 (`This will leave a nasty scar…`). Unneeded cut: bleedRate +5 (`You stabbed the patient in a vital organ!`).
- Anesthetic: sleep +10; if the result exceeds 16 → `You put the patient to sleep. Permanently.` (fatal); fail: visibility −10 (`You end up inhaling all the anesthetic yourself.`).
- Antiseptic: siteDirt −15 (min 0); fail spills it.
- Antibiotics (needs lab work done): temperature −20 and feverRate −30 (−10 / −15 when antibiotic-resistant); fail: feverRate +7 (`This is the wrong medication! The bacteria like it.`).
- Splint: broken −1; none → `Please don't slap patients with splints.`; fail bleedRate +3.
- Pins: shattered −1, broken +1 (`You pinned a shattered bone together. Don't forget to splint it!`); fail bleedRate +3.
- Stitches: incisions −1 and bleedRate −5 (to 0 when no cuts remain); with no cuts but bleeding: bleedRate −5 (`You bandaged some injuries.`); nothing to do → `You can't stitch the patient's mouth shut.`
- Clamp (only with 0 incisions, or 1 with tough skin): bleedRate −5 (min 0).
- Transfusion (only when blood < 200): blood +66 capped at 200; fail sets siteDirt 30.
- Defibrillator: restarts a stopped heart; used on a beating heart it stops it; fail electrocutes the surgeon (no effect).
- Ultrasound / Lab Kit: set scanDone / labDone; result text `You scanned the patient, …` / `You performed lab work on the patient, …` + `discovering they are suffering from <name>.` or `discovering part of their diagnosis.` or `but didn't find any abnormal masses.`; ultrasound also reports bone counts.
- Fix It (only when fixStage == 1 and diagnosed): sets fixStage 2 and shows the illness "fixed" text; fail `You screwed it up! Try again.`; unavailable `You can't fix his problem right now.`
- Other refusals: `You can't use an item you don't have!`, `You can't use that tool right now.`

### Per-turn `Update`
1. Heart stopped: counter +1; above 3 → `The patient was not resuscitated in time.` (fatal).
2. Otherwise sleep −1 (−2 hyperactive); reaching 0 → `The patient wakes up!`; awake with open incisions → `The patient screams and flails!`, bleedRate +10, visibility −5×incisions. 1-in-20 chance per turn the heart stops (`The patient's heart has stopped!`).
3. siteDirt += bleedRate/3 + 1 (doubled when filthy); at ≥20 feverRate +1; cap 30.
4. visibility −= min(15, bleedRate/2 + incisions×2), floored at −15 from a clean start.
5. blood −= bleedRate (extra bleedRate/2 for a hemophiliac); ≤0 → `The patient has bled out!`.
6. temperature += feverRate; ≥200 → `The patient has succumbed to infection.`; negative feverRate decays toward 0.
7. When diagnosed, fixStage 0 and incisions == needed (+1 tough skin): show the "opened" text and set fixStage 1.
8. **Win** when diagnosed, fixStage 2, incisions 0, no broken/shattered bones, temperature ≤ 30, bleedRate ≤ 4, feverRate ≤ 9, heart beating.
- Death → `Fail`: text + `` `4YOUR MEDICAL LICENSE IS REVOKED!`` ``; world sees `<surgeon> failed to save <patient> from <illness>!`; a player patient dies (`OnDeath`); a robot plays `audio/metal_destroy.wav`. Giving up (`cancel` button): `You couldn't save them!`. Acting from too far: `You can't perform surgery at long range.`

### Dialog
`set_default_color` + ``add_label_with_icon|big|`w<patient>``|left|18|`` + header + `text_scaling_string|Defibrillator|` + one `add_button_with_icon|tool<id>|<short name>|noflags|<id>|<count>|` per usable tool (`add_button_with_icon|nulltool||noflags|4320||` placeholder otherwise) + `add_button_with_icon||END_LIST|noflags|0||` + `add_button|cancel|Give up!|noflags|0|0|` + `end_dialog|surgery|||`. Reply `buttonClicked|tool<id>`.
Header lines (`add_smalltext|…|left|`): modifier line (`` `9The patient is a hemophiliac.`` `` etc.), `` `4The patient has not been diagnosed.`` ``, `Pulse:` Strong >150 / Steady >100 / Weak >50 / Extremely Weak, `Status:` Awake / Coming to / Unconscious / Near coma / Heart stopped, `Operation site:` Clean <10 / Not sanitized <15 / Unclean <20 / Unsanitary, visibility warnings (< −9 `It is becoming hard to see your work.`, < −19 `You can't see what you are doing!`), `Incisions: n`, `Bones: n broken, n shattered` (after ultrasound), blood-loss and fever lines at thresholds 5/10/20 (`slowly` / `losing blood!` / `very quickly!`; `slowly rising` / `climbing` / `climbing rapidly!`), then last tool message.

### Rewards (`GivePrize`)
- Weighted prize list (total weight 25 349): 1494 ×2, 1252 ×2, 1274 ×20, 1506 ×30; 1242, 1244, 1246, 1248, 1256, 2586, 1282, 1284, 1286, 1288 at 690 each; 1290, 1292, 1294 at 1290 each; the seven basic tools 1258–1270 at 1850 each; 2976 ×100, 3172 ×300, 3536 ×200, 3790 ×50, 4176 ×100, 4080 ×50, 4322 ×125, 2992 ×200, 764 ×200, 782 ×200, 4990 ×50.
- Common prizes (weight ≥ 127) also give 1 Caduceus (4298); 100 of them auto-compact into item 4300 once the stack would pass 200. No room: `…and would get a Caduceus but you don't have room to carry one!`
- Random flavour line (4 variants: `Hey, somebody left X in this patient last time they operated!`, `The Growtopian Hippocratic Society has awarded you X for your surgical triumph!`, `<patient>'s parents/programmers are so glad…`, `After a surgery like that, you decide you deserve X!`), console + private bubble, then `You got 1 <item>!`.
- XP 150 (195 with playmod 0xb1); achievement event 0x0d; quest progress type 9; daily bonus 2 gives a second roll (`` `8Bonus prize: `` ``); a player patient gets 100 gems (`You are healed! Celebrate with 100 Gems!`); `audio/double_chance.wav`; world sees `<surgeon> cured <patient> of <illness>!`.
- Surgery Day (auto-holiday 5): 10% swap of 1242→4328, 1244→4326, 1246→4330, 3536→4324; 10% extra item 4334 (`You also swiped a Spare Body Part!`); malpractice/recovering last only minutes. Holiday strings: `` `3*** It's Surgery Day!`` Start cutting people open! ``, `` `3*** Surgery Day has ended.`` … ``. Seasonal extras: 2% item 2240 when its holiday splice check passes; holiday 9 adds 1–4 Tree Decorations (3204).
- Challenge score type 2 = `max(1, 50 − toolsUsed)`.

Dependencies: wrench dialog, dialog framework, inventory, playmods (Recovering/Malpractice/in-surgery), tile flags + tile updates, achievements/quests (optional), holiday system (optional).

## Fishing and Lobster Traps (ClientFishing)

**Label: timers, tables and reward maths confirmed; the cast preconditions are known only from adjacent strings (the handler lives in the generic item-use path in GameWorld and its string arguments were dropped), so their order is uncertain.** Relevance: **medium**. Size: **M** for rod fishing (about 300 lines including the table), **+S/M** for lobster traps.

Key functions: `ClientFishing::StartFishing @007c39e0`, `Update @007c3c00`, `PunchedWhileFishing @007cb6c0`, `TryToCatch @007c9330`, `ChooseItem @007c7670`, `QuitFishing @007c3ae0`, `BroadcastFishingEvent @007c3980`, `CatchOfTheDay @007c3e50` (+ seeded part `@004744ca`), fish table in the constructor `@007c79d0`, `BaitLobsterTrap @007c3ed0`, `PunchedLobsterTrap @007c4fd0`, `GetFishingSecret @007c4700`; free `IsFishingRod @007757a0`, `IsBait @007757d0`, `FishMaxSize @007c3900`.

### Trigger and preconditions
- Use a bait item on a water tile while a rod is equipped. Refusals: `You'll need a fishing rod to fish!`, `You can only fish in water, oddly!`, `There's stuff in the way there!`, `You're scaring the fish by being in the water!`, `You can only fish in the water at your feet in front of you.`, `Sit perfectly still before trying to fish!`, `You need backpack space to fish!`.
- Rods: 2912, 3040, 3008, 3010, 3100. Bait: 2914, 3012, 3014, 3016, 3018, 3020, 3098, 3218, 3432, 4246, 4248.
- State per client: target tile, cast position, active flag, bait id, rod id, bite tick, "bite shown" flag.

### Loop
- On cast: bite time = now + `RandomRange(3000, 30000)` ms (halved with rod 3010). A fishing packet (type 0x1f; tile x/y, netID, sub-event 0 = start, 2 = stop) is broadcast to the world.
- `Update` each tick: the tile must still be water with empty foreground and the player must stay within a small radius of the cast position, otherwise `Sit still if you wanna fish!` and stop. At bite time: splash effect 0x22 above the tile plus positioned `audio/splash.wav`. If nobody punches within 1500 ms the bite is re-rolled.
- Punching while fishing calls `TryToCatch`: valid only from bite time to bite + 1500 ms (3000 ms with rod 3008); otherwise `There was nothing on the line!` and fishing stops.

### Catch selection
- Bait → category mask and max weight: 2914 → 0x01 / 10 lb; 3012 → 0x02 / 25; 3014 → 0x04 / 50; 3016 → 0x08 / 100; 3018 → 0x10 / 200; 3020 → 0x20 / 200; 3098 → 0x40 / 200; 4246 → 0x40 / 20; 4248 → 0x40 / 100; 3218 → 0x80 / 200. (Secret-text names in mask order: Wiggly Worms, Shiny Flashy Things, Salmon Eggs, Fishing Flies, Shrimp Lures, Whizmo Gizmos, Otherworldly Bait, Candy Cane Bait; 0x100 = Lobster Trap; 0x200 = "only in total darkness", requires tile background 3556.)
- Candidates: entries whose mask intersects the bait mask and whose min weight ≤ bait max; pick uniformly. Weight = `RandomRange(1, min(fishMax, baitMax))`; rod 3040 multiplies by 1.25 (capped); non-fish items always count 1. With bait other than 3020 and weight > 100 there is a small chance the catch becomes 1× item 3020. Invalid bait falls back to item 846 ×1 (logged).
- Fish table (item: min–max lb / mask hex): 846:1–1/1f, 344:1–1/1f, 444:1–1/0e, 3008:150–200/10, 3184:100–200/1f, 3448:190–200/1c, 3810:190–200/1c, 3012:1/01, 3014:1/02, 3016:1/04, 3018:1/08, 1520:1/34, 1522:1/38, 1542:1/2c, 3022:1/32, 3028:1/23, 3024:100–200/30, 3000:1–15/27, 3026:5–30/2c, 3030:10–50/26, 3032:15–90/3c, 3034:10–120/31, 3036:20–160/3a, 3038:1–70/2f, 3814:20–160/22c, 4958:20–200/30, 3092:30–200/40, 3094:1–200/40, 3096:1–200/40, 1208:1/40, 1992:5–200/40, 1198:10–200/40, 1200:15–200/40, 1220:50–200/40, 1202:25–200/40, 1238:30–200/40, 3222:20–120/80, 3220:1–200/80, 3224:1–150/80, 3226:15–180/80, 3228:1/80, 1360:1/80, 3204:1/80, catch-of-the-day-only fish 3434, 3436, 3438, 3440, 3544, 3550, 3620, 3746, 3820, 5100 (1–150, mask 0), lobster-trap entries (mask 0x100) 3450:20–150, 3452:1–100, 3454:100–200, 3456:30–100, 3458:1–50, 3460:1–200, 3464:150–200, 3812:190–200, 4760:200–200.
- **Bait 3432 (catch of the day)**: fish is fixed per day — holiday overrides (3440, 3436, 3434, 3550, 3620, 3746, 5100 by active holiday), otherwise a date-seeded RNG: 10% → one of 3438 / 3820 / 3544, else one of 3024, 3000, 3026, 3030, 3032, 3034, 3036, 3038 by roll band. Weight = `RandomRange(1, max×1.25)` capped at 200.
- Playmod 0xb5: weight ×1.05 (capped at the fish max).
- **Cursed rod 3100**: `Random(10)` — 0 `The curse eats your soul!` (death, no catch); 1 `Yikes, a giant fish!` (weight doubled, at least 100, capped at max; at exact max a small chance of item 4960, logged as "Megalodon"); 2 `You catch an amazing fish, but it explodes in your face!` (effect, no catch); 3 `You face the curse of undying bait!` (bait refunded); 4 `The Eye of Growganoth is upon ye!!` (player is sent to world GROWGANOTH); 5 `You are cursed with more fish than you can handle!` (4 catches); 6–9 flavour text only.

### Rewards and messages
- One catch normally; daily bonus 1 adds a second, prefixed `` `8Bonus: `` ``. Item given or dropped at the player's feet, plus a thrown-item visual from the water tile (staggered 250 ms each).
- Text bubble: ``You caught a `2<lb> lb. <fish>!`` ``, `You caught an enormous …` when the weight is above the species max, ``You caught a `2<item>!`` `` for non-fish.
- XP = lb/10 + 1 (×1.3 with playmod 0xb3); playmod 0xaf gives lb/5 gems; quest progress type 0x0e and challenge type 1 by weight; a perfect item 3814 gives an epic-quest credit; holiday 9: 50% extra Tree Decoration (3204). `audio/teleport.wav` broadcast. A server event with `loot` / `rod` / `bait` fields is dispatched.

### Lobster Trap (tile 3448)
- Bait with 5 of a bait item: must have access (`That's not your Lobster Trap!`), be under water (`You won't catch a lobster on land...`), sit on a solid tile (`Lobsters don't swim. Put your trap on the floor!`), not be baited already (`That trap is already baited with 5 X!`); bait 3432 → `That bait is too fancy for lobsters!`, 3218 → `Lobsters don't eat candy!`; fewer than 5 → `You need 5 bait to bait a Lobster Trap!`. Success: `You baited the trap with 5 X!`, growth starts at `RandomRange(0, 233280)` s, tile flag 0x40 set.
- Punch: unbaited → `That trap isn't even baited!`; growth < 259 200 s (72 h) → ``No catch yet!\n`w(Bait: X)`` `` with growth info; ready for the next 172 800 s (48 h); after that `You left the trap alone too long, the bait is gone!`. Not on the sea floor: 80% `Your trap wasn't on the sea floor, so a fish ate the bait!`.
- Catch: uniform pick among mask-0x100 entries whose min ≤ the bait's max weight; weight `RandomRange(1, limit)`; XP lb/10 + 1; quest type 0x14; daily bonus 6 doubles (`Double items in your first Lobster Trap.`); message `` `9Your trap caught a … ``; item 3812 gives an epic-quest credit.

Dependencies: item-use path, water tile flag, inventory, effects/SFX broadcast, tile extra with growth timer (lobster), playmods and daily bonuses (optional).

## Carnival and its mini-games (AH_Carnival, CarnivalGame, CarnivalGameDef)

**Label: game table, timers, prize odds and strings confirmed; scoring direction for "down" targets in the shooting gallery, the type of game 9 and the map-building code are uncertain/not audited.** Relevance: **low–medium** (depends on a prebuilt CARNIVAL world). Size: **L** (six game types plus world setup).

Key functions: `AH_Carnival::AH_Carnival @008ca290` (game table), `ClientUsedDoor @008c9b00`, `ClientPunchedTile @008c9780`, `SetupCarnival @008cc4c0`, `WorldLoaded @008ccf40`, `HolidayStarted @008c9950`, `HolidayEnded @008ccd80`; `CarnivalGame::Update @008f78e0`, `Begin @008f3520`, `End @008f5460`, `PlayerPunched @008f77c0`, `PlayerGotInLine @008efe20`, `UpdateShootingGallery @008f2f30`, `UpdateGrowganoth @008f3b30`, `UpdateLion @008f3cf0`, `ConcentrationPunched @008f73f0`, `BouncePunched @008f06e0`, `ResetMirrorMaze @008f1c60`, `ResetDeathRace @008f25e0`, `RandomDeathRaceChallenge @008f21a0`, `ResetBounceGame @008f0cf0`, `DispatchGameComplete @008f3fc0`.

### Event shell
- Auto-holiday 0, three days each month, special world `CARNIVAL`. Strings: `` `8*** THE CARNIVAL HAS COME TO TOWN!!!`` Visit the world `8CARNIVAL``! ``, welcome `` `2The Carnival has come to Growtopia!`` Check out the fun and games in the world `9CARNIVAL``! Hurry, it only lasts 3 days! ``, end `` `8*** THE CARNIVAL HAS LEFT TOWN!!!`` They'll be back sometime next month! ``; entrance sign text `Welcome to the Carnival!` / `See you next time!`.
- Entry: a door of tile id 1910 whose destination starts with `:` costs one Golden Ticket (item 1898). None: `This game costs 1 Golden Ticket!`. Destination `WASTE986` takes the ticket for nothing (`Wow, what a waste of a ticket!`, achievement 0x4c) and warps everyone in the target rect. For the queue-based games the ticket is taken at the door (`You spent 1 Golden Ticket!`) and the player joins that game's line; a full inventory warns `` `4WARNING: You don't have inventory space to collect your prize if you win!`` ``.

### Game table (type; play rect x,y,w,h; door ids queue/start/exit; seconds; prizes common/uncommon/rare; extra)
1. Shooting gallery (type 0); 37,45,7,9; `135HGAMM`/`136HGAMM`/`137HGAMM`; 30 s; 1890/1894/1892; target score 30, target interval 4000 ms.
2. Shooting gallery (0); 69,45,7,9; `984GFTAS`/`985GFTAS`/`986GFTAS`; 30 s; 1886/1896/1934; 30 / 4000.
3. Growganoth climb (1); 1,22,5,32; `GLG723`/`GLG724`/`GLG725`; 40 s; 1884/1880/1936; shuffle interval 3000 ms.
4. Growganoth climb (1); 94,22,5,32; `GLG721`/`GLG722`/`GLG720`; 40 s; 1878/1930/1940; 3000 ms.
5. Concentration (3); 37,27,9,9; `DGF623`/`DGF624`/`DGF625`; 60 s; 1888/1928/1944.
6. Concentration (3); 62,27,9,9; `JKF915`/`JKF914`/`JKF913`; 60 s; 1914/1906/1938.
7. Mirror maze (4); 14,24,11,9; `ZDJ803`/`ZDJ804`/`ZDJ805`; 40 s; 1882/1872/1942.
8. Death race (5); 3,9,29,7; `RFI762`/`RFI763`/`RFI764`; 60 s; 2238/2220/2216.
9. Spikeball brawl (6, inferred); 77,19,10,17; `MJ472F`/`MJ473F`/`MJ475F` (+ `MJ474F`); 60 s; 2568/2570/2572.
Type 2 is an ambient "lion" animation (tile 1894 pacing along a row at random intervals), not a playable game.

### Common flow
- Idle game: every 2000 ms look for a player inside the queue door's tile rect and `Begin`. Ticket re-checked (`You seem to have lost your Golden Ticket!` → death). Solo games take the ticket here (`You spent 1 Golden Ticket.`). Player is moved to the start door, respawn set there, countdown started (`CountdownEvent(client, 0, seconds, score-or-−1)`), death counting enabled.
- While active: leaving the play rect teleports the player back to the start; leaving the world deactivates the game; timer hitting 0 → `End`. Score updates use `CountdownEvent(client, 2, 0, score)`; end uses `CountdownEvent(client, 1, 0, 0)`.
- Start bubbles: `` `8Good luck!`` Score <n> to win a prize! ``, `…Punch the target at the top to win a prize!`, `…Find all the pairs to win a prize!`, `…Get to the end to win a prize!`, `…Get to the end first to win a prize! If you're not first, you're last!`, `…Punch to create Spikeballs, and slay your foes!`; `You need an opponent for the game to start!`.

### Per-game rules
- **Shooting gallery**: 10 targets at rect-relative (x,y) with points: (0,7)=1, (2,7)=1, (4,7)=1, (6,7)=1, (5,5)=2, (3,5)=2, (1,5)=2, (2,3)=3, (4,3)=3, (3,1)=5. When no target is up, three random ones pop up (tile flag 0x40) for `interval + 500 − 500×points` ms. Punching target tile 1908 while up adds its points and hides it; punching it while down subtracts the points (floor 0). Win at score ≥ 30.
- **Growganoth climb**: every interval random tiles in the rect change (1226 toggles flag 0x40; 1222 ↔ 1224 swap), up to 6 per pulse. Punch tile 1908 at the top to win.
- **Concentration**: 16 cards on a 4×4 grid at odd offsets; face-down tile 1916. Punch reveals; a matching pair stays and scores 1; a mismatch flips back on the next punch; all pairs → win.
- **Mirror maze**: maze regenerated per run from a random seed; reach the last column at the top two rows to win.
- **Death race**: several queued players; obstacle rows built from 9-character patterns (`.` empty, `L`, `*`); checkpoints move the respawn point; first to the end column wins; losers get `` `8Sorry, <name> beat you!`` ``.
- **Spikeball brawl**: at least 2 players; punching an empty tile in the rect places a Spikeball (tile 2568), one per player (the previous one is removed, 1000 ms punch cooldown); dying removes you (`` `4You got beaten!`` ``); last one standing wins; `` `8Nobody won!`` No prize for you! `` otherwise.

### Prizes (`End`)
- Tier roll: common; 1/10 uncommon; 1/10 of those rare; then independent overrides 1/100 → item 3158 (×2 tier), 1/200 → item 3802, 1/1000 → item 2980 or 3010.
- Messages: `` `8You scored <n> points!`` You win a `2<item>``! ``, `` `8You only scored <n> points!`` No prize for you! ``, `` `8You finished with <s> seconds left. You win a … ``, `` `8You beat everybody with <s> seconds left… ``, `` `8You didn't make it in time!`` No prize for you! ``, no room → `` `4You didn't have room, so your prize fell on the floor! ``. `audio/achievement.wav` and confetti-style effects on a win.
- Also: 5 XP, win counter (extra stat 0x7a); every 50th win a bonus prize (`` `8For your <n>th Carnival win, you get a bonus … ``); 200 wins → epic-quest credit; quest progress type 10; challenge type 5. Achievements: gallery score ≥ 2× target (0x47), Growganoth without dying (0x48), 4-player death race (0x53), ≥4-player brawl (0x5b), finishing concentration/maze with more than half the time left.

Dependencies: holiday scheduler, a prebuilt or generated CARNIVAL map with the door ids above, door-use hook, punch hook, tile flag/tile update broadcast, countdown UI variant call, position correction/respawn, inventory.

## World "Game Generator" battles (Battle, BattlePlayer)

**Label: defaults, start checks and strings confirmed; rule-flag bit meanings partly inferred.** Relevance: **low–medium**. Size: **L**.

Key functions: `Battle::Battle @005d1070`, `Start @005d53d0`, `Restart @005d4c50`, `End @005d5b20`, `Update @005d7aa0`, `OnPlayerDeath @005d71d0`, `PlayerOutOfLives @005d6d30`, `Score @005d6270/@005d75c0`, `OnGoalStep @005d6420`, `OnFlagTouch @005d5780`, `PickUpDroppedFlag @005d1e20`, `AssignTeams @005d4ad0`, `DescribeBattle @005d2a30`, `DescribeWinners @005d3350`, `BroadcastTimeLeftIfNeeded @005d2250`, `GetPunchDamage @005d29e0`, `CanBreakBlock @005d27e0`.

- A lock-holder wrenches a game-generator tile whose extra data holds a game definition and presses ``add_button|start|`4Start Game!`` `` (dialog also has `add_text_input|gamename|Name:|…` and a help URL button). Checks: `Can't start a game in an unlocked world!`, `Only people with access to the World Lock can start games!`, `Can't start a game during another game!`, `Game couldn't start because there aren't enough players!`.
- Definition defaults: name `Classic Deathmatch`, 60 s, 5 lives/points, punch damage 1/3 of health per hit, block-damage divisor 3; options for free-for-all or teams, lives, score to win, respawn on score, goal blocks, flags (tiles 1622/1624, dropped flag object 1626 returns after 10 s), whether own/enemy blocks can be broken, auto-restart (`The game is restarting for another round in a few seconds!`).
- Flow: teams assigned, `audio/race_start.wav` + `interface/large/game_on.rttex`; 1 s ticks with `Game ends in 1 minute / 30 seconds / 10 seconds / 5..1 seconds!`; death handling (`` `4ONE LIFE LEFT!!`` ``, `<n> lives left!`, `<name> is out of the game, with <n> points!`, `<name> is the last player standing!`); end with `Time's up!`, `audio/race_end.wav`, `interface/large/game_over.rttex` and a winners line (`It's a tie!`, `<team> wins with <n>`, `Everybody quit!`). Blocks broken during the game are restored. No item rewards.
- Rule warning: `` `4RULE WARNING:`` You get points for touching a `5Goal Block`` but you didn't check `5Respawn On Score`` so people can score like crazy! ``

Dependencies: world lock ownership, tile extra for the generator, PvP damage, respawn, world object map (flags), per-player battle state, overlay/SFX variants.

## Pet Battles (PetBattle, PetBattlePet, PetBattlePlayer, BattleStatus, BattlePetDef, BattlePetDefList, TournamentBattle)

**Label: structure, triggers, rewards and strings confirmed; the ability/pet tables were not transcribed.** Relevance: **low**. Size: **L** (well over 1000 lines; `PetBattle` alone is about 4300 cleaned lines).

Key functions: `PetBattle::Init @00895c90`, `Update @0089f910`, `UsePower @00899db0`, `UsePowerBack @0089e460`, `CalculateHit @0088c960`, `AdjustDamageForElementsAndStatus @0088a820`, `DoDamage @00896d60`, `Heal @0088d820`, `DoSwap @008946f0`, `ApplyStatus @00895090`, `DescribeStatusApply @00891880`, `StatusExpired @00898c50`, `UpdateWeather @00899860`, `Win @0088f6f0`, `ForceForfeit @00891840`, `SendBattleState @0088bdb0`; `BattlePetDefList::SetupPetTrainer @00846820`, `DescribePower @00847050`, `GetPetByItemID @00846080`, `ChooseRandomPet @00846770`.

- Real-time 2-versus-2 pet fight between two players wearing a Battle Leash, or a player against a Pet Trainer NPC tile (tile id 3554, item type 0x4e). Triggers: wrench a player and press ``add_button|pets|`wBattle Pets!`` `` (the other accepts, `/yes`), or punch the trainer (`Why you punching me?! I challenge you to a Pet Battle! …`). Pets are built in a Battle Pet Cage by splicing three pets (10 World Locks per splice).
- Start checks: both sides must hold two battle pets; horizontal distance within bounds (`` `4You're too far apart to battle!`` ``, `` `4You're too close to battle!`` ``) and level ground (`` `4Battle on level ground!`` ``). Both players are frozen; broadcast `` `9*** A and B started a Pet Battle!`` ``. Disabled pets: `You can't use one of your pets in Pet Battles. …`.
- Each side: active pet + back pet, each with life, element, up to three abilities with cooldowns, and status slots. Abilities define damage/heal, element, cooldown, flags (cannot be dodged/blocked, hidden "Secret", auto-used when inactive, weather effect). Hit resolution handles dodge, block, fumble, element multipliers and statuses. About 45 statuses (burn, freeze, dance, infect, shield, retaliation, speed up/down, resurrect, spores, web, enrage, trauma, …) with apply text in `DescribeStatusApply`; weather effects `Toxic Gas`, `Soothing Mist`, `Firestorm` tick on both sides. Swapping brings in the back pet (`<pet> leaps into action!`).
- End: a side with both pets down loses; 120 s without action forfeits for `boredom`; leaving forfeits. World messages `` `9*** A defeated B in a Pet Battle!`` ``, `…forfeited a Pet Battle, so B won!`, `…tied in a Pet Battle!`; `audio/success.wav` / `audio/loser.wav`.
- Rewards (trainer fights only): 1 Pet Trainer Medal (item 3672) (`<trainer> gave you her Pet Trainer Medal out of respect to your skills!`), daily bonus 8 gives a second medal, a playmod gives +50 gems (`You also got 50 Gems!`), quest progress type 0x11; the trainer tile is removed with a smoke puff after losing. Player-versus-player fights give no items.
- `TournamentBattle` is only a small record used by the tournament manager.

Dependencies: battle-pet cage/leash tile extras and dialogs, a pet/ability definition table, a dedicated battle-state packet, freeze state, NPC tile.

## Adventure items (ClientAdventure)

**Confidence: confirmed (static decomp, old protocol); the per-player visual packets are protocol-specific.**

- **Feature.** Per-player "Adventure Inventory" (max 5 slots, shown above the nametag, lost on world exit) used to build puzzle worlds. Everything is personal: tile state changes are sent only to the acting player.
- **Item/tile IDs (decimal).** Collectible adventure items and their one-letter symbol: 1694 `R` Rope, 1696 `K` Key, 1698 `I` Golden Idol, 1700 `B` Banana, 1702 `T` Torch, 4716 `P` Pineapple, 4738 `G` Crystal Goblet (`AdventureItemSymbol` 00784f50, `ItemIDFromSymbol` 00784fe0). Machinery tiles: 4704 Brazier, 4708 Pedestal, 4712 Angry Gorilla, 4722 The Adventure Begins, 4740 Adventure's End, 4742 Tomb Robber; plus Gateway To Adventure, Locked Adventure Door, Rope Piton, Barrier, Idol Gate (handled in Tile/ClientDialog, IDs not resolved here).
- **Triggers.** Punch a placed adventure item → `PunchedAdventureItem` (called from GameWorld punch path). Step on/enter tile → GameWorld step handler (`ann/GameWorld.c` ~L5060-5290) calls `TheAdventureBegins`, `TombRobber`, `WinAdventure`, `AttemptToLightBrazier`, `AttemptToPlaceIdol`, `UseRandomDoor`; each requires player-centre distance ≤ a constant, else bubble `You can't reach that!`. Punch gorilla → `AttemptToFeedGorilla`. Death → `PlayerDied`. Any damage → goblets removed (`TakeAwayItemBySymbol('G')` loop in GameClient). Locked door passable when `HaveItemWithThisSymbol('K',1)` (Tile.c collision).
- **State (per client).** 5 item slots (tile pointers), fed-gorilla tile + tick, brazier-lit tick, idol-placed bool, one-use robber tile, adventure active flag, time limit (s), start tick, lives.
- **Rules.**
  - Pick-up: needs line of sight (`You can't reach that item!`), a free slot (`You can't carry any more Adventure Items!`), not already holding that same tile. On success: private bubble `You grabbed a <name> for use in your Adventures!` + particle 44 for that player; the item is hidden for that player only.
  - Brazier: consumes `T`; lit for **10 000 ms** for that player (all Barriers toggle for them); cannot relight while lit.
  - Pedestal: consumes `I`; permanent until adventure reset (all Idol Gates toggle).
  - Gorilla: consumes `B`; that gorilla is harmless for **10 000 ms**; only one fed gorilla at a time (feeding another re-angers the first); throws item 1700 at it, SFX `audio/eat.wav`. `TileIsDeadly`: gorilla is deadly unless it is the fed one.
  - The Adventure Begins (wrench-configured title text, time limit, lives): resets inventory, sets active, notification with `interface/large/adventure.rttex` + `audio/gong.wav`, starts countdown (`CountdownEvent`) if time limit ≠ 0.
  - Fail (time out or lives reach 0 on death): checkpoint reset to white door, teleported to main door, inventory reset, bubble `:~( I failed in my adventure!`, `audio/loser.wav`.
  - Adventure's End (only if active): world-wide console+bubble `<name> completed an adventure[ with N life|lives left] in <time>!`, action `/lol`, `audio/success.wav`, inventory + checkpoint reset.
  - Tomb Robber: text box of wanted symbols (e.g. `RKT`); Friendly = acts only if player holds all (takes all); Unfriendly = always triggers, takes whatever matches; One-Use hides it for that player; effects open/shut Tomb Gates and/or Idol Gates. Messages built from `<robber> wants [`2...]`, ` sneers at you`, ` smiles at you`, ` and sneaks away!`, ` and pulls a hidden lever!`.
  - Gateway To Adventure: door with 5 text lines + 5 destination buttons; each line may start with item codes `-X` (show if lacking), `+X` (show if holding), `#X` (show if holding; take on tap), optional leading `&` = AND instead of OR (`ButtonShouldRender` 00781b80, `GetVisibleButtonText` 00782130, `HandleButtonClick` 007822a0).
  - In-game manual: `GetDocs` 00786b10 (10 pages, long strings) served from a dialog button.
- **Rewards.** None (player-built content).
- **Size / deps.** L (≈500+ lines incl. docs dialog); needs per-player tile-visual overrides, tile extras for 6 tile types, door/checkpoint system, countdown UI call, dialogs. **Relevance: low-medium.**
- **Key functions.** `PunchedAdventureItem` 00783340, `TheAdventureBegins` 007828c0, `FailAdventure` 00782b50, `WinAdventure` 007859c0, `Update` 00782d50, `PlayerDied` 00782e80, `TombRobber` 00783b50, `UseRandomDoor` 00785040, `ResetAdventure` 00781060.

## Mod theater (ClientTheater / TheaterDB)

**Confidence: confirmed for structure; costume item names unresolved.**

- **Feature.** Moderator role-play "boss" scenes. `RaiseTheCurtain(id)` 00885b10: id 0 `Destructo` (world event id 16), 1 `Cultist` (event id 20), 2 `Prez Gob` (no event; Winterfest present goblin, triggered from a dialog; only one that does not require mod). Triggered by mod commands in GameClient (~L9608/9617) and ClientDialog (~L15721).
- **Rules.** Refuses if that event is already active in the world (`Event is already active in this world, can't have two of you doing it at once!`). Saves current clothing, gives and equips a costume (Destructo: items 466, 468, 576, 78, 1010; Prez Gob: 4260), renames to `` `4@Dr. Destructo `` / `` `1@Mysterious Cultist ``, clears country flag, closes trade, removes invisibility, spawns the linked world event, logs a mod note `MODTHEATER: <scene> started on <world>`. Boss has a health value (0.9 initial) shown as `<name at N% health>`; random taunt every 10-40 s (`SaySomething`, `/mad`); taunt lists in `OnModKilledGuy` 00886ef0 and `PrezGobSpeak` 00888300; Prez Gob periodically drops gifts (`gobdrop`). `EndScene` restores clothes/name.
- **Size / deps.** M; needs mod roles, EventManager, clothing. **Relevance: low.**

## Laboratory / E-Z Cook Oven mixing (Laboratory, LabRecipe)

**Confidence: confirmed (recipe table machine-extracted from the constructor; item names not resolved).**

- **Trigger.** Punch a tile whose item type is 39 (Laboratory 912, E-Z Cook Oven 1664, …) that is not disabled (tile flag 0x40 clear) → `GameWorld::ApplyEffectAfterPunchingTile` 005a3980 → `Laboratory::Process` 006dc380.
- **Rules.** Collect dropped-item stacks whose centre lies inside the tile rect. Exactly 3 stacks required: fewer → private bubble `I need 3 ingredients!`; more → `It won't mix more than 3 items at once!`; no recipe → `Those items don't seem to combine!`. A recipe = 3 (itemID, count) inputs → (outputID, outCount). Multiplier = min over inputs of floor(stack/count), capped so multiplier × outCount ≤ 200. Wildcards: `CHEM*` = any even ID in 2684..2694; `X*` = 1742 or 2702. Outputs flagged holiday-only require `HolidaySpliceCheck`. `LabRecipe::DoConversion` 006dbae0 removes consumed amounts, spawns output on the tile, logs `[R] %s lab-mix …`. Then achievement event 11, particle effect 44, bubble `SCIENCE!`.
- **Specials.** Output 2918: only on tile 912 with tile 2790 directly below and only when clock hour==0 and minute==0; always ×1; bubble `SCIENCE SO INTENSE YOU FREEZE IN YOUR TRACKS!`, effect 97, applies item-274 playmod for 20 s. Output 2072 → epic quest credit 11. Output 968 made on tile 1664 → achievement 66.
- **`SetRarities`** 006db8c0: outputs with rarity 0 get rarity = sum of the three input rarities (also applied to the seed).
- **Spirit Storage Unit** (`HandleSpiritStorage` 006ddeb0): overloaded unit explodes, world message `` `#[A `9Spirit Storage Unit`` exploded, unleashing N ghost(s), and bringing forth a <item> from The Other Side!] ``; depends on ghost NPCs (see NPC section of the main doc).
- **`PrintRandomRecipe`** 006dcd90: hint text `To make X, mix A, B, and C in a Laboratory or E-Z Cook Oven.` (used by Secrets).
- **Recipe table** (207 entries; `out×n←a×ca+b×cb+c×cc`, decimal IDs): 4742x1←2038x10+4444x10+2206x10; 4508x1←2038x200+4444x20+924x200; 4510x1←2206x200+4444x20+916x200; 4514x1←1962x200+4444x20+914x200; 4512x1←922x200+4444x20+918x200; 4516x1←922x10+4444x10+2038x10; 4552x1←916x9+4444x1+924x5; 4536x1←4544x1+4444x20+4412x1; 4410x1←880x2+3472x2+822x1; 4414x1←1458x1+386x200+4412x1; 4420x1←1458x1+386x200+4416x1; 4332x1←910x1+4338x200+4336x1; 4168x1←1178x2+4170x2+4174x1; 4170x1←4180x1+3248x1+100x10; 3872x1←3870x1+1058x3+1094x3; 3884x1←3870x1+1058x2+1096x2; 3888x1←3870x1+1058x4+1098x4; 3868x1←3870x1+1094x6+1828x1; 3896x1←3870x1+1096x5+1828x1; 3894x1←3870x2+1096x10+1056x1; 3914x1←3870x1+1098x7+1828x1; 3886x1←3870x20+1828x20+1056x20; 3816x1←3472x10+874x3+846x1; 3806x1←3804x1+428x20+1052x1; 3808x1←3804x1+430x20+1052x1; 3772x1←162x1+3260x20+1052x1; 3694x1←3764x10+1354x1+1492x1; 3630x1←3688x4+3692x1+3628x1; 3600x1←3468x3+664x1+880x2; 3588x1←3614x2+3246x2+3248x2; 2918x1←31x1+2916x1+72x1; 3474x1←3472x10+3468x3+846x1; 3418x1←3422x1+3424x2+528x10; 3546x1←3428x1+3468x2+880x3; 3446x1←2544x1+2546x1+2554x1; 3476x1←2544x1+2552x1+2554x1; 3528x1←3494x1+334x20+1052x1; 3300x1←3304x1+1730x2+3306x4; 3308x1←3312x8+3314x2+1970x4; 3214x1←3246x1+3244x2+3248x1; 3162x1←3198x1+3188x2+3190x2; 3160x1←3192x1+3188x1+3190x1; 2588x1←916x8+924x4+922x1; 2236x3←916x3+920x4+922x5; 2224x1←2222x1+1052x1+1384x20; 2222x1←2224x1+1052x1+1386x20; 1746x5←914x10+920x2+922x1; 1866x2←916x1+918x1+922x1; 902x3←914x10+916x5+918x1; 906x1←914x30+916x4+920x1; 770x1←914x1+916x5+924x2; 978x4←914x15+918x2+920x4; 926x5←914x5+920x2+924x4; 1384x1←916x10+920x12+924x4; 904x1←916x2+918x3+920x4; 772x1←916x10+918x3+924x3; 1310x1←918x3+922x1+924x4; 910x1←918x200+920x200+922x200; 922x1←920x10+918x5+924x20; 908x1←920x3+922x3+924x3; 1542x1←914x20+918x15+922x10; 956x1←880x4+954x1+874x1; 950x1←956x4+874x1+868x1; 958x1←956x2+954x2+196x6; 960x1←956x4+712x1+664x1; 964x1←956x3+664x1+962x1; 966x1←956x3+954x2+676x2; 968x1←950x2+664x1+866x1; 1018x1←592x1+282x20+1052x1; 592x1←1018x1+184x20+1052x1; 1030x1←42x1+162x20+1052x1; 42x1←1030x1+166x20+1052x1; 1036x1←956x4+954x4+342x1; 1044x1←866x1+184x20+1052x1; 866x1←1044x1+168x20+1052x1; 1014x1←1004x200+1005x200+1048x200; 1064x1←1058x5+1094x5+1096x5; 1066x3←1058x2+1094x2+1098x2; 1834x3←1058x2+1096x2+1098x2; 1070x1←1094x3+1096x3+1098x3; 1826x1←1058x7+1096x7+1828x2; 1812x1←1058x4+1094x4+1828x1; 1810x1←1058x5+1098x5+1828x2; 1808x1←1096x2+1094x2+1828x1; 1056x1←1096x4+1098x4+1828x6; 1054x3←1094x1+1098x1+1828x1; 1068x1←1096x4+1058x4+1056x2; 1060x1←1058x10+1094x10+1056x10; 1832x1←1058x3+1098x3+1056x1; 1806x1←1058x3+1828x2+1056x2; 1092x1←1096x5+1094x5+1056x1; 1062x1←1096x20+1098x20+1056x5; 1804x1←1096x20+1828x20+1056x20; 1836x1←1094x20+1098x20+1056x20; 1830x1←1094x8+1828x12+1056x4; 1824x1←1098x200+1828x50+1056x40; 1114x1←914x6+918x4+924x3; 1148x1←450x1+1140x20+1052x1; 450x1←1148x1+444x20+1052x1; 1162x1←914x20+916x10+922x1; 1254x1←1252x1+72x20+1052x1; 1252x1←1254x1+382x20+1052x1; 1316x1←1318x1+172x20+1052x1; 1318x1←1316x1+180x20+1052x1; 1378x1←900x1+1368x20+1052x1; 900x1←1378x1+4x20+1052x1; 1380x1←234x1+176x20+1052x1; 234x1←1380x1+170x20+1052x1; 1460x1←1458x1+386x200+362x1; 1462x1←1458x1+386x200+364x1; 1464x1←1458x1+386x200+366x1; 1466x1←1458x1+386x200+1470x1; 1822x1←1458x1+386x200+496x1; 2386x1←1458x1+386x200+2388x1; 2392x1←1458x1+386x200+2390x1; 2394x1←1458x1+386x200+2384x1; 1630x1←4x1+376x20+1052x1; 1764x1←1216x1+168x20+1052x1; 1216x1←1764x1+182x20+1052x1; 1760x1←1180x1+816x20+1052x1; 1180x1←1760x1+132x20+1052x1; 1740x1←1758x1+432x20+1052x1; 1758x1←1740x1+1748x20+1052x1; 1978x1←1178x1+260x20+1052x1; 1178x1←1978x1+688x20+1052x1; 2696x1←X*x1+CHEM*x20+1052x1; 1787x1←1492x1+1352x1+1396x1; 1789x1←1310x1+1354x1+1494x1; 2072x1←2206x200+1962x200+2038x200; 2496x1←2544x1+2546x1+2548x1; 2498x1←2544x1+2546x1+2550x1; 2500x1←2544x1+2546x1+2552x1; 2502x1←2544x1+2548x1+2550x1; 2504x1←2544x1+2548x1+2552x1; 2506x1←2544x1+2550x1+2552x1; 2508x1←2546x1+2548x1+2550x1; 2516x1←2546x1+2548x1+2552x1; 2514x1←2546x1+2550x1+2552x1; 2564x1←2548x1+2550x1+2552x1; 2562x1←2544x1+2548x1+2554x1; 2512x1←2546x1+2548x1+2554x1; 2556x1←2548x1+2550x1+2554x1; 2494x1←2550x10+2552x10+2554x10; 4582x1←4444x10+922x10+914x10; 4608x1←2548x10+2552x10+2554x10; 4554x1←2544x1+2550x1+2554x1; 4556x1←2546x1+2550x1+2554x1; 3462x1←2546x10+2552x10+2554x10; 4626x1←3138x1+2874x1+3086x1; 4662x1←1578x200+1586x1+710x1; 4644x1←1710x1+1712x1+1714x1; 4754x1←4752x1+922x1+4658x20; 2910x1←2866x1+826x20+1052x1; 2866x1←2910x1+172x20+1052x1; 2950x1←1796x1+254x20+1052x1; 1796x1←2950x1+262x20+1052x1; 2956x1←1218x1+1368x20+1052x1; 1218x1←2956x1+1208x20+1052x1; 4822x1←4824x1+1052x1+168x20; 4822x1←4826x1+1052x1+168x20; 4822x1←4828x1+1052x1+168x20; 4824x1←4822x1+1052x1+2856x20; 4826x1←4822x1+1052x1+1676x20; 4828x1←4822x1+1052x1+1678x20; 4986x1←1206x1+1052x1+1110x20; 1206x1←4986x1+1052x1+1112x20; 4956x1←3246x1+3248x2+2410x100; 5012x1←4180x1+5014x20+4338x20; 4996x1←4444x20+922x200+2206x200; 5060x1←5028x20+5026x5+2274x1; 5056x1←5026x20+5030x5+2274x1; 5058x1←5030x20+5024x5+2274x1; 5054x1←5024x20+5028x5+2274x1; 5050x1←5028x20+5026x5+2492x1; 5048x1←5026x20+5030x5+2492x1; 5052x1←5030x20+5024x5+2492x1; 5046x1←5024x20+5028x5+2492x1; 5066x1←5050x2+5048x2+5028x5; 5064x1←5048x2+5046x2+5026x5; 5062x1←5046x2+5052x2+5024x5; 5068x1←5052x2+5050x2+5030x5; 5072x1←3838x200+5054x4+5024x5; 5074x1←340x200+5030x5+5058x4; 5076x1←2272x30+5056x4+5026x5; 5070x1←3946x100+5060x4+5028x5; 5084x1←5072x1+5064x2+5062x5; 5078x1←5074x1+5062x2+5068x5; 5082x1←5076x1+5068x2+5066x5; 5080x1←5070x1+5066x2+5064x5; 5022x1←5018x1+898x2+4538x1; 5102x3←3870x1+1096x4+1094x4; 5098x3←3870x1+1094x4+1098x6; 5118x1←1096x3+3870x1+1098x10; 5198x2←3870x1+1058x10+1828x1; 5112x1←1056x10+3870x2+1058x20; 5200x1←1056x5+3870x4+1094x20; 5086x1←3722x75+970x50+3870x1; 5212x1←5210x1+4168x1+4538x1; 5242x1←4174x1+4192x10+786x1; 5246x1←5250x2+5252x2+5254x2; 5226x1←5224x1+3826x20+3486x10; 5228x1←5224x1+3822x20+3488x10; 5230x1←5224x1+3824x20+3482x10; 5224x1←5226x1+3830x20+3492x10; 5224x1←5228x1+3830x20+3492x10; 5224x1←5230x1+3830x20+3492x10; 5276x1←5284x1+3246x2+3248x1
- **Size / deps.** M (logic ≈120 lines + data table); needs dropped-object map and item metadata. **Relevance: medium** (classic crafting; cheap once drops exist).

## Chemsynth (Chemsynth)

**Confidence: confirmed for flow and constants; tool item IDs not resolved.**

- **Feature.** Puzzle mini-game: Chemsynth Processor tile 4430 with exactly 10 Chemsynth Tank tiles 4432 in a row to its right (an 11th tank invalidates it). One running Chemsynth per world (`GameWorld` owns one instance; `Update` from world tick).
- **Chemicals.** R 916, Y 924, G 914, B 920, P 918; colour cycle R→Y→G→B→P→R (`ColorCycle` 006317a0).
- **Flow.** Wrench processor → dialog `chemsynth` (`OnWrench` 00631ca0): label `` `9GrowTech Chemsynth`` ``, text `Chemical Synthesis System online. Press Start to begin synthesis.`, buttons `help` (Instruction Manual, 2 pages `next`/`prev`), `Start`; if running shows `Synthesis in progress: N% complete.` + `shutdown`; other processor running → `A different Chemsynth is currently running in this world…`; bad layout → `The Chemsynth can't function without exactly 10 Chemsynth Tanks connected in a straight line to its right.` Start → confirm page listing owned chemicals (`You have N Chemical R, …`), error if <5 of each, warning if <30 of each or missing tools, button `start2` `Really Start`. Start costs **5 of each** chemical (`You used up `w5 Chemical R, 5 Chemical Y, 5 Chemical G, 5 Chemical B, and 5 Chemical P`` to begin Chemical Synthesis!`).
- **Startup** 00636800: each tank gets random current colour and a different random target colour; tanks 1 and 6 start highlighted. **Update** 00635810: every **2000 ms** each highlight moves one tank right (wraps); invalid layout → shutdown. Leaving the world for a couple of minutes drains it (per manual).
- **Tools** (`OnUseDevice` 00635b00; only the owner, only on a highlighted tank; each use costs 1 chemical of the tank's current colour; messages `There's no Chemsynth running!`, `That's not your Chemsynth!`, `Use that on a Chemsynth Tank!`, `Only usable on the selected Chemsynth Tank!`, `You need 1 <chem> to do that!`): Centrifuge (rotate neighbours around target, as many as exist on the left; `Need tanks to the left/right to spin!`), Stirrer (swap left and right neighbours), Catalyst (advance colour by one, flood-fills touching same-colour tanks), Solvent (delete, shift left, random colour in last tank), Replicator (copy colour to the right, shifting right, last dumped; `No room to replicate!`).
- **Win** (`AttemptToWin` 00634ac0): all 10 tanks current==target → prize given or dropped, bubble `` `2Chemical Synthesis complete!``\nI created a `9<item>``! ``, `audio/piano_nice.wav`, quest progress type 24, and if daily bonus 9 fires a second prize. Prize weights (`GetChemSynthPrizes` 00631490): 4492:1000, 4494:800, 4482:500, 4466:400, 4472:400, 4460:300, 4456:200, 4458:200, 4462:100, 4538:100, 4464:50, 4478:10. During the zombie holiday the prize is always 4444 with the "cure this plague" text. Challenge score = max(10, (50 − tool uses) × 2).
- **Size / deps.** M-L (≈350 lines); needs tile flags/extras broadcast, dialogs, inventory. **Relevance: low.**

## Crystals and feng shui (CrystalSystem)

**Confidence: confirmed (recipes extracted); element field semantics inferred.**

- **Feature.** Crystal block tile holds up to 5 crystals. Using a crystal item (types 1..5 = items 2242, 2244, 2246, 2248, 2250) on a crystal tile appends its digit (kept sorted) to the tile's 5-char code (`AddCrystal` 0079c9a0; full → `That crystal's energy is already at its highest vibration!`). A 5-crystal code with no recipe shatters the tile.
- **Feng shui.** On tile creation 4 random targets in 20..120 for Earth/Fire/Air/Water (`SetupTileExtra` 0079c930). `CalcFengShui` 0079d1b0 sums, over the 3×3 neighbourhood, the rarity (<999) of each foreground and background item into its element bucket (item element field 0..3); water-flagged tiles add the Water Bucket (822) rarity to Water. `FengShuiOK` 0079d340: all four sums within ±6 of target (±15 if the world's weather machine is 5260, ±30 if the crystal sits on background 5258 "Chi Harmonizer", which is then consumed with `Your Chi Harmonizer helped to resonate the elements!`).
- **Wrench info.** `The crystals are silent.` / `The crystals sing of <possible results>` (`ReportPossibleCombos` 0079cb70); `PrintFengShui` 0079d480: `The crystals are in perfect harmonic resonance with the elements. A single tap should reveal their true essence.` or `…out of alignment… They need to be surrounded by [vastly|far|slightly] less/more <Element>… to seek a higher form.`
- **Break** (`BreakCrystal` 0079ddf0, on punch when full and feng shui OK): spawns recipe output, effect 97, +20 XP; if tile below is 3146, 1-in-5 chance to also return one random crystal from the code; code `55555`→2212 gives epic quest credit 12.
- **Recipes (code→item×count):** 22344→2252; 11333→2276×5; 11134→2274; 22333→2272×3; 12233→2270×10; 11444→2254; 22444→2256; 33444→2258; 13444→2260; 12444→2262; 23444→2264; 11233→2268; 22455→2266; 55555→2212; 11234→2590×5; 22244→2706; 11555→2754; 14445→2756; 33333→2812; 11133→2940; 11222→2942; 22233→2944; 11334→2972; 12355→3180; 11224→3424; 11122→3526×20; 11225→3582; 11223→3770; 44555→4124; 11335→4762; 11244→5204; 12344→5104; 13344→5106; 11124→5266; 11144→5268; 12234→5272×5; 11125→5274; 12223→5280×10; 12333→5270; 11145→392 (holiday 1 only).
- **Also hosts** `OnFindRadioactive` 0079e460 (Geiger counter find: weighted prize, counter 2204 → 2286 + irradiated playmod, `H.R. Geiger` attack text, 3% extra roll during holiday 1) — belongs with the Geiger system audited elsewhere.
- **Size / deps.** M; needs tile extra string + 4 ints, item element/rarity metadata. **Relevance: low.**

## Sewing machine and silkworms (SewingMachine, SewingRecipe, WormSystem)

**Confidence: confirmed for sewing; worm thresholds confirmed, some branches skimmed.**

- **Sewing.** Sewing Machine tile 3354 stores a list of 5 ints: bolt, stitch, bolt, stitch, bolt (added through its dialog; log `sew-add`). When the 5th is added `SewingMachine::Process` 008f8470 runs: exact ordered match against 48 recipes → gives/drops output, effect 44, bubble `SEWING!`, console `You sewed a <item>`, +20 XP, quest progress type 19 (output 3912 → epic quest 2). No match → bubble `Um, sewing?`, gives item 3358 (a mess). After a successful sew, 20% chance to roll up to 2 random stitches (`Random(7)`) and learn any not yet known (bitmask in extra-stat 0x79): `` `9You discovered how to do a `2<name> Stitch!```` ``, effect 48. Stitch names by index (order as listed in `StitchName` 008f8350): Straight, Locking, Triple Stretch, Zigzag, Overcasting, Saddle, Blind.
- **Recipes (`out←bolt,sN,bolt,sN,bolt`):** 3356←3348,s2,3348,s6,3346; 3360←3336,s0,3344,s0,3336; 3362←3338,s0,3344,s0,3338; 3364←3340,s0,3344,s0,3340; 3366←3350,s0,3344,s0,3350; 3368←3346,s0,3344,s0,3346; 3370←3342,s0,3344,s0,3342; 3376←3346,s3,3342,s4,3342; 3378←3346,s3,3340,s4,3340; 3372←3346,s3,3336,s4,3336; 3380←3346,s3,3346,s4,3346; 3374←3346,s3,3348,s4,3348; 3382←3336,s5,3336,s1,3342; 3384←3340,s0,3340,s3,3344; 3386←3352,s2,3352,s6,3344; 3388←3342,s4,3342,s0,3346; 3390←3344,s1,3344,s6,3342; 3392←3350,s5,3350,s2,3346; 3394←3352,s3,3350,s4,3348; 3432←3350,s5,3348,s1,3338; 3514←3336,s2,3350,s6,3342; 3516←3344,s3,3346,s0,3348; 3628←3336,s1,3346,s5,3342; 3776←3350,s5,3350,s6,3346; 3778←3348,s2,3344,s5,3348; 3780←3338,s6,3338,s1,3344; 3912←3892,s1,3346,s2,3892; 4130←3346,s5,3336,s6,3348; 4274←3892,s5,3336,s2,3338; 4276←3892,s6,3892,s1,3352; 4382←3336,s2,3344,s6,3346; 4384←3340,s4,3352,s1,3340; 4386←3344,s1,3344,s2,3346; 4388←3338,s0,3338,s5,3346; 4390←3348,s3,3344,s4,3348; 4402←3344,s1,3336,s0,3892; 4404←3340,s4,3892,s5,3340; 4406←3892,s3,3346,s2,3346; 4408←3348,s6,3892,s5,3336; 4392←3336,s3,3344,s3,3336; 4394←3348,s6,3338,s6,3338; 4396←3340,s2,3342,s2,3352; 4398←3342,s4,3346,s4,3342; 4476←3352,s1,3350,s5,3338; 4808←3338,s2,4804,s4,3350; 4806←4804,s5,3336,s3,3348; 4950←3344,s1,3344,s3,3346; 4952←3342,s1,3342,s3,3346. (s0 recipes are the stitch-less basics.)
- **Silkworm** (tile 3316, `WormSystem`): tamagotchi-style extra with food, water, colour (RGB), sick flag, growth timer. `FeedWorm` 005cda20: consumables classed by `IsFood`/`IsWater`/`IsSuperFood` (1488, 1662, 1602, 2002, 1056)/`IsSickening` (614, 540)/`IsMedicine` (782). Food or water adds 43 200 s (or 86 400 s for the larger class) up to a 259 200 s cap; over cap → `` … is too stuffed to eat!`` `` / `` … is too bloated to drink anything!`` ``; sick worm refuses (`` … is too sick to eat or drink!`` ``); medicine cures and tops food/water up to 300 (`` … got better!`` `` / ` is already healthy!`); sickening items, or any food with 1% chance, make it ill (`` … got violently ill!`` ``); neglected worm dies (` has gone to a better place.`). Items 126/128 mark it `devilish`/`angelic`. Eaten item's colour pulls the worm RGB toward it by 25 per channel (`EatColors` 005cd900). `Punched` 005cf690: if growth ≥ 86 400 s, consumes 86 400 and produces `RandomRange(1,11)` silk (10 if flagged) of the bolt colour nearest the worm RGB (`CalculateSilkColor` 005cf590): `<name> produced N <silk>!`.
- **Size / deps.** Sewing S-M (≈120 lines + table); worm M (≈250). Needs tile extras, dialogs, consumable-use path. **Relevance: low.**

## Terraformer (world generation)

**Confidence: confirmed for dispatch and default layout; one float constant (dirt-line fraction) not readable from the decomp.**

- **Feature.** Generates a brand-new world when no saved data exists (`GameWorld` load path, `WorldDBManager::GetTerraformValues` → `Terraformer::TerraformAsType` 006db710) and when a world is re-terraformed (all clients removed first). Types: 0 Default, 1 Beach, 2 Desert, 3 Harvest, 4 Mars, 5 Empty, 6 Undersea, 7 Cave, 8 Jungle; extra helpers `MakePyramid`, `RandomizeValhowla` (door IDs `ORG8974`/`BLU1872`), `MoveDoor`, `MoveLock`.
- **Default** (`MakeDefault` 006d4240): size 100×60 when unspecified (min 10×10). Let D = floor(h × k) (k is a rodata float; the live game's value is 0.4-ish — **uncertain**). Rows ≥ D filled with dirt (2) over cave background (14); rows D+1..h−6 get random rock (10) at 100/1000 density; rows ≥ h−6 bedrock (8); lava (4) random in rows h−10.. at 30/1000 and a second lava pass in rows h−8..h−6; main door (6) at random x in [3, w−3) on row D−1 with door label `EXIT`, bedrock under it.
- **Size / deps.** Default S (our server presumably has one already — compare against these rules); each themed biome M. **Relevance: high for Default, low for biomes.**

## Balloon Warz / factions (BalloonOMaticItem, BalloonWar*, Faction*)

**Confidence: structure confirmed; numeric tuning partially read; this is a time-limited live event.**

- **Feature.** Three-team (Faction 1/2/3) seasonal event with phases stored in DB config `faction_war_status`: 2 = Prep, 3 = War, 4 = Ended (`FactionWars::RealTimeRefresh` 004cbb60; logs `[FactionWar] Prep Phase Started` etc.). Players need level 10 or supporter (`You need to be at least `9Level 10`` or a `9Supporter`` to be a part of Balloon Warz`); faction is assigned on login and stored in table `faction(UserID, Faction)` (`FactionAssignNode`, `FactionDB`). Login broadcasts (`BalloonWarBroadcastNode`): `The `2Balloon Warz`` are coming! Start building your world and creating ammo for the war.`, `…are here! Go splat some fools!`, `…are over! The winners are:` + `1st/2nd/3rd: Team …`.
- **Balloon-O-Matic** (tile 4830; `OnBalloonOMaticFed` 004d77f0): players feed items; accumulated rarity converts to team balloons/ammo. Messages: `You'll need more rarity to create some balloons.`, `The `5Balloon-O-Matic`` has enough rarity. It whirs to life and creates…`, `Congratulations! You converted N rarity to balloons.\n`2BONUS``: …`. Intermediate drops: 4844 (weight 60, 5-10), 4846 (35, 2-8), 4848 (5, 1-5). Above 100 000 accumulated rarity explosion chance = (rarity − 100 000) × k; on explosion (`audio/explode.wav`, tile becomes 4832) 2-6 tiered prizes from a weighted table per faction (`GetTieredItem` 004d3f80), which can include a weather machine (4892; world message `` `8*** A Weather machine just got dropped in the world ``). Fragments (item 4894; 25% drop on a hit, `A Balloon Fragment Dropped`) can be fed for another weighted table (`GetItemFromFagments` 004d4280). Contribution prizes: `GetPrizeForContribution` 004d4400.
- **Scoring** (`BalloonWarsUserScoreNode`): hits on enemies give team points (`You have hit an enemy! Your team is awarded N points!`), kill streaks create bounties (`SPLAT ATTACK! You now have a Bounty.`, `DRENCHENATOR! Your Bounty increases.`, `BOUNTY CLAIMED! : …`); per-user rows in `balloonwarscore(UserID, KillCount, KillStreak, LBID, LBStartValue, PrizeCollected)`; rotating leaderboards keyed `bw_lb_<n>` in `bwleaderboard(LBName, LBValue)`; faction totals keyed `BW_`, `BW_2_`, `BW_3_` synced to DB on slow tick (`FactionScoreNode`). End prize: one item chosen by faction and final rank, `(rank + faction×3 + 2659) × 2` (`GiveEndPrize` 004e0120), once per user.
- **Plumbing** (one paragraph): `BalloonWarLeaderboardDB`, `BalloonWarScoreDB`, `FactionDB` are thin MySQL table wrappers (create-if-missing, get/insert/update); `BalloonWarsLeaderboardNode`, `FactionScoreNode`, `FactionAssignNode`, `BalloonWarBroadcastNode` are event-bus nodes attached to the app or a GameClient that cache and periodically flush those rows. No gameplay rules beyond the above.
- **Size / deps.** L (≈800+ lines with persistence); needs playmods (balloon hits), PvP hit events, DB/config, leaderboards. **Relevance: low** (seasonal).

## Ancestral artifacts (ArtifactDB, ArtifactRecipeModel)

**Confidence: structure confirmed; recipe ingredient IDs not extracted.**

- **Feature.** Upgrade recipes for four "Ancestral" items (Lens of Riches, Tesseract of Dimensions, Seed of Life, Totem of Wisdom), levels 1-4, each requiring riddle-described ingredients (`ArtifactDB::Init` 004b90a0 holds riddle strings such as `Bind a storm within a sphere, and place it in my grasp. Twice.`) plus a rotating "recipe of the day" ingredient chosen from 34 riddles (`SetRecipeOfTheDay` 004b7870). Day index = (unix time / 86 400) mod 34 (beta: / 120 s); `ResetOrNot` 004c14c0 rebuilds the cache when the day changes. Consumed by a ClientDialog upgrade dialog (`GetRecipeFromResultId` 004c17f0, `GetAllRecipe` 004c1180).
- **Size / deps.** M (mostly data); needs the upgrade dialog and item metadata. **Relevance: low.**

## Secrets of Growtopia (Secrets)

**Confidence: confirmed for content; caller not located in the per-class export (likely a consumable/telephone handler).**

- **Feature.** `Secrets::WhisperMeOne` 006e5260 returns one random hint string. Roll r = RandomRange(0,102): r<35 → fact about a random item (`X can be spliced from A and B`, `X has a rarity of N`, `X is so rare, it has no rarity at all!`, `X can't be created by splicing seeds!`, `X seems to be strangely mutated!`, `X can only be spliced when the time is right.`); <40 cooking secret; <50 `Laboratory::PrintRandomRecipe`; <65 random achievement hint; <67 `SewingMachine::SayARandomOne`; <80 pet-battle secret; otherwise a static tip from a list of ~90 strings built in the constructor 006e5d70 (safety tips, XP tips, surgery tips, `/rate`, `/top` hints, etc.).
- **Size / deps.** S (plus optional string table); needs splice metadata. **Relevance: low.**

## Diagnostics: BlackBox, BoxSample, TruthItem

**Confidence: confirmed (purpose), not gameplay.**

- `BlackBox` / `BoxSample`: rolling per-server performance recorder — per-sample packet counts by type (`REC`/`RSUB`/`SEND`/`SSUB`, TCP `REC`/`SND`), player count, lag and SQL time; fed from every packet (`OnPacket` 008c9170, `OnTCPPacket` 008c90f0) and dumped as text for admins (`GetSampleData` 008c6900: `Black box for S<n> has N samples:`). **Size S, relevance low**, no dependencies.
- `TruthItem`: an event-bus node attached to each GameClient at construction that subscribes to a punched event; `OnGotPunched` 004c6790 is an empty stub in this build. **Nothing to implement.**

## Moderation: permission model and in-game commands (GameClient)

**Label: confirmed (static decomp) unless marked uncertain.** Source: `references/server-binaries/ghidra_srv/out_server/by_class/GameClient.c`, `GameServer.c`, `GameWorld.c`, `LogonListener.c`, `ClientDialog.c`.

### Permission bits (profile "Settings" bitfield, `GameClient+0x114`)

| bit | meaning | evidence |
|---|---|---|
| 0x1 | banned (legacy flag ban; kicks 4 s after set) | `GameClient::SetSettingsBit @00528fc0` |
| 0x2 | muted | same |
| 0x40 | permamute ("MUTED FOREVER") | same |
| 0x4 | **SMOD** (super mod / admin) | `IsSMod @00516d50`, gate before `ProcessSMODCommands` |
| 0x200 | **MOD** | `IsMod @00516d60`; `0x204` mask = mod-or-smod |
| 0x800 | invisible (`/invis`) | `ProcessMODCommands` |
| 0x80000 | "legend" name state (`/legend`) | same |
| 0x800000 | Super Supporter (gets `/warp`, `/hidestatus`) | help text in `ProcessSlashCommand` |
| 0x1000000 | tournament ban | `SetSettingsBit` |

Extra tier **UltraMod** = hard-coded list of ~10 account IDs (`IsUltraModByID @00727060`); grants `/transferworld`, `/resetworld`, `/worldbalancetest`, `/phoenixcrown` without the SMOD bit. For our server make this a config list.

Other flags from the admin `/set` list: `mod, smod, supporter, ssupporter, countrylock, nolimit, noiap, namelock, fhide, nonotifs, daily, votw, wotd, tourneyban` (`AdminServer::SetBit @00503460`).

### Dispatch order (`GameClient::ProcessSlashCommand @00558c30`)

1. Every command is logged: `"<world> <name+id> CMD: <text>"` (`LogMsgChat`), and echoed to the sender as `action|log\nmsg|`6<text>`.
2. `/?` / `/help` → `">> Commands: /msg /status /broadcast /sb /cb /sdb /stats /top /ignore /time /who /me /radio /mods /uba /r /go /rgo /pull /kick /ban /wave /dance /love /sleep /facepalm /fp /yes /no /renderworld /omg /idk /shrug /trade /pb /furious /rolleyes /unaccess /report /rate /foldarms /fa /stubborn /fold /fc"`; mods (0x204) get appended `" /warp /warpto /curse /tape /tapecurse /info /infoex /remove /find /nick /ipcheck /ridcheck /invis /ghost /renameworld /banworld /boot"`; UltraMod/SMOD get `" /transferworld"`; SMOD gets `" /give /age /selfage /edit /unsafeedit /setbit /setweather /resetworld <sizeX> <sizeY> /dropall /modbackpack /exportworld /importworld /relocateworld"`; Super Supporters get `" /warp /hidestatus"`.
3. Player commands are tried first; after `/uba`, if `Settings & 0x204` and nothing answered yet → `ProcessMODCommands @0053fa60`; then if `Settings & 4` → `ProcessSMODCommands @005509f0`; on a test server only: `/togglemod`, `/makemeamod101`, `/makemeasmod101`, `/makemeapeon`.
4. For mods, the player versions of `/ban`, `/boot`, `/pull` are skipped (`(Settings & 0x204)==0` guards), so the mod versions apply.
5. Fallthrough: `action|log\nmsg|`4Unknown command.``  Enter `$/?`` for a list of valid commands.`

### Player-level (world-owner) moderation

| command | who | effect | key strings |
|---|---|---|---|
| `/kick <name>` | has build access where the target stands (`HasPermissionToKick`); target found by ≥3-char name prefix in world, mods are never valid targets ("You somehow doubt that would be a good idea.") | world broadcast `"<me> `4kicks`` <target>``"`-style line, target's respawn set to the main door, then `OnDamage` (kills → respawn at white door) | fail overlay `Can't `4kick``, is not in a locked area you control!` |
| `/ban <name>` (`/boot` alias, mods only use `/boot`) | must hold key to the **world lock**, target must not (`HasPermissionToWorldBan @005197a0`), target not mod; blocked while NPC type 9 exists in world | SFX `audio/repair.wav`; broadcast `"<me> `4world bans`` <target> from `w<WORLD>``!"`; `IPManager::AddAsBanEntry(ip, uptimeSec+3600, userID)`; target sent to `EXIT`; event 0x20 (`309_BAN_FROM_WORLD` tracking); console `You've banned <name> ...` | fail: `Can't `4world ban``, is not in a world you control!`; rejoin attempt: `` `4Oh no!`` You've been banned from that world by its owner!  Try again later after the world ban wears off.`` |
| `/uba` | world-lock access (mods bypass) | `IPManager::Clear` on the world ban list | `Can't unban all, there is no world lock on this world!` / `You don't have access to the world lock, so you can't unban all!` / `You've unbanned everybody from this world.` / mod variant `You don't really have access, but since you're a mod you've unbanned everybody from this world.` |
| `/pull <name>` | caller stands on a tile whose lock they hold a key to, and `HasPermissionToKick` on target | smoke poof at old+new position, `SendPositionCorrection` to caller position, world broadcast (pulls line), overlay to target `You were pulled by <name>` (200 ms), positioned SFX `audio/object_spawn.wav`; aborts any trade on both sides | fail: `Can't `5pull``, that player is not standing in an area you control!`, `You can't pull someone there.` |
| `/kickall` | `HasAccessToCurrentWorld` | 10-minute cooldown per world (`+600000 ms`); broadcast `"<name> has used `5/kickall``.  Everybody will be moved to the `wWhite Door`` in `55 SECONDS!``"`, SFX `audio/weird_hit.wav`, executes 5 s later (`GameWorld+0x3cc`), then `` `4(KICKALL ACTIVATED!)`` `` | `You use `5/kickall`` again in <time>`; `'Tis done.  You can use `5/kickall`` again after a ten minute cooldown period.` (`GameWorld::AttemptToKickAll @0058df60`) |
| `/unaccess` | anyone | removes own access from locks | (core lock system) |
| wrench → "World Ban" button | same rule as `/ban` | `add_button|worldban|`4World Ban``|noflags|0|0|`; re-check string `Can't `4world ban``, is no longer in a locked area you control!` | `ClientDialog.c` ~L4068 |

World ban duration is fixed **3600 s of world-instance uptime**; entries also expire in `IPManager::BanListMaint` (hourly world maint) and are matched on **IP or userID**.

### MOD commands (`ProcessMODCommands @0053fa60`; requires 0x200 or 0x4)

Most punishments are **not applied locally**: the game server sends `LogonListener::SendAdminRequest(type, text, myUserID, mySettings)` to the logon/master process, which routes to the sub-server holding the target and replies with console text. Request types seen: `setmod`, `setmodcursetape`, `warn`, `note`, `undonote`, `notes`, `rename`, `pull`, `info`, `infoex`, `playerreport`, `remove`, `tourneyboot`, `autoholiday`. A single-process private server can call the handlers directly. Sender always sees `Working...` first.

`setmod` text format: `"<playModType> /<cmd> <private|public> <user args>"` → `LogonListener::ApplyMod @006060a0` tokenises: `[0]` playmod id, `[2]` `public` flag, `[3]` target (partial name or `#id`), `[4]` minutes, rest = reason; an optional leading keyword in the reason selects the filter style (4 keywords → styles 2, 3, 0, default 1; **keyword literals not recovered — uncertain**). It then calls `GameServer::ApplyPlayModToPerson @004fb950`.

| command | tier | args | effect |
|---|---|---|---|
| `/ban`, `/pban` | mod | `<name> <minutes> <reason>` | playmod 0x1f (BAN), private/public announce |
| `/aban` | mod | same | ban, account-only variant (style keyword preset; uncertain) |
| `/curse`, `/pcurse` | mod | `<name> <minutes> <reason>` | playmod 0xd (CURSE → player forced to world `HELL`) |
| `/tape`, `/ptape` | mod | same | playmod 0x15 (Duct Tape, garbles chat) |
| `/tapecurse`, `/ptapecurse` | mod | same | both, via `setmodcursetape` |
| `/mute`, `/pmute` | mod | — | reply only: `Use /tape instead, get with the times, man.` |
| `/warn <name> <message>` | mod | | full-screen warning to target, stored in notes. Target gets notification (`interface/atomic_button.rttex`, `audio/hub_open.wav`) `Warning from `4System``: <msg>`; sender `` `6>>Sent warning to <name>`` or `He doesn't seem to be online now.`; log `MOD: %s WARNED %s -  %s` (`WarnUser @00502550`) |
| `/note <name> <text>`, `/notes <name>`, `/undonote` (smod), `/searchnotes` (smod) | mod | | NotesDB entries per account; `Getting notes...`; log `MOD: %s NOTED %s -  %s` |
| `/punish <name>` | mod | | opens punish dialog (below) |
| `/masstape`, `/massban`, `/masscurse`, `/massfreeze`, `/masskick` | mod | `<minutes> <reason>` (freeze/kick need no minutes) | `GameWorld::ApplyMassMod @0058fce0`: applies playmod 0x15/0x1f/0xd/0xb/0xc to every non-mod in the world except the caller; minutes capped at 7200; reason prefixed `Mass: `; reply `Used <mod> on <n> people in <world> (<reason>)`; error `Error, you need to specify how many minutes.  mass* commands can't be used to remove things, only add.` |
| `/massworldban`, `/mwb` | mod | | `GameWorld::ApplyMassWorldBan @0058eff0`: world-bans (1 h) every non-mod, each announced with the `world bans` line; `audio/repair.wav` if >1; reply `World-banned <n> people from <world>` |
| `/banworld` | mod | | toggles world flag 0x10 (NoGo). On: `World is now CLOSED to players.`, mass world ban, delete all ratings/reports, save. Off: `World is now opened to players again.` |
| `/nuke <bantime> <note>`, `/pnuke` | mod | minutes ≥1 + note | `DoWorldNuke @00530a40`: collects owner and admin IDs of every lock tile; refuses in unlocked world (`Used /nuke in an unlocked world. Assuming that's an accident and doing nothing!`); sends `setmod` bans for owner (`... (owner of <WORLD>)`) and each admin (`(admin of <WORLD>)`); mass world ban; sets NoGo; deletes ratings; saves. `/pnuke` also global-broadcasts `>> `4<WORLD> was nuked from orbit``. It's the only way to be sure. Play nice, everybody!` with `audio/bigboom.wav` |
| `/casinoban`, `/pcasinoban` | mod | | nuke with 80000 minutes and note `casino`; additionally every non-mod who has been in the world > ~2560 s gets `` `4NOTICE: You are being cursed for 8 hours for playing in a casino world. STAY AWAY from casinos!`` `` and a 480-minute curse (`playing casino <world>`) |
| `/pull <name>` | mod | cross-server | target (not SMOD: `` `4One does not simply `w'pull'`` an admin.' ``) is moved to caller's world and position; overlay `You were summoned by a mod`; smoke poofs unless target invisible; log `MOD: %s pulled %s`; if target on another sub-server → `pull` admin request |
| `/warpto <name>` | mod | | `WarpToUserID @0053bc50` (join target's world) |
| `/warp <WORLD[:door]>` | mod | | freeze, `Warping to world <W>`, `OnJoinRequest`; validates name with `IsValidWorldOrDoorName` |
| `/warptolock` | mod | | teleport to the world lock tile, `Poof!` |
| `/invis` | mod | | toggle settings bit 0x800, `OnBroadcastInvisState` |
| `/ghost` | mod | | toggle playmod type 3 (ghost/noclip) |
| `/nick <name>` | mod | 3–20 chars, `IsNameAllowed`; leading `@` or empty restores real mod name | `ChangeDisplayName`; strings `That name is reserved!`, `Desired nick is too short.`, `Desired nick is too long.`, `@ detected, changing back to real mod name!`; log `MOD: %s changed name to %s` |
| `/info`, `/infoex`, `/playerreport <name>` | mod | | account dossier via admin request (see AdminServer `GetInfoFromSQLID`) |
| `/find <partial>` | mod | | `AdminShared::FindPlayer` |
| `/ipcheck /ridcheck /sidcheck /maccheck /vidcheck /aidcheck /devicecheck <name>` | mod | | alt-account lookups (`AdminShared::*Check`) |
| `/remove <name> <count> <item>` | mod | | remove items (`GameServer::GiveItemFromString`, negative path) |
| `/rename <id> <NewName>` | mod | | `AdminServer::Rename` (soft rename + namelock) |
| `/renameworld <NewName>` | mod | | `AdminServer::RenameWorld`, note added; log `MOD: %s RENAME WORLD (or tried):%s to %s`; broadcast in world `This world has just been renamed to `5<name>` |
| `/reports` | mod | | "Reported Worlds" dialog (`OnRequestModReportsDialog @006afa60`, `end_dialog|worldreports`) |
| `/unreport` | mod | | `Removed all reports on this world.` |
| `/checklove` | mod | | `This world is loved <n>` |
| `/reloadworld`, `/saveworld`, `/hourly` | mod | | kick everyone and mark world for reload / save / force hourly maint |
| `/tourneyboot <name>` | mod | | sets tourney-ban bit; log `MOD: %s TOURNEYBOOTED %s` |
| `/setserver <n>` | mod | | move self to sub-server n (N/A single process) |
| `/magic` | mod | | 20 random effects around self over 2 s, `audio/magic.wav`, `You cast a spell!` |
| `/destructo` `/undestructo` `/cultist` `/uncultist` | mod | | ClientTheater costumes ("mod theater") |
| `/killsomeghosts`, `/defossil`, `/tourno` | mod | | debug helpers |
| `/transferworld <name>` | UltraMod/SMOD | | all locks → new owner, reset VIP doors, save, force reconnect; `Ok, all locks on this world transferred to <name>`; log `ULTRAMOD: ...` |
| `/resetworld <sx> <sy>` | UltraMod/SMOD | 0–255 each | regenerate world |
| `/gimmegems` | SMOD or beta-items server | | +100,000 gems (`Dished out 100,000 gems.`) |
| `/randompets`, `/legend`, `/legcheat`, `/ringcheat`, `/goalcheat`, `/biweeklycheat`, `/autoholiday`, `/lagthefuckout <ms>` | SMOD | | quest/pet cheats and debug |

### SMOD commands (`ProcessSMODCommands @005509f0`)

Ghidra could not decompile this function. All 83 commands were read from the assembly afterwards and live in
`moderation.hpp` and `smod_tools.hpp`; the list below was the first reading, from strings alone. Not ported: the
address and device lookups, `/master`, `/wtail`, `/setintvar`, `/setstringvar` (server farm management) and
`/lagthefuckout` (freezes the server). `/modbackpack` is parsed there and does nothing.

`/give <user> <count> <item>` (`Error.  Example: /give <user name/ID> <count of items> <item name or id>`; target sees ``Given `w<n> <item>``. Rarity: `w<r>`` ``; log `SYS: Gave %s %d (tried %d) %s`), `/sgive`, `/age <minutes>` (ages current map), `/selfage <seconds>` (`You've been aged by ...`), `/edit add|replace|addobject|clear|clearobject <n> <item>` and `/unsafeedit` (same in locked areas; `Terraforming world...`), `/setbit` / `/unsetbit <nolocks|immune|norank|noevents|nogo>` (`World bit set.`), `/setweather <num>` (`Base weather on this world set to `), `/dropall`, `/modbackpack`, `/exportworld <name>` / `/importworld <name>` / `/holidayimport` (`.map` files), `/relocateworld`, `/spawnevent <type> <worldID|-1>`, `/maint`, `/worldmaint`, `/ratingsworldmaint`, `/forceratingsupdate`, `/ratingsinfo`, `/changefaction`, `/addfossil`, `/itemstats`, `/whistlepig`, `/seedtest`, `/cheatpine`, `/growch`, `/master <cmd>`, plus bulk item cheats ("Cheat activated, gave you all blocks/seeds/items past N").

### Punishment core: `GameServer::ApplyPlayModToPerson @004fb950`

Signature (demangled): `(modUserID, ePlayModType, targetUserID, minutes, bool isPublic, eFilterStyle, comment, bool ignoreIfPresent, bool silent, customIssuerName)`.

- Playmod ids: **0xb freeze, 0xc kick, 0xd curse, 0x15 duct tape, 0x1f ban**, 3 ghost.
- Works on offline accounts (loads profile, edits, saves; offline curse also sets saved world to `HELL`).
- `minutes` capped at 0x100a40 (1,051,200 = 730 days). `minutes <= 0` **removes** the mod and its filter rows (`<Mod> was removed (...)`, `Removed <mod> from <name> (...)`, or `Didn't remove ...`).
- Duration = `minutes*60` s (kick = 1 s, freeze = playmod default).
- Target messages: ban → `WarnAndKick("You've been `4BANNED`` from `wGrowtopia`` for <time>")`; tape → warning `You've been `4duct-taped`` for <time>`; curse → `You've been `4cursed`` for <time>`.
- Private announce (world only): `` `#** ``<mod name> used `#<Mod>`` on <target>`#!** `` (issuer shown as `` `$The Ancients`` `` when no mod id). Public (`/p*`): networked global broadcast `` `#** `$The Ancient Ones`` have used `#Ban`` on <target>`#! ** `` + `` (`4/rules`` to see the rules!)`` (exact glue around names partly unresolved — uncertain).
- For curse/tape/ban: profile saved, NotesDB note on target and on issuing mod, log `MOD: <issuer> used <Mod> on <name> [<style>] for <time> (<comment>)`, and a **FilterDB row** is written (device/IP evasion, below). A ban with style 1 (device) longer than 19000 min also adds a 180-minute style-3 (IP) ban row. GSM devices downgrade device style to IP (style 3).
- Reply to mod: `Mod applied to <name> for <time> — <n> minutes.  (<comment>)`.
- Error replies: `No one online starting with that, or the ID# seems bad.`, `Bad playmod id`, `Ignored`.

Auto-ban: `GameClient::HardBanMe @0051e130(reason, style, minutes, altMinutes)` — if not already banned: hack log `ONHACK: AUTOMATIC HARDBAN ON %s (%s)`, ban with comment `Auto Ban: <reason>`, world broadcast `` `4** <name>`` AUTO-BANNED BY SYSTEM **`` (`$/rules`` to view rules)`` + `audio/keypad_hit.wav`; optionally a second account-only (style 4) ban.

Evade detection on logon (`GameClient` ~L15360): `FilterDB::GetFiltersByIPAndHash` for the connecting IP/device; any live curse/tape/ban row is copied onto this account for the remaining minutes (style 4, comment `Triggered by <name> (...)`), log `** EVADE: %s (%s) mod %d, %d min (%s)`, notifications `` `4Curse evade detected, this account `#has been cursed`` too.`` `` / `` `4Duct-Tape evade detected, this account `#has been duct-taped`` too.`` ``; an existing shorter mod is extended (`` `4Duct-Tape penalty extended for what you did on another account.``).

Note: nothing in the export calls `FailedInitialSwearCheck`, so its warning and mute are dead code and are not implemented.
Its word check, `IsSayingSomethingNaaasty @00722ef0`, is live in `DoBroadcast`: a flagged broadcast costs the same but only its
sender sees it (`swear::nasty`).

Swear filter: `FailedInitialSwearCheck @005299e0` → `` `4Sorry, we don't allow that kind of language on here.``  Kids are playing, man.  Next offense will result in getting `4muted/banned``. So desist, scallywag.`` `` (log `%s in trouble for saying %s`).

Settings-bit punishments (`SetSettingsBit @00528fc0`): mute → global `` <name> `5has been `4muted`` by the Ancient Ones (`4/rules`` to see the rules!)`` `` + notification `` `4YOU'VE BEEN MUTED`` ``; permamute → `` `4MUTED FOREVER`` by the Ancient Ones for being a horrible person``; flag ban → `` `5has been `4banned`` by the Ancient Ones for <reason>`` (default reason `being utterly useless (`4/rules`` to see the rules!)`), notification `` `4YOU'VE BEEN BANNED`` ``, disconnect after 4000 ms; tourney ban → `` `5has been `4banned`` from the Grand Tournament.`` ``; unmute → `` `6>> You've been unmuted`` ``.

### Punish dialog (`ClientDialog::OnPunishDialog @006cadd0`, `end_dialog|punish|Continue|`)

Title `Editing <name> (<logon>) - #<id>`; shows online state, hours played, active `` `4Banned`` `` / `` `8Cursed`` `` / `` `7Taped`` `` time, IP, alt accounts as `add_label_with_icon_button ... |edit_<id>`, `add_button|warp|Warp To User (in `5<world>)`, account notes (`Account notes:` / `No user notes yet.`), preset buttons `ban_14_dgh`, `ban_30_dgh`, `ban_60_dgh`, `ban_750_dgh`, `ban_750_badstuffonalts`, `ban_14_badstuffonalts`, `ban_750_hacker`, `fban` ("Fake auto-ban ... online only" → reply `User fake auto-banned.`), `embed_data|userID|<id>`. Button = days + canned reason, converted into a `setmod` ban.

**Size:** L overall (player kick/ban/pull/uba/kickall = M; ApplyPlayMod + mod command table = M; SMOD world-edit commands = M). **Dependencies:** playmods (ban/curse/tape/freeze/ghost), world locks/access, world door respawn, persistence of account flags + notes, console/overlay/notification variants (`OnConsoleMessage`, `OnTextOverlay`, `OnAddNotification`, `OnTalkBubble`), world rating manager (for `/banworld`/`/nuke`). **Relevance: high** (owner `/kick /ban /pull /uba /kickall` are core gameplay; mod set is medium).

## AdminServer / AdminShared (telnet admin console)

**Label: confirmed for command list (help text) and helper behaviour; argument details of rarely used commands not traced.**

- `AdminServer::Init @005017c0` listens on TCP `base_port + 2000 + serverID`; single session (new login kicks old: `Someone else logging in, kicking you off!`); banner `BuildoServe - Authentication requested.` then `Logon: `; success `Welcome, master.`; unauthorised `Not authorized for that command: `; line editor handles backspace/CR/LF (`AdminServer::Update @005092e0`). With profiling on, prints loop lag every 1 s (`Last loop: N ms, biggest: N ms - avg: N`).
- `AdminServer::ProcessCommand @00507100` command set (from embedded help): `/users [platform]`, `/worlds`, `/stats`, `/pstats`, `/unreg`, `/topearners`, `/topspenders`, `load` (reload config/news), `/shutdown <minutes>`, `/broadcast <text>`, `/set` | `/unset <id> <mute|ban|mod|smod|permamute|namelock|stealth|...>`, `/rename`, `/renameworld`, `/msg`, `/info`, `/infow`, `/find`, `/findw`, `/findbyvidhash`, `/warn`, `/ban`, `/pban`, `/ipban`, `/unipban`, `/ipcheck`, `/ipfind`, `/devicecheck`, `/emailfind`, `/setemail`, `/tail <n>` (and `/ptail /htail /iaptail /btail /stail /wtail`, shell-outs), `/modintstat`, `/dropall <id>`, `/killhash <id>`, `/tape /ptape /curse`, `/worldmaint`, `/rankedworlds*`, `/updaterankings` (`Rankings updated.`), `/wotd <name> [trophy]`, `/growie`, `/fixgrowie`, `/carnivalinfo`, `/autoholidaymaint` (`Forced autoholiday update.`), `/getintvar /getstringvar /setintvar /setstringvar`, log level, profiling toggle, `/mods` (`Mods online: `).
- Gameplay-touching helpers:
  - Broadcast: `/broadcast` → console to all `` `$Global System Message: ``<text>`` with `audio/dialog_confirm.wav`.
  - `OnShutdown @00501f30` (maintenance countdown; `Shutdown disabled.` when off).
  - `SetBit @00503460(userID, flagName, on)` — offline-capable; setting mod/smod also changes the display name if online.
  - `SetBitW @00501b70` world flags `nolocks, noevents, norank, nogo` (`World bit changed.`).
  - `Rename @005028c0` (soft rename + namelock; `<old> shall now be known as <new>`; `Name too long, dumbass`; `... is already a taken GrowID`), `HardcoreRename @00502ce0` (changes logon name).
  - `RenameWorld @00503dd0`, `SwapWorldNames @00504510` (owner must own both; blocked for WOTD; forces world close).
  - `DropAll @00506b10` (wipe inventory, reset backpack size), `DeleteUser @00503a70` (refuses if online), `BuyItem @0050afe0` (grant a store pack by code name), `SetAchieve @0050a300`, `DailyChallengeWin @00509b10` (notification `You got #<n> in the Daily Challenge!`), `SetWorldFlag @00502040` (country flag), `GetInfoFromSQLID @0050bb70` / `GetReportFromSQLID @00510d40` (account dossier: logons, hours, gems earned/spent, device ids, worlds, flags, level/XP, items, playmods, recent worlds, backpack slots).
- `AdminShared` (`@00725e20`…): name → userID/server resolution (`GetUserIDAndServerIDFromFirstWord @007264d0`: partial name or `#id`; rejects `%`/`^`; `Can't find user.`), `FindPlayer*` by name/email/IP/MAC/hash/VID/RID/GID/AID, `IPCheck/MacCheck/VidCheck/AidCheck/RidCheck/SidCheck/GidCheck/PassCheck/DeviceCheck/AltCheck` (alt-account searches by shared identifier; `PassCheck` refuses common passwords), `GetModsOnlineString @007305d0`, `GetPlatformStats`, `GetEventInfo @0072a490` (dump of holiday/tournament/challenge/zombie state — useful index of global event vars: `CarnivalDate`, `SurgeryDate`, `WolfDate`, `GeigerDate`, `LockeDate`, `TourneyPrizePool`, `challengeStart/Type/Scores`, `ZombieState/Infections/Kills/Seeds`), `GetIOTMInfo`, order lookups, `GetInfoFromWorldID @00738840` (owner, lock count, love, visits, flags, players).

**Size:** S for a minimal local admin console (broadcast, set/unset flag, give, shutdown, info); the original is L. **Dependencies:** account store, world store, moderation core. **Relevance: low** (operational); the `SetBit` flag names and broadcast format are worth reusing.

## FilterDB (ban/curse/tape evasion filters)

**Label: confirmed.** SQL table `filter`: `ID, CreationTime, ExpireTime, ModType, UserID, PlacerID, Platform, FilterStyle, IP, Comment, Hash, Mac, UID(VID), SID, GID`.

- `SetFilter @0083cb90(modType, userID, minutes, style, ip, hash, platform, placerID, comment, mac, uid, …, sid, gid)` inserts with `ExpireTime = NOW() + minutes`.
- `GetFiltersByIPAndHash @0083ef20`: live rows where `((FilterStyle=2 OR 3) AND IP = ?) OR ((FilterStyle=1 OR 2) AND (Mac = ? OR UID = ? OR SID = ? OR GID = ?))`, optional `ModType` filter. `NOMAC` placeholder skips MAC matching.
- Styles: **0 soft, 1 device, 2 hard (IP + device), 3 IP only, 4 account only (no row)** (`PrintFilterDataByIPAndHash @00841020`, `ApplyPlayModToPerson`).
- `RemoveFilterByIPAndHash @0083b6f0` (on un-ban), `RemoveExpiredFilters @0083aa60` (periodic `DELETE ... WHERE ExpireTime < NOW()`), `IPOrHashIsBanned @00840a60`, `GetSecondsLeftByFilterID @008406f0`.
- Note: despite the name this is **not** the chat word filter; chat/name filtering lives in free functions (`IsSayingSomethingQuestionableChat`, `IsNameAllowed @00725b40`, `IsAModOrSModName @00815440`, `StripDangerousFromChat`, `LooksLikeBotSpam`, `GetSpamRatingFromString`/`TriggeredSpamFilter`).

**Size:** S (in-memory/SQLite list keyed by IP + device ids with expiry). **Dependencies:** login (device identifiers), moderation core. **Relevance: low** for a private server (medium if public).

## IPManager (per-world ban list / visitor counter)

**Label: confirmed.** A `map<uint ip, {int value, int userID}>`; each `GameWorld` owns two: `+0x8` world-ban list, `+0x40` per-day counter list.

- `AddAsBanEntry @00812a60(ip, expireUptimeSeconds, userID)`; `IsOnBanList @008116a0(world, ip, userID)` — match on IP **or** userID, expired entries (world uptime seconds > stored) are erased on check; players with world-lock access are never blocked; join fails with reason 3 (world-ban message). `BanListMaint @00811800` purges expired entries from `GameWorld::OnHourlyMaint`. `Clear @00812880` on `/uba`. `PrintAsBanList @00811870` → `Ban list has N entries:` / `No one on world ban list.`; each line `<name> (...) banned for <time>`.
- Because expiry is relative to world-instance uptime, bans vanish when the world unloads.
- Second instance: `ModNumber @008128f0(ip, +1)` counts distinct visitor IPs staying ≥20 s in an unowned world (feeds an achievement stat); cleared in `OnDailyMaintIfNeeded`.

**Size:** S. **Dependencies:** world join path, world lock access. **Relevance: high** (it is the storage behind `/ban`).

## FraudMaster

**Label: confirmed empty.** `FraudMaster::Update @005ebeb0` has no body; constructed in `GameServer` and ticked each frame. Nothing to implement. **Size:** none. **Relevance:** none.

## ServerTrackingNode (analytics)

**Label: confirmed (names only).** Listens on the `GameClientEvents`/`GameServerEvents`/`GameWorldEvents` dispatchers (`OnAdd @0057f180` registers ~25 handlers) and emits numbered telemetry events with key/value payloads: `100_SESSION_START`, `102_AUTHENTICATION`, `200_IAP`, `201_STORE_ENTRANCE`, `202_SECONDARY_STORE_PURCHASE`, `204_GROWTOKENS`, `300_WORLD_VISIT`, `301_LOCK_WORLD`, `302_WORLD_LIKE`, `303_WORLD_CATEGORY_ASSIGN`, `305_DROP`, `309_BAN_FROM_WORLD`, `310_ITEM_EQUIP`, `313_SEED`, `314_SPLICE`, `315_HARVEST`, `318_TRADE_1/2`, `320_VENDING_MACHINE_INTERACTION`, `324_FISHING`, `326_RINGMASTER_QUEST`, `327_RINGMASTER_REWARD`, `328_CARNIVAL_MINIGAME`, `407_LIFEGOAL`. Event-driven, no timers. Out of parity scope (telemetry); its value is as an index of the server's internal event hooks. **Size:** none. **Relevance:** none.

## StatsDB (global key/value store)

**Label: confirmed.** SQL table `stats(ID, Name, IntVal, FloatVal, StringVal)` with `GetInt/SetInt/AddInt/ModIntStat`, `GetFloat/SetFloat/ModFloatStat`, `GetString/SetString`, `VarExists*`, `DeleteVarsStartingWith`, `PrintAll` (`@00832820`–`@00838fb0`). Holds cross-server globals used by other systems: event dates (`CarnivalDate`, `SurgeryDate`, …), `TourneyPrizePool`, `challenge*`, `Zombie*`, `phoenixcrown`, `wotd_id`, `TotalIOTMSold`. Synchronous per call, no tick. A private server needs only a small persisted `map<string, variant>`. **Size:** S. **Dependencies:** persistence. **Relevance: low** (infrastructure that event systems depend on).

## Summary table

| system | trigger | size | relevance | dependencies |
|---|---|---|---|---|
| Random world events (EventManager/Event/EventDB) | Server timer (720–1250 s scaled by population), one populated world per tick; mod force-by-id | M | high | random ground drops with ids, pickup hook, notification + music variants, server tick |
| NPCs (ghosts, blasts, bees, piñata) | Event 35, old worlds, blaster tiles, lab failures, Cinco piñata | S (ghost slime only) / L (all) | low–medium | 5.63 NPC packet, playmods, world tick, tile extras |
| Auto-holiday framework (AH_Base + flag holidays Surgery/Wolf/Geiger) | Calendar / master state; hooks from login, door, punch, world load | S | medium | scheduler, global broadcast |
| Night of the Comet | Monthly 24 h; dust top-up every 300 s | S | low | auto-holidays, ground drops, weather |
| Locke / Lock-Bot shop | Auto-holiday 2 tile 2398; Lock-Bot tile 3682; wrench | M | medium | dialogs, inventory, tile placement, timer |
| Sales-Man phone shops (SalesmanDef) | Telephone number, `buyID` buttons | M | low | telephone dialogs, prize odds tables |
| Daily Challenge | 2 h every 23 h; scored by other systems | M | low | scored side systems, supporter flag |
| Grand Tournament | Monthly 5 days, world TOURNAMENT, ticket item | L | low | pet battles, template worlds, leaderboard |
| g-Virus Pandemic / Apocalypse | Global infection counters | M | low | g-Virus playmod, PvP hook, ground drops |
| World ratings and categories | `/rate N`, `/report`, `worldcategory` dialog, world unload | M | medium | chat commands, lock access, dialogs, persistence |
| World rankings / honors | Periodic refresh; line on world entry | S | low–medium | visit counters, daily rollover |
| Video of the Week | Dialog list; admin add/remove | S | low | dialogs |
| World balancer | Join to a special world name | S–M | low | template map import, join path |
| Surgery | Wrench a player on hospital bed tile 1256, or Surg-E tile 4296; `surgery` dialog tool buttons | L | medium | wrench dialog, dialogs, inventory, playmods, tile flags, achievements/quests (optional), holiday 5 (optional) |
| Fishing (rod) | Use bait on a water tile with a rod equipped; punch on the bite | M | medium | item-use path, water tiles, inventory, effect/SFX broadcast, fishing packet, playmods/daily bonus (optional) |
| Lobster traps | Bait tile 3448 with 5 bait, punch after 72 h | S–M | low | tile extra with growth timer, inventory, fish table |
| Carnival mini-games | Monthly 3-day holiday; ticket doors (tile 1910, `:` ids) in world CARNIVAL | L | low–medium | holiday scheduler, prebuilt CARNIVAL map, door and punch hooks, countdown variant, tile updates |
| Game Generator battles | World-lock holder presses Start Game on a generator tile | L | low–medium | world locks, tile extra, PvP damage, respawn, world objects (flags) |
| Pet battles | Wrench "Battle Pets!" between leash wearers, or punch Pet Trainer tile 3554 | L | low | pet cage/leash extras, pet/ability tables, battle-state packet, freeze, NPC tile |
| Adventure items (ClientAdventure) | Punch adventure item; step on Begins/End/Brazier/Pedestal/Tomb Robber; punch Gorilla; Gateway dialog | L | low-medium | per-player tile visuals, tile extras, doors/checkpoints, countdown, dialogs |
| Mod theater (ClientTheater/TheaterDB) | Mod command / Winterfest dialog | M | low | mod roles, EventManager, clothing |
| Laboratory mixing (Laboratory/LabRecipe) | Punch item-type-39 tile with 3 dropped stacks on it | M | medium | dropped objects, item metadata, achievements (optional) |
| Chemsynth | Wrench tile 4430 with 10 tanks 4432; tools on tanks | M-L | low | tile flags/extras, dialogs, inventory, world tick |
| Crystals / feng shui (CrystalSystem) | Use crystal 2242-2250 on crystal tile; punch full tile | M | low | tile extras, item element + rarity metadata |
| Sewing machine (SewingMachine/SewingRecipe) | 5th entry added in tile 3354 dialog | S-M | low | tile extras, dialogs, extra-stats |
| Silkworm (WormSystem) | Feed/punch tile 3316 | M | low | tile extras, consumables |
| Terraformer | World creation / re-terraform | S (default), M per biome | high (default) / low | world tile map |
| Balloon Warz / factions | Seasonal phases from DB config; feed tile 4830; PvP balloon hits | L | low | playmods, PvP events, DB, leaderboards |
| Ancestral artifacts (ArtifactDB) | Upgrade dialog; daily rotation | M | low | dialogs, item metadata |
| Secrets | Hint request (caller not located) | S | low | splice metadata, lab/sewing tables |
| BlackBox/BoxSample/TruthItem | Every packet / admin dump / none | S | low | none |
| Owner moderation (`/kick /ban /boot /pull /uba /kickall`, wrench World Ban) | chat command / wrench dialog by lock owner | M | high | world locks + access, IPManager, door respawn, console/overlay variants |
| Mod punishments (`/ban /curse /tape /warn /nuke /mass*`, punish dialog, `ApplyPlayModToPerson`) | chat command with MOD (0x200) / SMOD (0x4) bit | M | medium | playmods (ban 0x1f, curse 0xd, tape 0x15, freeze 0xb, kick 0xc), account flags + notes persistence, FilterDB, HELL world |
| Mod utilities (`/warp /warpto /invis /ghost /nick /info /find /renameworld /banworld /reports`) | chat command, MOD | M | medium | world join, name state broadcast, ghost playmod, world rating manager |
| SMOD world/item tools (`/give /edit /age /setbit /setweather /resetworld /exportworld …`) | chat command, SMOD | M | low | item give, world generator, weather, tile edit |
| AdminServer / AdminShared | TCP admin console on base_port+2000+id | S (minimal) / L (full) | low | account store, world store, moderation core |
| FilterDB | written on ban/curse/tape; read on logon | S | low | login device ids, moderation core |
| IPManager | `/ban`, world join check, hourly maint | S | high | world join, lock access |
| FraudMaster | per-frame tick (empty) | — | none | — |
| ServerTrackingNode | internal event dispatchers | — | none | — |
| StatsDB | called by event/holiday systems | S | low | persistence |

## Recommended implementation order

1. **Owner moderation** (`/kick /ban /pull /uba /kickall`, wrench World Ban, IPManager world-ban list) — M. Core multiplayer expectation; only needs locks and door respawn.
2. **Random world events** (manager, 45-row table, tracked-find flow) — M. Most visible side system; needs only ground drops, pickup hook and the notification variant.
3. **Mod punishments and utilities** (`/ban /curse /tape /warn /warp /invis /nick /info`) — M. Needed to run a server; reuses playmods.
4. **World ratings and categories** (`/rate`, `/report`, category dialog, Top 100) — M. Self-contained once chat commands and dialogs exist.
5. **World rankings / honors line** — S. Cheap once visit counters exist.
6. **Auto-holiday framework + flag holidays** — S. Unlocks surgery day, comet, Locke, carnival.
7. **Surgery** — L. Largest self-contained player activity; dialog-driven.
8. **Fishing** — M. Needs the 5.63 fishing packet sequence captured first.
9. **Locke / Lock-Bot shop** — M. Lock conversion plus a small table.
10. **Laboratory mixing, crystals, sewing, silkworm** — M each. Tile-extra crafts with recipe tables.
11. **Night of the Comet** — S. Falls out of items 2 and 6.
12. **Carnival mini-games** — L. Needs the template world and balancer.
13. **Ghost NPCs** — S to L. Blocked on the 5.63 NPC packet.
14. **Game Generator battles, pet battles, tournament, daily challenge, zombie pandemic, Balloon Warz, adventure items, chemsynth, artifacts** — L/M each, low relevance; do on demand.
15. **Admin console, FilterDB, StatsDB, VOTW, analytics** — only as far as the systems above need them.

## Gaps and uncertain points

- `NPC::Update`, `NPCList::AddGrowga`, `PetBattle::TickStatus`, `PetBattle::PlayerUpdate` and the SMOD command handler failed to decompile; they were read from the assembly.
- The event-interval scale constant (`0x0093ed98`) and several float thresholds are data references the export does not show.
- Several reply strings are assigned from locals whose literals were not recovered (for example the `/rate` acknowledgements and the ban-style keywords).
- All item ids come from the old server's item database. Check each against the 5.63 `items.dat` before use.
- Nothing here was compared with a live 5.63 server; packet layouts for NPCs, fishing, pet battles and notifications must come from 5.63 captures.
