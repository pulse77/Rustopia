# Windows 2.994 tile connections

The world renderer now selects connected frames from the original atlas instead
of drawing the item base frame everywhere. Dirt is item 2, texture type 2. The
supplied definition has atlas origin (8,20) in tiles_page1.rttex. Its 47 variants
include plain interior dirt (0), continuous exposed grass (1), isolated dirt
(12), side edges and diagonal corners. Grass is artwork within these frames.

## Windows provenance

Read-only Ghidra analysis used project GrowtopiaReversal-v2.994, explicit program
`/WindowsGame/Growtopia v2-994/Growtopia.exe`. Android named functions guided
discovery; Windows offsets and branches govern implementation. REA session
inspection established provider availability, but behavioral evidence came from
the existing Ghidra bridge. No original game launch or live debugger was used.
Raw Windows decompilation, including warnings, is retained in
`tile-connections/evidence/`.

- 1402a1fd0 dispatches texture types and selects foreground/background visuals.
- 1402a2228 implements eight-neighbor SmartEdge, returning indices 0..46.
- 1402a2a98 / 1402a29f4 implement foreground/background neighbor matching,
  out-of-world connections, flag 0x800, and explicit cross-item exceptions.
- 1402a2ecc / 1402a3170 select horizontal/flippable horizontal frames;
  1402a32cc / 1402a33b0 select vertical/flippable vertical frames.
- 1402a34e4 selects outer edges; 1402a2fa0 selects cave horizontal connections.
- 1402bd8e4 converts types 2/5 using base X + (variant & 7), base Y +
  (variant >> 3), and types 3/7/8 using consecutive horizontal frames.
- 1402367a4 selects representative GUI frames: types 2/5 use base+(4,1),
  types 3/7/8/9 use base+(3,0), type 4 uses base+(4,0).
- 1402a041c recomputes a 3x3 neighborhood on native tile updates. The rewrite
  derives frames directly from the live map at draw time, so acknowledged map
  changes cannot leave stale connection caches.

## Scope and verification

`title-client/src/tile_visuals.rs` implements types 2,3,5,7,8, including native
boundary/neighbor exceptions and flip-aware connection matching. World foreground
and background use these frames; inventory, quickbar and ordinary dropped items
use representative GUI frames. Supplied binaries/assets/data remain unchanged.

Tests cover all 47 reachable SmartEdge variants, grass exposure after removal,
covered tiles, isolated dirt, background connections, map boundaries, strips,
outer edges, cross-item matching and flip matching. All 65 Rust tests passed.
The isolated supplied-server interaction probe passed loading, breaking,
pickup and placement. Its rendered capture was inspected and has continuous
grass and the newly exposed grass inside the dug hole. Capture and logs:
`title-client/validation/world-6368333ee3694d63aeb1402ab65b16be/`.

This is static recovery plus reconstructed-runtime/private-fixture verification,
not original-runtime parity. Types 4/9 collision-oriented selection, type 6
random variants, animation, item-specific effects, seed/clothing GUI exceptions,
and separate `_icon` texture substitution remain incomplete. The complete native
draw function timed out in decompilation; focused selector functions returned
successfully and its assembly confirmed the selector call.
