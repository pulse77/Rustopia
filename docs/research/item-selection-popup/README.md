# Inventory selection labels, Windows 2.994

Recovered on 2026-10-11 from the explicit Windows Ghidra program
`/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`, project
`GrowtopiaReversal-v2.994`. Android's named `BlitLabelOfInventoryItem` at
00994fec and `BlitLabel` provided discovery; Windows confirms behavior,
layout, arguments and timing. Raw results and normalized C are retained here.

## Confirmed native behavior

| Mechanic | Windows evidence | Result |
| --- | --- | --- |
| Inventory click | `1401b7ec8`, `1401b7178` | Show label for any nonzero clicked item, even when already selected. Cached GUIItem anchor is icon top-center, inset4px within its40px frame. The live Wrench comparison exposed the reconstruction's missing inset, corrected to10% of the hit frame height. |
| Quickbar click | `1401bf150` | Anchor at slot top-center; fist18 and wrench32 suppress the label. |
| Label text | `1401b8308` | `GetBaseName(item,true)` plus ` (Rarity: `$N``)` when unsigned rarity is less than999. Rarity999+ shows only the name. Original font color `$` highlights the number. |
| Base name | `140272220`, item reader `../evidence/items/windows-1402753f4.c` | Even IDs or primary flags without0x800 retain the metadata name. Flagged odd variants map to the native seed family names; unmatched groups return `WHAT!?!`. Flags originate at the Windows item record+72. |
| Placement | `14020ab48`, `1400302f0`, `14004ce94` | Font nominal height is screen height/24. Prefer normal font while scale<=1, else big font. Measure visible glyph width and deepest glyph including vertical bearing. Text centered on anchor; X clamped within the screen. Y is anchor minus measured height minus30*(height/768). Black background has10*(width/1024) padding on all sides, alpha180. Text shadow is black alpha180 at a2px screen offset. |
| Text measurement | `14005d91c`, `14005d668`, `14005f170` | Inline color pairs contribute no advance. Newlines advance the nominal line height; measurement uses glyph height plus vertical bearing. |
| Lifetime | `14020ab48` focused assembly, `140025f74`, `140025ea8`, `140025d10` | Start alpha0; fade in over300ms. Fade out over500ms starting at2000ms; delete at2500ms. Both text and background share the schedule. |
| Fade curve | Fade-helper assembly, `1400306a0`, `140098cb8` | Interpolation enum1 uses smoothstep `(3-2*t)*t*t`, not a linear fade. |

Separate label entities are created on each click. They can overlap while their
individual lifetimes run. The reconstruction retains independent labels and
does not mutate inventory counts, item metadata or the world for presentation.

## Reconstruction

`world_hud.rs` stores label text, clicked-cell anchor and creation time.
`runtime.rs` identifies quickbar versus inventory hits, converts frame hits to
the inset icon's top-center, starts labels on
successful selection, and advances/removes them with the runtime clock.
`render.rs` now preserves parent alpha through inline color changes and fades
the shadow too. `assets.rs` measures visible text without counting color codes;
this fixes the previously over-wide centered popup and its background.

The original metadata, font palettes, glyph metrics and assets supply all
artwork. Actual-asset rendering is checked at1536x1152, generating
`client/target/item-selection-popup.png`. That image is a reconstructed
render, not a native screenshot. Tests cover rarity999 suppression, variant
base names, fade boundaries, concurrent-label expiry, color measurement and
text/background fading together. The seven focused HUD tests passed after
the final text-height correction; the preceding complete suite passed110 tests.
The standalone executable was rebuilt in `client/dist/growtopia-rs.exe`.
The isolated copied-listener break/pickup/place probe also passed with the
new dropped-object spawn/pickup timing. Outputs are in
`client/validation/world-68c5a83e626546dfbec931dea1f4d133/`.
The supplied source/data were untouched; the harness stopped its own listener.
This verifies private-fixture interoperability rather than native parity.

## Evidence boundary

The user supplied a native screenshot showing Bedrock rarity1, the black
selection label and cyan framed dropped items. It establishes appearance,
not timing. After user login, the patched reference client was observed in TEST
and its inventory was opened. Clicking Wrench in the full inventory produced
a name-only label, confirming rarity999 suppression and the recovered glyph
width150px at1536x1152. Its padded box was approximately180px wide and70px
high, just above the slot; the vertical comparison exposed the missing icon
inset described above. The screenshot call returned1596ms after click began,
with the label visible. This is a timing bound, not a frame-accurate recording.
The private listener was already running on UDP17091/TCP80; it was not replaced.

Read-only geometry inspection is retained in `native-inventory-geometry.json`
and `read-native-inventory-geometry.py`: native logical viewport1024x768,
icon scale2, icon width64 and cached GUI records with top-center anchors.
The40px frame at scale2 is80px, extending8px above the32px icon. At the
observed1536x1152 physical viewport, that inset is12px. This independently
corroborates the10%-of-frame-height correction. The GUI snapshot occurred
later than the Wrench screenshot, after the panel/world state had changed;
their absolute Y coordinates are not treated as simultaneous samples.

Dropped-object comparisons and read-only native runtime evidence are recorded
in `../dropped-item-animation/README.md`. Later occluded captures showed the
foreground app rather than reliable game pixels; those images were excluded
from the comparison and no input was sent to that app. A refreshed activation
attempt ultimately reported `foreground window did not report a process id`;
further UI input stopped. Native UI control used
the Windows computer-use skill. No authentication dialog was automated.

The original Windows EXE SHA256 is
`924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`.
Metadata is the main modern `gameFiles/Growtopia v2-994/items.dat`, version26,
SHA256 `0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a`.
Modern bytes are not assumed compatible with the native network reader.
Original assets, executable and server data were preserved.

Entity layout is expressed in the reconstruction's existing1536x1152 HUD
coordinates. Native entity rebasing during a resize and the complete font
color-stack behavior remain outside this pass. Matched native recordings are
still needed for frame pacing and final pixel comparison.
