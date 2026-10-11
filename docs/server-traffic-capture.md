# Private Server Traffic Capture

The supplied C++ listener is instrumented to retain client messaging for later
Rust-client parity work. Gameplay policy is unchanged. Logging happens before
the existing dispatch/bounds checks, so unknown, rejected and malformed
application packets retain their complete bytes. Every server process gets a
new session directory; reconnects within a run get separate connection IDs.

## Play And Record

From the workspace root, open `run-server-2.994.bat`. It starts or reuses the
capture server on UDP `127.0.0.1:17091`, with discovery/assets on TCP port80,
then opens only `patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe`.
An existing reference-game instance is reused. Log in as a guest and enter TEST.
Existing listeners on other ports are preserved. An occupied capture/discovery
port is reported without replacing another listener.

Alternatively, start only the server:

```powershell
.\title-client\scripts\start-capture-server.ps1
```

Play normally: chat, punch foreground/background tiles, collect objects,
place ordinary and special items, use the wrench, return from dialogs, respawn,
exit/rejoin, and interact with another player where available. `/find name` and
`/give id amount` are supplied-fixture commands for obtaining items. To identify
an experiment later, send an ordinary chat message such as
`CAPTURE: trying player wrench` before the action.

The current fixture supports only part of the game's behavior. A special block
may be rejected, or wrenching may get no reply; that request and the diagnostic
are still recorded. Logging cannot make the native client show a dialog or emit
follow-up requests that require a server reply the fixture does not implement.

Stop the recording cleanly and keep all files:

```powershell
.\title-client\scripts\start-capture-server.ps1 -Stop
```

Starting it again begins a new server session and a new log directory. Restarting
resets this fixture's in-memory world/inventory according to its existing policy.
Closing/reopening only the client produces a new connection in the same server
log. `-Port` and `-HttpPort` select isolated endpoints; `-Rebuild` rebuilds when
the capture process is stopped. No native client is launched by the PowerShell
server script itself.

## Files And Format

Each run creates `GrowtopiaServer/server/logs/session-<UTC>-pid<PID>/`:

| File | Contents |
| --- | --- |
| `traffic.jsonl` | One JSON event per line, flushed after each event. |
| `server.log` | Existing readable diagnostics, now separated by run. |
| `inputs.json` | Launcher-generated absolute input paths, sizes and SHA-256 hashes for executable, source and item input. |
| `stop-request` | Marker requesting an orderly shutdown, if stopped through the script. |

Launcher stdout/stderr live in separate `logs/launch-.../` directories. Logs
and the supplied server remain excluded from Git. Full captures include chat,
credentials and identifiers exactly as received; use local test/guest accounts
and review/redact captures before publishing them.

JSONL records have a global `seq`, UTC timestamp, monotonic `elapsed_us`, event
type, and `cause_rx`. Replies, dispatch diagnostics and `request_done` carry the
sequence number of their triggering incoming packet. Timed broadcasts and
connection events have `cause_rx: 0`. This establishes synchronous dispatch
correlation, not attribution of later independently scheduled events.

ENet packet events include direction (`rx` or `tx_queued`), connection ID,
endpoint, channel, ENet flags, byte count and full `raw_hex`. There is no packet
sampling or unknown-packet filter. Incoming state snapshots include phase,
player ID/name/country, world, position, inventory wire bytes and respawn clock;
`request_done` retains state after handling. Connection IDs are assigned per
accepted connection, independently of a client-supplied netID.

Text decoding keeps the original text, trailing-NUL status and ordered lines,
including duplicate keys, empty keys and standalone lines. All JSON strings
use byte-preserving Latin-1 escaping: `text.encode('latin-1')` recovers the
original bytes, which can then be decoded as UTF-8 where appropriate. The
authoritative exact packet representation is always `bytes.fromhex(raw_hex)`.

