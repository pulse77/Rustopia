# Inventory and console handles — Windows 2.994

2026-10-10. Static recovery and reconstruction tests. No original client launch,
debugger attachment, or native gesture recording occurred in this pass.

## Evidence identity

Existing Ghidra project `GrowtopiaReversal-v2.994`, explicit Windows program
`Growtopia.exe` at `/WindowsGame/Growtopia v2-994/Growtopia.exe`, image base
`0x140000000`. Supplied reference SHA256:
`924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`.
Android arm64 named functions were discovery support only. All Windows rules
below were checked in Windows decompilation, with assembly retained for input.

The REA skill/session was inspected; no target was open. Analysis results came
from the existing Ghidra MCP project, not a REA dossier. Missing callable xref
tools were replaced with its advertised read-only `/get_xrefs_to` endpoint,
discovered from the connected bridge schema at `http://127.0.0.1:8089`.
Raw results are in [panel-drag/](panel-drag/). Four verified Windows bookmarks
were saved under `Growtopia2.994-PanelDrag`.

## Confirmed native behavior

| Operation | Windows function | Finding |
|---|---|---|
| Pointer input | `14004df9c` | Captures pointer ID on press within padded handle; moves while captured, even outside original handle bounds; ends on release |
| Drag delta | `14004e454` | Emits successive pointer deltas, supporting axis swap/reversal; panel callbacks use Y |
| Release | `14004e5b0` | Emits `OnOverEnd`, then releases captured ID |
| Tap dispatch | `14004df9c`, `14004e748` | When enabled, release elapsed ticks strictly below 150 emits separate `OnTapToggleUpdate`; no displacement threshold appears in this path |
| Inventory setup | `1401fd87c` | Adds TouchDrag to InventoryGrab, enables tap byte +138, binds move, tap and release callbacks |
| Inventory move | `14020087c` | Moves ItemsParent by vertical delta; top cannot pass screenH minus full panel height; compensates stored drag position at clamp; reduces console on overlap |
| Inventory release | `140200ac0` | Snaps near full panel height, quickbar-only height, and bottom; records actual ItemsParent Y in `defaultInventoryHeight` |
| Inventory tap | `140201430` | Flips toggle byte +139; target Y = screenH minus quickbar height times 4 or 1; requests 200ms position animation; adjusts console overlap; records height |
| Console setup | `1402091ac` | Adds TouchDrag, binds move and release, sets limits 0 and 0.6 * screenH; does not enable or bind inventory-style tap toggle |
| Console move | `14020bac0`, `14020b47c` | Adds vertical delta to ConsoleGrab Y and clamps to the configured limits |
| Console layout | `14020b614` | Resizes log/background/input geometry from handle Y; moves inventory down when overlap would occur |
| Console release | `14020bbbc` | Records handle Y in `defaultLogHeight` |

The inventory is a sliding parent containing the quickbar and grid, not a
binary visible flag or a rescaled grid. Moving it down exposes fewer rows;
moving it up exposes more. Native release snapping uses actual quickbar,
handle and full-panel dimensions established during setup. The console changes
its log rectangle's height. Inventory/console overlap clearance is twice the
inventory handle height. Native app-variable writes are confirmed; this pass
does not establish the entire save/export lifecycle of those writes.

The supplied 2.994 console construction does **not** establish a handle-click
toggle. The user's requested click toggle on both handles is retained in the
reconstruction as an explicit behavior choice. This research says nothing about
other game versions' handle behavior.

## Implemented reconstruction

`world_hud.rs` stores continuous positions in the existing 1536x1152 layout
coordinate system. Inventory content translates with its handle, the grid
background fills the remaining screen height, and the console log displays as
many lines as fit. Current positions also drive handle/item hit regions,
world-edit exclusion and camera framing. Runtime pointer capture defers a click
toggle until release, survives leaving the handle, suppresses world editing
during a drag, and cancels on focus loss, modal/menu entry or navigation.

Bounded differences from native:

- A four-layout-pixel movement threshold distinguishes a drag from a click and
  prevents a fast drag from toggling on release. Native dispatch checked time
  alone in the recovered path. Stationary presses lasting 150ms or more do not
  toggle. Console uses the same requested click behavior as inventory.
- Existing full/hidden click targets remain; native inventory clicks alternate
  quickbar-only and four-quickbar-height targets. Click animation remains
  instantaneous rather than native 200ms interpolation.
- Inventory limits/snaps use existing screenshot layout: handle Y 452..1120,
  snap within 38 pixels of either endpoint. Native intermediate quickbar snap
  and resolution/device-dependent dimension policy remain unimplemented.
- Console limit is the recovered 60% height. Panel clearance uses 76 layout
  pixels, twice the existing inventory handle height. Heights survive toggles
  within the HUD session, not across world/session resets or application exits.
- Inventory remains paginated at 40 slots; native inventory scrolling and
  console history scrolling remain outside this change.

## Verification

Regression checks cover click-on-release, fast drag without toggle, long hold,
drag outside the handle, clamping and immediate reversal, panel overlap,
collapse/reopen, moving hit regions, world-edit exclusion and camera inversion.
The original-asset fixture writes `title-client/validation/hud-reference/dragged-panels.png`
with inventory Y800 and console Y300. These are Rust reconstruction checks,
not native runtime parity measurements.

`cargo test --locked`: 70 passed, zero failures. `cargo build --release --locked`
succeeded. The resized original-asset frame was inspected and the generated
standalone executable refreshed at `title-client/dist/Growtopia.exe`.
Actual OS mouse delivery and original-client runtime comparison remain untested
in this pass. Other in-progress block-damage changes were present in the tested
workspace and excluded from this handle-work commit.
