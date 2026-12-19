# 5.63 audit: world and avatar rendering

Date: 2026-12-18. Static analysis of
`/Modern/Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin` (image base `0x140000000`).
Status values follow `../5.63-audit.md`. The native client was not run. Nothing here is a live
5.63 parity claim.

**Evidence methods.** The Ghidra MCP bridge decompiled DrawTree, DrawTiles, OnRender, DrawObject,
PickVisualOnTheFly, AvatarRenderer::OnRender and RenderArmAndSleeve. DrawTile (`14045da90`,
40 KB) and AvatarRenderer::Render (`140401f50`) timed out in the decompiler. Those were read as
assembly: capstone over the raw image, where file offset = address − image base. Float constants
were read from the image bytes. Rows marked *(asm)* come from assembly only.

Names come from the Android 4.13 transfer (`android-match-high` or `round2`). Each name below was
checked against the function's logic and constants.

## 5.63 layouts used

| Object | Offset | Meaning |
| --- | --- | --- |
| ItemInfo (stride `0x838`) | `+4` | action |
| | `+8` | material |
| | `+0x58` | visual effect |
| | `+0x60`, `+0x61` | texture cell |
| | `+0x64` | texture type |
| | `+0x72` | flags |
| | `+0xc4`, `+0xc5` | seed base and overlay cells |
| | `+0xc6`, `+0xc7` | tree base and leaves cells |
| | `+200`, `+0xcc` | seed and overlay colors |
| | `+0x164` | frame interval (the `audio_volume` word) |
| Tile | `+4` | foreground |
| | `+0x50` | background |
| | `+0x52` | flags (u16) |
| | `+0x54`, `+0x55` | x and y |
| | `+0x78` | extra |

The ItemInfo offsets match the 2.994 reader `1402753f4` wherever both builds were checked.

## Tile drawing

