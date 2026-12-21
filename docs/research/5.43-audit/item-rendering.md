# Held items and item sprites: 5.43 / 5.63 against the Rust client

Date: 2026-12-19. Static only: the game, server and debugger were not run, nothing was renamed or
saved in Ghidra, and no Rust code was changed. Rust line numbers refer to commit `f5dc72f`
(another agent is editing `avatar_render.rs`, `world_view.rs` and `tile_visuals.rs`, so the
working tree may have moved).

Evidence: `docs/evidence/5.43-audit-5.63-check/item-rendering/` (5.63 disassembly excerpts,
5.43 decompile excerpts, three Python readers and their output in `results-2026-12-19.txt`).

## Summary

The pickaxe (item 98) problem is in its **icon**, not in the hand.

1. **Wrong sheet for icons (main cause).** In 5.43 and 5.63, inventory, quick-slot, dialog,
   trade and dropped-item icons come from `TileSheetManager::GetTileSheetByID(id, icon=true)`.
   That loads `game/<base>_icon.<ext>`, for example `player_handitem_icon.rttex`, and falls back
   to the main sheet only if the icon file is missing. The Rust client always draws icons from
   `item.texture` (`player_handitem.rttex`). For the pickaxe, cell (4,0) of the main sheet is the
   *held pose*: a sideways pick in the top 14 rows (opaque box x 11–26, y 0–13). The icon sheet
   has the upright, centred pick (x 9–22, y 9–24). So every pickaxe icon Rust draws shows the
   hand pose in the top of the slot. In the installed 5.63 catalog, 6,920 items use a sheet that
   has an `_icon` file, including all 912 hand items, all shoes, hats, hair and so on.
2. **The icon frame lacks two 5.63 rules.** Shoes (clothes with body part 3) double `frameY`. The
   OFFHAND visual effect (30) and item 3200 (0xc80) add 1 to `frameX`. Both are confirmed in the
   5.63 `RenderGUIItem` disassembly.
3. **The held pickaxe itself matches the generic 5.43/5.63 path.** It uses the main sheet, a
   32×32 cell at (texture_x, texture_y), the front-arm root `(x − 7s + 14s·f, y − 14s)`,
   upper-centre alignment, angle `(1 − 2f)·arm2Angle`, pivot (0, 1), facing flip, `localScale`,
   and is drawn after the arm and sleeve. The differences there affect other hand items:
   long 64×32 items, animated and colourised hand items, punch-type hiding and per-item special
   cases (see the table).

## How the original draws hand items and item sprites

### Item metadata used (items.dat)

| Field | 5.43 name | Pickaxe 98 |
|---|---|---|
| texture | `m_fileName` | `player_handitem.rttex` |
| texture x / y | `m_frameX` / `m_frameY` | 4 / 0 |
| storage (texture type) | `m_imageStorage` | 1 (single frame in tile sheet) |
| visual effect | `m_visualEffect` (ItemInfo +0x58 in 5.63) | 0 |
| anim ms | `m_effectTimeMS` (+0x164 in 5.63) | 400 |
| flags2 = first u32 of the v9 block (5.43 `Server/ItemInfo.c:975`) | `m_flags2` (+0x74 in 5.63) | 0x40000 (CLOTHES_TRANSMUTABLE); **no** 0x10000 LONG_HAND_ITEM64x32 |
| item type / body part | `m_type` = 20 (clothes), `m_bodyPart` = 5 (hand) | 20 / 5 |
| ItemRenderers XML (v16 string) | — | empty |

Sources: `GrowtopiaServer/GrowtopiaGame/items.dat` v26, 23,617 items, SHA-256
`8002E037237735170EBC0D5B6210D8E4904CF9F460006DB38D9494B570CDCE3C`; installed 5.63
`%LOCALAPPDATA%\Growtopia\cache\items.dat` v27, 16,622 items, SHA-256
`19D38A61529FE774EBD31355EC2C7459E9B76F830DD9AA4F833C276503EA8625`. Item 98 is identical in both.
The Golden Pickaxe (1438) is the same sheet at (4,7).

### Sprite sheets (TileSheetManager)

1. `GetTileSheetByID(id, icon)`: 5.43 `140ab5130`, 5.63 `14044da70`. Odd IDs use the even
   ID's slot, so a seed shares its block's sheets. Slot `id` holds the main sheet and `id+1` the
   icon sheet.
