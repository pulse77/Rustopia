# Rust client gaps found by the server work

Things the Rust client doesn't handle yet, found while building the C++ server. Fix them in the
client; the server follows the real 5.63 client and doesn't work around them. Add a line when
you find one, and delete it when it is fixed.

- **Server-started world moves:** `client/src/network/session.rs` rejects a map it did not
  request ("unsolicited world data"), so a curse or cross-world `/pull` disconnects it. Once
  fixed, enable the ignored test `curse_moves_player_to_hell` in `client/src/network/trade.rs`.
  Evidence: [server-world-move.md](server-parity/server-world-move.md).
- **Surgery dialog:** the client does not build the reply for the `surgery` special dialog.
- **Game Generator:** the client does not send activate (subtype 7) for action 52 tiles, so
  battles cannot be started. It also ignores game updates 27 and 28 (battles and score).
- **Pet battles:** game update 33 is ignored.
- **Adventure items and carnival:** game update 35 and `OnCountdownStart`/`OnCountdownEnd` are
  ignored.
- **Steam machines:** game update 32 (steam puffs) is ignored.
- **Super Duper Broadcast:** `OnSDBroadcast` is not handled, so its box and visit button never show.
- **Machines and display tiles** (from searching the client source): the tile data of mannequins, portraits, crystals, Xenonite, fish
  tanks, Forges, Steam Organs and Battle Pet Cages is parsed, but their contents (clothes, faces,
  cluster colours, fish, heat label, organ notes) are not drawn or played.
- **Balloon Warz:** `OnFactionDataChanged` and game update 36 (balloon splash) are ignored.
- **NPCs:** game update 34 is parsed as motion tracks but nothing is drawn, and the client never
  sends it, so ghosts, bees and pinatas can be neither seen nor punched.
- **Item throws, player hits and fishing:** game updates 19, 23 and 31 are ignored; the client
  sends no update 23 either, so biting and the mod fights cannot start.
- **Payment calls and login settings** (from reading the client source): `OnSendIAPConfirmation`, `OnDisableRemoveIAPScreen` and the
  `active_holiday` login setting are never mentioned, so nothing happens. `OnSetBux` reads only the balance, not the supporter values.
- **Instruments:** `OnParticleEffect` is drawn, but its fourth value is taken as a scale; for the instrument particles it is the note's side offset.
