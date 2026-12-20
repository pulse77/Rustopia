# 5.62 runtime dump: usability for static analysis

Date: 2026-12-17. Static comparison only; no client was launched for this note.

## Artifact

| Item | Value |
| --- | --- |
| Ghidra program | `/Growtopia 5.62/Growtopia-5.62-runtime-20261216.analysis.bin` |
| Source | Full-memory dump of the running live 5.62 `Growtopia.exe` (`capture-runtime.ps1`), mapped image rebuilt by `inspect_runtime_dump.py` |
| Dump SHA-256 | `942e156f415d8668f748b3f734f06b1bf9af386f39b52ebc3fb3f9e4eea8dd7f` |
| Mapped image SHA-256 | `cfa6c95a29be261620ab27d9b6269f1fbe31533541eab4584ac066abf134aad3` |
| Analysis container SHA-256 | `d8e51de16b58f11424f588a026874cd6514aff3d41dc62075516f780115eb67a` |
| Runtime base = image base | `0x140000000` (RVA = address - `0x140000000`) |
| Ghidra functions | 91,196 (2.994 exe: 19,543) |
| Sections | `.text` 29.9 MB (unpacked, plain x64), `.rdata`, `.data`, `.pdata`, plus protector sections `.xps0`/`.xps2` (exec, ~31 MB) |

## Function correspondence (2.994 -> 5.62)

| Function (Android name) | 2.994 `Growtopia.exe` | 5.62 dump | How located | Match |
| --- | --- | --- | --- | --- |
| `NetAvatar::OnJump` | `FUN_140244ee0` | `FUN_140afd690` | `audio/jump.wav` reference | Same branch order and item IDs (0x6f4, 0x1cb4, 0x139a/0x139e/0x145a/0x145c, 0x18e4, 0x1e10, 0x1e36, 0x1d9e) and same tail (flags `0x80000`/`0x4000000`, the 0x13f4/0x1514/0x152c/0x1f10/0x1a5c checks, the `* 0.6` branch) |
| `NetAvatar::ProcessJumpKey` | `FUN_14024bcd8` | `FUN_140b07320` | Caller of OnJump | Same gates, `|= 0x100000`, particle 0xe, `|= 0x80` packet flag |
| `NetAvatar::OnUpdate` | `FUN_14023e024` | `FUN_140b03d60` | Only caller of ProcessJumpKey | 59 callees vs 47; not yet compared in detail |
| `RTFont::Load` | `FUN_14005d15c` | `FUN_140d7bfa0` | `RTFONT` reference | Same object layout (+0xa0 glyph vector, +0xb8, +0xc0 texture, +0x20 color count), 32-byte glyphs, 6-byte kerning, 8-byte color records |
| `Surface::LoadRTTexture` (header) | `FUN_140081998` | `FUN_141288bb0` | `RTTXTR` reference (byte scan) | Header at 8/12/16/20/24/28; packed 20000000 format recursion; premultiply pass |

Names were applied in the dump's Ghidra program as `NetAvatar_OnJump`, `NetAvatar_ProcessJumpKey`,
`NetAvatar_OnUpdate`, `RTFont_Load`, `Surface_LoadRTTextureHeader`. The rename calls timed out
while Ghidra was busy with an earlier whole-program search, so they are **unconfirmed and unsaved**.
Re-check them and save the program.

## Observed 5.62 differences (not present in 2.994)

These come from static decompilation only; runtime confirmation is still needed.

- **NetAvatar field offsets moved.** Examples: 2.994 `+0x220` -> 5.62 `+0x180`;
  `+0x230` -> `+400`; `+0x249` -> `+0x1a9`; clothing slots `+0x33e..+0x348` -> `+0x2c6..+0x2e6`.
  None of the 2.994 avatar offsets can be reused for 5.62 runtime probes.
