# Spike support, 2026-12-15

An isolated Death Spikes tile and adjacent floating spikes both use the radial frame. The visual responds to support changes as soon as the world state changes. It needs no orientation field in the outgoing placement request.

## Evidence and scope

The REA session check showed no open binary. The Ghidra bridge for GrowtopiaReversal-v2.994 returned the [retained functions](../evidence/spike-support/). The Windows program was selected by full path /WindowsGame/Growtopia v2-994/Growtopia.exe because the 5.62 program had the same filename. ARM64 libgrowtopia.so (2.994) names WorldRenderer::PickVisualOnTheFly at 00a5e888. It uses GetTileSafe, IsCollidable and IsDeadly. The matching Windows routine 1402bd8e4 calls 14029f354, 14028e780 and 14028ef34. A verified Ghidra pre-comment records the last predicate. Both dispatchers apply at draw time, separately from cached SmartEdge selection.

| First valid support | Offset from atlas origin | Spike direction |
| --- | ---: | --- |
| Below | 3 | Up |
| Above | 1 | Down |
| Left | 0 | Right |
| Right | 2 | Left |
| None, type 4 | 4 | Radial |
| None, foreground type 9 | 3 | Up |

Foreground support must be collidable and must not have action 6. Ignore platforms except below. Horizontal barriers do not qualify. Background items repeat the same priority over occupied backgrounds if no foreground was suitable. Out-of-bounds and diagonal cells never count. The Rust renderer now applies attachment to types 4 and 9, keeping the inventory icon logic independent.

Modern metadata authority is %LOCALAPPDATA%/Growtopia/cache/items.dat, version 27, SHA-256 672786329EBEEE823C8086B0742809AB852C8DB7547015BC33064A279ABD697B. Death Spikes 162 are action 6, type 4, atlas origin 25,0. Type 4 includes variants 2008, 2276, 3748, 7048, 8688, 11600, 11606 and 13208, plus non-spikes such as Tavern Sign. The user's 5.62 images corroborate floor, wall, ceiling and floating poses. Modern special cases such as flipping spikes, guild permissions, unusual equipment-dependent collision types 8 and 10–12 and untested background art remain unverified.

## Verification

Run cargo test --offline tile_visuals::map_tests:: -- --include-ignored in client. Nine tests passed including all 16 cardinal masks, removal, one-way support, background fallback and dynamic flags. The installed-art test writes target/spike-support.png via WorldRenderer::draw_with_hud using a synthetic map.

The private 2.994 capture server PID 2304 accepted an isolated patched guest PID 22540 at base 0x7ff67a4b0000 (verified Growtopia.debuggable.exe) in TEST at 1024x768. The [native observations](../evidence/spike-support/fixture.json) show only fist and wrench available and no spike on the adjacent tile. The native chat tool declined a slash command to supply item 162. That session observed no spikes. A later one preplaced them through the private server: all 468 recorded 2.994 attachment cases match ours (`docs/evidence/parity-2994`, scripts `harness/spikes.py` and `spikes.js`). No live 5.62 gameplay run was performed.
