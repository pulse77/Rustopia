# Native input and movement validation follow-up

Status, 2026-10-10: **stopped for debugger failure at the user's request**. No held-input walking/jump trajectory has been recorded. This continues the [avatar parity research](../avatar-parity-research/README.md); it does not implement gameplay.

Later user direction on 2026-10-10: skip this direct-measurement stage and implement now. Direct measurements/recordings can be performed on a later date. Do not request backend repairs or manual recordings as a prerequisite for the authorized implementation.

## New Windows static input findings

The live project/target was confirmed as `GrowtopiaReversal-v2.994`, `Growtopia.exe`, Windows x86-64, image base `140000000`. Read-only HTTP tools were selected from the connected bridge's advertised schema. Raw requests and responses are retained under [evidence](evidence/).

- `1401faf78` creates InputMenu/ArcadeInput, installs directional bindings and forwards its output into the BaseApp arcade signal. `14000fdf4` registers ArcadeInput handlers on BaseApp signals and AddKeyBinding/SetOutputEntity callbacks.
- `1401fc3ac` adds A (`0x41`) -> arcade left `0x7a126`, D (`0x44`) -> right `0x7a127`, W (`0x57`) -> jump `0x7a158`, and S (`0x53`) -> down `0x7a125`. These are Windows binding arguments, not observed event delivery.
- `1401fc524` maps Space (`0x20`) to jump `0x7a158` or punch `0x7a12e`, depending on `140007790`'s `useSpacebarForPunch` setting path. The recovered controller constructor `140254a5c` listens for changes to that option. Thus Space is unsuitable as an unconditional jump acceptance probe.
- `1401aa5a8` suppresses controller input when GenericDialog, StoreContainer, HelpMenuContainer, UbiclubMenuContainer or CommunityHubContainer is present. Avatar `+1bdc` is another independent gate.
- `140254c28` consumes the arcade ID/state and updates direction timestamps or held/pending jump. The remaining OS translation, signal scheduling, short press/release behavior and focus semantics are still unresolved.

Primary provenance: `input-core.json`, `input-bindings.json`, `chatkey-handler.json`, `arcade-signals.json`, and `target.json`. Android name search was only a discovery attempt; no Android layout was transferred.

## Actual runtime attempt and blocker

The restored debugger backend on loopback8099 reported detached successfully. A copied listener and the prescribed patched reference executable were launched, with one reference process. The fuller transformed item fixture reused the previous research setup; its item values remain unverified for authentic2.994 mechanics.

TEST and the local actor rendered. Debugger attachment to owned PID17288 returned stopped, enumerated the correct executable at runtime base `0x7FF652920000`, and returned x64 register names. Its display name incorrectly selected `SecureEngineSDK64` from the module list; PID, executable module and launched path established target identity. The executable was explicitly mapped from Ghidra base `0x140000000` to its measured runtime base. No ScyllaHide installation/injection was performed; the generic backend warning referred to another game and was not evidence of a Growtopia check.

After `debugger_continue` returned `running`, read-only polling found native tick fixed at93325 throughout a one-second recording; the window was not responding. A one-shot controller-entry breakpoint was installed and a brief D input was attempted, but no hit was observed. This cannot establish whether D was delivered to an advancing game. The test breakpoint was removed and the debugger detached. A further one-second recording then showed tick93835 ->94838 and the window responding again. This isolates a debugger-associated execution problem; its root cause has not been established.

See [blocker record](evidence/debugger-blocker.json), [attached baseline](evidence/baseline.jsonl), [after detach](evidence/after-detach.jsonl), and [module mapping](evidence/module-mapping.json). Polling is asynchronous and did not measure instruction-level ordering. The backend trace helper inspected during preparation also assumes ESP/four-byte stack slots in its automatic function-argument reader; it should not be used to claim x64 argument traces until that path is supported and verified. No automatic function trace was started.

The run was stopped immediately when the execution problem became clear, per the user's instruction to stop and report MCP failures. Cleanup detached the debugger, stopped only the owned game/listener processes and restored the local save/patched items backup. [Preservation verification](evidence/preservation.json) reports2,300 supplied files unchanged. The user's debugger service remains running and detached. No reference client or listener remains from this attempt.

## Next action after backend repair/restart

First attach/continue a single patched reference and prove that native tick advances and the window remains responsive. Then prepare a game-focused read-only recording, ask the user to hold D/release and W/release, and correlate physical key state with controller timestamps, velocity, position, collision remainder, supported state and camera. The user has already agreed to provide held-key inputs; do not ask for that authorization again. Capture function-boundary state through correctly supported x64 debugger operations separately from unpaused trajectory timing.

The [recording helper](evidence/record_movement.py) streams samples to an ignored session directory and only reads selected physical keys while the reference is foreground. It never injects input. Physical OS key state alone is not proof of arcade delivery. Use the existing session helper's `prepare --full-items` option for the larger transformed fixture, followed by cleanup after owned processes stop. No source reconstruction should fill these validation gaps with guessed behavior.
