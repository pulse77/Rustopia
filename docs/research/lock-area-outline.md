# Lock area outline

Status: implemented in `client/src/world_view.rs` (`lock_area_edges` and the draw pass after
water). Checked live on 2026-12-17 against the official 5.63 server with this client only.
No native client was run, so the result is not yet compared side by side with the original.

## Evidence

| Build | Function | How it was found |
|---|---|---|
| Android 4.13 `libgrowtopia-4.13-arm64.so` | `WorldRenderer::DrawLockAreas(std::vector<Tile*>&)` at `0114e2d8` (thunk `00aac3b0`), called from `WorldRenderer::OnRender` at `0114f5b0` | symbol name |
| Windows 2.994 `Growtopia.exe` | `1402ad584`, saved in Ghidra as `WorldRenderer_DrawLockAreas`; key test `1402972f0` saved as `TileExtra_HasKeyToLock` | the `add esi, 0xff00ff` colour selection, the same four neighbour tests and the `WorldRenderer+0x18` surface loaded from `game/lock_outline.rttex` by `1402a7238` |
| Windows 5.63 runtime snapshot `Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin` | inlined in `14046d1c0` (WorldRenderer::OnRender), colour test at `14046e903` | `game/lock_outline.rttex` bytes at `1415f1dc5`, loaded by `140452f12` into `WorldRenderer+0x20`; the same `0xffff` / `0xff00ff` / `0xffffff` choice and tile-flag `0x80` test |

The 5.63 snapshot was still being auto-analysed. Its strings were not yet defined, so the texture
was found by a byte search. Decompilation and cross-references worked. A rename of `14046d1c0`
timed out and was not saved.

## Behaviour (all three builds agree)

- The texture `game/lock_outline.rttex` is 128x128 and is set up as a 4x4 grid of 32px cells.
- `OnRender` passes every visible tile. It draws lock areas after water and particles and
  before the selected-tile marker.
- A tile takes part when it is a lock (item type 3) that is not a world lock, or when its parent
  index is not 0. Its owner is the tile itself if it is a lock, otherwise the parent tile.
- Colour (native packed tint, alpha in the low byte):
  - Red `0x0000ffff` when the local player has no key.
  - Green `0x00ff00ff` with a key. A key means owner or access-list user id; `HasKeyToLock` is
    called with no tile, so the public flag does not count as a key. The guild branch is not
    modelled, because the client has no guild rank.
  - Yellow `0x00ffffff` when the owner tile has flag `0x80` (public).
- For each side (cell column 0 right, 1 below, 2 left, 3 above), the outline is drawn on the
  tile when the neighbour exists, is not the owner, and does not have the owner as parent.
- Cell row is `GetTick(0) / 200 & 3`. The sprite is drawn at the tile's top-left, scaled by
  camera zoom, with no rotation.
- Differences between builds: 2.994 calls `1402ac538` when the owner has no extra (not modelled).
  5.63 skips a tile whose parent index has no tile.

## Validation

- Unit test `lock_area_edges_follow_native_draw_lock_areas`
  (`client/src/wrench_marker_tests.rs`) covers which sides are drawn, the world-lock exclusion
  and all three colours.
- Live: `growtopia-rs --check-live-menu --world <WORLD> --stay 5 --screenshot <NEW.png>` entered
  the user's world with a Small Lock covering 10 tiles. It showed a green animated dashed outline
  around the area. The screenshot stays private in `client/validation/`.

## Gaps

- No side-by-side comparison with the native client yet: colours and frame order still need a
  native screenshot or a parity run.
- The guild-lock key branch and the 2.994 `1402ac538` call are not modelled.
