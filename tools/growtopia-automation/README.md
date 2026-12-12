# Native automation on Windows 2.994

The local stdio MCP uses the patched executable and the loopback capture server.
Open the trusted repository root. The project configuration starts the server with
uv and Python 3.14. Reload the MCP server after source updates. Starting the server
does not start a game.

## Native actions

* gt_walk_to(x, auto_jump=True, timeout_ms=1400) targets avatar pixel X.
  It samples movement each frame, releases early for coasting and tries
  up to two jumps if blocked. Check reached and settled_x after each leg.
  The 100–1700 ms budget bounds each leg. There is no global route planner.
* gt_select_item(item_id) uses the inventory selection callbacks. Check
  gt_get_stacks().selected. gt_drop_item(item_id, amount=1) submits a
  fixed /drop command through the native transport of the local capture
  fixture. It rejects equipped items and permanent tools. The server may
  return the stack immediately through automatic pickup.
* gt_place(item_id,x,y), gt_plant(seed_id,x,y) and gt_punch(x,y) each
  request a single native interaction. Coordinates are tile indices.
  Check verified for a matching fixture update, placed for observed
  placement, and layer_changed for a break. A damage update can leave
  the layer intact. Inspect the tile before any retry. Only ordinary
  supported block types and seeds above ground are covered.
* In Options, use gt_list_controls() and pass the Slider entity ID
  (progress and label) to gt_set_slider(control_id,value) in [0,1].
  gt_set_checkbox(control_id,checked) takes a check_ button ID and a
  boolean. Both resample the control. Reacquire IDs after menu changes.

## Using the tools

For the TEST smoke run, choose a previously used private profile from
gt_list_profiles() and call gt_test_world_chat(profile_id="..."). The tool
launches or resumes that profile. From title, gt_guest_connect() starts native
discovery when the saved profile has completed setup, contains a guest name
and has GrowID unchecked. Both discovery hosts must resolve only to loopback
and the capture process must own both listeners. First-run and account forms
return control to the user. After manual setup, repeat the call. It joins TEST and
submits hello world. A per-process marker prevents duplicate attempts by this
workflow. Check the fixture log before retrying an uncertain submission.
Direct gt_chat calls are independent. Omit the profile when continuing on the
selected instance. A new profile has its own first-run state.

1. Use gt_list_instances() to discover PIDs. gt_launch() starts a new client
   if nothing is selected. gt_launch(new_instance=true) always adds and selects
   a fresh client. gt_select_instance(pid) switches subsequent actions in this
   server session. Check gt_status() before acting. A failed selection clears
   the target. gt_recover_session(pid) can reclaim a surviving automation game
   when its original server has exited. Per-PID markers in .venv include process
   creation times. External clients remain protected.
2. Use gt_screen for the current menu and button names. gt_ui_tree gives entity
   names, zero-based parent indices (-1 at root) and component names. A Button2D
   can be instantiated while hidden. gt_list_buttons() returns each path,
   disabled flag, callback presence and instance-specific ID. gt_press_button
   prioritizes mapped actions and falls back to unique navigation controls.
   gt_activate_button(button_id) rechecks the live control before invoking
   its signal or a mapped native handler. gt_list_controls() adds local
   geometry, label text where available, drag handles, sliders, and input
   metadata. Use gt_set_text(control_id, value) on an editable world name
   or empty chat draft. It does not submit. Clear a draft with an empty
   string before using gt_chat. IDs may change after any transition.
   Reinspect the screen afterwards. Do not invoke unknown,
   destructive, transactional or consent actions. Online and Options belong to title, Start to selector,
   CHAT and MENU to world, Quit and Back to pause. Quit only leaves the world.
   Fresh profiles can show LegalMenu after Play. The user handles legal, age
   and authentication screens. No tool enters credentials.
3. With the private listener on 127.0.0.1 UDP 17091 and guest connected, call
   gt_enter_world("TEST"). gt_get_player, gt_get_inventory, gt_get_objects and
   gt_record_state sample live memory. gt_get_inventory gives GUI layout.
   gt_get_stacks returns amounts and selection. gt_get_tile(x,y) returns
   foreground, background and flags. gt_get_camera reads zoom. Use
   gt_inventory_panel and gt_toggle_inventory to observe and animate the panel.
4. Use gt_jump(), gt_move("left", 150), gt_zoom(1), gt_pause() and gt_back().
   Check measured results. The controller may legitimately reject a jump or
   encounter an obstacle. gt_exit_world waits for the server-driven selector.
5. gt_chat("hello world") opens chat as necessary and uses the game's own
   submit handler. It rejects commands and occupied drafts. Check received and
   echo_queued separately. Do not repeat a submission on a timeout. The receipt
   reader requires a recent TEST join in the last 4 MB of the matching fixture log.

New launches use separate work and profile directories under
%LOCALAPPDATA%/GrowtopiaRewrite/instances/<id>. Each copy uses about 110 MiB.
The profile redirect stays active in that process until it exits. Local profile
data persists on disk. The listener and world are shared between players.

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