- **Charged jump.** ProcessJumpKey accumulates `deltaMs / 1000` into `+0xc8`, clamped to 1.0,
  gated by flag `+0x1b1`. OnJump then scales the jump impulse by `charge * 1.25`.
- **More jump sounds and exceptions.** These include item IDs 0x23ac and 0x23ae (`audio/bell.wav`),
  `audio/gunshot.wav` for `(id + 0xcc36) & 0xfffd == 0`, the thruster IDs 0x27ca, and a long
  list of 5.62 double-jump items (0x2c1c ... 0x2ed4). There is also tile 0x4072, which changes the
  jump vector and mirrors it by tile flag `0x20`.
- **2.994's junk counter writes are gone.** 2.994 writes junk to globals around `DAT_14040b7ac`
  and `DAT_14040b7b0`; these do not appear in 5.62. The 5.62 pseudocode is cleaner, but more
  std::string and std::vector code is inlined.

## Practical notes / gotchas

- **Ghidra defines no strings in this program.** `search_strings` returns nothing, even though
  the bytes exist, e.g. `audio/jump.wav` @ `0x141d694e0`, `RTFONT` @ `0x141db8a98`,
  `RTTXTR` @ `0x141de5864`, `Getting server address` @ `0x141dcd1a8`. Fix: run the ASCII
  string analyzer and define the strings. Until then, find strings by byte offset in the
  `.analysis.bin` file (file offset = RVA).
- **Some code references are missing.** The `RTTXTR` and `Getting server address` references are
  in `.text` (`0x141288c40`, `0x14128b177`, `0x1410aaa50` in `FUN_1410aaa00`), but
  `get_xrefs_to` reports none. The decompiler shows them as `UNK_`. `ripref.py` finds such
  references by scanning for RIP-relative displacements.
- **Short strings are built inline.** MSVC writes short strings as immediates, e.g. `"audio/blo"`
  as `0x6c622f6f69647561`, so those have no xref at all. Search the decompiled code for the
  little-endian immediates.
- **Protector sections.** No reference to the tested strings came from `.xps0`/`.xps2`. Whether
  any gameplay code is virtualized there has not been checked.
- **Whole-program `search_instructions` times out** (and keeps Ghidra busy afterwards); prefer the
  byte scan.

## Recovering Windows import names (`resolve_dump_imports.py`, `ApplyDumpImports.java`)

Building the Ghidra image clears the PE import directory, so import calls show as bare
pointers. `resolve_dump_imports.py` reads the full-memory `.dmp` and rebuilds the names:

1. It reads each loaded DLL's export table from the dump's own memory. Disk copies are used
   only as a fallback, and only when their timestamp and size match the dump's module list.
2. It scans the Growtopia image for 8-byte slots whose value is the start of an exported symbol.
3. For slots that code calls through without a direct match, it follows simple jump stubs.

```powershell
python .\docs\evidence\5.62-exe\resolve_dump_imports.py <dump.dmp> --output <snapshot>\imports
```

The script writes `dump-imports.tsv` (no paths) and `dump-imports.json`. The JSON contains
module paths from the capture machine, so keep it with the dump, outside the repository.

To apply the names, open the dump program in Ghidra and run `ApplyDumpImports.java` from the
Script Manager (add this folder as a script directory). Pick the TSV when asked. The script:

- refuses to run when the image base differs from the TSV;
- skips any slot whose bytes differ from the dumped value;
- labels each resolved slot and gives it an external reference, so the decompiler prints the
  function name;
- bookmarks unresolved called slots under `DumpImports`.

Run Ghidra's "Apply Data Archives" analyzer afterwards to attach standard signatures.

Results, 2026-12-17:

| Dump | Names | Direct | Via stub | Called by code | Unresolved called slots |
| --- | --- | --- | --- | --- | --- |
| 5.63 (`…153153340Z`) | 193 | 156 | 37 | 158 | 123 (115 in Intel GL driver) |
| 5.62 (`…195827711Z`) | 182 | 145 | 37 | 148 | 124 |

