# 5.43 audit: world and tile rendering, camera, weather and backgrounds

Static comparison of the Rust client with the decompiled 5.43 Windows client (`references/growtopia-5.43-usable`, real PDB names). Nothing was run. The target is 5.63, so treat a 5.43 difference as a lead, not as proof of a 5.63 bug. Where the 5.63 decompiles in `docs/evidence/growfarm-gaps/` already cover a point, this report says so.

Abbreviations: `WR.c` = `code/game/WorldRenderer.c`, `WTM.c` = `code/game/Server/WorldTileMap.c`, `WC.c` = `code/game/WorldCamera.c`, `BD.c` = `code/game/Client/Backgrounds/Background_Default.c`. Rust paths are relative to `client/src/`. "PVOTF" = `WorldRenderer::PickVisualOnTheFly` (`140ad8700`, WR.c:11435).

## 1. Summary

I compared 64 Rust items: **27 Match, 22 Partial, 9 Mismatch, 2 Missing (a Rust function exists but the native branch it should cover does not), 4 Rust-only**. Section 3 lists another 35 original rendering features that Rust lacks entirely. The frame-selection core is in good shape: texture-type layouts, the per-type state frames in PVOTF, locks, cling attachment order, trees and lock outlines match 5.43 almost branch for branch.

The largest differences:
- **(a)** Rust dims every background tile to 180/255. In 5.43 the default background colour is plain white, and 5.63 has no dimming constant either.
- **(b)** Backgrounds never get the shared visual-effect pass, so animated backgrounds stand still.
- **(c)** Texture type 10 (`SMART_EDGE_DIAGON`) has no neighbour logic.
- **(d)** Items with item flag `0x2000` (`ITEM_INFO_FLAG_FOREGROUND`) are not moved to the front pass. This also settles the open "flag-0x2000 front pass" question in `docs/research/growfarm-gaps.md`: it is an item flag.
- **(e)** Fire overlays, darkness/lighting and blue/green water are missing.
- **(f)** The draw order differs from `OnRender`: dropped items and the weather front layer sit in different places.
- **(g)** Weather 48 is drawn as Night, but 5.43 builds `Background_Warp`.
- **(h)** Hill parallax ignores the camera zoom.

## 2. Comparison table

Status uses Match / Partial / Mismatch / Missing / Rust-only. "Args lost" means the 5.43 decompile dropped the arguments of a virtual blit call (see the README); those constants could not be checked here.

### 2.1 Frame selection (`tile_visuals.rs`)

