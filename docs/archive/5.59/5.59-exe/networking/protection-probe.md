# Protection API probe, 2026-10-13

The elevated diagnostic reverified PID 36640, the exact executable, image size,
module base `0x140000000`, and all three original entry fingerprints.
`GetProcessMitigationPolicy(ProcessDynamicCodePolicy)` returned flags zero.
The hook pages were committed `MEM_IMAGE` mappings with current protection
`0x20` (execute/read) and allocation protection `0x80` (execute/copy-on-write).

For the five-byte range at peer-send entry `0x1412a1a90`, external documented
`VirtualProtectEx` calls succeeded for both `0x40` (execute/read/write) and
`0x80` (execute/copy-on-write). Each success was immediately restored to the
original `0x20`. The 32-byte instruction fingerprint remained unchanged; no
instruction or payload bytes were written.

Thus this mapping permits the tested transitions through the external API
path. Earlier logger activation failed with MinHook `MH_ERROR_MEMORY_PROTECT`
using `VirtualProtect` inside the target. The difference supports investigating
API-path differences but does not prove interception or identify a protection
vendor. There is no observed dynamic-code policy to disable.

The local MinHook adaptation now uses `VirtualProtectEx(GetCurrentProcess(), ...)`
for patch protection and restoration. It changes neither process mitigations
nor the original executable file. The `build-api` DLL passed the native fixture
and integrity validator: six records, 300034 payload bytes, zero drops, invalid
records or write errors. Live attachment remains to be verified in a fresh client.

`admin-diagnostics.ps1 -ProbeProtection` explicitly enables the reversible
protection probe. Without that switch it only reads metadata and instruction
bytes. Transcripts stay outside Git under the local analysis directory.

API semantics were checked against Microsoft's
[VirtualProtect documentation](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtualprotect)
and
[GetProcessMitigationPolicy documentation](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocessmitigationpolicy),
with enum values and field widths corroborated by installed Windows headers.

## Explicit-process API inside the client

The user restarted the client at the main menu. On verified PID 16456, the
`build-api` DLL using `VirtualProtectEx(GetCurrentProcess(), ...)` still failed
with MinHook `MH_ERROR_MEMORY_PROTECT` and recorded last-error 5. The session
ended with zero records. External success therefore did not transfer to this
in-process call path. Attribution remains unresolved.

## External ownership of the protection transition

The next controller revision makes the three verified five-byte hook ranges
temporarily RWX through external `VirtualProtectEx`, calls the observer control
export, and restores protections in reverse order after completion. Reverse
order also handles the two receive entries sharing one page. On a remote-call
timeout, protections are retained for inspection to avoid racing a pending code
write. No process mitigation or supplied executable file is changed.

The local MinHook adaptation skips a protection API call only when
`VirtualQuery` verifies the whole patch range is already committed and exactly
RWX. Otherwise it uses its normal explicit-process protection call. The fixture
now has `--external-protection` coverage for the former branch, including hook
activation, packet copies, hook removal and verification that original page
protections were restored. Both fixture modes and Windows PowerShell 5.1 native
controller smoke checks pass. Live attachment remains outstanding.

## Live activation succeeded

After another user-operated restart, the exact client was reverified as PID
35708, module base `0x140000000`. The external-transition controller returned
`Observer Start completed` and `Temporary hook-page protections restored` at
2026-10-13 21:09:49 UTC. This verifies the controller's activation and restoration
calls succeeded; it does not independently identify why the in-process calls
were denied. Initial idle statistics were zero written/dropped/invalid/errors.
The capture session is `20261013T210949611Z-pid35708` in the local analysis
directory. User-operated login/world traffic validation is the next acceptance
step; activation alone does not establish complete packet coverage.

The user attempted login, reported that login failed, and deferred gameplay
validation to another day. The active logger recorded 13 records: five TX
packets (two application type 2, three type 3), six RX packets (two type 1,
four type 3), and two connection events. Counters showed zero dropped records,
invalid records or write errors. This confirms real bidirectional capture at
the recovered boundaries, including plausible application-type values.
Successful login, world entry, movement and tile interactions remain untested.
The user attributes the login failure to the server; this capture has not yet
independently established the cause. Clean Stop verification is pending the
administrator UAC prompt. Raw payloads remain outside Git.
