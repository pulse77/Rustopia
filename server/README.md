# Private server

This standalone C++17 server runs the private 5.63 protocol over ENet with CRC32 and range coding. It accepts both standard ENet datagrams and the native client's six-byte prefixed datagrams. It runs entirely on loopback, natively on Windows and Linux. Everything that differs between the two is in `src/platform.hpp`. You can build it without the old listener, server binaries or decompiler output.

## Start a game

On Linux, with GCC or Clang, CMake and Ninja, run from the repository root

```sh
cmake -S server -B server/build -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build server/build
ctest --test-dir server/build --output-on-failure
./server/build/growtopia-server --check-items
./server/build/growtopia-server
```

Start the client in a second terminal.

```sh
./client/target/release/growtopia-rs --protocol 5.62 --server 127.0.0.1:17236 \
  --assets ~/.local/share/Growtopia --items ~/.local/share/Growtopia/cache/items.dat
```

On Windows, with MinGW-w64, CMake and Ninja on PATH, run

```powershell
cmake -S server -B server/build -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build server/build
ctest --test-dir server/build --output-on-failure
.\server\build\growtopia-server.exe --check-items
.\server\build\growtopia-server.exe
```

Start your built client in a second terminal. The CLI spelling `5.62` selects the modern profile which emits version 5.63 and protocol 228.

```powershell
.\client\dist\growtopia-rs.exe --protocol 5.62 --server 127.0.0.1:17236 `
  --assets "$env:LOCALAPPDATA\Growtopia" --items "$env:LOCALAPPDATA\Growtopia\cache\items.dat"
```

Select **TEST** for the example map. The first visitor owns its lock. Type another alphanumeric name of 1 to 24 characters to create a persistent world. Custom worlds start unlocked. The server supports 128 world names and 64 connections.

Guests keep inventory and permissions only for their connection. For a stable identity add `--auth-mode account --auth-server http://127.0.0.1:17237/mock-auth` to the client command. Use the synthetic accounts documented in the [client guide](../client/README.md#growid-registration-and-login). Anyone on the machine can use them. Sign in before placing a persistent lock. A disconnected guest cannot recover ownership. The separate registration dialog creates process-local accounts in memory. **Never enter real credentials or expose these services through a proxy.**

Ctrl+C saves and stops. The default save directory is `%LOCALAPPDATA%\GrowtopiaRewrite\server`, on Linux `~/.local/share/GrowtopiaRewrite/server` (or under `$XDG_DATA_HOME`). Keep the entire directory together, including `next-id` which prevents guest ID reuse. The server takes an exclusive lock on the directory. TEST resets on restart. Autosave follows `GameServer::UpdateAutoSave`: every 600 s (the first run 300-900 s after start) the loaded worlds and the players in worlds are queued, then one world and one player are written every 800 ms; a world whose encoded data has not changed since its last write is skipped. Worlds also save when they unload and everything saves on clean shutdown. Mock accounts also save on disconnect. Replacements are atomic per file. A crash can lose up to about ten minutes of changes or split a trade across files.

