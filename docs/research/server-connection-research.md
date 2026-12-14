# Windows 2.994 server connection research

Static investigation, 2026-10-08. This maps a bounded connection path for the next Rust/Bevy milestone. No original runtime was launched, no live-memory reading, and no network requests or credentials sent. The first playable target is a controlled/private server compatible with 2.994. The user identifies `GrowtopiaServer/server` as a limited working test server supporting login, world entry and block breaking, and authorizes later launch for validation. This pass did not run or independently verify it. The original Windows binary remains protocol authority; server behavior is a practical test fixture, not evidence of full client compatibility.

## Evidence and confidence

The existing Ghidra project exposes `Growtopia.exe` at `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`, x86-64 Windows, image base `140000000`, and `libgrowtopia.so` at `/com.rtsoft.growtopia_2.994.apk/lib/arm64-v8a/libgrowtopia.so`, AArch64. Explicit program arguments were used throughout. Android names guided discovery, while Windows calls/constants establish the findings below. Raw decompilation is under `evidence/server-connection/`; `.c` files are analysis outputs, not buildable source. Their warning blocks and unresolved types remain intact. Existing labels are retained; only a verified receive-function bookmark was added.

The configured Ghidra bridge URL was discovered from its MCP configuration. Installed bridge source advertises read-only `/get_xrefs_to`; those endpoints located the Windows functions from strings when the xref tools were absent from the callable map. Windows `Getting ... server address` at `14036f9d0` references `1402c3cf7` in `1402c3c54`; `tankIDName|` at `14034e490` references `1401c5f8f` in `1401c5c08`. These are static cross-references, not observed calls.

| Role | Windows address | Android discovery reference | Evidence |
|---|---|---|---|
| OnlineMenuOnConnect | `14020f64c` | `00a390f0` | winclient, android |
| InitConnection | `1402c3c54` | `009a188c` | wininit, android |
| ServerInfoHTTPFinish | `1402c5d04` | `0099fe88` | winfinish, android2 |
| ENetClient::Init | `1401c54c4` | `00a74d98` | winclient, andclient |
| ENetClient event update | `1401c5778` | name correspondence not needed | winevent |
| Receive/application login | `1401c5c08` | Android not separately matched | winlogin |
| GameLogic callback registrations | `1401a33a4` | Windows evidence | accept |
| Logon accepted callback | `1401adfd8` | Windows registration | handlers |
| ConnectOnLogonAccepted | `1402c49ac` | `009a3940` | cache, andaccept |
| Redirect callback OnSendToServer | `1401b031c` | Windows registration | handlers |
| Text/binary game dispatch | `1401a5bfc`, `1401a66b8` | Windows evidence | next |

## Recovered flow

