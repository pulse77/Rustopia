# Nearby Wrenchable Tile Markers

Implemented in the existing world renderer,2026-10-12. Selecting Wrench32
(item action/category1) displays the original wrench bitmap over nearby
wrenchable foreground items. Moving changes the eligible tile set immediately;
switching to another tool or opening the world menu hides the markers.

## Windows Findings

The existing Ghidra project `GrowtopiaReversal-v2.994` and explicit program
`/WindowsGame/Growtopia v2-994/Growtopia.exe` were reconfirmed, image base
0x140000000. Ghidra MCP returned the new decompilations. Read-only xrefs came
from the bridge's advertised `/get_xrefs_to`, after current instance/schema
discovery at127.0.0.1:8089. REA skill supplied the investigation workflow;
REA did not supply these function results. A verified `Wrench markers`
bookmark at1402478d4 was saved.

| Contract | Evidence |
| --- | --- |
| Selected category1, nearby tiles, foreground predicate and frame2 | [1402478d4](evidence/static/1402478d4.c) |
| Foreground item lookup | [14028ec64](evidence/static/14028ec64.c) |
| Wrenchability is initial item flags bit1 (`flags & 2`), not collision type | [1402761e4](evidence/static/1402761e4.c), native ItemInfo+0x72 |
| Original sheet,32x32 cells, unfiltered | [140252b00](evidence/static/140252b00.c), [texture xrefs](evidence/static/texture-xrefs.txt) |
| Avatar rectangle and normal reach | [140255c84](evidence/static/140255c84.c), [1401aa8f4](evidence/static/1401aa8f4.c) |
| Tile range truncation including right/bottom-1 | [1402a020c](evidence/static/1402a020c.c) |
| Local overlay/menu gate before avatar body | [14023dda8](evidence/static/14023dda8.c) |
| Opacity190+60*sin(2*pi*(clock%1000)/1000) | [14009045c](evidence/static/14009045c.c), [sine implementation](evidence/static/1402d0260.c) |

The hint does **not** check lock access, public flags or pending wrench requests.
Being wrenchable is not permission to change somebody else's door. This pass
does not alter server rules, collision permissions or request handling.

## Evidence And Verification

The user's original-client screenshots are retained unchanged:
[near vents](evidence/native-vents.png), [near lock](evidence/native-lock.png).
They show two nearby vent markers in one scene and the lock marker after
moving back toward spawn. The second image includes an OS screenshot notice;
it is not game UI and was not reconstructed.

A focused read-only probe reused the existing approved original-client
instance after fresh PID/path/module verification. [Raw snapshot](evidence/native-pid30168.json)
records PID30168, patched executable hash, base0x7ff6f2e50000 and timestamp.
These are historical addresses, not values to reuse in a later run.
Global app RVA0x40a730=(0x14040a730-0x140000000), runtime address
0x7ff6f325a730=base+RVA; heap pointers were read afresh. The normal probe
also checks100x60 dimensions,6000records*0x80 and item stride0x378/stored IDs.

Observed local position1639,770, collider20x30, selected item32, game+0x230
reach extension0, app+0x1324 menu flag0. Native item flags+0x72 were242=526,
2810=3,224=3,60=2,3798=671,1162=6 and3286=2. All contain wrenchability bit1.
The quantized default reach includes columns49..53, so the fixture lock at49,23
is eligible and vents at54/56 are not. This corroborates the lock-side
screenshot without relying on its apparent distances alone. No original UI
input, restart, memory write, injection or credential reading was performed.
The previous user waiver concerned additional door-dialog checks; none of
those checks were resumed for this marker investigation.

Modern metadata authority remains the directly decoded
`Growtopia v2-994/items.dat`, version26,16434records, SHA256
`0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a`.
Native loaded flags above are separately recorded, not assumed from that file.

Three new tests cover selection gating, metadata versus collision/permissions,
the right-edge fractional boundary, one-second pulse values, menu suppression
and actual original-sheet pixels at1536x1152,1024x768,400x800 and800x400.
Synthetic position1759,770 gives the two vent markers;1639,770 gives the lock.
Generated [render captures](evidence/render/) are CPU-compositor tests,
not new Bevy window captures. The desktop vent and portrait lock renders were
visually inspected. The full Rust suite passed134 tests; release/package
build succeeded. Supplied assets/binaries/server data were unchanged.

Packaged `title-client/dist/growtopia-rs.exe` SHA256:
`6189aa731fe7da88ac0d4f2136086f427d23a6919e5e3fa380cbb472c0080317`.

## Limits

Normal64-pixel reach is implemented. Nonzero native game+0x230 equipment/range
extensions need their own replicated state recovery. Pulse period/amplitude
are recovered; Rust and native clock phase are not synchronized or claimed
frame-accurate. The separate small wrench/status icon beside player names is
not part of this tile-marker change. Existing background, camera, avatar and
open-door presentation differences remain; these captures do not establish
whole-screen parity or a new physical window-input smoke pass.
