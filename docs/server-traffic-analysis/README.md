# Messaging Parity Gaps From The 2026-10-11 Play Session

The next implementation priorities are **Air Vent collision**, **wrench
requests and server-driven dialogs**, then **World Lock and Door Mover use**.
Most ordinary chat, punch, pickup and placement message formats already exist
in Rust. Several apparent failures were the supplied server ignoring a request,
not an absent Rust packet builder.

This pass analyzes recorded traffic and current source. It does not change
client/server runtime behavior, launch the reference game, inspect native memory,
or establish complete protocol/visual parity.

The subsequent [request implementation pass](implementation.md) now connects
the confirmed self/tile wrench, friends, gem-store and selected special-item
request routes, increases message retention and matches binary packet length.
The source audit below records the earlier baseline; consult that update for
current coverage and the remaining native UI/runtime checks.

## Capture And Provenance

| Property | Recorded value |
| --- | --- |
| Session | `session-2026-10-11T18-04-48.527Z-pid22228` |
| Raw log | `GrowtopiaServer/server/logs/session-2026-10-11T18-04-48.527Z-pid22228/traffic.jsonl` |
| SHA-256 | `a0906abf47b908d20c78d696d4884078b0dad5bc9ade7571444b8f2f19cd5a1c` |
| Size/events | 932,615 bytes; 1,931 sequential JSON events |
| Whole server run | 18:04:48.528-18:12:56.750 UTC; clean `session_end`, exit0 |
| Observed connection | One connection; connected 18:09:34.502 UTC (19:09:34.502 London) |
| Client advertisement | `game_version=2.994`, `protocol=63`, RX sequence24 |
| Application traffic | 288 received packets; 181 queued server replies |
| HTTP | One complete discovery request/response |
| Source audit baseline | Git commit `86b6f72` |

The user played the native reference client during this session. The log itself
records its advertised version, not the process executable/module identity; no
new debugger identity verification was performed in this analysis.

Packet references below use JSON `seq`, **not file line offsets in server.log**.
`cause_rx` connects synchronous replies/diagnostics to their requests. The
[sanitized summary](evidence/session-2026-10-11-summary.json) retains counts,
selected binary headers, request parameters, metadata and rejection evidence.
Login identifiers, credentials and chat prose are omitted; the raw capture
remains local and excluded from Git.
Rust `src/...` references below are relative to `title-client/`.

Modern offline item metadata was decoded directly from
`Growtopia v2-994/items.dat`: version26, 16,434 records, SHA-256
`0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a`.
This hash matches the session launcher's `inputs.json`. It is the chosen offline
metadata authority, not proof of the native client's actual in-memory item
records. No item-refresh request or subtype16 transfer occurred in this capture;
the actual native cached database was not dumped.

The second saved session (`...18-06-24.734Z-pid17432`) was a launcher lifecycle
check with no play connection and is excluded from gameplay findings.

## What Was Sent

| Client packet | Count | Evidence / result |
| --- | ---: | --- |
| Type2 login | 1 | seq24; accepted |
| Type2 `enter_game` | 1 | seq52; world selector returned |
| Type3 `join_request` | 1 | seq66; TEST map, inventory and local spawn returned |
| Type4 subtype0 movement/action state | 185 | seq80-1912; position, velocity and action flags |
| Type4 subtype3 tile action | 44 | 13 fist, 5 World Lock, 10 Air Duct, 4 Air Vent, 6 Wrench, 6 Door Mover |
| Type4 subtype11 pickup | 4 | seq273/281/383/420; object/inventory replies |
| Type2 `wrench` | 7 | seq433-523; all target local netid1; no reply |
| Type2 `input` | 12 | 5 `/give`, 5 `/find`, 1 failed `/drop`, 1 ordinary chat |
| Type2 `drop` | 6 | seq605-670; item242 or2; no reply |
| Type2 `trash` | 3 | seq641/648/655; item242; no reply |
| Type2 `info` | 2 | seq678/686; item2, count2; no reply |
| Type2 `store` | 3 | seq634 bottommenu; seq721/728 gem; no reply |
| Type2 `friends` | 2 | seq735/742; no reply |
| Type2 `respawn` | 1 | seq749; killed/freeze/position/unfreeze callbacks |
| Type2 `growid` | 1 | seq791; no reply |
| Type4 subtype18 | 4 | seq797/803/809/821; alternating integer at offset48; no reply |
| Type4 subtype24 | 1 | seq60 after selector, before join; no reply |
| Type4 subtype25 | 10 | seq216-1923; periodic state-bearing packet; no reply |

