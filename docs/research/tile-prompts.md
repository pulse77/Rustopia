# Tile prompts on Windows 5.62

## Evidence collected before implementation

On 2026-12-14 the reverse-engineer-anything skill was available but its MCP tools were absent. The installed REA command rejected Node 24.18.0. The configured Ghidra bridge advertised its schema and returned the decompilations directly. The open GrowtopiaReversal-v2.994 project contained Android ARM64 libgrowtopia.so and Windows x64 Growtopia.exe. All calls specified the program. The Windows entry point received a saved plate comment.

The [evidence directory](../evidence/tile-prompts/) contains the program inventory and string references. Raw Ghidra decompilations remain local there. Use the following static addresses with decompile_function to reproduce them.

| Android | Windows | Finding |
| --- | --- | --- |
| 01125a31 via 00a90e3c | 140360540 via 140248f6d | Unique OUT OF ORDER string reference on each platform |
| NetAvatar::ProcessTileWeAreDirectlyOver 00a90964 | 140248b8c | Per-tile branches select the caption and rectangle colors |
| TextManager::AddTextByTile 00a7efd4 | 1402a3dc8 | Associates text with tile index and centers at world x + 16 |
| TextObject::SetRectColor call after vending | 1402a5a0c | Packed fill and edge colors in the same argument order |

Android lines 259–411 and Windows lines 126–188 check the displayed item and signed price. Either zero selects a green Vending Machine heading and white OUT OF ORDER. Otherwise the title includes the stocked item name. Negative prices mean units per World Lock. Positive prices use World Locks each. The original includes a plural even at one. Vending colors are 1e1e1eff and c8c8c8ff.

Android lines 737–847 distinguish standard signs (22364aff, 598fc4ff) from item 1176 hex (3b5b3aff, 42e48bff). Android 1542–1553 checks bit 3 and edit access for doors. Windows 818–825 and 1093–1100 corroborate the alternate palette. Ordinary doors use 7e1e84ff and d733e1ff. Restricted doors use 5245b5ff and 1a05b9ff. The Rust renderer uses the existing packed-color conversion, bitmap fonts, inline formatting and GUI frame atlas.

## Validation limits

The supplied current-client screenshots show the magenta door and inactive machine. Text height, padding and spacing above the player are fitted to those screenshots. The active vending title, special signs and restricted door palette rely on historical branches. The client uses its validated catalog name and existing tile permission model. Native name decorations, special sign transformations, prompt lifetime, animation, camera-edge behavior and long text wrapping remain unverified. Long captions shrink to fit and the renderer limits output to eight lines.

Run cargo test render_prompt_examples in client to generate target/tile-prompts.png using the supplied assets. This is a Rust rendering check. No modern executable was attached or launched. The installed native automation profile targets 2.994. A matched modern runtime comparison remains open.
