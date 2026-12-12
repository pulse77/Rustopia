# Windows 2.994 native automation, 2026-12-12

## Sources and method

REA opened the supplied Growtopia v2-994/Growtopia.exe and returned the recursive
entity lookup dossier. [Retained projection](evidence/rea-entity-lookup.json)
includes its SHA-256 and evidence ID. The live Ghidra bridge reported project
GrowtopiaReversal-v2.994 with /WindowsGame/Growtopia v2-994/Growtopia.exe at
0x140000000. All bridge requests selected Growtopia.exe explicitly. Eight
NativeAutomation2994 bookmarks were saved. Evidence filenames use hex RVAs,
with d for disassembly and x for xrefs. Some function requests use an interior
address. Read the address inside each response for the entry point.

REA's Frida process discovery could not load its Node binding. Python Frida 17.31.1
provided the live instrumentation. The test used our previously launched patched
client, PID 15516, module base 0x7ff6b3890000, responding, SHA-256
fa718d125327c089f17bc07970d10e6dc807d178b34aeca916359fb3720e1a73.
These are historical observations. The MCP resolves the module afresh and checks
the PID, path, hash, game clock and window thread. For example, static
0x14024294c minus 0x140000000 gives RVA 0x24294c, added to the live module base.
The one-shot SwapBuffers hook on the window thread schedules work. It does
not read rendered pixels. Timed holds span multiple frames. No permanent hook
or executable patch is installed. The source is in
[game.js](../../tools/growtopia-automation/game.js) and [native.py](../../tools/growtopia-automation/native.py).

## Verified mappings

| Area | Windows evidence and observations |
| --- | --- |
| Hierarchy | 008a50 and 0a2050 locate root at GameApp+908, global RVA 40a730. 01dc6c skips +120 marked nodes, compares the name at +48 and traverses +68. 01e44c and 020590 establish component list +78 and component name +20. Both lists use sentinel, next +0 and value +10. The first in-world walk found 42 entities. |
| Buttons | 208aa4 registers OnButtonSelected in entity+88. 06a5e4 finds the signal, 06a620 dispatches via 00b160. The selected entity is variant slot 1, type 6, pointer +50 as in 1ff7ac and 21df00. Live MENU opened PauseMenu with PauseMenuSub/Quit. 21dd18 dismissed it. |
| Chat | 1df008 creates ConsoleInputBox with InputTextRender. The component+48 variable database contains text. 06a6c8 looks up that variable, 0985f0 updates it. 1dfbdc receives the component at variant slot 0 +8 and submits the native type-2 message. 1deec0 closes the editor. |
| World | 231974 consumes a by-value native string. TEST fits inline. 1b58e4 identifies the native name at world+68. 21df00 contains the exit request, 28503c is the game's sender. The Quit signal trial raised a Frida system error with the world still loaded. The implemented path uses the native sender directly for quit_to_exit, then 1adad8 handles the normal server reply and teardown. It skips the pause callback's eager teardown and lastworld update. |
| Jump | 24294c requests held and pending jump on the avatar. 24bcd8 evaluates eligibility and calls 244ee0 in ordinary gameplay. The hook calls only the request and release functions. Y moved from 770 to 728 and grounded cleared. |
| Movement | 010494 alone produced no movement. 254e7c checks direction timestamps. Its live RCX was corroborated against avatar +8 on the controller and the vtable callback. Invoking 254c28 with direction IDs updates timestamps. X went 1600 to 1584 and 1572 to 1588 in separate holds. This is the controller's direction event, not a direct acceleration setter. |
| Camera | 1bc4b4 calls 1a9990. Measured scale at GameLogic+138 via pointer changed from 2 to 2.2. |

## Validation limits

[Snapshots](evidence/live.jsonl) include native timestamps, hierarchy and
measurements, including the earlier unsuccessful direction trials. [Fixture
events](evidence/fixture.jsonl) are selected fields from the private listener
session-2026-12-12T16-08-23.535Z-pid7280 traffic.jsonl. Connection 8
received hello world at seq 2809 and queued the corresponding echo at 2814.
This was a separate native submission after the earlier keyboard experiment.
Exit and rejoin are seq 2841 and 2850. The final stdio MCP also recovered this
session, opened and closed chat, jumped, paused, exited and re-entered TEST.
Native chat submission was exercised through the agent harness, not repeated
over stdio. A queued echo establishes server handling, not visual delivery.

The user had already connected as guest. The native title Online path
(207ff4) and Options signal are based on static evidence and remain untested.
No credential handling, complete visibility model, arbitrary dialog activation,
or public-server support is claimed. The first live controller trials and
native chat used an isolated test harness before the MCP wrapper was finalized.

## Concurrent clients, 2026-12-12

New MCP launches use the same pinned executable with separate copied working
assets and per-launch Windows profiles. The profile-only instrumentation lasts
until game exit so an MCP restart cannot revert a running game to the ordinary
save path. The instruction following the local AppData lookup at 14009fc4b
uses the buffer prepared at 14009fc30. See evidence/09fbf0.json, d09fbf0.json
and x09fbf0.json. This isolates that game's save helper, not every possible
filesystem access by external libraries.

Live stdio validation used PID 6824 and PID 1708 while unrelated PID 15244
remained unmanaged. The first client moved from MainMenu to LegalMenu via
Online. Selecting the second still returned MainMenu. Reselecting the first
returned LegalMenu. Separate profile logs were created. No age screen was
submitted and simultaneous authenticated gameplay remains untested.

## Saved-profile navigation and chat, 2026-12-12