| 2.994 | 5.63 | Topic | Status | Notes |
| --- | --- | --- | --- | --- |
| `1402ba2ac` DrawTree | `140469d50` DrawTree | Tree sprite | confirmed | The base is drawn from row 19 in the seed color. The leaves come from row 18 in the overlay color. Bottom-center alignment 2 at tile + (16, 32). A growing tree (flag `0x10`) is drawn at progress + 0.2. |
| `1402b8488` DrawObject (fruit) | `140469d50` → `14045a280` | Fruit on grown trees | confirmed | Fruit offsets are (10,3), (22,3), (4,14), (15,14) and (28,14). Scale 0.6 (`0x3f19999a`). Fruit only appear at progress ≥ 1. |
| `1402aeac8` shadow pass | `14046d1c0` OnRender, shadow block at `14046d5ac`–`14046d885` | Tile shadow | confirmed | The pass runs only when detail (`+0xd80`) > 0.5. It draws at (−4, +4) with color `0x80`, which is black at alpha 128. |
| — | `14046d73e` *(asm)* | Tree shadow scale | **changed** | The shadow of a growing tree uses `max(progress, 0.3)` (`maxss` against 0.3 at `14046d656`), not progress + 0.2. It is drawn at tile + (12, 36). Fixed: `world_view::tree_scale`. |
| — | DrawTile `14045dd62`–`14045dd6f` *(asm)* | Item flag `0x40` | **changed** | A tinted call whose alpha is not `0xff` returns early when the item has flag `0x40`. Only the shadow pass makes that call, so these items cast no shadow. Trees draw their shadow directly and are exempt. Fixed: `tile_visuals::casts_shadow`. |
| — | `140696d10`, used at DrawTile `14045de50` *(asm)* | Paint | **changed (was missing)** | Tile flags `0x2000`, `0x4000` and `0x8000` select red, green and blue. A set channel is `0xff` and a clear one `0x3c`. All three set give `0x3c3c3c`. Paint applies to both layers when no explicit color is passed. Fixed: `tile_visuals::paint_color`, `world_view::tile_tint`. |
| (client: 180 grey background) | `140459980` background pass; DrawTiles `140467fb0` | Background dimming | open | Both passes call DrawTile with an explicit colour, tile `+0x94`. That makes `+0x94` the likely dimming source, but where it is written was not found. The client keeps 180 and multiplies paint into it. |
| `1402a8484` pass order | `140459980`, `140467fb0` DrawTiles(0/1), `14046d1c0` | Front layer | **missing** | See "Front pass" below. Not implemented. |
| `1402aed48` DrawTile, action `0x33` egg | `14045da90` (decompiled, line 1601) | Egg size | **changed** | Scale = eggs / 2000 × 1.7 + 0.3, bottom-centre (alignment 2) at tile + (16, 32). The count is the raw extra `+0x74` (`1406ac710`; `FinalizeGrowth` leaves type 15 alone), not capped. The client used the 2.994 `0.3 + 1.2 × min(n, 1000) / 1000`. Fixed: `world_view::egg_scale`, `Tile::egg_size` uncapped. |
| — | `0x140696156` (egg prompt) | Egg prompt | **changed** | ≥ 2000: "Bunny Egg / Biggest egg in the world!". 1000-1999: "Massive Bunny Egg! / {n·100/1000}% of maximum size". Below: "Bunny Egg / {p}% of maximum size". Fixed in `tile_prompt.rs`, tested in `special_prompts`. |
| `1402aed48` mirroring (`ItemInfo+0x72`) | `14045da90` (decompiled, line 787) | Mirroring | **changed** | Mirror when tile flag `0x20` is set and item flag bit 0, action 145 or item 4700. PickVisualOnTheFly (`14046f970`) rewrites flag `0x20` on every draw for action 145 and for Adventure Rope Piton 4700 from the left neighbour (`140699d30`). The client used the server bit for 4700. Fixed in `tile_visuals::mirrored`. |
| — | `140699d30` | Climbing neighbour test | **changed** | Solid = collision type 4 unless open (flag `0x40`), type 9 only when open, any other type but 0 and 5 (Tile `+0x5c`). No access check and no platform exception. The client excluded types 2 and 7 and asked `solid_for` with access. Fixed in `climbing_sides`; test `climbing_neighbours_follow_the_5_63_tile_test`. **Gap:** 4700 also advances one atlas row when the local player has item 1694 (`14062b8d0(player+0x2f0, 0x69e)`); not implemented. |
| — | `14045da90` lines 642-690 | Default colour | confirmed / gap | With no explicit colour, a foreground with an extra and `140699e10` takes `140457520(extra+0x10)`; visual effect 36 takes the overlay colour of item id + 1; background 1606 takes a grey level from renderer `+0x3674`. Paint (`0xe000`) overrides. With an explicit colour, item flag `0x40` returns unless alpha is `0xff`, and a qualifying extra with tile flag `0x200` uses `0xffffff80`. **Gap:** the `140457520` text colour, visual effect 36, background 1606 and the `0x200` half-alpha are not in the client. |
| `1402aed48` crack overlay | DrawTiles `140467fb0`, second loop | Crack | open | Tiles with `140695ed0(tile) < 1` are queued and drawn after the pass with the renderer's `+0x18` texture (`game/crack.rttex`, loaded in the WorldRenderer constructor at `0x1404527b9`), or with special textures chosen by tile `+0x90` (10406, 10676, 11158, 10694, 10722, 11116, 11248, 11324, 11240, 11284, 11458, 11312, 11384). The decompiler drops the draw call's arguments, so the frame formula is not recovered. The client still uses the 2.994 formula. |
| `1402a2a98` IsThis | `1406c3190` WorldTileMap::IsThis *(asm)* | Connection exceptions | **changed** | All 2.994 pairs are confirmed. 5.63 adds these pairs: `0x3f4e`↔`0x3f50`, `0x3a3c`↔`0x3a3e`, `0x24a4`/`0x24a8`/`0x24aa`, and `0x2964`→`0x29a8`. Above only: `0x22e6`→`0x22e4`, `0x245c`→`0x245a` and `0x2098`→`0x2342`. Fixed in `tile_visuals::connects`. |
| (`0xe08` steam) | `140693cc0` Tile::AcceptsSteam | Steam pipe joins | partly confirmed | Actions `0x45`–`0x47` and ID `0xcd6` were confirmed. The rest of the ID list was not read. |
| `1402bd8e4` PickVisualOnTheFly, common pass | `14046f970`, tail at `14047099e` | Visual effect 4/10 animation | **changed** | Texture type 10 also steps a row, as 3, 4 and 7–9 already did. Visual effect 42 adds +1 when active, and actions 11/39 are excluded; both confirmed. Fixed: `timed_world_frame`. |
| `1402bd8e4` action switch | `14046f970` | Per-action frames | open | The decompiled switch was surveyed but not compared case by case. Two differences were noticed. First, an action 38 tile with progress ≥ 1 skips the effect pass and adds 2 unless `14069a1a0`. Second, action `0x71` adds 2 inside the effect-4/10 branch. |
| `1402a2228` water edge | `140467fb0`/`14046a2e0` DrawWater | Water edges | open | Not compared. |