2. `LoadTileSheetByID`: 5.43 `140ab5260`, 5.63 `14044dbf0`. It loads `"game/" + m_fileName`
   (fallback `game/tiles_page1.rttex`) with smoothing off. For storages 1–10 it calls
   `SetupAnimBySize(w, h)` with:
   - 64×64 for items 5020 (0x139c) and 8306 (0x2072),
   - **64×32 if `flags2 & 0x10000`** (LONG_HAND_ITEM64x32: 133 items in 5.63, the
     `player_longhanditem1..4` and two `player_cosmetics` sheets),
   - 32×32 otherwise.

   Confirmed in 5.63 (`5.63-LoadTileSheetByID-14044dbf0-frame-size.asm`:
   `test [rdi+0x74],0x10000` → `edx=0x40, r8d=0x20`).
3. `LoadTileSheetByIDIcon`: 5.43 `140ab5590`, 5.63 `14044df30`. It builds
   `"game/" + basename + "_icon" + "." + ext`. If the file exists, it loads it with
   `SetupAnimBySize(32,32)`. Otherwise the icon slot reuses the main sheet object, including its
   64×32 frames for long items. Confirmed in 5.63: the `_icon` string is at `1415f1b5c`, `"."`
   at `14158bb88`, and there is a `(0x20,0x20)` call (`5.63-LoadTileSheetByIDIcon-14044df30.asm`).

### Icons (inventory, quick slots, dialogs, dropped items)

- `RenderGUIItem`: 5.43 `140aa3950` (`ItemRendering.c:201`), 5.63 `1404383a0`. Frames come from
  `GetFramesFromItemInfo` (5.43 `140aa3670`, inlined in 5.63):
  - storage 1/6 → (x, y); 2/5 → (x+4, y+1); 3/7/8/9/10 → (x+3, y); 4 → (x+4, y);
    anything else → (0, 0);
  - **clothes with body part 3 (shoes): y × 2**;
  - **visual effect 30 (OFFHAND) or item 0xc80: x + 1**.

  It then calls `GetTileSheetByID(id, true)` (5.63 `140438d62: mov r8b,1`). See
  `5.63-RenderGUIItem-1404383a0-icon.asm`.
- `WorldRenderer::DrawObject` (dropped items): 5.43 `140ac3510` (`WorldRenderer.c:5511`),
  5.63 `14045a280`. It calls `GetTileSheetByID(id, true)` (5.63 `14045aa0d: mov r8b,1`) with the
  same storage frame switch. See `5.63-DrawObject-14045a280-icon.asm`.

### Held item (front arm)

`AvatarRenderer::Render` (5.43 `140a71f70`, 5.63 `140401f50`) draws, in order: Accoutrements →
**`RenderFrontArm`** → `RenderBackArm` if `CheckIfRenderBackArmInTheFront` → ShoeWings
(5.43 `AvatarRenderer.c:4737-4766`). `RenderFrontArm` (5.43 `140a80e80` AR:10586, 5.63
`140410d40`) receives `(x, y, arm2Angle, handItemID, skinTint, otherTint, facingLeft, …)`. It then
does the following:

1. It returns if the front arm is hidden. It skips everything if the player is invisible, has
   charFlags bit 3, or `IsNoArmByBCape`.
2. `root = CalculateDefaultHandSpotRoot(x, y, localScale, f) = (x − 7s + 14s·f, y − 14s)`
   (5.43 `140a28ef0`, ARD:7815). This is the shoulder; the arm uses the same point.
3. Scale = `localScale`. It is ×1.8 for action 0x14 (hand to face) unless sitting or holding
   1570, 1710, 1712, 10526, 2890, 6308, 4278, 4644, 6044, 7246 or 7996. It is ×1.5 for
   action 0x15, which also draws the back arm first.
4. Render objects whose `m_id` equals the hand item run their own hooks and may take over the
   draw (vfptr +0x1d8/+0xe8/+0x1e0). There are then about 40 item-ID special cases: guitars and
   instruments, katana, gauntlets (`IsGauntlet` → `RecalculateHandPos(-12,0)`), surfboards,
   0x29c6 with its own extra texture, `player_handitem6` for artifacts, and others.