1. Connect disables the OnlineMenu buttons, invokes save-settings routine `14020ee5c`, slides the menu out over 500 ms, schedules `OnDelete`, clears a client flag, and calls InitConnection. This pass does not independently audit every validation branch before this callback; reuse title evidence and investigate invalid-input behavior separately.
2. InitConnection creates a connection overlay and HTTPComponent, logs endpoint discovery, and posts `version`, `platform`, and `protocol`. Protocol is **63** (`0x3f`). The normal path is `growtopia/server_data.php`; alternate discovery uses `growtopia2.com`. Callback bindings are OnError -> `1402c4f70`, OnFinish -> `1402c5d04`, and OnStatusUpdate -> `1402c6578`. Component invocation is delayed 1000 ms. Exact transport scheme, certificate behavior and all default host selection branches need a dedicated HTTPComponent trace.
3. A server-override branch synthesizes `server|localhost\nport|16999\ntype|1\n` and schedules the same completion handler after 10 ms. Do not presume an override is presently enabled or alter the original settings to enable it without a separate task.
4. HTTP completion parses `server`, `port`, `maint`, `type`, plus beta equivalents. Nonempty maintenance text is logged instead of connecting. Beta selection and app override paths can replace the endpoint. Metadata is stored in an app setting and later read into login; exact raw keys obscured as DAT labels merit byte-level completion. Endpoint type is stored in app memory; its complete interpretation is unresolved.
5. Client Init destroys an old host, creates a host with one peer, two channels, and zero inbound/outbound bandwidth limits; sets CRC32; enables range coding; resolves the address; sets the 16-bit port; connects with two channels and data zero; flushes; enters state 1 and starts a **10,000 ms** deadline. Android supplies names for the same operations; Windows confirms arguments and corresponding call order. ABI check in `initasm.json`: before call `1401c55ad`, ECX=0, EDX=1, R8D=2, R9D=0 and stack argument `[RSP+0x20]=0`, proving both bandwidth arguments zero; before `1401c567f`, R8D=2 and R9D=0, proving channel count two and connect data zero.
6. Update drains service events with timeout zero. Event 1 enters client state 2 and clears the connect deadline. Event 2 enters state 3, with reconnect handling dependent on prior login flags. Event 3 dispatches the received packet and destroys it afterward. Connection timeout enters state 4, resets the peer and schedules OnReconnect after **30,000 ms**. State 5 suppresses incoming application dispatch. State labels beyond these observed transitions are not completely recovered.
7. **Transport CONNECT does not send the application login.** The receive handler waits for application message type **1**, then assembles login text and sends message type **2**. Account mode adds `tankIDName` and decoded `tankIDPass`; guest naming uses `requestedName`. Common fields include protocol 63, game_version, country, hash, mac, lmode, GDPR, player_age, metadata, and platform/device identity. Reconnect adds conditional user/token/doorID fields. Windows branches compute registry/machine identity and executable-derived hashes; this is consequential for replacement-client parity and has not been fully specified. Never use actual credentials as checked-in fixtures.
8. Text sender `14028503c` creates a reliable packet (flag 1), allocates text length + 5 bytes, writes a four-byte application type, copies text at byte 4, and sends on channel 0. Focused follow-up found no terminator write: packet creation `14007036c` allocates through `14006e66c`, whose default callback is `_malloc_base`; it copies payload only when the supplied data pointer is nonnull. Here the pointer is null, and the text copy `1402c9a10` copies exactly the string length. Sender assembly also contains no trailing-byte store. Consequently the byte at `4 + text_length` is uninitialized under the default allocator path, not a guaranteed NUL. A deterministic NUL in the rewrite would be an explicit sanitizing implementation choice; runtime captures must establish whether receiver behavior depends on it. Evidence: `packetcreate.c`, `alloc.c`, `senderasm.json`.
9. Logon acceptance arrives through the named callback `OnSuperMainStartAcceptLogonHrdxs47254722215a`, registered to `1401adfd8`. It extracts variants and calls `1402c49ac`. The latter reads cached `items.dat`, hashes its bytes against the server-supplied value, loads a matching database using `1402795a4`, and checks media files (`1402c4d2c`). A mismatch sends `action|refresh_item_data\n`. A later/reconnect branch sends `action|enter_game\n`. Thus items compatibility is a prerequisite for gameplay, even though the title milestone did not require it. Download completion -> enter-game sequencing remains partially traced.
10. `OnSendToServer` -> `1401b031c` extracts redirect endpoint/port/user/token data, sends a binary packet, processes pending events, stores reconnect identifiers and reinitializes ENet. The exact redirect variant indexing, delimiter bytes and transfer packet contents remain to be specified. Initial login success alone therefore does not establish world-entry coverage.

## Application packets and world boundary

Receive (`1401c5c08`) reads a native four-byte message type after rejecting packets shorter than four bytes. Type 3 dispatches text actions to `1401a5bfc` (including logon_fail/logoff). Type 4 validates and dispatches TankUpdatePacket to `1401a66b8`. Type 5 emits a variant signal; type 6 goes to another app component. These names are inferred from call behavior where symbols are absent.

