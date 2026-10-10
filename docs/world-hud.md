# In-world inventory and pause menu

The HUD now follows the user's two reference screenshots at a 1536x1152 client
viewport (excluding Windows title-bar chrome). It replaces the small inventory
strip and Back button in the existing Rust world renderer.

The layout includes the console and its handle, right-hand menu/chat/social
artwork, red currency gem, four-slot quickbar, sixteen visible capacity slots
for the supplied fixture, yellow selection corners, and TRASH/STORE/DROP/INFO
column. Inventory capacity controls the blank slots; larger bags are paginated.
Opening the hamburger menu folds the panels and dims the world under Exit
World, Respawn, Options, Get GrowID (pink text), Back, and Current World.

The menu and panel hit regions block world edits. Escape opens/closes the world
menu; the inventory/console handles toggle on a short click and drag to resize
the visible panels. The camera and cursor
inverse use the same current panel positions. Options opens the existing
settings screen while preserving the connection, and Back returns to the world.
Modal messages are rendered after the world pass and do not disconnect a loaded
world when dismissed.

## Assets and Windows evidence

Original assets remain external and unchanged. `world_hud.rs` loads no generated
or substituted icons:

| Element | Original asset / evidence |
|---|---|
| Slot borders | `game/gui_itembox.rttex`, 40x40 frames; occupied frame0, blank frame7 |
| Yellow selection | `game/inv_select.rttex`, 44x44 frame0 |
| Panels | `game/gui_box.rttex`, `game/gui_box_white.rttex` |
| Inventory/console handles | `interface/handle_down.rttex`, `handle_up.rttex`, `handle_horizontal.rttex` |
| Right-hand buttons | `interface/large/menu_button.rttex`, `chat_button.rttex`, `friend_button.rttex` |
| Red currency gem | Inspected `game/tiles_page1.rttex`, column24/row1; the item112 database icon is yellow |
| Typography | Existing original Century Gothic bitmap fonts |

Ghidra project identity was rechecked as `GrowtopiaReversal-v2.994`; Windows
decompilation explicitly targeted `Growtopia.exe`. Raw results for
`140234710` (slot asset setup), `14021df00` (pause callbacks), and `1401ff7ac`
(inventory callbacks) are retained in
`world-hud-research/windows-callbacks.json`.

Recovered request forms: type2 `action|respawn\n`, `action|growid\n`,
`action|store\nlocation|bottommenu\n`,
`action|drop\n|itemID|N\n`, `action|trash\n|itemID|N\n`, and
`action|info\n|itemID|N\n|count|Q\n`. Requests do not remove local items.
Exit World reuses the implemented quit-to-exit flow. This does not establish
that the limited supplied server implements the requested dialogs or respawn.

## Validation and limits

61 current workspace tests passed, including modal hit isolation, camera
targeting, native request forms, preservation of item counts, and original-asset
captures. Inspected reference-sized outputs are retained locally in
`title-client/validation/hud-reference/inventory-v2.png` and `menu-v2.png`.
The release `network-smoke.ps1 -WindowSmoke` also passed menu opening,
inventory toggling, Options return without disconnect, walking, block
interaction, exit and rejoin. Logs are in
`title-client/validation/network-7f91ffd389904ab2afad13f136315c9d/`.
The standalone build was refreshed at `title-client/dist/Growtopia.exe` and
its SHA256 matches the tested release:
`774b9f898d97afdf43b38759291613b8406399c5c723af68f10140167531e729`.

These captures use a synthetic TEST map and original artwork, not a recording
of the original client. The reference screenshots establish appearance; static
Windows analysis establishes the listed assets/callbacks.

Layout positions, transparency, panel shading, instantaneous folding, and
quickbar recent-item assignment are screenshot-calibrated reconstruction
choices. The HUD panel sampler avoids stretching the original artwork's
bottom/right border into the center. The world background, tile autotiling,
avatar render and physics retain their independently documented limitations.

Handle dragging is implemented with Windows static provenance and bounded
layout choices; see [panel gesture recovery](world-hud-research/panel-drag.md).
Native click transition animations and quickbar-only click targets remain pending.

Server-driven inventory/store/GrowID dialogs, social windows,
console scrolling, complete equipment slot
color rules, and an authoritative gem balance remain pending. The gem counter
still displays zero. Chat sending and slash commands are implemented; see
[chat coverage](chat-implementation.md). Unsupported social controls show a dismissible
message; item/menu requests wait for server behavior rather than inventing
local results. No native runtime parity is claimed.
