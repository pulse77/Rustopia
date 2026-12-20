# 5.43 audit: networking, login and message dispatch

Scope: ENet transport, message framing, `GameUpdatePacket` handling, `VariantList` calls,
login/handshake packet builders, logon acceptance, item/media validation, redirect and
reconnect. The Rust client (`client/src/network/`) targets live 5.63; the reference is the
decompiled Windows 5.43 tree under `references/growtopia-5.43-usable/code/` (paths below are
relative to that folder's `code/` directory unless prefixed `client/`). Static comparison only:
nothing was run and no server was contacted. A 5.43 difference may be a legitimate 5.43→5.63
change; items marked *Needs 5.63 confirmation* must be checked against the 5.63 dump or a
capture before the Rust code is changed.

## 1. Summary

56 rows were compared: **22 Match, 22 Partial, 4 Mismatch, 6 Missing in Rust, 2 Rust-only**
(table rows; the variant-call and packet-subtype gaps are grouped into single rows and listed
individually in section 3). The transport and wire layer match closely: ENet host settings
(1 peer, 2 channels, CRC32, range coder, connect data 0), the integrity header algorithm, the
10 s connect timeout, message-type numbers, the 56-byte `GameUpdatePacket` layout with its
extended-data rule, outgoing text framing, variant type tags 1-9, the web-auth key order and
the `fhash` constant (re-derived from the 5.43 key list and equal to the Rust constant). The
largest behavioural gaps are in session lifecycle: Rust has **no reconnect path** (5.43
reconnects after 2 s, 15 s or 30 s and sends `reconnect|1`), treats malformed packets and
unreadable variant lists as **fatal** where 5.43 logs and ignores them, and handles
`OnSuperMainStartAcceptLogon…` only through slot 3 — the installed-app list (slot 4), server
settings string (slot 5) and player-tribute hash (slot 6) are dropped, and the packet-24
app-check reply is a **hard-coded value** where 5.43 computes it from slot 4. About 120 server
variant calls registered in 5.43 and ~15 tank-packet subtypes have no Rust handler; these are
mostly feature UI (FTUE, events, PvE, battle, cosmetics) and silently ignored, which matches the
5.43 behaviour for unregistered names.

## 2. Comparison table

Status: Match / Partial / Mismatch / Missing in Rust / Rust-only. Priority is the suggested
alignment priority for live 5.63 compatibility.

### 2.1 Transport (ENet)

| Rust item (file:line) | 5.43 counterpart (name, address, file:line) | Status | What differs | Priority |
| --- | --- | --- | --- | --- |
| `Connection::open_transport` `client/src/network/mod.rs:184` | `ENetClient::InitConnection` 140a95d30, `game/ENetClient.c:484` | Match | Both: `enet_host_create(NULL,1,2,0,0)`, `enet_crc32` checksum, range coder, `enet_host_connect(addr,2,0)`. 5.43 resolves host names with `enet_address_set_host`; Rust connects to a resolved `SocketAddr` | Low |
| Integrity header `client/src/network/enet_socket.rs:78-141` | `enet_protocol_send_outgoing_commands` 1412c9940, `lib/shared/Network/enet/protocol.c:1645` | Partial | Algorithm identical (`int0=rand%(port+1)`, `int1=int0^port`, `int2=(rand&0xf3df)\|0x920d`, big-endian, CRC seeded with connectID, `0x4000` compressed flag). Rust applies it only in `TransportMode::ModernLive`; 5.43 always. Rust computes per datagram, 5.43 once per service call (no wire difference) | Low |
| 10 s hello/connect deadline `client/src/network/session.rs:338`, `:426` | `ENetClient::InitConnection` (`m_timer=now+10000`) and `ENetClient::Update` 140a96670, `game/ENetClient.c:925` | Partial | Same 10 s budget. On expiry 5.43 enters `STATE_ERROR` and schedules `OnReconnect` after 30000 ms; Rust moves to `Failed` permanently | Med |
| ENet `Disconnect` event `client/src/network/mod.rs:250` → `Session::disconnected` `client/src/network/session.rs:348` | `ENetClient::Disconnect` 140a95b60 `game/ENetClient.c:392`, `ENetClient::DoReconnect` 140a95be0 `:411`, `ENetClient::Update` `:925` | **Mismatch** | Rust: terminal, no reconnect. 5.43: when logged on, `DoReconnect` posts `OnReconnect` through `MessageManager` after 2000 ms (15000 ms when the store menu or an ad is showing); the next server-auth packet carries `reconnect\|1` | **High** |
| `Session::quit` `client/src/network/modern.rs:669`; `Drop for Connection` `client/src/network/mod.rs:419` | `ENetClient::Kill` 140a95f10 `game/ENetClient.c:571`; `ENetClient::KillNow` `:631` | Partial | Both send type 3 `action\|quit`. 5.43 `Kill` lets the host service for ~500 ms before teardown; Rust `Drop` calls `disconnect_now` (the quit packet can be lost if flush has not run) | Low |
| `Connection::send` `client/src/network/mod.rs:379` | `SendPacket` 140cb3250 `game/Server/PacketUtils.c:5389`; `SendPacketRaw` 140cb3370 `:5437` | Match | Reliable, channel 0. 5.43 rejects raw packets > 1,000,000 bytes; Rust never builds such packets | Low |
| Literal/private-IP endpoint policy `client/src/network/mod.rs:7-17` | — | Rust-only | Safety policy of the rewrite (no public endpoints from discovery); no 5.43 equivalent | Low |

### 2.2 Framing and decoding

| Rust item (file:line) | 5.43 counterpart | Status | What differs | Priority |
| --- | --- | --- | --- | --- |
| `decode_for_profile` type switch `client/src/network/wire.rs:36-85` | `ENetClient::ProcessPacket` 140a96130 `game/ENetClient.c:672` | Partial | Same numbering (`eNetMessageType`, `types.h:15409`). Rust accepts type 2 (Generic) from the server; 5.43 logs "Got unknown packet type" and ignores it. 5.43 handles 5 (ERROR → `m_sig_on_error_msg`) and 9/10 (world snapshot); Rust returns `Unknown` for both | Med |
| Error propagation from `decode_for_profile` (short/malformed packet ⇒ `Err` ⇒ session failure) `client/src/network/wire.rs:36-85` | `GetMessageTypeFromPacket` 140cb03b0 `game/Server/PacketUtils.c:2570` (len < 4 ⇒ UNKNOWN); `GetStructPointerFromTankPacket` 140cb1c50 `:4253` (len < 0x3c or bad ext size ⇒ NULL, "Got bad tank packet", ignored) | **Mismatch** | 5.43 drops bad packets and continues; Rust tears the session down. A single unexpected packet from a live server is fatal in Rust | **High** |
| `text_packet` `client/src/network/wire.rs:87-94` | `SendPacket` `game/Server/PacketUtils.c:5389` | Match | `[type u32][text][0]`, length + 5 | Low |
| Incoming text strip `client/src/network/wire.rs:36-85` (type 3) | `GetTextPointerFromPacket` 140cb1e50 `game/Server/PacketUtils.c:4373` | Partial | 5.43 always overwrites the last byte with NUL. Rust strips one byte only in the `Modern562` profile; the legacy 2.994 profile keeps all bytes (profile-specific, probably intentional) | Low |
| Type-4 header parse (≥ 60 bytes, ext size at +56 when `flags & 8`) `client/src/network/wire.rs:36-85` | `GetStructPointerFromTankPacket` `game/Server/PacketUtils.c:4253`; `GetExtendedDataPointerFromTankPacket` 140caff20 `:2254`; `GameUpdatePacket` `types.h:76414` | Match | Field offsets agree: type 0, objectFlags 1, byte_remove 2, byte_add 3, destNetID 4, enemy/target 8, flags 0xc, rotation 0x10, parm1 0x14, pos 0x18, speed 0x20, rotation 0x28, x 0x2c, y 0x30, extendedDataSize 0x34 | Low |
| Outgoing tank packet (61 bytes) `client/src/interaction.rs:316-329` | `SendPacketRaw` `game/Server/PacketUtils.c:5437` | Match | 4 + 56 + 1 without ext data | Low |
| `variants_for_profile` `client/src/network/wire.rs:140-184` | `VariantList::SerializeFromMem` 14129b8e0 `game/util/Variant.c:1451`; `Variant::eType` `types.h:5192` | Partial | Tags 1,2,3,4,5,8,9 agree. Rust adds tag 10 (u64) for `Modern562` — absent in 5.43 (version change, see §4). Rust also rejects duplicate/out-of-range slots, >7 entries and >64 KiB; 5.43 has no such checks. On failure 5.43 logs "Error reading function packet, ignoring"; Rust fails the session | Med |

### 2.3 Function-call (type 4 / subtype 1) dispatch

| Rust item (file:line) | 5.43 counterpart | Status | What differs | Priority |
| --- | --- | --- | --- | --- |
| Subtype 1 scheduling `client/src/network/session.rs:724-771`, `queue_callback` `:1254`, net-ID branch `:1458` | `GameLogicComponent::ProcessTankUpdatePacket` 140bc6fb0 `game/Component/GameLogicComponent.c:16395` (case 1) | Partial | 5.43: net ID −1 ⇒ `NetworkMessageProcessor::ProcessNetworkMessage` then immediate call if `parm1 == -1`, else `MessageManager::CallComponentFunction` with delay `parm1`; other net IDs always go through `MessageManager` on that object. Modern Rust matches the −1 rule; the legacy profile uses `delay > 0`. Calls for unknown names are silently dropped in both | Low |
| `NetworkMessageProcessor` pre-hook (none in Rust) | `NetworkMessageProcessor::ProcessNetworkMessage` 1410bde00 `game/Client/NetworkMessageHandlers/NetworkMessageProcessor.c` | Match | Only a Tapjoy handler is registered in 5.43; nothing to port | Low |
| Callback-name coverage `client/src/network/session.rs:1291-1741`, `client/src/network/modern.rs:345+`, `client/src/network/social.rs:125-193`, `client/src/network/trade.rs:105-138` | `GameLogicComponent::OnAdd` 140bb6430 `game/Component/GameLogicComponent.c:25968`; `NetAvatar::SetupAvatar` 140b8d8d0 `game/Net/NetAvatar.c:19679`; `OnlineGameController::OnActivate` 141112bb0 `game/Client/Controllers/OnlineGameController.c:3296` | Partial | ~50 names handled (spawn/remove, position, clothing, chat, dialogs, weather, trade, social, store, redirect). ~120 registered 5.43 names unhandled: §3.1 | Med |
| `OnDialogRequestRML`, `OnPlayerLeveledUp`, `OnSetNpcXMLIndexes`, `OnOverrideGDPRFromServer`, `OnSetRoleSkinsAndTitles` `client/src/network/modern.rs:345+` | Registered in `OnlineGameController::OnActivate` / `GameLogicComponent::OnAdd` | Partial | Classified or partly handled only (RML: seed-diary only; level-up ignored; NPC XML indexes and GDPR override not applied) | Low |
| Spawn/remove/actor calls `OnSpawn` `:1677`, `OnRemove` `:1708`, `OnSetPos`/`OnSetFreezeState`/`OnKilled`/`OnSetClothing`/`OnInvis`/`OnNameChanged` `:1461-1540` (`client/src/network/session.rs`) | `GameLogicComponent::OnAdd` and `NetAvatar::SetupAvatar` (same names) | Match | Dispatch by name and net ID agrees; argument decoding is out of this audit's scope | Low |

### 2.4 Login, handshake and acceptance

| Rust item (file:line) | 5.43 counterpart | Status | What differs | Priority |
| --- | --- | --- | --- | --- |
| Hello ⇒ type 2 login text `client/src/network/session.rs:683`, `login_text` `client/src/network/modern.rs:176` | `ENetClient::ProcessPacket` case 1 ⇒ `LoginPacketBuilder->CreatePacket`, sent as type 2 (`game/ENetClient.c:672`) | Match | Flow identical | Low |
| Token logon text (`protocol\|…`, `ltoken\|…`, `platformID\|0`, `adc\|0`) `client/src/network/modern.rs:176-~250` | `LogonAuthPacketBuilder::CreatePacket` 140e4f500 `game/Client/AuthPacketBuilder.c:2` | Partial | 5.43 sends `platformID\|<platform>,<bool>,1` and an optional `rcdl\|<deeplink>`; Rust sends `platformID\|0` and no `rcdl`. `adc` comes from an Apple-consent variable in 5.43 (0 on Windows is plausible). `protocol` value is `RT_LATEST_SERVER_PROTOCOL` (constant not visible in the decompile); Rust uses 228 | Med |
| Transfer/web auth keys `client/src/network/modern.rs:249` | `WebServerAuthPacketBuilder::CreatePacket` 140e51150 `game/Client/AuthPacketBuilder.c:1339` | Partial | **Key order matches exactly** (tankIDName, tankIDPass, requestedName, f, protocol, game_version, fz, cbits, player_age, GDPR, FCMToken, category, totalPlaytime, klv, hash2, meta, fhash, rid, platformID, deviceVersion, country, hash, mac, wk, zf). Values differ in source: 5.43 `fz` = `GetFileSize("Growtopia.exe")` and `zf` = `HashString` of the running executable's bytes (`AuthPacketBuilder.c` ~L1960, ~L3370-3397); Rust uses constants `TRANSFER_FZ`/`TRANSFER_ZF` (`modern.rs:8-11`). 5.43 sends `tankIDName/tankIDPass` only when the GrowID checkbox is set, `hash2` only on iOS/Windows, `platformID` as `<platform>,<is64bit>,1` (`AuthPacketBuilder.c:2842`). `category` default `_-5100` agrees | Med |
| Server-auth tail (`lmode`, `user`, `token`, `UUIDToken`, `doorID`, `aat\|2`) `client/src/network/modern.rs:249-290` | `ServerAuthPacketBuilder::CreatePacket` 140e502c0 `game/Client/AuthPacketBuilder.c:673` | Partial | 5.43 inserts `reconnect\|1` when reconnecting (Rust never reconnects); writes `user`/`token` only when non-zero and `UUIDToken`/`doorID` only when non-empty; Rust always writes them with `-1`/`0` defaults. `aat` is `mAgeType` in 5.43, hard-coded 2 in Rust | Med |
| `TRANSFER_FHASH = -716928004` `client/src/network/modern.rs:11` | `WebServerAuthPacketBuilder::CreatePacket` (`fhash` = `HashString` over the concatenated static key names) | Match | Re-derived for this audit: `HashString("tankIDName\|tankIDPass\|requestedName\|f\|protocol\|game_version\|fz\|lmode\|cbits\|hash2\|vid\|aid\|gid\|meta\|rid\|platformID\|deviceVersion\|country\|hash\|mac\|reconnect\|1\nuser\|token\|doorID\|ProductIdwk\|fhash\|")` = 3578039292 = −716928004. The constant is a key-list hash, so it changes only if the 5.63 key list changes | Low |
| `items::hash` `client/src/items.rs:348` | `HashString` (seed 0x55555555, `rotl5 + byte`) | Match | Same algorithm | Low |
| Acceptance `OnSuperMainStartAcceptLogon…` `client/src/network/session.rs:1545` | `OnlineGameController::OnInitialLogonAccepted` 141114170 `game/Client/Controllers/OnlineGameController.c:4358`; `OnlineGameController::ConnectOnLogonAccepted` 141110c50 `:1594` | Partial | Slots 1-3 (items hash, CDN host, CDN path) agree. Rust ignores slot 4 (space-separated app list), slot 5 (`k=v\|…` settings: `proto`, `server_tick`, `choosemusic`, `game_theme`, `active_holiday`, `isPayingUser`, `m_clientBits`, `seed_diary_hash`, `eventButtons`, …) and slot 6 (player-tribute hash ⇒ `action\|refresh_player_tribute_data`) | **High** |
| App-check reply, subtype 24 `send_modern_validation` `client/src/network/modern.rs:153-166` | `OnlineGameController::OnInitialLogonAccepted` `game/Client/Controllers/OnlineGameController.c:4358` | **Mismatch** | 5.43 builds packet 0x18 from slot 4: `destNetID` = index of the first installed app (−1 if none), `parm1` = sum of `HashString` of the listed app names not installed. Rust sends a fixed `parm1` (1125432991) with net ID −1 regardless of slot 4. Correct only if the live server always sends the same list | **High** |
| `action\|refresh_item_data` when the cached hash differs `client/src/network/session.rs:1545` | `ConnectOnLogonAccepted` `game/Client/Controllers/OnlineGameController.c:1594` | Partial | Same request text and trigger. 5.43 performs the items check only when `logonMode < 2`; when `logonMode >= 2` it skips to `enter_game`. Rust always checks | Med |
| `enter_game` in `media_ready` `client/src/network/session.rs:2479-2500` | `ConnectOnLogonAccepted` else branch (~`OnlineGameController.c:2100-2180`); `OnlineGameController::EnterGame` 141111cb0 `:2398` | Partial | Same long form `action\|enter_game\ninvitedWorld\|\ncrossplaySetting\|0\n`. 5.43 selects it by `logonMode >= 2`; Rust by `redirect_count > 1`. Equivalent only if the server's `lmode` tracks the redirect count | Med |
| App-level deadlines (accept 10 s, items 30 s, media 900 s, join 30 s, selector 10 s) `client/src/network/session.rs:426-493` | — | Rust-only | 5.43 has only the ENet connect timer; Rust adds these to fail instead of hang | Low |

### 2.5 Redirect, reconnect and server discovery

| Rust item (file:line) | 5.43 counterpart | Status | What differs | Priority |
| --- | --- | --- | --- | --- |
| `OnSendToServer` `client/src/network/modern.rs:359-411`, `take_redirect` `:295` | `OnlineGameController::OnSendToServer` 1411170e0 `game/Client/Controllers/OnlineGameController.c:6811` | Partial | Slot meanings agree (1 port, 2 token, 3 user, 4 `host\|door\|uuid`, 5 lmode, 6 name); token `0xffffffff`/uuid `-1` keep the previous value in both; both send packet type 0x1a (26) before reconnecting. Rust accepts only a literal IP in slot 4; 5.43 resolves host names | Low |
| (none) `OnReconnect`, `OnRedirectServer`, `OnLogout` | `GameLogicComponent::OnReconnect` 140bbf360 `game/Component/GameLogicComponent.c:10603`; `OnlineGameController::OnReconnect` 141116d70, `OnRedirectServer` 141116e70; `OnLogout` registered at `GameLogicComponent.c:27269` | Missing in Rust | No reconnect machinery; `OnRedirectServer` (server-initiated redirect) and `OnLogout` are ignored | **High** |
| `server_data.php` request `client/src/network/discovery.rs:70-80` | `ConnectionScreenController::RequestToWebServerHub` 1410ef880 `game/Client/Controllers/ConnectionScreenController.c:4773` | Partial | Same POST fields `version`, `platform`, `protocol` and path `growtopia/server_data.php`. 5.43 takes `platform` from `GetEmulatedPlatformID` and `version` from `App::GetVersion`; Rust's recovered body is the 2.994 form (`platform=0`, `protocol=63`). 5.43 also has a `www.growtopia2.com` alternate and an override path | Med |
| `server_data.php` response `client/src/network/discovery.rs:150-215` | `ConnectionScreenController::WebServerHubOnFinish` 1410f1e40 `ConnectionScreenController.c:6711` | Partial | Rust reads `server`, `port`, `maint`, `meta`, `proto`; 5.43 also reads `loginurl`/`beta_loginurl` (web-login hub) and `type`/`beta_*`. The login-URL path is out of Rust's guest/fixture scope | Low |

### 2.6 Text game messages (type 3)

| Rust item (file:line) | 5.43 counterpart | Status | What differs | Priority |
| --- | --- | --- | --- | --- |
| `receive_notice_action` `client/src/network/session.rs:573`; text arm `:694` | `GameLogicComponent::OnTextGameMessage` 140bc38d0 `game/Component/GameLogicComponent.c:13726` | Partial | `log`, `logon_fail`, `logoff`, `play_sfx` (modern) handled. Missing: `play_music` (`file`/`stop`) and `add_notification` (`imageFile`, `message`, …). Other actions go to the `GameTextMessage` signal in 5.43 (e.g. `WorldSelectScreen::OnTextGameMessage` 141152400 handles `world_validated`), which Rust handles directly | Med |
| `logon_fail` / `logoff` ⇒ terminal failure `client/src/network/session.rs:573` | `OnTextGameMessage` `GameLogicComponent.c:13726` | **Mismatch** | 5.43: `logon_fail` with `logonMode == 0` ⇒ `ENetClient::Kill`; otherwise `Disconnect`, which enters the reconnect path. `logoff` disconnects the peer (also reconnects when logged on). Rust always fails terminally | **High** |
| `world_validated` / `validate_world` `client/src/network/session.rs:2252` | `WorldSelectScreen::ValidateWorldName` 141152d80 `game/Client/Controllers/WorldSelectScreen.c:6371`; `WorldSelectScreen::OnTextGameMessage` `:5867` | Match | `action\|validate_world\nname\|…`; reply action `world_validated` | Low |
| `join_world` `client/src/network/session.rs:2265` | `WorldSelectScreen::RequestJoinWorldCommon` 141152770 `WorldSelectScreen.c:6061` | Match | `action\|join_request\nname\|…\ninvitedWorld\|0` | Low |
| `request_selector` (`action\|quit_to_exit`) `client/src/network/session.rs:2405` | `WorldSelectScreen.c:5846` (inside `WorldSelectScreen::OnShow` 141152140) | Match | Same text, type 3 | Low |

### 2.7 Other message types and tank-packet subtypes

| Rust item (file:line) | 5.43 counterpart | Status | What differs | Priority |
| --- | --- | --- | --- | --- |
| Type 6 tracking `client/src/network/session.rs:632-680` | `TrackHandlerComponent::HandleTrackPacket` 140bf7cc0 `game/Component/TrackHandlerComponent.c:54` | Partial | Rust only counts/logs; 5.43 forwards analytics events. No gameplay effect expected | Low |
| Type 7 client-log request `client/src/network/session.rs:673` | `ENetClient::ProcessPacket` case 7 (log only) | Match | — | Low |
| (none) type 5 ERROR | `ENetClient::ProcessPacket` case 5 ⇒ `m_sig_on_error_msg` | Missing in Rust | Server error text is not surfaced | Med |
| (none) types 9/10 world snapshot | `NetWorldSnapshotClientFunctions::ProcessStatePacket` 1410c7a50 `game/Client/Net/NetWorldSnapshotClient.c:1964`; `ProcessEventPacket` 1410c7590 `:1779` | Missing in Rust | Unknown whether 5.63 servers send these (§4) | Med |
| Subtype 0 state `client/src/network/session.rs:1198` | `ProcessTankUpdatePacket` case 0 | Match | Dispatch to net object by `+4` | Low |
| World subtypes 3/5/6/8/9/12/13/14/15 and 4 map `client/src/network/session.rs:810`, `:946`, `:969` | `ProcessTankUpdatePacket` cases 3-0xf | Match | Dispatch only; per-subtype payload logic belongs to the world/inventory audits | Low |
| Subtype 16 items `client/src/network/session.rs:798`; `client/src/network/item_download.rs:7-37` | `ProcessTankUpdatePacket` case 0x10 | Partial | 5.43 decides raw vs zlib by `parm1 < 1` (raw) else inflate to `parm1` bytes; Rust sniffs the zlib header and takes the size from the same field. Rust verifies the downloaded hash and rejects unsolicited packets (Rust-only strictness). 5.43 writes `items.dat`, calls `ConnectCheckFileCache`, and disconnects (⇒ reconnect) when the write fails | Low |
| CDN URL / file cache `client/src/network/media_job.rs:203-240`, `:463`; `client/src/network/media.rs:27-140` | `OnlineGameController::ConnectCheckFileCache` 14110fe40 `game/Client/Controllers/OnlineGameController.c:798` | Match | URL `"{}/{}{}"` (host, path, file) from acceptance slots 2-3 | Low |
| Subtype 17 particle `client/src/network/session.rs:772-797` | `ProcessTankUpdatePacket` case 0x11 | Match | Protocol > 0x2b (≥ 44) uses the float field, as in Rust | Low |
| Subtype 18 icon state `client/src/network/session.rs:901` | case 0x12 ⇒ `NetAvatar::OnSetIconState(x)` | Match | Value from `+0x2c` | Low |
| Subtype 20 character state `client/src/network/session.rs:873` | case 0x14 ⇒ `NetAvatar::SetCharacterState` | Match | Dispatch | Low |
| Subtype 22 ping `client/src/network/modern559_ping.rs:52-71`; arm `client/src/network/session.rs:919` | case 0x16 = `GameLogicComponent::ProcessPingPacket` 140bc6d00 `GameLogicComponent.c:16309` | Match | Reply type 21 with the same field set (jumps +2, integrity +3, state bits +4, `HashString` of the decimal challenge +8, clock +0x14, reach +0x18/+0x1c, physics +0x20/+0x24) | Low |
| Subtype 34 NPC `client/src/network/session.rs:867` | case 0x22 ⇒ `GameLogicComponent::HandleNPCEvent` | Partial | Rust keeps only motion-track segments | Low |
| Subtype 45 extra mods `client/src/network/session.rs:910` | case 0x2d ⇒ `NetAvatar::SetCharacterExtraMods` | Match | — | Low |
| (none) subtypes 19, 27-29, 31-33, 35-42 | `ProcessTankUpdatePacket` cases 0x13, 0x1b-0x1d, 0x1f-0x2a | Missing in Rust | Listed in §3.2 | Med |
| (none) subtype 39 player tribute | case 0x27 ⇒ `PlayerTributeManager::LoadFromMem`, writes `player_tribute.dat`, disconnects on write failure | Missing in Rust | Pairs with the ignored acceptance slot 6 | Med |
| (none) `OnParticleEffectV2`, `OnItemEffect` and subtypes 36/19 | `GameLogicComponent::OnAdd` (`GameLogicComponent.c:28861`, `:28883`); `GameLogicComponent::ScheduleItemEffect` 140bcbd30 `:18901` | Missing in Rust | Visual effects scheduled by the server | Med |

## 3. Missing in Rust

### 3.1 Variant calls registered in 5.43 with no Rust handler

Location = registration site (function, file:line). Grouped by importance for live play.

**Session / connection (High)**

- `OnReconnect` — `GameLogicComponent::OnAdd`, `game/Component/GameLogicComponent.c:27093`; also `OnlineGameController::OnReconnect` 141116d70
- `OnRedirectServer` — `OnlineGameController::OnActivate`, `game/Client/Controllers/OnlineGameController.c:3594` (handler 141116e70)
- `OnLogout` — `GameLogicComponent.c:27269`
- `OnThrowToStartMenu` — `GameLogicComponent.c:29521`
- `OnWrongDetails` — `GameLogicComponent.c:29477`
- `OnCaptchaFailed` — `GameLogicComponent.c:29389`
- `OnInitNewWorld` — `OnlineGameController.c:3550`
- `ConnectCheckFileCache` (server-invoked re-check) — `OnlineGameController.c:3923`

**World / gameplay state (Med)**

- `OnParticleEffectV2` (`GameLogicComponent.c:28861`), `OnItemEffect` (`:28883`)
- `OnUpdateRespawnTimeout` (`:29961`), `OnSetMissionTimer` (`:29741`), `OnEndMission` (`:29851`), `HideTimer` (`:29873`)
- `OnDisabledParticleList` (`:29939`), `OnTodaysDate` (`:29697`), `OnSDBroadcast` (`:27540`)
- `OnPersistentNPCMessage` (`:27750`), `OnPersistentNPCMessageInputDependent` (`:27821`), `OnClearNPCMessage` (`:27891`), `OnCorrectNPCPos` (`:29609`), `NPC_target_update` (`:29653`)
- `OnActivatePVENPCManager` (`:29631`), `OnDeactivatePVENPCManager` (`:29675`), `OnUpdatePVENPC` (`:29587`)
- `OnShowDialogMessage` (`:29763`), `OnHideDialogMessage` (`:29785`), `InviteEnterFailed` (`:29455`)
- `OnFriendOnlineID` (`:29499`), `SetShowChatOnlyFromFriends` (`:28751`), `OnAutoSetChatToWorldRequest` (`:28311`)
- `OnEmoticonDataChanged` (`:29235`), `OnMagicCompassTrackingItemIDChanged` (`:29213`), `OnPlanterActivated` (`:29191`), `OnPinchMod` (`:28575`), `OnResetInventoryPosRequest` (`:28245`)
- `OnSetDungeonToken` (`:28795`), `OnSetVouchers` (`:28817`), `OnPartyUIUpdate` (`:28993`), `OnStorylineStatsUpdate` (`:29807`), `OnReceivedZodiacMode` (`:29719`), `OnClashEventIsActiveChanged` (`:29411`), `OnUpdateThanksGivingBossUI` (`:29983`)
- Controller-level: `OnSetDungeonXMLIndexes` (`OnlineGameController.c:3839`), `OnSetDungeonWorldInfo` (`:3881`), `OnSendSeedDiaryData` (`:4053`), `OnSetPearl` (`:4020`), `ShowPearlCurrency` (`:3989`), `HidePearlCurrency` (`:3956`), `OnGemsCountChange` (`:3755`); `OnSetDungeonSouls` / `OnModDungeonSouls` (`game/Client/Controllers/WorldScreen/DungeonWorldUIController.c:410`, `:455`)

**Per-avatar calls from `NetAvatar::SetupAvatar` (`game/Net/NetAvatar.c`) (Med/Low)**

`OnChangeDeathAnim` (20333), `OnChangeRespawnAnim` (20382), `UpdateOwnedDeathAnim` (20431),
`UpdateOwnedRespawnAnim` (20480), `OnChangePlasmaGlobeHeartStyle` (20570),
`OnRequestPlasmaGlobeHeartLocalHour` (20620), `OnChangeAirBalloonStyle` (20669),
`OnChangePureBeingMode` (20718), `OnChangeRoleSkin` (20767), `OnChangeRoleIcon` (20816),
`OnDataConfig` (20963), `OnSuperSupportState` (21061), `OnWepSfx` (21110), `OnRaceStart`
(21159), `OnRaceEnd` (21208), `OnCountdownStart` (21257), `OnCountdownEnd` (21306),
`OnChallengeFlags` (21404), `OnFactionDataChanged` (21448), `OnMadHatterUpdate` (21492),
`OnTeaSoakedUpdate` (21514), `OnBalloonBunnyUpdate` (21536), `OnDisguiseChanged` (21558),
`OnAvatarBePaintBalled` (21580), `OnTileBePaintballed` (21602), `OnPaintTile` (21624),
`OnFlagMay2019` (21690), `OnSetSpikeCheck` (21712), `BombDetonated` (21734),
`OnPianoWingsUpdate` (21756), `OnDaylightDragon` (21778), `OnRiftCape` (21800), `OnRiftWings`
(21822), `OnInfinityCrown` (21844), `OnInfinityAura` (21866), `OnInfinityWeapon` (21888),
`OnBannerBandolier` (21910), `OnEqAura` (21932), `OnMusicalMaestro` (21954),
`OnMinokawaWings` (21976), `OnScarfOfSeasons` (21998), `OnCernuousMask` (22020), `OnHitVFX`
(22042), `OnPineapplePizzaPaddleUpdate` (22064), `OnAddRemoveItemTag` (22086),
`OnItemVariablesHasChanged` (22108), `OnFashionShowUpdate` (22173).

**UI / menus / meta features (Low)**

- Achievements: `OnAchievementCompleted` (`GameLogicComponent.c:29323`), `OnAchievementProgress` (`:29345`), `OnAchievementListLogon` (`:29543`)
- Menus: `OnActivateMenusRequest` (`:28267`), `OnHideMenusRequest` (`:28289`), `OnHelpRequest` (`:28597`), `OnCommunityHubRequest` (`:28619`), `OnDailyRewardRequest` (`:28157`), `OnDailyChallengeRequest` (`:28223`), `OnWinterRallyRequest` (`:28179`), `OnCardBattleDialogRequest` (`:28201`), `OnSurveyRequest` (`:28509`), `OnUbiclubRequest` (`:28641`), `OnUbiClubRewardGiven` (`:29433`), `OnRequestNativeAppReview` (`:30093`)
- Tutorial/FTUE: `OnTutorialArrow` (`:28031`), `OnClearTutorialArrow` (`:28101`), `OnClearAllTutorialArrows` (`:28135`), `OnFTUECameraLock` (`:27961`), `OnFTUEWorldSwitchSetActive` (`:28333`), `OnWorldMenuFTUEMessageRequest` (`:28355`), `CloseWorldMenuFTUEMessage` (`:28443`), `ShowStartFTUEPopup` (`:28465`), `FTUESetBeginingState` (`:28377`), `FTUESetLastState` (`:28399`), `FTUESetInventoryUIHeightPercent` (`:28421`), `FTUEUpdateButtonVisibility` (`game/Client/Controllers/WorldScreen/EventsDataController.c:1138`)
- Events: `OnEventButtonsListSet` (`EventsDataController.c:1006`), `OnEventButtonDataSet` (`:1050`), `OnFtueButtonDataSet` (`:1094`)
- IAP/store: `OnSendIAPConfirmation` (`GameLogicComponent.c:29103`), `OnRestorePurchases` (`:29169`), `OnDisableRemoveIAPScreen` (`:29015`), `OnOpenTapjoyTV` (`:29565`)
- Beta/account: `OnSetBetaMode` (`:29059`), `OnSetBetaSilent` (`:29081`), `OnToggleBetaMode` (`:29037`), `SetHasAccountSecured` (`:28707`)
- Cosmetic: `OnPaw2018SkinColor1Changed` (`:29257`), `OnPaw2018SkinColor2Changed` (`:29279`), `ShowWOTDCoin` (`:29917`), `HideWOTDCoin` (`:29895`)
- Windows: `OnWorldLockStorageResponse` (`WorldLockStorageController.c:974`), `OnWardrobePresetUpdate` (`WardrobeSaveLoadUiController.c:368`), `OnActiveAuctionUpdate` (`AuctionBlockBidController.c:526`), `auction.OnBid` (`:489`), `OnRequestAuctionPage` (`AuctionController.c:1484`), mailbox `OnRequestMailPage` / `OnRequestClaimMailReward` / `OnRequestReadMailMsg` / `OnRequestClaimRewardsMany` / `mailbox.OnClaim` (`MailBoxController.c:723-927`)
- Diagnostics: `CrashTheGameClient` (`GameLogicComponent.c:30005`), `OnTriggerCrashlyticsNFE` (`:30115`) — should stay unimplemented

Some names in this list (`QuitToWorldSelect`, `QuitToStartScreen`, `GoToOptionsScreen`,
`OpenSupportPage`, `GameTextMessage`) are internal UI signals registered in `WorldScreen` /
`WorldSelectScreen`, not server calls, and are excluded above.

### 3.2 Packet types and tank subtypes with no Rust handler

| Kind | 5.43 handler | Notes |
| --- | --- | --- |
| Message type 5 (ERROR) | `ENetClient::ProcessPacket` ⇒ `m_sig_on_error_msg` | error text from server |
| Message types 9 / 10 | `NetWorldSnapshotClientFunctions::ProcessStatePacket` 1410c7a50 / `ProcessEventPacket` 1410c7590 | world snapshot |
| Subtype 19 (0x13) item effect | `GameLogicComponent::ScheduleItemEffect` 140bcbd30 | schedules `OnItemEffect` |
| Subtype 27 (0x1b) battle join | inline: `NetAvatar::SetBattleTeam/Score/Flag`, team chat lines | |
| Subtype 28 (0x1c) battle event | `GameLogicComponent::HandleBattleEvent` | |
| Subtype 29 (0x1d) use door | inline: `OnSetPos`, local `OnZoomCamera`, `OnSetFreezeState`, `PlayPositioned` door/teleport sound | gameplay-visible |
| Subtype 31 (0x1f) fishing | `GameLogicComponent::HandleFishingEvent` | |
| Subtype 32 (0x20) steam | `GameLogicComponent::HandleSteamEvent` | |
| Subtype 33 (0x21) pet battle | `GameLogicComponent::HandlePetBattleEvent` | |
| Subtype 35 (0x23) special event | `GameLogicComponent::HandleSpecialEvent` | |
| Subtype 36 (0x24) particle V2 | inline, schedules `OnParticleEffectV2` | |
| Subtype 37 (0x25) find-stats item | `GameLogicComponent::HandleFindStatsItemEvent` | 5.63 audit names it "arrow to item" |
| Subtype 38 (0x26) select tile | `GameLogicComponent::HandleSelectTileEvent` | |
| Subtype 39 (0x27) player tribute | `PlayerTributeManager::LoadFromMem` + file write | |
| Subtype 40 (0x28) FTUE quick slot | `PlayerItems::SetQuickSlotItem` | |
| Subtype 41 (0x29) PvE NPC hit | `GameLogicComponent::HandlePvENPCHitEvent` | |
| Subtype 42 (0x2a) PvP card battle | `GameLogicComponent::HandlePvpCardBattleEvent` | |

All cases are in `GameLogicComponent::ProcessTankUpdatePacket` 140bc6fb0
(`game/Component/GameLogicComponent.c:16395`). This list agrees with the 5.63 dispatcher table in
`docs/research/5.63-audit/protocol.md` (5.63 `FUN_140564500`).

### 3.3 Text actions with no Rust handler

- `play_music` (`file|…` or `stop`) and `add_notification` (`imageFile`, `message`, sound) —
  `GameLogicComponent::OnTextGameMessage` 140bc38d0, `GameLogicComponent.c:13726`.

## 4. Needs 5.63 confirmation

1. **Variant type 10 (u64)**: Rust's `Modern562` profile accepts it (`wire.rs:140-184`); 5.43
   `Variant::eType` stops at 9. Confirm in 5.63 `VariantList::SerializeFromMem`.
2. **Login `protocol` value** (Rust 228) and `RT_LATEST_SERVER_PROTOCOL`: not visible in the 5.43
   decompile; confirm the 5.63 immediate.
3. **`LogonAuthPacketBuilder` `platformID`** (`<platform>,<is64bit>,1` in 5.43 vs `0` in Rust) and
   optional `rcdl`: check the 5.63 builder and a 5.63 capture.
4. **`fz` / `zf` sources**: in 5.43 they are computed from the running `Growtopia.exe` (file size;
   `HashString` of its bytes). Rust's constants must equal the values from the *live 5.63*
   executable; re-check after every client update.
5. **Packet-24 app-check**: confirm whether the 5.63 acceptance slot 4 still carries an app list
   and that the value derivation is unchanged (installed-index ⇒ net ID; summed name hashes ⇒
   `parm1`). If the live list varies, the hard-coded value will be wrong.
6. **Acceptance slots 5/6** (settings string, tribute hash) and packet 39: confirm order and keys
   in 5.63 before implementing.
7. **`enter_game` long-form condition**: 5.43 uses `logonMode >= 2`; Rust uses
   `redirect_count > 1`. Confirm the 5.63 condition and whether the items check is skipped.
8. **Reconnect timings** (2000 / 15000 / 30000 ms) and `reconnect|1`: confirm in 5.63
   `ENetClient::DoReconnect` / `Update` and `ServerAuthPacketBuilder`.
9. **Conditional server-auth keys**: 5.43 omits `user`/`token` when 0 and `UUIDToken`/`doorID` when
   empty; confirm whether 5.63 servers accept Rust's always-present `-1`/`0` values (the live
   fixture currently accepts them).
