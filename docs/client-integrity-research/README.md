# Windows 2.994 live-code integrity and packet observer

Static investigation, 2026-10-14. Confirmed Ghidra project
`GrowtopiaReversal-v2.994`, program `/WindowsGame/Growtopia v2-994/Growtopia.exe`,
x86-64 Windows, image base `0x140000000`. Source SHA256:
`924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`.
No client/server was launched or attached and no live memory was read or written.
REA skill supplied the workflow; Ghidra MCP returned decompilation/assembly.
Xrefs and comment access used the connected bridge's advertised HTTP schema,
discovered at `http://127.0.0.1:8089/mcp/schema`. Addresses below are static VAs.

## Findings

The user's recollection is substantially correct: changing loaded executable
code after startup can trigger a client-integrity report to the server.
The literal `Internal memory error 49` is a distinct mutex failure branch in
the same update function, rather than the checksum failure's message.

| Evidence | Meaning |
| --- | --- |
| String `14034a690`; sole defined-string xref `1401abd1e` in `1401aba60` | Locates both checks |
| `1401abbd0`, `1401abbd6`, `1401abbd9` | `OpenMutexA(1, false, "Growtopia")`, `TEST RAX,RAX`, `JZ 1401abcfa` |
| `1401abcfa` through `1401abd30` | Calls application helper `1400a45c4` and displays error 49 through `MessageBoxA`; helper queues a local message with value 6 |
| `1401abc42` / `1401abc44` | `TEST AL,0x1f` and conditional skip; getter `1400077d8` reads app `+0x2f4`. Check runs when low five bits are zero; this is not established as a wall-clock interval |
| `1401abc6e` | Hashes the loaded code range with `14008c084` |
| `1401abc73` through `1401abc85` | Adds startup salt; compares with stored baseline; failure if different OR stored baseline is zero |
| `1401abc9b` | Latches global `14040b384` to 1; its earlier read at `1401abade` suppresses the renderer update call at `1401abb2a` |
| `1401abcad` through `1401abcc0` | Requires non-null GameLogic `+0x180` and time gate `1402470e0` before reporting |
| `1401abcf3` | Calls `1401aa9f8` with two zero vec2 values, discriminator 10 and final argument 0 |

## Baseline and covered bytes

Startup `1400a29fc`, assembly `1400a2c40..1400a2c86`, obtains the main module,
stores a salt from `14008c41c(30000)` at `14040a72c`, hashes the loaded code,
then stores hash + salt at `14040a738`. This is a comparison against the
startup memory baseline, not a fresh comparison with a disk file.

Both startup and update take `e_lfanew` at module+0x3c, code start from
NT-header+0x2c (`BaseOfCode`, rounded down to a multiple of four), and length
from NT-header+0x1c (`SizeOfCode`). Read-only inspection of the supplied PE
confirms RVA `[0x1000, 0x31f800)`, length 3,270,656 bytes: the `.text` raw size.
Hash `14008c084` starts at `0x55555555`, repeatedly performs a 32-bit
rotate-left by five and adds the next unsigned byte (wrapping).

An entry-point detour inside this range installed after baseline capture changes
the hash input and can cause a mismatch. Hash collisions are possible. Added DLL
allocations and arbitrary heap writes are not themselves part of this specific
range check. Do not generalize it to every kind of process-memory modification.

## Report packet

`1401aa9f8` clears a 56-byte body, writes subtype `0x19` at body+0,
the final argument (zero here) at +8, discriminator `10` at +0x14,
and the two zero vec2 values at +0x18 and +0x20. Assembly confirms these offsets.
It invokes `14028569c(4, body, 56, 0, peer, 1)`.
That sender prefixes the outer type 4, allocates a 61-byte ENet packet,
copies the 56-byte body after the four-byte type, and calls `1400705d8`
(ENet peer send) on channel zero. The additional allocated trailing byte's
value is not established here. Send flag is 1. Sender needs a non-null peer;
ENet also checks connection state. Static analysis proves an attempted report
path, not actual delivery, server interpretation, sanctions or bans.
The subtype helper has other callers/reasons; subtype `0x19` alone does not
uniquely identify a code-integrity violation.

## Relation to this repository's listener and patched reference

`tools/packet-capture/` explicitly targets **5.59**, SHA256
`ff625e60b9ef38d9c56b3d7bdc0d83a3560341627ea67b7cc0b482855d1544ea`.
`logger.cpp` creates/enables three MinHook hooks for ENet send/service/check.
`vendor/minhook/src/hook.c::EnableHookLL` writes executable jump instructions;
`capture.ps1` allocates remote memory, writes arguments, loads the DLL, and
temporarily changes hook-page protection. Packet payload preservation is
separate from executable-memory integrity. Restoring protection does not
restore hooked instruction bytes while capture remains active.

This pass establishes the **2.994** mechanism, not the corresponding mechanism
or detection outcome in 5.59. Those require analysis of that executable.

The already-existing `tools/patch_debuggable.py` documents skipping this check.
Read-only byte verification confirms the existing
`patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe` actually contains
that skip. No new executable patch was made. Consequently that patched reference
cannot demonstrate the original checksum-report path unchanged.

## Retained evidence and remaining gaps

`evidence/` retains update decompilation/assembly, startup decompilation and
focused hash assembly, report-helper assembly, helper/sender decompilation,
and exact PE range plus existing-patch hashes/bytes. Run
`python docs/client-integrity-research/inspect_reference.py` for the read-only
file audit. Verified listing annotations are saved in the existing Ghidra program.

No live report was induced or captured. Timing cadence, server response, other
protection mechanisms, and the equivalent 5.59 checks remain unverified. No
claim of complete anti-tamper coverage or native runtime parity is made.
