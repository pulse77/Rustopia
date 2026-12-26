# Lua scripts

The F1 menu's **Lua** tab runs [Luau](https://luau.org) scripts that control the client.

## The editor

"Edit", "New script" and "Editor" in the Lua tab open a code editor over the game. It lists the
scripts folder, highlights Luau, and shows the open script's log lines under the code.

- **Save** is Ctrl+S. As with any change on disk, a running script restarts.
- **Run** is Ctrl+Enter; it saves first.
- **Revert** drops unsaved changes. Opening another script asks what to do with them, and
  closing the editor or the menu keeps them until the client exits.
- A file changed outside the editor is reloaded, unless you have unsaved changes: then it asks.

While the editor has the keyboard or the pointer, the game and the menu get neither, apart
from F1 to F12. It has no autocomplete, find or tabs.

## Writing and running scripts

Scripts are plain `.luau` or `.lua` files in `%LOCALAPPDATA%\GrowtopiaRewrite\scripts`.

1. Press **New script** and name it, or copy a file into the folder (**Open folder** shows
   it on Windows). Share a script by sharing its file.
2. Press **Edit** to open it in the editor. On Windows, **Open externally** there hands it to
   your own program.
3. Press **Run**, or save it elsewhere: a running script restarts on its own.

**Auto** starts a script together with the client. The **Console** runs one line and keeps
its variables, so `x = 5` and then `x * 2` prints 10. Errors show in the log in red.

For autocomplete in VS Code, install the *Luau Language Server* extension and add
`growtopia.d.luau` from the scripts folder to its definition files.

```lua
world.join("TEST")
local x, y = player.tile()
player.walk_to(x + 5, y)
chat.send("done")
```

## Servers

Scripts act on whatever server the client is connected to, live or private. A refused
action returns `nil` with the reason, as shown under Results below.

## Results

Actions return `true` (or whether something was sent). Otherwise they return `nil` or
`false`, and usually a reason:

```lua
local ok, reason = player.walk_to(10, 20)
if not ok then print(reason) end
```

Tiles count from 0,0 in the top left corner. `false` from `world.punch`, `world.place` or
`chat.send` often means "too soon": try again after a `wait()`.

## What scripts can do

`growtopia.d.luau` ([source](src/mod_menu/lua/growtopia.d.luau)) describes every function.

| Table | Actions | Reads |
| --- | --- | --- |
| `player` | `move` `jump` `stop` `walk_to` `fly_to` `cancel_route` `teleport` `respawn` `set_skin` | `get` `position` `tile` `is_dead` `gems` `level` |
| `world` | `join` `leave` `punch` `wrench` `place` `use` `activate` `break_block` `collect` | `info` `tile` `tiles` `find` `ready_trees` `objects` `can_edit` |
| `players` | `wrench` | `list` `get` |
| `inventory` | `select` `drop` `trash` `favourite` | `items` `count` `selected` |
| `chat` | `send` | `history` |
| `dialog` | `set` `check` `click` `submit` `close` | `current` `wait` |
| `trade` | `start` `offer` `remove` `accept` `lock` `cancel` | `state` |
| `net` | `send_text` `send_raw` `send_packet` `inject` | `status` |
| `mods` | `set` `set_value` `farm_area` `farm_cycle` `clear_farm` `add_waypoint` `remove_waypoint` `recorder` | `get` `farm_status` `waypoints` |
| `items` | | `get` `find` |
| `script` | | `log` `error` `wait` `wait_for` `spawn` `on` `storage` |

- `wait(seconds)` pauses one task while the game goes on. `script.spawn(f)` starts another.
- `script.storage.set(key, value)` and `.get(key, default)` keep values between runs, in
  `scripts/data/<file>.json`.
- `require("name")` loads `name.luau` from the scripts folder.
- `script.on(event, f)` returns a function that stops listening.

| Event | Arguments |
| --- | --- |
| `update` | seconds since the last frame |
| `chat` | the console line |
| `callback` | name, arguments, net ID of a server call |
| `packet_in`, `packet_out` | `{text, movement, size, type, subtype}` |
| `tile_changed` | `{x, y, fg, bg, flags, old_fg, old_bg, old_flags}` |
| `player_join`, `player_leave` | the player; `{net_id, name}` |
| `dialog` | the open dialog, or nil when it closes |
| `world_enter`, `world_leave` | the world name |
| `key` | the key name |

## Examples

A new scripts folder gets these ([source](src/mod_menu/lua/examples)):

| File | Does |
| --- | --- |
| `example_walk` | Walks ten tiles right and back |
| `example_break_area` | Breaks the blocks beside the player |
| `example_place_and_break` | Places and breaks the selected block ten times |
| `example_harvest` | Harvests every ready tree |
| `example_farm_cycle` | Farms the selected block around the player with the full cycle |
| `example_collect_drops` | Walks to every dropped item |
| `example_auto_reply` | Answers `!ping`, counting the answers in storage |
| `example_count_blocks` | Lists the most common blocks (any server) |
| `example_chat_log` | Logs chat and players (any server) |
| `example_packet_log` | Logs packets (any server) |

## Farming

`mods.farm_cycle(x1, y1, x2, y2, item, keep_seeds)` sets up the full cycle in an area and
`mods.set("AutoFarm", true)` starts it. The client then harvests, collects, places, breaks and
replants by itself, also while the script waits. `mods.farm_status()` tells what it is doing or
waiting for, and the totals. See [README.md](README.md#admin-menu-mod-menu) for its rules.

```lua
local x, y = player.tile()
mods.farm_cycle(x - 5, y, x + 5, y, items.find("Dirt")[1].id, 10)
mods.set("AutoFarm", true)
```

## Limits

- Each script has 64 MB of memory and may run 50 ms per frame, so a long loop needs
  `wait()`. A script that goes over stops with an error.
- Scripts have no access to other files, programs or the web.
- Stop, or an error, releases held keys, cancels the route and restores the toggles and
  sliders the script changed. A script that ends by itself leaves them as they are.

## Not supported

- Signing in, reading or filling password fields, and the Password Door guesser. Packets
  that may carry credentials are not shown to scripts.
- Blocking or changing packets. Scripts can only watch, send and inject them.
- Drawing on the screen or adding buttons to the menu.
- Mouse input, playing sounds, and moving the camera other than through `mods`.
- The store, friends list and other menus as functions of their own. Many open as dialogs,
  which `dialog` can read and use, or can be reached with `net.send_text`.
- Editing scripts inside the game.
- iPhone builds.
