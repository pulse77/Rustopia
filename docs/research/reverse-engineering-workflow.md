# Reverse engineering workflow (REA + Ghidra)

Short context note for how this repository's binary research is done. The
recovered behavior is credited in each finding; this page explains *why* the
evidence comes from older builds and how to reproduce a lookup.

## Target and reference split

Updated 2026-12-18. The target moved to 5.63, and the 5.63 runtime dump replaced
2.994 as the logic reference.

| Role | Artifact | Authority |
| --- | --- | --- |
| Primary target | Growtopia 5.63 live (Windows; EXE SHA-256 `A1CFAE95…D66B2`) | Live behavior, matched captures and session logs |
| Logic reference | 5.63 runtime memory dump, Ghidra `/Modern/Growtopia-5.63-runtime-*.analysis.bin` | The shipped code itself: unpacked, with import names and protector stubs resolved |
| Name source | Android 4.13 `libgrowtopia.so` arm64 (build 304), Ghidra `/Android/libgrowtopia-4.13-arm64.so` | Function names, transferred to the dump as `android-match-*` tags. **Supporting only** |
| Runtime reference | Patched 2.994 `Growtopia.debuggable.exe` | The only client we can trace or inspect live |
| Local validation | `GrowtopiaServer/server` private fixture, recorded replays | Regression checks, not live parity |

How each reference was chosen:

- **The 5.63 dump is real 5.63 code.** The shipped EXE is packed, so we dump the running client
  (`docs/evidence/5.62-exe/capture-runtime.ps1`) and analyze the mapped image. Sampled functions
  decompile cleanly. Import names come from the dump, and the protector's hidden call stubs are
  resolved by emulation. Of about 137,000 function starts, only one is replaced by protector
  code. A function found here is the target's own logic, offsets and constants.
- **Android 4.13 gives names.** It is the newest build that still exports game function names;
  4.14 and later, including 5.6x, export only library names. `match_functions.py` transfers
  names to the dump. Names are hypotheses: about 900 high-confidence names are applied and
  tagged `android-match-high`, each with its evidence in the plate comment. Medium-confidence
  propagated pairs proved unreliable in spot checks and are not applied.
- **Android logic is older.** Item IDs, struct sizes and offsets differ between 4.13 and 5.63.
  For example, the item-info record stride is `0x470` on Android 4.13 and `0x838` on 5.63.
  Use Android to understand intent, never to read Windows layout.
- **2.994 is kept for runtime work.** Its debuggable build is the only client we can trace and
  probe live (`native-parity`). Static analysis of 2.994 is no longer needed when the dump has
  the function.
- **5.63 evidence stays the judge.** Captures, session logs, the installed `items.dat`, original
  textures and screenshots decide what is correct.

Keep every address tied to the build it came from. Dump addresses are valid only for that dump:
the image base is fixed at `0x140000000`, but each new game version moves every function.

## The loop we actually run

1. **Collect target evidence first.** Session logs under
   `%LOCALAPPDATA%\GrowtopiaRewrite\logs\sessions`, recorded captures/replays
   and screenshots. This decides what "correct" means.
2. **Locate in the 5.63 dump.** Search for the name (applied Android names), for a string
   (`search_strings`; MSVC builds short strings from immediates, so also search the Android
   string's 8-byte pieces), or for a known caller or callee. If the dump has no name, find the
   Android function first and follow its strings and constants into the dump.
3. **Read the 5.63 function** with `decompile_function`, plus focused assembly where pseudocode
   is ambiguous. Treat any `android-match-*` name as unconfirmed until the logic agrees. When
   it does, rename the function by hand: user names are never overwritten.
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
   networked behavior. Use the 2.994 runtime only when timing or state must be
   observed, after confirming the 2.994 function matches the 5.63 one. Mark
   live 5.63 parity as unverified unless a matched comparison was actually done.
7. **Record evidence** in `docs/evidence/<feature>/README.md`: program, hash,
   address, what was observed, what was inferred, raw outputs (gitignored),
   and remaining gaps.

**When the game updates,** recapture and rerun the pipeline. The order and scripts are in
`docs/evidence/5.62-exe/README.md`: dump → import names → stub emulation → feature export →
`enrich_features.py` → `match_functions.py` → graph check → `ApplyFunctionMatches.java`.

## Tooling

**Which tool to use.** Default to the Ghidra MCP bridge for the Growtopia
binaries, because it reads the analyzed project with its saved names and
comments. Use REA for work outside that project.

- **Ghidra MCP bridge (`ghidra-mcp`), first choice.** Wraps the plugin server
  inside the open Ghidra GUI (`http://127.0.0.1:8089`). Ghidra must be running
  with the target program open. Verified annotations are saved here.
- **Direct HTTP to the same plugin, fallback.** Use it when the bridge tools are
  not loaded in the session. Read `/mcp/schema` for the current endpoints.
- **REA, second choice.** It analyzes the raw file in its own headless Ghidra,
  so it sees none of the project's names or comments, and on Windows its Ghidra
  edits do not survive closing the target. Use it for triage and hashes, an
  independent second opinion, APKs, file comparison and packet captures.

How each has been used in this project:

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

- REA once failed to start under the installed Node version. That is resolved:
  on 2026-12-15 REA 7.1.0 opened the 2.994 Windows executable and decompiled it
  with Ghidra 12.2. If it fails again, run `npx rea-agents doctor`.
- The `ghidra-mcp` bridge runs from its own `.venv`. If it closes on startup,
  check that the Python named in `.venv/pyvenv.cfg` still exists; `uv sync`
  in the `ghidra-mcp` checkout rebuilds it.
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
