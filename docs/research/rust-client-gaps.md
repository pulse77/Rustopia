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
- **Got punched:** the client never sends game packet 0x17 when another player hits it, so
  Deathmatch and the punch effects of worn items do nothing.
- **Machines and display tiles** (from searching the client source): the tile data of mannequins, portraits, crystals, Xenonite, fish
  tanks, Forges, Steam Organs and Battle Pet Cages is parsed, but their contents (clothes, faces,
  cluster colours, fish, heat label, organ notes) are not drawn or played.