10. **Message type 2 from the server**: Rust parses Generic notices; 5.43 ignores type 2. Confirm
    the 5.63 `ProcessPacket` before relying on it.
11. **Message types 9/10** (world snapshot) and **type 5** (error): confirm whether 5.63 servers
    still send them.
12. **`server_data.php` body**: `platform` and `protocol` values for Windows 5.63 (Rust's recovered
    body is the 2.994 form).
13. **Items packet 16 raw/zlib decision**: 5.43 uses `parm1 < 1`; confirm the 5.63 rule matches
    Rust's header sniff in all cases (e.g. raw data that happens to begin with a zlib-like byte).
14. **`aat` value** (Rust 2; 5.43 `mAgeType`): confirm the 5.63 source variable.

## 5. Caveats

- Static comparison of decompiled 5.43 C and Rust source only. No client, server, debugger or
  Ghidra session was run; no network traffic was generated or inspected.
- 5.43 is older than the 5.63 target. Differences may be deliberate version changes; nothing
  here proves a 5.63 behaviour. The 5.63 runtime dump, its audit
  (`docs/research/5.63-audit/protocol.md`) and live captures remain the authority.
- Rust has two profiles (`Legacy` 2.994 and `Modern562`/5.63); several "Partial" rows are
  intentional legacy-profile differences.
