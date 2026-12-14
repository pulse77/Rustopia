# Player wrench marker, 2.994 static comparison

On 2026-12-14 the REA MCP binary_session reported no open binary. The existing Ghidra bridge returned the decompilations from GrowtopiaReversal-v2.994, explicitly targeting Android arm64-v8a libgrowtopia.so and Windows x64 Growtopia.exe. The static Windows touch predicate has a saved Ghidra plate annotation. Raw local decompilations are retained in docs/evidence/player-wrench by hexadecimal entry point. Xrefs are in manager.json and wrench-text.json.

| Step | Android | Windows |
| --- | --- | --- |
| Label render entry | OnLabelRender 00a8fa5c | 14023df0c |
| Name label and wrench | DrawPlayerNameLabel 00a8cfcc | 14024d534 |
| Actor lookup | GetObjectByWrenchTouch 00a7e220 | 140256960 |
| Touch predicate | DidTouchWrenchArea 00a9d6d8 | 140243aec |
| Dispatch | OnTouchStart call 00997fc4 | 1401ba8f8 referencing 14034d210 |

The label renderer tests selected action 1. It draws frame 2 from game/tile_grid_overlay.rttex (32 by 32), scaled to 1.2 times the name line height, with the same one-second 190 + 60 sine opacity as tile markers. The ordinary sprite starts at the top of the name label, to the right of its measured width and an iPadMapX(5) gap. A separate bit 24 style enlarges and rotates the icon. Its modern meaning remains unverified.

The displayed center is saved at Android +274/+278, Windows +334/+338. The predicate tests a nonzero x and Euclidean screen distance strictly below 20. Windows 140256764 tests body rectangles for unrelated paths. Windows 1401ba8f8 instead calls 140256960 for the wrench and sends action|wrench with the actor netid.

Rust uses the on-screen label and stores its corresponding hit on the same canvas. HUD hits take priority. Body clicks still reach world tiles. The dialog player picker retains independent body selection. Compared with native, the gap is approximated at five screen pixels, native object-list tie ordering is represented by last drawn visible marker, and the specialized bit 24 variant is deferred. This is static evidence and Rust testing only. Matched native 5.62 geometry and runtime parity remain open.