Resolved names come from kernel32/kernelbase/ntdll (file, heap, sync and locale calls),
47 OpenGL entry points, SQLite's system-call table, and a few USER32/IPHLPAPI calls.

**Main limitation: the protector hides most other imports.**

- **Only the `.xps1` table names the other DLLs** (WS2_32, fmod, freetype, DINPUT8, WINMM,
  GDI32 and others). It holds one entry per DLL and has no code references.
- **The game reaches those functions through unique stubs.** About 2,700 direct `call`
  instructions in `.text` target `.xps0`/`.xps2` (2,721 distinct targets, so nearly one stub per
  call site). Each stub computes its target with obfuscated code, so a static scan cannot read it.
  Naming them requires emulating each stub until it reaches a DLL export (for example with the
  Unicorn emulator, using dump memory).
- **The 115 Intel-driver pointers are OpenGL extension functions.** They come from
  `wglGetProcAddress`, so they have no exports; their names come from the strings the game
  passes when it asks for them.

## Naming pipeline: run order (set up 2026-12-17, not yet run on real data)

Name source: Android **4.13** arm64 (`libgrowtopia.so`, build 304), the newest build that still exports
game function names. Builds 4.14 and later, including 5.6x, export only third-party library names.
Ghidra scripts are in this folder; add it under Script Manager → Manage Script Directories.
All of them compile against Ghidra 12.1.4.

| Step | Tool | Needs | Output |
| --- | --- | --- | --- |
| 1. Windows import names | `resolve_dump_imports.py` → `ApplyDumpImports.java` | Dump only | `dump-imports.tsv` |
| 2. Protector call sites | `ExportXpsCallSites.java` (read-only) | Analyzed dump program | `xps-callsites.tsv` |
| 3. Virtualization count | `emulate_xps_stubs.py --static-only` | Dump only | `xps-stubs.json` |
| 4. Hidden imports and redirects | `emulate_xps_stubs.py --callsites xps-callsites.tsv` → `ApplyDumpImports.java` | `pip install unicorn` | `xps-stubs.tsv` |
| 5. Function fingerprints | `ExportFunctionFeatures.java` (read-only), once per program | Both programs analyzed; run after steps 1 and 4 so import names are included | `android.jsonl`, `windows.jsonl` |
| 6. Matching | `match_functions.py android.jsonl windows.jsonl --output matches.tsv --truth truth.tsv` | Nothing extra | `matches.tsv` + accuracy on known pairs |
| 7. Apply names | `ApplyFunctionMatches.java` (high confidence first); `ApplyNameMatches.java` is its generalized successor | Reviewed `matches.tsv` | Renamed functions tagged `android-match-*` |

Safeguards:

- **Wrong program or dump.** Every apply script checks the image base, and the import applier also
  checks each slot's bytes.
- **Hand-set names.** Function names you set by hand are never overwritten.
- **Matches stay labeled.** Every proposed name carries a tag and a comment with its evidence.

**Before step 7, build `truth.tsv`.** Re-find a few functions in 5.63 by hand: the
`audio/jump.wav` → `NetAvatar::OnJump` path and RTFont/RTTXTR readers, as in the 5.62 comparison
above. Then check that the matcher reproduces them.

**Synthetic check only.** A made-up 6-function case matched anchors through strings, inline
immediates and constants, propagated to callees, and correctly left an ambiguous shared string
unmatched. Accuracy on the real programs is unknown until step 6 runs with a truth file.

**Known limits:**

- **ARM and x64 code differ.** Size and constant evidence is therefore approximate across the two.
- **Functions changed between 4.13 and 5.63.** Some will not match, or only at medium confidence.
- **Virtualized functions cannot be read** on Windows; for those, use Android code instead.

**Superseded for 5.63 names (2026-12-20):** 9,007 functions now carry 5.43 PDB names
(`pdb543-match-high`), which replace Android guesses where both exist. See
`../5.43-names/README.md`.

