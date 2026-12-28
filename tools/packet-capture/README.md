tldr:
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\capture\run-capture-admin.ps1

# Growtopia 5.63 packet logger, integrity-report filter and runtime patch observer

Experimental Windows x64 application-packet interceptor and in-memory integrity
patch loader for the exact executable SHA-256
`a1cfae9542e76f3da536eaddd664a693f937c673b6129c74fd46bd75032d66b2`
(image size 59,916,288 bytes, preferred base `0x140000000`). This is separate
from the Rust 2.994 reconstruction. Commit `9e13bc2` retargeted the logger from
5.62 to 5.63; [migration.md](migration.md) retains the earlier 5.59 → 5.62
validation history. Exact 5.63 patch analysis, provenance and remaining
live-verification gaps are in
[docs/research/5.63-integrity-patches.md](../../docs/research/5.63-integrity-patches.md)
and
[docs/evidence/5.63-integrity-patches/evidence.json](../../docs/evidence/5.63-integrity-patches/evidence.json).

The logger intercepts packets at the recovered `enet_peer_send`,
`enet_host_service`, and `enet_host_check_events` boundaries. It preserves
arguments, return values and Windows last-error state and calls the original
functions for ordinary traffic. **Outgoing type-4/subtype-0x19
`NET_GAME_PACKET_APP_INTEGRITY_FAIL` packets are suppressed**, for every reason
code. They are recorded locally with `suppressed:true` and counted separately
as `suppressed_integrity`; they are not passed to ENet. The hook returns success
and preserves entry last-error, destroys an unreferenced suppressed packet with
the recovered native ENet packet destructor, and leaves existing shared packet
references intact. Classification uses only the readable five-byte prefix and
continues even if logging fails or the capture queue drops a record. Other
outgoing types/subtypes and all incoming traffic retain their original behavior.
Receive packets are copied after ENet returns an event, before the game can
destroy its packet. A shared thread-local depth guard avoids duplicate events
when the receive APIs nest.

## In-memory 5.63 integrity patches

When `Gt562Start` runs in the native 5.63 process, it first verifies all five
exact code contexts from the 5.63 runtime dump, then applies five in-memory byte
patches. The supplied executable and assets on disk are never modified. Other
threads are suspended while the bytes are replaced and while they are restored;
all patch decoding and allocations happen before the freeze.

| Patch | Address | Change | Effect |
| --- | --- | --- | --- |
| `error_49_mutex_bypass` | `0x1405629db` | `0f8485000000` → `eb0490909090` | Skip the null-mutex `Internal memory error 49` exit/message-box branch; continue through the normal success path. |
| `code_modified_guard_bypass` | `0x1405627ac` | `7572` → `9090` | Do not skip `WorldRenderer::OnUpdate` when the code-modified flag is nonzero. |
| `cheat_engine_tool_scan_bypass` | `0x1405059d5` | `7454` → `eb54` | Always skip the Cheat Engine window detection/report branch in `NetAvatar::DataUpdate`. |
| `veh_debugger_tool_scan_bypass` | `0x140505d8c` | `83be` → `eb52` | Skip the VEH debugger-DLL report block in `NetAvatar::DataUpdate`. |
| `process_scanner_bypass` | `0x1409fc130` | `48895c` → `31c0c3` | Make the Toolhelp process scanner return `false` before scanning or reporting. |

Fingerprint mismatch or write failure returns status `26` and writes
`patch-error.json`; partial application is rolled back. `Gt562Stop` restores
the original bytes in reverse after disabling the packet hooks, and returns
`35` if restoration fails. Fixture mode applies no native patches. Successful
session headers in `events.jsonl` list the applied patch names under
`local_integrity_patches`; fixture sessions list an empty array.

These patches cover the statically recovered local checks in 5.63. They do not
prove that every possible integrity-report writer has been found: the writer of
the code-modified flag and a separate 5.63 reason-10 path remain unresolved, as
documented in the research note. Any outgoing subtype-`0x19` report that does
get sent is still suppressed at `enet_peer_send`.

## Current verification

2026-12-28: the current source was rebuilt to
`build-filter/gt562_logger.dll`, SHA-256
`8e40ce55190acc1460e82ce246ada19a9b5ac251e6c6e5111cd990664197b6c0`, and
`build-filter/capture-profile.json` format 2.

- `gt562_capture_fixture.exe` passed both normally and with
  `--external-protection`, including the patch-engine regression test
  (fingerprint rejection, executable-page apply/readback, duplicate-apply
  rejection, original protection restore, and byte restoration).
- `inspect_capture.py --fixture` validated both captures: 11 packets, 2 events,
  `suppressed_integrity=4`, no dropped/invalid/write-error records.
- `scripts/capture/smoke-controller.ps1` passed under Windows PowerShell 5.1.
- `tools/packet-capture/verify_patch_profile.py` verified the profile format,
  executable and snapshot identities, all five patch contexts/original/patched
  bytes, the packet-destructor fingerprint, all three hook fingerprints, and
  that `logger.cpp` contains the corresponding fingerprint strings.

**No live 5.63 client session has been run with these patches yet.** Static
snapshot verification and fixture tests do not prove that the error-49 dialog
is gone, that tool scanners no longer trigger, that the code-modified flag never
gets set, or how the server responds. The older 5.59 and 5.62 live sessions
validate the hook/filter infrastructure and retain their reports in
`docs/archive/5.59/5.59-exe/networking/`; they are not live 5.63 evidence. The
earlier 5.62 renamed DLL was not live-retested either.

