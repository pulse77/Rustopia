# Rust client gaps found by the server work

Things the Rust client doesn't handle yet, found while building the C++ server. Fix them in the
client; the server follows the real 5.63 client and doesn't work around them. Add a line when
you find one, and delete it when it is fixed.

- **Surgery dialog:** `client/src/dialog.rs` refuses the `surgery` special dialog
  (`SPECIAL_RETURN_DIALOGS`), so it is neither shown nor answered.
- **Game Generator:** the client does not send activate (packet 7) for action 52 tiles
  (`usable` in `network/doors.rs`), so battles cannot be started. Game updates 27 and 28 (battles
  and score) are only kept as raw bytes (`network/server_calls.rs`).
- **Pet battles:** game update 33 is only kept as raw bytes. Nothing is drawn, and the touch
  block for a running pet battle (`pet_battle` in `interaction.rs`) is never set.
- **Adventure items:** game update 35 subtype 0 (held items) sets tile flag 0x40 and allows the
  gorilla punch activation (`interaction.rs` `Adventure`). Subtypes 1-5 (brazier, idol, begin,
  robber, tomb gates) are ignored.
- **Carnival:** `OnCountdownStart`/`OnCountdownEnd` are stored on the avatar
  (`network/session.rs`), but no timer or score is drawn.
- **Steam machines:** game update 32 (steam puffs) is only kept as raw bytes; no puffs are drawn.
- **Super Duper Broadcast:** `OnSDBroadcast` is only stored (`network/server_calls.rs`), so its
  box and visit button never show.
- **Machines and display tiles** (from searching the client source): the tile data of mannequins, portraits, crystals, Xenonite, fish
  tanks, Forges, Steam Organs and Battle Pet Cages is parsed, but their contents (clothes, faces,
  cluster colours, fish, heat label, organ notes) are not drawn or played.
- **Balloon Warz:** `OnFactionDataChanged` is stored per avatar (`network/social.rs`), but no
  balloon tint is drawn. Game update 36 (balloon splash) becomes `OnParticleEffectV2`, which is
  only stored, so no splash is drawn.
- **NPCs:** game update 34 is parsed into motion tracks (`world.rs`), but nothing draws them and
  the client never sends it, so ghosts, bees and pinatas can be neither seen nor punched. Game
  update 41 is only kept as raw bytes.
- **Item throws, player hits and fishing:** game updates 19 and 31 are only kept as raw bytes and
  23 from the server is ignored. The client sends 23 only when another player's punch hits it
  (`network/session.rs` `remote_punch`), not for thrown items. Whether biting and the mod fights
  now start is untested.
- **Payment calls and login settings** (from reading the client source): `OnSendIAPConfirmation`
  and `OnDisableRemoveIAPScreen` are only stored. The `active_holiday` login setting is kept with
  the other settings but never read. `OnSetBux` reads only the balance, not the supporter values.
- **Instruments:** `OnParticleEffect` is drawn, but its fourth value is taken as a scale; for the instrument particles it is the note's side offset.
