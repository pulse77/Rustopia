# Rust client gaps found by the server work

Things the Rust client doesn't handle yet, found while building the C++ server. Fix them in the
client; the server follows the real 5.63 client and doesn't work around them. Add a line when
you find one, and delete it when it is fixed.

- **Surgery dialog:** `client/src/dialog.rs` refuses the `surgery` special dialog
  (`SPECIAL_RETURN_DIALOGS`), so it is neither shown nor answered.
- **Game Generator:** battles (game updates 27 and 28) are covered by offline tests only. The live
  test `a_game_generator_battle_runs` is unfinished: the generator never appears after `/edit`.
  Missing: the icon of avatar flag bits 21/22 outside a battle. The flicker of the staging
  platform and goal icons is a stand-in. Not compared with the running original.
- **Pet battles:** game update 33 is only kept as raw bytes. Nothing is drawn, and the touch
  block for a running pet battle (`pet_battle` in `interaction.rs`) is never set.
- **Adventure items:** game update 35 is handled, but has only offline tests. Missing: the lit
  brazier as a light source in dark worlds. Not compared with the running original.
- **Carnival:** `OnCountdownStart`/`OnCountdownEnd` are stored on the avatar
  (`network/session.rs`) and the clock and score are drawn; not compared with the running original.
- **Steam machines:** the moving frames of spikes 3772, revolver 3496, launcher 3498 and engine
  3558 (5.43 WorldRenderer.c 20011-20260) are not drawn.
- **Fishing (server note):** `tick_fishing` in `server/src/side_systems.hpp` cancels a cast without
  sending fishing event 2, unlike `stop_fishing`, so the client keeps its fishing pose. Check
  against `QuitFishing` @007c3ae0 of the reference server.
- **Super Duper Broadcast:** `OnSDBroadcast` is only stored (`network/server_calls.rs`), so its
  box and visit button never show.
- **Machines and display tiles** (from searching the client source): the tile data of mannequins, portraits, crystals, Xenonite, fish
  tanks, Forges, Steam Organs and Battle Pet Cages is parsed, but their contents (clothes, faces,
  cluster colours, fish, heat label, organ notes) are not drawn or played.
- **Balloon Warz:** `OnFactionDataChanged` is stored per avatar (`network/social.rs`), but no
  balloon tint is drawn. Game update 36 (balloon splash) becomes `OnParticleEffectV2`, which is
  only stored, so no splash is drawn.
- **NPCs** ([npcs.md](npcs.md)): game update 34 is drawn and punches are sent. Still missing:
  - of event 5 only the pow stones (kind 1) are drawn, not popcorn, puke, burps or swimming
    (kinds 2, 3, 4 and default), and pow stones never kill the local avatar that is burping (render action 0x1a);
  - the ghost machine's suck dot and bar;
  - not compared with the running original: exact look and timing.
  Game update 41 (PvE) is only kept as raw bytes.
- **Particles** ([particles.md](particles.md)): many types are not ported. Among them:
  - 0xbf and 0xd0 (paper airplanes), 0xdc, 0xc6, 0xef and 0xf0 (ghost machine suck dot and bar);
  - the camera shake of 0x49 and the avatar-animation offset of 0x84 and 0x94;
  - ParticleV2 emitters (`AddEmitter`, `OnParticleEffectV2` types, including the turkey NPCs'
    0x80, 0x222, 0x223, 0xb2 and 0xdf).

  Not compared with the running original: exact look and timing.
- **Item flights:** game update 19 mode 7 (an item flying to a named screen element) is ignored.
- **Item throws and player hits:** game update 23 from the server is ignored. The client sends 23
  only when another player's punch hits it (`network/session.rs` `remote_punch`), not for thrown
  items. Whether biting and the mod fights now start is untested.
- **Payment calls and login settings** (from reading the client source): `OnSendIAPConfirmation`
  and `OnDisableRemoveIAPScreen` are only stored. The `active_holiday` login setting is kept with
  the other settings but never read. `OnSetBux` reads only the balance, not the supporter values.
- **Instruments:** the note particles of `OnParticleEffect` (0x4a-0x4c, 0xe0) are not drawn. Their
  fourth value is the note's side offset.
