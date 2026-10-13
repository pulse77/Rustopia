# First 5.59 Windows runtime snapshot

Captured by the user with Administrator PowerShell and Microsoft ProcDump
12.01 on 2026-10-13 at approximately 21:11:11 BST (20:11:11 UTC). The scene
requested was the main menu; no independent UI observation established the
exact screen. This is a historical full process dump, not a current live-memory
session. The client was already running; the assistant did not launch it.

## Capture and helper correction

The user reported `Dump 1 complete: 537 MB written in 2.0 seconds` followed by
the helper's false failure message for exit code 1. The helper incorrectly
assumed every nonzero ProcDump exit code established failure. No general
meaning for that code is inferred; the actual artifact was inspected instead.

The file is 549,004,271 bytes and has a valid MDMP full-memory header, a bounded
stream directory, module metadata and 1,134 full-memory ranges whose complete
payload lies inside the file. The parser reports PID 36812, matching the
capture manifest. The manifest's executable hash matches the original static
analysis hash. The recorded module path is
`%LOCALAPPDATA%\Growtopia\Growtopia.exe`.

`capture-runtime.ps1` now checks the actual file's full-memory structure and
payload boundaries. A nonzero exit code with a structurally valid artifact is
reported as a warning. A missing file, malformed header or truncated payload
still fails. `-ValidateDump` permits validation without invoking ProcDump.
The real dump passed; a 512-byte truncated copy was correctly rejected. No
second game capture was performed, and the supplied dump was not modified.

## Main-image findings

The dump records Growtopia's module base as `0x140000000`, matching its preferred
base in this snapshot. Module size is 69,275,648 bytes and all main-image
addresses are represented by captured ranges; no gaps were zero-filled.
For this snapshot, `runtime_address = 0x140000000 + RVA`. This base must not be
reused for a future process without verification.

The `.text` section now contains initialized bytes, including a conventional
x64 prologue at RVA `0x1000`, and 25,718,773 nonzero bytes over 29,491,456
section bytes. Its packed-file counterpart had zero raw bytes. `.rdata`,
`.data`, `.pdata` and `.xps0` also have captured content. Presence of data does
not imply every original byte has been decoded or every protected function
is directly decompilable; some section prefixes remain opaque.

Recovered main-image literal anchors:

| Literal | RVA | Address in this snapshot |
|---|---|---|
| `server_data.php` | `0x1d680e3` | `0x141d680e3` |
| `OnSendToServer` | `0x1d67e68` | `0x141d67e68` |
| `OnSuperMainStartAcceptLogon` (prefix) | `0x1d6a598` | `0x141d6a598` |
| `tankIDName\|` | `0x1d5bbf0` | `0x141d5bbf0` |
| `game_version\|` | `0x1d5bc38` | `0x141d5bc38` |
| `5.59` | `0x1cfbb8d` | `0x141cfbb8d` |

Five `ENet` literal matches, two `getaddrinfo` matches and one `WSAStartup`
match also appear. These anchors support the next investigation but do not
identify the ENet sender/receiver, prove callback behavior, or establish the
5.59 protocol version. The `5.59` literal is new supporting version evidence;
the original attribution also relies on the user and artifact identity.

## Artifacts, reproduction and next boundary

`evidence/runtime-image-report.json` records the dump/image hashes, timestamp,
module mapping, section hashes, coverage and bounded literal results.
`evidence/inspect_runtime_dump.py` independently validates the dump's ranges,
reconstructs the selected module in virtual layout and scans only that module
for the listed anchors. The raw dump, mapped image and negative-test bytes
stay outside Git under `%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.59-runtime`.
Unrelated heap contents and other modules were not extracted or string-scanned.

The mapped output is an analysis image, **not a runnable unpacked executable**.
Its PE headers retain the packed-file raw-section sizes; it must not be fed to
a standard PE loader as though those describe the mapped bytes. The next pass
should load it into a separate Ghidra program with the actual mapped section
layout, preserve this snapshot's provenance and trace xrefs from these anchors.
Resolved imports, original entry point, full function boundaries, complete
devirtualization and networking behavior remain unverified. Neither the
original packed Ghidra program nor the Android library was modified by this
runtime inspection.

Format references used: Microsoft's
[MINIDUMP_HEADER](https://learn.microsoft.com/en-us/windows/win32/api/minidumpapiset/ns-minidumpapiset-minidump_header),
[MINIDUMP_MODULE](https://learn.microsoft.com/en-us/windows/win32/api/minidumpapiset/ns-minidumpapiset-minidump_module)
and [MINIDUMP_MEMORY64_LIST](https://learn.microsoft.com/en-us/windows/win32/api/minidumpapiset/ns-minidumpapiset-minidump_memory64_list).

## Separate Ghidra snapshot import

On 2026-10-13 the snapshot was imported into the existing `Growtopia 5.59`
project as `/RuntimeSnapshots/Growtopia-5.59-runtime-20261013.analysis.bin`.
Explicit program name: `Growtopia-5.59-runtime-20261013.analysis.bin`.
Ghidra reports AMD64 Windows, base `0x140000000`, and 12 initialized memory
blocks. Initial function count is zero: this is loaded data awaiting focused
analysis, not a claim that the networking functions have been recovered.
Automatic analysis was disabled for this import to avoid trusting packed
startup and opaque unwind metadata as function seeds.

`evidence/build_analysis_image.py` creates a derived PE analysis container
from the hash-verified mapped image. It changes only the captured PE header:
section raw offsets/sizes describe the virtual-layout bytes; packed entry,
checksum and loader data directories are cleared. These directories are
disabled for import, not reconstructed; their captured bytes remain in the
sections for subsequent inspection. This derived file is not runnable.
Section bytes beyond the header are checked against the input, and every
change is retained in `evidence/analysis-image-manifest.json`. The container
SHA-256 is `9d0c931c144d2b5c880b1c784111aeb667e8ebd253ce58c4305d3ede65d99ee9`.
The proprietary container stays beside the mapped image outside Git.

Ghidra reads corroborated the first 32 `.text` bytes at `0x140001000` and
`OnSendToServer` at `0x141d67e68`; results and initialized block inventory are
retained in `evidence/snapshot-import-verification.json`. A provenance bookmark
was added at the snapshot program's image base and that program was saved.
The original packed program and Android library were preserved unchanged.