## Protector census, 5.63 dump (2026-12-18, `emulate_xps_stubs.py --static-only`)

Static byte scan of the dump file only. No emulation and no Ghidra.

- **The `.pdata` function table is scrambled.** About 80,600 of its 81,800 entries point outside every
  section. It cannot be used for function boundaries, so Ghidra must find functions by flow.
- **Whole-function replacement is essentially absent.** Of about 137,000 likely function starts
  (16-aligned after padding), 1 begins with a jump into `.xps`.
- **Calls into `.xps` are real.** 2,728 rel32 calls from `.text` land in `.xps`, against 475 in a
  same-size control region past the image that only chance can hit. That leaves about **2,250 real
  calls**. Their targets start with `push`/`pop` of a register (`0x50`–`0x5f`), which is the shape
  of a protector stub or VM entry. Emulation (step 4) decides which.
- **Jumps into `.xps` are chance.** 477 found against a chance baseline of 908, so the protector
  does not jump into `.xps` mid-function.
- **The unknown is the virtualization share.** Most game code stays native, readable x64 in `.text`.
  Virtualization, if present, sits behind some of those 2,250 calls. Not yet established: how many
  of them are hidden imports and how many are virtualized code regions.

## Protector stub emulation, 5.63 dump (2026-12-18)

`emulate_xps_stubs.py` was run with Unicorn 2.1.4 on Windows Python 3.14, using `--limit 50000`.
Ghidra's call-site list did not exist yet, so the input was a provisional byte-scan list: all 2,728
`E8` calls from `.text` into `.xps`, including the roughly 475 chance hits. One target
(`0x1427ae919`) crashed Unicorn natively and was skipped with `--skip`.

| Outcome | Targets | Start with `push`/`pop` |
| --- | --- | --- |
| Import (reached a DLL export) | 2,152 | 2,151 |
| Fault | 523 | 26 |
| Instruction limit | 19 | 2 |
| Returned to caller | 17 | 1 |
| Redirect to other `.text` code | 8 | 6 |
| Left into unowned memory | 1 | 0 |

- **Faults are the byte-scan noise.** Their count matches the chance baseline, and almost none have
  the stub shape.
- **The real protector calls are hidden imports, not virtualization.** That gives **423 distinct
  imports**, including all of WS2_32, the FMOD C++ API, FreeType, DINPUT8 and the Anzu ad SDK.
- **At most a handful of targets look like VM code.** Only one ran the full 50,000 instructions
  without leaving (`0x141e32d70`).
- **Output for Ghidra:** `xps-stubs.tsv`, next to the JSON. Apply it with `ApplyDumpImports.java`
  once Ghidra's analysis is saved.

## First name-transfer run, 5.63 dump (2026-12-18)

**Exports.** `ExportFunctionFeatures.java` exported 59,215 Android 4.13 functions and 72,126
Windows 5.63 functions. The Windows export took about 70 minutes in the GUI.

**Missing string references.** Constant-reference analysis was cancelled, so Ghidra lacked many
string references. `enrich_features.py` recovered them from RIP-relative LEA/MOV operands. That
added 11,117 references, and functions with strings rose from 4,353 to 8,713.

**Truth file.** Three pairs were confirmed by decompiling the 5.63 functions:

| 5.63 address | Function | Evidence in the decompiled code |
| --- | --- | --- |
| `0x14050e240` | `NetAvatar::OnJump` | Charged jump `+0x1b1`/`+200`; items `0x6f4`, `0x23ae`; tile `0x4072` |
| `0x1407a1590` | `RTFont::Load` | `RTFONT` magic and both error strings |
| `0x140ccd2b0` | `Surface::LoadRTTexture` | Format 20000000, embedded image, both error strings |

`NetAvatar::ProcessJumpKey` was left out because `OnJump` has four callers.

**Matcher result.** `match_functions.py` proposed 2,625 pairs and reproduced all 3 truth pairs at high
confidence.

