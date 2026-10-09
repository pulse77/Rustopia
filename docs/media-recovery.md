# Item media validation and native download sequencing

`title-client/src/media.rs` collects item media requirements and validates
local files without writing to supplied assets. Its pure byte/hash and confined
filesystem APIs support the parent network worker's download lifecycle.

## Evidence

Analysis used the existing `GrowtopiaReversal-v2.994` Ghidra MCP instance and
explicit program `Growtopia.exe`. New raw decompilation and focused assembly
are saved under `docs/evidence/media/`; previously recovered calls remain under
`docs/evidence/items/` and `docs/evidence/server-connection/`.

| Windows source | Static finding |
| --- | --- |
| 140275e38 | Collects texture requirements as `game/` + texture filename, and extra-file requirements using their original path. Both require nonempty filename and nonzero stored hash. Resolves paths, deduplicates, hashes local files and records mismatch state. |
| 140280d44 | Deduplication compares the exact resolved filename bytes and length; it does not compare expected hashes. First resolved-path entry wins. |
| 14008c0e4 | File hash requests FileManager bytes then applies 14008c084 to explicit returned byte length; missing file returns zero. |
| 14008c0e4 assembly | At 14008c152 the stack fifth argument is zero; R9 is also zero before calling 140055f30. This proves the file read disables automatic decompression and base-path addition. |
| 140055f30 | Reads file bytes; automatic RTPACK decompression is conditional on the fifth argument. |
| 1400a5b5c + 1400a5a88 | Resolves existing application cache path first, falls back to application base path; beta mode has a distinct filename branch. |
| 1402c4d2c (prior evidence) | Scans all items, filters the list to mismatched files, starts 1402c50f0. |
| 1402c50f0 (prior evidence) | Empty update queue sends type-2 `action\|enter_game\n`; otherwise starts a download for the last pending requirement, then removes that queue entry. Beta mode skips updates. |
| 1401a2144 + 1401a245c | Constructs DownloadFileComponent, creates HTTPComponent, sets file output, starts connection and registers OnFinish/OnError/OnStatusUpdate. |
| 1401a2dec raw bytes + vtable 14034a180 | OnFinish dispatches via vtable +0x18, which points at 1401a2c18. |
| 1401a2c18 | Completion calls 1402c50f0 to advance to the next file or enter_game. No post-download hash check is present in this recovered completion path. |
| 1401a2c2c | Error dispatch forwards to 1402c4f70; full user-facing recovery remains outside this helper. |

The file hash is the same rotate-left-five/add-byte algorithm as item database
hashing, seeded with 0x55555555. It hashes **raw bytes on disk**, including an
RTPACK header and compressed stream. Inflating a texture before hashing gives a
different value and fails the native gate.

The HTTP setup carries the server-supplied host/path to HTTPComponent and sets
a port value of **80** (0x50). HTTPS/TLS semantics and all URL normalization have
not been recovered in this pass; the parent download implementation owns its
explicit supported endpoint policy. `1401a245c` sets output to the application's
cache path for the logical filename and ensures its cache directory exists.

## Rust APIs and defensive policy

- `collect(&ItemDatabase)` returns ordered `MediaRequirement { path, hash }`
  values, texture before extra file for each item. Zero-hash and empty-name
  entries are omitted.
- `validate_bytes(&requirement, bytes)` verifies the raw received bytes against
  the expected hash; rejects empty files and files exceeding 64 MiB.
- `validate_local(&requirement, asset_root, cache_root)` prefers existing overlay
  files and returns `Valid { file }`, `Missing`, or
  `Mismatch { file, actual_hash }`. Existing corrupt overlay files remain
  mismatches even if the bundled copy is valid, matching native precedence.
- `safe_cache_path(root, relative)` requires an existing directory root, checks
  path spelling and canonical confinement for every nearest existing ancestor
  or final file, and returns a path without creating or writing it.
- `validate_relative(path)` checks the logical path for downloads/reads.

The reconstruction rejects conflicting hashes for the same filename, and
rejects case aliases rather than following the native first-hash-wins
deduplication. Paths use a conservative ASCII letters/digits/slash/dot/underscore/
hyphen subset and cannot be absolute, traverse parents, contain duplicate or
dot components, URL escapes, Windows alternate streams, reserved device names,
or trailing dots. Unknown native filename encodings are rejected, not recoded.
These are explicit defensive policies rather than claimed native validation.

Filesystem reads are bounded to 64 MiB. Hashing does not invoke RTTEX decoding
or RTPACK inflation. This gate establishes byte availability, not texture
format validity, render parity, or gameplay correctness. The parent worker must
keep overlay roots separate from original assets, use confined paths for
directory creation/temporary outputs, validate downloads before committing, and
perform atomic replacement within its owned overlay. Existing path confinement
does not provide an OS-level guarantee against an adversary concurrently
replacing directories during a read/write; this local test workflow does not
assume hostile filesystem mutation.

The parent worker's post-download hash verification is stricter than the
recovered native completion path. The native callback advances directly; this
pass did not demonstrate immediate verification of downloaded bytes.

## Read-only fixture audit

The 834-record v3 avatar fixture produces **11 unique texture requirements**,
with no nonzero extra-file requirement. Full paths/hashes and the audit output
are recorded in `docs/evidence/media/fixture-audit.txt`.

| Asset root | Valid | Missing | Hash mismatch |
| --- | ---: | ---: | ---: |
| `Growtopia v2-994` | 6 | 0 | 5 |
| `GrowtopiaServer/GrowtopiaGame` | 11 | 0 | 0 |

The original 2.994 files mismatching this converted fixture are:

| Logical path | Fixture expected raw hash | Original asset raw hash |
| --- | --- | --- |
| game/tiles_page1.rttex | ff0cf67f | 0573af4c |
| game/player_feet.rttex | 320bb070 | 814cea73 |
| game/player_handitem.rttex | 15c033de | 07e044ec |
| game/player_face.rttex | 6f1b20d8 | b4495c94 |
| game/tiles_page2.rttex | 3d6b21db | 5ec8242a |

This demonstrates that parsing the avatar fixture does not imply its media
hashes match the supplied 2.994 bundle. Using the original bundle therefore
requires five server media downloads into a separate overlay. All eleven
fixture requirements match the server's own asset root.

Four media tests passed, covering collection/dedup/conflicting hashes/case
aliases/zero hashes, raw RTPACK-looking byte hashing, filesystem and URL path
rejection, local cache precedence, missing/mismatch outcomes, and preservation
of the bundled fixture. Together with the four item-reader tests, the
standalone probe ran eight passing tests. Generated probes/executables remain
under `title-client/target/`; no proprietary files are copied into tests.

No original-client launch or live-memory observation occurred in this pass.
Static recovery and reconstructed-reader execution support these conclusions;
native runtime comparison, actual HTTP/media download observation, and the
world-selection flow belong to subsequent integration validation.