- Variant-name coverage was extracted by script from the registration sites (`GameLogicComponent::OnAdd`,
  `NetAvatar::SetupAvatar`, controller `OnActivate` functions). Some names are split across
  `_Ptr` immediates and `builtin_strncpy` tails in the decompile; these were reassembled manually.
  One truncated name (`OnSetPea…`) is `OnSetPearl`. Names registered elsewhere (other
  controllers or components) may be missing from §3.1.
- Per-call argument layouts were not compared; "Match" for a callback or subtype means the
  name/dispatch agrees, not that every argument is decoded identically.
- The `fhash` derivation was reproduced with an independent `HashString` implementation over the
  key-list string visible in the decompile; no credential, token or account value was read or
  copied into this report.

## 6. 5.63 server function registry

Recovered statically from the 5.63 runtime dump (image base 0x140000000) with the
helpers in `docs/evidence/5.43-audit-5.63-check/networking/registry/` (`reg4.py`: the
GetFunction registrations 0x14054de10/0x140ce9e30/0x14050a430/0x14054de00 followed by the
`lea` of the handler; `reg3.py`: controller registrations through 0x140b36ba0, handler =
the `std::function` `_Do_call`; `summ2.py`: handler bodies, `EMPTY` = bare `ret`). Raw
output: `registrations-5.63.tsv`, `handler-summaries-5.63.txt`. Owner names come from the
registering function (Android/5.43 names, hypotheses for the controllers). The client copy
of this table is `CALLS` in `client/src/network/server_calls.rs`; a name owned by several
objects has one row per owner.

