# Automation of Windows 5.63

A stdio MCP server that starts the installed 5.63 client with a Frida agent and drives its
menus and player. How it works: [menus](../../docs/research/5.63-menu-ui.md),
[player](../../docs/research/5.63-player-control.md),
[inventory scrolling](../../docs/research/inventory-scroll-5.63.md) (`scroll.js`, called from scripts only). To compare it with the Rust client, use
[parity-563](../parity-563/README.md).

Run it with the environment in `tools/automation`:

```powershell
tools\automation\.venv\Scripts\python.exe tools\automation-563\server.py
```

## Tools

| Tool | Use |
|---|---|
| `gt563_launch(port=17246)` | Start the client against `127.0.0.1` |
| `gt563_menu` | List RmlUi buttons: title and popups |
| `gt563_screen` | List entities: Options, About, connection and other older screens |
| `gt563_press_button(name)` | Press by visible label, id, action or entity name, in either UI |
| `gt563_press(path, entity_id)` | Press one exact entity, including text fields |
| `gt563_type(text, erase, enter)` | Type into the focused field, after `erase` backspaces |
| `gt563_player` | Position, speed, physics state, selected item |
| `gt563_script(inputs, updates)`, `gt563_script_result` | Walk, jump, select, punch and place on exact game updates, and record every update |
| `gt563_menu_events` | Action names the game is listening for |
| `gt563_screenshot`, `gt563_status` | Window capture; frame count and blocked connections |
| `gt563_close` | Close the client and restore `save.dat` |

## Behaviour to know about

- The game allows one client at a time. `gt563_launch` refuses to start if one is open and
  never closes a client it did not start.
- The agent blocks every connection and name lookup outside loopback inside the game process.
  WebView2 login pages run in a separate process and are not covered.
- Each launch saves a timestamped copy of `save.dat` in
  `%LOCALAPPDATA%\GrowtopiaRewrite\automation-563`. `gt563_close` restores it.
- Addresses match one build only; launch checks the EXE hash.
- Play Online also needs the private server and the mock login page.
- A visible label wins over an internal name, and an RmlUi button under a popup is ignored.
- "covered or off screen" usually means a dialog is open: list `gt563_screen` and press Continue.
- Enter does not send chat, and older screens show black areas. See the open issues in the
  document above.

## Example: enter a world

1. `gt563_launch()`, then `gt563_press_button("Play Online")`.
2. When `gt563_screen(contains="WorldSelectMenu")` lists entries, `gt563_press_button("Continue")`.
3. `gt563_press("root/GUI/OldUIScreenEntity/WorldSelectMenu/name_input_box")`, then
   `gt563_type("TEST", erase=5)` to replace the prefilled `START`.
4. `gt563_press_button("Enter World")`.

Confirmed live on 2026-12-28: title, Options, About, Personal Settings, Quit popup (Cancel and Quit),
login, world selection and Back, entering `TEST` and `START`, the pause menu and its Options, typing
in chat, screenshots, save restore, walking, jumping, selecting, punching and placing. Not covered:
wrench, doors, drops, inventory panel clicks and mouse movement.