| Option | Behavior |
| --- | --- |
| `--port N` | UDP 17236 by default |
| `--http-port N` | TCP 17237 for discovery, media and mock authentication. Zero disables HTTP. |
| `--items FILE` | Reads the installed v27 cache in place by default. Sends the same bytes on a cache miss. |
| `--assets DIR` | Serves local textures and audio under the installed Growtopia directory by default |
| `--data DIR` | Select a separate save directory |
| `--capture-dir DIR` | Optional private logs containing chat, paths, identifiers and packet data. Keep outside Git. |
| `--accept-proto N` | `proto=` value in the login acceptance settings, 228 by default |
| `--discovery-proto N` | `proto` field in the `server_data.php` reply, 0 by default |
| `--self-test` | Run offline tests with synthetic data |
| `--flat-worlds` | Create new worlds with the fixed test layout instead of the reference generator |
| `--mod NAME`, `--smod NAME` | Grant the in-memory moderator or super-moderator flag to that GrowID when it signs in. Guests never receive it. |
| `--test-server` | Enable the reference test-server commands `/makemeamod101`, `/makemeasmod101`, `/makemeapeon` and `/togglemod` |
| `--balloon-warz off\|prep\|war\|ended` | Fix the Balloon Warz phase instead of using the 28-day schedule. |
| `--no-events` | Disable the random world event timer and the auto-holiday calendar. `/spawnevent` and forced holidays still work. |
| `--holiday N`, `--autoholiday ID` | Start with seasonal holiday N, 0 to 12 or by its old name (1 `valentines`, 2 `stpatricks`, 3 `easter`, 5 `cinco`, 6 `summer`, 7 `harvest`, 8 `halloween`, 9 `christmas`, 10 `anniversary`, 12 `pineapple`), or force auto-holiday ID (0 Carnival ... 8 Geiger Day) on |
| `--growch "SIZE COUNT NEEDED"` | Set the Growch heart size, gifts so far and gifts needed at startup |
| `--sdb-cost N` | Growtokens for a Super Duper Broadcast. The default 0, as in the old config, leaves it to super moderators; 50 was the normal price. |
| `--parity-control` | Let scripts on this machine set up exact test scenes with `POST /parity/control`. Off by default. Worlds it touches are never saved. Combine it with `--no-events` to keep holidays out. Commands: [Server control](../tools/parity-563/FORMAT.md#server-control). |
| `--rate-min-seconds N` | Seconds a visitor must spend in a world before `/rate`, 300 by default |

### Play

* Try `/help`, `/inventory`, `/find dirt`, `/give 2 20`, `/drop 2 1` and `/trash 2 1`. All loopback players have sandbox commands.
* Use `/who`, `/msg NAME MESSAGE`, `/warp NAME`, `/respawn` and `/weather 3`. The client controls which weather IDs it can display.
* Wrench players for trade, messages, clothing, ignore and session friends. Both players must confirm the same offer. Travel cancels trades.
* Wrench signs, doors and world locks. Use a destination like `GARDEN:HOME` for a named door or `:HOME` within the same world.
* Plant and splice seeds, harvest trees, and collect drops. Spend gems in the store. Use consumables such as `/give 196 1` (Blueberry) on yourself or another player.
* World owners can use `/kick NAME`, `/ban NAME` (one hour), `/pull NAME`, `/uba` and `/kickall`.
* `/rate 1`-`/rate 5`, `/report`, `/category` (world lock owner) and `/top [category]` use the in-memory rating store.
* Moderators get `/ban /curse /tape NAME MINUTES REASON`, `/warn`, `/note`, `/punish`, `/mass*`, `/nuke`, `/banworld`, `/warp`, `/warpto`, `/pull`, `/invis`, `/nick`, `/info`, `/renameworld` and more; type `/help` as a moderator for the list.

## Rules from the historical server

The audits in [docs/research/server-parity](../docs/research/server-parity/) list every feature of the historical server export, with function addresses, and compare it with this server. These rules are implemented from them:

| Area | Behavior |
| --- | --- |
| Breaking | Rewards per `OnBlockSmashSpawnThings`: 1 in 12 the block, 1 in 4 a seed, else gems by rarity; the Lucky! mod and Apology Day give the block and five times the gems. Permanent items drop themselves. Seedless and dropless flags come from `items.dat`. |
| Gems and XP | Gems drop as 100/50/10/5/1 objects of item 112 and credit the balance. Breaks and harvests give `rarity/5+1` XP; levels need `50·L²+100`, up to 100. Level and XP are saved for accounts. |
| Trees | 1 to 4 fruit, a seed chance from rarity, harvest gems, a 50% seed back when an unripe tree is broken. Sprays add 1 hour, 1 day or 30 days. Splicing refuses spliced or grown trees. |
| Drops | Scatter by ±12/±8 px and merge on one tile up to the stack size. Edits need a 10.5-tile reach. |
| Equipment | 308 of the 309 historical clothing-to-playmod grants still match their 5.63 item names. Worn items change speed, gravity, knockback, punch damage (`6 + modifiers`), punch range (capped at 2) and double jump. Console lines announce mods added and removed. |
| Area locks | Small, Big, Huge and Builder's locks cover 10, 48, 200 and 200 tiles, filled nearest-first as in `AddTilesThisWouldLock`. Placement refusals use the reference messages. |
| New worlds | `Terraformer::MakeDefault`: sky to row 23, dirt with 100 rocks, lava rows, bedrock from row 54, and the main door at a random column. Blasts use the Beach, Desert, Harvest, Mars, Empty, Undersea, Cave and Jungle generators. |
| Owner moderation | `/kick`, `/ban`, `/pull`, `/uba` and `/kickall` with the permission rules and messages of `ProcessSlashCommand`. World bans are not saved across restarts. |
| Timed playmods | 12 slots shared with worn items, table durations, a once-per-second expiry tick, `KillWeakestSlot` eviction by priority, no stacking, exclusive food mods and Pineapple Magic. Timed mods add to the character state and skin. Console lines show the time left in the `IntToTimeSeconds` format. Saved for accounts; the time keeps running while offline. |
| Consumables | 244 of 247 historical rows still match their 5.63 names. All 48 timed-playmod items (wands on other players, Blueberry, food buffs, balloons), the playmod items of type 0 (Egg, Tomato, war balloons, Wolf Whistle and others), Antidote, Flipping Coin, food and 40 of the 43 combine recipes use the reference messages, target rules and XP. Fireball and the Curse Wand kill; the Curse Wand also sends the target to HELL. Experience Potion (+10,000 XP), paint buckets with the Paintbrush, hair dye and shampoo in a bathtub, the Birth Certificate name change and the eight world blasts, which create a world with the matching `Terraformer` generator. Cosmetic flag bits such as frozen or duct tape stay withheld until 5.63 confirms them. |
| Store | Nearly all of the 131 catalogue entries (those whose item names match 5.63) on the Home, Locks, Item Packs, Awesome Items, Weather and Growtoken tabs in the 5.63 page grammar. Gem and Growtoken prices, slot and stack checks, receipts and sounds follow `OnPurchaseItem`. Holiday packs and the zombie, comet and Balloon Warz items show on Home only during their event. Backpacks start at 16 slots and grow by 10 up to 196 for `100+100*((slots-16)/10)^2` gems. Gem packs are a logged local mock that always succeeds and charges nothing. |
| Achievements | All 100 rows. Blocks smashed and placed, trees harvested, gem balance, gems spent, items trashed, consumables used, backpack size, level and players in a world award them with +100 XP and the prize items. Saved for accounts. |
| Daily bonus | The 13 bonuses, daily reset, Gem Bonus, Life Bonus, Mega Bonus and the wrench-menu bonus list. Bonuses unlock with Level and Awesomeness. Saved for accounts. |
| Life goals | All 523 rows of `goal_definitions.txt`: three goals a day by Awesomeness band with different types, progress messages at each 10% and on completion, the wrench-menu goals list, and Crazy Jim on the Telephone (dial 12345 or "crazy jim"): give up, deliver, turn in. Prizes are a random seed, gems or XP, +1% Awesomeness and the Life Bonus Growtoken when all three are done. Smashing, rarity, planting, harvesting, providers, XP, surgery, fishing, fires, crystals, sewing, lobster traps, carnival wins, Pet Trainers, Game Generator defeats, Chemsynth and Sales-Man Growtokens count; goals for systems this server lacks (ghosts, Geiger Counter, Wolfworld, card battles, forging, Spirit Storage Units) can only be given up. Saved for accounts. |
| Lock access | The owner's lock dialog follows the 5.63 capture, with area-lock options (ignore air, recalculate) and Builder's Lock modes. Owners offer access by wrenching a player, who accepts within the 26-user limit. Holders can remove their own access, and `/unaccess` removes all of yours in a world. Strangers who punch a lock get "unable to pick the lock". |
| Placement and breaking | Untradeable items only by the world owner, world-lock-only items, one-per-world items, at most 8 security cameras, guarded items in public areas, Builder's Lock build-only and break-only modes. Item 1618 takes double damage. World Locks cannot be broken while untradeable blocks exist. Background items (actions 18, 22, 23, 28) go to the background layer. One punch per 150 ms and pickups within 10 tiles. |
| World messages | World Lock placed and removed broadcasts, "That area is owned by" with the locked sound, roulette results, essence and day-block drops, and dice rolls (extra type 8). |
| Providers | 12 historical providers (Cow, Chicken, ATM and others) from `setup_provider`: a random head start on placement, then `RandomRange(min,max)` of their item and 1 XP when ready, regrowing from the head start. |
| World ticks | Empty worlds unload 120 s after the last player leaves. Fires spread and burn out every 8 s as in `UpdateFires`, a Firehouse puts them out, and a water bucket puts out one tile. |
| World entry | Name checks, the 65-player cap, 20 new worlds per day, bans, minimum level, the reference entry and exit lines and sounds, and the 7 most recent worlds on the world menu. |
| Chat and commands | Chat is cleaned to 128 characters, with a spam score, shadow mutes and the peasants rule. Everyone has `/msg /r /go /rgo /broadcast /sb /cb /radio /who /me /time /stats /status /trade /ignore /fc /mods`, the 21 `OnAction` emotes with aliases and the 6 face emotes. |
| Health | 5 hit points, healing every 3 s, lava and spike damage, death with the 2.6 s busy time and respawn at a still-valid checkpoint. Movement steps over 700 px or speeds over 9000 are corrected. |
| Mod commands | `ProcessMODCommands @0053fa60` and the SMOD string list: timed ban, curse (the player is moved into `HELL` at once and every later join lands there), duct tape (garbled chat), freeze and kick through `ApplyPlayModToPerson @004fb950` with its 730-day cap, removal at 0 minutes, private and public announcements and notes; `/warn`, punish dialog presets, `/mass*` (7200-minute cap), `/mwb`, `/banworld`, `/nuke`, `/casinoban`, `/warp`, `/warpto`, `/pull` (the target is moved into the caller's world), `/invis`, `/ghost`, `/nick`, `/info`, `/find`, `/remove`, `/renameworld`, `/reports`; SMOD `/give`, `/setbit`, `/setweather`, `/transferworld`, `/resetworld`, `/spawnevent`, `/autoholiday`. Mod flags, punishments and notes live in memory. Guest punishments are keyed by name. |
| Random world events | `EventManager` 45-row table, the 720-1250 s population-scaled timer, holiday eligibility, tracked-find pickups and end messages. The Love-In, Pinata Bash, Infected, Dr. Destructo, Growch party, crimes, Wildfire, Pet Showdown, The Haunting and g-Virus Outbreak use the systems below; only the Cultist row (20) stays with the mod theater. |
| NPCs | `NPCManager @008fa920-008fd1a0` on game packet 34: ghosts and their slime, Ghost-in-a-Jar, jars and Neutron Pack beams, ghosts from Spirit Storage Units, bees, Blasters with their dialog, the Ultra Pinata, Growganoth's tentacles, ancient ghosts and the state sent on joining. |
| g-Virus | Biting, the white door and Zombie Jammer rules, cures by gun, the Pandemic counters, news, Info Sign 4488 and the Zombie Apocalypse (`AH_Zombie @008e1b40-008e34a0`). The counters live in this process; `/apocalypse` (SMOD) stands in for the master server. The same hit handler runs the Dr. Destructo fight, Deathmatch gems and the Cloak of Falling Waters. |
| Crime in Progress | `ClientSuperhero @007a4800-007c2be0`: card selection, all 34 Superpower and Cosmic Power cards, 19 villains with their card choice, results and status screens, the rules, prizes, the Henchman, the holiday villains and the secret in the top right corner. |
| Ratings and rankings | `/rate` refusals, one vote per player, 10-vote minimum, 30-day expiry, top 100 per category from worlds visited in 10 days, category dialog, `/report`, the 32-minute rating prompt (level 10 and a GrowID are needed), and the `Honors:` line from unique daily visitors. |
| World rankings, World of the Day, Video of the Week | `/top`, the Globe and Scoreboards open the rankings (`ShowTopWorldsEntrance @006133c0`), with 20 worlds a page, the category lists and the winner lists (`ShowVOTWs @0061e670`). Winners get the trophy, 10 Growtokens, King Of The World and Epic Quest 28. A daily pick and the Super Mod commands `/wotd [WORLD]` and `/votw PLAYER VIDEO-ID TITLE` stand in for the admin server. All in memory. |
| Balloon Warz (Faction Warz) | Teams, war balloons and their splashes, bounties, team points, the hourly leaderboard, the phase broadcasts, the winners' announcement and prizes, the Balloon Warz Leaderboard dialog and trophies, Balloon Repellent, Towel Rack, Filling Station, and the five-second Balloon Jammer and Guardian Pineapple countdowns (`FactionWars @004cacb0`, `BalloonWarsUserScoreNode @004e0120`). One day of preparation, four of war and seven to claim, repeated every 28 days as a stand-in; `--balloon-warz off\|prep\|war\|ended` fixes the phase. Scores and prizes not yet collected stay in memory. |
| Holidays | Nine auto-holiday flags with start, end and welcome messages, on the master server's monthly dates (three Carnival days, two Locke days, a day each for Surgery Day, All Howl's Eve and Geiger Day, comet on day 28); comet dust top-up every 300 s; Locke moves every 600 s and sells the 29-row lock shop; event Lock-Bots open the same shop. |
| Surgery | Hospital-bed patients and Surg-E robots, 18 illnesses, 14 tools with the reference skill-failure roll, per-turn update, death and cure rules, the 25,349-weight prize table, Caduceus compaction and Surgery Day extras. |
| Fishing and laboratory | Rod plus bait on water with the cast checks, 3-30 s bite, 1.5 s catch window, bait masks and weights, the date-seeded catch of the day, cursed-rod outcomes, fishing food and the daily Fish and Lobster Bonuses; laboratory mixing over the 207 reference recipes. |
| Daily Challenge | 16 challenge types with the recovered names and descriptions, Supporter-only scoring, top five ranking and its console lines, the ten-second cut-off, the Challenge Board dialog and yesterday's results. Fishing, surgery, comet dust, crystals and tree decorations score. Start times, type choice and prizes follow the old master server; prizes owed to absent players are kept in memory. |
| Crystals | Crystals placed on blank tiles grow clusters of up to five, 40 recipes (one holiday), feng shui from the 3x3 elements with Chi Harmonizer and Harmonic Lock tolerance, the wrench reading, Rainbow Crystal Block bonus and Crystal Crusher points. Clusters are saved with the world and sent as tile extra 20 (code string only). |
| Lobster Traps | Baiting checks (bait type, owner, water, sea floor, five bait), 72 h ripening and 48 h collection window, eaten bait, depth tiers and bait weight limits, catches from the fishing table. Trap state is kept in memory. |
| Sewing Machine | Bolt prompt and stitch dialog, 48 recipes over bolt-stitch-bolt-stitch-bolt, Patchwork Mess on failure, learning new stitches. Machine contents and known stitches are kept in memory. |
| Silkworms | Placed worms keep the 5.63 kind-31 extra (name, age, silk, food, water, colour, sickness) and age while their world is loaded: food and water drain, a shortfall makes them sick, over a day of sickness or 20 days of age kills, silk builds after the first day up to one day's worth. Feeding (FeedWorm): foods, drinks and food-drinks with their caps, Antidote, Devil Horns and Golden Halo marks, superfoods (10 threads), sickening items and the 1% chance; colours move 25 per channel toward the food's seed colour; punching a ready worm gives 1-10 threads of the nearest of nine colours; wrench status/rename dialog; Leash or Saddle turns it into a Leashed or Riding Silkworm. |
| Chemsynth | Wrench Processor 4430 with exactly 10 Tanks 4432: manual, start (5 of each chemical), lights move every 2 s, five tools on lit tanks (1 chemical each), all ten at their target → Synthetic Chemical (zombie-holiday prize table), Synth Bonus, Chemical Conundrum score; tanks use the kind-53 extra and flag 0x40 |
| Ancestral artifacts | Wrench the Ancient Altar for the Ancient Goddess dialog: 16 upgrade recipes (Lens of Riches, Tesseract of Dimensions, Seed of Life, Totem of Wisdom, levels 2-5) with riddle ingredients plus a 5x recipe of the day rotating over 34 days ((unix/86400)%34); completing the ritual takes the ingredients and gives the next level (ArtifactDB, ClientDialog::RequestArtificatUpgradePage). |
| Telephone | Wrench a Telephone (3898) within 96 px to dial 5-digit numbers: operator (0; "locke", "crazy jim", "beverly hills", "growtopizza"), GrowTech Pharma 2893, Crazy Jim 12345 (Life Goals and the Daily, Epic and Biweekly quests), Growtopizza 30912 (1 Big Lock buys a Pizza), Beverly Hills 90210, Nobody 77777, the 411xx riddle line (Warehouse when the digits are wrong) and Sales-Man 53785; reference texts from Telephone::Telephone @006f0b50 / HandleCallClick @006f5360. |
| Sales-Man | Four phone shops (Surgery/Caducei, Wolfworld/Wolf Tickets, Zombie Defense/Zombie Brains, Cooking/Mac n' Cheese Stars) priced by GetSalesPrice @006eba70 from the prize odds (min ratio, rounding step, multiplier, direct mode), Growtoken row, holiday items hidden; buying breaks big tokens (1 = 100) with change, plays cash_register and adds Sales-Man shwag (Sales Shades / Standee) except for Zombie and Cooking purchases. |
| Secrets of Growtopia | Using a Secret Of Growtopia (1050) consumes it and prints WhisperMeOne @006e5260: splice and rarity facts, cooking combos/grinding/recipes, Laboratory recipes, achievement hints, sewing recipes, fishing baits/weights/Catch of the Day and 93 static tips. Pet-battle secrets come from GetPetBattleSecret @00847ac0. |
| Pet battles | 168-pet table; server-side battle engine (elements, statuses, weather, swaps, cooldowns, trainer AI, boredom, forfeit); wrench/`/pb` challenges; Pet Trainer punch, instructions, medal shop and whistle; medal, daily-bonus, Battler's Beatdown and gem rewards. Battle state, events and the action bar use game packet 0x21; putting the Battle Leash on switches the leading pet. |
| Grand Tournament | Master Peng tickets (10,000 gems, level 20, half to the prize pool) and punching; ratings start at 2000 and change after each arena pet battle (K=32, a flee counts as a draw) with a world broadcast; 10 s arena match-making on 16 fixed slots; Dishonorable mod for fleeing; 1 Tourney Token per win, up to 20 a day; Prize Ladder with 15 levels; Snack Fu; Tournament Banner rankings (10-battle minimum, 20 per page); end-of-event statues and pool/20 × 7/4/2/1 gems; mod /tourneyboot. The TOURNAMENT world map is not supplied. |
| Game Generator battles | Generator wrench dialog (edit and info) and team dialog for team tiles; start checks and rule warning; Staging Platform and random team assignment with min/max sizes and Owner Plays; grave respawn; game timer and "Game ends in" messages; kill/last-standing/goal/flag/smash/die points, lives and out-of-lives; flags (take, drop on death, 10 s return, capture at a Game Goal); Game Block smashing by team rules; PvP punch damage; game_on/game_over overlays with race sounds; restore on end; reset on score; late joins; auto-restart countdown. Team joins (game packet 0x1b) and battle state, score, flag and end events (0x1c) are broadcast. |
| Carnival | Auto-holiday 0: Golden Ticket tent doors (waste, paid, queue), nine mini-games (shooting gallery, Growganoth climb, concentration, mirror maze, death race, spikeball brawl) with tile flag/tile updates, prize tiers, win texts, achievements, 5 XP, 50-win bonus and Daily Challenge type 5; countdown timer and score display (OnCountdownStart/End, packet 0x1c event 7); needs a world with the game door ids (carnival.map not available) |
| Mod theater | Mods: /destructo, /cultist, /undestructo, /uncultist (costume, name, world events 16/20, Cultist taunts); Prez Gob volunteer dialog during Winterfest (SMOD stand-in /prezgob), goblin chat and present drops; scenes end on leaving or when the event ends |
| Adventure items | Gateway To Adventure story/buttons with item codes, Tomb Robber, The Adventure Begins/Adventure's End with time and life limits (OnCountdownStart/End), braziers, pedestals, gorilla feeding, crystal goblets, Mystery Door, and the 13-page "How To Use Adventure Items" docs; per-player state through game update 35 |
| Hourly maintenance | Items 2302, 3554 and 3682 vanish a day after placement (`OnHourlyMaint`). |
| Drop and trash | `OnDropItem` rules: trade cancel, 5-second post-trade lock, whole fish, untradeables and World Key, open facing tile, 20 stacks, white door; scam warnings for players without world access. Trash refuses fists and wrenches, asks twice for untradeables and Diamond Locks (`trash_item2`). |
| Trade | Request alert and mutual start, 500 ms edit limit, 2-second accept delay, four slots, amount dialog, fish whole, double-accept confirmation with World Key scam warnings, backpack and fish checks, seller-first World Key acceptance, world broadcast of each side and World Lock ownership transfer. |
| Signs and doors | `sign_edit` (128 characters, Path Marker IDs under 12, zombie sign), `door_edit` with `door_target`, `door_name`, `door_id` and the public checkbox only inside a lock; Password Door prompt and `password_reply`. Gateway, switcheroo, boombox and race-flag checkboxes. |
| GrowID | `growid_apply` with the reference validation order and messages, `GrowID GET!`. Accounts stay in memory. |
| Friends and players | Friend requests (96 px, 400 friends, ignore checks), list, friend page, warp, message, removal, options, logon alerts. The player menu adds level, kick, pull and world ban inside locks you control. Friend links of accounts are saved; guests and in-memory GrowIDs keep them until the server stops. |
| Containers | Mailbox (20 letters, 3 per visitor), bulletin board (privacy and hidden names, removal), donation box (warm-up, 20 gifts), display block and vending machine (stock, both price modes, two-step purchase, Diamond Lock change, earnings). Filled containers cannot be broken. Contents, door passwords and race options are saved with the world. |
| Display tiles | Mannequins, Dressup Tables, Ticket Booth, Achievement Blocks, portraits and the Art Canvas, Fish Tanks and Fish Mounts, Solar Collectors, Spotlights, Super Music and Display Shelves (`display_tiles.hpp`). Spotlight targets and dressup cooldowns are kept in memory |
| World effects | Xenonite Crystal switches for everybody in the world, Bunny Eggs, Mini-Mod drop refusal and the jammer world tags (`world_effects.hpp`). The Ghost Charm only exposes its check until ghosts exist |
| Machines | Clothing Compactor, Food Grinder, DNA Extractor and Processor, Autoclave, Steam Organ, and the Anvil with its Forge: Smithing Tools, ring, apron, 1000 degrees of heat, Epic Quest 6 and the forging life goal (`machines.hpp`). During Balloon Warz the Balloon-O-Matic turns items and Balloon Fragments into balloons, buckets and prizes, and overheats (`balloon_o_matic.hpp`). Contents and settings are saved with the world |
| Battle Pet Cage | Caging, gene-splicing for 10 World Locks (CRISPR across elements), resequencing, renaming, and moving pets to and from the Battle Leash; the two leashed pets and their names are saved with the player (`pet_cage.hpp`) |
| Hoards and secrets | Locke's Mystery Box, Golden Treasure Hoard, Deep Iron, the Unicorn, Science Station, Cow, ATM, bait and Sheep Shears provider rules, the hidden Wizard's Staff and Shifting Scroll splices, starseed planting, and the "I knew it!!" door (`hoards.hpp`) |
| Tile families | Weather machines toggle the current world weather on an undamaged punch and clear it when broken; the current weather is sent with `OnSetCurrentWeather`. Heatwave, Background and Stuff machines have the `weatherspcl` dialog. Signal, Punch, Zombie and Balloon Jammers allow one each; the Signal Jammer messages, hides the world from the random list and shows `JAMMED` in messages and the entry tags. 32 Heart Monitors per world, checked across all worlds each second. VIP Entrance (owner-only placement and smashing, `vip_edit` list, public flag, World Lock owner reset). Security camera log (40 rows, repeats collapsed, seven filters, `camera_edit`). Slot machine (1 in 10), clocks, Ultra Pinata, Summer Surprise and Mystery Pinata drops. Fossils appear every 600 s with 4+ loaded worlds; Rock Hammer, Rock Chisel, Fossil Brush and the prep station follow the reference. Fire Hose and Cloak of Falling Waters put out fire; other punches on burning tiles fail. Giving Tree decorations and gifts. Race flags with the finish time. Destroyed checkpoints send holders back to the main door. Storage boxes (20 stacks, untradeable box needs a World Lock). Camera logs, storage contents and race times are kept in memory only. |
| Name and world swaps | Birth Certificate `name_change` with the 30-day wait and confirmation (only GrowIDs made on this server; the fixed mock-auth accounts are refused). Change of Address `world_swap` for two worlds with the same World Lock owner. |
| Remaining consumables | The other type-0 and type-6 branches of `OnUseConsumableItem @005bf910`: fireworks and rockets, Summer Surprise spawning, door and lock movers, Block Glue, Megaphone, Party Screamer, snacks, gifts, fire and water items and toys, with thrown-item and particle packets. |
| Crazy Jim's Daily, Epic and Biweekly Soul quests | Telephone pages -3, -5 and -29 (`Telephone::Telephone @006f0b50`). Daily Quest: a date-seeded request of 200 items plus a rarer count for one Growtoken per day (`DailyQuestInfo @008e5060`, `HandleCallClick @006f5360`). Epic Quests: 32 quests (`InitCrazyJim @00705670`, `GetEpicQuestCredit @006ffd70`) with retroactive credit on world entry. Biweekly Soul Quests: three 14-day goals for one Soul Stone (`CreateWeeklyGoals @00704420`). Saved in player store version 5. |
| Ovens | The oven and How To Cook dialogs, Low, Medium and High heat, 10 recipes, the Salsa and Dough combos, spices, doneness scoring, Mac n' Cheese Stars, the Cooking daily bonus, the cooking life goal and Chef Showdown points. |
| Steam | Steam Stomper, Revolver, Launcher and Engine; puffs through pipes, valves, vents, doors, collectors, scramblers, funnels, crossovers, cranks, lamps and spikes; Nuclear Fuel; the 20-generator and 100-powered-item limits. Spirit Storage Units store Ghost-In-A-Jar objects and can explode past 20 ghosts (`HandleSpiritStorage @006ddeb0`), which releases them. |
| Challenge Timers and Flags | Setup dialog with prize, stock, entry conditions and time limit; Start and End Flag checks; win, fail and time-out (`StartChallengeTimer @00533370`, `ChallengeTimerWin @00539030`). Timer contents are kept in memory only. |
| Growch and balance worlds | World-balancer names, numbered copies and build limits (`world_balance.hpp`), gifts to the Growch, his moods, weather, music and Icy Heart, holiday splices and the Lumber Axe (`growch.hpp`). The heart is kept in memory; `/growch SIZE COUNT NEEDED` and `--growch` set it. The reference's `.map` templates are not available. |
| Item effects and artifacts | The data-driven effects of 7 clothes and 20 ancestral artifacts (`data/item_effects.hpp`). Artifacts use their own equip slot (`ToggleArtifact @00538900`), shown in `OnSetClothing` and saved in player store version 6, with resonance messages, and give XP, block, gem and growth bonuses. Food: Extra XP, Gem Bonus, Tree Growth and Breaking Gems also work. |
| Legendary Quests, Ring Quests and goals list | Legendary Wizard dialogs, the seven quests with their steps and items, Legendary Orb and Title, the Ringmaster's ten steps and rings, and the quest sections of the goals list (`legendary_quests.hpp`). Progress is saved for accounts. |
| Seasonal holidays | Holidays 0 to 12 chosen by `--holiday` or the super-moderator command `/holiday` (number or old name), with greetings and rates. Heartstones, Blarney Stones and Emerald Shards, Bunny Eggs, Egg-Hunting Baskets, Ultra Pinata hats, fireworks, harvest and Anniversary drops, the Winterfest Calendar, holiday provider yields (`seasonal_holidays.hpp`); the Maw of Growganoth and Stuff-4-Toys Boxes (`growganoth.hpp`); the Pineapple Festival with belly levels, magic, prizes and splices (`pineapple_festival.hpp`). The BLARNEY and GROWGANOTH maps are stand-ins. |
| Late player features | `/sdb` Super Duper Broadcast; achievement list, Achievement Blocks and the remaining achievement credits; daily maintenance with the top-ten-world Epic Quest and the moderators' bonus; Player Profile item; gazette and `/rules` from `news.txt` and `rules.txt` in the data folder (`late_features.hpp`). |
| Supporters and payments | All payments are local mocks: `/mockorder` runs a made-up order with the duplicate-order check and the holiday gem bonus, and no service is contacted. Supporter and super supporter status with their gifts, daily bonuses, `/warp`, `/hidestatus` and gem recycling (`supporter.hpp`). |
| New-player help and small features | One-time tips and the two new-user dialogs (`tips.hpp`); the full status lines of your own wrench menu, World Lock category, World Key and Royal Lock options, mocked `/renderworld`, instruments, line of sight for locks, doors and signs, Hand Torch, Cheerful Giver and Valentine effects, toxic waste, special block drops and a 30-second limit on messages to moderators (`last_features.hpp`). |

Still missing from the audits: the Epoch Machine and Infinity weather cycles. `scripts/server/list-uncited-functions.py` and `list-missing-handles.py` list old-server functions, dialogs and commands the code never mentions; what remains there is database, administration, debugging or bookkeeping code. Newer weather machines take their ids from the catalog. Item fields that `items.dat` lacks (extra drops from smashing and harvesting, fruit per tree unit, fixed recycle values) come from the old item text file through `scripts/server/gen-item-data.py` into `data/item_data.hpp`, matched by item name; blocks newer than that file give 1 to 3 items per fruit, a stand-in. Old-server behaviour that still needs a 5.63 check is listed in [confirm-with-5.63.md](../docs/research/server-parity/confirm-with-5.63.md).

Side systems still missing: the admin console. Banning devices or IP addresses from the whole server is out of scope. What still differs from the old server is listed in [remaining-stand-ins.md](../docs/research/server-parity/remaining-stand-ins.md). Everything still to be checked with the real client is listed in [confirm-with-5.63.md](../docs/research/server-parity/confirm-with-5.63.md). The server follows the reference and the real 5.63 client, not Rust-client limits ([server-world-move.md](../docs/research/server-parity/server-world-move.md)). The Rust client follows server-started world moves, so `curse_moves_player_to_hell` runs by default, and `integration.py` runs 4 cases at once (`--jobs`). Known Rust-client gaps: it does not build the `surgery` special dialog return, so the surgery loopback answers that dialog directly; it does not send activate (subtype 7) for Game Generator (action 52) tiles, so battles cannot be started from it; and it ignores game updates 27 and 28 (Game Generator battles and score), 33 (pet battles) and 35 and OnCountdownStart/End (adventure items, carnival).

## Verification

Use Python 3 and the Rust test executable compiled from this checkout. Cargo prints the executable path with the first command. Replace the example path with that output.

```powershell
cargo test --manifest-path client/Cargo.toml --bin growtopia-rs --no-run
python server/integration.py 'path\to\growtopia_rs-TESTHASH.exe'
```

The runner creates separate loopback listeners and temporary storage. Restart pairs share their temporary data. Rust tests explicitly complete the headless media step. They exercise the network session without testing GUI rendering or original asset availability. A C++ peer checks token-only login, inventory and weather across a restart.

The installed Windows 5.63 catalog used for validation was `%LOCALAPPDATA%\Growtopia\cache\items.dat`, v27, SHA-256 `19D38A61529FE774EBD31355EC2C7459E9B76F830DD9AA4F833C276503EA8625`. It contained 16,622 records and matched 748 community recipes. The private wire checksum was 320731004.

## Native-client compatibility

**The server was first built and tested against the Rust client, which is itself a reconstruction. No original 5.63 client has connected to it.** Passing integration tests show that the two reconstructions agree with each other. They do not show native parity. The authority order for future work is the 5.63 runtime dump and live captures, then the 5.43 PDB decompile for names and control flow, then the historical server export for server-side rules, with the Rust client as an interoperability target only.

A static pass against the 5.43 decompile, checked against the 5.63 dump audits, aligned these exchanges. Evidence and remaining assumptions are in [gameplay-evidence.md](gameplay-evidence.md), [state-evidence.md](state-evidence.md) and [rust-gameplay-evidence.md](rust-gameplay-evidence.md).

| Exchange | State |
| --- | --- |
| Client datagram prefix | Accepted and checksum-verified in `native_enet.hpp`. The Rust client sends it with `--native-enet`. |
| Map entry (update 4) | Version 28 layout, server clock in the X field, invite setting in the integer field |
| Character state (updates 20 and 45) | Sent after every appearance refresh, 45 always after 20. Values follow worn equipment through the historical playmod table; only the double-jump flag bit is confirmed for 5.63, so other flag bits are withheld. |
| Doors (update 29) | Same-world doors and portals send one update 29 with the door or teleport sound selector |
| Inventory (update 13) | Actor-only deltas replace full snapshots after tile replacements |
| Water Bucket (item 822) | Accepted on occupied tiles; the toggle and bucket cost are private policy |
| Trade | `trade_lock`, `trade_check_price` and ordered partner rows on `trade_accept` |
| Application ping (updates 22 and 21) | Request every five seconds in a world, reply hash checked |

The native 5.63 client logged in and joined `TEST` on this server on 2026-12-28. Its token login is answered with one `OnSendToServer` redirect back to the same port (`lmode=1`), then a transfer login. See section 9 of `docs/research/login-flow/5.63-runtime-login-override.md`.

Still unverified or missing: native-client gameplay beyond joining and moving, production discovery and web login, serving updated files to the native client, exact server response timing, and whether the historical server's damage, drop rates and rewards still hold in 5.63. Those rules come from an older server and cannot be checked against the 5.63 client.

## Architecture and limits

The supplied `references/server-binaries/ghidra_srv/out_server/functions.tsv` identifies these historical responsibilities. Addresses refer to the export only. The private source and revised client tests supply the wire behavior.

| Historical functions | Current implementation |
| --- | --- |
| GameServer UpdateUDPListener 004ebe70, UpdateWorlds 004f3500 and UpdateAutoSave 004f3eb0 | `main.cpp` runs the game loop and HTTP thread. `world_registry.hpp` selects each room before dispatch. |
| GameClient ProcessTankPacket 00513280 and SendAllItemsToClient 005161b0 | `session.hpp`, `protocol.hpp` and `items.hpp` handle phases, packets and the v27 catalog. |
| GameWorld SendFullMapState 00585f60, HandleTileChangeRequest 005afa70 and HandleObjectActivateRequest 0059a530 | `gameplay.hpp`, `modern_special.hpp` and `world_store.hpp` own layers, tile extras, locks, drops and snapshots. |
| PlayerItems AddItem 0079a0d0 and RemoveItem 0079a430 | Inventory in `gameplay.hpp` and mock account saves in `player_store.hpp` |
| TradeManager StartTradingWith 006007e0 and HandleTradeAccept 00605380 | `modern_trade.hpp` tracks offers, revisions and transfers. |
| GameServer SendPrivateMsg 004f63a0 and GameWorld SendBaseWeatherUpdate 005a4e00 | `commands.hpp` and `modern_social.hpp` implement local commands and interactions. |
| ClientDialog OnDialogReturn 0062ff30, OnRequestEditTile 00624d50, ClientFriend 0071c7a0 and the container handlers 00650880-006912b0 | `dialogs.hpp` dispatches to `inventory_dialogs.hpp`, `tile_dialogs.hpp`, `growid_dialog.hpp`, `friends.hpp` and `containers.hpp`; `dialogs_test.hpp` covers each rule. |

Movement is client-reported. Edits have a reach check; pickups do not. Several containers support empty placement only. Categories, shop, social and event interfaces are partial. Production accounts, distributed routing, anti-cheat, a real economy, guilds, tournaments, pet battles, most seasonal worlds and complete item behavior remain outside this implementation.

The code adapts the supplied `GrowtopiaServer/server` source and the repository's fixture patches and support headers. No separate redistribution license was found for the private server source. Confirm rights before publishing derived files. New code follows the project MIT policy. ENet 1.3.13 includes [provenance](enet/PROVENANCE.md) and its [MIT license](enet/LICENSE). See the [recipe attribution](../docs/research/splicing-recipes/README.md). The historical pseudocode, configuration, binaries, assets and catalog are excluded.
