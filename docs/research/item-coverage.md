# Item coverage for Windows 5.62

Measured on 2026-12-14. See the [implementation plan](item-generalization-plan.md) and [December recording provenance](../archive/5.59/5.59-packets/20261213T050929569Z-pid1240/README.md).

## Catalog audit

| Input | Version | Records | Actions | Special foreground candidates | SHA-256 |
| --- | ---: | ---: | ---: | ---: | --- |
| GrowtopiaServer/GrowtopiaGame/items.dat | 26 | 23,617 | 137 | 767 | 8002E037237735170EBC0D5B6210D8E4904CF9F460006DB38D9494B570CDCE3C |
| %LOCALAPPDATA%/Growtopia/cache/items.dat | 27 | 16,606 | 139 | 717 | 672786329EBEEE823C8086B0742809AB852C8DB7547015BC33064A279ABD697B |

The action differs for 381 of the 16,606 shared IDs. Use the session's validated catalog. The v27 cache includes Fossil Prep Station and Balloon-O-Matic actions absent from the supplied v26 file. Names are presentation data. Tests change the name while checking request bytes.

Run from client in PowerShell.

~~~powershell
$env:GT_AUDIT_CATALOG = "$env:LOCALAPPDATA/Growtopia/cache/items.dat"
cargo test report_item_routes -- --ignored --nocapture
~~~

The local target directory gets item-coverage.csv, current-coverage.csv and item-differences.csv. Omit the variable for the supplied catalog alone. Counts describe candidate request routes before access, inventory, reach, target checks and server approval. A route does not establish a working device.

| v27 route | Records | Coverage |
| --- | ---: | --- |
| Special foreground | 717 | 107 actions eligible for placement requests, including existing doors and switches |
| Ordinary and Art Wall | 2,247 | Shared placement path, including the modern Art Wall background |
| Seeds | 8,303 | Existing planting and splice requests |
| Clothing | 4,082 | Existing equip request path |
| Consumables | 564 | Existing use request path |
| Fist and wrench | 2 | Existing tools and server dialogs |
| Outside these routes | 691 | Includes 414 ingredients, 133 bedrock-family records, 47 ancestrals, 46 fish, commands, tokens, root cuttings, remote and system items |

## State and serialization

The modern reader accepts every extra kind from 1 to 82. client/src/modern_extra.rs holds the opaque layouts next to the typed door, sign, lock, seed and heart monitor readers. Layouts first came from references/GrowtopiaBot World.cpp ParseExtra (build unconfirmed). On 2026-12-17 the missing and conflicting ones were taken from the independent 5.60 Android parser description in references/gtps-guide; see [the cross-reference](gtps-guide-crossref.md). Only layouts present in matched recordings have replay evidence.

Fields are little-endian. Length-prefixed text uses a u16 byte count. Keep raw bytes, including invalid UTF-8. Lists use checked u32 counts except the u16 friends list. Fish tanks and ovens count paired words. Storage preserves a byte-sized region with a u16 length. Portrait, provider, country flag, mannequin, robot and the harvest engine have conditional fields. Values beyond 82 fail with a diagnostic on both maps and replacements. Never scan for a plausible next tile.

After the extra, guild items (items.dat flags2 0x200) carry a guild trailer on both profiles: a flag byte (absent for the Guild Lock 5814) and four words. The Data Starship Hull 6546 adds seven words. Components follow on modern worlds for 3548, 14662, 14666, 15376, 15546, 16094 and the Bountiful roots 8624-8714 (every sixth id), whether or not the tile has an extra; they are kept opaque in Tile::component. Kind 65 now has no own bytes: its old 17-byte layout was the guild trailer.

Evidence status (2026-12-17): two live 5.63 v28 maps (577 mannequins, 206 easels, 683 vending machines, 1048 display blocks, one portrait) and three recorded 5.59/5.62 replays parse with the new reader. None of them contains a guild item, a component item, or kinds 5-7, 12-13, 29, 46, 63, 64, 70-71, 75, 76, 78 or 82, so those layouts rest on the 5.60 Android description and synthetic tests only. Still open: Friends Entrance (81) disagrees between sources; Silkworm (31), Training Port (61) and MAGPLANT (62) are read unconditionally although 5.60 reads part of them only for the matching foreground. Rejected live maps are saved under LocalAppData logs/rejected-maps; `cargo test live_saved_maps_report -- --ignored --nocapture` reports them.

The test-only writer reconstructs typed extras and copies bounded opaque bodies on every modern tile read. Synthetic tests check truncation, malformed counts, trailing data, a sentinel tile, populated drops and atomic replacement. Opaque round trips test preservation only. Production sends interaction requests and waits for authoritative tile and inventory updates.

## Evidence and remaining work

- Three offline session replays passed across seven maps. October is historical. The December multiplayer recording identifies 5.62 and protocol 228. Replay opts into restored maps to exercise the reader. Normal login still requests selection. The historical cache test can use the exact catalog embedded in its replay.
- The isolated copied listener passed catalog_special_tiles for Display Block, Vending Machine, Mannequin, Display Shelf and GrowScan. It checks empty placement, subtype 5 state and inventory decrement. Rebuild the copied fixture to pick up server/support/modern_special.hpp. The supplied server and game data stay untouched.
- Rendering uses approximate static clothing for mannequins and booths, embedded item icons for displays, shelves, vending, easels, fish mounts and collectors, and [underfoot prompts](tile-prompts.md) for vending prices and quantities. Shelf quadrant placement has an asset-backed pixel test. Native geometry, exact pricing presentation, weather effects, machine logic, collision transitions and specialized dialogs still need matched examples.
- First evidence batch should cover populated displays, shelves, mannequins, vending and MAGPLANT. Record empty and populated state, owner and visitor wrench dialogs, cancellation and retrieval. Second batch should cover mailboxes, bulletin boards, donation boxes and weather machines. Screenshots help with controls and layout. Sanitized map and single-tile examples are needed for byte boundaries. No purchases or transfers are required.

## Automation gap

The installed Growtopia MCP launcher in tools/automation/client.py pins the patched Windows 2.994 executable and hash. The modern Rust fixture uses a separate protocol profile. No modern native client was launched in this pass. Add a separate Windows 5.62 automation profile later with build verification, isolated session data, user-handled login and consent, and repeatable screenshot and state comparisons. Keep the 2.994 profile available for historical checks.

## Action table

The per-action status for the 5.62 catalog (done, server-side or partial, with what is missing) is kept in
[action gaps](action-gaps.md).