The server explicitly ignored 39 requests: 24 unsupported text actions and 15
unsupported binary updates. It rejected another 17 subtype3 actions: five World
Lock attempts, six tile-wrench attempts and six Door Mover attempts. These are
fixture gaps; ignored traffic must not be treated as optional native behavior.

## Implementation Queue

This table records the initial capture analysis. [Request implementation](implementation.md)
and the subsequent [generic-dialog pass](../dialog-research/README.md) document
the implemented routes, bounded dialog UI, native evidence and remaining gaps.

| Priority | Work | Current Rust status | Completion evidence needed |
| --- | --- | --- | --- |
| 1 | Air Vent collision/action behavior | Placement action9 is supported, but movement collision3 returns an error | Overlap/approach/leave the placed vent in matched native/Rust scenes; recover its directional/state conditions |
| 1 | Self/player and tile wrench routes | No text wrench builder; `edit_tile` explicitly rejects Wrench32 | Self target sends observed text envelope; tile target sends observed subtype3; remote target requires a second-player capture |
| 1 | Server-driven dialog flow | `OnDialogRequest` and submit/cancel UI/serialization absent | Capture actual dialog callback, render controls, submit/cancel and verify resulting replies |
| 2 | World Lock242 and Door Mover1404 | Actions3/8 blocked before send and unsupported as tile changes | Preserve observed requests; recover special responses, world/tile state and permissions from Windows and supported fixture replies |
| 2 | Inventory Drop/Trash/Info completion | Request builders/UI already present; response workflow absent | Existing request opens a real dialog; quantity validation, confirmation, cancel and authoritative inventory/object updates |
| 2 | Console scrolling/retention | Console retains 32 messages, renderer has no complete native scroll flow | Process the observed 94-reply search burst without losing access to its earlier results; determine native retention separately |
| 3 | Friends, gem-store and GrowID routes | Friends sender absent; store supports only bottommenu; GrowID sender present | Add missing entry routes and recover their callback/dialog branches |
| 3 | Subtypes18/24/25 | No senders; unsupported inbound updates silently ignored | Identify native producer/consumer and conditions; compare fields/timing without hardcoding captured values |
| 3 | Login identity/discovery completeness | Minimal four-field guest login and explicit endpoint | Recover extra field algorithms, privacy/settings gates and discovery details for broader compatibility |
| 3 | Movement/framing details | Core action flags exist; native binary messages have one extra trailer byte | Compare trigger-specific flags/order and intended framing with native; retain tolerant readers |

Priority reflects this capture's practical impact. It does not authorize a
server rewrite. Narrow fixture responses may be needed to expose a client
branch that the supplied listener currently cannot reach.

### Air Vent Is A Concrete Movement Gap

Modern record2810 is **Air Vent**, action9, collision3. Native requests
seq1221/1234/1252/1265 placed it at `(59,23)`, `(59,24)`, `(60,24)` and `(60,23)`.
The server returned subtype3 placement and subtype9 inventory snapshots.
Air Duct2796 is action18/collision0 and was also accepted ten times.

Rust can send and apply both ordinary placement actions
(`src/interaction.rs:34`, `:48`, `src/network/session.rs:649`). However,
`src/avatar.rs:1123` handles collision0/1/2/4/5/7/9 and rejects other values at
`:1144`. When the actor overlaps an Air Vent during a relevant collision query,
that code returns `unsupported player collision type 3`; the error propagates
through `Session::step_players` to `Connection::move_players`
(`src/network/mod.rs:205`), which fails the session.