### Front pass (missing)

5.63 splits tile drawing around the avatars:

1. **Background pass, `140459980`.** Draws a background only when its item lacks flag `0x2000`.
   Action 28 (music) backgrounds are skipped when the world option at extra `+9 & 0x20` hides
   them.
2. **Shadow pass in OnRender.** Shadows go to backgrounds with flag `0x2000`, to every
   foreground, and to foregrounds with visual effect 26 a second time with the front flag.
3. **DrawTiles(0), before the avatars.** Draws flag-`0x2000` backgrounds and foregrounds without
   flag `0x2000`. Foregrounds with visual effect 26 are drawn with their frame advanced by one
   atlas row (`14045e19e`: + texture columns).
4. **Avatars and pets.**
5. **DrawTiles(1), after the avatars.** Draws foregrounds with flag `0x2000` or visual effect 26
   at their base frame, in front of players.

The client still draws every tile before the players. Implementing this needs the front pass
added after `avatar_render::draw_pass`, and the effect-26 back frame. It was left for a follow-up
because the item families involved were not checked against the installed catalog.

## Dropped objects

| 2.994 | 5.63 | Topic | Status | Notes |
| --- | --- | --- | --- | --- |
| `140091658`/`1400904ec`/`1402b8104` | `140a0cee0` (normal), `140a0cc50` (shadow) *(asm)* | Bob | confirmed | phase = id × 10 and period = phase % 600 + 1000. The angle is ((t + phase) % period) / period × 2π (`140d0fa00`), and the offset is (sin + 1) × 0.5 × 3 (`140d0fa70`). |
| (client offsets) | same | Position | confirmed | Normal draws at (8, 8 + bob). The shadow draws at (4, 12 + bob) with color `0x80`. |
| `140234710` seed icon | `14045a280` DrawObject | Seed icon | confirmed | Uses `game/seed.rttex` with 16 px cells. The base cell comes from `+0xc4` in the seed color. The overlay cell comes from `+0xc5` at alpha × 0.6 (`140d0e070` scales alpha only when the second color is white). IDs `0x263` and `0x1167` are excluded. With an explicit color (the shadow), only the base is drawn. |
| — | `14045a280` | Early exits | partly confirmed | Scale < 0.1 returns, which matches the client. Objects inside certain tiles are hidden (tile `+0x60 == 4`; foreground action 32, 35 or 39). A dimmed variant exists (alpha × 0.7, −10° rotation, flag argument 11). Neither is in the client: open. |
| `14029df94` spawn/pickup scale | — | Scale curve | open | Not located in 5.63. |
| `140236750` box frames | — | Pickup box cell | open | Not located. |

## Avatar

