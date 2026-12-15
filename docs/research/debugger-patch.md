# Growtopia 2.994 debugger-check patch

Run `patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe` from its supplied folder. This new folder includes copied assets and DLLs. The original executable and the earlier multi-instance executable were not overwritten.

The patch disables every check identified in `anti-debug-findings.md`, including the two standard-runtime debugger queries. It also retains the earlier multi-instance change. This is a patch of the supplied proprietary executable, not the standalone C++ reconstruction; keep its executable/assets separate from published source.

## Exact changes

All VAs below use the original preferred base `0x140000000`. Runtime ASLR may change the actual address; use `runtime_base + (VA - 0x140000000)`.

| Check | VA / file offset | Original bytes | Replacement bytes | How it is disabled |
| --- | --- | --- | --- | --- |
| Single-instance rejection | `0x1400A2B2B` / `0xA1F2B` | `0F 85 A0 09 00 00` | `90 90 90 90 90 90` | Removes the existing-mutex rejection branch; retains normal startup and mutex creation. |
| Process DACL / attach restrictions | `0x1401A1858` / `0x1A0C58` | `4C 8B DC` | `31 C0 C3` | Replaces the first complete instruction with `XOR EAX,EAX; RET`. The routine returns success before changing process permissions. |
| Cheat Engine windows and VEH DLL detection | `0x140251DF8` / `0x2511F8` | `48 8B C4` | `C3 90 90` | Returns immediately, before constructing window titles, checking debugger DLLs, setting detection codes, or sending their reports. |
| Cheat Engine process scanner | `0x1401A158C` / `0x1A098C` | `48 8B C4` | `31 C0 C3` | Returns false before process enumeration. This also handles any direct calls to the helper. |
| Later mutex guard / “Internal memory error 49” | `0x1401ABBC4` / `0x1AAFC4` | `33 D2 4C 8D 05 53 EA 19 00` | `E9 1F 00 00 00 90 90 90 90` | Jumps to `0x1401ABBE8`, past the mutex open, failure branch, and successful-handle close. The error dialog and queued quit cannot be reached through this check; no new mutex handle is opened or leaked. |
| Live code-integrity enforcement | `0x1401ABC44` / `0x1AB044` | `0F 85 EC 00 00 00` | `E9 ED 00 00 00 90` | Replaces the periodic conditional skip with an unconditional jump to the normal epilogue at `0x1401ABD36`. It skips rehashing, the failure flag, and reason-10 reporting. |
| CRT fast-failure debugger query | `0x1402C9668` / `0x2C8A68` | `FF 15 12 6B 05 00` | `31 C0 90 90 90 90` | Replaces `IsDebuggerPresent()` with `EAX=FALSE`. |
| CRT fault-report debugger query | `0x1402CD229` / `0x2CC629` | `FF 15 51 2F 05 00` | `31 C0 90 90 90 90` | Makes the second `IsDebuggerPresent()` result false. |

The entry stubs return before any stack allocation or saved-register changes. The in-function jumps preserve the existing epilogues and normal return paths. The checksum helper and startup checksum calculation are retained because they have other callers and no longer enforce the disabled live-code comparison. General CRT exception handling and ordinary game quit behavior are retained.

## Reproduction and provenance

Run `python tools/patch_debuggable.py`. The script starts from the original executable, verifies its full SHA-256 and every expected byte sequence, maps each VA through the PE section table, checks that patches do not overlap, and refuses to replace an existing output directory. It copies the assets, patches only the copied executable, verifies the exact byte differences, and hashes all source files and copied assets.

| Property | Value |
| --- | --- |
| Original SHA-256 | `924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df` |
| New SHA-256 | `fa718d125327c089f17bc07970d10e6dc807d178b34aeca916359fb3720e1a73` |
| File size | 4,378,792 bytes, unchanged |
| Patch regions | Eight, spanning 42 bytes |
| Bytes actually differing | 40; two existing zero bytes remain zero |
| Supplied files verified unchanged | 1,417 at patch time |

Analysis used the original Windows program `/WindowsGame/Growtopia v2-994/Growtopia.exe` in the existing `GrowtopiaReversal-v2.994` Ghidra project. The Ghidra code bytes were not patched. Prior findings and decompilations remain in `anti-debug-findings.md` and `evidence/anti-debug-functions.json`; the new output's `patch-manifest.json` contains all offsets, original/replacement bytes, hashes, and validation status.

## Validation

`python tools/verify_debuggable.py` passed the following checks using only the two new processes it launched:

- Both visible game windows remained alive together without error dialogs.
- Fresh `OpenProcess(PROCESS_ALL_ACCESS)` handles succeeded for both, independently of their inherited launcher handles.
- All eight replacement byte sequences matched in each live process, using its actual ASLR base.
- `DebugActiveProcess` succeeded for each; the Windows initial breakpoint event was observed and continued; `DebugActiveProcessStop` detached successfully.
- Both clients remained alive after detach and were then deliberately closed.
- Original source-file hashes and the new executable hash matched after the run.

Full event records are in `patched/Growtopia-v2.994-debuggable/evidence/runtime-validation.json`. Source-file hashes are alongside them. These checks establish concurrent startup and debugger attachment. They do not establish login/gameplay compatibility, long-term stability, server acceptance, or removal of unidentified checks in dependency DLLs. The disabled tool-detection and checksum paths were verified through their patched control flow and live bytes; a real Cheat Engine installation, VEH DLL injection, and an in-world checksum-trigger scenario were not exercised.
