# Worlds, connections, chat coverage and other recorded actions

Evidence is [the complete packet index](evidence/packet-index.csv), [selected exact action/callback payloads](evidence/worlds-and-other-actions.json) and [map structural projections](evidence/world-structure.json). Sequence numbers include connection events. Elapsed times use QPC frequency10000000 and first event9117474871165. All requests below are recorded modern5.59 behavior; no network requests were replayed.

## Connection and initial world lifecycle

| Sequence | +seconds | Observed event |
|---|---:|---|
| 1–4 | 0–0.2381343 | Connection1, RX type1 hello, TX type2 login, RX `OnSendToServer` |
| 5–8 | 0.2555305–0.6062673 | TX subtype26 zero header; connection2 event, hello, redirected login |
| 16–17 | 0.886–1.660 | TX subtype24/data1125432991/netID-1; `action|enter_game\n` |
| 30 | 2.281 | Initial inventory subtype9,15 stacks |
| 46–50 | 2.3486954–2.780 | Another redirect, subtype26, connection3, hello, login |
| 58–59 | 2.952 | Expanded enter_game, then repeated subtype24 |
| 73 | 3.089 | First world map, subtype4 extension48148 |
| 76–95 | 3.223–3.489 | State35, local spawn, parameters20, position, clothing, world-entry console, sounds |

The initial TX3 body has keys `protocol`, `ltoken`, `platformID`, `adc`; protocol is227. Later login packets include game_version5.59 and additional fields; their tokens/account values are intentionally not exported. Login structure is evidence of this authenticated session, not a recipe for generating valid authentication. Redirects #4/#46/#485/#775 carry typed callback arguments: slot1 is i32 port17113/17029/17108/17186 respectively; slots2/3 are i32 values and slot4 is a string containing routing/session data; slot5 is i32 1/2/3/3. #4 additionally has slot6 string. Sensitive values are omitted; argument types/indexes are retained.

Four zero-header subtype26 TX packets occur after these redirects and before the next connection. This ordering supports a disconnect-related role, but its native handler was not recovered here. Five hello packets belong to connection IDs1–5. The last event #889 is event_type2 with logger connection_id6; it does not establish a sixth successful login. IDs are logger bookkeeping, not authoritative session identifiers.

Expanded TX58/497/787 enter-game text is exactly:

```text
action|enter_game
invitedWorld|
crossplaySetting|0
```

Type24 TX16/59/498/788 repeats netID-1, flags0 and data1125432991. The value may relate to cached data validation; this capture does not recover its computation. No full item database transfer is retained. Modern offline item labels must not be mistaken for a dump of the native client's cache.

The first map is **TESTWORLD4000**, version27, flags0x40,100×60,6000 tiles. Local `OnSpawn` #77 establishes netID3, `colrect|0|0|20|30`, `posXY|1440|736`, `invis|0`, `mstate|0`, `smstate|0`, `type|local`. Country is `us`; identity/encrypted fields are omitted. `OnSetPos` #82 repeats [1440,736]. Server console #84 confirms entry and #85 reports world-lock access granted. Initial successful entry has no earlier retained `join_request`; do not invent one. The pre-capture navigation or server-selected login world is unknown.

Parameters20 #79/#849 have netID3/1, bytes6/7=128/128, f32(+20)=125, f32(+28/+32)=[1200,200], f32(+36/+40)=[250,1000]. Movement uses different semantics at these same offsets. These values are retained without claiming full modern physics-field names.

## Gazette opening and dismissal

RX96 (+3.4890696s) is the seventh observed `OnDialogRequest`, in addition to the six interaction dialogs detailed in the wrench/sign/lock report. Its slot1/string begins with a UTF-8 BOM (`ef bb bf`) and describes The Growtopia Gazette. The complete generic script is retained in selected evidence. It supplies color/label/spacer/text/image/URL directives, banner texture `interface/large/ww_day_03.rttex`, `OPENSTORE`/`OPENCOMMUNITY`/`OPENWORLD` actions, `set_survey_enabled|1` and `end_dialog|gazette||OK|`. None of those linked destinations was opened during this analysis.

TX110 (+8.512s) type2 returns exactly `action|dialog_return\ndialog_name|gazette\n`, with no buttonClicked field. This establishes dismissal/continuation, not clicking every offered link, purchasing its offers or visiting its featured world. Offered UI actions are distinct from executed actions.

## Leaving a world and selecting another

TX475 (+129.289s) application type3 contains `action|quit_to_exit`, followed by one zero byte and no text newline. Within about187ms, RX476 `OnSetPos([1440,736])`,477 door-shut sound,478 harvest analytics and479 `OnRequestWorldSelectMenu` arrive. The selector callback is slot1/string declarative UI and slot2/i32=0. Its observed directives are `add_filter`, `add_heading`, `add_floater`; headings include Top Worlds, My Worlds, Recently Visited Worlds. Floater values include world names, fractional sizes and numeric colors. It is a server-provided list, not a client-side map download.

