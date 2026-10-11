# Captured Request Implementation

Implemented on 2026-10-11 in the existing Rust/Bevy client, from the
[user play capture](README.md). This pass adds confirmed request paths and
message retention. It does not implement dialogs, special server rules or
claim native runtime parity.

Follow-up: the next native iteration recovered and implemented a bounded
generic dialog flow. See [dialog research](../dialog-research/README.md) for
the user's screenshot, read-only memory measurements, actual return packets,
fixture tests and remaining UI/behavior limits. The deferred checklist below
records this first pass's scope, not the current dialog implementation status.

## Connected Behavior

| Behavior | Implementation | Evidence |
| --- | --- | --- |
| Self wrench | Select Wrench and click the local actor; type2 `action\|wrench` with `\|netid\|<local-id>` | Capture seq433-523, target1 |
| Tile wrench | Select Wrench and click an in-range tile, including occupied tiles; subtype3 with item32 | Capture seq1328-1358 |
| Friends | Existing friends button sends type2 `action\|friends` | Capture seq735/742 |
| Gem store | Existing currency gem is clickable and sends type2 `action\|store`, `location\|gem` | Capture seq721/728 |
| World Lock / Door Mover | Items242/action3 and1404/action8 can send subtype3 attempts on empty, in-range foreground tiles | Capture seq694/1726 and repeated attempts |
| Message retention | Session queue and displayed history both retain up to 512 lines | Capture seq1480 produced 94 results; 512 is a rewrite limit, not recovered native capacity |
| Binary framing | Movement, tile-action and pickup writers emit 61 bytes with a deterministic zero trailer | Native messages have a 60-byte frame plus one ignored/unwritten byte |

The source stores selected items and quantities exactly as before. Requests do
not consume inventory, create special tiles, move the door or manufacture a
dialog locally. Other unknown special actions remain gated. Successful incoming
lock/door state still needs its own checked handlers; an unsupported update is
not silently treated as ordinary placement.

Self targeting uses the current local collider in world coordinates after the
existing camera inverse and HUD exclusion tests. This makes the confirmed
request reachable without inventing a new dialog/layout. Exact native hit-area
geometry, repeat cadence, modifier behavior and other-player targeting remain
unverified. Self and tile requests retain the existing 200ms interaction cooldown
and frozen/dead/world/inventory gates. Tile wrenching bypasses placement's
occupied-cell gate and does not emit punch/build movement flags.

World Lock and Door Mover retain ordinary range and empty-cell checks in this
slice. Their full native eligibility and specialized state transitions are
pending. Other lock IDs are not automatically enabled solely by action category.

The friends/gem requests have no new response UI. The supplied server logs
`UNEXPECTED` for self wrench, friends and store, and rejects tile wrench/World
Lock/Door Mover as special gameplay. A queued request therefore does not mean
that a usable menu or item operation now works.

Console history is retained but older lines still need native-matched scrolling
UI. This pass fixes loss of a 94-message burst in the model, not access to every
line through the current viewport.

## Verification

- Full Rust suite: 113 tests passed, including existing movement, networking,
  assets, rendering, inventory, tile interactions and saves.
- Focused request checks cover self targeting, cooldown, frozen/dead/selector
  gates, occupied tile wrenching, no added hand flags and no local inventory or
  scene prediction. Special-item frames compare the first 60 bytes directly with
  native seq694 and1726. Seq694's surplus byte was 0x60; Rust intentionally emits 0
  instead of reproducing uninitialized allocation contents.
- HUD art tests confirm hit regions for the existing friends and currency-gem
  controls. Layout/assets remain the existing reconstruction.
- `scripts/message-routes-smoke.ps1` ran an isolated logging listener and the
  real Rust ENet client. The ordinary damage/break/move/pickup/place/chat loop
  passed, followed by self/tile wrench, friends, gem store, World Lock and Door
  Mover sends. Server capture verified exact text envelopes and 61-byte binary
  frames; expected fixture rejection/ignored-action diagnostics were present.
- Raw verification output is local under
  `title-client/validation/message-routes-f5a61ed4f08743b688b59aae3f7b8d9b/`.
  Original server data/assets and other listeners were preserved; the owned
  validation listener was stopped cleanly.
- Release packaging succeeded; `dist/growtopia-rs.exe` matches the freshly
  compiled release binary (SHA-256
  `9cb8e4dc74fb3269519889e7de5cdf2b9ad76bdea8b80b1bb88782ee1229be3c`).

Run from the workspace root after building the client and capture listener:

```powershell
cargo test --locked --manifest-path title-client/Cargo.toml
cargo build --locked --manifest-path title-client/Cargo.toml
.\title-client\scripts\message-routes-smoke.ps1
.\title-client\package.ps1
```

The smoke helper requires a fresh isolated TEST fixture and changes only that
fixture's in-memory world/inventory. It checks that requests reach the server,
not that the native reference UI accepts the resulting flow.

## Next Native Investigation

Per the user's request, UI recovery and native memory/decompilation comparison
are deferred to the next iteration. Ask the user to open only
`patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe`, log in as a guest,
enter TEST, and supply screenshots of **Drop, Trash and Info** dialogs with a
known selected item and quantity. The current supplied fixture ignores these
requests, so first provide recovered, narrowly scoped fixture replies if they
are required to make the native dialogs appear. Do not ask the user to wait for
a dialog that this server never sends.

Use the existing Ghidra project with explicit program identity to recover
`OnDialogRequest`, dialog creation/records, submit/cancel callbacks and quantity
rules. Verify the patched process PID, executable/module and live image base,
then use read-only ASLR-aware probes for GUI geometry, selected item/quantity,
control values and dialog state. Record raw evidence, offsets, timestamps and
source-to-Windows mappings. Match screenshots with state, not appearance alone.

Then capture actual open/confirm/cancel traffic and implement the shared dialog
model, rendering/input, submissions and authoritative inventory/object replies.
Do not invent `dialog_return` field names from this session: none was captured.

Air Vent collision3, successful lock/door changes, remote wrench/punch,
subtypes18/24/25, complete login identity and console scrolling also remain in
the research queue. Collision3 depends on permission/access and tile flags in
the earlier Windows evidence; treating it unconditionally as solid/empty would
not be a recovered fix.