| Rust item | 5.43 counterpart | Status | What differs (concrete) | Priority |
|---|---|---|---|---|
| `paint_color` tile_visuals.rs:19 | `Tile::GetPaintedColour` called from `WorldRenderer::DrawTile` 140ac7080, WR.c:17949-17953 | Match | Paint replaces the default colour whenever tile flags & 0xe000, for both layers. | Low |
| `casts_shadow` tile_visuals.rs:32 | DrawTile WR.c:17958 | Match | Native returns when the explicit colour's alpha byte ≠ 0xff and `m_flags & 0x40` (`ITEM_INFO_FLAG_NO_SHADOW`). That covers any translucent explicit tint, not only the shadow pass, but in practice only the shadow pass passes one (`0x80`). | Low |
| `random_variant` tile_visuals.rs:125 | PVOTF WR.c:11658-11661; also `DrawBackgroundTiles` 140ac2c40 WR.c:~5165 | Match | `(mapIndex * -0xbc03 - 0x1613d) >> 16 & 3`, identical. | Low |
| `rainbow_color` tile_visuals.rs:138 | DrawTile WR.c:19937-19943, `HSVToRGB` 140ad5440 WR.c:9611 | Match | Hue = x·5 + renderer hue clock + y·8, wrapped at 360, s = v = 1, packed `b<<24\|g<<16\|r<<8\|ff`. In 5.43 the clock field is `this+0x35e8` (5.63: `+0x3678`). | Low |
| `random_tilt` + `tile_spin` (40/41) tile_visuals.rs:131, world_view.rs:1054 | DrawTile WR.c:19968-19981 | Partial | Scale 1.07 and the centre (+16·scale, +16·scale) match. The angle argument is lost in 5.43 (args lost); Rust keeps the 5.63 formula. | Low |
| `tile_spin` effect 29 world_view.rs:1054 | DrawTile WR.c:19944-19958 (`LAB_140acdd61`) | Partial | Centre matches. The angle is args lost. **Effect 37 (STEP_SPIN) is missing in Rust**: 5.43 jumps into the same spin path while `Tile::GetEffectTimeLeft(tile) > 0` (WR.c:19966). This is probably the unidentified 5.63 `140694e60` from the growfarm gaps. | Med |
| `connects` tile_visuals.rs:178 | `WorldTileMap::IsThis` 140d1f990, WTM.c:5024 | Partial | Not re-read in this pass. The 0x800 boundary rule and the pairs come from 2.994 and 5.63; the 5.43 pair list was not compared. | Low |
| `water_frame` / `smart_edge` tile_visuals.rs:249/257 | `WorldTileMap::ChooseVisual_Flag` 140d19560, WTM.c:700 | Match | Same eight neighbours. An out-of-bounds neighbour counts as set **only for flag 0x400** (WTM.c:710-716); Rust treats out-of-bounds as water. The 47-entry table was not re-checked line by line (it carries 2.994 provenance). | Low |
| `world_frame` types 2/5 tile_visuals.rs:614-631, 664-666 | PVOTF WR.c:11516-11517; `ChooseVisual` 140d192e0 WTM.c:589 → `ChooseVisual_SmartEdge` 140d19bf0, `ChooseVisual_SmartEdgeOuter` 140d1b470 | Match | Linear index `(v>>3 + frameY)·framesX + frameX + (v&7)` equals Rust's `[x + v%8, y + v/8]`. Native caches `m_visual`; Rust recomputes it on each draw. The Outer table was not re-read. | Low |
| `world_frame` types 3/7 flip tile_visuals.rs:597-600, 632-641 | `ChooseVisual` WTM.c:609-640 (HORIZ → Horiz/HorizFlippable for both layers; VERT flippable only for the foreground) | Match | Rust's `flippable` gate (`!background \|\| type 3`) reproduces this. | Low |
| `world_frame` type 8 tile_visuals.rs:642-662 | `ChooseVisual_SmartEdgeHorizCave` 140d1ae90 WTM.c:1687 | Partial | Rust's 2.994 logic was not re-read against 5.43. | Low |
| `world_frame` **type 10** tile_visuals.rs:663-669 | `ChooseVisual_SmartEdgeDiagonal` 140d1a5d0 WTM.c:1372 (foreground); background uses `ChooseVisual_SmartEdgeHorizFlippable` 140d1b1c0 (WTM.c:681) | Missing | Rust gives type 10 variant 0, and the frame offset list (`3\|4\|6\|7\|8\|9`) leaves out 10. Native probes the diagonal neighbours: SW/NE or NW/SE depending on tile flag 0x20, with item and flip matching and the 0x800 rule, and returns 0..3 added to frameX (PVOTF WR.c:11663-11667). | Med |
| `attachment` (cling 4/9) tile_visuals.rs:558 | PVOTF WR.c:11790-11840 | Partial | Order and offsets match: below +3, above +1, left +0, right +2; background fallback from the neighbours' backgrounds 3/1/0/2, else +4; foreground fallback CLING +4, CLING2 +3. **Native also rejects deadly neighbours** (`Tile::IsDeadly`); Rust only skips action 6. Native passes `IsCollidable(...,0,world,false)` for the bottom probe and `true` for the other three; Rust's platform-only-at-bottom approximation should be checked against `Tile::IsCollidable`. | Med |
| `mirrored` / `climbing_sides` tile_visuals.rs:316/540 | PVOTF WR.c:11843-11875; DrawTile WR.c:18061-18067 | Partial | CLIMB: the flag-0x20 rewrite from the left neighbour and +1 when the right is also solid both match. Item 0x125c (4700): native adds `framesX` (next row) when the local player holds adventure item 0x69e; Rust does not. DrawTile computes the flip (item flag 1, CLIMB, or 0x125c → tile flag 0x20) for **both** layers; Rust never mirrors backgrounds. | Low |
| `timed_world_frame` multi-anim lists tile_visuals.rs:371-374; `frame_list` items.rs:85 | PVOTF WR.c:11521-11570 (`RENDER_FX_MULTI_ANIM`, needs tile flag 0x40), BOOMBOX2 WR.c:12599-12660 (`RENDER_FX_MULTI_ANIM2`, flag 0x40 clear) | Partial | Indexing and ping-pong (`2n-3` with the trailing empty token) are equivalent. Rust requires texture type 1 for the off list too; native BOOMBOX2 reads `m_animFrames2` for any storage. Native uses the active timing system's tick. | Low |
| BG second look / art walls tile_visuals.rs:345-357 | PVOTF WR.c:11683-11714 | Match | 0xde4 +0x20; 0x25fa, 0x25fc, 0x24a6, 0x1d22 +0x40 on flag 0x100; 0x1a0c (6668) + (x>>1&1); `RandomSpriteReplacement.mPosMod` on 0x100. | Low |
| BG type 22 popped tile_visuals.rs:336-343 | PVOTF WR.c:11715-11758 | Partial | The trigger (BG effect timer or flag 0x100) matches. For storage 5, native returns `m_effectTimeMS` as a **linear** frame index and then runs the effect pass; Rust returns `[audio_volume, 0]`, which is a column only. It agrees only while that value < framesX. Native also sets flag 0x100 and plays the sound here. | Low |
| BG type 23 back boombox tile_visuals.rs:354-356 | PVOTF WR.c:11801-11808 | Match | Under flag 0x100: odd tick/effectTime → +1, even → +2. | Low |
| **BG shared visual-effect pass** tile_visuals.rs:358 (`return frame`) | PVOTF `LAB_140ad9739` WR.c:12761-12790, which background paths also reach | Mismatch | Rust returns before the effect pass for backgrounds. Native applies NEXT_FRAME_IF_ON (42) and ANIM/WAVEY_ANIM (4/10) to backgrounds too, so animated backgrounds stand still in Rust. | High |
| `lock_look` tile_visuals.rs:525 | PVOTF `case ITEM_TYPE_LOCK` WR.c:12117-12146 | Match | Owner +3, key +1, otherwise or with no extra +2; 0x1382 (4994) with extra flag 0x40 +0x10. Native's key test is `HasKeyToLock` (guild ranks included); Rust only checks the access list. | Low |
| Trampoline / bouncy / momentum (7/24/108) tile_visuals.rs:402-405 | PVOTF WR.c:12147-12165 | Match | COLORIZE (20) +2; storage 3/7/10 next row; otherwise +1. | Low |
| SFX_WITH_EXTRA_FRAME 11 / PROVIDER 38 tile_visuals.rs:406, 418-421 | PVOTF WR.c:12166-12215, 12761 | Partial | Timer +1, ANIM blink at 200 ms. For a ripe provider, native gives +2 **only when the effect timer is idle** and **skips the effect pass**; Rust still runs the effect pass for ripe providers. Native clears flag 0x40 and plays the sound. | Low |
| BOOMBOX 12 / CHECKPOINT 27 / type 21 tile_visuals.rs:384-391, 393 | PVOTF WR.c:12216-12269 | Match | 4380 ms%800 windows <75 → +2, <175 → +3, <250 → +2, else +1; others even → +2, odd → +1. | Low |
| SWITCHEROO / CHEST / LAB (31/32/39) tile_visuals.rs:396-401 | PVOTF WR.c:12270-12326 | Partial | The general rule matches. 0x1262 brazier, 0x1266 idol and 0x1288 tomb gates depend on local-player adventure state (`m_bBrazierLit`, `m_bIdolPlaced`, `m_bTombGatesFlipped`); Rust keeps their plain look. | Low |
| MAILBOX group (33/47/48/75/110/119) and 70 tile_visuals.rs:427 | PVOTF WR.c:12327-12336; STEAM_LAVA_IF_ON WR.c:~12480 | Match | Flag 0x40 → +1. Native also clears 0x40 on 70 when its effect ends. | Low |
| DICE 36 tile_visuals.rs:428-434 | PVOTF WR.c:12337-12383 | Match | Timer → (left/400)%6; otherwise + `m_fruitsToSpawn`. | Low |
| Weather machines 41/81/89/134 tile_visuals.rs:437-447 | PVOTF WR.c:12384-12406 | Match | 0x1746 and 0x274a use flag 0x40; the others compare the active weather with `m_effectTimeMS`, with weather 0 treated as 4. Blink at 300 ms. | Low |
| Deadly-if-on 45 tile_visuals.rs:452-453 | PVOTF WR.c:12433-12451 | Match | 0x1268: +2 when off + blink at 400 ms; others +1 except 0xebc. | Low |
| Heart monitor 46 tile_visuals.rs:454 | PVOTF WR.c:12452-12462 | Match | | Low |
| **VENDING 62** tile_visuals.rs:455 | PVOTF WR.c:12463-12471 | Mismatch | When `m_serverProtocol > 0x1d`: flag 0x40 clear → **return frame + 1**, set → return the frame. Rust returns without the +1. The sprite path matters for the solid-cell cull and for machines with no vending state (world_view.rs:1789). | Med |
| SOLAR 65 tile_visuals.rs:457 | PVOTF WR.c:12472-12481 | Match | Growth > 0x1517f. | Low |
| 71 / SPIRIT_STORAGE 82 tile_visuals.rs:458 | PVOTF WR.c:12490-12500 (82 only) | Partial | 5.43 has no case for 71 (STEAM_ORGAN). Rust's `71 if timer > 0` is either a post-5.43 change or an error. | Low |
| FOSSIL 90 / FOSSIL_PREP 91 tile_visuals.rs:459-466 | PVOTF WR.c:~12495, 12501-12520 | Match | Prep: growth ≠ 0 → odd 500 ms +1, even +2; growth 0 → +3. | Low |
| DNA 92, BLASTER 93, VALHOWLA 94, CHEMSYNTH 95, CHEMTANK 96, OVEN 98 tile_visuals.rs:467-479 | PVOTF WR.c:12521-12598 | Match | All thresholds equal (blaster 951/401 ms; tank owner/otherData; oven otherData > 0). | Low |
| Geiger 100 tile_visuals.rs:481-485 | PVOTF WR.c:12001-12011 (keyed on **item 0x122e**, not the type) | Partial | Native: flag 0x40 → +1; growth ≥ 3600 → +2; otherwise `RandomRange(0,100) < growth·100/3600` → +2, re-rolled on every draw. Rust uses a deterministic hash. | Low |
| FACTION 103 tile_visuals.rs:486 | PVOTF WR.c:12044-12046 | Match | + `m_Faction`. | Low |
| ROBOT 113 tile_visuals.rs:487-489 | PVOTF WR.c:12775-12778 | Partial | Native adds +2 for `otherData > 0` only inside the ANIM effect branch; Rust adds it for every robot. | Low |
| Shared FG effect pass tile_visuals.rs:492-501 | PVOTF WR.c:12761-12790 | Match | 42 +1 on flag 0x40; 4/10 skip types 11/39; storage 3,4,7-10 next row; storage 5 two rows; otherwise +phase. | Low |
| Missing small per-ID frames | PVOTF WR.c:12060 (0xcd2 timer +1), 0x1260/0x1264 adventure, 0x32b6 `HasDeathRespawnTimeout`; DrawTile WR.c:19913 (0xc80 +1 unless weather is 11/12/13/20); Sungate WR.c:12407 (`m_obelisksLit` via `CountObelisks` 140ac1410) | Missing | Not implemented. | Low |

