# Networking rewrite: private-server handshake

2026-10-09. First implementation slice in the existing Rust/Bevy title client.
This is the start of the networking milestone, not a playable world or a claim
of complete Windows 2.994 network parity.

The subsequent [item-validation milestone](item-validation-milestone.md) extends
this historical slice through cached/downloaded database validation. Its current
probe stops at ItemsValidated; the ItemGate behavior below records the earlier
implementation.

## Implemented behavior

`title-client/src/network/mod.rs` owns an ENet host using `rusty_enet` 0.4.0
(upstream ENet 1.3.18 port, MIT). It configures one peer, two channels, unlimited
bandwidth, CRC32, range coding and connect data zero. Bevy polls nonblocking
service events, with a maximum of 64 events per frame. RAII releases packets,
peer and host. Leaving the page, Cancel, Escape and process exit close the peer.

`network/session.rs` keeps transport connection separate from application
login: Connecting -> AwaitHello -> AwaitAcceptance -> ItemGate. Only type 1
hello after CONNECT emits the reliable type 2 guest login on channel zero.
Repeated hello does not send duplicate login. The payload advertises protocol
63 and game_version 2.994. Acceptance recognizes only the verified
`OnSuperMainStartAcceptLogonHrdxs47254722215a` callback and requires its item hash
to be a uint32. Global callbacks honor positive delays. Entity callbacks are
not dispatched. Rejection/logoff, disconnect, malformed supported packets,
timeout and an unsupported redirect are explicit states. Server log text can
be shown in the menu, capped at 512 bytes; probes log only local state labels.

`network/wire.rs` validates the four-byte envelope, 56-byte update header,
extension flag/length and six-slot VariantList. Native strings are retained as
bytes. Packet header offsets and minimum-length behavior come from Windows:
surplus framing bytes are ignored; the extension length is ignored when flag
8 is absent. Sparse VariantList indices are accepted within the six slots.
Bounds, duplicate-slot rejection, a 16 MiB application limit and a 64-entry
delayed-callback queue with at most 64 KiB per callback are rewrite safety
policies, not recovered constants.

The title Connect action uses `--server IP:PORT`, validates a guest name, and
displays status in the existing message panel. GrowID is refused for this
slice; saved account credentials are never passed to the transport.
`--network-probe --server IP:PORT` exercises the same connection without
reading assets/saves or opening Bevy, and exits zero only at ItemGate.

## Source-to-binary provenance

The current Ghidra project target was confirmed as `/WindowsGame/Growtopia
v2-994/Growtopia.exe`, x86:LE:64, PE, image base `140000000`. Existing Windows
evidence from `server-connection-research.md` was reused. New decompilation of
`140099300` verified the VariantList wire tags and indexed slots. A verified
`networking-rewrite` bookmark was saved at that address in `Growtopia.exe`.
The native client was not executed or debugged during this implementation.

| Source | Windows evidence | What it establishes |
|---|---|---|
| `network/mod.rs` | `1401c54c4`, `1401c5778`, `winclient-1401c54c4.c`, `initasm.json`, `winevent-1401c5778.c` | Host parameters, checksum/compression, asynchronous events, 10 s connect deadline |
| `network/session.rs` | `1401c5c08`, `winlogin-1401c5c08.c` | Hello before login, envelope types, name/protocol/version fields |
| `network/wire.rs` | `14028503c`, `14028582c`, `winevent-14028582c.c`, `senderasm.json`, `packetcreate.c`, `alloc.c` | Reliable channel 0 sender, header/extension rules, unwritten trailer |
| `network/wire.rs` | `140099300`, new `variants-140099300.c`; caller `1401a66b8` | Indexed typed variant serialization and six-slot destination |
| `network/session.rs` | `1401adfd8`, `handlers-1401adfd8.c`, `1402c49ac` | Acceptance callback uint item hash and item/media gate |

Upstream API documentation was fetched through Context7 `/lsalzman/enet`;
that establishes library interpretation only. Context7 did not resolve a
dedicated rusty_enet package. Its downloaded 0.4.0 source and README were used
for the Rust API and port version, including HostSettings, Event, Packet,
CRC32 and RangeCoder. No Android ABI/layout assumptions were transferred.

## Validation and coverage

The initial 11-test suite passed, including five networking tests covering
truncated frames, extension boundaries/flags, sparse/duplicate variant indices,
unknown tags, oversized string declarations, text framing, application hello
ordering, delayed acceptance, rejection, disconnect and synthetic timeout.
Original asset/save tests remained passing. Additional checks and their exact
results are recorded in the sanitized evidence ledger alongside this report.
The final Bevy menu smoke check reached acceptance and displayed the item gate;
the isolated test server was stopped afterward. A strict Clippy run reported
13 existing title-code lint errors (constant chunks, argument counts and
collapsible if statements in assets/render/runtime/save); none were reported
in the new networking modules. This slice does not refactor those unrelated
title routines.

The replacement's headless probe connected to an isolated copy of the supplied
`login-listener-items.exe` at loopback UDP 17194, HTTP disabled, with
`items-legacy-avatar.dat` read unchanged. Both checksum and range coding were
enabled. The server log recorded CONNECT channels=2 data=0, a five-byte hello,
reliable/channel-0 type-2 login (74 bytes), protocol 63, version 2.994 and
synthetic guest `RewriteProbe`. It sent the six-variant 2.994 acceptance callback
(160 bytes) with fixture item hash 1740554172. The Rust probe decoded it, reached
ItemGate and exited zero. The server subsequently recorded disconnect.

This is runtime evidence of interoperability with this C++ fixture through
acceptance. It does not establish that its legacy item database matches the
2.994 reader, that an actual frame used compression, or that upstream ENet is
fully interchangeable with the bundled Windows transport. The server is not
the original-client protocol authority. The original server directory, data
and logs were not modified: a separate executable copy writes validation logs.

`title-client/scripts/network-smoke.ps1` repeats the isolated C++ fixture check
and optionally exercises menu Connect in a Bevy window. It uses synthetic guest
names, a new validation directory, an occupied-port guard and cleanup of only
the process it created. Logs are ignored build/validation outputs; the concise
checked-in evidence ledger contains no account credentials or machine IDs.

## Explicit limitations and next slice

The guest payload intentionally includes only requestedName, protocol,
game_version and a fixed country `us`. Native field ordering, locale/device
identity, machine/executable hashes, GDPR/age and account/reconnect branches
remain unported. The allocated native trailer is unwritten; the rewrite sends
a deterministic NUL instead of reproducing uninitialized memory. Name rules
and the 10 s application hello/acceptance deadlines are implementation policies.
Only the 10 s transport connection deadline is established in the native flow.

No HTTP discovery/TLS, redirect transfer, 30 s native reconnect lifecycle,
items cache/download parser, required-media completion, enter_game, world
join/data, inventory, spawn or gameplay is implemented by this slice. ItemGate
retains the server hash and stops; it does not pretend that acceptance means
the client can enter a world. The existing `dist/Growtopia.exe` has not been
replaced; build the current source to use networking.

Next, recover the Windows item reader and download completion -> enter_game
sequence, establish a valid 2.994 item fixture, and compare the prescribed
patched original client's handshake/callback order with this implementation.
Then implement the item/media gate, followed by redirect/world selection.
Original-client packet captures, debugger correlation and all bundled ENet
custom wire changes remain unresolved.
