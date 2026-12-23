
### Next steps
- Autofarm: full farming cycle (break -> collect drops -> replant) running by itself. Auto-harvest and single-mode auto-farm (Break, Place, Plant) already exist.
- Fix audio: music and sound effects don't seem to work.
- Optimize FPS.
- Clean up the codebase: simplify and reuse code. If something has no real design reason to be the way it is, clean it up. Leave code alone where it deliberately mimics the original client's live behavior.
  - Clothing is spread over many overlapping files in `client/src` (`clothing_*.rs`, `*_classes.rs`, `look_changes.rs`, `more_clothes.rs`, `custom_items.rs`). Group them in one folder with clear names.
  - Split up `small_gaps.rs` and `small_details.rs`; the names say nothing about what is inside.
  - `runtime.rs` and `network/session.rs` are over 5,000 lines each. Split them by feature.
  - Many item numbers are written straight into the code. Give them names or move them into tables.