### 2.2 Camera (`avatar.rs`, `world_view.rs`)

| Rust item | 5.43 counterpart | Status | What differs (concrete) | Priority |
|---|---|---|---|---|
| `Camera::follow` avatar.rs:2472; `camera_with_hud` world_view.rs:1485 | `WorldCamera::OnUpdate` 140ab7140, WC.c:123-195 | Partial | The formula is identical: `upperLeft = target − view/2`, with y shifted by `(screenH/2 − (invY+logY)/2 + 32)/scale`; both lower bounds are clamped first, then both upper ones, so a world smaller than the view gets a negative origin. Differences: (1) the target is `NetAvatar::GetVisualPosition` (140b77a80), which returns `deathPosition` while `action == 10`; Rust follows the live body. (2) With no local player, native keeps the previous camera; Rust falls back to the door or the world centre. (3) `m_isLocked/m_lockPos` correspond to Rust's `camera_focus` (matches). | Med |
| `Camera::project` avatar.rs:2498 | `WorldCamera::WorldToScreen` 140ab7940, WC.c:435-453 | Partial | Truncation toward zero after scaling matches. Native adds `m_vScreenPos` (set from `SetScreenPosOffset` in OnRender, WR.c:~10316) before scaling; Rust has no screen offset. | Low |
| Tile culling world_view.rs:1630-1637 | `GetViewableWorldRect` + `AddTilesInWorldRect` (OnRender WR.c:~10420) | Match | Rust pads by one tile; that is harmless. | Low |