The logger opens a console on Start (or reuses an attached console). Each
captured RX/TX packet is printed by the writer thread, with direction, channel,
size, application type, game subtype and a text or hexadecimal body preview of
up to 512 bytes. Complete payloads remain in `packets.bin`. Suppressed integrity
reports are labeled `SUPPRESSED_APP_INTEGRITY_FAIL`. Stop prints a status line;
use the controller to stop capture. The close menu is disabled on a console
created by the logger because closing the game's console can terminate the
attached game.

## Build and local fixture

The build uses CMake/Ninja and the installed MSYS2 UCRT64 GCC toolchain.
Run from the repository root:

```powershell
& .\scripts\capture\build.ps1
Push-Location .\tools\packet-capture\build-filter
try { .\gt562_capture_fixture.exe --external-protection } finally { Pop-Location }
python .\tools\packet-capture\inspect_capture.py '<printed fixture folder>' --fixture
python .\tools\packet-capture\verify_patch_profile.py
& "$env:WINDIR\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -File .\scripts\capture\smoke-controller.ps1
```

`build.ps1 -BuildDirectory <absolute directory>` supports a separate build
while an earlier DLL remains loaded. Each build writes its DLL hash, hook
fingerprints, packet-destructor fingerprint and exact patch descriptors to an
adjacent `capture-profile.json`. The controller reads that adjacent manifest
when `-DllPath` is provided. The packet-destructor provenance is the recovered
5.63 function at `0x140d43b10` (calls the packet free callback and the game's
own allocator/free functions); the filter avoids freeing packets with existing
queued references. The synthetic fixture covers all-reason suppression,
short/ordinary packet boundaries, native ownership handling, copying before
payload destruction, a 300,000-byte receive, nested receive deduplication,
connect/disconnect events, last-error preservation, restored sender after Stop,
patch-engine round trips and external page-protection restoration.

## Administrator control

For a complete self-elevating session, start the verified client normally and
run this from ordinary PowerShell:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\capture\run-capture-admin.ps1
```

Approve the UAC prompt. The elevated window runs `Check`, then `Start`, and stays
open while the separate logger console prints live packets. Press Enter in the
elevated controller window to run `Stop` and restore the original hook and patch
bytes. Closing the logger console with its X button can terminate Growtopia.
The wrapper saves a transcript below
`%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.59-admin` (the directory name is
retained for compatibility).

`scripts/capture/admin-diagnostics.ps1` performs one-shot elevated read-only
checks. `scripts/capture/admin-capture.ps1 -Action Check|Start|Stop` invokes only
the capture controller using `build-filter\gt562_logger.dll`. Launch these
through normal Windows UAC with `Start-Process -Verb RunAs`; they save transcripts
below `%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.59-admin` and exit. There is no
persistent elevated command listener. A fresh elevated process is needed for
each action. The user approves any Windows UAC prompt.

For manual control in Administrator PowerShell:

```powershell
& .\scripts\capture\capture.ps1 -Action Check
# Defaults to the filtered build and its matching manifest.
& .\scripts\capture\capture.ps1 -Action Start
& .\scripts\capture\capture.ps1 -Action Stop
```

Do not retry Start in a process that already contains the logger. Stop retains
the DLL and trampolines until process exit; a subsequent capture requires a
fresh client process. The controller verifies process path, disk hash, live
module size/base, observer hash, original hook prefixes and patch contexts before
loading. It temporarily transitions hook and patch write pages to RWX alongside
the in-process patch loader, restores the previous protections after Start/Stop,
and verifies both hook prefixes and patch contexts after Stop. No original
executable on disk is patched, and the controller does not launch or terminate
the game. Authentication remains user-operated.

## Capture format and scope

Successful sessions write `events.jsonl` and concatenated exact payloads in
`packets.bin` beneath `%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.59-packets`
(the directory name is retained for compatibility). Records include blob
offset/length, direction, QPC timestamp, channel, packet flags, return code,
connection identity and recovered IPv4 peer endpoint. Application type is the
first little-endian u32 where present. Sequence is queue order, not a claim of
cross-thread causal ordering. `inspect_capture.py` checks a stopped capture's
record/blob integrity and reports aggregate counts without printing payloads.
The session header records `suppress_app_integrity_fail`,
`local_integrity_patches` and the profiled executable SHA-256.

This boundary covers ENet application packets and connection events, not HTTP,
TLS, UDP retransmissions or ENet control acknowledgements. Capture is bounded
to 64 MiB per packet and a 128 MiB/100,000-record queue; contention or capacity
pressure can drop records, and unreadable/oversize packets increment invalid
counts. Counters must be checked before claiming complete coverage. Performance
under real game traffic remains unverified. Raw sessions stay outside Git and
may contain login data; publish aggregate findings rather than raw captures.

Own source is MIT licensed. Vendored MinHook v1.3.4 is pinned to commit
`c3fcafdc10146beb5919319d0683e44e3c30d537`; its BSD license and HDE notices are
retained in `vendor/minhook`. The local `hook.c` adaptation uses
`VirtualProtectEx(GetCurrentProcess(), ...)` for patch protection and restoration,
and skips that call when the external controller already owns a verified RWX
transition. The controller restores the previous protections after control;
see `docs/archive/5.59/5.59-exe/networking/protection-probe.md` for evidence and
verification. MinGW builds link GCC runtime libraries statically; their
distribution terms include the GCC Runtime Library Exception. Windows system
DLLs remain runtime dependencies.
