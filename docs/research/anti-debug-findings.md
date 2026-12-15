# Windows 2.994 debugger and integrity checks

This report describes the original checks before modification. The later authorized patch and its exact byte changes are documented in [debugger-patch.md](debugger-patch.md).

Static analysis of `/WindowsGame/Growtopia v2-994/Growtopia.exe` in `GrowtopiaReversal-v2.994`. Original SHA-256: `924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`. No executable patch, debugger attachment, or runtime probe was performed for this investigation. Decompiled function evidence is saved in `docs/evidence/anti-debug-functions.json`.

## Confirmed process access restrictions

`FUN_1401a1858` constructs a process DACL and applies it through `SetSecurityInfo` at `0x1401A1F04`. Startup calls this function at `0x1400A3475`.

- A deny ACE for Everyone (`S-1-1-0`) uses mask `0x000C0FFB`, added at `0x1401A1D1A`. It denies thread creation, VM operations/read/write, handle duplication, termination, full query information, suspend/resume, and changes to the DACL/owner, among other process rights.
- The current user receives mask `0x1004`; LocalSystem and Administrators receive `0x1FFFFF` allow entries. The Everyone deny entry precedes these entries, so their presence does not establish unrestricted ordinary opens.
- This can block a debugger's ordinary `OpenProcess`/attach request. Effective access still depends on privileges and existing handles; no claim of an absolute attach prohibition is made.

Assembly confirms the masks and argument setup. This is stronger evidence than inferring elevation from missing process metadata.

## Confirmed Cheat Engine / VEH debugger detection

`FUN_140251df8` constructs titles and calls `FindWindowA` for Cheat Engine 6.0–6.5, 5.5, 5.6, and 5.6.1. The literal assembled capitalization is `CheAt Engine`; the function splits the title into fragments.

The same function decodes two strings by subtracting one from each character using `FUN_1402535b0`:

| Stored bytes as ASCII | Decoded name |
| --- | --- |
| `wfiefcvh.j497/emm` at `0x1403605C0` | `vehdebug-i386.dll` |
| `wfiefcvh.y97\x6075/emm` at `0x1403605E0` (`\x60` means a backtick) | `vehdebug-x86_64.dll` |

It calls `GetModuleHandleA` for the decoded names at `0x140252575` and `0x14025258E`. A module match sets object field `+0x308` to `13` and calls the reporting function `FUN_1401aa9f8` with reason `13`, provided that field was zero.

`FUN_1401a158c` enumerates processes with Toolhelp and matches the similarly encoded `cheatengine-x86_64.exe`. It is called at `0x140252602`. A matching process or Cheat Engine window sets field `+0x308` to `8` and reports reason `8` when the field was zero.

The report routine constructs a 56-byte payload with first byte `0x19` and the reason at offset `0x14`, then calls `FUN_14028569c` with message type `4`. These paths detect and report the tools. They do not directly call `ExitProcess`; server consequences were not tested.

## Confirmed live code-integrity check

Startup hashes a live executable code range through `FUN_14008c084`, adds a generated salt stored at `0x14040A72C`, and records the result at `0x14040A738` (write at `0x1400A2C86`). The range is derived from the PE optional header's `BaseOfCode` and `SizeOfCode`, with the start rounded down to a multiple of four.

`FUN_14008c084` starts at `0x55555555` and updates its 32-bit state for each byte as `(state << 5) + (state >> 27) + byte`, with wraparound. This is a rolling rotate/add checksum, not a cryptographic hash.

`FUN_1401aba60` repeats the check when the app counter returned by `FUN_1400077d8` has its low five bits clear. It compares the salted hash to the startup value at `0x1401ABC7F` and branches on a mismatch at `0x1401ABC81`. A mismatch or zero baseline sets `0x14040B384` to `1` at `0x1401ABC9B`, suppressing a subsequent processing call guarded by that flag. Under additional object/timing conditions it reports reason `10` through `FUN_1401aa9f8`.

Inference: software breakpoints or modifications inside the covered live code range can trigger this check. No breakpoint was planted, so this is a code-derived consequence, not an observed debugger session. A patch present before the startup baseline is computed is different from changing memory afterward.

## “Internal memory error 49” and the local quit path

The string at `0x14034A690` has one defined-string xref, `0x1401ABD1E`, in `FUN_1401aba60`. It is shown when `OpenMutexA(1, FALSE, "Growtopia")` at `0x1401ABBD0` fails. The failure branch is `0x1401ABBD9 -> 0x1401ABCFA`.

Before showing the dialog, it calls `FUN_1400a45c4` at `0x1401ABD0B`. That function logs `Exiting the app` and queues app event `6`. The WinMain event dispatch sends event `6` to `PostMessageA(game_window, WM_CLOSE, 0, 0)` at `0x14009A0AE`.

Thus this exact error is a mutex-presence/access check followed by a requested local quit. It is not a direct debugger-presence check. The previous multi-instance patch preserves mutex creation and this later check.

## Standard runtime code and bounded negative findings

The two `IsDebuggerPresent` calls are at `0x1402C9668` in `__scrt_fastfail` and `0x1402CD229` in `__acrt_call_reportfault`. Both functions are identified as Visual Studio 2015 runtime failure handling. They influence exception/reporting behavior after a failure, rather than implementing a confirmed game startup rule that exits solely because a debugger is attached.

The only matched direct `GS:[0x60]` load in the executable code section is in CRT `exit_or_terminate_process`, which tests a packaged-app PEB flag at offset `0xBC`, not `BeingDebugged`. Raw `RDTSC` and `INT 2D` byte candidates inside defined functions were checked against instruction boundaries and were false positives. One `INT 2D` byte candidate at `0x14017C38F` lies outside a defined function and was not established as executable anti-debug logic.

Thread suspension/context retrieval in `FUN_14015b9b4` is part of stack walking and crash reporting; copying debug-register fields in a context is not evidence of hardware-breakpoint detection.

The bounded import/string and caller searches did not find explicit `CheckRemoteDebuggerPresent`, `NtQueryInformationProcess`, `NtSetInformationThread` / `ThreadHideFromDebugger`, or a confirmed game-specific “debugger attached -> immediate quit” path. This does not rule out indirect/encoded checks elsewhere or behavior in dependency DLLs. Dependency DLL internals and server enforcement were outside this pass.