### 2.3 Draw path (`world_view.rs::draw_with_hud` :1565)

| Rust item | 5.43 counterpart | Status | What differs (concrete) | Priority |
|---|---|---|---|---|
| **Background tint 180** `tile_tint` world_view.rs:1092-1102 | `DrawBackgroundTiles` WR.c:5199 passes `m_tileTint`, which is always 0 (Server/Tile.c:57); DrawTile WR.c:17920-17940 then uses default `0xffffffff` | Mismatch | 5.43 draws backgrounds in white. Only background 0x646 (1606) uses grey `m_screenColor·0x1010100+0xff`. 5.63 has no dimming constant either (Rust's own comment says so). The 180 value is a 2.994 leftover. | High |
| Background 1606 grey | DrawTile WR.c:17926-17928; `m_screenColor` random walk in OnUpdate WR.c:11120-11135 (initial 200, WR.c:291) | Missing | Already a known 5.63 gap. | Low |
| Background cull `hidden` world_view.rs:1660-1672 | none: `DrawBackgroundTiles` draws every visible background | Rust-only | This optimisation assumes the foreground cell is opaque at the current frame. Tilted (1.07×), wobbling, spinning, egg-scaled or front-pass foregrounds can expose background pixels that Rust skips. | Low |
| Foreground items with **item flag 0x2000** (`ITEM_INFO_FLAG_FOREGROUND`) | `DrawTiles` 140ad1390 WR.c:7819-7830: pass 0 skips them, pass 1 (after avatars) draws them together with BACKFORE | Missing | Rust draws them before the players. This settles the growfarm "flag-0x2000 front pass" gap: the flag is the item flag. | Med |
| Background items with item flag 0x2000 | `DrawBackgroundTiles` WR.c:5180-5182 (treated as empty, weather tile drawn instead); `DrawTiles` WR.c:7880-7888 (drawn after the tile, in front); `DrawTileShadows` WR.c:7172-7177 (casts a shadow) | Missing | Rust draws them in the background pass. | Med |
| Shadow pass world_view.rs:1676-1690, offset :1774 | `DrawTileShadows` 140ad0b90 WR.c:7117-7200; OnRender WR.c:10452-10465 | Partial | Offset (−4, +4), colour 0x80 and the `graphicDetail > 0.5` gate all match. Missing: shadows of flag-0x2000 backgrounds, and the second BACKFORE (26) shadow (`DrawTile(...,0x80,tile,false,true)`, WR.c:7178-7184). | Low |
| Avatar shadows before foreground tiles world_view.rs:1695-1707 | OnRender WR.c:10459-10462 (`DrawObjectShadows`, `DrawTileShadows`, `NetObjectManager::OnShadowRender`) | Match | Same order: object shadows, tile shadows, avatar shadows. | Low |
| `draw_tree` world_view.rs:1130 | `DrawTree` 140ad3090 WR.c:8298-8395 | Match | Rows 19/18; base/overlay colours; scale `progress+0.2` on flag 0x10; anchor (16, 32) with alignment 2; fruit offsets (10,3), (22,3), (4,14), (15,14), (28,14), with index ≥ 4 reusing the last; `DrawObject(id−1, …, 0.6)`. | Low |
| Tree shadow `tree_scale` world_view.rs:1118 | `DrawTileShadows` WR.c:7140-7168 | Match | Tile + (12, 36), i.e. (−4, +4) from (16, 32); `max(progress, 0.3)` on flag 0x10; colour 0x80. | Low |
| Effect 36 (DISCOLOR) tint world_view.rs:1825 | DrawTile WR.c:17934-17938 | Match | Overlay colour of item id+1, on both layers; paint wins. | Low |
| Effect 26 (BACKFORE) world_view.rs:1802, 1982-2011 | DrawTile WR.c:18069-18071; `DrawTiles(…,1)` WR.c:7826 | Match | Frame + framesX before avatars, base frame after. | Low |
| Effect 25 rainbow world_view.rs:1834 | DrawTile WR.c:19937 | Match | Only when there is no explicit colour. | Low |
| Effects 19/45 `pulse_layer` world_view.rs:1070 | DrawTile WR.c:20501-20560 | Partial | Not re-read in 5.43 (args lost); kept from 5.63. | Low |
| Egg scale world_view.rs:1806 | DrawTile MAGICEGG WR.c:18691 | Partial | Not re-read (args lost); kept from 5.63. | Low |
| Shelf / `draw_contents` world_view.rs:1192 | DrawTile DISPLAY_SHELF WR.c:20985; display block 0xb82 WR.c:18074-18110, 21114-21124 (`RenderGUIItem(owner item, pos, cameraScale, white, …, ALIGNMENT_UPPER_LEFT)` when detail ≥ 0.5, plus a box-colour tint from `GetItemBoxColorFromItemInfo` in the front pass) | Partial | The shelf comes from 5.63. For non-shelf extras Rust uses a generic 0.65-scale 2×2 grid. Native renders the display block's single item through RenderGUIItem at camera scale. The mannequin outfit is approximate; native uses `TileRenderObject::SetupMannequinAvatarRenderData`. | Med |
| Cracks world_view.rs:1906-1926; `crack_frame` world.rs:160 | `DrawTiles` WR.c:7900-8270 | Partial | Frame `4 − (int)(health·4+1)`, colour 0xffffff80 and the pinata skip all match. Differences: native draws cracks after all tiles of the pass, not per tile; WAVEY (9/10) cracks follow `m_sinPulse`; there are about 14 damage-source crack sheets (Staff of Deepest Winter, Shamrock Shuriken, Zodiac Ring with month table, Mini Minokawa, Bunny-Ear Magnifying Glass, Crystal Crown, Staff of S'mores, Pharaoh's Pendant, Seed Gatling Gun, Paper Wasp Pet, Santa's Super Sack, Spider Sniper, Matrix Visor, 0x2586 shatter); and `AvatarRenderObject` custom cracks and `TileStampManager::DrawStamp` exist. All of these are missing. | Med |
| Dropped items world_view.rs:1931 | `DrawObjects` 140ac5860 at WR.c:10699, **after** `NetObjectManager::OnRender` (10672) and `DrawTiles(…,1)` (10695) | Mismatch | Rust draws dropped items **before** the players and the front tile pass, so in Rust an avatar covers dropped items; in 5.43 the items sit on top. | Med |
| Weather front layer world_view.rs:2052 | `Background` vtable +0x20 (`RenderForeground`) at WR.c:10726, before particles (10728), water/fire (~10760-10800) and lock areas (~10900) | Mismatch | Rust draws the weather front **after** water and lock outlines. | Med |
| Water overlay world_view.rs:2015-2031 | OnRender WR.c:10760-10812 (`ChooseVisual_Flag(…,0x400)`) | Partial | The frame matches. Missing: `m_blueWaterImg` for item 0x15e2 (5602) with flag 0x40, and `m_greenWaterImg` for 0x1232 (4658) with flag 0x40. Rust's alpha 170 cannot be checked (args lost). | Med |
| Lock outlines `lock_area_edges` world_view.rs:35, :2034-2048 | `DrawLockAreas` 140ac3000 WR.c:5208-5335; OnRender inline WR.c:~10880-10950 | Match | Sides 0..3 = right, below, left, above; row tick/200 & 3; red 0xffff, green 0xff00ff, yellow 0xffffff for tile flag 0x80; world locks skipped. The key test is native `HasKeyToLock`, which counts guild ranks; Rust only checks owner and access list. | Low |
| Placement grid world_view.rs:1716-1760 | No WorldRenderer counterpart found. `tile_grid_overlay.rttex` appears in 5.43 only in `NetAvatar::GetRenderGridSurf` 140b77230 / `RenderArchitectGrid` 140b89220 | Rust-only | Provenance is 2.994. Confirm it still exists in 5.63. | Low |
| Wrench markers world_view.rs:1940-1965, :2125-2140 | Not in WorldRenderer; probably `AvatarRenderer::RenderGUIStuff` (OnRender WR.c:~10975), not read | Rust-only | Unverified for 5.x. | Low |
| Player labels world_view.rs:2053-2120 | `NetObjectManager::OnLabelRender` WR.c:10982 (after `TryDrawSelectedTile` and `RenderGUIStuff`) | Match | The relative order (labels last) matches. | Low |

### 2.4 Weather and backgrounds

| Rust item | 5.43 counterpart | Status | What differs (concrete) | Priority |
|---|---|---|---|---|
| `recipe` mapping weather_scenes.rs:125-382 | `WorldRenderer::ForceBackground` 140ad4080 WR.c:8771-9555 | Partial | IDs 0-47 agree with the classes (2.994 evidence, `docs/research/weather-render.md`). | Med |
| Weather 48 weather_scenes.rs:387 (`47 \| 48` Night + comet) | ForceBackground `case 0xf: case 0x30:` → `Background_Warp(GetActiveWeatherType())` WR.c:~9080 | Mismatch | 5.43 draws 48 as a Warp variant, not Night. | Med |
| Modern IDs `modern` weather_scenes.rs:384 | ForceBackground: 49 Ascended, 50 Destroyed, 51 Growtopia, 52 Dungeon, 53 Legendary City, 54 BloodDragon, 55 PrinceOfPersia, 58 RadicalCity, 59 Plaza, 60 Nebula, 61 Protostar, 62 DarkMountains, 63 AssassinsCreed, 64 MountGrowmore, 65 CrackInReality, 66 NianMountains, 67 RaymanLock, 68 Steampunk, 69 RealmOfSpirits, 70 BlackHole, 71 Gems, 72 HolidayHaven, 73 FenyxLock, 82 DigitalRain (black); `default:` → `WeatherTypeStaticData` / `Background_ConfigRenderObject` | Partial | Rust has 51, 59-62, 64-66, 69-72, 82 (asset stems agree). It lacks 49, 50, 52-55, 58, 63, 67, 68 and 73, which fall back to the default sky. In 5.43, IDs ≥ 74 come from the data-driven config class; Rust hand-codes 76-88. | Med |
| `effective` (41 without a guild emblem → 0) weather.rs:54 | ForceBackground WR.c:8811-8815 | Match | | Low |
| Haze colours `settings` weather.rs:70-78 | ForceBackground WR.c:~9128-9180 and same-weather refresh WR.c:8817-8833 | Partial | 24 (ff,00,ff), 26 (40,ff,40), 27 (00,ff,ff), and 28 with its default (ff,80,40) / heat-wave extra `>>8, >>16, >>24` all match. Rust gives 31 (40,ff,40), but native 31 uses `SetColor(iVar17, iVar20, 0x40)` with values not resolved here. 25 was not checked. | Low |
| Weather 34 "Blocks" `blocks` weather_draw.rs (`fn blocks`) | `DrawBackgroundTiles` WR.c:5076-5183 (with `m_curWeather == 0x22`) | Mismatch | Native draws the chosen item **only into in-world tiles whose background is 0 (or a flag-0x2000 background)**, through DrawTile with frame offset +1 for storage 3/7/8/10, +3 for cling, visual 0 for smart-edge, the random variant for type 6, and the ANIM effect. Rust tiles the whole screen, outside the world included, and uses icon frames (`icon_frame`: +3/+4) for non-smart-edge items. | Med |
| `default_background` render.rs:1055 | `Background_Default::Render` 1408f9090 BD.c:613; `DrawHill` 1408e4b50 BD.c:301-417 | Partial | Hill y = h + 2 − 46k, h + 2 + 60k, h + 2 with `ALIGNMENT_DOWN_LEFT`: matches. Mismatches: (1) the world fill is (96,213,240); native fills `0xf2d760ff` = (96,215,242) in both world and menu, while Rust's menu path already uses (96,215,242). (2) Parallax: native `floor((i+1)·0.2·−camX·m_scale)` includes the camera scale (set by `SetScale`, OnRender WR.c:~10421); Rust `-(x·depth).ceil()` leaves out zoom. (3) Hill scale: native `areaW / (origW − 1)`; Rust `w/512` is correct only for 513-px hills. (4) Spring variant (21): fill 0xf28224ff, hill tint 0x28ff00ff, both matched in weather_scenes.rs:376-379. | Med |
| `WorldSky` clouds render.rs:139-218 | `Background_Default::Init` BD.c:419 → `Background_Clouds::InitClouds(50)` in the world, 20 on the menu | Partial | The count of 50 matches. Spawn and drift use Rust's own RNG and speeds (`Background_Clouds` was not compared). Cloud x/y in the world are not multiplied by zoom, as with the hills. | Low |
| Weather particle sims weather_sim.rs | `Client/Backgrounds/*` Update methods | Partial | Built from Android 2.994 (`weather-render.md`). Not re-compared against 5.43; see that doc for the known approximations. | Low |

## 3. Missing in Rust (original features with no Rust counterpart)

Draw path and overlays (WorldRenderer.c):
1. **Fire overlay**: tile flag 0x1000 without water → `m_fireImg`, frame `ChooseVisual_Flag(x,y,0x1000)`, scale 1.1×, position jittered by four `SinPulseByMS` terms (0x54b−25·(i mod 41), 0x32a, 400+23·…, 700). OnRender WR.c:10755-10780. **High**: burning tiles are gameplay-visible and Rust already tracks the flag (`tile_visuals::FIRE`).
2. **Darkness and lighting**: `IsDarkened`, `WorldRenderer::HandleLighting` 140ad5560 (WR.c:9673), the light-source spread in `DrawTiles` WR.c:7740-7812 (LIGHTSOURCE 34, LIGHTSOURCE_PULSE 45, LIGHT_IF_ON 35, `ThisTileShouldSparkle`, `LOSRay` 140ad5d80), the dark overlay plus night-vision branch in OnRender WR.c:10815-10850, and skipping fully dark tiles (DrawTile WR.c:17815-17832). **Med**.
3. Blue and green water images (0x15e2, 0x1232 with flag 0x40), OnRender WR.c:10790-10810. **Med**.
4. Item flag 0x2000 (FOREGROUND) front-pass handling for both layers, DrawTiles WR.c:7819-7888. **Med**.
5. WAVEY 9/10 position offset by `m_sinPulse`: DrawTile WR.c:18590-18593; `m_sinPulse` = (2·SinPulseByMS(2700)·scaleX, 2·SinPulseByMS(1700)·scaleY), set at the end of OnRender WR.c:10984-10990. Also applies to cracks.
6. WOBBLE 43: scale `(0.9 + 0.2·SinPulseByCustomTimerMS(1000 / 800, x·0x241 + y·0x173 + tick))`, centred at +16. DrawTile WR.c:19295-19319.
7. SCROLL 44: additive `BlitArbitrarySection`, offset `(tick % T)·32/T` (reversed when `m_effectTimeMS < 0`). DrawTile WR.c:19260-19292.
8. STEP_SPIN 37: spins while `GetEffectTimeLeft > 0`. DrawTile WR.c:19966.
9. `RENDER_FX_GLOW` (0x1000): four additive rotated copies at scale `+0.5·SinGamePulseByMS(1000)+0.5`. DrawTile WR.c:18033-18060.
10. Pinata (type 35): scale `(1.9 − health)` centred. DrawTile WR.c:18674-18690.
11. Achievement block (type 40): `game/amorkolg.rttex` / `amorkasd.rttex` frames via `GetFramesFromAchievementID`. DrawTile WR.c:18596-18660.
12. Flag block (type 74): country flag `interface/flags/<name>.rttex` at +12·scale (+4 when flipped), +3·scale. DrawTile WR.c:21143-21205.
13. Steampunk / steam organ pipes (types 69 and 71): `ChooseVisual_SmartEdge(VISUAL_STEAMPUNK)` overlay from sheet 0xcbc, frame (v&7)+8. DrawTile WR.c:21127-21141.
14. Roots, mature roots and fertile soil overlays from `game/tiles_page14.rttex` (`IsShortRootBlock`, `IsMatureRootBlock`, `IsFertileSoilBlock`, `IsBountifulSeed`). DrawTile WR.c:21207-21333.
15. Guild emblem on items with `m_flags2 & 0x200`: `RenderGuildEmblem` 140adc0a0. DrawTile WR.c:21335-21338.
16. Crystals (type 56): `CalcCrystalColor` 140ac07e0 tint, half alpha with tile flag 0x200. DrawTile WR.c:17940-17947, 17960-17964.
17. Silkworm 0xcf4 (`DrawSilkworm` 140ac5a50), playing cards 0x2482 (`DrawTile_CheckPlayingCardsInFront` 140ad1010), Haunted Portrait 0x27d0 (`RenderHauntedPortrait` 140adc4b0), search light 0x345c (`RenderSearchLight` 140adcd50), wall clocks (`RenderWallClock` 140add140, `RenderNewWallClock` 140adcb10), spirit storage meter 140adcfb0, fish mount crab offset (`FetchCrabOnMountOffset` 140ae47a0), portrait / forge / team / magplant (`ITEM_SUCKER`) / auto-harvest-suck item draws (DrawTile WR.c:19327-19560, 20952-21130).
18. `TileRenderObject::Render` (item-renderer XML objects, including mannequins) at DrawTile WR.c:18565-18588. This overlaps the open ItemRenderers gap.
19. Music: song-position bar (32×448 at `0xffffff20`, OnRender WR.c:10700-10719), music-note highlight (PVOTF WR.c:11759-11790), music-note background hiding when world lock flag 0x20 (`DrawBackgroundTiles` WR.c:5186-5193, DrawTile WR.c:19919-19925, `MusicBlockRenderingIsEnabled` 140ad5e90).
20. Damage-source crack sheets and tile stamps (DrawTiles WR.c:8000-8270).
21. Tile particles: `AddTileParticles` 140abeda0, `UpdateTileParticles` 140adfab0, `CreateContainmentFieldParticles` 140ac1500, bubble / incense / smoke / pulling / power-cube machines (`CheckAndUpdate*`, `UpdateAndRelease*`, WR.c:3614-3970, 15041-15330), bees and oven sizzles (DrawTiles WR.c:7700-7718, 7856-7870).
22. Region info overlays: `UpdateShowRegionInfo_*` and `DrawSpeicifedRegion_Horizontal/Vertical` (OnRender WR.c:10950-10962).
23. `TryDrawSelectedTile` 140add950 (swap-tiles helper overlay `game/tile_blocks_overlay.rttex`), `DrawArrowToItem` 140ac2100.
24. `FishList::Render`, `ClientNPCList::Render`, `PVE_NPC_Manager::Render`, robots (`RobotSystem::Render`), pet battles, Anzu billboard rects: these are OnRender layers outside tiles.
25. Sungate obelisk frames, adventure-state frames (brazier, idol, tomb gates, 0x125c row), 0x32b6 respawn frame, 0xc80 weather frame.
26. Weather classes 49, 50, 52-55, 58, 63, 67, 68 and 73, and the data-driven `Background_ConfigRenderObject` path.
27. Camera death position (`GetVisualPosition` with `action == 10`) and `m_vScreenPos` screen offset.

## 4. Needs 5.63 confirmation

- The 180 background dim: 5.43 and the 5.63 static decompile both lack it. One 5.63 screenshot with a background next to an empty cell settles it. Highest value.
- The vending +1 when flag 0x40 is clear (protocol > 0x1d).
- Weather 48 as Warp versus Night; check `ForceBackground` in the 5.63 dump.
- Draw order: dropped items after players and front tiles; weather front layer before water and lock outlines.
- Effect 37: confirm 5.63 `140694e60` is `Tile::GetEffectTimeLeft`.
- Item flag 0x2000 front pass in 5.63 `DrawTiles` (`140467fb0`), now that 5.43 identifies it as `ITEM_INFO_FLAG_FOREGROUND`.
- Type 71 (STEAM_ORGAN) timer frame, which is absent in 5.43.
- Water alpha 170, and the args-lost constants for spin, tilt and pulse (already taken from 5.63).
- Rust's placement grid and wrench markers: no 5.43 WorldRenderer counterpart was found.
- The default-sky fill colour in the world and hill parallax at zoom ≠ 1.
- Weather 31 haze colour inputs.

## 5. Caveats

- Static reading only. Nothing was executed. Ghidra was not used; the decompiled 5.43 text was read directly.
- `WorldRenderer::DrawTile` is the README's proven case of missing or wrong arguments on indirect calls. Every `(**(code **)(… + 0x68))(…)` blit in DrawTile, DrawTiles, OnRender and DrawLockAreas has unreliable arguments. Alignment, scale, colour and flip of the final tile blit could not be confirmed from 5.43. Where Rust uses those values, they come from 5.63 or 2.994 work.
- The DrawTile decompile is marked "recovered separately, not yet compared with the machine code by hand". Its control flow was used; constants were cross-checked against PVOTF and other functions where possible.
- Line numbers on the 5.43 side point into the decompiled `.c` files; `~` marks an approximate line inside a long function.
- The tables inside `ChooseVisual_Flag`, `ChooseVisual_SmartEdge*` and `IsThis` were not re-verified value by value. Rust's versions carry 2.994 and 5.63 provenance and tests.
- The weather particle simulations (`weather_sim.rs`, `weather_draw.rs`) were checked only at the scene-mapping and settings level, not class by class.
- Counts in §1 are per table row. Several rows bundle related branches.

## Implementation status (world rendering)

Static work only (5.63 runtime dump read with capstone, 5.43 decompile read as text). No original client, server or live connection was run, so no item below is runtime-verified against 5.63. Item metadata in tests is synthetic; the installed v27 `items.dat` was not needed.

| Item | Status | 5.63 verification |
|---|---|---|
| Item flag 0x2000 (`ITEM_INFO_FLAG_FOREGROUND`) | Done. `world_view.rs` `tile_jobs`: flagged foregrounds move to a front pass after the avatars (with BACKFORE 26 at its base frame); flagged backgrounds leave the background pass, are drawn just before the foreground and shadowed; their cells take the weather 34 tile. | Confirmed statically: DrawTiles `140467fb0` (`1404689d0` flag test, `140468600` background draw), shadow calls `14046d8c5`/`912`/`95e`. |
| Draw order | Done. Background → shadows → DrawTiles(0) → avatars → DrawTiles(1) → dropped items → weather front → water/fire → lock outlines. | Confirmed statically from OnRender `14046d1c0` (DrawObjects `140a0cee0` after DrawTiles(1) `14046df25`; RenderForeground `14046e04f` before the water loop `14046e1f8`). Darkness overlay and particles sit between them in 5.63 but are not implemented. |
| Wavy (effects 9/10) | Done: offset by m_sinPulse (2·sin(2700), 2·sin(1700))·zoom. | Confirmed (`14045f52d`, OnRender end). The one-frame lag of m_sinPulse is ignored. |
| Glow (render fx 0x1000, items.dat v7 word) | Done: four additive copies, colour 0x80808080, smoothing on. | Confirmed (`14045dfa9`-`14045e142`). Skipped in the shadow call (assumption). |
| Scroll (44), wobble (43), effect 37 spin | Done. | Confirmed (`1404613a6`, `140462eb5`, `1404631e9`; `140694e60` = Tile::GetEffectTimeLeft). |
| Pinata (action 35) | Done: SinPulseByMS(2000)·10° rotation, scale (1.9 − health)·zoom, pivot pos + 16·scale. | Confirmed (`14045f83a`); health taken from the tile damage counter. |
| Achievement block (action 40) | Done: amorkasd/amorkolg sheet, cell (v%16, v/16). | Confirmed (`14045f570`, `140438090`). |
| Steampunk overlay (69/71) | Done: IsThisSteampunk smart edge, sheet of item 0xcbc. | Confirmed (`140466dd4`, `1406bd050`); IsThisSteampunk body from 5.43. |
| Flag block (action 74) | Done: `interface/flags/<name>.rttex`, offset (12 or 4, 3)·zoom. | 5.43 only, unverified in 5.63 (blit arguments not read). Name: extra text for 3394, else "us". |
| Blue/green water | Done: `game/darkbluewater.rttex` for enabled 5602, `game/greenwater.rttex` for enabled 4658. | Texture names confirmed from the 5.63 WorldRenderer ctor (+0x48/+0x50); selection rule from 5.43 OnRender. |
| Darkness and lighting | Not done. Needs HandleLighting (neighbour averaging, light sources, player light line of sight, night vision, update timer) and the dark overlay; too large for this pass. | 5.43 read only. |
| Type 10 diagonal smart edge | Done (foreground); type 10 backgrounds use the horizontal flippable strip. | 5.43 only, unverified in 5.63. |
| Vending +1 | Done when the world is modern-serialized (proxy for protocol > 0x1d) and flag 0x40 is clear. | Confirmed (PVOTF case 0x3e). |
| Cling skips deadly neighbours | Already matched (action 6). | Confirmed (`140699e30`). |
| Robot +2 | Done: only inside the ANIM column branch. | Confirmed (`14047099e`). |
| Provider ripe, action 71/82 | Done: ripe providers skip the effect pass; 71 dropped from the timer case. | Confirmed (PVOTF). |
| Sungate (43) | Done: lit obelisk count (974 with a running effect timer), then 7/8 alternating. | Confirmed (case 0x2b, `+0x2ec`). |
| Adventure frames (0x1260, 0x1264, 0x32b6) | Not done: they read local-player adventure state the client does not track. | Confirmed as player-state dependent. |
| Weather 48 | Done: second Background_Warp; stars do not drift. | 5.43 only (Background_Warp::Update). |
| Weather 49, 50, 52-55, 58, 63, 67, 68, 73 | Partial: 49, 50, 53-55, 58, 63, 67, 68 and 73 are built from the layer textures each 5.43 Background_* class names; placement, parallax and animated parts are by eye. 52 (Dungeon) is not done: its `dun_*` art is absent from the installed game folder. | 5.43 only, unverified in 5.63. |
| Weather 34 | Done: the scene draws nothing; the item is tiled into empty or flag-0x2000 background cells with DrawBackgroundTiles' fixed visual. The music-note exception for locked worlds is not reproduced. | Structure seen in 5.63 `140459980`; frame rules from 5.43. |
| Hill parallax and sky fill | Done: parallax multiplies by zoom (5.43 DrawHill). The fill (96,215,242) was changed by another agent in the same pass. | 5.43 only. |
| Smart-edge open-top row 39/38/37 | Confirmed, no change. | Confirmed (ChooseVisual_Flag `1406bc9f0`, `1406bcddf`). |
| Mirrored tiles | Fixed: plain tile blits passed the flip flag as the smoothing argument; they now flip. | — |

Remaining gaps: darkness/lighting, adventure-state frames, flag-block arguments in 5.63, exact layouts of the new weather scenes, the music-note weather-34 exception, and a native-runtime comparison of every change above.
