# Growtopia 5.62: ENet layouts and live logger validation

Validation date: 2026-12-13. Target PID 25072,
`%LOCALAPPDATA%\Growtopia\Growtopia.exe`, module base
`0x140000000`, image size 72,552,448, SHA256
`04b009110c620db5e935744ddb7b94834bd0683f1a2630d8f6fee71817771321`.
The pre-rename `build-filter/gt559_logger.dll` tested in this session had SHA256
`bdea55fbaf3c326797f1dc40ad93a571a571b1c5a1813bf8eb508d670ebb8cd3`.
The later source/artifact rename produces `gt562_logger.dll`; that renamed
binary passed the fixture but was not live-retested.
Cheat Engine MCP supplied read-only live disassembly and memory reads. The
existing elevated capture controller performed the explicitly requested DLL
Start and Stop. No executable file was patched.

Aggregate results are retained in
[evidence/current-build-validation-20261213.json](evidence/current-build-validation-20261213.json).
Raw payloads remain outside Git beneath `%LOCALAPPDATA%\GrowtopiaRewrite\analysis`.

## Current ENet addresses

| Boundary | Current VA | RVA |
| --- | --- | --- |
| Host connect | `1412fad70` | `0x12fad70` |
| Packet create | `1412fb4b0` | `0x12fb4b0` |
| Packet destroy | `1412fb560` | `0x12fb560` |
| Peer receive | `1412fc2d0` | `0x12fc2d0` |
| Peer send | `1412fc720` | `0x12fc720` |
| Host check events | `1412fccc0` | `0x12fccc0` |
| Host service | `1412fcd10` | `0x12fcd10` |
| Event dispatch | `1412fd740` | `0x12fd740` |

The four logger target fingerprints matched exactly once in the attached
process. These current addresses replace the historical old-build values in
the parent document for this executable only.

## Layouts re-established from current instructions

| Structure | Fields and current instruction evidence |
| --- | --- |
| Packet, 48 bytes | refcount u64 +0; flags u32 +8; data pointer +0x10; length u64 +0x18; free callback +0x20; user data +0x28. Packet create requests `0x30` bytes and writes all six fields. Peer send increments/reads +0, reads flags +8 and length +0x18. Packet destroy reads callback +0x20, flags +8 and data +0x10. |
| Event, 32 bytes | type u32 +0; peer pointer +8; channel byte +0x10; event data u32 +0x14; packet pointer +0x18. Host service/check clear type, peer and packet. Event dispatch writes type, peer, event data and packet. Peer receive writes the channel through the supplied event+0x10 pointer. |
| Peer, selected fields | connect ID u32 +0x1c; IPv4 bytes +0x24; host-order port u16 +0x28; state u32 +0x38; channel count +0x48. Host connect writes +0x1c and copies the complete eight-byte address record to +0x24. Peer send reads state and channel count. |

No `capture_abi.h` field changes were required: the inherited layouts match
this build. The earlier report-sender inspection independently confirmed packet
data +0x10 and the type-4/subtype-0x19 report format.

## Fixture and build checks

All six existing build directories were regenerated with the current profile;
only `build-filter` was injected. The filtered fixture passed actual MinHook
installation, accepted/rejected/empty sends, copying before free, nested receive
deduplication, connect/disconnect events, last-error preservation, all-reason
integrity suppression, shared-packet ownership, clean Stop, and external
protection ownership/restoration. Its 13 records contained 11 packets and two
events, with zero drops, invalid records or write errors and four suppressed
integrity reports. PowerShell 5.1 controller self-checks also passed.

## Live Start, traffic and Stop

Elevated Check verified PID 25072 and base `0x140000000` without modification.
Start completed at `20261213T042058918Z`; temporary hook-page protections were
restored. The capture session is `20261213T042059707Z-pid25072`.

The stopped session passed `inspect_capture.py` record/blob integrity checks:

| Metric | Result |
| --- | ---: |
| Packet records | 67 |
| Connection events | 5 |
| RX / TX packets | 55 / 12 |
| Payload bytes | 32,740 |
| Application types observed | 1, 2, 3, 4, 6, 7 |
| Dropped / invalid / write errors | 0 / 0 / 0 |
| Suppressed integrity reports | 0 |
| Payload SHA256 | `871b4e9332c8e222e3dde8d4fb29532f46ce3a84c4813d8b92600a05895c9cef` |

Four connection identities had readable, plausible IPv4/port/connect-ID triples,
providing live corroboration of the peer offsets. Type-4 subtype inspection
found no `0x19` packet in this session. Therefore live suppression was **not**
exercised; its coverage remains the synthetic all-reason fixture, not a claim
that a live report was blocked.

Stop completed at `20261213T042153380Z`. The controller restored temporary
protections and verified all three original 32-byte hook fingerprints. CE
independently read the same original bytes afterward. The DLL remains resident
until client exit by design; a new capture in that process is not permitted.

This establishes real RX/TX capture and clean restoration on the current build.
It does not establish complete protocol coverage, absence of other integrity
reporting, server-side detection outcomes, or safety of future builds.
