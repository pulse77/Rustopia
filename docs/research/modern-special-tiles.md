# Modern special foreground interactions

The Rust placement filter and subtype 3 handler previously rejected actions 2, 10, 12 and 46. The copied private fixture independently restricted door and sign editing to fixed coordinates. Placement now leaves inventory and tile state to the server. The fixture sends full subtype 5 updates plus an inventory snapshot.

The metadata input was GrowtopiaServer/GrowtopiaGame/items.dat, version 26, SHA-256 8002E037237735170EBC0D5B6210D8E4904CF9F460006DB38D9494B570CDCE3C. The supplied itemdb modern decoder identified Door 12 (2), Sign 20 (10), Torch 696 and Punch Jammer 1276 (12), Heart Monitor 1240 (46). The bundled references/GrowtopiaBot/Source/Game/World.hpp and World.cpp identify extra 11 as a 32-bit player ID followed by a string. The reader checks string bounds and exact tile consumption.

## Private fixture

Give yourself items with /give 12 2, /give 20 1, /give 1276 1 and /give 1240 1. Wrench one door and give it an ID such as HOME. Wrench the other and enter :HOME or TEST:HOME as destination. Select Public to let visitors enter. Use E or right-click nearby. The paired listener supports travel between TEST and BUYWINGS. The single listener has only one world.

The fixture checks ownership, reach, occupancy and inventory. Door edits use per-tile revisions. Heart Monitor presence is local to the listener. Switches toggle flag 0x40. The effect of a player punch on an empty tile is approximated by one unobstructed horizontal cell of movement, suppressed by an active Punch Jammer. Block damage is separate. Specialized passwords, music, audiovisual effects, other device-specific logic and persistent world storage are outside this fixture coverage.

Behavior references include [Door](https://growtopiawiki.com/w/Door), [target format](https://www.gt2015.com/support.php?q=7), [Punch Jammer](https://growtopia.fandom.com/wiki/Punch_Jammer) and [Heart Monitor](https://growtopia.fandom.com/wiki/Heart_Monitor). These describe player-facing behavior. The fixture flags, dialogs and movement are implementation choices.

## Checks

The Rust suite and three explicitly run integration tests passed. Use fresh isolated listeners for placed_special_tiles_loopback and modern559_live_private_fixture_gameplay, and the paired modern559-travel-fixture.ps1 runner for door_between_fixture_worlds. Set GT_FIXTURE_PORT to the TEST port. These are headless protocol tests. No native executable, live account or original server was used to verify parity.