The second exit is TX881 (+165.912s), followed by RX882 `OnSetPos([2112,736])`,883 door-shut,884 selector and885 prompt. The new world appears at the start of Recently Visited Worlds. Each exit returns to the selector without a new login at that point. Exit positioning callbacks alone do not establish that the avatar physically traversed a door.

## Failed joins

TX483 (+131.617s), type3, is exactly:

```text
action|join_request
name|TESTWORLD
invitedWorld|0
```

The server redirects #485, client sends subtype26 #486, connects #487, logs in #489, sends expanded enter_game #497 and subtype24 #498. RX530–532 (+134.195s) say “Unable to enter this world.” / “Failed to enter world for unknown reason.” and invoke **`OnFailedToEnterWorld` with no argument**. There is no map or local spawn in that attempt. RX533 calls `OnZoomCamera` with slot1/f32=10000, slot2/u32=1000; its exact local animation is not observed.

TX583 (+137.221s) repeats the same join_request on the existing connection. RX613–615 (+138.717s) repeat the failure messages/callback, without a retained redirect or new connection. Neither failure gives a specific permission, capacity or world-existence reason. The state should handle failure without assuming a map is forthcoming.

## Name validation and successful new-world join

Validation uses **type3 text**, separately from joining. Two exact retained exchanges:

| TX→RX | Request body, `\n` means literal newline | Reply meaningful body | TX/RX trailer |
|---|---|---|---|
| 718→719 | `action\|validate_world\nname\|P\n` | `action\|world_validated\navailable\|0\nworld_name\|P` | `d0` / `6c` |
| 766→767 | `action\|validate_world\nname\|worldtesting123\n` | `action\|world_validated\navailable\|1\nworld_name\|worldtesting123` | `00` / `00` |

The backslashes before pipes above escape Markdown only, not bytes. For #719 the raw final byte is ASCII `l` (`6c`), so naive whole-body text decoding yields `world_name|Pl`; the one-byte trailer interpretation yields `P`, matching the request. That framing interpretation is supported by the other captured sender trailers; the bytes themselves remain unambiguous. Request-response intervals are approximately0.561s and0.119s. No keyboard history is recorded: these samples cannot establish a universal debounce delay or prove every intermediate validation was suppressed.

TX773 (+152.079s), type3, is:

```text
action|join_request
name|worldtesting123
invitedWorld|0
```

Its final captured byte is `65` outside the meaningful text. Redirect775 arrives +152.300s; subtype26 #776, connection777, hello778, login779, enter_game787 and validation-like subtype24 #788 follow. **RX843 (+154.331s) is the map**;846 state35,847 local spawn,849 parameters20,852 position and854 entry console follow. The map name is uppercase **WORLDTESTING123**; local netID is now1 and position[2112,736]. Map arrival is about2.252s after the join request; this one interval is not a fixed timeout. RX854 reports zero other people. TX869 Rock10 placement is accepted by RX871 in this new world; one subsequent punch only produces damage feedback.

`available|1` is the observed positive name-validation result. Both successful world receipt and play are confirmed later. It does not by itself prove whether the server created a fresh database world or reused existing storage: no server persistence trace is in the capture.

## Modern map structure boundaries

Both maps use u16 version27, u32 flags64, u16 name length and name bytes, then u32 width,height,tile count. **Five additional bytes precede the tile stream**, unlike the older Rust map reader's immediate tiles: first map `d4 00 00 00 bd`, second `96 02 00 00 8f`. Their semantics are unresolved. Tile stream starts at extension38/40 respectively. Each ordinary tile has u16 foreground/background/parent/flags; extra-bearing samples reconcile using type1 door,2 sign,3 lock,4 tree,42 opaque body. The bounded decoder is specific to these two samples, not a complete version27 map reader.

Map73 independently confirms lock9640 at(45,22), sign20 at(58,22), exit door6 at(45,23), three seed trees including SignSeed21 at(48,25), and extra42 tile3760 at(1,59). Map843 has exit door6 at(66,23) and extra42 tile3760 at(1,59). The tree age/fruit records support the harvesting interpretation in the tile report. Extra42 has22 captured bytes including its discriminator in both maps; no general length formula/meaning is assigned.

All6000 tile records reconcile, ending at extension48112/48070. Each map has a **36-byte suffix** retained verbatim in structural evidence, with leading nonzero words. Its object-counter/environment semantics are unresolved; zero words are insufficient to prove the initial object UID or to blindly apply the 2.994 suffix layout. Map extension lengths are48148/48106; each captured packet also has an outside trailer byte. An existing version≤11 reconstruction reader will reject these maps and cannot be made correct by changing its version guard alone.

