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
