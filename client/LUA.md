# Lua scripts

The F1 menu's **Lua** tab runs [Luau](https://luau.org) scripts that control the client.

## Writing and running scripts

Scripts are plain `.luau` or `.lua` files in `%LOCALAPPDATA%\GrowtopiaRewrite\scripts`.

1. Press **New script**, or copy a file into the folder (**Open folder** shows it). Share
   a script by sharing its file.
2. Press **Edit**. The script opens in the program Windows uses for that file type.
3. Save it there. A running script restarts on its own; otherwise press **Run**.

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

## Private servers only

Anything that acts works only while connected to a loopback or LAN address outside Live
mode. Elsewhere it returns `nil, "private server only"`. Reads and events work anywhere. A
private server on a public address counts as public.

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
| `mods` | `set` `set_value` `farm_area` `clear_farm` `add_waypoint` `remove_waypoint` `recorder` | `get` `waypoints` |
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
| `example_collect_drops` | Walks to every dropped item |
| `example_auto_reply` | Answers `!ping`, counting the answers in storage |
| `example_count_blocks` | Lists the most common blocks (any server) |
| `example_chat_log` | Logs chat and players (any server) |
| `example_packet_log` | Logs packets (any server) |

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
