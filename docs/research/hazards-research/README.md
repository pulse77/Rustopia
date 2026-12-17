# Lava hurt and death slice

Update 2026-12-17: [knockback-tiles.md](knockback-tiles.md) extends this to Acid, cactus-like blocks, bumpers, springs, switched traps and burning tiles, with native 2.994 recordings. It supersedes the gaps listed below for flag-dependent hazards, "ouch" hazards and hurt particles.

Implemented 2026-10-11 in the existing Rust client and supplied private-server fixture. See [the recovery report](lava-contact.md) and its retained Ghidra results for Windows addresses and confidence. Verified annotations were saved in `GrowtopiaReversal-v2.994` on the explicit Windows program.

## Implemented behavior

Item action16 (Lava) burns on projected tile contact, reflects horizontal velocity with the recovered minimum300 impulse, or bounces vertically at800. Vertical hurt modifies acceleration/gravity until landing. Burn feedback uses the original `audio/burn.wav`, a400ms red tint, and movement flag0x40.

Item action6 (including Death Spikes) enters freeze state2, starts the original dead face/limb pose and scream, and sends `action|respawn_spike` with tile coordinates. Dead actors cannot move, place, break or collect items. Targeted `OnKilled`, `OnSetPos`, `OnSetFreezeState` and remote movement death/respawn/burn flags are handled. Position correction alone does not revive; freeze2->0 resets the pose and reports local movement flags0x2800.

The fixture validates spike coordinates against a lethal item near the last reported player position, freezes the actor, and broadcasts death and respawn callbacks. Menu `action|respawn` uses the same lifecycle. It ignores movement/edits/pickups while awaiting respawn. Its **one-second delay and TEST spawn[1600,768] are fixture policy**, not recovered official server timing. Existing seed behavior remains; ignored server source is retained as the incremental `server/patches/hazards.patch`, applied after the seed slice.

## Verification

All91 Rust tests passed, including horizontal/vertical lava contact, immunity flags, lethal contact, correction without revival, and targeted/remote lifecycle packets. The supplied server self-test passed. The release executable passed `--hazard-probe TEST` against an isolated fixture on UDP17330/HTTP17331: inventory grant and placement, lava burn/knockback, spike death, attempted movement while dead, server correction/unfreeze, and menu respawn. Server logs show burn reporting, `respawn_spike`, and both completed respawns. The headless probe checks state/packets; it does not play audio.

The original player atlases rendered idle, walking, air, burn tint, death, hidden death and revived poses in `client/validation/avatar-atlas/reconstructed-poses.png`; the sheet was visually inspected. Sound names are queued and wired to the existing Bevy SFX playback path, respecting volume; audible comparison has not been performed. Generated binaries, images and live logs remain ignored validation outputs.

## Try it

The workspace's `scripts/run-rust-2.994.bat` delegates to the gameplay launcher below. It starts/checks the hazard server and connects to17330. The earlier launcher still connected to the old17091 listener, which rejected `respawn_spike` and left the client dead. This launcher mismatch was corrected after the user's report. Existing old listeners and their in-memory worlds are preserved; already-running clients need to close and reopen through the corrected launcher.

Run `scripts/server/start-hazard-server.ps1`, then `client/run-hazard-test.cmd`. Join TEST. `/give 4 5` grants Lava; `/give 162 5` grants Death Spikes. Select and place them, then walk into them. The world menu's Respawn action also works. UDP17330 is separate from the existing seed server on17230; existing fixture worlds were preserved.

The destructive automated probe requires a fresh isolated TEST fixture:

```powershell
client/target/release/growtopia-rs.exe --hazard-probe TEST --server 127.0.0.1:17330 --assets "gameFiles/Growtopia v2-994" --items "gameFiles/Growtopia v2-994/items.dat"
```

## Provenance and gaps

Windows behavior authority: `gameFiles/Growtopia v2-994/Growtopia.exe`, SHA256 `924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`. Modern offline item authority used here: `gameFiles/Growtopia v2-994/items.dat`, version26,16434 records, SHA256 `0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a`. The separate main database `GrowtopiaServer/GrowtopiaGame/items.dat` hashes to `8002e037237735170ebc0d5b6210d8e4904cf9f460006db38d9494b570cdce3c`; these files must not be conflated. Network item validation retains the established compatible fixture reader.

No original client or debugger was run in this pass. Static recovery and reconstruction/private-fixture checks establish this limited slice, not native runtime parity. The contact routines contain no local health counter or repeated-lava-hit death threshold. The fixture records burn reports but does not invent such a rule. Official server policy for repeated hurt remains unknown.

Ordinary unequipped positive-gravity behavior is covered. Equipment immunities beyond existing avatar state bits, reverse gravity, flag-dependent special hazards, ordinary ouch hazards, native hurt particles, positioned sound, respawn growth effects and full death timing remain incomplete. Native rendering returns to idle after2.5seconds independently of physical revival; the reconstruction keeps a dead actor hidden after1second until server revival. The fixture revives after1second, so the late native visual branch is not exercised here.

## Timer-driven tile hazards (Laser Grid)

Implemented 2026-12-14 in `client/src/hazards.rs`. Item 5666 `Laser Grid` has
item `action` 17, so the action-category contact dispatch above never sees it.
The native client instead runs
`NetAvatar::ProcessTileWeAreDirectlyOverForTileEffects` (Windows `FUN_1402508f8`,
Android `00a95ff8`) over the tile under the avatar's collision-rect centre, with
a per-tile 3000 ms effect deadline that the client arms itself. See
[the recovered mechanism and gap history](laser-grid.md) for the decompiled
constants, the item-ID sites, the atlas frame math and the ownership of
`Tile+0x3c` / `Tile+0x4c`.

Implemented: the 3000 ms cycle, the 1001..=1999 ms hot window, the strict rect
overlap gate, the local `action|respawn_spike` report with tile coordinates,
freeze state 2 plus the existing dead pose/scream, the non-local 1500 ms re-arm
inside 1001..=1020 ms, the 8-step heat frames (`row 3`, `column 7 - phase/188`)
and the item's `extra_file` state-change sound gated on viewport visibility.
Not implemented: the other family members (Looming Shadows/Triffid/Pineapple,
Bountiful Looming Plant, Vapor Vent, Murder Hole Tar, Dunking Bucket, Locked
Adventure Door), and a matched native runtime comparison.

The original stash reported 309 passing Rust tests, including eight `hazards` tests (both band boundaries, no
overlap, dead local actor, remote re-arm, a two-cycle simulation and the heat
ramp), a tile-draw test and a session-level test that asserts one
`respawn_spike` for the tile under the player and none without overlap. No
original client, debugger or private fixture was run for this slice.

Update 2026-12-17: the rest of the family is implemented and replayed against 3,000 native updates;
see [action gaps](../action-gaps.md). The Locked Adventure Door still needs adventure state.
