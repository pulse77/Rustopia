# 5.63 evidence: inventory snapshot, inventory panel geometry, underfoot captions

Date: 2026-12-20. Static only: no game, server or debugger run; nothing renamed or saved in Ghidra.

Source: the 5.63 runtime dump image `growtopia-mapped-image.bin` (snapshot
`20261217T153153340Z`, file offset = RVA, image base `0x140000000`), disassembled with
capstone through `gtdis.py <image> <hex address> a|f <hex length>` (renamed copy of the
dialog-title `dis.py`; a script named `dis.py` shadows Python's `dis` module). Callers and
data references: `rip.py <image> <targets...>` (RIP-relative / rel32 scan).

| File | Content |
|---|---|
| `player-items-serialize-140688050.asm` | PlayerItems::Serialize (read branch from 140688257). Called from packet 9 at 140566f81, then sort 1406888c0, RemoveAnyIllegalQuickTools, FillBlank |
| `big-backpack-setting-140b09287.asm` | OnInitialLogonAccepted: `bigBackpack` token, value exactly `1` → GameLogic+0x4f8 |
| `is-illegal-item-140668ca0.asm` | IsIllegalItem: identical to 5.43 140c996a0 (flags2 at ItemInfo+0x74) |
| `inventory-scroll-size-14076b680.asm` | InventoryMenuCreate_CalculateInventoryScrollSize: 0.6·Y × 0.83·X (0.89 for 1794/1796×1080, 0.82 above 2500 px), + right − left UI offsets − m_TabPreserveWidth |
| `inventory-menu-info-globals-0x141c17c00.txt` | Live InventoryMenuInfo globals in the dump (1024×768 session), decoded with the 5.43 `InventoryMenuInfo` layout; every value agrees with the 5.43 formulas |
| `zombie-sign-140519bb4.asm` | ProcessTileWeAreDirectlyOver sign branch: empty/" " sign skipped, sign 4470 replaced unless avatar +0x190 & 0x10000 or IsModOrSuperModAndGhost |

## Findings

- Snapshot: byte 0 version, u32 backpack size, count u16 only if `bigBackpack=1` **and** version ≠ 0,
  else u8; records i16 id / u8 count / u8 flags. ID ≥ catalog size, ID 0 or count 0 → log
  "Illegal item %d in player inventory, skipping"; IsIllegalItem(id, 1) → "[Removing Illegal Item]
  [Glitch] %d for player"; 5814 → "[ILLEGAL_GUILD_LOCK] …"; 18/32/9638 count forced to 1; flags bit 0
  on a non-clothes item → "Tried to equipment item %d, a non clothes item?". No length check, no
  duplicate check.
- Inventory panel at 1024×768: scale 2, tool 64, padding 16, 9 columns (scroll 736 × 460.8, panel
  756 × 476.8), quick bar 340 × 100 at x 342 (matches the Rust 2.994-derived quick bar), menu rect
  at x 841, 116 × 356.4, buttons 80 × 38.4, 18 px spacing, tab column 55 px.
- Strings present in 5.63: `Only zombies can read this mess…` (0x1415f6f48, ref 140519bda),
  ` Chance to Explode``` (0x1415f6f20), `\nBuying `2` (0x1415f6fd8), `audio/plastic_ghost.wav`
  (0x1415f6fc0). Only the zombie-sign branch was disassembled.
