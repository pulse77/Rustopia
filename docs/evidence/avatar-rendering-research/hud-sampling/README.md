# HUD sampling in TEST on 12 December 2026

The native automation MCP launched a fresh patched client with an unused
profile, connected its guest and joined TEST. Only PID 22212 was instrumented.
The existing server and other client were left alone. The Ghidra bridge confirmed
/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe and image base 0x140000000.
No new static function identification was needed. See ../live-dec12 for
the Windows function mapping and the updated trace.js used by trace.py.
The verified live base was 0x7ff769c90000. For example the hill function
at 0x14012d6dc was observed at the live base plus RVA 0x12d6dc.
The probes unloaded after twelve presentations. Game ticks advanced
39724 to 39919 and 106086 to 106277. UTC milliseconds are in each header.

OpenGL vertex arrays, UV arrays, texture binding, filters, current color
and blend factors were recorded on the fourth frame. The fifth frame was
read back for a local visual comparison. Texture IDs are session-local.
Texture 4 used 10 by 10 sections of a 32 by 32 atlas at texel boundaries
0, 10, 20, 30. Eight edge draws surrounded a separate interior from (7,8)
to (926,146) for a console ending at (934,154). The quick bar used texture 3
at (342,668)..(682,768). The three buttons used linear sampling and
ONE / ONE_MINUS_SRC_ALPHA with RGBA 253,253,253,254. The Rust button
sampler premultiplies each tap before filtering. That implementation and
the identification of gui_box_white from texels are inferred from the
observations. Quick slots used nearest filtering and retain that path.

The Rust test test_world_reference_view reconstructs the flat area at
(1600,770) with two camera origins matching native to 0.01. Run compare.py
from this directory with the local captures still in client/validation.
Mean absolute RGB errors use the same crop before and after.

| Zoom | Console | 10px border | Quick bar | Buttons |
|---|---|---|---|---|
| 2 | 18.633 to 9.737 | 57.249 to 0.579 | 13.777 to 1.762 | 5.381 to 4.766 |
| 2.42 | 18.655 to 9.707 | 57.907 to 1.168 | 13.809 to 1.794 | 6.219 to 5.595 |

These comparisons share a 1024 by 768 viewport. They do not verify DPI
scaling, other window sizes, panel transitions or the entire renderer.
Cloud seeds, other actors, names and console contents differ. The test
leaves chat history blank. Native screenshots remain local.
