# Seed icons, placement grid and tree information

Follow-up fixes from the user's2026-10-10 Rust/original screenshot comparison.
Existing Ghidra project/program identities are the same as the seed research.
The REA skill was applied. Windows decompilation plus the user's original-game
screenshot establish the rendering paths; the original game was not launched.

The inventory renderer treated every record as a block texture. Action19 seed
records intentionally retain their base item's texture information, so giving
a seed displayed the corresponding block despite the inventory holding the
correct ID. Windows140234710 instead uses `game/seed.rttex`,16x16 cells, row0
seed_base and row1 seed_overlay, at half the block icon extent. The second tint's
alpha is multiplied by0.6. Windows1400905d4 confirms this alpha behavior; it does
not interpolate the color toward white. IDs611/4455 retain native exceptions.
The shared icon renderer now supplies this path to inventory, quickbar and
object rendering. Slot color3 (green, atlas0,40) matches the supplied screenshot
and Android GetItemBoxColorFromItemInfo00a53dc8's action19 branch.

Item colors also had reversed red/blue channels. Native packed colors have
alpha in byte0, red in byte1, green in byte2 and blue in byte3. The corrected
conversion produces Dirt Seed `[96,57,19,255]` and the screenshot's gold Lava
foliage. The change also fixes planted tree tints.

Windows1402478d4 uses the original `tile_grid_overlay.rttex`32px cells over
eligible tiles inside an expanded player rectangle. Ordinary empty foreground
uses frame1 and pulsing opacity50±20; special action/permission branches use
other frames. The reconstruction uses frame1 at opacity50, the existing ordinary
64px interaction reach, empty tiles outside the avatar collider, and current
inventory selection. Equipment/permissions and pulse interpolation are pending.
This is a placement guide; the server remains authoritative for acceptance.

Windows140248b8c selects the tile at the avatar collider center, calls
140290120 for tree text, then adds a tile message. Tree messages use colors
0x345f41ff/0x4ea168ff (interior/border). The renderer now shows a framed name and
remaining harvest time while the local player overlaps a tree. The name comes
from the base item metadata; the countdown is catalog grow_time minus tree age.
At maturity it shows `(Punch to harvest)` in the current unrestricted fixture.
Small text, larger duration wording, frame positioning and lifecycle are
screenshot-calibrated approximations, not complete native message-manager parity.

Raw Windows evidence is `windows-inventory-icons.json`,
`windows-placement-grid.json` and `windows-placement-tooltip.json`.
The source remains in the existing Rust runtime. No assets, server data,
dependencies or inventory IDs were replaced.

Validation includes a fixture using original textures/fonts, different block
and seed icons, native Dirt Seed color, grid pixels in the world area, tree
information and the12-second countdown. Preview artifacts are
`title-client/target/seed-ui-preview.png` and `seed-icons-preview.png`.
They are reconstructed synthetic fixtures, not original-game captures.
