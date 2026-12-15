---
name: native-parity
description: Match the Rust client's behavior to the original Windows 2.994 Growtopia client by measurement. Runs the real patched client in an isolated world, feeds it scripted inputs, records its state every game update, and replays the same inputs through our code. Use when the user wants exact, 1:1 or native behavior, asks whether something matches the original game, or when changing movement, physics, collision, timing, tile behavior, weather or other gameplay that the original client can demonstrate.
---

# Native parity

Decompiled code says what should happen. The running game says what does. Use both: read the native function to find its branches, record the native client taking each branch, then make our code reproduce the recording.

The reference is 2.994. A match proves 2.994 behavior only. Live 5.62 needs its own captures.

## Commands

Run from the repository root in Bash. State, server build and traces go to `client/validation/parity/<instance>/`, which git ignores.

```bash
parity() { tools/automation/.venv/Scripts/python.exe .claude/skills/native-parity/scripts/parity.py -i my-feature "$@"; }
parity up                                   # own server, own ports, own client, joined to TEST
parity control "pos 1600 770" "cur 8"       # change the world; see the list below
parity record path/to/scenarios.py [name…]  # per-update traces
parity pack client/validation/parity/my-feature/traces/scenarios docs/evidence/<feature>/native.json
parity shot out.png                         # the native window
parity act punch '{"item":18,"x":52,"y":24}'  # also place, plant, select, zoom, camera, buttons…
parity tile 52 24                           # what the native client holds in memory
parity down                                 # stops only this instance's two processes
```

Pick an instance name for your task. Instances do not affect each other, so never reuse another agent's, and never attach to a client you did not start.

Control commands: `pos x y`, `tile x y fg bg flags [extra-hex]`, `cur id` and `base id` (weather), `machine item weather` (punch toggles it; weather -1 only toggles the tile), `give item amount`, `raw hex` (any server packet; net ID ffffffff becomes the player's). `scripts/packets.py` builds movement-parameter and clothing packets.

The world is 100x60 tiles of 32 px, with ground from row 25. The avatar is 20x30 px, spawns at (1600, 770) and reaches 64 px.

## Method

1. **Find the branches.** Decompile the native function and its callers. List every condition: item IDs, tile flags, equipment, state bits, weather. `references/native-map.md` has the known addresses, offsets and Ghidra access. This list is the coverage target.
2. **Write scenarios.** Copy `scenarios/movement.py`. Give each branch one scenario, plus combinations, since stacking order is where bugs hide. Include a plain control case that is expected to match already.
3. **Record and look.** Check in the rows that the branch really ran, for example `wet` is 1. A trace that never entered the branch proves nothing.
4. **Replay.** Start from `templates/native_replay.rs`. It restarts from the native state on every update, so one difference cannot hide later ones. Comparing only end positions would miss most errors.
5. **Explain each difference, then fix it.** Find the native line that causes it before changing Rust. Never add a constant or widen a tolerance only to make the test pass.
6. **Retain.** Commit the packed trace, the scenario file and the decompiled functions under `docs/evidence/<feature>/`, and the replay test. Update the feature's research note with what matched and what was not covered.

For visuals, freeze what you can (position, zoom, weather), `shot` the native window, render the same scene in Rust and compare. A screenshot supports layout claims, not timing or random motion.

For a function other than the avatar update, set these in the scenario module:

* `HOOK`: RVA of a function that runs once per update.
* `SELF`: root that its first argument must equal (`"avatar"`), or `None` for any.
* `FIELDS`: dicts of `name`, `root` (`this`, `app`, `logic`, `avatar`, `world`, `renderer`, `module`), optional pointer `path`, `off`, and `type` (`f32 f64 u8 u16 u32 i32 ptr enc`). `pack` then writes those columns.
* `CALLS`: dicts of `rva`, `name`, `args` count. Logs integer and pointer arguments and the return value. Floats in XMM registers are not captured.

## Frida or a debugger

Frida is not a breakpoint debugger. It runs our code inside the live game when a function is called, without pausing it. Use it first: timing stays real, so traces can be replayed.

Use a real debugger when a trace shows *that* something differs but not *why*: which branch was taken, what an XMM float held mid-function, or what wrote to a field (hardware write breakpoint). Options are the ghidra-mcp `debugger_*` tools, the Cheat Engine MCP, or x64dbg/WinDbg. Windows debugger attach and detach has been verified on the patched build, but none of these tools has been tested with this skill yet.

* Attach only to your own instance's client: `parity status` prints its PID.
* Address = live module base + RVA. The base changes between launches.
* The patched build allows attaching and has its debugger and code checks disabled (`docs/research/debugger-patch.md`). Software and hardware breakpoints are both options.
* A pause distorts frame time and can drop the connection. Never use a trace recorded while stopping at breakpoints as parity evidence. Find the cause, detach, then record again with Frida.

## Traps

* **Storage noise.** Native physics numbers (`enc`) are stored against a random key chosen at launch. 0.3 can read as 0.2998, and about one capped update in forty skips friction. Confirm a suspicious constant in the binary or in a second launch before copying it.
* **Order within an update.** Inputs apply before the function runs. Check whether native gates on the old or the new state.
* **Frame time.** Updates are usually 17 ms but vary from 16 to 18. Replay the recorded `dt`.
* **Short glitches.** The client can send an integrity report (packet subtype 25) while hooked. The private server ignores it. This is one reason the tool is only for the private fixture: never point it at a public server.
* **Fixture is not the game.** The private server's replies are ours. They show how the client reacts, not what the official server sends.
* **First-run screens.** `up` needs a guest profile that is already set up. If none is free, ask the user to complete one.

## Done means

State the number of native updates compared, how many matched, which branches were recorded, and which were not. "Matches the decompiled code" is not parity.
