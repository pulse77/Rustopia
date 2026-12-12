# Growtopia native automation

Windows x64, Python 3.14, local MCP over stdio. Open the trusted project at the
repository root. The project entry in [.codex/config.toml](../../.codex/config.toml)
starts the tool server on demand through uv. Starting the server never starts a game.

Run the tests from the repository root with

~~~powershell
uv run --directory tools/growtopia-automation --locked --python 3.14 -m unittest -v
~~~

## Ownership and use

1. Call `gt_status`. Any existing reference is protected. This server never adopts
   an existing process, including a client left by a previous server session.
2. When no reference is running, use `gt_launch` with the controlled private fixture.
   This launches only the path and SHA-256 pinned in client.py. It requests a
   non-activating window. The game can still activate itself and uses its ordinary
   Windows profile. The patch permits duplicate processes, but the save folder
   is shared through SHGetFolderPathA. See [save evidence](../../docs/title-save.md).
   No parallel launch under that profile. The server never closes another game.
3. Inspect `gt_screenshot` before actions. Use client pixels and the PNG dimensions
   with gt_click or gt_title_button (play or options). The title helper uses the
   settled button geometry from title-client/src/render.rs, Windows 140208aa4.
   Confirm the menu visually. It does not recognize the screen. Leave authentication
   to the user. Never publish screenshots containing account information.
4. Use gt_wait_for_state with world_loaded, then gt_get_player, gt_get_inventory
   and gt_get_objects. A loaded map can have an overlay. Inventory records describe
   GUI layout, not owned stack counts. gt_record_state takes timed player samples.
5. gt_move, gt_jump, gt_zoom and gt_back post messages directly to the owned
   window. No cursor movement or global keystrokes. A posted message only confirms
   queuing. Inspect the next frame or position before issuing another action.

## Evidence and limits

Each target lookup verifies the child is alive, selects its unique visible
Growtopia window, checks its main module path and file hash, and resolves the
current module base. Reads use query and VM-read access only. There are no
arbitrary memory tools. Snapshots are asynchronous and may span multiple ticks.

- [Player probe](../../docs/door-collision-research/read-native-collision.py)
  supplies GameApp RVA 0x40a730, game +0xb10, world +0x128, avatar +0x180,
  position +8 and grounded +0x184. The tile vector must match dimensions and stride 0x80.
- [Inventory probe](../../docs/item-selection-popup/read-native-inventory-geometry.py)
  supplies GUI RVA 0x40b3b0, position +0xd8 and the 12-byte records at +0xe0/+0xe8.
- [Object probe](../../docs/dropped-item-animation/evidence/read-native-items.py)
  supplies the map at world +0x48 and sentinel/count at +0x58/+0x60.
  Both collections are capped at 4096 entries.

Validation on 2026-12-12 covered the configured MCP handshake, 14 advertised
tools, rejection of unowned input, a hidden Win32 test window receiving mouse
and keyboard messages and returning a checked PNG, and synthetic memory records.
No new live game memory reads or game input were used for these tests.
Native OpenGL capture, background message handling and actual state transitions
still require a dedicated run. Blank frames fail explicitly. No guest login,
world-name entry, chat, inventory mutation or respawn workflow is implemented.

## Licenses

Source uses the [project MIT license](../../title-client/LICENSE). Resolved versions
are pinned in uv.lock. Installed Windows package metadata lists the following.

- MIT — annotated-types, anyio, attrs, h11, httpx-sse, jsonschema,
  jsonschema-specifications, mcp, pydantic, pydantic-core, pydantic-settings,
  PyJWT, referencing, rpds-py, typing-inspection
- BSD-3-Clause — click, httpcore, httpx, idna, psutil, pycparser, python-dotenv,
  sse-starlette, starlette, uvicorn
- Apache-2.0 — python-multipart
- Apache-2.0 OR BSD-3-Clause — cryptography
- MIT-0 — cffi
- MIT-CMU — Pillow
- MPL-2.0 — certifi
- PSF — pywin32
- PSF-2.0 — typing-extensions
