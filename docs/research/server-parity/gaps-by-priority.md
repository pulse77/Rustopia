# Server gaps by area

State of the C++ server on 2026-12-21, compared with the old server export. In each area the
most important item comes first. Details are in [remaining-stand-ins.md](remaining-stand-ins.md),
[confirm-with-5.63.md](confirm-with-5.63.md) and [rust-client-gaps.md](../rust-client-gaps.md).

No known crash or loss of saved data is open. The comparison scripts in `scripts/server/` look
for names and texts. They do not prove that a feature behaves the same.

## 1. Player gameplay

1. **Nothing was played with a real 5.63 client.** Packets of the newer systems (pet battles,
   Game Generator, NPCs, Adventure items, Carnival, Balloon Warz) follow the old server or
   static reading of 5.63.
2. **Event world maps are stand-ins:** Wolfworld, Valhowla, Geiger Hills, Carnival, Blarney and
   Growganoth. The map files are not in the export.
3. **Items that fly to the player are not drawn** for Chemsynth and pet battle prizes; the prize
   goes straight to the backpack.
4. **Counters and records reset with the server:** Growch gifts, pineapples, ratings, moderation
   notes, sewing machines and others.
5. **Uncertain rules:** forge pineapple order, mirror maze exit, crystal and silkworm access,
   zombie cures and blaster hits.
6. **Only in the Rust client:** it disconnects when the server moves a player to another world
   (`/pull`, curses), and does not draw or play many of these systems.

## 2. Mod commands

1. **`/pull` across worlds and curses** need a check with the real client (see 1.6).
2. **Noclip** changes the server's rules but sends the client no state bit.
3. **`/setserver`** only answers, because there is one server.
4. **Left out on purpose:** `/ipcheck`, `/maccheck`, `/devicecheck`, `/ridcheck`, `/sidcheck`,
   `/vidcheck`, `/aidcheck` and address or device bans.

## 3. Super-mod tools

1. **Tested by the server's self-test only,** not in a client window. `/age`, `/importworld` and
   `/holidayimport` load the world again for everyone in it, so try those first.
2. **`/edit` refuses** clothes, consumables, locks, main doors and bedrock as the item to place.
3. **World files** use this server's own format; `.map` files of the old server cannot be read.
4. **`/maint` and `/worldmaint`** run the parts this server has; the old recycling counters have
   no equivalent.
5. **Left out on purpose:** `/master`, `/wtail`, `/setintvar`, `/setstringvar`, `/lagthefuckout`
   and the separate admin console (`/users`, `/worlds`, `/saveall`, `/topearners`, ...).

## 4. Exact wording and values

1. **Values missing from the export:** spam filter limit and decay, time needed in a world before
   rating it, Balloon Warz start dates, and automatic holiday dates.
2. **Wording that is ours:** `/ratingsinfo`, usage of `/flag`, the `/help` lists, and the World of
   the Day notification.
3. **`news.txt` and `rules.txt`** are not in the export; own files go in the `--data` folder.
4. **Old item data used with 5.63 items:** prices, recipes, item flags and action numbers are
   assumed to keep their meaning. Names were checked, the values were not.