| 2.994 | 5.63 | Topic | Status | Notes |
| --- | --- | --- | --- | --- |
| `1400da540` furious skin | `1403fd0fc` *(asm)* | Skin color | confirmed | Mood `+0x2620 == 0x1c` sets `0x6464ffff`. When render mode `+0x4c >= 2`, the skin is `0x00ffffff` (alpha 0); its meaning is open. |
| `1400e0e6c`/`1400e4a9c` sleeves | `1404084c0` RenderArmAndSleeve | Sleeve cells | confirmed | The cell is the material index taken modulo and divided by the atlas columns. Alignment is 1 for the sleeve and 5 for the arm. The arm is at (−7 + 14·facing, −14) × scale. Material 1 has no sleeve, and sleeves are drawn only when the avatar color's alpha is above `0xe0`. The color is seed color ⊕ avatar color, where ⊕ is per-channel a + b − 255; that equals the seed color for a white avatar. |
| `14027d68c` two-cell materials | `140672310` | Second sleeve cell | confirmed | The mask `0x455` selects materials 0, 2, 4, 6 and 10. |
| — | `1404084c0` | Sleeve exceptions | missing | No sleeve for shirt 9652. No sleeve for 5088 unless avatar flag `0x10000`. Visual effect 25 shirts tint through `1403fd390`. Shirt 6892 uses SorcererTunicRenderObject::GetTunicColor. Not implemented. |
| `14023dc70` silhouette | `140533a70` (inferred) | Avatar shadow | open | Called inside the OnRender shadow block, after tile shadows. Not decompiled. |
| `1400eb55c`, `1400ebc04`, `1400eaff4`, `1400ea728`, `1400e60c8`, `1400e6794`, `1400da838`, `1400efe28`, `1400ec798` | `140401f50` Render (decompiled 2026-12-19, 1643 lines, saved privately) and its callees | Layer offsets, order and emotes | open | The decompile now succeeds with a long timeout. It calls, in order, RenderBackpack, RenderChestItem, RenderBackArm, a state-dependent RenderPants/RenderShoes order, RenderChestItem again, RenderFrontArm, and RenderSitting, plus special cases (RenderTacticalStealthEspionageDevice, RenderInOldSockKangaroo). **Gap:** not yet compared branch by branch with `avatar_render.rs`. **Correction:** `0xb4b4b4ff` at `140407d4e`/`140407e9b` is in `RenderAPet` (`1404056a0`), not in Render; pet rendering is not in the client. |

## Weather and background

| 2.994 | 5.63 | Status | Notes |
| --- | --- | --- | --- |
| `14012a058`, `14012a208`, `14012a488`, `14012d6dc` | Background_* constructors at `14025a130`… | open | Located by name only and not compared. |

## Changes made

- `world_view.rs`: `tree_scale` (growing-tree shadow), `tile_tint` (paint), and no shadow for
  flag `0x40`.
- `tile_visuals.rs`: `paint_color` and `casts_shadow`; the 5.63 IsThis pairs; the texture
  type 10 row step.
- Tests:
  - `world_view::tests::tree_shadow_scale_follows_563`
  - `world_view::tests::painted_tiles_follow_563`
  - `tile_visuals::map_tests::no_shadow_flag_follows_563`
  - `tile_visuals::map_tests::connection_pairs_added_in_563`
  - an extra texture-type-10 case in the existing visual effect 4 test

## Open questions

1. Where 5.63 dims backgrounds, if it does at all.
2. The front pass for flag `0x2000` and visual effect 26: which catalog items use them, and what
   the effect-26 back row looks like in the atlases.
3. DrawTile is now decompiled (5186 lines, saved privately): egg and mirroring are done. Still
   open: the crack frame (dropped call arguments in DrawTiles), the per-action frame switch of
   PickVisualOnTheFly (decompiled, 1300 lines, not compared case by case), DrawWater edges,
   and AvatarRenderer::Render (`140401f50`), which still has no decompile.
4. Whether paint should also reach the tree, vending and display-content sprites. Those bypass
   DrawTile in 5.63, so they were left unpainted.
