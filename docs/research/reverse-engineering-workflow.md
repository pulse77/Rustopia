# Reverse engineering workflow (REA + Ghidra)

Short context note for how this repository's binary research is done. The
recovered behavior is credited in each finding; this page explains *why* the
evidence comes from older builds and how to reproduce a lookup.

## Target and reference split

| Role | Artifact | Authority |
| --- | --- | --- |
| Primary target | Growtopia 5.62 live (Windows, wire protocol 228) | Live behavior, matched captures and session logs |
| Discovery map | Android `libgrowtopia.so` (2.994 APK) | Named functions, strings, class layout — **supporting only** |
| Behavior reference | Windows `gameFiles/Growtopia v2-994/Growtopia.exe` (SHA-256 `924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`) | Decompiled logic closest to the modern Windows client |
| Local validation | `GrowtopiaServer/server` private fixture, recorded replays | Regression checks, not live parity |

We reconstruct **5.62**, but we read the older binaries. They are chosen for
readability, not because they are the target:

- **Android is easier to read.** `libgrowtopia.so` is arm64 with surviving
  symbols, so functions keep real names (`NetAvatar::SetRespawnPos`,
  `Tile::ApplyDamage`, `InventoryComponent::OnTouchEnd`,
  `Tile::DrawTile`, `ProcessTileWeAreDirectlyOver`). Its strings are dense and
  searchable, which makes it the fastest way to *find* the function that owns a
  behavior.
- **The Windows 2.994 exe is the closest readable Windows build.** It is a
  stripped x86-64 PE, but its call structure, field offsets, switch tables and
  rendering passes are close enough to modern 5.62 that a confirmed 2.994
  function is usually the same shape as the live one.
- **5.62 stays the judge.** An older match is a *hypothesis about the target*
  until matched against 5.62 evidence (packet captures, session logs, installed
  `items.dat`, original textures, user screenshots).

Android names and offsets are **not** evidence of Windows layout. Use them to
locate, then confirm on Windows. Keep every address tied to the build it came
from.

## The loop we actually run

1. **Collect target evidence first.** Session logs under
   `%LOCALAPPDATA%\GrowtopiaRewrite\logs\sessions`, recorded captures/replays
   and screenshots. This decides what "correct" means.
2. **Locate on Android** by symbol or string (`search_functions`,
   `search_strings`). Note the function name, address and the branch that
   matters.
3. **Confirm on Windows 2.994** with `decompile_function`, `get_xrefs_to`, and
   focused assembly where pseudocode is ambiguous. Replace Android offsets with
   Windows offsets; read the real struct fields through the reader function.
4. **Cross-check the data.** Installed modern `items.dat` (`action`,
   `collision_type`, `texture_*`, visual effect bits, the serialized word at
   `ItemInfo+0x10c`) and original RTTEX frames often settle the branch without
   more decompilation.
5. **Generalize before coding.** Prefer rules keyed on item action/flags, tile
   bits (`0x40` active, `0x20` mirror, `0x400` open-through), collision type and
   visual effect over hardcoded item IDs. This is what lets new catalog entries
   work automatically.
6. **Verify.** Unit tests for the rule, an installed-artwork render check where
   visuals are involved, recorded replays, and the private fixture for
   networked behavior. Mark live 5.62 parity as unverified unless a matched
   native comparison was actually done.
7. **Record evidence** in `docs/evidence/<feature>/README.md`: program, hash,
   address, what was observed, what was inferred, raw outputs (gitignored),
   and remaining gaps.

## Tooling

- **REA (`reverse-engineer-anything` skill).** Used for artifact triage:
  `open_binary` returns kind, format, architecture and SHA-256, which is how
  targets are admitted into a pass and how hashes above were obtained.
- **Ghidra MCP project `GrowtopiaReversal-v2.994`.** Holds the analyzed Windows
  and Android programs. Always pass the program name explicitly; several
  binaries are loaded at once.
- **Bridge endpoints** used in practice: `list_open_programs`,
  `search_functions`, `search_strings`, `decompile_function`, `get_xrefs_to`.
  Decompilation is saved to a local `.c` file under the feature's evidence
  directory so line numbers in the notes stay reproducible.
- **Native automation (2.994 only).** The launcher in `tools/automation`
  pins the patched 2.994 executable for live state probing. It cannot verify
  modern behavior; a separate 5.62 profile is a known follow-up, see
  `docs/research/item-coverage.md` ("Automation gap").

### Tool quirks worth remembering

- The REA executable has failed to start under the installed Node version; the
  attached Ghidra bridge was used directly as the fallback for the actual
  decompilation.
- If a dynamically loaded Ghidra tool is missing from the callable tools, read
  the bridge schema for the current read-only HTTP endpoint instead of assuming
  an old port.
- Prefer interior addresses returned in a response over the address requested;
  some requests resolve to the function entry.

## Reporting rules

- Separate confirmed, inferred and unverified claims, and name the build each
  claim came from.
- Never claim live 5.62 parity from compilation, a Rust-only test, a private
  fixture run or a 2.994 match alone.
- Keep proprietary binaries and raw decompilation out of published source;
  commit the summary notes and keep the raw `.c` output local.
