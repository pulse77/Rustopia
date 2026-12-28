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
| `clear` | Reset to the blank scene: 100x60, ground (item 2) from row 25 down, main door at tile 50,24, no other tiles, drops, locks or weather |
| `tile X Y FG BG FLAGS [EXTRAHEX]` | Set one tile |
| `weather ID` | Current weather |
| `pos X Y` | Move every player in the world to a pixel position |
| `give ITEM AMOUNT` | Give an item to every player in the world |
| `raw HEX` | Send one packet to every player in the world; net ID `ffffffff` becomes theirs |

Clients already in the world must see every change without rejoining. Parity worlds are never saved.