This failure path is confirmed by source inspection, not by launching Rust
against the captured scene. Implement the recovered collision3 semantics and
associated tile behavior. Treating all vents as solid/empty would be a guess.

### Wrench Has Two Observed Request Paths

Self-wrenching used type2 text seven times:

```text
action|wrench
|netid|1
```

The lowercase key `netid` and leading `|` are part of the observed envelope.
There was one actor/connection, so these packets establish self targeting, not
other-player selection, permissions or social-menu behavior.

Tile wrenching used subtype3 with item32 in absolute offset24 and tile X/Y at
48/52, for example seq1328 targets `(60,24)`. The server incorrectly routes
this into its generic placement branch and rejects action1 as special gameplay.
Rust instead refuses to send it at `src/network/session.rs:664`.

Implement separate actor hit-testing and tile targeting with the applicable
request path. Recover reach/repeat/modifier rules before sharing all ordinary
punch gates. The capture contains no wrench dialog response, because the
fixture implements neither request route.

### Dialog Requests Are The Main Missing UI/Protocol Flow

Native inventory/menu requests were correctly emitted, but the fixture produced
no response. Rust already emits these exact request shapes from
`Session::hud_request` (`src/network/session.rs:856`) and the connected runtime
action path (`src/runtime.rs:542`):

```text
action|drop
|itemID|242

action|trash
|itemID|242

action|info
|itemID|2
|count|2
```

The source has no `OnDialogRequest` handling. Consequently, adding only a drop
or trash sender would duplicate existing work. The next slice needs bounded
dialog parsing/model/UI, focus and numeric input, confirmation/cancel handling,
and serialization of the actual native submissions.

No `dialog_return` packet or `OnDialogRequest` callback was captured. Their exact
records, dialog names, button keys and cancellation semantics remain research
tasks. Do not infer them from community protocol lists or invent fixed dialogs
and call them recovered. The ordinary `/drop 2 122` chat command at seq540 was
rejected for insufficient inventory; this session contains no successful drop
or trash completion.

Store also used `location|gem`, whereas Rust always emits
`location|bottommenu`. Friends has no Rust sender. GrowID already sends the
observed request; its account/dialog continuation is missing. No account
authentication or credentials were exercised by this guest recording.

### Special Items Still Use The Ordinary Request Envelope

World Lock242 (modern action3) used subtype3 at seq694/875/891/907/928.
Door Mover1404 (action8) used seq1726/1747/1768/1789/1805/1826. Their packet
layouts match ordinary item use: selected item at24, position28/32, tile48/52,
with facing flag0x10 on the leftward Door Mover attempts.

`Session::edit_tile` filters these actions at `:672`, and
`interaction::tile_change_at` only implements ordinary actions/seeds. The world
reader can bound and preserve lock extra kind3 as opaque `TileExtra::Known`
(`src/world.rs:209`); this is not lock ownership/access behavior. Door rendering
and a loaded main-door label also do not implement relocating the main door.

Implement the send path together with the required reply/state handlers:
typed lock owner/access/flags, the applicable tile updates and dialogs, and
authoritative relocation of the main door. The fixture rejected every attempt,
so this capture establishes neither those reply shapes nor successful placement.
Keep item use distinct from successful inventory consumption.

### Existing Chat Needs A Larger Usable Console Flow

The chat envelope matches `Session::send_chat` (`:159`):
type2 `action|input\n|text|...`. Server text replies are type3
`action|log\nmsg|...`, already consumed in `receive`.

At seq1480 a `/find` request generated 94 log replies, queued over 35.593ms.
Both the text-log and `OnConsoleMessage` branches retain only 32 entries
(`session.rs:207` and `:514`); the displayed history also truncates at 32
(`src/runtime.rs:1059`). Rust therefore cannot retain the full result burst,
even if it arrives over several polls. Add scrolling/retention appropriate
to the native console and verify long command results. Packet delivery alone
does not establish how many lines the native GUI retains or displays.