## Chat sending and received messages

The exhaustive index contains **no TX `action|input`, no outgoing chat prose and no slash command request**. This capture cannot document the exact modern chat-send request or its acknowledgement. Changing a sign is a `dialog_return/sign_edit` transaction, not chat.

Four `OnTalkBubble` callbacks are retained: #258 plant diary, #266 splice result, #270 plant diary and #272 discovery diary. They have slot1/u32=3, slot2/string message, slot3/u32=0, slot4/u32=1. They were server-generated feature feedback; no preceding user chat request exists. There are24 `OnConsoleMessage` callbacks, including greetings, world/access messages, pickup confirmations and failures. Two unrelated incoming broadcasts #355/#879 have `CP:..._CT:[SB]_` formatting and beep sounds #356/#880. They establish incoming broadcast display traffic, not the local broadcast submission protocol. Unrelated broadcast prose/URLs were not exported or visited.

## Skin and clothing

TX452 (+109.190s) type2 sends:

```text
action|setSkin
color|2864971775
```

RX453 (+109.372s) `OnChangeSkin` targets header netID3 and slot1/u32=2864971775. This confirms server echo of the selected numeric color. Color channel ordering and local rendering are not established by this transaction alone. Later spawn clothing #856 retains the same numeric skin color in slot4.

There is also TX276 subtype10/data370, followed by RX283 `OnSetClothing`: the earlier #87 slot1/Vec3=[0,0,370] becomes[0,0,0], and slot5=[0,1,0]. This is an observed clothing removal/toggle, corroborated by offline item370 Cargo Shorts and its initial inventory flag1; it does not establish the entire equipment protocol. See the tile report for exact request fields.

## Store opening, browsing and closing

TX464 (+115.229s) type2 is `action|store\nlocation|bottommenu\n`. RX465 (+115.383s) `OnStoreRequest` slot1/string describes the main store. Its exact script is retained in selected evidence; directives include `set_description_text`, `enable_tabs`, `add_tab_button`, `add_button`. Tab button IDs include main_menu,locks_menu,itempack_menu,bigitems_menu,weather_menu,token_menu,vouchers_menu. These IDs and fields belong to a server-provided UI description.

TX467 (+122.223s) type2 is **`action|buy\nitem|locks\n`**. RX468 (+122.699s) returns another `OnStoreRequest`, describing Locks And Stuff with the locks tab selected. **This `buy` request browses a category in this trace; it is not evidence of a paid purchase or inventory/gem deduction.** The request action name alone is insufficient to classify a transaction. No confirmed product purchase is present.

TX472 (+126.739s) type2 is `action|killstore\nitem|\n`. Paired subtype18 UI notifications surround store use; RX469/#474 type6 are store-entrance event instructions, not purchase acknowledgments. All exact scripts and requests are linked above. The resulting on-screen store layout is outside packet-only verification.

## Other initialization/background traffic and quitting

Type6 instructions carry textual `eventType`/`eventName` fields:102_PLAYER.AUTHENTICATION (#15,57,496,786),100_MOBILE.START (#40,97,513,803),305_DROP (#308),placeaggregated (#348),breakaggregated (#357),pickupaggregated (#370),301_LOCK_WORLD (#374,387),201_STORE_ENTRANCE (#469,474),harvestaggregated (#478). Mobile-labeled analytics occur in this Windows capture; they do not identify the operating system. Other fields may be identifiers/analytics values and were omitted. The second store event contains repeated `eventType` keys, another reason to preserve ordered field lists.

RX22 prompts #43,101,470,517,841 immediately precede TX21 #44,102,471,518,842. TX data24 and word12 vary; first pair includes prompt1167, replydata14116, word121433313356, position64/64. Later replies additionally carry1000/250 at velocity offsets. This is a ping-like challenge/reply exchange; no derivation of word12 or guaranteed latency semantics is recovered. RX21 #146,186,198,226 is a separate all-zero family during tile punching; do not infer that these are equivalent to the TX replies.

`OnSetBux` #31/#65 carries tag10/eight-byte value24, while #504/#794 carries25. This is consistent with a gem balance change across the recorded pickup, but the callbacks are logon-time and not adjacent to the pickup; exact causal timing is unproven. Additional feature-role, NPC, date, emoticon, account-status, currency and auction callbacks are indexed by name/count without being misclassified as user actions.

TX887 (+167.560s) and TX888 (+167.562s) both send type3 `action|quit`, with no text newline and final zero byte. RX889 (+167.685s) is a disconnect event. The duplicate quit calls are retained separately. There is no clean logger stop afterward; this does not establish the capture shutdown lifecycle.
