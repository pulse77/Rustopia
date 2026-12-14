tldr:
admin-capture.ps1 -Action Start
or
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tools/packet-capture\run-capture-admin.ps1

# Growtopia 5.62 packet logger and integrity-report filter

Experimental Windows x64 application-packet interceptor for the exact executable
SHA256 `04b009110c620db5e935744ddb7b94834bd0683f1a2630d8f6fee71817771321`.
This is separate from the Rust 2.994 reconstruction. See [migration.md](migration.md)
for the 5.59 → 5.62 retarget and validation history.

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
Receive packets are copied
after ENet returns an event, before the game can destroy its packet. A shared
thread-local depth guard avoids duplicate events when the receive APIs nest.

## Current verification

2026-12-13: the pre-rename `build-filter/gt559_logger.dll`, SHA256
`bdea55fbaf3c326797f1dc40ad93a571a571b1c5a1813bf8eb508d670ebb8cd3`,
passed the native fixture and a live Start/traffic/Stop session on PID 25072.
The session retained 67 real packets (55 RX, 12 TX) and five connection events,
with zero dropped, invalid or write-error records. Stop restored temporary page
protections and all three original hook fingerprints; Cheat Engine independently
confirmed the restored bytes. See
`docs/archive/5.59/5.59-exe/networking/current-build-validation.md`.

The subsequent source/artifact rename produces `build-filter/gt562_logger.dll`,
SHA256 `d360ac4110ea3bc41a739048381d9e10485fe8b802d66147f917123aa5ca0972`.
All six variants were rebuilt and their manifests verified. The renamed filtered
fixture and PowerShell 5.1 controller checks passed; the renamed DLL has not
been live-retested.

No subtype-0x19 packet occurred in that live session, so live suppression was
not exercised. The fixture covers all-reason suppression, short/ordinary packet
boundaries, native ownership handling and restored sender after Stop. This
filters one recovered application report family; it does not establish absence
of other reporting or server-side detection.

Current instructions re-verified every `Packet562`, `Event562` and selected peer
field used by the logger. No layout change was needed. All six existing build
directories were regenerated with the 5.62 names. Use `-DllPath` pointing to
`build-filter\gt562_logger.dll`; older DLLs already loaded into a client do not
acquire the current targets, names or filter automatically.

The logger opens a console on Start (or reuses an attached console). Each captured
RX/TX packet is printed by the writer thread, with direction, channel, size,
application type, game subtype and a text or hexadecimal body preview of up to
512 bytes. Complete payloads remain in `packets.bin`. Suppressed integrity reports
are labeled `SUPPRESSED_APP_INTEGRITY_FAIL`. Stop prints a status line; use the
controller to stop capture. The close menu is disabled on a console created by
the logger because closing the game's console can terminate the attached game.

The synthetic native fixture also passes actual MinHook installation, accepted
and rejected sends, empty packets, copying before payload destruction, a
300,000-byte receive, nested receive deduplication, connect/disconnect events,
last-error preservation and stopping/restoring the original functions. Windows
PowerShell 5.1 self-process controller tests pass.

Historical 2026-10-14 attempts on the older executable returned observer status
17 with `MH_ERROR_MEMORY_PROTECT`; the later external-transition controller
succeeded on PID 35708. Those results and the old-build addresses are retained
in `docs/archive/5.59/5.59-exe/networking/protection-probe.md`. Complete protocol coverage
remains unverified.

## Build and local fixture

The build uses CMake/Ninja and the installed MSYS2 UCRT64 GCC toolchain:

```powershell
& .\tools/packet-capture\build.ps1
Push-Location .\tools/packet-capture\build-filter
try { .\gt562_capture_fixture.exe --external-protection } finally { Pop-Location }
python .\tools/packet-capture\inspect_capture.py '<printed fixture folder>' --fixture
& "$env:WINDIR\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -File .\tools/packet-capture\smoke-controller.ps1
```

`build.ps1 -BuildDirectory <absolute directory>` supports a separate build while
an earlier DLL remains loaded. Each build writes its DLL hash and exact hook
fingerprints to an adjacent `capture-profile.json`. The controller reads that
adjacent manifest when `-DllPath` is provided.
The current manifest records the suppression policy and the recovered packet
destructor RVA/fingerprint. The DLL validates that additional fingerprint before
installing hooks. Destructor provenance: current Windows `1412fb560`, whose
body calls the packet free callback and the game's own allocator/free functions;
the filter avoids freeing packets with existing queued references.

## Administrator control

For a complete self-elevating session, start the verified client normally and
run this from ordinary PowerShell:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\tools/packet-capture\run-capture-admin.ps1
```

Approve the UAC prompt. The elevated window runs `Check`, then `Start`, and stays
open while the separate logger console prints live packets. Press Enter in the
elevated controller window to run `Stop` and restore the original hook bytes.
Closing the logger console with its X button can terminate Growtopia. The
wrapper saves a transcript below
`%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.59-admin`.

`admin-diagnostics.ps1` performs one-shot elevated read-only checks.
`admin-capture.ps1 -Action Check|Start|Stop` invokes only the capture controller
using `build-filter\gt562_logger.dll`. Launch these through normal Windows
UAC with `Start-Process -Verb RunAs`; they save transcripts below
`%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.59-admin` and exit. There is no
persistent elevated command listener. A fresh elevated process is needed for
each action. The user approves any Windows UAC prompt.

For manual control in Administrator PowerShell:

```powershell
& .\tools/packet-capture\capture.ps1 -Action Check
# Defaults to the filtered build and its matching manifest.
& .\tools/packet-capture\capture.ps1 -Action Start
& .\tools/packet-capture\capture.ps1 -Action Stop
```

Do not retry Start in a process that already contains the logger. Stop retains
the DLL and trampolines until process exit; a subsequent capture requires a
fresh client process. The controller verifies process path, disk hash, live
module size/base, observer hash and original instruction bytes before loading.
No original executable on disk is patched, and the controller does not launch
or terminate the game. Authentication remains user-operated.

## Capture format and scope

Successful sessions would write `events.jsonl` and concatenated exact payloads
in `packets.bin` beneath
`%LOCALAPPDATA%\GrowtopiaRewrite\analysis\5.59-packets`. Records include blob
offset/length, direction, QPC timestamp, channel, packet flags, return code,
connection identity and recovered IPv4 peer endpoint. Application type is the
first little-endian u32 where present. Sequence is queue order, not a claim of
cross-thread causal ordering. `inspect_capture.py` checks a stopped capture's
record/blob integrity and reports aggregate counts without printing payloads.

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
see `docs/archive/5.59/5.59-exe/networking/protection-probe.md` for evidence and verification.
MinGW builds link GCC runtime libraries statically;
their distribution terms include the GCC Runtime Library Exception. Windows
system DLLs remain runtime dependencies.