Registrars: `NetAvatar::SetupAvatar` 0x1405231d0 (66 names, dispatched to the avatar with
the packet net ID), `GameLogicComponent::OnAdd` 0x140553860 (106), `OnlineGameController::OnActivate`
0x140b06a70 (20) and controllers registered through 0x140b36ba0 (27). `OnSetMissionTimer`
is registered twice by OnAdd (0x14055f190 and a second site whose handler is passed in a
register); one row is kept.

**5.43 names not registered in 5.63** (no string in the dump): `OnEventButtonsListSet`,
`FTUEUpdateButtonVisibility`, `OnInitNewWorld`, `ConnectCheckFileCache`, `OnGemsCountChange`.
`OnAddLog` is built by `add_notification` but never registered, so it does nothing.
`OnNPCDamageFromServer`, `OnEquipTag` and `OnStatusUpdate` exist as strings but are not
server registrations. **New in 5.63** (not in the 5.43 list in §3.1): `OnRequestHoustonPricing`,
`OnSetFeatureEnableFlags`, `OnWeatherMachineChanged`, `OnDungeonRankData`,
`OnDungeonChallengeActivate`, `OnDungeonChallengeGiveUp`, `OnNightMarketPurchaseResult`,
`OnNightMarketRerollResult`, `onShowCaptcha`, `OnSetRoleSkinsAndTitles`.

