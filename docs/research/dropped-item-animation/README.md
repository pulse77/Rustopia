# Dropped objects: Windows2.994 recovery

This pass reconstructs ordinary dropped block and seed appearance in the existing Rust client. The authoritative static target is `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe` in Ghidra project `GrowtopiaReversal-v2.994`. Android2.994 names corroborate matching call structure; no Android ABI offsets were transferred. Retained raw tool output and normalized pseudocode are in `evidence/`. This pass used static analysis, the user's native screenshot and reconstructed renderer previews. The patched native window was opened, but live world comparison awaits user login; no native dropped-item runtime observation is claimed.

Source hashes (SHA-256):

| Supplied source | Hash |
| --- | --- |
| `gameFiles/Growtopia v2-994/Growtopia.exe` | `924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df` |
| Main modern metadata `gameFiles/Growtopia v2-994/items.dat`, format26 | `0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a` |
| `gameFiles/Growtopia v2-994/game/pickup_box.rttex` | `f0e696bebdfdd676ba72fbca1ef018fc77471478fad8dce6e18ca3ef7c6ca47f` |
| `gameFiles/Growtopia v2-994/game/seed.rttex` | `78b4ba12c42bbd2eb322d1a77ee65533a0174e155048df9dd13674fe7c190775` |

Modern metadata supplies item IDs/actions and seed appearance. Its offline reader is already supported; this is not a claim that its bytes are compatible with the native2.994 network items reader. No legacy database was selected as metadata authority.

| Mechanic | Windows evidence | Result |
| --- | --- | --- |
| Bobbing | `1402b8104`, `140091658`, `1400904ec` | Period `(item_id*10)%600+1000` milliseconds, phase `tick+item_id*10`, sine angle `2*3.141592*(phase%period)/period`, vertical bob `3*(sin(angle)+1)/2`. All objects of the same item share phase; UID and quantity do not enter it. |
| Object center | `1402b8104`, `1402b8488`, `14008b718` | Stored object position is top left of16px collision rectangle. Render center is position plus `(8,8+bob)` with center alignment1. Ordinary32px atlas sprites use scale0.5, so they are16px before zoom. Ordinary seeds use16px base/overlay directly at the same center. |
| Pickup frame | `1402a7238` and its assembly `1402a7c14..1402a7c9b`, `1402b8488`, `140236750`, `14027d640` | Original `game/pickup_box.rttex` uses20x20px cells. Draw the frame over the item at full object scale, centered. Frame0 for ordinary blocks; action3→6,8→5,18/22/23/28→1,19→3,20→8. Ordinary seed branch bypasses the box call entirely. Native special IDs112,615,1626,5996,2034,2036,4455,4490 bypass the box. |
| Seed tint | `1402b8488` | Original `game/seed.rttex`,16px cells; metadata base row0/color and overlay row1/color multiplied by0.6 alpha. Shadow uses base only. |
| Shadow | `1402b82ac`, `1402b8488`, `1402a8484` | Separate earlier pass at position plus `(4,12+bob)`, same scale, black alpha128. Draw before foreground tiles; no quantity label. Shadow includes pickup frame where eligible. |
| Quantity | Tail of `1402b8488`, alignment helper `14008b718` | Counts2+ draw with normal bitmap font scale `zoom*0.3`, top-right alignment3 at render center plus7 world pixels in X. Black alpha150 shadow offset1 screen pixel, then white. Quantity stays full size during item scale animation. Action4/gems and IDs1626/5996 suppress count. |
| Spawn | `14029e22c`, `14029df94` | Newly inserted object records current tick at object+0x18. Scale is `(elapsed/630ms)^2`, then1. DrawObject returns before sprite/quantity when scale<0.1. Map-loaded object clocks arezero and draw at1. Native auto-pickup `14024f6d0` requires scale exactly1. |
| Modified object | `14029e7bc` | Subtype14 actor-3 replaces item/count/position/flags, retaining both visual timestamps. No new spawn animation. |
| Pending pickup | `1401a9bfc`, `14029df94` | Activation records tick at object+0x1c. For3 seconds scale0.995 when flags bit0 clear, or `max(0,1-elapsed/1000ms)` when bit0 set. Strictly after3000ms native clears pending clock and flags bit0, enabling retry. Original field producer meaning beyond this branch remains unverified. Inventory and object removal remain server-authoritative. |

Implementation is `client/src/dropped_items.rs`, called by `world_view.rs`. Map parsing leaves visual clocks empty; subtype14 insertion stamps the supplied session clock. `Players.visual_time` shares that clock with renderer animation. The epoch is the reconstructed session's monotonic clock rather than the native process tick; formulas and relative timing match, but cross-process absolute phase is not claimed.

Validation covers bob extrema/periodicity,630ms spawn boundaries, pending pickup branches, original asset sprite/frame/shadow previews, and session-level spawn gating, modification timestamp preservation, pickup award authority and retry boundary. Preview PNGs are generated under `client/target/dropped-items-{low,high}-preview.png`. They depict Bedrock x5 and Dirt Seed x30 at zoom5. Supplied binary/assets are unchanged.

Coverage is bounded to ordinary block/seed sprites and object clocks. DrawObject's full item-specific animated texture/equipment/render types, color cycling, special gem-denomination frames, display-box suppression and action64 count formatting are not fully reconstructed in this pass. Existing original icon-frame metadata mapping is reused. Native frame pacing and absolute tick synchronization remain outside the static evidence.

## Native seed/frame overlap check

During the root's native observation, a brown seed appeared inside a cyan frame with quantity3. Focused follow-up used read-only `ReadProcessMemory` against the verified running patched executable, PID15560, module base `0x7ff625300000`. There was no debugger attach, pause, injection, memory write, authentication access, or UI automation in this check. `evidence/read-native-items.py` reads only the recovered app/item-catalog/world-object roots and relevant item/object fields. Its timestamped output is retained in `evidence/native-items-and-objects-snapshot.json`.

The native catalog confirmed item3 has action19, seed base1/overlay2, colors `0x133960ff`/`0x527ca6ff`; no seed metadata mismatch explained the frame. The actual object list contained Dirt item2 x3 (UID11) and Dirt Seed item3 x1 (UID12) at the identical world position `(1672,776)`. The earlier cyan frame and quantity3 came from the Dirt stack beneath the seed. Treating this overlapping screenshot as a framed seed would have introduced a regression.

Fresh complete Windows assembly `evidence/windows-draw-object-assembly.json` confirms the seed overlay call at `1402b8ac4` jumps at `1402b8acc` directly to `1402b9fff`; the pickup-frame call at `1402b9ffa` is reached only through the generic item branch. Android's named complete DrawObject independently agrees (`evidence/android-draw-object.json`). The existing unframed ordinary seed implementation is retained. This proves the observed overlap and native seed metadata in this runtime snapshot; it does not claim general object/render parity for all item types.

A second snapshot at14:24:47 UTC (`evidence/native-isolated-seed-snapshot.json`) records an isolated newly dropped seed item3 x1 at `(1354,778)`, UID14, with nonzero spawn tick5862650. The old overlapping objects were absent. This also corroborates the live spawn-clock field while allowing the root to visually inspect a seed without an underlying framed Dirt stack. The first snapshot above was retained from the tool's initial stdout; the second was saved directly by the same script.
