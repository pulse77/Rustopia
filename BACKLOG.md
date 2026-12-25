
### Next steps
- Autofarm: the full cycle runs by itself in the real client on the private server (2026-12-24: break, collect, plant, wait, harvest). Not tried on a slow connection. Backgrounds and special blocks can't be farmed.
- Effects: compare the newer effects (ParticleV2) with the running 5.63 game: size, blending and timing.
- Audio: a normal launch has sound again since 2026-12-24 (title music checked). Check sound effects inside a world.
  - Linux: the game can close by itself when the sound system reports an impossible buffer size (seen once, 2026-12-25). The fault is in `cpal` 0.15.3, which comes with Bevy 0.18.1.
- Mod menu: "Pickup radius" does nothing. `collect_object` in `network/session/pickup.rs` checks the avatar's exact size again.
- Optimize FPS.
- Clean up the codebase: simplify and reuse code. If something has no real design reason to be the way it is, clean it up. Leave code alone where it deliberately mimics the original client's live behavior.
  - Clothing is spread over many overlapping files in `client/src` (`clothing_*.rs`, `*_classes.rs`, `look_changes.rs`, `more_clothes.rs`, `custom_items.rs`). Group them in one folder with clear names.
  - Split up `small_gaps.rs` and `small_details.rs`; the names say nothing about what is inside.
  - `network/session/modern.rs` still mixes login text, speech bubbles, sounds and the shop. Give each its own file.
  - Many item numbers are written straight into the code. Give them names or move them into tables.