Type4 updates retain all four small header bytes and every 32-bit word from
absolute packet offsets8 through56, interpreted as unsigned/signed integers
and floats. Frequently used fields are also labeled: netID, secondary ID,
flags, data, position, velocity, tile coordinates and extension length.
These aliases depend on subtype; a labeled position is not necessarily a
position for every subtype. Nonfinite float interpretations become JSON null;
the original bits remain present. Extended payloads and surplus framing bytes
are kept in `raw_hex`. Subtype1 variant lists decode supported strings,
integers, floats, vectors and rectangles; unsupported/malformed lists record a
decode error while retaining the exact bytes.

HTTP records retain every received chunk, assembled request, headers/query/body,
request ID, endpoint, and complete response plus socket bytes sent. The listener
now waits for a bounded Content-Length body (1MiB total input; 16KiB while waiting
for the header terminator; existing two-second socket timeout). Chunked HTTP
uploads are not decoded; actual bytes received are still captured. This local
discovery/media fixture does not accept arbitrary upload protocols.

Outgoing `tx_queued` means ENet accepted the packet into its send queue, not that
the client acknowledged, handled or displayed it. ENet wire datagrams, ACKs,
compression frames and packets dropped before delivery to the application are
outside this application capture. Server diagnostics explain current rejection
or unsupported handling, not official-server policy. Complete server capture
does not expose native client internal state or establish 1:1 protocol parity.

An orderly shutdown ends with `session_end`; missing that event indicates a
startup failure, interruption or abnormal exit. Capture write failure is
reported and stops the server to avoid silently continuing without evidence.
Flushes protect against ordinary process interruption, not power loss. Files
are not automatically deleted or rotated during a run.

## Source And Verification

The reusable integration is `title-client/server-patches/traffic-capture.patch`
plus the MIT-licensed `title-client/server-support/traffic_log.hpp`.
`apply-traffic-capture-server.ps1` applies the patch to the supplied source and
copies the header, checking applicability and respecting already applied edits.
The patch targets the current multiplayer/seed/hazard fixture. Source drift
is reported rather than reset. `start-capture-server.ps1` builds a separate
`login-listener-capture.exe`; source/assets/data and other running binaries
are not replaced. The supplied build already records vendored ENet's license.

The patch also repairs the existing synthetic probe's spawn-coordinate assertion
to compare numeric values instead of assuming integer string formatting. The
server's spawn coordinates and messages are unchanged.

Validation on 2026-10-11:

```powershell
.\GrowtopiaServer\server\build.ps1 -OutputPath "$PWD\GrowtopiaServer\server\login-listener-capture.exe"
python .\title-client\scripts\test-traffic-capture.py
```

The existing server self-tests passed. Two independent synthetic server runs
captured 116 packets through login, item transfer, TEST entry, progressive dirt
punching, pickup, placement, chat give/drop/pickup/trash, and world exit. Added
live ENet cases checked unknown application/subtype values, duplicate text keys,
UTF-8 byte preservation, signed coordinates, nonfinite floats, framing trailers,
variant values/unknown tags, oversized input and truncated headers. Checks
verified exact raw-byte recovery, valid JSON, sequence ordering, connections,
request/reply correlation, separate run files, split HTTP header/body delivery,
exact HTTP responses and graceful shutdown. Launcher start/reuse/stop checks and
forward/idempotent patch application passed, including Windows PowerShell 5.1.
These are synthetic fixture tests;
no native reference client was launched for this instrumentation verification.

After a native play session, analyze its actions, subtype/flag combinations,
variants and correlated responses against `title-client/src/network/`. Treat
captured Windows 2.994 requests as observed native behavior, and supplied-server
replies as fixture behavior. Recover missing interpretations from the Windows
binary and arrange matched native/Rust runtime checks before claiming parity.

The first user play recording has now been analyzed. See the
[messaging parity gaps and implementation queue](server-traffic-analysis/README.md),
with sanitized packet references and current Rust coverage.
