# Parity formats for 5.63

The native client (`tools/automation-563`), the Rust client (`--control`) and the private server
(`server/`) share these formats, so one scenario can run on both clients.

## Scenario

A Python module with a `SCENARIOS` dict, as in the 2.994 rig
(`.claude/skills/native-parity/scenarios/movement.py`), with one change: **times are update
indexes, not milliseconds**, so both clients get the same input on the same update.

```python
SCENARIOS = {
    "walk_right": dict(
        scene=["tile 60 24 2 0 0"],            # server control lines, after `clear`
        pos=[1600, 770],                        # avatar pixel position before the first update
        inputs=[[5, "right", 1], [65, "right", 0]],
        updates=120,
    ),
}
```

An input is `[update, key, value]`. It is applied just before that update runs (0-based).

| key | value |
|---|---|
| `left`, `right`, `jump` | 1 down, 0 up |
| `select` | item ID |
| `punch` | `[x, y]` tile |
| `place` | `[item, x, y]` |

## Trace

One JSON object per client and scenario.

```json
{"format": 1, "client": "native-5.63", "scenario": "walk_right",
 "columns": ["dt","left","right","jump","pressed","x","y","vx","vy","rx","ry","ground","facing_left"],
 "start": [1600, 770, 0, 0, 0, 0, 1, 0],
 "rows": [[16, 0, 0, 0, 0, 1600, 770, 0, 0, 0, 0, 1, 0]],
 "meta": {}}
```

- One row per game update, taken **after** the update. `start` is the state before the first one
  and leaves out the first five (input) columns.
- `dt` is the game's own frame delta in whole milliseconds. Keys are the state the update used.
  `pressed` is 1 on the first update of a jump press.
- `x`, `y` are the avatar's top-left pixel; `rx`, `ry` the sub-step remainder the game keeps apart
  from the position; `vx`, `vy` the velocity in pixels per second.
- A client may add columns at the end. A value it cannot read is `null`, never a guess.

- The native trace adds these; the replay test starts each update from them:

| Column | Meaning |
|---|---|
| `extra`, `held`, `wet` | extra jump available, jump held, in water |
| `s0`, `s1` | character state masks |
| `gravity`, `accel`, `cap`, `swim` | movement values from the server |
| `slick`, `sticky` | standing on ice, on glue |
| `hurt` | knocked back until landing |
| `jelly`, `jelly_pull` | bounce on jelly and its strength |
| `freeze` | 0 free, 1 frozen (waiting for a door), 2 dead |
| `reload` | seconds until the next punch; jumps to 0.2 when a punch starts |
| `powers`, `drop` | raw bytes `+0x1b0..3` (charged jump, dash) and `+0x1b8..b` (drop jump, ready, fast fall) |

A packed file (`docs/evidence/parity-563`) may name the action and collision type of its items as
`"items": {"ID": [action, collision]}`. Otherwise the replay test reads the installed catalog and
prints the entry to add. Packing again keeps it.

## Another player

A scenario with `packets` (60-byte movement packets as hex, with their milliseconds) plays them on the
puppet while the original client watches. Its trace then has `other`: `columns` and `rows`, one row per
frame. Packed, these become `docs/evidence/parity-563/others/players.json`: per trace `scene`, `pos`,
`packets`, `columns` and `rows`. `elapsed` is the frame time that the pose used, `view_*` the camera
area, `received_at` the arrival of the newest packet.

## Running a scenario on a client

Both clients expose the same pair of calls:

- `script(inputs, updates)`: starts on the next update and returns at once.
- `script_result()`: `{"done": false}` or `{"done": true, "trace": {...}}` without `scenario`.

Rust: control commands `{"cmd":"script","inputs":[...],"updates":N}` and `{"cmd":"script_result"}`.
Native: `gt563_script` and `gt563_script_result`.

## Server control

Off by default. With `--parity-control` the HTTP port also accepts, from loopback only,
`POST /parity/control` with one command per line. The commands run in order on the game thread. The
reply is `{"ok":true}` or `{"ok":false,"line":N,"error":"..."}`; nothing after a bad line runs.

| Line | Effect |
|---|---|
| `world NAME` | World for the following lines. Created from the blank scene if missing. |
| `clear` | Reset to the blank scene: 100x60, ground (item 2) from row 25 down, main door at tile 50,24, no other tiles, drops, locks or weather, no clothing |
| `tile X Y FG BG FLAGS [EXTRAHEX]` | Set one tile |
| `wear [ITEM ...]` | Dress every player in exactly these items, at most one of them an ancestral item or other artifact, with the powers they give. Ends jump powers |
| `jumps FLAGS` | Jump powers: 1 charged jump, 2 double-tap dash, 4 drop jump. Add them up |
| `puppet X Y` | Show a second player, net ID 900000, that `raw` movement packets can move. `clear` removes it |
| `lock X Y ITEM OWNER` | Place a lock that belongs to user ID OWNER. A World Lock (242) closes the whole world to everyone else |
| `door X Y ID [TARGET]` | Name the door or portal on this tile, and let it lead to the door named TARGET |
| `weather ID` | Current weather |
| `pos X Y` | Move every player in the world to a pixel position and end any freeze |
| `give ITEM AMOUNT` | Give an item to every player in the world. A full backpack gets ten more slots |
| `raw HEX` | Send one packet to every player in the world; net ID `ffffffff` becomes theirs |

Clients already in the world must see every change without rejoining. Parity worlds are never saved.
