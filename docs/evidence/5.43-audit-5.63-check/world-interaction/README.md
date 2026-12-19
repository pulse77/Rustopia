# 5.63 check of 5.43 audit leads: world locks, stuck death, touch gates, quick slots

Date: 2026-12-19. Static only: no game, server or debugger run; nothing renamed or saved in Ghidra.

## How the evidence was produced

- The Ghidra MCP bridge timed out on every request during this pass (`list_open_programs`,
  `decompile_function`, `get_function_by_address`, `search_instructions`, `search_byte_patterns`).
  Nothing here came from Ghidra.
- The 5.63 runtime dump `Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin` (the same image
  Ghidra analyses; file offset = RVA, image base `0x140000000`) was searched with small Python
  byte scanners and disassembled with MSYS2 `objdump`:

  ```sh
  objdump -D -b binary -m i386:x86-64 -M intel --adjust-vma=0x140000000 \
      --start-address=<va> --stop-address=<va> "$DUMP"
  ```

- Direct callers were found by scanning for `E8`/`E9` rel32 targets in the first 0x1200000 bytes.
- 5.43 templates come from the private PDB-named reference (`references/growtopia-5.43-usable/`).
- Because the dump is a live memory image, `.data` globals hold their runtime values (used for
  `C_PUNCH_RELOAD_TIME`).

## Files

| File | Content |
|---|---|
| `is-world-lock-14066a950.asm` | 5.63 IsWorldLock, 24 IDs |
| `stuck-death-1405183f0.asm` | centre-tile collision → `OnTouchedDeadly` in the 5.63 ProcessTileWeAreDirectlyOver |
| `touch-gates-14057c170.asm` | first part of 5.63 HandleTouchAtWorldCoordinates (gates, door tap, no-item fallback, Water Bucket) |
| `punch-reload-and-dialog-gate.asm` | CanPunchOrBuildNow, OnPunchStart reload write, the live reload constant, DialogIsOpened |
| `quick-slots-update-140688b10.asm` | UpdateQuickSlotsWithUsedItem |
| `quick-slots-fill-clear-remove.asm` | FillBlankQuickToolSlotsWithStuff, RemoveAnyIllegalQuickTools, RemoveItem head |

## Caller scan results (direct `call`/`jmp` rel32)

| Target | Callers |
|---|---|
| `1405134f0` OnTouchedDeadly | `14050485b`, `14050bb4f`, `140512b70`, `1405130bd`, `1405184b9` (stuck death), `14055055a`, `140822d68`, `1409ea837`, `1409ebc8d` |
| `14066a950` IsWorldLock | `140459df3`, `14046e883`, `140ed8451` |
| `140688b10` UpdateQuickSlotsWithUsedItem | `140567320` (packet handler, after the pickup sort at `1405672cd`), `140577855`, `140577c81` (inventory selection) |
| `140686200` FillBlank | `140566fc3` (inventory snapshot) |
| `140687d60` RemoveAnyIllegal | `140566fad` (inventory snapshot) |

## items.dat names for the world-lock IDs

Source: `GrowtopiaServer/GrowtopiaGame/items.dat`, version 26, 23 617 items,
SHA-256 `8002e037237735170ebc0d5b6210d8e4904cf9f460006db38d9494b570cdce3c`.
Names decoded with the standard `PBG892FXX982ABC*` XOR keyed by `(i + id) % 16`.

| ID | Name |
|---|---|
| 242 | World Lock |
| 9640 | Legendary Golden Gem Lock |
| 10410 | Legendary Lock |
| 11072 | null_item11072 |
| 11550 | Blood Dragon Lock |
| 11586 | Prince of Persia Lock |
| 11902 | Radical City Lock |
| 12654 | Assassin's Creed Lock |
| 13200 | Rayman Lock |
| 13636 | Steampunk Lock |
| 14296 | Immortals Fenyx Rising Lock |
| 14536 | Enchanted Lock |
| 14538 | Royal Enchanted Lock |
| 16014 | Pax Romana Lock (new in 5.63 relative to 5.43) |