5. **`RenderArmAndSleeve`** (5.43 `140a78530` AR:6503, 5.63 `1404084c0`) draws the arm (frame 0,
   upper centre, angle `(1−2f)·arm2Angle`, pivot (0,1)) and the sleeves. This happens unless
   charFlags bit 2 is set.
6. The item is hidden during punch action 8 for punch types {15, 35, 37} (mask 0x2800008000), throw weapon, throw
   ball (except 0xb5a), ball thrust, beach ball, blade launch (except 0xc8e/0x23ea), Mjölnir
   0x1de2, DateMaster 0x247e, and a customized punch with `RFA_HIDEITEM`. 5.63 has a similar compare chain at `140412585-140412614` (punch-type values 0x35, 0x37, 0x52, 0x3c, 0x69, 0x92, the IDs 0xb5a, 0xc8e, 0x23ea, 0x1de2 and 0x247e, and `[+0x6a]` of the customized-punch info). The enum values were not mapped to 5.43 names.
7. `sheet = GetTileSheetByID(id, false)`, the **main** sheet; the icon sheet is never used in the
   hand. 5.63 `140412627`.
8. If `flags2 & 0x10000` (long item), the alignment becomes CENTER and the root becomes
   `CalculateRenderFrontArmHandSpotForLongHandItem` (5.43 `140a29070`, 5.63 `1403b7ff0`):
   `CalulateHandPosV2(..., 8, 0, true, −7, −14)`, that is, root + 8·s·(cos a, sin a) with
   a = (1−2f)·arm2Angle + 90°. Confirmed in 5.63 at `14041264d`.
9. Frame offset: visual effect 7 (PETANIM) → `(ms/200)&1`. Visual effect 4 (ANIM) →
   `(ms/effectTimeMS)&1`, or 200 ms if the time is 0. Confirmed in 5.63 at `1404126a4-1404126ef`.
   Some IDs override this (0x5cc random, 0x754, 0x89c, 0x1bb0, 0x23ea, 0x12aa/0x22f2, 0x237a,
   0x254e, 0x12e8, 0x24b4/0x285e).
10. Tint: for visual effects in {20 COLORIZE, 22, 27, 38 PETCOLORED, 39} and tint alpha > 0xe0,
    the base layer is multiplied by item id+1's seed base colour. A second pass at frame + 1 uses
    the overlay colour (PETCOLORED keeps the tint). RAINBOW_SHIFT combines
    `CalculateRainbowShift(effectTime)`.
11. Generic draw: `WorldCamera::RenderWithCameraAnim(sheet, frameX + anim, frameY, root, scale,
    UPPER_CENTER (or CENTER), tint, (1−2f)·arm2Angle, pivot (0,1), flipX = f)`
    (5.43 AR:11727-11745). `SurfaceAnim::BlitScaledAnim` mirrors by swapping the source rect
    inside the frame. It insets the source by half a texel on the leading edge (padding 0 → 0.5)
    and scales about the alignment point. `WorldCamera` multiplies scale and pivot by the camera
    scale.

Draw order inside the front arm is arm → sleeve(s) → item. The item covers the hand.

Punch (`AnimateDefaultPunch` 5.43 `140a28920`): the **back** arm (arm1) stretches with
`player_puncharm.rttex` toward the target. The front arm turns toward 20° at 900°/s, and the held
item follows arm2. No generic tool swing exists: the pickaxe has no special case. Per-item swings
are punch types and render objects (`OnPunchStart_*`, `UpdatePunch*`).

## Rust against the original

