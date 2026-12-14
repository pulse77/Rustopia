# Growtopia 5.59 Windows executable: initial static investigation

Investigation date: 2026-10-13. Scope: the Windows EXE only. The Android
library was not analyzed. This is a separate research pass; the 2.994
Rust/Bevy implementation and its behavior authority remain unchanged.

## Result

Follow-up: a user-captured full runtime dump now exposes the original code
section and useful networking strings. See [runtime-verification.md](runtime-verification.md).
The rest of this report retains the initial packed-file investigation and its
then-current limitations.

The supplied Windows image is substantially packed and its startup path is
obfuscated. The normal game code sections have **no raw file bytes**. A
focused static trace recovered the protected entry sequence, its encoded
stream pointer, the first computed handler destination, and the beginning of
that handler's operand decoding. These are useful protection-layer findings,
not recovered game/networking functions or a complete unpacker.

The evidence is consistent with a virtualized protection dispatcher, including
encoded relative handler targets and rolling decoding state. **VMProtect
vendor/version is not established.** Section names and absent signature strings
do not identify a protector. No original client was launched, no process was
attached, and no live memory or network traffic was collected.

## Artifact identity and tools

- Ghidra project: `Growtopia 5.59`, connected instance PID 35216, discovered
  bridge `http://127.0.0.1:8089` (historical session details, not fixed settings).
- Explicit program: `Growtopia.exe`, project path `/Growtopia.exe`.
- Source file: `%LOCALAPPDATA%\Growtopia\Growtopia.exe`.
- SHA-256: `ff625e60b9ef38d9c56b3d7bdc0d83a3560341627ea67b7cc0b482855d1544ea`.
- File length: 22,086,136 bytes; PE32+ AMD64; preferred image base `0x140000000`.
- Ghidra's stored import SHA-256 matches the current file hash. The project
  name and user identify this as 5.59; neither an exposed file-version record
  nor a plaintext `5.59` string independently established that version.
- Ghidra MCP supplied program identity, sections, imports, strings, entry
  assembly/decompilation, raw bytes and focused handler disassembly.
- The connected bridge's advertised HTTP schema supplied read-only bulk xrefs
  and assembly-context endpoints after loading the xref group did not expose
  those operations in this caller's tool map. See `evidence/bridge-schema.json`.
- Python standard-library scripts independently parsed the original file and
  reproduced the focused dispatch calculation. REA skill guidance was used;
  REA did not return a function dossier or these behavioral observations.

All VAs below are **static Ghidra/preferred-base addresses**, not runtime
addresses. Future live inspection must reverify process/module identity and
calculate `live_base + (static_VA - 0x140000000)`.

## Packed image layout

Selected sections, independently corroborated by PE headers and Ghidra:

| Section | RVA | Virtual size | Raw file size | Observation |
|---|---:|---:|---:|---|
| `.text` | `0x1000` | 29,491,456 | 0 | Original code unavailable in static file mapping |
| `.rdata` | `0x1c22000` | 6,224,328 | 0 | Original read-only data unavailable |
| `.data` | `0x2212000` | 3,366,516 | 0 | Original data has no raw bytes |
| `.pdata` | `0x2548000` | 1,188,060 | 0 | Original exception metadata has no raw bytes |
| `.xps0` | `0x266e000` | 6,901,716 | 0 | Additional executable region, uninitialized in Ghidra |
| `.xps1` | `0x2d03000` | 352 | 512 | Small initialized region containing exposed import slots/TLS data |
| `.xps2` | `0x2d04000` | 22,036,160 | 22,036,480 | Initialized executable region containing protected entry and encoded data |

The PE entry is RVA `0x32e2f9b`, VA `0x1432e2f9b`, file offset 6,157,723.
The `.xps2` raw section's measured Shannon entropy is approximately 7.90
bits/byte. Entropy supports the packing observation but does not distinguish
compression, encryption, and code/data mixtures.