The five `/give` requests included four successes and one nonnumeric-argument
error. Those replies and authoritative inventory snapshots need no new basic
message class. Avatar chat bubbles remain outside observed coverage: this
fixture returned plain logs, not `OnTalkBubble`.

### Binary Subtypes18/24/25 Need Identification

All fifteen packets were 61 bytes, with no extension and one surplus framing
byte. Numbers below are **absolute packet offsets including the type4 envelope**.
Names like `tile` and `velocity` in the summary are generic aliases, not proof
of meaning for these subtypes.

| Subtype | Observed contents | What is established / unresolved |
| --- | --- | --- |
| 18 | offset 8=1; offset 48 alternates 1,0,1,0; other header fields zero | Boolean state for local actor is plausible. Association with chat/icon state is a hypothesis requiring producer recovery and matched input capture. |
| 24 | offset 8=-1; remaining header fields zero; seq60 immediately after selector | Menu/startup notification is observed. Exact purpose, trigger and any required reply are unknown. |
| 25 | offset 8=0; offset 12=726; offset 24=5; position-like 28/32 varies with actor; offset 36 float136; other fields zero | Ten repeated updates; consecutive intervals 15.215-18.718 seconds. This is not enough to establish a timer period or meanings of 726/5/136. |

The fixture prints `UNEXPECTED binary` for each. Rust has no corresponding
senders, and `Session::receive` falls through to `Ok(())` for unsupported
updates (`:392`). Recover both direction-specific uses from Windows before
implementing any response or generating placeholder telemetry. Do not globally
label these values as ping, anti-cheat, typing or integrity without evidence.

### Lower-Priority Login, Flags And Framing Differences

Native login has 20 keyed fields, including the four Rust sends. Additional
keys are `GDPR`, `cbits`, `deviceVersion`, `f`, `fhash`, `fz`, `hash`, `hash2`,
`lmode`, `mac`, `meta`, `platformID`, `player_age`, `rid`, `wk`, `zf`.
The fixture ignores most of them and accepts Rust's minimal login. Full
compatibility needs recovered derivation/settings gates, not copied machine
identifiers from this recording. Guest login does not establish GrowID auth.

Native subtype0 and subtype3/11 requests are 61 bytes; current Rust builders
emit 60-byte binary packets (`avatar.rs:528`, `interaction.rs:164`). Existing
readers accept the extra byte under recovered minimum-length rules. This is a
byte-framing difference, not evidence of an interaction failure. Normalize or
explicitly compare the trailer when making golden packet fixtures.

Movement flags include 0x10 facing, 0x20 standing, 0x80 jump, 0xA00 punch,
0xC00 build and0x4000 pickup combinations, which current builders already use.
Initial state flag4 and post-respawn0x2804 deserve trigger-specific comparison:
Rust's respawn accumulator sets0x2800 (`avatar.rs:166`), and an accumulated
header may carry other bits. Do not globally add4 based on a single transition.
The 200ms normal-send policy exists in Rust and prior Windows static evidence;
the capture's irregular event/action sends do not prove a universal 5Hz rate.

## What This Session Does Not Establish

- No second player: remote punching, wrench targeting, knockback, trade or social permissions are untested.
- No server-driven dialogs/submissions: confirmation, cancel, text/numeric validation and lock access edits are untested.
- No successful World Lock or Door Mover operation: their state/extra/reply behavior is absent.
- No equipment change, clothing callback, gem award, weather update, server redirect or reconnect.
- No world-validation request, exit/rejoin sequence, item transfer, or successful drop/trash sequence in this play recording.
- Queued server replies show fixture behavior; they do not prove native receipt, rendering or official-server policy.
- No matched Rust play trace, screenshot comparison or native-memory dump was taken for this analysis.