| Area (Rust, `f5dc72f`) | Original | Status | What differs | Priority |
|---|---|---|---|---|
| Icon sheet: `tile_visuals.rs:100-101` (`draw_icon_tinted`), `dropped_items.rs:135-138`, `weather_draw.rs:657-658`; texture load `world_view.rs:1307-1351` | `GetTileSheetByID(id,true)` → `<base>_icon.<ext>`, fallback main sheet (RenderGUIItem 5.63 `140438d62`, DrawObject `14045aa0d`) | **Mismatch** | Rust always uses `item.texture` and loads only that file. Pickaxe icon = held-pose cell (sideways pick in the top half). Affects 6,920 items in 5.63, including every hand item. | **High** |
| Icon frame `tile_visuals.rs:158-166` | `GetFramesFromItemInfo` + RenderGUIItem (5.63 `1404385e4`, `140438eb6`) | Partial | Missing: shoes y×2; OFFHAND (30) / id 3200 x+1; storage 10 → x+3; storage 0/other → (0,0). | Med |
| Held sheet and cell `avatar_render.rs:100-108` (slot 5) | Main sheet, cell = frame size × (frameX, frameY) | Match for 32×32 items | Long items (flags2 0x10000, 133 items) need a 64×32 cell (x·64). Rust samples a 32×32 cell at x·32, which shows the wrong half or neighbour. 5020/8306 use 64×64. | Med |
| Hand root and alignment `avatar_render.rs:348-366` | `CalculateDefaultHandSpotRoot`, UPPER_CENTER | Match | Long items: CENTER alignment and root + 8s along the arm. Not in Rust. | Med (long items) |
| Angle, pivot and flip `avatar_render.rs:355-366`, `draw_layers` 448-526 | `(1−2f)·arm2Angle`, pivot (0,1)·camScale, src-rect mirror | Match | Half-texel source inset not reproduced. | Low |
| Order `avatar_render.rs:369-377` | arm → sleeve → item; back arm in front afterwards | Match | Action 0x15 draws the back arm *before* the front arm and item. Rust's folded arm (`folded`, 375-377) goes after the held item. Check which Rust emote is 0x15. | Low |
| Scale `avatar_render.rs:357-360` | ×1.8 action 0x14 (not sitting, 11 IDs excluded); ×1.5 action 0x15 | Partial | Rust lacks 10526 (0x291e) in the exclusions, the sitting check and the ×1.5. | Low |
| Hand animation `avatar_render.rs:130-131` | VE 7: 200 ms; VE 4: effectTimeMS | Mismatch | Slot 5 is excluded from `phase`, so the 34 animated hand items in 5.63 never animate. Rust's shared 200 ms clock also ignores effectTimeMS for VE 4 in other slots. | Med |
| Colourised hand items | VE {20,22,27,38,39}: base × seed colour of id+1, overlay pass at frame+1; rainbow | Missing | Hand items are drawn plain white. | Low–Med |
| Hidden during punch | Punch-type list (step 6) | Missing | Rust always draws the item. | Low |
| Item-ID special cases, render objects, ItemRenderers XML | ~40 branches in RenderFrontArm, `AvatarRenderObjects/*RenderHandItem`, 5.63 XML | Missing | Out of scope for the pickaxe; already noted in `avatar-rendering.md` §2e and `growfarm-gaps.md`. | Later |

## Fix list

For the pickaxe and every other icon:

1. When loading an item texture (`world_view.rs` `load_item`, and wherever dropped or quick-slot
   textures are loaded), also try `game/<stem>_icon.<ext>` from the cache overlay and then from
   the game root. Keep it if it exists.
2. In `draw_icon_tinted`, `dropped_items.rs` and `weather_draw.rs`, resolve the icon sheet as
   `<stem>_icon.<ext>` if loaded, else `item.texture`. Use 32×32 frames on the icon sheet. If the
   fallback is a long-item main sheet, use 64×32 frames.
3. Bring `icon_frame` to `GetFramesFromItemInfo` plus the RenderGUIItem additions:
   - y×2 when `action == 20 && clothing_type == 3`,
   - x+1 when `visual_effect == 30 || id == 3200`,
   - storage 10 → x+3, unknown storage → (0,0).
4. Regression test: item 98 icon must sample `player_handitem_icon.rttex` cell (4,0) and have an
   opaque box near (9..22, 9..24). Item 1438 is the same at (4,7). Add a shoe whose texture_y > 0
   to check the y×2 rule.

For the general hand-item path:

5. Long items (`flags2 & 0x10000`, the first u32 of the v9 block, which `items.rs` already parses
   as `extension_v9[0]`):
   - cell size 64×32 and alignment CENTER (1),
   - anchor = shoulder + 8·s·(cos a, sin a), with a = (1−2f)·arm2 + 90° in degrees and
     y down,
   - pivot (0,1).
6. Apply the VE 7 (200 ms) and VE 4 (effectTimeMS, 0 → 200) frame offset to slot 5.
7. Colourise layers for VE {20,22,27,38,39} using item id+1 `seed_color` / `seed_overlay_color`.
   Rainbow comes later.
