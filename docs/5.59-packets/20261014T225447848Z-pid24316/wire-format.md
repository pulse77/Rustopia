# Captured wire format and packet catalog

Offsets below are relative to the **complete application packet**, including its four-byte envelope. Integers are little-endian. Interpretations are capture-derived projections, corroborated where noted by the existing [Windows 5.59 boundary investigation](../../5.59-exe/networking/README.md). This is not a UDP/ENet transport frame capture: the hooks record payloads at `enet_peer_send` and returned receive events. ENet retransmissions, fragmentation, ACKs, HTTP and media downloads are outside this boundary.

## Application envelope and text

Bytes 0–3 are u32 application type. Types 2 and 3 contain pipe/newline field strings at +4. Keep line order, repeated fields and leading empty keys (`|itemID|223`, `|netid|3`): flattening to a map can lose evidence. Callback strings can themselves contain pipe/newline dialog or spawn data.

The captured text packets and ordinary binary updates have a final allocation byte. It is frequently zero but can contain another value: `1e` in respawn #441, `66` after self-menu #313, `65` after join #773, and `71` after door-close sound #477. Interpret the meaningful action fields separately from that byte. Do not require the last byte to be NUL or incorporate it into the last field. The byte's cause is not established by this capture; exact raw bytes remain accessible by sequence/offset/hash. Binary updates with no extension are **61 bytes**, not 60; the extra byte is outside the 56-byte header.

## Binary update header

Application type 4 has a 56-byte update header at +4, with extension beginning at +60. The labels below describe useful typed projections; several locations are unions whose meanings depend on subtype.

| Application offset | Width / projection | Captured use |
|---:|---|---|
| 4 | u8 | Update subtype |
| 5,6,7 | Three u8 fields | Count/equipment/state bytes in particular families; keep raw values |
| 8 | i32 | Actor/netID where established; zero in outgoing movement |
| 12 | i32 | Secondary word, item ID in object updates, checksum in some replies |
| 16 | u32 | Update flags; bit `0x8` marks captured extension framing |
| 20 | f32 | Object amount or other subtype-specific value |
| 24 | i32/u32 | Item/tool/object ID, callback delay, ping value, other subtype data |
| 28,32 | f32 pair | Player/object position in relevant subtypes |
| 36,40 | f32 pair | Movement velocity; other subtypes reuse these words |
| 44 | f32 | Captured additional scalar; no universal meaning assigned |
| 48,52 | i32 pair | Tile coordinates for tile interactions; different semantics elsewhere |
| 56 | u32 | Extension byte length when flag `0x8` is present |
| 60 onward | Bytes | Bounded extension, followed by observed trailer bytes |

The decoder verifies extension bounds. All 813 headers are indexed in [update-headers.json](evidence/update-headers.json). A header-only interpretation is inappropriate for map, tile-extra and inventory extensions.

## VariantList callbacks

Subtype 1 extensions start with one-byte serialized entry count, followed by each entry's one-byte slot index, one-byte tag and encoded value. Strings (tag2) have u32 length then exact bytes. Captured supported projections are tag1 f32, tag3 two f32s, tag4 three f32s, tag5 u32, tag8 four f32s, tag9 i32. Tag10 occupies **eight bytes** in the four captured `OnSetBux` calls; unsigned u64 is the decoder projection, not a confirmed signedness declaration. In #31 it projects to 24, followed by slot2/tag9=1, slot3/tag9=0 and slot4/tag4=[68096,0,0].

Modern redirects use slot6 (#4), so the 2.994 reconstruction's six-slot cap cannot blindly be reused. **All 461 callback extensions decode to exactly their declared lengths**, with no unsupported tag or residual bytes after the tag10 addition. Slot0 is the callback name; the remaining typed arguments and header actor/delay must be preserved. Arrival time is different from delayed callback execution time.

## Every observed family

| Type/subtype | TX | RX | Observed role / limit |
|---|---:|---:|---|
| 1 | 0 | 5 | Five-byte initial server messages; last byte is not assigned a meaning |
| 2 | 24 | 0 | Login and textual gameplay/menu/dialog requests |
| 3 | 9 | 11 | World join/validation/quit requests, validation replies and sound instructions |
| 4/0 | 215 | 0 | Movement/state samples |
| 4/1 | 0 | 461 | VariantList callbacks |
| 4/3 | 40 | 14 | Tile request and authoritative tile changes |
| 4/4 | 0 | 2 | World map extensions, version27 |
| 4/5 | 0 | 6 | Tile serialization replacement: planting/splicing/sign/lock |
| 4/8 | 0 | 17 | Punch/damage feedback |
| 4/9 | 0 | 1 | Initial inventory extension |
| 4/10 | 1 | 0 | Clothing/equipment-selection-related request; see tile report |
| 4/11 | 3 | 0 | Dropped-object pickup attempts |
| 4/12 | 0 | 1 | Tree update following harvest |
| 4/13 | 0 | 3 | Inventory deltas |
| 4/14 | 0 | 7 | Object spawn/removal changes |
| 4/18 | 16 | 0 | Paired dialog/store UI state notifications; raw word12 toggles |
| 4/20 | 0 | 2 | Player parameter blocks on world spawn; header alone does not prove each physics-field name |
| 4/21 | 5 | 4 | TX responds to RX22; RX21 separately appears during punching, meaning unproven |
| 4/22 | 0 | 5 | Prompt/challenge preceding TX21 (ping-like exchange) |
| 4/24 | 4 | 0 | Repeated data1125432991, netID-1 during logon; no checksum algorithm recovered here |
| 4/26 | 4 | 0 | Zero-header request between redirect and next connection; disconnect-like sequencing |
| 4/35 | 0 | 2 | netID-1, coordinates(-1,-1) before local spawn; meaning unresolved |
| 6 | 0 | 17 | Textual event/analytics instructions, not user chat |
| 7 | 0 | 4 | Five-byte control messages: trailing00 three times and01 once |

Counts sum to 883. Individual callback counts, including 284 `OnClearItemTransforms`, are retained in [capture-summary.json](evidence/capture-summary.json). Do not mistake initialization callback bursts for individual user actions.

Follow-up implementation,2026-10-16–17: all five TX21 word12 values match the
existing HashString over the **decimal ASCII RX22 challenge**. The Rust helper
has five complete captured61-byte reply fixtures. Clock epoch and context-field
semantics remain inferred; the full native routine was not returned by static
analysis. See [implementation coverage](../../modern559-implementation.md).