Dispatch in the client: names handled by an existing handler are left to it; the
`Effect` names are implemented in `server_calls.rs`; every other registered name keeps
its last arguments (strings capped at 4096 bytes; per avatar for NetAvatar names) and is
logged by name and argument types only, then continues through the normal dispatch so a
handler added later still runs. Unregistered names are logged and dropped, as
`CallFunctionIfExists` does.

| Variant name | Owner (registrar) | 5.63 handler | Handled how |
|---|---|---|---|
| `OnSetPos` | NetAvatar | `0x140511eb0` | Existing session/social/trade/modern handler |
| `OnSetFreezeState` | NetAvatar | `0x140511d90` | Existing session/social/trade/modern handler |
| `OnPlayPositioned` | NetAvatar | `0x14050f8c0` | Existing session/social/trade/modern handler |
| `OnKilled` | NetAvatar | `0x14050ee60` | Existing session/social/trade/modern handler |
| `OnSetClothing` | NetAvatar | `0x140511090` | Existing session/social/trade/modern handler |
| `OnSetRoleSkinsAndIcons` | NetAvatar | `0x1405122a0` | Existing session/social/trade/modern handler |
| `OnNameChanged` | NetAvatar | `0x14050f440` | Existing session/social/trade/modern handler |
| `OnChangeSkin` | NetAvatar | `0x14050d120` | Existing session/social/trade/modern handler |
| `OnChangeDeathAnim` | NetAvatar | `0x14050cbb0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnChangeRespawnAnim` | NetAvatar | `0x14050cdb0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `UpdateOwnedDeathAnim` | NetAvatar | `0x140527260` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `UpdateOwnedRespawnAnim` | NetAvatar | `0x140527450` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnEquipNewItem` | NetAvatar | `0x14050d8e0` | Existing session/social/trade/modern handler |
| `OnChangePlasmaGlobeHeartStyle` | NetAvatar | `0x14050cce0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnRequestPlasmaGlobeHeartLocalHour` | NetAvatar | `0x140510f20` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnChangeAirBalloonStyle` | NetAvatar | `0x14050cb60` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnChangePureBeingMode` | NetAvatar | `0x14050cd60` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnChangeRoleSkin` | NetAvatar | `0x14050cff0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnChangeRoleIcon` | NetAvatar | `0x14050cef0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnAction` | NetAvatar | `0x14050bbe0` | Existing session/social/trade/modern handler |
| `OnInvis` | NetAvatar | `0x14050e180` | Existing session/social/trade/modern handler |
| `OnDataConfig` | NetAvatar | `0x14050d630` | Existing session/social/trade/modern handler |
| `OnCountryState` | NetAvatar | `0x14050d390` | Existing session/social/trade/modern handler |
| `OnSuperSupportState` | NetAvatar | `0x140512810` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnWepSfx` | NetAvatar | `0x1405169e0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnRaceStart` | NetAvatar | `0x140510e20` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnRaceEnd` | NetAvatar | `0x140510e10` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnCountdownStart` | NetAvatar | `0x14050d330` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnCountdownEnd` | NetAvatar | `0x14050d310` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `SetRespawnPos` | NetAvatar | `0x1405225e0` | Existing session/social/trade/modern handler |
| `OnChallengeFlags` | NetAvatar | `0x14050cae0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetFriendOfWorldOwner` | NetAvatar | `0x140511e00` | Existing session/social/trade/modern handler |
| `OnFactionDataChanged` | NetAvatar | `0x14050d920` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnGuildDataChanged` | NetAvatar | `0x14050e040` | Existing session/social/trade/modern handler |
| `OnMadHatterUpdate` | NetAvatar | `0x14050f230` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnTeaSoakedUpdate` | NetAvatar | `0x140512860` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnBalloonBunnyUpdate` | NetAvatar | `0x14050c750` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnDisguiseChanged` | NetAvatar | `0x14050d860` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnAvatarBePaintBalled` | NetAvatar | `0x14050c4c0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnTileBePaintballed` | NetAvatar | `0x140512870` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnPaintTile` | NetAvatar | `0x14050f680` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnBillboardChange` | NetAvatar | `0x14050c810` | Existing session/social/trade/modern handler |
| `OnTransmutateLinkDataModified` | NetAvatar | `0x1405140b0` | Existing session/social/trade/modern handler |
| `OnFlagMay2019` | NetAvatar | `0x14050dcc0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetSpikeCheck` | NetAvatar | `0x1405124b0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `BombDetonated` | NetAvatar | `0x1405047d0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnPianoWingsUpdate` | NetAvatar | `0x14050f7c0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnDaylightDragon` | NetAvatar | `0x14050d6a0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnRiftCape` | NetAvatar | `0x140511060` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnRiftWings` | NetAvatar | `0x140511070` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnInfinityCrown` | NetAvatar | `0x14050e160` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnInfinityAura` | NetAvatar | `0x14050e150` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnInfinityWeapon` | NetAvatar | `0x14050e170` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnBannerBandolier` | NetAvatar | `0x14050c7a0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnEqAura` | NetAvatar | `0x14050d8d0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnMusicalMaestro` | NetAvatar | `0x14050f290` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnMinokawaWings` | NetAvatar | `0x14050f280` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnScarfOfSeasons` | NetAvatar | `0x140511080` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnCernuousMask` | NetAvatar | `0x14050cad0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnHitVFX` | NetAvatar | `0x14050e110` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnPineapplePizzaPaddleUpdate` | NetAvatar | `0x14050f860` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnAddRemoveItemTag` | NetAvatar | `0x14050c290` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnItemVariablesHasChanged` | NetAvatar | `0x14050e1c0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetItemTransform` | NetAvatar | `0x140511e50` | Existing session/social/trade/modern handler |
| `OnClearItemTransforms` | NetAvatar | `0x14050d280` | Existing session/social/trade/modern handler |
| `OnFashionShowUpdate` | NetAvatar | `0x14050dc00` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnRender` | GameLogicComponent | `0x14055c740` | Ignored: component lifecycle entry, not a server message |
| `OnUpdate` | GameLogicComponent | `0x140562680` | Ignored: component lifecycle entry, not a server message |
| `OnReconnect` | GameLogicComponent | `0x14055c4e0` | Effect: disconnect and rerun the login at once |
| `OnSpawn` | GameLogicComponent | `0x14055f5c0` | Existing session/social/trade/modern handler |
| `OnLogout` | GameLogicComponent | `0x14055acf0` | Effect: Kill (`action\|quit`, disconnect, no reconnect); arg0 != 0 sets `clear_login_data` |
| `OnRemove` | GameLogicComponent | `0x14055c630` | Existing session/social/trade/modern handler |
| `OnConsoleMessage` | GameLogicComponent | `0x140559290` | Existing session/social/trade/modern handler |
| `OnSDBroadcast` | GameLogicComponent | `0x14055c8e0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnTalkBubble` | GameLogicComponent | `0x140560f20` | Existing session/social/trade/modern handler |
| `OnTextOverlay` | GameLogicComponent | `0x140561f50` | Existing session/social/trade/modern handler |
| `OnPersistentNPCMessage` | GameLogicComponent | `0x14055be10` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnPersistentNPCMessageInputDependent` | GameLogicComponent | `0x14055bf20` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnClearNPCMessage` | GameLogicComponent | `0x140559160` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnFTUECameraLock` | GameLogicComponent | `0x140559f80` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnTutorialArrow` | GameLogicComponent | `0x140562300` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnClearTutorialArrow` | GameLogicComponent | `0x140559170` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnClearAllTutorialArrows` | GameLogicComponent | `0x140559150` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnDailyRewardRequest` | GameLogicComponent | `0x140559930` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnWinterRallyRequest` | GameLogicComponent | `0x140563810` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnCardBattleDialogRequest` | GameLogicComponent | `0x140558e30` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnDailyChallengeRequest` | GameLogicComponent | `0x140559450` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnResetInventoryPosRequest` | GameLogicComponent | `0x14055c8a0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnActivateMenusRequest` | GameLogicComponent | `0x1405532f0` | Ignored: 5.63 handler is a bare `ret` |
| `OnHideMenusRequest` | GameLogicComponent | `0x14055a890` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnAutoSetChatToWorldRequest` | GameLogicComponent | `0x140558c40` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnFTUEWorldSwitchSetActive` | GameLogicComponent | `0x14055a130` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnWorldMenuFTUEMessageRequest` | GameLogicComponent | `0x140563940` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `FTUESetBeginingState` | GameLogicComponent | `0x14054d3e0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `FTUESetLastState` | GameLogicComponent | `0x14054d4c0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `FTUESetInventoryUIHeightPercent` | GameLogicComponent | `0x14054d420` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `CloseWorldMenuFTUEMessage` | GameLogicComponent | `0x14054c280` | Ignored: 5.63 handler is a bare `ret` |
| `ShowStartFTUEPopup` | GameLogicComponent | `0x14056cba0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnStoreRequest` | GameLogicComponent | `0x140560580` | Existing session/social/trade/modern handler |
| `OnSurveyRequest` | GameLogicComponent | `0x140560dd0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnStorePurchaseResult` | GameLogicComponent | `0x1405604d0` | Existing session/social/trade/modern handler |
| `OnZoomCamera` | GameLogicComponent | `0x140563980` | Existing session/social/trade/modern handler |
| `OnPinchMod` | GameLogicComponent | `0x14055c210` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnHelpRequest` | GameLogicComponent | `0x14055a4b0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnCommunityHubRequest` | GameLogicComponent | `0x1405591a0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnUbiclubRequest` | GameLogicComponent | `0x140562570` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnFailedToEnterWorld` | GameLogicComponent | `0x14055a170` | Existing session/social/trade/modern handler |
| `SetHasGrowID` | GameLogicComponent | `0x14056bee0` | Existing session/social/trade/modern handler |
| `SetHasAccountSecured` | GameLogicComponent | `0x14056bea0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `GrowIDChanged` | GameLogicComponent | `0x14054e470` | Existing session/social/trade/modern handler |
| `SetShowChatOnlyFromFriends` | GameLogicComponent | `0x14056c800` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetBux` | GameLogicComponent | `0x14055eaa0` | Existing session/social/trade/modern handler |
| `OnSetDungeonToken` | GameLogicComponent | `0x14055f0b0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetVouchers` | GameLogicComponent | `0x14055f480` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnParticleEffect` | GameLogicComponent | `0x14055b8e0` | Existing session/social/trade/modern handler |
| `OnParticleEffectV2` | GameLogicComponent | `0x14055ba10` | Stored + log (no V2 emitter system; also built from game packet 36) |
| `OnItemEffect` | GameLogicComponent | `0x14055a930` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnAddNotification` | GameLogicComponent | `0x140558ba0` | Existing session/social/trade/modern handler |
| `OnStartTrade` | GameLogicComponent | `0x140560420` | Existing session/social/trade/modern handler |
| `OnForceTradeEnd` | GameLogicComponent | `0x14055a2d0` | Existing session/social/trade/modern handler |
| `OnTradeStatus` | GameLogicComponent | `0x1405620b0` | Existing session/social/trade/modern handler |
| `OnPartyUIUpdate` | GameLogicComponent | `0x14055bb50` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnDisableRemoveIAPScreen` | GameLogicComponent | `0x140559a80` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnToggleBetaMode` | GameLogicComponent | `0x140561fd0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetBetaMode` | GameLogicComponent | `0x14055e870` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetBetaSilent` | GameLogicComponent | `0x14055e9a0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSendIAPConfirmation` | GameLogicComponent | `0x14055e790` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetBaseWeather` | GameLogicComponent | `0x14055e7d0` | Existing session/social/trade/modern handler |
| `OnSetCurrentWeather` | GameLogicComponent | `0x14055ee10` | Existing session/social/trade/modern handler |
| `OnRestorePurchases` | GameLogicComponent | `0x14055c8b0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnPlanterActivated` | GameLogicComponent | `0x14055c360` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnMagicCompassTrackingItemIDChanged` | GameLogicComponent | `0x14055b410` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnEmoticonDataChanged` | GameLogicComponent | `0x140559e90` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnPaw2018SkinColor1Changed` | GameLogicComponent | `0x14055bd90` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnPaw2018SkinColor2Changed` | GameLogicComponent | `0x14055bdd0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetRoleSkinsAndTitles` | GameLogicComponent | `0x14055f2d0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnAchievementCompleted` | GameLogicComponent | `0x1405532b0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnAchievementProgress` | GameLogicComponent | `0x1405532e0` | Ignored: 5.63 handler is a bare `ret` |
| `onShowCaptcha` | GameLogicComponent | `0x140573090` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnCaptchaFailed` | GameLogicComponent | `0x140558e20` | Ignored: 5.63 handler is a bare `ret` |
| `OnClashEventIsActiveChanged` | GameLogicComponent | `0x140559110` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnUbiClubRewardGiven` | GameLogicComponent | `0x140562560` | Ignored: 5.63 handler is a bare `ret` |
| `InviteEnterFailed` | GameLogicComponent | `0x140552240` | Ignored: 5.63 handler is a bare `ret` |
| `OnWrongDetails` | GameLogicComponent | `0x140563970` | Ignored: 5.63 handler is a bare `ret` |
| `OnFriendOnlineID` | GameLogicComponent | `0x14055a2f0` | Ignored: 5.63 handler is a bare `ret` |
| `OnThrowToStartMenu` | GameLogicComponent | `0x140561fc0` | Ignored: 5.63 handler is a bare `ret` |
| `OnAchievementListLogon` | GameLogicComponent | `0x1405532d0` | Ignored: 5.63 handler is a bare `ret` |
| `OnOpenTapjoyTV` | GameLogicComponent | `0x14055b860` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnUpdatePVENPC` | GameLogicComponent | `0x1405632b0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnCorrectNPCPos` | GameLogicComponent | `0x140559410` | Ignored: 5.63 handler is a bare `ret` |
| `OnActivatePVENPCManager` | GameLogicComponent | `0x140553800` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `NPC_target_update` | GameLogicComponent | `0x140563310` | Ignored: 5.63 handler is a bare `ret` |
| `OnDeactivatePVENPCManager` | GameLogicComponent | `0x140559a60` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnTodaysDate` | GameLogicComponent | `0x14055c3f0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnReceivedZodiacMode` | GameLogicComponent | `0x14055c490` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetMissionTimer` | GameLogicComponent | `0x14055f190` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnShowDialogMessage` | GameLogicComponent | `0x14055f560` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnHideDialogMessage` | GameLogicComponent | `0x14055a7c0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnStorylineStatsUpdate` | GameLogicComponent | `0x140560c90` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnEndMission` | GameLogicComponent | `0x14055b460` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `HideTimer` | GameLogicComponent | `0x14055a8d0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `HideWOTDCoin` | GameLogicComponent | `0x14055a910` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `ShowWOTDCoin` | GameLogicComponent | `0x14055f5b0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnDisabledParticleList` | GameLogicComponent | `0x140559a90` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnUpdateRespawnTimeout` | GameLogicComponent | `0x140563320` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnUpdateThanksGivingBossUI` | GameLogicComponent | `0x140563360` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `CrashTheGameClient` | GameLogicComponent | `0x140559420` | Logged only (native deliberately crashes) |
| `OnPlayerLeveledUp` | GameLogicComponent | `0x14055c3e0` | Existing session/social/trade/modern handler |
| `OnSendFavItemsList` | GameLogicComponent | `0x14055a390` | Existing session/social/trade/modern handler |
| `OnFavItemUpdated` | GameLogicComponent | `0x14055a240` | Existing session/social/trade/modern handler |
| `OnRequestNativeAppReview` | GameLogicComponent | `0x14055c880` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnTriggerCrashlyticsNFE` | GameLogicComponent | `0x140562180` | Logged only (crash reporting is out of scope) |
| `OnSendToServer` | ConnectionScreenController | `0x140ae6680` | Existing session/social/trade/modern handler |
| `OnReconnect` | ConnectionScreenController | `0x140ae6b70` | Effect: disconnect and rerun the login at once |
| `OnRequestHoustonPricing` | OnlineGameController | `0x140b0d440` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnRequestWorldSelectMenu` | OnlineGameController | `0x140b0d310` | Existing session/social/trade/modern handler |
| `OnReconnect` | OnlineGameController | `0x140b0d8a0` | Effect: disconnect and rerun the login at once |
| `OnLogout` | OnlineGameController | `0x140b0d9d0` | Effect: Kill (`action\|quit`, disconnect, no reconnect); arg0 != 0 sets `clear_login_data` |
| `OnSendToServer` | OnlineGameController | `0x140b0d1e0` | Existing session/social/trade/modern handler |
| `OnSuperMainStartAcceptLogonHrdxs47254722215a` | OnlineGameController | `0x140b0daf0` | Existing session/social/trade/modern handler |
| `OnRedirectServer` | OnlineGameController | `0x140b0e060` | Effect: stores openBetaParams (server, port, token), Kill, reconnect at once (direct connect to that server is not wired: the runtime reruns discovery) |
| `OnToggleBetaMode` | OnlineGameController | `0x140b0d1f0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetBetaMode` | OnlineGameController | `0x140b0db00` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetBux` | OnlineGameController | `0x140b0da70` | Existing session/social/trade/modern handler |
| `OnSetNpcXMLIndexes` | OnlineGameController | `0x140b0d6a0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetDungeonXMLIndexes` | OnlineGameController | `0x140b0d850` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetDungeonWorldInfo` | OnlineGameController | `0x140b0d6c0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `HidePearlCurrency` | OnlineGameController | `0x140b0dad0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `ShowPearlCurrency` | OnlineGameController | `0x140b0d490` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetPearl` | OnlineGameController | `0x140b0d2c0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSendSeedDiaryData` | OnlineGameController | `0x140b0dd40` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnOverrideGDPRFromServer` | OnlineGameController | `0x140b0d560` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetFeatureEnableFlags` | OnlineGameController | `0x140b0d420` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnWeatherMachineChanged` | OnlineGameController | `0x140b0dcb0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnDialogRequest` | DialogController | `0x140b4b300` | Existing session/social/trade/modern handler |
| `OnDialogRequestRML` | DialogController | `0x140b4b2f0` | Existing session/social/trade/modern handler |
| `OnRequestWorldSelectMenu` | WorldSelect | `0x140b56800` | Existing session/social/trade/modern handler |
| `OnDialogRequest` | WorldSelect | `0x140b566b0` | Existing session/social/trade/modern handler |
| `OnFailedToEnterWorld` | WorldSelect | `0x140b56820` | Existing session/social/trade/modern handler |
| `OnSetDungeonSouls` | DungeonWorldUIController | `0x140b77d20` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnModDungeonSouls` | DungeonWorldUIController | `0x140b77ce0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnEventButtonDataSet` | EventsDataController | `0x140b82d40` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnFtueButtonDataSet` | EventsDataController | `0x140b82f20` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnActiveAuctionUpdate` | EventsDataController | `0x140b82d60` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnActiveAuctionUpdate` | AuctionBlockBidController | `0x140b8f800` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnRequestAuctionPage` | AuctionController | `0x140b99430` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnDungeonRankData` | Dungeon rank | `0x140bb2450` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnDungeonChallengeActivate` | Dungeon challenge | `0x140bbe5c0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnDungeonChallengeGiveUp` | Dungeon challenge | `0x140bbdfa0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnRequestMailPage` | MailBoxController | `0x140bd48c0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnRequestClaimMailReward` | MailBoxController | `0x140bd48d0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnRequestReadMailMsg` | MailBoxController | `0x140bd48b0` | Ignored: 5.63 handler is a bare `ret` |
| `OnRequestClaimRewardsMany` | MailBoxController | `0x140bd49e0` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnRequestClaimMailReward` | Mail | `0x140bd6580` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnNightMarketPurchaseResult` | NightMarket | `0x140bdbf20` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnNightMarketRerollResult` | NightMarket | `0x140bdbd90` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnSetClothing` | Wardrobe | `0x140bfe680` | Existing session/social/trade/modern handler |
| `OnWardrobePresetUpdate` | WardrobeSaveLoadUiController | `0x140c04200` | Stored (last arguments, bounded) + debug log; feature not reconstructed |
| `OnWorldLockStorageResponse` | WorldLockStorageController | `0x140c0ba80` | Stored (last arguments, bounded) + debug log; feature not reconstructed |

### 6.1 Packet types, game packets and text actions (5.63)

- `ProcessPacket` 0x140429120, jump table 0x14042966c: type 5 (0x1404293c1) converts the
  text (0x140680160) and calls the client's message signal with `[text, uint 5]`; type 9
  (0x1404295b0 -> 0x140abc3f0) and 10 (0x1404295c9 -> 0x140abb030) pass `data+4, len-4` to
  the world snapshot state/event readers; type 12 (0x140429590 -> 0x140abc290) only when
  `len > 4`, `CheckServerProtocol() >= 0xe5` and 0x140552a30 returns true; 2, 8, 11 are
  unknown and logged. The client keeps the type 5 text and the last 9/10/12 body.
- Game packet 29 (0x140564636): OnSetPos(+0x18) on the avatar with net ID +4; for the local
  avatar (`NetAvatar+0x128 == 0`, 0x140552320) OnZoomCamera(10000.0, 1000); OnSetFreezeState(0);
  PlayPositioned `audio/door_open.wav` when +0x14 == 0, `audio/teleport.wav` when 1.
  Implemented.
- 36 builds `OnParticleEffectV2(uint +4, vec2 +0x18, float +0x28, float +0x20)` with the
  header delay (implemented as a callback, stored). 37 stores byte +1 and int +4 when +4 != 0;
  38 stores the tile value with a 30 s expiry; 40 puts item +0x14 into the first empty quick
  slot 1-3 unless the item type is 0x14 (0x140688750 writes PlayerItems+0x50). 39 loads the
  extension as player-tribute data and writes `player_tribute.dat` (the client writes its own
  cache, never the game's). 19, 27, 28, 31, 32, 33, 41, 42 are stored only.
- `play_music` (OnTextGameMessage 0x140561471): `file|`, `delayMS|`; `stop` clears GameLogic+0x318
  and calls StopMusic 0x140c0c980, otherwise SendGame type 0x14 PLAY_MUSIC. `add_notification`
  (0x14056169b): `imageFile|`, `msg|`, `audioFile|`, `delayMS|` -> `OnAddNotification([imageFile,
  msg, audioFile])` after delayMS, then `OnAddLog([msg])` 1000 ms later (0x140561a55), which is
  unregistered. 5.43 is identical.

### 6.2 Acceptance slots 5 and 6, tribute

- 5.63 `OnInitialLogonAccepted` 0x140b08360: slot 5 is split on `|`, each token on `=`.
  Before the token loop the server protocol is reset to 15 (`SetServerProtocol` 0x14039b820,
  App+0xdc0, called at 0x140b0889d); `proto` sets it (0x140b08c6c..0x140b08c9d) and, when
  >= 0x89, `enable_msg_icon`. App+0xdc0 is the field packet 17 compares with 44, so the
  acceptance value replaces the `server_data.php` value. Other keys found:
  `use_beta_files`, `use_mod_beta_files`, `choosemusic`, `game_theme`, `active_holiday`,
  `wing_week_day`, `server_tick`, `clash_active`, `drop_lavacheck_faster`, `isPayingUser`,
  `usingTransmutationIcon`, `usingIgnoreSeal`, `usingStoreNavigation`, `enableInventoryTab`,
  `exclusiveInventoryTabs`, `enableInventoryTabExculseMobile`, `bigBackpack`, `eventButtons`
  (0x14054df90 at 0x140b0931d) and `m_clientBits` (only with protocol >= 0xcb, 0x140b09689).
  The client parses all tokens, applies `proto` and keeps `server_tick` (with the client
  clock) and `m_clientBits`; the rest are stored.
- Slot 6 is the server player-tribute hash. 5.63 `ConnectOnLogonAccepted` (0x140b0531b
  `player_tribute.dat`, 0x140b0584f..0x140b058b1): with a nonzero hash that differs from the
  `HashString` of the cached file it sends `action|refresh_player_tribute_data\n`; a match
  loads the file. 5.43 (141110c50) does this only on the `logonMode < 2` (item-check) path,
  after `refresh_item_data`. Implemented the same way.

### 6.3 OnRedirectServer, OnLogout, enter_game values

- OnlineGameController `OnLogout` 0x140b0d9d0 (as 5.43): arg0 uint, default 0; nonzero calls
  ClearUserLoginData (0x1408408b0/0x14080c6a0); then PopController (0x140ad40e0).
  GameLogicComponent `OnLogout` 0x14055acf0 logs "OnLogout: Clear data", calls
  `ENetClient::Kill` 0x140428ee0 and clears world data.
- OnlineGameController `OnRedirectServer` 0x140b0e060: openBetaParams (context+0xa0 -> +0x500):
  server = arg0 string, port = arg1 stored as int (5.43 converts a float), loginToken = arg2
  (+0x28). It then calls GameLogic OnLogout with uint 0 and pushes a new
  ConnectionScreenController (0x140b022d0 / 0x1408112a0). In 5.43 the controller's OnShow
  connects straight to `openBetaParams.server` with the token instead of running discovery;
  no 5.63 read of that field was found in the controller, so that part is 5.43 only.
- Long `enter_game` (5.63 0x140b04ba5..0x140b04ca7): `crossplaySetting|` is followed by an
  ostringstream that receives the literal 0 (`xor edx,edx` at 0x140b04be4 before 0x140391710),
  as in 5.43; `invitedWorld|` is followed by an empty string in 5.43. The captured
  `invitedWorld|\ncrossplaySetting|0` therefore matches the constants; the 5.63
  `invitedWorld` operand was not traced to the end.
- `aat`: not traced further (transfer builder 0x140812790 reads +0x68); left at 2.
- `fz`/`zf`: not recomputed. They derive from the running executable (size and HashString),
  and the shipped 5.63 EXE is packed, so the dump cannot reproduce the file bytes; the 5.62
  values stay, as recorded in `5.63-check-networking.md`.

## Implementation status (networking)

| Item | Status | 5.63 verification |
|---|---|---|
| Registry table and handling of all registered names | Done: 219 rows; Existing / Effect / Stored / Empty / Internal (`server_calls.rs`, `CALLS`) | Registrations and handler addresses read from the 5.63 dump; handler semantics of Stored names not reconstructed |
| Stored names (144) | Partial: arguments kept and logged; the features (FTUE, missions, dungeon, auction, mail, night market, beta mode, currencies other than gems, PvE, etc.) are not drawn | Addresses only |
| OnLogout | Done (Kill + clear-login flag); the runtime does not consume `clear_login_data` yet | 5.63 bodies read |
| OnRedirectServer | Partial: target stored, Kill, immediate reconnect; the runtime still reruns discovery instead of connecting to the stored server | 5.63 body read; direct connect 5.43 only, unverified in 5.63 |
| OnReconnect (server-sent) | Done: disconnect and immediate re-login | Static; not runtime-verified |
| CrashTheGameClient / OnTriggerCrashlyticsNFE | Logged only by design | 5.63 |
| Packet type 5 | Partial: text kept in `server.error_text`, not shown (the signal's UI consumer is not recovered) | 5.63 |
| Packet types 9 / 10 / 12 | Partial: last body kept; snapshot readers not reconstructed | 5.63 dispatch read |
| Game packet 29 | Done | 5.63 |
| Game packet 36 | Done as a scheduled OnParticleEffectV2 call; no V2 particles drawn | 5.63 |
| Game packets 37 / 38 | Partial: state kept; arrow/tile highlight not drawn | 5.63 dispatch read |
| Game packet 39 | Done: data kept and written to this client's cache | 5.63 |
| Game packet 40 | Partial: `ftue_quick_slot` implemented and tested; the HUD (owner of the quick slots) does not read `server.ftue_quick_item` yet | 5.63 |
| Game packets 19, 27, 28, 31-33, 41, 42 | Partial: last packet kept and logged; 35 is handled by the interaction code (HandleSpecialEvent) when a world is loaded | Dispatch targets only |
| play_music | Done: `server.music` queue (Play at delay / Stop), drained in `runtime.rs` into `sound::play_music`/`stop_music` (sound-agent wiring) | 5.63 |
| add_notification | Done (delayed OnAddNotification; OnAddLog dropped as in 5.63) | 5.63 |
| Acceptance slot 5 settings | Done for `proto` (server protocol, default 15), `server_tick`, `m_clientBits`; other tokens stored | 5.63 |
| Acceptance slot 6 / refresh_player_tribute_data | Done | 5.63 |
| OnRedirectServer / OnLogout bodies, enter_game values | Documented (§6.3) | invitedWorld operand partly traced |
| aat source | Not done: not traced in the time available | — |
| fz / zf | Not changed: not provable from the packed EXE | — |

Tests: `client/src/network/server_calls_tests.rs` (12 tests).