8. Hide the item for the punch types in step 6 once Rust models punch types. Add 10526, the
   sitting check and the action 0x15 ×1.5 to the scale rule.

## 5.63 confirmation status

| Finding | 5.63 status |
|---|---|
| Icon sheet `_icon` and its 32×32 frames | Confirmed (LoadTileSheetByIDIcon `14044df30`) |
| Icons use icon=true (GUI, dropped); hand uses icon=false | Confirmed (`140438d62`, `14045aa0d`; RenderFrontArm calls all `xor r8d,r8d`) |
| 64×32 for flags2 0x10000, 64×64 for 5020/8306 | Confirmed (`14044de1f-14044de70`) |
| Shoes y×2, OFFHAND/0xc80 x+1 in RenderGUIItem | Confirmed (`1404385e4-1404385f3`, `140438eb6-140438ebb`) |
| Long-item hand spot and CENTER alignment; VE 7/4 frame offset | Confirmed in structure (`14041264d-1404126ef`); constants of `1403b7ff0` not re-read |
| Hand root constants 7/14, UPPER_CENTER, pivot (0,1), ×1.8 exclusions, punch-hide list | 5.43 only, except that the 5.63 punch-hide chain at `140412585-140412614` tests the same item IDs. Its punch-type values were not mapped to names. |
| 5.63 function names | Android 4.13 matches (`match/matches-apply.tsv`, high/medium), corroborated by strings and constants above |

## Caveats

- Ghidra MCP was not used. 5.63 evidence comes from `objdump` on the runtime dump
  (`Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin`, image base 0x140000000,
  file offset = RVA).
- The 5.43 decompile can drop indirect-call arguments. The generic draw arguments were read from
  direct `RenderWithCameraAnim` calls, which that problem does not affect.
- No native or Rust runtime comparison was made. The claim that the icon is the visible defect
  rests on the code paths plus the cell contents of the installed sheets, not on a screenshot. A
  side-by-side of the inventory, the dropped item and the held pickaxe is still needed.
- The held-pickaxe "match" is static. Pixel parity (half-texel inset, filtering) is not
  established.
- `5.43-excerpts.c` quotes the private 5.43 decompile. Keep it private, like the reference itself.
  The texture art was not copied; the evidence only records bounding boxes.

## Implementation status (held items)

Pass of 2026-12-19/20, `client/src/avatar_render.rs` (`held_item`), tests in
`client/src/avatar_render_tests.rs`. Item metadata: `%LOCALAPPDATA%\Growtopia\cache\items.dat`,
v27, 16,622 items, SHA-256 `19D38A61529FE774EBD31355EC2C7459E9B76F830DD9AA4F833C276503EA8625`.
No native runtime comparison was made.

| Item | Status | 5.63 verification |
| --- | --- | --- |
| Animated hand items: PETANIM (7) every 200 ms, ANIM (4) every effect time (`audio_volume`, 0 → 200) | Done (covers the animated hand items by effect, not an ID list) | RenderFrontArm `1404126a4`-`1404126ef` |
| Colourised hand items: base in seed colour of id+1, frame+1 in overlay colour (PETCOLORED 38 plain) | Done | effect mask in RenderFrontArm; overlay pass per 5.43 AR (5.43 only) |
| LONG_HAND_ITEM64x32 (flags2 0x10000): 64×32 cell, centred 8 px along the arm | Done | `14041264d`, 1403b7ff0 |
| Item 3300 never drawn in the hand; 0x2464 uses skin colour | Done | `140410ece`, `140410fef` |
| Facepalm ×1.8 with instrument list incl. 10526; smh ×1.5 | Done; sitting exception not modelled | `140410f02`-`140410f87` |
| Item frame overrides 0x12aa/0x22f2, 0x24b4/0x285e, 0x23ea, 0x1bb0, 0x1be6/0x20a8, 0x237a (idle), hammers 0xac4/0xaf2 punch pose | Done | 5.43 only (AR:11336, 11575-11633) |
| Random frames 0x5cc / 0x237a while punching, 0x754, 0x89c, 0x254e, 0x12e8 | Not done (need handitem/charflag state) | — |
| Hiding the item during special punch types | Not applicable yet: the client only has the ordinary punch | — |
| Folded arm drawn after the item | Done (was already) | — |
| Mage's Orb, katana, spears, surfboards, sniper, stretch arms, ItemRenderers XML | Not done | — |
