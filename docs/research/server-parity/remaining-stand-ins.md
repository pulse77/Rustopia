# Remaining stand-ins

What the C++ server still does differently from the old server, and why. The code marks each
place with `[S]` (stand-in), `[I]` (inference) or `[U]` (uncertain).

## Data that was not in the old binaries

- **Map files:** `wolfworld_n.map`, `valhowla.map`, `geigerhills.map`, `carnival.map`, `BLARNEY*` and
  `GROWGANOTH`. `wolfworld.hpp`, `geiger.hpp`, `seasonal_holidays.hpp` and `growganoth.hpp`
  build worlds with the same rules.
- **`news.txt` and `rules.txt`:** put them in the `--data` folder (`late_features.hpp`).
- **Values without a default in the code or the config:** the spam filter's maximum and decay
  (`session_rules.hpp`) and the time a player must spend in a world before rating it
  (`world_ratings.hpp`).
- **Staff decisions:** the World of the Day and Video of the Week winners (`rankings.hpp`) and
  the start of each Balloon Warz war (`faction_warz.hpp`, here every 28 days).
- **Auto-holiday dates:** the master server rolled them and stored them in its database. Here
  they come from the month, so they do not change on a restart (`auto_holidays.hpp`).
- **WOTD notification and trophy item:** no text or yearly item was found (`rankings.hpp`).

## Deliberate choices

- **Counters and records kept in memory:** Growch gifts, g-Virus counts, Stuff-4-Toys and
  pineapple totals, moderation notes, ratings, prizes owed by the Daily Challenge, phoenix
  item limits, sewing machines and stitches, oven owners, last visit to a world.
- **One process instead of a server group:** Growch, balanced worlds and world numbers for `/go`.
- **Commands instead of the admin server:** `/growch`, `/holiday`, `/apocalypse`, `/prezgob`,
  `/wotd`, `/votw`.
- **Super moderator tools (`smod_tools.hpp`):** `/edit` refuses items that are not part of a world, such as
  clothes and locks. Maps go to `<name>.map` in the data folder, in this server's own world format.
  The wording of `/ratingsinfo` and the usage of `/flag` is ours.
- **No admin console:** `AdminServer::ProcessCommand` (`/users`, `/worlds`, `/saveall`, `/topearners`, `/rankedworlds`
  and the like) served a separate management connection. `/time`, `/stats` and `/top` cover players.
- **Safer checks of client replies:** distance, level and item counts are checked again where
  the old server trusted the dialog (Legendary Quests, Challenge Timer, oven, `/sdb`).
- **Nothing is lost with a full backpack:** crafting an artifact and change from the Sales-Man are
  refused; ghost jar and mount prizes drop at the player.
- **Bounds in the terraformer:** loops that could leave the map or never end stop here.
- **Quest dates use UTC**, and timed playmods keep running while a player is offline.

## Read but not certain

- Order of the pineapple lines and the place of the item count check in the forge.
- Idol switch value in Adventure items (`adventure.hpp`), and the mirror maze's exit test and
  loser text (`carnival.hpp`).
- Access rules for reading crystals and feeding silkworms, and the silkworm seed colour field.
- Flight test of NPC blasts, sampled every 4 pixels (`npcs.hpp`).
- Text of a power used by the pet in the back (`PetBattle::UsePowerBack` @0089e460).
- Which hand items cure a zombie (`zombies.hpp`); the gun playmods are used.
- Refusal when a Stuff-4-Toys Box is placed outside a lock (`growganoth.hpp`).
- Dancing in a group of mascots (`ProcessSlashCommand` @0055b329) leads to a hidden text that
  this server does not have.

## Item data in 5.63

- Quest item flags and action numbers are assumed to keep their old meaning (`quests.hpp`).
- Life Goals that name an item with another name in 5.63 are not handed out (`life_goals.hpp`).

The short list of open gaps by area is in [gaps-by-priority.md](gaps-by-priority.md).
