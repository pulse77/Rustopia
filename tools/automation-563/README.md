# Menu automation on Windows 5.63

A stdio MCP server that starts the installed 5.63 client with a Frida agent and drives its menus.
How the menus work: [5.63-menu-ui.md](../../docs/research/5.63-menu-ui.md).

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
| `gt563_press(path, entity_id)` | Press one exact entity |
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
- With a popup open, a label shared with the screen below is refused as ambiguous. Use the
  action name from `gt563_menu`, for example `dialog.OnButton1` (not yet tested live).
- Options and the connection screen show black areas under the agent. See the open issues
  in the document above.

Confirmed live on 2026-12-28: Options, About, Personal Settings, Back, Play Online, Cancel, opening
the Quit popup, screenshots, save restore. Worlds, movement, inventory and chat are not covered.