TankUpdatePacket validation (`14028582c`) requires **60 bytes** total: four-byte envelope plus **56-byte** update. Flag bit 8 at outer offset `0x10` controls extension presence; extension length at outer `0x38` must fit `60 + length`. The returned structure begins at envelope +4. Do not confuse outer offsets with structure-relative offsets or Android object layouts.

Within binary dispatch, update subtype 1 decodes a VariantList extension, removes the first variant (callback name), then invokes the registered app/entity function immediately or after the supplied delay. A net ID of -1 targets global game logic; other IDs target an avatar entity. Update subtype 0 forwards player state to an avatar virtual method. Subtype 4 runs world-entry setup and calls `140299d74` with extension data to deserialize the world. Complete world/tile format, spawn order and join-request construction remain outside this bounded trace. Registrations for OnRequestWorldSelectMenu, OnSpawn and OnRemove are confirmed; their behavior is not established by registration alone.

## Pseudocode skeleton

```text
ConnectPress:
    save_menu_settings(); transition_out(); discover_endpoint()
EndpointReady:
    parse_server_and_maintenance(); configure_ENet_host(); begin_connect()
Update:
    while service_nonblocking(event):
        CONNECT -> transport_connected
        RECEIVE -> switch application_type:
            1 -> build_login_fields(); send_reliable(channel=0, type=2)
            3 -> dispatch_text_actions()
            4 -> validate_update_and_extension(); dispatch_binary_update()
        DISCONNECT -> transition_or_schedule_reconnect()
AcceptedLogonCallback:
    compare_cached_items_hash()
    mismatch -> request_refresh_item_data
    match -> load_items(); inspect_required_media()
    later/reconnect branch -> send_enter_game
RedirectCallback:
    retain_redirect_credentials(); initialize_new_peer()
WorldUpdateSubtype4:
    prepare_world(); deserialize_world_extension()
```

## ENet parity cautions

This is a bundled ENet implementation, not proof that an arbitrary Rust ENet binding is wire-compatible. Windows host creation uses a large address layout and address resolution calls `getaddrinfo`; the port sits at client offset `0xbc`, 20 bytes past address start `0xa8`. Host address copies span more than the classic IPv4 host/port pair. Investigate IPv4/IPv6 family handling and CONNECT command layout before choosing a dependency. CRC32 and range-coder settings are confirmed; all custom wire changes are **not** yet enumerated.

For upstream API interpretation, the parent research fetched Context7 `/lsalzman/enet`, including [official tutorial](https://github.com/lsalzman/enet/blob/master/docs/tutorial.dox). Host connect begins asynchronously; service produces completion events. This supports interpretation only: game-specific structures and offsets above come from the supplied binary.

## Next validation and implementation boundaries

Build a transport-independent connection state machine and packet codecs first, with synthetic fixtures for type1 hello, type2 login with dummy fields, callback variants, disconnect, redirect and malformed lengths. Recover the bundled transport's wire details before connecting the replacement. Static analysis supplies a strong starting map, but has not verified end-to-end execution.

On the controlled 2.994-compatible target, use only the prescribed patched executable, at most one instance. Record endpoint discovery -> ENet CONNECT -> application hello -> login -> accepted callback -> item/media check -> redirect -> enter_game -> world data -> spawn. Capture packets and correlate addresses with debugger breakpoints at the Windows entries above. Redact credentials/tokens/machine identifiers from shared capture artifacts. Compare compressed/checksummed frames, channel IDs, reliable flags, timers and exact callback order. Do not infer present public-server compatibility from this historic protocol.

Live memory is useful for peer state, callback variants, redirect fields, item hash and world payload lifetimes. Packet capture alone can validate many networking questions; static analysis alone does not establish packet order/timing or server acceptance. Gameplay motion will additionally need frame-by-frame input/position/velocity/collision observations. Parent reports the debugger bridge is currently not running; this static pass was unblocked. Runtime validation remains pending.

Unresolved: full HTTP/TLS setup and retries; all login field values/ordering and machine-hash branches; bundled ENet wire differences; item/media refresh completion; exact redirection variant schema; world serialization/spawn/join details. No client implementation changes or server compatibility claims were made.