Reopened the previous automation profile from PID 18560 in fresh PID 21124
(module base 0x7ff6b3890000). Native Online reached OnlineMenu without
another LegalMenu. The user clicked Connect as guest. The agent observed
WorldSelectMenu, joined TEST and sent hello world. A live dynamic MENU
control under root/GUI/WorldSpecificGUI/GameMenu opened PauseMenu and the
native resume function closed it. Button enumeration reads disabled from
the Button2D database (02e84c) and checks OnButtonSelected (06a5e4).
This does not establish visibility or that every possible signal is safe.

See evidence/profile-chat.jsonl from capture listener PID 7280, connection 10.
The first message ended in 0b and was rejected. Windows 28503c copies the
payload but leaves the spare byte from 07036c uninitialized. The explicit
retry was received at 3433 and echoed at 3438. The initial terminator hook
did not report a match on that accepted retry. The final version installs
the check before dispatch and checks only channel zero, exact type, length,
thread and chat text at 0705d8. Its live correction of a nonzero terminator
remains unverified. The per-process smoke-run marker was reconciled with
the verified retry receipt and another call returned it without resending.

## Saved guest and dynamic UI verification, 2026-12-12

The Windows OnlineMenu path uses 20f64c and 20ee5c to consume the form.
For an already configured guest, the dispatcher checks the saved guest flag,
name presence and prior setup. It mirrors the saved setting loads in 207ff4
into app +1380 and +1384 unchanged, calls 2c3c54 from title and schedules
title removal with 026198. No new values are supplied for age or consent.
20a070 raises a normal OutputDebugStringA event, so the connection call
lets Windows handle exceptions. Bookmarks saved for 20ee5c, 2c3c54 and 289590.

Fresh process 16836 (base 0x7ff6b3890000) ran gt_test_world_chat using
the previously configured profile. Listener 7280, connection 12, recorded
the TEST join at 3905, exact NUL-terminated hello world at 3956 and queued
echo at 3963. [Filtered capture](evidence/guest-chat.jsonl) excludes raw
payloads and account data. The terminator observer still reported false.
The server receipt proves delivery to the fixture. Echo display was not tested.

A second launch, PID 16080, base 0x7ff769c90000, listener 12172, reached
WorldSelectMenu unattended. The selector name_input_box accepted TEST via
the InputTextRender text variant setter 0985f0. After joining, ConsoleInputBox
accepted and cleared a probe without sending. OnButtonSelected opened MENU.
Generic Back raised a system error. Routing the discovered Back ID to 21dd18
restored GameMenu. [Live samples](evidence/native-controls.json) include
the pause labels, panel transitions, jump and landing. IDs are ephemeral.

The inventory callback at base +201430 receives a type-6 variant referencing
InventoryGrab's TouchDrag. See [panel research](../world-hud-research/panel-drag.md).
Tap target byte +139 and actual ItemsParent pos2d can diverge during layout.
Inventory stack data uses game +1b0, list head/count +20/+28, selected +40,
capacity +38, and HBB records at node +10 (hex offsets, see 289590).
Tile fields start at +4 in each 0x80-byte row-major record. Camera scale
comes from the pointer at game +138. The observed two stacks were 18 and
32, one each. Equipment bits still need a live equipped-item comparison.

### Inventory, control and movement verification

Patched PID 16080 at 0x7ff769c90000, capture PID 12172, connection 1.
The Windows Ghidra bridge returned the decompilations in evidence. Saved
bookmarks for 1a9860, 1b6dbc and 1a9668. The first selection read used
inventory +30, which 28a300 identifies as quickbar slot zero. 1a9860 sets
game +1f0, read by 1bb140. 1b7ec8 follows selection with 1b6dbc, updating
GUI +104 and emitting OnItemClicked. Selecting 32 and 18 verified both.

Pause callback 21df00 logs the selected name. Letting Windows process its
debug event enabled the Options path. In 216720 the Slider progress variant
uses float +10 and change signal +40 via 00b018. Live Music volume changed
from 1 to 0.75 and back. check_rememberZoom changed 0 to 1 to 0 via
OnButtonSelected. Only the Options controls were tested. Other menus,
visibility behind arbitrary overlays and persistence across restarts remain
unverified.

The private server implements /drop and lacks the standard drop dialog.
Two test-material requests through the stock chat sender had stray trailing
characters and were rejected. For numeric drops the bridge uses 28503c's
native allocation and queue routines 07036c and 0705d8 with the final NUL
included in the copy. The fixture supplied three dirt and one dirt seed
for testing. Dropping one dirt produced RX 672, spawn 677 and confirmation
680, followed by pickup 693/698. No generic command tool is exposed.

[Live results](evidence/actions.jsonl) and [filtered request/response pairs](evidence/tile-ack.jsonl)
retain the first 60 application bytes for each sampled tile packet. 1a9668
takes the logic object, tile pointer and item. 1aa994 and 1aa8f4 provide
reach. The bridge applies a conservative avatar rectangle and uses native
item records at app +b28, stride 378, action +4. Special gameplay items,
equipping, splicing and complex tile extras remain outside these tools.

At (53,24) the client placed dirt, jumped over it once, settled at X 1740,
broke it in three hits and planted seed 3. Harvest restored empty foreground
with flags 16. The first receipt matcher missed harvest 838/843, now covered
by a replay test for subtype 12 with age -1. The final stdio pass placed
and broke a temporary block at (51,24), observed each damage reply and
walked both ways. Movement uses 254c28 and 24294c with per-frame feedback.
Stopping distance and the five-pixel tolerance are empirical. Slopes, long
routes, gear and moving obstacles have no general traversal guarantee.
