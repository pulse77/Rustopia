# Modern main item database: breaking metadata

2026-10-10 read-only inspection. These values come directly from the two main
`items.dat` files, never the legacy adapters or fixtures. The reproducible probe
is `decode_modern_items.py`; full selected records, serialized absolute offsets,
raw record bytes and source hashes are in `modern-item-records.json`.

## Parse verification and source distinction

| Source | Bytes | Header | Consumed/trailing | Native hash |
| --- | ---: | --- | --- | --- |
| `GrowtopiaServer/GrowtopiaGame/items.dat` | 6,685,188 | v26 / 23,617 records | 6,685,188 / 0 | `e666215d` |
| `gameFiles/Growtopia v2-994/items.dat` | 5,713,975 | v26 / 16,434 records | 5,713,975 / 0 | `42b89694` |

The probe checks every read, sequential IDs and exact end consumption and
follows the production Rust reader's common prefix and modern extension gates.
This confirms decoding boundaries, not that the original 2.994 client accepts
modern v26 files. The server file contains additional records and altered
metadata such as max stack250 rather than200 and omitted modern descriptions;
the files must not be treated as byte-identical.

## Actual serialized values

`break_hits` is the existing decoder's field name. Its raw value is demonstrably
not a literal punch count when compared with the supplied screenshots.

| ID | Item | Raw break byte | Reset u32 | Collision | Texture type | Rarity |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 2 | Dirt | 18 | 8 | 1 | 2 | 1 |
| 10 | Rock | 60 | 5 | 1 | 1 | 1 |
| 262 | Crystal Block | 90 | 4 | 1 | 1 | 100 |
| 98 | Pickaxe | 0 | 0 | 1 | 1 | 17 |

All four records' values in this table agree in both main files. The three blocks
have action17 and flags0. Pickaxe has flags4, action20, clothing_type5 and
texture `player_handitem.rttex` (column4,row0).

| Item | Server main durability/reset offsets | Game main durability/reset offsets |
| --- | --- | --- |
| Dirt | 598 / 599 | 614 / 615 |
| Rock | 2848 / 2849 | 2940 / 2941 |
| Crystal Block | 74010 / 74011 | 81039 / 81040 |
| Pickaxe | 27860 / 27861 | 30492 / 30493 |

Durability is one byte, immediately followed by four little-endian reset bytes.
Offsets above are decimal absolute serialized file offsets, not native object
offsets. Dirt's bytes are `12 08 00 00 00`, Rock `3c 05 00 00 00`, Crystal
`5a 04 00 00 00`.

The attached wiki screenshots show Dirt3/3 punches and8 seconds, Rock10/8 and5
seconds, Crystal15/12 and4 seconds. Those counts fit
`ceil(raw / 6)` and `ceil(raw / 8)` respectively. Enhanced damage7.5 also gives
the same three rounded hit counts, so these examples do not uniquely identify
the enhanced increment or a percentage bonus.
This is arithmetic corroboration of candidate rules, **not independent native
proof of the damage constant, rounding or server implementation**. It does not
support the earlier guessed5/6 damage or4/3 Dirt punches.

## Pickaxe's generic encoded property

In both main databases Pickaxe's first v9 u32 is `0x00040000` (262,144); its other
15 v9 u32 values are zero. The first v9 word is at absolute offset27925 in the
server main file and30557 in the game main file. The existing confirmed Windows
serializer `docs/evidence/items/windows-1402753f4.c` maps this word to native
`ItemInfo+0x74` (`param_1[0x1d]`); this is a cross-format correspondence of the
common serialized prefix, not an assumption about Android ABI.

Scanning every record shows this bit in2,448 game-main records and3,091 server-main
records, including Shades34, Green Shirt36, Tuxedo38 and Brown Shoes40. It is
therefore **not a Pickaxe-specific enhanced-breaking marker**. Consumers must
establish its generic meaning and where the actual Pickaxe effect is applied.
The JSON retains the counts and first40 matches. The raw database has
no explicit6,7.5 or25% numeric multiplier in Pickaxe's interpreted fields.
Its v7 integer and v8 u64 are zero. The game-root modern v22 string says
"Smash through bricks slightly faster!"; server-root v22 is empty. That modern
description is supporting metadata, not original 2.994 function evidence.

## Where the other screenshot properties live

Growth time and seed colors reside on the **seed's separate item record**, not
the block. The block records have grow_time0 and default white seed-color words.

| ID | Seed | Grow seconds | Base color u32 | Overlay color u32 |
| ---: | --- | ---: | --- | --- |
| 3 | Dirt Seed | 31 | `133960ff` | `527ca6ff` |
| 11 | Rock Seed | 31 | `808080ff` | `c8c8c8ff` |
| 263 | Crystal Block Seed | 1,003,000 | `ffffffc8` | `ffff00ff` |

These are exact little-endian u32 values; their low byte is alpha and the higher
three bytes give R/G/B in increasing-byte order. Thus Dirt RGB603913 / A67C52,
Rock808080 / C8C8C8, CrystalFFFFFF / 00FFFF agree with the screenshots.
Crystal1,003,000 seconds =11 days14 hours36 minutes40 seconds =1 week4 days
14 hours36 minutes40 seconds. Crystal base alpha is200, a detail absent from
the screenshot's RGB label. Pickaxe Seed99 has grow5423 seconds and colors
`2d597fff` / `d9d9d9ff`.

There is no identified `chi` field or explicit default min/max gem-drop field in
the existing decoded common schema. The `material` values are Dirt0, Rock2,
Crystal1: Dirt and Rock both show Earth in the wiki, so interpreting material as
chi directly would conflict with the supplied evidence. Native consumers must
resolve chi and gem-drop derivation rather than assigning meanings to unknown
suffix bytes. Full raw suffixes and all interpreted extension fields are retained
in the JSON for that purpose.

No gameplay code or supplied binary, asset or database was changed. This is
decoder execution and static-source inspection; no original runtime or server
breaking session was observed in this metadata subtask.