| Confidence | Method | Pairs |
| --- | --- | --- |
| High | Anchor | 726 |
| High | Propagated | 308 |
| Medium | Anchor | 72 |
| Medium | Propagated | 1,519 |

A random sample of high pairs reads plausibly. Examples: `ENetClient::Update` matched on its timeout
strings, `GameLogicComponent::LogGamePacketCounter` on its packet-log strings, and
`Background_Maw` on its asset paths.

**Limits.**

- **The truth set is small.** Three pairs cannot measure the error rate, so each name stays tagged
  as a match.
- **Medium propagated pairs are the weakest class.** They rely on call-graph position and size only.
- **TSV fix.** Evidence strings containing line breaks broke `matches.tsv` rows. They are now
  replaced with spaces.

## Accuracy checks and applied names (2026-12-18)

**Call-graph agreement.** For each pair, I checked whether its matched neighbours map to each other.

| Pair class | Neighbour agreement |
| --- | --- |
| High anchor | 54% |
| High propagated | 64% |
| Medium anchor | 62% |
| Medium propagated | 47% |
| Random pairs (baseline) | 1.5% |

- **Contradicted pairs.** 19 pairs have at least 3 checkable neighbours and none of them agree.
  They were dropped.
- **Medium propagated pairs** were wrong in 3 of 3 decompiled samples. They had latched onto small
  shared helpers: a string-length throw, a memory free, and an array index with stride `0x838`.
  None were applied.
- **High propagated pairs** were right in 2 of 2 samples: `NetAvatar::RenderBuildGrid` and
  `AddRoleIcon`.

**Applied, round 1.** `matches-apply.tsv` holds the high-confidence pairs, without contradicted
pairs, `FUN_` names or `_INIT_` names. `ApplyFunctionMatches.java` renamed 923 functions, tagged
`android-match-high`. One function with a hand-set name was left alone.

**Round 2 (`match_round2.py`).** This round starts from the 924 applied pairs and works by voting.
A new pair needs at least 2 distinct matched neighbours that agree, and must beat the runner-up on
both sides by 2×. Both functions must be at least 48 bytes, with sizes within 3× of each other,
and must not have conflicting strings.

- **Result.** 150 new pairs over 5 passes. None of the known-wrong helpers were matched again.
- **Spot checks.** 3 of 3 decompiled samples are correct: `PVESendPlayerDamagePacket` (packet
  type `0x2b`), `ShowTimer` and `Robot::AllowedToSee`.
- **Applying.** Use `ApplyFunctionMatches.java` with choice `round2`, which tags them
  `android-match-round2`.

**Layout data from the comparisons**, Android 4.13 → Windows 5.63:

| Field | Android 4.13 | Windows 5.63 |
| --- | --- | --- |
| `ItemInfo` stride | `0x470` | `0x838` |
| Local player net ID | `+0x104` | `+0x144` |
| Moderator flags | `+0x129`/`+0x12a` | `+0x181`/`+0x182` |
| App → ENet peer | `App+0xd28 → +0x88` | `App+0xaf0 → +0x90` |

## Verdict (preliminary)

Every function sampled has a clean decompilation that maps one-to-one onto the 2.994 function.
None was virtualized or garbled. For these functions the dump reads as well as 2.994, and its
offsets and branches come from the actual target build. Recommended workflow:
Android (names/strings) -> 5.62 dump (logic, offsets, constants), with 2.994 as a fallback and
as the only build the debuggable native-parity runtime still covers.

## Gaps

- Sample: 5 functions, all movement and asset readers. Networking (`FUN_1410aaa00`), tile
  update, inventory and GUI code were not sampled.
- Physics core (`gravity`, `ProcessAcceleration`, `CheckMove`, packet sender) not yet matched.
- The `.xps*` sections have not been examined for virtualized game logic.
- No 5.62 runtime observation backs the differences above yet.