There are 17 exposed imports, generally one per DLL, and only 38 defined
Ghidra strings. FMOD, FreeType, DirectInput, Anzu, windowing/OpenGL-related
imports, certificate cleanup and adapter enumeration remain visible. This is
an import surface inventory, not recovered subsystem behavior. The TLS
directory contains a null callback-array VA; no PE-declared TLS callbacks
were found. That does not exclude later dynamically constructed callbacks.

Ghidra reports 99,935 functions. Given the absent original sections, highly
obfuscated initialized region, overlapping/invalid instruction warnings and
missed computed targets, this count cannot be interpreted as 99,935 recovered
game routines. The decompiler reports `return 0` for the dispatcher while
assembly constructs a transfer target on the stack, illustrating why its
pseudocode is inadequate here.

## Recovered protected startup path

| Static VA | Recovered role | Evidence |
|---|---|---|
| `0x1432e2f9b` | PE entry, register/flags save, junk arithmetic, call | `entry-1.json` |
| `0x1432b2853` | Conditional branch to normal startup wrapper | `loader-1.json` |
| `0x1432e6264` | Restore entry state, write startup seed, enter dispatcher | `startup-assembly-context.json`, `bytes-0.json` |
| `0x142d1cec3` | Register/stack setup and encoded stream initialization | `vm-entry-assembly.json` |
| `0x142d1d038` | Read and decode first relative handler target | `vm-entry-assembly.json` |
| `0x142fbf3d5` | First statically derived handler | `first-handler-disassembly.json` |

The entry's `AND RDI,0x49967db5` necessarily clears SF: its positive mask
cannot leave bit 63 set. The subsequent LEA and CALL preserve those flags.
Thus the `JNS` at `0x1432b2853` selects `0x1432e6264` on this direct entry path.
That wrapper restores the saved RDI and flags, replaces the saved-register
slot with seed `0x0686244e`, adjusts RSP, and calls `0x142d1cec3`. Bytes after
this call must not automatically be interpreted as ordinary fall-through code.

Focused assembly folding explains the stream initialization:

1. In the dispatcher, `R8D=0x400; SHL R8,0x16` makes `R8=0x100000000`.
2. Constant register/index arithmetic selects the caller's seed slot. With
   dispatcher-entry stack pointer T, the `MOV R9D` at `0x142d1cf4f` reads
   `[T+8]`: after pushes, RSP is T-64 and the folded indexed displacement is
   `+0x48`. This is the wrapper's seed, not an inferred argument convention.
3. `ROL32(seed,3); DEC; ROL32(...,3); DEC; ROL32(...,1)` gives `0x431226f1`.
4. The intervening folding sets RAX=0 and the carry into `ADC R9,RAX` to zero;
   adding R8 yields stream VA **`0x1431226f1`**.
5. R8 is then set to that stream VA, establishing the initial decoding key.

The first stream dword is **`0x5700aa66`** (raw bytes `66 aa 00 57`). The
first handler displacement calculation, using unsigned 32-bit arithmetic, is:

```text
x = encoded_dword XOR low32(key) XOR 0x39aa2218 XOR 0xe134068c
x = -x
x = ROR32(x, 2)
x = BSWAP32(x)
x = -x - 1
target = 0x142d1d022 + sign_extend_32(x)
key = key XOR zero_extend_32(x)
```

The additional constant is obtained from the actual instructions:
`0xaaa0d487 + 0x36933205 = 0xe134068c`. The result is displacement
**`0x002a23b3`**, destination **`0x142fbf3d5`**, next stream pointer
`0x1431226f5`, and updated key `0x143380542`. Assembly constructs the target
on the stack and uses `RET 0x8`; it is not a conventional function return.
At this transfer, BP folds to `0x0484`, selecting the top stack slot; the carry
into `ADC R11,RCX` is zero after the preceding byte shift. The XOR into R8
occurs **before** sign extension of ECX, so its key update uses zero extension.

The destination was not a defined Ghidra instruction or function initially.
A focused 200-byte disassembly exposed coherent code there; no entire-image
reanalyze or broad repair was performed. Beginning of the handler:

```text
MOV EDI,0xed3ddd12
MOVZX ECX,DIL                     ; ECX = 0x12
MOV RAX,[RSI + RCX*8 - 0x90]      ; simplifies to [RSI]
MOVSX EBX,DI
MOVSX EDX,CL
MOVZX EDI,byte [R9 + RCX*2 - 0x24] ; simplifies to [R9]
XOR DIL,R8B                      ; begin decoding a byte operand
```

RSI is derived from the saved-state stack during entry. This supports a VM
state/operand interpretation, but the complete virtual instruction semantics,
handler set, packing algorithm and original entry point have not been recovered.
The arithmetic result is statically derived and corroborated with file/Ghidra
bytes; it is **not** a live observed execution path.

## Networking and ENet: attempted pivot and limits

The only exposed Winsock import is `WS2_32.dll` ordinal 101, identified by
Ghidra as `WSAAsyncSelect`, at IAT VA `0x142d03020`. This is not evidence that
ENet uses that API, or evidence of a sender/receiver implementation. The
exposed `GetAdaptersAddresses` import may serve several purposes; no
networking behavior was inferred from its presence.

The following bounded searches were completed:

- Ghidra defined strings for ENet, server discovery, login fields, redirect
  and accepted-logon callbacks, version and protector names: no matches.
- Ghidra function names containing `enet`: no matches.
- Full-file, case-sensitive ASCII and UTF-16LE literals for `enet`, `ENet`,
  `server_data.php`, `OnSendToServer`, `OnSuperMainStartAcceptLogon`,
  `tankIDName|`, `game_version|`, `sendto`, `recvfrom`, `WSASendTo`,
  `WSARecvFrom`, `getaddrinfo`, `WSAStartup`, and selected loader API names:
  no matches. Exact search list and counts are in `pe-inventory.json`.
- Static xrefs to the exposed Winsock IAT slot, its DLL-name string, and
  `GetVersionExA` IAT slot: none found. References to the dispatcher do exist.

These are searches of the **packed file/database**, not proof the APIs,
callbacks or ENet are absent from the running client. There is no defensible
5.59 host-create/service/send/receive address or packet-format finding yet.
The 2.994 research supplies candidate behavior to look for, not 5.59 offsets,
protocol constants, layouts or evidence. In particular, protocol 63, host
channel counts, CRC/range coding and packet sizes must not be carried over
without checking this version.

The highest-value next step is obtaining the initialized original code/data
and resolved imports from a verified 5.59 runtime image or an independently
unpacked artifact. Then locate socket send/receive callers and trace inward
to the client state machine and packet dispatch. If portions remain virtualized,
use those runtime anchors to target only consequential handlers. Static
continuation through the startup VM is possible but its complete decoding is
not yet implemented, and one recovered dispatch does not unpack the game.

The project's existing original-client launch instruction names only the
patched **2.994** reference executable. This pass therefore did not launch
5.59 or substitute the older reference as 5.59 evidence. A future 5.59 runtime
pass needs an explicit exception to that launch rule or a supplied unpacked
artifact. Neither runtime access nor an unpacked image was established here.

## Reproduction and retained changes

```powershell
python docs/evidence/5.59-exe/inspect_pe.py `
  "$env:LOCALAPPDATA\Growtopia\Growtopia.exe"
python docs/evidence/5.59-exe/decode_entry_dispatch.py `
  "$env:LOCALAPPDATA\Growtopia\Growtopia.exe"
```

Both scripts only read the target. `--output` optionally writes the requested
JSON report. The focused decoder rejects a different SHA-256 and verifies
the seed and handler prefix against raw file bytes. It is an arithmetic
reproduction, not a CPU emulator or an unpacker. It ran successfully against
the recorded target; selected stream/handler bytes also matched Ghidra reads.

Ghidra changes: focused handler disassembly and three provenance bookmarks
at entry, first dispatch read and first derived handler; `Growtopia.exe` was
saved. No speculative game-function names or prototypes were applied. No
supplied executable, asset, save, server data or Rust source was modified.

Evidence files retain the Ghidra results, bridge schema subset/context/xrefs,
PE inventory, decoder output and reproducible scripts. Helper scripts are
new MIT-licensed source under `evidence/LICENSE`. The executable is not
copied into the research output or committed.
