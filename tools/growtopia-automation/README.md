# Native automation on Windows 2.994

The local stdio MCP uses the patched executable and the loopback capture server.
Open the trusted repository root. The project configuration starts the server with
uv and Python 3.14. Reload the MCP server after source updates. Starting the server
does not start a game.

## Using the tools

1. Check gt_status. Use gt_launch for a fresh session. The tool refuses to launch
   while another reference game is running. A server restart can reclaim its last
   child through gt_recover_session if the previous owner has exited. A project-local
   marker in .venv records both PIDs and creation times. An existing external game
   is never selected by title alone.
2. Use gt_screen for the current menu and button names. gt_ui_tree gives entity
   names, zero-based parent indices (-1 at root) and component names. A Button2D
   can be instantiated while hidden. gt_press_button accepts only mapped actions
   in the matching screen. Online and Options belong to title, Start to selector,
   CHAT and MENU to world, Quit and Back to pause. Quit only leaves the world.
   The user handles authentication dialogs. No tool enters credentials.
3. With the private listener on 127.0.0.1 UDP 17091 and guest connected, call
   gt_enter_world("TEST"). gt_get_player, gt_get_inventory, gt_get_objects and
   gt_record_state sample live memory. Inventory gives GUI layout, not quantities.
4. Use gt_jump(), gt_move("left", 150), gt_zoom(1), gt_pause() and gt_back().
   Check measured results. The controller may legitimately reject a jump or
   encounter an obstacle. gt_exit_world waits for the server-driven selector.
5. gt_chat("hello world") opens chat as necessary and uses the game's own
   submit handler. It rejects commands and occupied drafts. Check received and
   echo_queued separately. Do not repeat a submission on a timeout. The receipt
   reader requires a recent TEST join in the last 4 MB of the matching fixture log.

No action depends on screenshots, OCR, mouse coordinates, or keyboard messages.
gt_screenshot remains an optional visual diagnostic. The old coordinate gt_click
was removed. gt_title_button no longer needs dimensions.

The instrumentation is pinned to the verified debug build and runs on the window
thread at frame presentation. The game must continue rendering. A stall during a
hold can leave release unconfirmed. Each call detaches its instrumentation. There
is no general-purpose script, address or arbitrary callback argument in the MCP.
See [research, live observations and limits](../../docs/native-automation/README.md).

Run the isolated checks from the repository root with

~~~powershell
uv run --directory tools/growtopia-automation --locked --python 3.14 -m unittest -v
~~~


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
- wxWindows Library Licence 3.1 — frida (development instrumentation)
- MIT — windows-capture (screenshot only)
- Apache 2.0 — opencv-python (transitive capture dependency)
- BSD-3-Clause AND 0BSD AND MIT AND Zlib AND CC0-1.0 — numpy (transitive)