Existing `OnSetClothing`, actor callbacks, tree handling and inventory delta
handling should not be described as absent just because this recording did not
exercise them. Their broader parity remains governed by their existing evidence.

## Suggested Next Validation

1. Place the same Air Vent arrangement and measure native collision/motion;
   implement collision3, then compare Rust in the same world/viewport.
2. Capture self-wrench, tile-wrench and a second player's wrench/punch separately,
   using supported fixture replies to expose actual native dialogs.
3. Capture Drop/Trash/Info dialog open, confirm and cancel with small quantities,
   then implement the shared dialog flow and authoritative updates.
4. Capture successful World Lock placement/access edit and Door Mover use,
   recovering their Windows readers and typed tile state before implementation.
5. Toggle chat without sending, enter/leave the selector, and idle for a timed
   interval to isolate subtypes18/24/25. Verify their producers before naming them.
6. Run the same 94-result `/find` burst through Rust to validate retained,
   scrollable console output and request/reply order.

## Reproduce The Analysis

Run from the workspace root:

```powershell
python docs/server-traffic-analysis/analyze_capture.py GrowtopiaServer/server/logs/session-2026-10-11T18-04-48.527Z-pid22228/traffic.jsonl --items "Growtopia v2-994/items.dat" --compact --output docs/server-traffic-analysis/evidence/session-2026-10-11-summary.json
```

The helper validates consecutive event IDs and exact packet byte counts, groups
requests and correlated replies/diagnostics, handles leading-pipe nested keys,
and decodes the selected modern metadata through the supplied parser. It does
not implement a protocol engine or replay raw logins. Its optional metadata
inspection currently selects the eight item IDs relevant to this session.

## Guest join comparison, 2026-12-12

Run `python compare_join.py REFERENCE.jsonl CANDIDATE.jsonl` from this directory.
Use separate single-client server logs. This checks the first outbound join
request sequence and guest key sets only. Unknown action names are grouped
as other. No login values are printed.

Compared the archived October 11 session (PID 22228, seq 24–66) with the
release Rust world-load probe (PID 7280 server, seq 20–55). Rust loaded TEST
100×60. Its four guest keys were a subset of the 20 observed in the archive.
The archive sent type 4 subtype 24 between enter_game and join_request.
The probe sent refresh_item_data before enter_game and validate_world before
join_request. Recheck with matched cache state and selector dwell time before
changing either request. Subtype 24 still needs producer evidence. This was
an offline comparison to an archive, with no fresh native run.

## 2.994 movement delivery, 2026-12-12

Run `python movement.py PATH_TO_TRAFFIC_JSONL CONNECTION_ID` for a numeric
view of client movement at the server. Times are receive gaps in microseconds.
The output excludes login, chat, addresses and raw payloads.

Both October 11 logs (server PIDs 22228 and 35008, connection 1) have the
same first three movement frames. Seq 80 is reliable with flags 0x4 at
(1600,768), velocity (0,17). Seq 86 settles at (1600,770) with flags 0x20
and no reliability, 118126 and 118522 us later respectively. Seq 91 repeats
the settled state reliably after 204447 and 203733 us. Jump flags 0x80 and
0x90 were unreliable. The new policy associates 0x4 with the first local
movement after spawn. Its exact native trigger remains inferred.

The December 12 server PID 7280 received the old Rust probe on connection 2
(seq 125–171, all reliable with initial flags zero). Release probes after the
change used connections 3 and 4. Seq 232 and 334 matched the archived initial
state. Seq 253 and 360 were unreliable jumps. Both finished grounded at
(1870,770) with reliable 0x20 (seq 273 and 380). Neither server trace includes
the preceding unreliable landing state. Connection 3 also has a longer gap
before jumping. Receive logs cannot establish where the updates went missing.
Both probes walked before the second sample. The original 118 ms initial
gap, periodic behavior, respawn markers and matched live inputs need follow-up.
The Rust test checks the sender's settle pair and immediate jump independently.
The modern profile retains its periodic idle behavior.
