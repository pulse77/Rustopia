# Player session parity audit (historical server vs. our C++ server)

Scope: the per-player session of the historical Linux game server (symbols present), compared with
`server/src/` (`session.hpp`, `commands.hpp`, `gameplay.hpp`, `modern_social.hpp`, `player_store.hpp`, `main.cpp`).

- Reference decompile: `references/server-binaries/ghidra_srv/out_server/by_class/*.c` (git-ignored), binary
  `references/server-binaries/SomeSandboxGameBinary/server` (ELF x86-64, not stripped), config
  `references/server-binaries/SomeSandboxGameBinary/config.txt`.
- Method: static only. Ghidra C per class plus `objdump -d` of the ELF to recover string literals that Ghidra drops from
  `std::string::compare(char*)`/`append(char*)` calls, and `.rodata` float constants. Nothing was executed.
- The reference speaks an OLD protocol. Treat RULES, strings, constants and call sequences as the finding; byte layouts are
  not authoritative for 5.63.
- Labels: **[C]** confirmed in decompile/disassembly at the given address; **[U]** uncertain (inferred, partially read, or
  value comes from runtime config that the binary reads into `GameServer`/`App` fields).
- Addresses are function entry addresses in the ELF (`Class::Func @ADDR`).

Field names used below (offsets in `GameClient`, all [C] by usage): `+0x90` world ptr, `+0xa0` ENet peer, `+0xfc` netID,
`+0x110` userID, `+0x114` settings bits, `+0x138` display name, `+0x160` hasGrowID, `+0x164/+0x168` pos x/y, `+0x16c/+0x170`
collision w/h, `+0x178` damage accumulator, `+0x17c` last-damage tick, `+0x188` PlayerItems, `+0x1f0` gems, `+0x1f8/+0x1fc`
gems earned (total/today), `+0x208` PlayModManager, `+0x3b0` AchievementManager (extra stats), `+0x474` "busy until" tick,
`+0x4fc/+0x500` respawn pos, `+0x530` trade partner, `+0x5d0` spam score, `+0x5e8` theater role (-1 = none).

Settings bits (`+0x114`) seen: `0x4` super-mod, `0x200` mod, `0x204` = "mod or smod" test used everywhere, `0x80` hide
supporter status, `0x800` invisible/ghost-type bit (skips position broadcast), `0x1000` supporter (sent in OnSetBux),
`0x800000` super supporter, `0x400` (alters movement flag in corrections).

---

## 1. Packet dispatch

`GameClient::OnEventPacket @0056cb00` [C] switches on the ENet message type:

| type | handler | condition |
|---|---|---|
| 2 text | client state `+0x98`: 1 → `ProcessLogonPacket @00549690`; 3 → `ProcessUpdatingFilesCommand @0056c800`; 2 → `ProcessTextCommand @00563450`; else "Ignoring message from client" | last byte forced to NUL |
| 3 game text | `ProcessGamePacket @00565550` | any state |
| 4 tank | in a world → `GameWorld::HandleClientPacket @005b9050`; not in a world: only tank type `0x18` → `OnAppCheckResponseReply @0051e930` | |
| 8 | client crash log, logged only | |
| 0 / other | "Unknown message type" / "Received unknown packet" | |

Every packet is first passed to `BlackBox::OnPacket` (recording).

### 1.1 Type-2 text actions while updating files — `ProcessUpdatingFilesCommand @0056c800` [C]
- `action|refresh_item_data` → console "One moment, updating item data..." then sends items data.
- `action|enter_game` → finishes logon (`OnLogon`), moves to state 2.
- anything else: "Bad game packet".

### 1.2 Type-2 text actions in game — `ProcessTextCommand @00563450` [C]
Preconditions: in a world, userID > 0; calls `OnASAPPacket()` (flood counter); ignored while `+0x444 != 0`; stamps last
action tick `+0x840`.

| action | fields | behaviour |
|---|---|---|
| `input` | `text|` | In world type 1 (the EXIT/menu world, `world+0x264==1`) only logs "TRYING EXIT CMD". Text truncated to **128 chars** (`TruncateString(…,0x80)`). If first char is `/` → `ProcessSlashCommand`. Otherwise chat pipeline (section 6). |
| `friends` | – | `ClientFriend::ShowFriendMenu(false)` |
| `dialog_return` | `dialog_name|` + fields | `ClientDialog::OnDialogReturn(name, raw text)`; failure logs "Error handling dialog %s for %s" |
| `respawn` | – | if `(+0x46c & 0x1800)!=0` or `tick < +0x474` → console "I can't respawn right now!" (delay 100); else `OnDeath(false)` |
| `respawn_spike` | `tileX|`, `tileY|` (default -1) | `OnDeathSpike(tileX,tileY)` (no can't-respawn guard) |
| `wrench` | `netid|` | `ClientDialog::OnRequestPlayerPopUpDialog(netid)`; missing → "malformed wrench request" |
| `drop` | `itemID|` | dead/busy (`tick < +0x474`) → "(can't drop items now, you're dead!)"; world type 1 → "Now is a bad time."; else `OnDropItem(itemID, …)` (opens count dialog) |
| `trash` | `itemID|` | same guards; `OnTrashItem(itemID, …)` |
| `mod_trade` | `itemID|` | `OnTradeItem(itemID, …)` |
| `rem_trade` | `itemID|` | `TradeManager::OnRemItem(itemID)` |
| `trade_lock` | `status|` | `TradeManager::OnSetLock(status!=0, …)` |
| `trade_accept` | `status|` | `TradeManager::OnSetAccept(status!=0, …)` |
| `info` | `itemID|`, `count|` | `ClientDialog::OnRequestItemInfoDialog(itemID,count)` |

Malformed variants log `malformed drop/trash/trade/trade_lock/trade_accept/rem_trade/info`.

### 1.3 Type-3 game text — `ProcessGamePacket @00565550` [C]
| action | fields | behaviour |
|---|---|---|
| `quit` | – | `LogOffIfNeeded(…)` (save + disconnect) |
| `quit_to_exit` | – | `EnterLocalWorld("EXIT","",…)` → back to world select menu |
| `join_request` | `name|` | `OnJoinRequest(name,"",false,…)` (section 5) |
| `validate_world` | `name|` | profiled as "VALIDATE WORLD REQUEST"; no reply is built in this build [U: body appears empty] |
| `world_button` | `name|` | `OnChooseWorldButton(name)` @005167f0: `_catselect_` → `GameWorld::ShowCategorySelectMenu`; `_N` → category menu N |
| `chaching` | `id|`,`type|`,`count|`,`currency|`,`extra|` | IAP receipt processing (out of scope) |

---

## 2. Tank (type-4) packets and anti-cheat

`GameWorld::HandleClientPacket @005b9050` [C]. (GameWorld owns the tile handlers; only session rules are listed.)

Accepted tank types (first byte): `0` state/movement, `3` tile change (`HandleTileChangeRequest`), `7` tile activate
(`HandleTileActivateRequest`), `0xa` item activate (`HandleItemActivateRequest`), `0xb` object activate / pickup
(`HandleObjectActivateRequest`), `0x12` icon state (`HandleChangeIconState`), `0x15` ping reply (`OnPingReply @00522da0`),
`0x16` ping request (`HandlePingRequest @00519030`), `0x17` punch request (`HandlePunchRequest`), `0x18` app-check reply,
`0x19` client hack report (`OnClientHackDetected @0051f960`), `0x21` pet battle, `0x22` NPC. After handling, the server
**overwrites the packet netID with the sender's netID** and rebroadcasts the raw packet to the world unless the sender is
invisible. A kicked client's packets are only counted (movement/ASAP flood counters).

Type-0 validation, in order (numbers in bold are from `config.txt`):
1. NaN in speed → `HardBanMe("NAN sent for speed.x or y (arms .. hacked client)", 86400 s)`; NaN in pos →
   `HardBanMe("NAN sent for pos.x or y (no update hack)", 86400 s)`.
2. Flag `0x8000` (trampoline/bouncy) with an out-of-range item id → `OnHack` + `OnSuspicious(60, "illegal trampoline")`,
   packet dropped.
3. `|vx|` or `|vy|` > `log_movement_speeds_this_high` **8001** → `OnHack("Suspicious speed in packet X …")`;
   > `ban_movement_speeds_this_high` **9000** → `HardBanMe("Illegal speed in packet X …", 86400 s)`, packet dropped.
4. Freshly entered world (`GetIsFreshlyEnteredWorld`) → packet ignored.
5. Dead (`IsDead @00512fb0`: `now < busyUntil`): punch flag `0x200` stripped; position accepted only with simple
   line-of-sight or an A* path from the death position; otherwise `OnSuspicious(cfg, "astar ghost fail")` (at most once
   per second) and the position is reset with `SendPositionCorrection(lastPos, 0)`.
6. Non-mods: `OnAntiHackMovementCheck @00524060` (float / water / spike-walk / lava-walk detectors:
   `float_hack_check_count` **15**, `float_hack_check_count_ban` **24**, `float_hack_max_speed_x` **290**,
   `spike_walks_to_ban` **6**, `water_hack_check_to_warn` **4**, `water_hack_check_to_ban` **14**,
   `packets_on_bouncy_at_same_y_to_ban` **28**). [U internals not traced]
7. Unless the noclip bit (`+0x46c & 1`) is set, the player rect at the new position must not overlap solid tiles
   (`DoesRectOverlaySolidServerCheck`).
   - Free: step length since the last packet > `max_world_pixels_per_movement_to_punish` **700 px** →
     `OnSuspicious("moved too far")` and reject; > `max_world_pixels_per_movement` **300 px** → reject, even with a
     route. At any accepted length the destination also needs LOS or A* reachability (`max_astar_steps` **300**), else
     `OnSuspicious("astar shows move is bad")` and reject. [C, GameWorld.c 0x5b9050; corrected 2026-12-26]
   - Solid: `OnSuspiciousTenSecond(1.5)` + `OnSuspicious(2, "on solid tile")` and reject.
   - Rejected: if the last valid position is free → `SendPositionCorrection(lastValid, 0)`, packet position rewritten,
     punch flag stripped; if that is also solid and the player is alive → `OnDamage(100)` (kill).
8. Trade: once both sides have initially accepted, changing tile aborts the trade
   ("Canceling trade since `wNAME`` walked away.").
9. Facing: settings bit `0x400` := packet flag `0x10`.
10. Damage flags: `0x40` (lava/fire) → `OnDamage(profile.lavaDamage (+0x29c), false)`; `0x10000` → `OnDamage(1.0, false)`.
11. Flags `0x2100` (death/respawn states) → `OnDeathOrRespawnPlayerMovePacket` (24 h ban above
    `max_death_packets_before_ban` **12**).
12. Flood counters: plain movement → `OnMovementPacket @0051ebf0` (log above `max_movements_per_minute` **400**, 24 h ban
    above `movements_per_minute_to_ban` **550**); flag `0x800` packets → `OnASAPPacket @0051f3e0`
    (`max_asap_per_ten_seconds` **120**, ban at **5000**; "Your client is sending too many packets, requesting reconnect").
13. Punch flag `0x200`:
    - animation limited to one per **200 ms** (`CanPunchAnimAgain`/`OnPunchAnimPacket`: `+0x7c4 = now + 200`); too soon →
      flag stripped.
    - target distance in tiles from the player's tile: > `punch_dist_tiles_to_warn` **100** → `OnHack`; >
      `punch_dist_tiles_to_punish` **8** → flag stripped + `OnSuspicious(10, "punch dist")`.
    - `CanPunchAgain @00518db0`: allowed when `now > +0x548`; a denied punch gets a tank type `0x15` packet back. The
      window is `ResetLastPunchTimeToNow(150)` (`+0x548 = now + 150 ms`); `OnPunched @0052e890` also sets 150 ms.
    - per-minute counters: `max_punches_per_minute` **300** (log), `punches_per_minute_to_ban` **400**;
      `max_distance_to_use_tile` **10** for tile activation.
14. `GetMaxBuildRangeTiles` / `GetMaxPunchRangeTiles @00516e30/@00516e40` = `byte(+0x4ae / +0x4af) - 126` (default not
    recovered [U]). `GetPunchDamage @00518640` = `max(0, 6.0 + punchMod(+0x398))`.

Suspicion scoring (`OnSuspicious @0051efb0`, `OnSuspiciousTenSecond @00523b60`): per minute log at **40**, ban at **45**;
ten-second variant log **5**, ban **11**; veterans (`hours_played_required_to_be_veteran` **13**) get multipliers 2.0 /
1.5. Mods are exempt from most checks.

Ping: every **120 s** `SendPingRequest @0051c4c0`; 3+ unanswered → kick ("…it may be a ghost?") in
`GameClient::Update @0054fc70`. Clock-offset checks in `OnPingReply`: warn at **10 s**, ban at **40 s**.

---

## 3. Variant calls built by the session code

All use tank type 1 (call function), payload = serialized VariantList. `netID -1` = global; otherwise the player's netID.
The third column is the `delay` field (ms) of the tank header.

| function | args in order | target / delay | built in |
|---|---|---|---|
| `OnConsoleMessage` | str text | netID -1, delay = caller arg | `SendConsoleMessage @00512d50` [C] |
| `OnTextOverlay` | str text | netID -1, delay arg | `SendTextOverlayPrivate @00513be0` [C] |
| `OnTalkBubble` | (netID, text, …) | per recipient | `SendTalkBubble @00527110`, `GameWorld::SendToConsoleAndBubbleToAll* @005a12d0/@005a30f0` (section 6) |
| `OnSetBux` | int gems, int flag(caller bool), int isSupporter(`settings>>12 &1`), vec3(secondsSinceLocalMidnight, isSuperSupporter(`settings>>23 &1`), 0) | netID -1, delay arg | `SendGemsAmountToClient @00534540` [C] |
| `OnSetFreezeState` | uint state | netID = self, delay arg; also stored at `+0x80` | `SetFreezeState @0052b980` [C] |
| `SetRespawnPos` | uint tileIndex | netID = self | `SetRespawnPosition @0052cf50` [C] (only sent when index != -1) |
| `OnSetPos` | vec2 pos | netID = self, delay arg | `SendPositionCorrection @0052dae0` [C] |
| `OnKilled` | (none) | netID = self | `OnDeath @0052e140` [C] |
| `OnZoomCamera` | float 10000.0, uint 1000 | netID -1 | `UnZoomAndUnfreeze @0052f4f0` [C], followed by `SetFreezeState(0,0)` |
| `OnPlayPositioned` | str audioFile | net-object call broadcast to world, delay arg | `BroadcastPlayPositioned @00516940` [C] |
| `OnAction` | str "/wave" etc. | net-object call broadcast to world | `OnBroadcastAction @005172f0` [C] |
| `OnParticleEffect` | uint effectId, vec2 pos, float a, float b | whole world | `SendParticleEffect @0052eb70` [C] |
| `OnSetClothing` | (section 8) | whole world / one client | `BroadcastClothing @00538310` |
| `OnNameChanged` | str formatted name | net-object | `BroadcastNameState @00518250` |
| `OnInvis` | uint | net-object | `OnBroadcastInvisState @0052bc00` |
| `OnCountryState` | str country | net-object | `BroadcastCountryState @00517550` |
| `OnDataConfig` | mod state | net-object | `BroadcastModState @0052cd00` |
| `OnAddNotification` | str icon rttex, str text, str audio, int | self | `AddNotification @00528d10` |
| `OnSpawn` | str spawn block | world / self | `GameWorld::AddClient @005a9f00`, `SendAllNetObjects @005917c0` |
| `OnRequestWorldSelectMenu` | str menu script | self | `GameWorld::SendExitMenuRequest @00594ab0` |
| `OnFailedToEnterWorld` | (optional int) | self | `OnJoinRequest @0053c860`, `TransitionToWorld @0053bf50` |
| `OnSendToServer` | port, token, userID, "host|door|…" | self | `TransitionToWorld @0053bf50` |
| `OnStartTrade` | str otherName, (netID) | self | `/trade` in `ProcessSlashCommand` |
| `OnToggleBetaMode` | – | self | `/beta` |
| `SetHasGrowID` | int has, str name, str pass | self | `SendHasGrowID @00528810` |
| `GrowIDChanged` | … | self | `SendGrowIDChanged @00528aa0` |
| `OnRaceStart` / `OnRaceEnd` | … | self | `StartRace @00519350` / `EndRace @0052d310` |
| `OnCountdownStart` / `OnCountdownEnd` / `OnChallengeFlags` | … | self | `CountdownEvent @00530120` |
| `OnFactionDataChanged` | … | world | `BroadcastFactionData @0052fb00` |
| `OnSendIAPConfirmation`, `OnDisableRemoveIAPScreen` | … | self | store (out of scope) |
| `OnSuperMainStartAcceptLogonFB211131d[d[f]]` | section 10 | self | `SendLogonWelcome @00527f20` |
| `OnMsg`, `OnFriendMsg`, `OnBroadcast`, `OnWeakBroadcast`, `OnSDBroadcast` | cross-server relay names (inter-server virtual calls, not client variants) [U] | – | `GameServer::SendPrivateMsg @004f63a0` etc. |

Raw text packets (type 3) used instead of variants: `action|log\nmsg|<text>`, `action|play_sfx\nfile|<f>\ndelayMS|<n>`
(`PlaySFX @0051b630`), `action|play_music\nfile|<f>\ndelayMS|0` (`PlayMusic @00516b30`, `file|stop` to stop),
`action|set_url\nurl|…\nlabel|…` (`SendUpdateURLIfPossible @00515390`), `action|logoff\n` (`LogOffIfNeeded @0053ae20`).

Spawn block (`GameWorld::CreateSpawnCommand @00590820` [C]), in this order:
`spawn|avatar\n netID|N\n userID|N\n colrect|0|0|W|H\n posXY|x|y\n name|<formatted name>\n country|cc\n invis|0/1\n mstate|0/1\n smstate|0/1\n`
then, only when in a battle, `battle|…\n bscore|…\n bflag|…\n`. The local copy gets `type|local\n` appended as a second
string by `AddClient`.

---

## 4. Progression

### 4.1 XP and level — `GameClient::GainXP @0054ca60`, `GameClientPlayerProfile::GetXPNeeded @00720360` [C]
- Extra stat `0x65` = XP inside the current level, `0x66` = level.
- **XP needed for next level = `50 * level * level + 100`** (`imul level,level; imul 0x32; add 0x64`).
- Level cap **100**: at level 100 `GainXP` only feeds quest progress (`EarnQuestProgress(8, amount)`) and returns.
- Loop: `xp += amount; while (xp >= needed) { xp -= needed; level += 1; if (level == 100) break; }`.
- Multipliers before adding, each showing world effect `0x31` at the player centre:
  1. item-effect mod `0xe` value `m > 0`: `amount += amount / (100 / m)` (i.e. +m %).
  2. playmod `0x3c` active: 25 % chance (`Random(100) < 25`) to double.
  3. playmod `0xa5` active: 50 % chance to double.
  4. clothing body part 5 item `0x7cc` (1996): 10 % chance to double.
- On level-up (not in world type 1): `AchievementEvent(8, level)`; if not hidden (`+0x115 & 8 == 0`) particle effect `0x2e`
  at the player and a world console+bubble line `<formatted name> is now level N!`; else private console
  `You are now level N!`. Level 100 additionally `GetEpicQuestCredit(0x1e)`.
- There is **no per-level gem/item reward** in `GainXP` [C].

### 4.2 Gems — `ModGems @005348a0`, `ModGemsSilent @00537f80`, `SendGemsAmountToClient @00534540` [C]
- `gems += amount` (no upper cap in these functions [C]; negative allowed).
- Positive amounts with the "earned" flag add to `gemsEarnedTotal` and `gemsEarnedToday`.
- **Daily gem bonus**: when `gemsEarnedToday >= level * 10` and `EarnDailyBonus(0)` succeeds → award `level` extra gems,
  console `` `8Bonus:`` `w<level> Gems!`` `` (delay 500).
- `AchievementEvent(3, gems)` on gain.
- Amounts with |amount| > 20 are logged ("Gave %s %d gems, now has %d.").
- Optional notification: `AddNotification("interface/cash_icon_overlay.rttex", "Received `$<amount>`` Gems!", "audio/secret.wav")`.
- Always ends with `OnSetBux`; a single gain > **1000** forces an immediate `Save()`.
- `BoughtTooManyCoinsToday @00516710` reads account var `MoneySpentToday` (IAP cap, out of scope).

### 4.3 Daily bonus — `EarnDailyBonus @008c0950`, `DoPlayerDailyMaintIfNeeded @0052b250` [C strings, U details]
- Bonus kinds referenced from the session: `0` = gems-earned bonus (above), `5` = first Growtoken (item 1486) received per
  day → console `` `8Bonus:`` 1,000 XP! `` and `GainXP(1000)` (`ModItemNetworked @0054d1b0`).
- Completing a bonus prints `` `8Daily <name> Complete!`` ``; completing all gives
  `` `8Ultimate Bonus:`` `22 Growtokens!!`` `` (falls back to 1 or 0 if no inventory room, with matching strings).
- Daily reset (`DoPlayerDailyMaintIfNeeded`) clears account vars `SecondsPlayedToday`, `CoinsGivenToday`,
  `MoneySpentToday`, `GemsEarnedToday`, `WorldCreatedToday`, `EmailedToday`; lifts until-midnight mutes
  ("You've been unmuted. Now be good. Please.").

### 4.4 Supporter unlocks [C strings]
`GiveSupporterAccessIfNeeded @0053a4f0`: "You've unlocked bonus `$skin colors``!", "You've unlocked the `$Recycle`` option!".
`GiveSSupporterAccessIfNeeded @0053a980`: Super Supporter skin colors and `/warp`.

---

## 5. World entry and exit

### 5.1 `GameClient::OnJoinRequest(name, doorID, …) @0053c860` [C strings/order, U some branch conditions]
1. Strip whitespace and colour codes; world name upper-cased (a lower-case copy feeds the filters). Empty name → random
   world. `"EXIT"` → menu world ("Exit from what? Click back if you're done playing." if already there).
2. Name validation (`isWorldAvailable @005143c0`, `IsValidWorldOrDoorName @00611b20`): only `A-Z` and `0-9` (the door
   variant also allows `:`); failure → "Sorry, spaces and special characters are not allowed in world or door names. Try again."
   - length > **24** → "`4World name too long, try again."; door ID > **12** → "`4Door ID too long, try again."
   - `IsBadWorldName @00723850` substrings `sex, sexi, porn, sexy, bokep`; `SwearFilter @007238e0`; reserved names
     (`IsNameAllowed @00725b40`: seth, admin, rtsoft, system, moderator, god, hamumu, satan, …) →
     "`4To reduce confusion, that is not a valid world name.`` Try another?" (smods bypass with a note).
   - Developer-only names (`WorldBalancer::CantBuildHere`) → "Only the developers can create a world with that name."
   - `HELL` for non-mods → "That world is beyond you at this time."; `LEGENDARYMOUNTAIN` needs a stat →
     "You're not legendary enough for that mountain."
3. Capacity (`AdminShared::IsWorldFullByName @00726af0`): full when users in world ≥ `max_clients_per_world` (config
   **65**): "Oops, `5NAME`` already has `4N`` people in it. Try again later." (balanced sets suggest "Try `4NAME1``,
   `4NAME2``, etc.").
4. New world creation: per-day cap on account var `WorldCreatedToday` (compared with 0x13, i.e. about 20/day [U exact]):
   "Oops, you've created too many worlds today. Try again tomorrow!"; increments `WorldCreated`/`WorldCreatedToday`.
5. Every failure: console message, `UnZoomAndUnfreeze()` unless in the menu world, then `OnFailedToEnterWorld`.
6. Success on this server: `ResetCheckpointToWhiteDoor`, `EnterLocalWorld @0053ba10` → `GameWorld::CanEnterWorld` →
   `GameWorld::AddClient`. Other server: `LogonListener::SendWorldMoveRequest`, then `TransitionToWorld @0053bf50`
   (`OnSendToServer`).

`GameWorld::CanEnterWorld @00589950` fail reasons → `GetStringFromFailReason @005876c0` [C]:

| code | condition | message |
|---|---|---|
| 1 | non-invisible players ≥ `max_clients_per_world` and joiner is not the world owner | "Destination has too many players!  Try later." |
| 2 | client version < world's required version | "Sorry, that's a magical beta area used to test new stuff - currently it's closed…" |
| 3 | on the world ban list and no world-lock access | "`4Oh no!`` You've been banned from that world by its owner!  Try again later after the world ban wears off." |
| 4 | too many worlds created today | "`4Oh no!`` You've already created a ton of worlds today, try again tomorrow." |
| 5 / 6 | world packet rate over limit | "That world is at max network activity level allowed. Try later." |
| other | – | "That world is inaccessible." |

### 5.2 `GameWorld::AddClient @005a9f00` sequence [C]
1. Respawn pos := main door; `RecentlyVisitedCache::OnWorldVisited(worldID)`; reset in-world timer.
2. Send map (`World::SaveToMem` → raw tank packet).
3. Assign netID, build spawn block; `OnSpawn(block)` to everyone else, `OnSpawn(block + "type|local\n")` to self.
4. `SendAllNetObjects` (existing players' `OnSpawn` to the joiner), playmod/item-effect `OnEnterWorld`, `SendCharFlags`,
   `BroadcastFactionData`, `SendAllCharFlagsToOneGuy`, later `BroadcastClothing` and `ShowNamesOfEverybodyToThisGuy`.
5. Console to the joiner: "World `wNAME`` [`0[``flags`0]`` ]entered.  There are `wN`` other people here, `wTOTAL``
   online." — flags are a comma list of `` `2NOPUNCH`` ``, `` `2IMMUNE`` ``, `` `4JAMMED`` ``, `` `2NOWAR`` ``,
   `` `2ANTIGRAVITY`` ``, `` `2Haunted!`` ``; ranked worlds add `` `9#N CATEGORY`` ``.
6. Locked world: "`5[```wNAME`` `$World Locked`` by OWNER (`2ACCESS GRANTED``)`5]``" (or "… (`$PUBLIC``)`5]``").
7. `START` world hint: "Use `$WASD`` or the `$arrow keys`` to move.  Click on things with the `$mouse`` to
   `$punch``/`$edit``." (touch: "Hold down the arrow buttons to walk around and learn stuff!").
8. To the others (if not invisible): "`5<NAME entered, `wN`` others here>``" as console+bubble, plus `audio/door_open.wav`.
9. Menu world (`EXIT`, world type 1): `SendExitMenuRequest` + console "Where would you like to go? (`wTOTAL`` online)".

`GameWorld::RemoveClient @005a1630` [C]: fails challenge timers/battles, ends theater/surgery, removes world-bound
playmods, tells the others "`5<NAME left, `wN`` others here>``" (console+bubble) with `audio/door_shut.wav`, kills
trades, removes the net object.

### 5.3 World select menu — `GameWorld::SendExitMenuRequest @00594ab0` [C]
Sends `OnRequestWorldSelectMenu(script)`:
```
default|<most recently visited world, else START>
add_button|Showing: `wRandom Worlds``|_catselect_|0.6|<colour>|
add_floater|<NAME>|<playerCount>|<scale>|<colour>
```
- The active-world part is a **server-wide cache** rebuilt at most every `15000 + Random(1000)` ms: worlds sorted by
  players online; candidates (max 100) need ≥ 1 non-invisible player, must not be the menu world, must not be
  signal-jammed, must have player count ≤ a config cutoff (`GameServer+0x40`; likely `client_cutoff_to_hide_busy_rooms`
  **12** [U mapping]) and a valid name. Take the **top 4**, shuffle the rest, take **3 more**. Colour `0xd25abaff`.
- Then up to **7 recently visited** worlds of this player, skipping duplicates and balanced-set members, colour
  `0xcbb199ff`; count from the live world or the online manager.
- Floater scale: `p = count / 10`; `scale = (p <= 1) ? 0.4 + 0.3 * p : 0.7`; 0.5 for entries without a count.
- `START` is appended with scale 1.0 if not already listed.
- `world_button|_catselect_` → `ShowCategorySelectMenu @00591af0` (`add_button|Random|_0|…`, `add_button|Your Worlds|_…`,
  one per rating category); `SendExitMenuRequestCategory @00593d80` ("Showing: `w<Category> Worlds``") and
  `SendExitMenuRequestOwned @00592c60` ("Showing: `wYour Worlds``").

### 5.4 Leaving
- `quit_to_exit` → menu world. `quit` → `LogOffIfNeeded @0053ae20` (save, `action|logoff`, disconnect).
- A connection that never logs on is booted after about 600 s (`GameClient::Update`).

---

## 6. Chat

### 6.1 Normal chat (`action|input`, no leading `/`) — `ProcessTextCommand @00563450` [C]
1. Truncate to 128 chars; `RemoveExtraSpaces`; `StripDangerousFromChat`; a colour-stripped copy feeds the filters; empty
   or single-space text is dropped.
2. "Peasants" rule: world lock item `0x12c2` (4802) with flag byte `& 0x40`, speaker without world access and not a mod →
   private bubble "`1(Peasants must not speak)``".
3. Muted (`IsMuted @005132d0`) → dropped. Mute notices: "…`4muted until midnight``, Japan time…" / "muted forever".
4. Transforms: duct tape (playmod `0x15`) or iron mask → `SillyMuteChat`; playmod `0x22` → `ZombifyChat`
   ("Brraaiinnss…"); playmod `0x31` → `TransylvanianChat`; otherwise `AddDefaultUserColor`.
5. Spam: `rating = clamp(len / 10, 2, 5)` (`GetSpamRatingFromString @00513b60`, `len*5/50`). `TriggeredSpamFilter
   @00513a30` adds it to the score `+0x5d0`; trips when `score > spam_filter_max_level_allowed` or while the lockout timer
   `+0x5d4` runs → "`6>>`4Spam detected! ``Please wait a bit before typing anything else.  Please note, any form of
   bot/macro/auto-paste will get all your accounts banned, so don't do it!". The score drops by
   `spam_filter_decay_per_second` every 1000 ms (`GameClient::Update`). Both are config keys absent from the shipped
   `config.txt` [U defaults].
6. Shadow-mute: text equal to the previous message (`+0xa8`), or `LooksLikeBotSpam @00513650` (weebly, hack.co, .tk,
   minbet, 30×"e", …), or `IsSayingSomethingQuestionableChat @007234c0` → shown **only to the sender**
   (`SendTalkBubbleToMe @00527860`).
7. Else `SendTalkBubble @00527110`, then store the text as the last message.

`SendTalkBubble` [C]: `OnTalkBubble(uint netID, str text, uint type)` then `OnConsoleMessage("<`wNAME``> text")`
(pieces `"<`w"`, formatted name, `"``> "`), both via `SendFunctionCallToAllExceptIgnored` — **whole world, no distance
limit**, skipping clients that ignore the speaker (mods cannot be ignored).

### 6.2 `/msg`, `/r` — `ProcessSlashCommand`, `GameServer::SendPrivateMsg @004f63a0` [C]
- Target name: `%`, `'`, `"`, `@` removed; more than one underscore → "`4Oops:`` You can't have more than a single
  underscore in a name!"; fewer than 3 chars → "`4Oops:`` Enter at least the `#first three characters`` of the persons name.``".
- No message → usage text / online check ("… is online now." / "… is not online right now.").
- Blocked when muted or duct-taped ("`4Oops:`` You can't `$/msg`` people until the tape comes off your mouth."), or from
  a no-go world ("`4Oops:`` You can't /msg from this world, it's banned.").
- Spam filter with the message rating; repeated or questionable messages are shadow-dropped.
- Lookup is server-wide by name prefix; extra matches add "(Note: be more specific, another N player(s) matched that
  name as well)".
- Receiver: "`6>> Private msg from `$NAME`` (`$in WORLD``) : text" (world shown as "`4JAMMED!``" under a signal jammer,
  "`4<HIDDEN>``" for mods); sender: "`6>> (Sent to `$NAME``)". The receiver stores `lastMsgFrom` and the sender's world
  (used by `/r` and `/rgo`).
- Ignoring the target → "(`4Note: ``You can't send messages to people you are currently ignoring)". Messaging a mod has
  a cooldown (`CanMessageAMod @00514c50`).

### 6.3 Broadcasts — `DoBroadcast @00537840` → `BroadcastToAll @00534e40` [C strings, U exact cost rounding]
- Kinds: `BC` (`/broadcast`, `/bc`), `SB` (`/sb`, with beep), `CB` (`/cb N text`, N ≤ 1000 random users).
- Blocked: muted; duct-taped ("`6>> That's sort of hard to do while duct-taped.``"); cursed (">> You're `4currently
  cursed``, no one can hear you."); spam filter (rating 1.0); no-go world (">> You are not allowed to broadcast or SB
  from this location."); no GrowID (">> `4OOPS:`` To use the broadcast features you need to upgrade this account to a
  `5GrowID``…"); non-supporter below a config level (">> `4OOPS:`` To cut down on `4spam`` the broadcast features are
  only available to `5Supporters``. We'll also allow anyone level `5N`` or higher…").
- Text containing "broadcast from", "super-broadcast from", "custom broadcast to", "private msg from", … →
  ">> Are you trying to get banned?  Do NOT `4fake broadcasts`` from other people.".
- Cost in gems = `broadcast_cost` (config **0.60**) × recipients (players online, or N for `/cb`); without text the
  command prints the price. Short of gems → ">> You don't have `$X Gems``, you can't broadcast a message!". A Megaphone
  or Party Screamer item is consumed instead when owned (">> … sent. Used `$1 Megaphone``. (`$N`` left)``").
- Cooldown `broadcast_cooldown_ms` **60000** (mods exempt): "(<time> before you can broadcast again)".
- Line (LABEL is `5Super-Broadcast``, Broadcast or `#Custom Broadcast to N``, without brackets): "`w** LABEL from `$NAME`` (in `$WORLD``) ** :`` `#text``";
  world shown as "`4JAMMED!``" when jammed; SB plays `audio/beep.wav`. Receivers with `/radio` off are skipped; each
  receiver stores the origin world for `/go`.
- `/sdb`: Growtokens (item 1486; `sdb_cost` 0, `sdb_clicks` 90), `audio/bird3.wav`, ">> Super Duper Broadcast sent to
  all `5N`` players online.  Used `$X Growtokens``. (`$N`` left)``".
- `/fc`: cooldown `friendcast_cooldown_ms` **60000**; "`3 >> Friendcast from `5NAME…"; nobody online →
  ">> `3None of your friends are online right now!".

### 6.4 Other
- `SendTextWithLineFeeds @005137e0` sends `action|log\nmsg|…` text packets.
- Limits: `max_ignores` **100**, `max_friends` **400**.

---

## 7. Death, damage, respawn

### 7.1 Health model — `OnDamage @0052e670`, `GetHealthPercent @00516f70` [C]
- `damage` accumulator (`+0x178`), `lastDamageTick` (`+0x17c`).
- If `lastDamageTick + 3000 ms < now` the accumulator resets to 0 (full heal after 3 s without damage).
- `health = 1.0 - damage / 5.0`; `OnDamage(amount, silent)`: `damage += amount`, `lastDamageTick = now`; if
  `health <= 0` → `OnDeath(silent)`. A world effect `0x61` is broadcast at the player on the already-dead branch [U exact
  branch].
- Server-initiated kills use `OnDamage(100.0, false)` (e.g. `/kick`).

### 7.2 Death — `OnDeath @0052e140` → `OnDeathSpike @0052de60` [C]
1. (theater-role 0 special case: teleport to a random empty tile with "`4 teleports to a new location" – ignore.)
2. Send `OnKilled` (no args) to the dying client with its own netID.
3. `OnDeathSpike(-1,-1)`:
   - `busyUntil (+0x474) = now + 2600 ms`; this blocks `respawn`, emotes, drop/trash.
   - Abort any trade: "Can't trade with a corpse!".
   - `ClientAdventure::PlayerDied`, leave pet battles, `Battle::OnPlayerDeath`.
   - Remember death position (`+0xd4/+0xd8`), set position to the respawn location
     (`Battle::ChooseRespawnLocation`, which is the stored respawn pos outside battles [U]).
   - If called with a tile (spike path) → `Tile::DeathByMe(tile)`.
   - `SendPositionCorrection(respawnPos, delay 2000, 1)` → `OnSetPos` delayed **2000 ms**.
   - `BroadcastPlayPositioned("audio/teleport.wav", delay 2020)`.
   - `SetFreezeState(0, delay 2000)`.
   - death counter `+0x3a8 += 1`; hack-ignore window `+0x3d0 = now + 8000`.
4. `EventManager::OnPlayerKilled(world, this)`.

No gems or items are dropped on death in this path [C].

### 7.3 Respawn position / checkpoints — `SetRespawnPosition @0052cf50`, `GetRespawnPos @0051a5b0`, `ResetCheckpointToWhiteDoor @0052d1d0` [C]
- Entering a world sets respawn = main door (`World::GetMapStartPositionWorld("")`).
- `SetRespawnPosition(pos, tileIndex)` stores pos and sends `SetRespawnPos(tileIndex)`.
- `GetRespawnPos`: the stored checkpoint is only honoured if the tile at that position is still item type `0x1b`
  (checkpoint) or item id `0x778` (1912) or `0xede` (3806); otherwise the main door is used.
- `ResetCheckpointToWhiteDoor` (called from `OnJoinRequest` when re-entering) resets to the main door and resets the
  adventure state.
- Hack check: `OnDeathOrRespawnPlayerMovePacket @0051e6a0` counts movement packets while dead; above a config limit →
  `HardBanMe(…, 86400 s)`.

---

## 8. Clothing / inventory

### 8.1 Inventory — `PlayerItems` [C]
- List of `{u16 itemID, u8 count, u8 flags}`; flag bit 0 = equipped. Bag capacity (slot count) at `PlayerItems+0x38`
  (`GameClient+0x1c0`): **16** for a new account (set in `OnLogon`), 246 for cheat accounts; hard ceiling 250 item types
  ("inventory overload" above 249 entries in `AddItem @0079a0d0`).
- `AddItem(id, n)`: per-item max stack = `ItemInfo+0x6e` (byte); the add is clamped to the max; items with max 0 are
  held as exactly 1. Item `0x70` (112, gems) is never stored.
- `HaveRoomForItem @0079a240`: existing stack → `count + n <= max`; new type → `usedSlots < capacity`.
  `SpaceInBag @0079ad20` = capacity − used slots. Full bag: "You can't fit anymore item types in your backpack!  Upgrade
  it at the store!".
- Fist (18) and wrench (32) always exist with count forced to 1 on (de)serialisation.
- Blob (`Serialize @00799b00`): `u8 flags, u32 capacity, u8 count, count × {u16 id, u8 amount, u8 flags}`; on load,
  unknown ids / zero counts are dropped; an equipped flag on a non-clothing item (type != 0x14) is logged.
- Starting kit (`GiveStartingItems @00515a40`): fist + wrench only; random skin colour bytes from
  `GiveOrTake(221,20)`, `GiveOrTake(196,20)`, `GiveOrTake(141,15)` with low byte 255.
- Item delta to the client: tank type `0xd`, removed count in byte 2 or added count in byte 3, item id in the int field
  (`ModItemNetworked @0054d1b0`). Removing the last of a worn item unequips it and rebroadcasts clothing.

### 8.2 Backpack upgrade — `StoreItem::GetGemCost @007da660` [C formula, U base values]
`n = (capacity - 16) / slotsPerUpgrade; cost = basePrice * (n*n + 1)`. Store text: "an `0Upgrade Backpack`` (`w10
Slots``)". With base 100 the sequence is 100, 200, 500, 1000, 1700, … Refusal at the ceiling: "Your backpack can't be
expanded anymore or it will technically become a tent." Purchase fires `AchievementEvent(7)` and `SendAllItemsToClient`.

### 8.3 Clothing — `GameClient::ToggleClothing @005667d0`, `PlayerItems::ToggleClothing @0079a7d0`, `BroadcastClothing @00538310` [C]
- Must own the item ("Can't toggle item %d as clothing, don't have it"). Body part = `ItemInfo+0x4c`; one item per body
  part (9 slots, u16 each): equipping clears the equipped flag of the item in that slot, sets the new one and stores the
  id in `worn[bodyPart]`; using an already-worn item unequips it.
- Rate limit: `CanUseClothesAgain @00518eb0` (`+0x54c` timer; a denied use gets a tank `0x15` packet back).
- Hooks: `PlayModManager::OnRemoveClothes/OnWearClothes`, `ItemEffectManager` add/remove effect, artifact resonance
  ("Your X is resonating with your Y!"), pet-leash (item 3552) battle-state packet.
- `OnSetClothing(vec3(worn0,worn1,worn2), vec3(worn3,worn4,worn5), vec3(worn6,worn7,worn8), uint skinColor,
  vec3(playSound ? 1 : 0, artifactItemID, 0))`; the last argument was a single uint for clients older than 2.63; the sound
  flag is forced 0 for hidden players. Net-object call to the world, or to one client on join.

### 8.4 Drop / trash [C strings]
`OnDropItem @0054ddb0` refusals: "You can't drop that.", "You can't drop items right now.", "You can't drop that here,
face somewhere with open space.", "You can't drop that here, find an emptier spot!", "You can't drop items on the white
door.". `OnTrashItem @0054f050`: "<n> <item>`` trashed." + `audio/trash.wav`; untrashable → "You'd be sorry if you lost
that!" + `audio/cant_place_tile.wav`; supporters' Recycle pays gems ("`` recycled, `wN`` gems earned.").

---

## Slash commands — `GameClient::ProcessSlashCommand @00558c30` [C]

Every command is logged ("CMD:"). Matching is `CompareToFirstWord`. `/?` and `/help` print the list:

`>> Commands: /msg /status /broadcast /sb /cb /sdb /stats /top /ignore /time /who /me /radio /mods /uba /r /go /rgo /pull /kick /ban /wave /dance /love /sleep /facepalm /fp /yes /no /renderworld /omg /idk /shrug /trade /pb /furious /rolleyes /unaccess /report`
plus ` /foldarms /fa /stubborn /fold /fc`; super supporters also see ` /warp /hidestatus`; mods see
` /warp /warpto /curse /tape /tapecurse /info /infoex /remove /find /nick /ipcheck /ridcheck /invis /ghost /renameworld /banworld /boot`;
smods see ` /transferworld` and ` /give /age /selfage /edit /unsafeedit /setbit /setweather /resetworld `$<sizeX> <sizeY>`` /dropall /modbackpack /exportworld /importworld /relocateworld`.

### Player commands
| command | args | effect |
|---|---|---|
| `/time` | – | `GameServer::GetGrowtopiaTime()` to console |
| `/stats` | – | server stats + Growtopia time (mods: logon admin stats + world stats); then `AutoHoliday_ShowInfoToPlayer` |
| `/me` | text | blocked when muted / in theater; duct tape → "`6>> The tape on your mouth stops you from being expressive.``"; spam filter; "Peasants must not speak" rule (section 12); output `` `p<`#NAME TEXT```p>```` `` as console+bubble to the world except ignorers; questionable/bot text is echoed only to the sender; empty → "`6>> Type `5/me looks around suspiciously`` or any other text, useful for role playing." |
| `/who` | – | "`wWho's in `$WORLD``:`` names" + `ShowNamesOfEverybodyToThisGuy` (name bubbles) |
| `/mods` | – | "Mods online: …" |
| `/rate` | 1–5 | needs level ≥ 10 and a GrowID ("You must be level 10 and have a GrowID to rate worlds."); world needs a category ("A world needs to have a category set on the World Lock to be rated."); not own world ("You can't rate your own world!"); minimum seconds in world from config; success "Thanks for rating! …". Other input prints the long `Type "/rate X"…` help. |
| `/report` | – | owned/system worlds → "No need to report this place."; else `ClientDialog::OnRequestReportDialog` |
| `/hidestatus` | – | super supporters only; toggles settings bit `0x80`; "Super Supporter status hidden!/visible!" |
| emotes: `/wave /love(/kiss) /troll /cheer /sleep /yes /omg /no /facepalm(/fp) /idk(/shrug) /foldarms(/fa,/fold,/stubborn) /rolleyes(/eyeroll) /furious /dance` | – | require `now >= busyUntil(+0x474)`; `/no /fp /idk /fold /rolleyes /furious /dance` also pass `TriggeredSpamFilter(silent, 1.0)`; `/sleep` and `/dance` not while in a pet battle. Broadcast `OnAction("<canonical>")` where the canonical strings are `/wave /love /troll /cheer /sleep /yes /omg /no /fp /idk /fold /rolleyes /furious /dance` (aliases map to them). `/dance` stores the tile for dance-floor logic (mascot easter egg, achievement 0x40). `/furious` → `GameWorld::DidFuriousForRiddle`. |
| text emotes `/wink /mad /sad /laugh(/lol) /smile /cry` | – | spam filter (rating 1.0) + not busy; `SendTalkBubble` with `;)` `>:(` `:(` `:D` `:)` `:'(` |
| `/rules`, `/news`, `/newuser` | – | spam filter then `ClientDialog::OnRequestRules / OnRequestDailyNews / OnRequestNewUserDialog` |
| `/uba` | – | unban all from world: needs world lock ("Can't unban all, there is no world lock on this world!") and edit access ("You don't have access to the world lock, so you can't unban all!"); success "You've unbanned everybody from this world."; mods bypass. Clears the world `IPManager`. |
| `/status` | – | `GetStatus()` multi-line text |
| `/radio` | – | toggles `+0x558`: "Radio enabled, `2you can now see`` public broadcasts." / "Radio disabled, `4you now won't see`` public broadcasts." |
| `/beta` | – | beta-server switch (`OnToggleBetaMode`), gated by level/hours/GrowID |
| `/msg` | name text | section 12 |
| `/r` | text | reply to `lastMsgFrom (+0x560)`; usage string "Usage: /r <`$your message``> - This will send a private message to the last person who sent you a message. Use /msg to talk to somebody new!" |
| `/fc` | text | friendcast to all online friends; cooldown `GetFriendcastCoolDownLeftMS` ("Oops, you'll have to wait <time> before you can Friendcast again."); blocked when muted/taped |
| `/top` | – | `ClientDialog::ShowTopWorldsEntrance` |
| `/friends` | – | `ClientFriend::ShowFriendMenu(false)` |
| `/kickall` | – | needs world access ("This command only works if you have access to the world lock."); `GameWorld::AttemptToKickAll` |
| `/warp` | world | super supporter (or mod); cooldown from config seconds (`+0x77c = now + cfg*1000`); validates name; freeze + join |
| `/kick` | name (partial) | `HasPermissionToKick` else overlay "Can't `4kick``, is not in a locked area you control!"; self → "You give yourself a solid boot to the backside. But what did that really accomplish?"; success: world message "`NAME `4kicks`` TARGET!", target respawn pos := main door, `OnDamage(100, false)` (kills → respawns at white door) |
| `/ban` (`/boot` alias for mods) | name | `HasPermissionToWorldBan` else "Can't `4world ban``, is not in a world you control!"; plays `audio/repair.wav`, world broadcast, adds ban entry for **3600 s** (`secondsWorldActive + 0xe10`) keyed by IP+userID, then forces target `OnJoinRequest("EXIT")` |
| `/pull` | name | `HasPermissionToKick` else "Can't `5pull``, that player is not standing in an area you control!"; smoke poof at both ends, `SendPositionCorrection(target, myPos, 0, 1)`, world message, overlay to target, `audio/object_spawn.wav`, aborts both players' trades |
| `/unaccess` | – | `ClientDialog::OnRequestUnaccessDialog` |
| `/ignore` | name | no arg → "Type `5/ignore`` <`5name``> to mute them. (You can unmute people using the `5Friends List``)"; `IgnorePlayer @0051cb80` (self, friend, already-ignored and max-ignore messages) |
| `/pb` | name | pet battle; needs item 3552 (`0xde0`) on body part 5 ("You don't have a Battle Leash equipped!") |
| `/trade` | name | no arg → "To trade with a specific person in this world, do `2/trade <``full or partial name`2>``"; already trading → "You'd better cancel your current trade first."; target busy → bubble "That person is busy."; else `OnStartTrade(targetName, …)` |
| `/go` | – | join the world of the last broadcast (`+0x448`): "Unable to track down the location of the last broadcast!" if none; cursed (playmod 0xd) → "Cursed people can't `2/go``. It just cannot be done."; playmod 0xb → "Your joints are too stiff to go anywhere."; overlay "Moving to location of the last broadcast (`2WORLD``)…", `audio/object_spawn.wav`, smoke poof, freeze(1), join |
| `/rgo` | – | same toward the world of the last received `/msg` (`+0x56c`): "Unable to track down the location of the /msg you recieved."; overlay "Moving to where `wNAME`` sent that last `5/msg`` from... (`2WORLD``) ..." |
| `/sb`, `/broadcast`, `/bc` | text | `DoBroadcast` (section 12). `/sb` with only digits → "`5/sb`` should have letters , Did you mean `5/cb``?" |
| `/cb` | count text | custom broadcast to `count` random users, count ≤ 1000; no args prints usage ("`5/cb`` allows you to broadcast to a specific # of people. Usage: `5/cb <people to hit> <message>``. …") |
| `/sdb` | text | Super Duper Broadcast via dialog (`InitiateSuperDuperBroadcast @0051b1d0`), paid in Growtokens (item 1486); may be disabled by config |
| `/renderworld` | – | owner of the world lock (or mod) → `ClientDialog::OnGRenderWarn` |
| `/togglemod`, `/makemeamod101`, `/makemeasmod101` | – | test server only |

Unknown command for a non-mod falls through to mod processing; failure text "You don't have access to that command." [U where emitted].

### Moderator commands — `ProcessMODCommands @0053fa60` (settings `& 0x204`) [C names, U details]
`/magic /rename /hourly /reloadworld /saveworld /killsomeghosts /transferworld /worldbalancetest /phoenixcrown /renameworld /mute /pmute /warn /note /searchnotes /undonote /notes /makemeapeon /curse /tapecurse /resetworld /banworld /ptapecurse /tape /masstape /massban /massworldban(/mwb) /massfreeze /masskick /masscurse /ptape /pcurse /destructo /undestructo /cultist /uncultist /randompets /gimmegems /legend /legcheat /ringcheat /goalcheat /biweeklycheat /autoholiday /lagthefuckout /ban /aban /casinoban /pcasinoban /nuke /pnuke /pban /warpto /warptolock /pull /checklove /setserver /reports /unreport /warp /ipcheck /ridcheck /sidcheck /punish /maccheck /vidcheck /aidcheck /devicecheck /infoex /info /playerreport /tourneyboot /nick /defossil /tourno /invis /ghost /remove /find`

### Super-mod commands — `ProcessSMODCommands @005509f0` (settings `& 0x4`) [C names, U details]
`/spawnevent /maint /worldmaint /dupecheck /seedtest /setbit /unsetbit /setweather /give /sgive /whistlepig /ratingsworldmaint /profileratingsworldmaint /forceratingsupdate /ratingsinfo /changefaction /exportworld /importworld /holidayimport(/hi) /addfossil /age /selfage /modbackpack /edit /unsafeedit /itemstats /wtail /flag /cheatconsum /cheatcards /cheat … /cheat19 /checkbwmdroprate /giveballooncontribprizes /giveballooninterprizes /givefactionpoints /setupballoonwars /showfwphase /givebwlbscore /givebwkills /resetbwstreak /whatsmyid /endbwlb /showfwlb /showbwlb /showachievestats /setachieve /setsettingbit /unsetsettingbit /whatsmybwdata /dropall /resetpine /resetlifegoals /listpine /cheatpine /growch /master /setuppet /setupcrystal /pineapplemodkill /clearplaymods /addplaymod /clearplaymod`

Usage strings recovered: `/setweather <num>`, `/age <minutes>`, `/selfage <seconds>`,
`/edit add 3 lava | replace 3 dirt | addobject 3 <name> | clear 5 | clearobject`, `/renameworld NewName`,
`/rename <ID> NewName`, `/nuke <bantime> <note>`, `/warp <world name>`, `/transferworld <userID or name>`,
`/exportworld name`, `/importworld name`.

---

## 9. Logon handshake (summary)

- Game servers sit behind a logon server (`LogonListener`, TCP). `HandleLogonHelloPacket @00609ad0` authenticates it
  with a shared control password and build number; `DoFinalInit @00609290` finishes server init.
- First client packet (state 1), `ProcessLogonPacket @00549690`, parses `protocol|, requestedName|, hash|, hash2|,
  platformID|, doorID|, tankIDName|, tankIDPass|, country|, vid|, aid|, rid|, wk|, gid|, mac|, deviceVersion|,
  game_version|, itemHash|, reconnect|, cbits|, lmode|, token|, user|`.
  Failures send `action|log\nmsg|<reason>` (optionally `action|set_url`) then `action|logon_fail\n`. Reasons:
  "`4Bad logon", "`4Incorrect logon token..``", "`4Incorrect ServerID...``", "`4Incorrect logon sequence...``",
  "`4ALREADY ON?!`` : This account was already online, kicking it off so you can log on…",
  "`4Sorry, this account is currently banned. You will have to wait `w<time>`` for this ban to expire…",
  "…has been suspended…", "…permanently banned.  Try another game!", "`4SERVER ISSUE`` : …".
- Success → `SendLogonWelcome @00527f20` sends `OnSuperMainStartAcceptLogonFB211131d[d[f]]` (suffix by client version)
  with the items hash, download host, path `cache/`, and a settings string with `proto=`, `choosemusic=`,
  `active_holiday=`; state becomes 3 (`refresh_item_data` / `enter_game`).
- `OnLogon @005691f0`: loads the profile, daily maintenance, mute/tape/curse evasion checks, starting items for new
  accounts (bag 16), console "Welcome back, `wNAME``." / "Welcome to Growtopia, `wNAME``!" followed by " `wN`` friends
  are online." / " `w1`` friend is online." / " No friends are online.", weak-password warning, then joins the starting
  world: `START` for a first logon, else the saved world, else the menu (`EXIT`).

## 10. Persistence

`AccountManager::SaveProfile @0074f990` writes one SQL row [C column list]:
`PosX, PosY, WorldID, Coins (gems), GemsSpent, GemsEarned, GemsEarnedToday, Settings, TutorialFlags, Name, HashTitle,
Version, TimesDied, DoorsUsed, Inventory (blob: capacity + items + equipped flags), RecentlyVisited (blob), PlayMods
(blob), Achievements (blob: achievements + extra stats, including XP 0x65 and level 0x66), SkinColor, SecondsPlayed,
SecondsPlayedToday`. `LoadProfile @00756880` also reads `Score, LogonName, Email, DateCreated`. Friends, ignores, notes
and world data live in other tables.

`GameClient::Save @00512fd0` [C]: only in state ≥ 2 and userID > 0; adds elapsed session seconds to the played
counters; if the player is dead/busy the saved position is the world's main door.

## 11. Periodic server work

`GameServer::Update @004f4170` per loop [C]: `UpdateShutdownStuff`; every `10000 + Random(200)` ms purge stale
online-user/world rows; `UpdateUDPListener`; `UpdateClients`; `UpdateUserMaintQueueIfNeeded`; `OnlineManager::Update`;
`UpdateWorlds`; `EventManager::Update`; `FraudMaster::Update`; `UpdateAutoSave`; `UpdateProcessAllWorlds`.

`GameServer::UpdateAutoSave @004f3eb0` [C]: every `auto_save_seconds` (config **3600**; first run offset by
`GiveOrTake(n, n/2)` s) `SaveAll @004f3980` queues all user ids and world ids; then every **800 ms** one queued user
(only if still in state 2 and not disconnecting) and one queued world are saved, spreading the flush. When the world
queue empties: "Finished full save, updating rankings." Players are also saved on logoff and on a gem gain > 1000.

`GameClient::Update @0054fc70` [C]: spam-score decay each 1000 ms; 60 s and 10 s housekeeping timers; one-time
"`9Type /rate to give your opinion of this world!``…" hint; ping every 120 s; deferred logoff (`+0x444`); idle boot
(~600 s without logon); fishing/theater updates.

Shutdown (`UpdateShutdownStuff @004f1720`): "`4Global System Message``: Restarting server for update in `4N`` minutes"
… "ZERO`` seconds! Should be back up in a minute or so.  BYE!" with `audio/mp3/suspended.mp3`.

---

## 12. Comparison with our server (`server/src/`)

| feature | reference | our server | gap |
|---|---|---|---|
| Actions `input`, `dialog_return`, `respawn`, `respawn_spike`, `wrench`, `friends`, `quit`, `quit_to_exit`, `join_request`, `world_button`, `validate_world`, `refresh_item_data`, `enter_game` | all handled | handled in `session.hpp` | **implemented** (ours also replies `world_validated`, which 5.63 needs) |
| Actions `drop`, `trash`, `info`, `mod_trade`, `rem_trade`, `trade_lock`, `trade_accept` | handled, with dead/busy guards | drop/trash via slash + dialog, trade in `modern_trade.hpp`, no `info` | **partial**: no item-info dialog, no "(can't drop items now, you're dead!)" guard |
| Chat length / sanitising | truncate to 128, strip dangerous chars and extra spaces | reject if > 256 or control chars / `|` | **partial** |
| Chat output | `OnTalkBubble(netID,text,type)` + console "<`wNAME``> text", whole world, ignorers skipped | bubble + console "NAME: text", ignorers skipped | **partial**: console format/colour |
| Spam filter | score += clamp(len/10, 2, 5), per-second decay, shadow-mute for repeats and bot text | none | **missing** |
| Mute / tape / curse / zombie chat | yes | none | **missing** |
| Emotes | 14 `OnAction` emotes + aliases, 6 face emotes, busy + spam guards | `/omg`, `/troll` | **partial** |
| `/msg` | server-wide prefix match (≥ 3 chars), filters, "`6>> Private msg from …" lines, stores reply target | exact name, "From X:" lines, 160-char cap | **partial** |
| `/r`, `/go`, `/rgo` | yes | none | **missing** |
| `/sb`, `/broadcast`, `/cb`, `/sdb`, `/fc`, `/radio` | 0.60 gems × recipients, 60 s cooldown, GrowID required | none | **missing** |
| `/who` | "`wWho's in `$WORLD``:`` …" + name bubbles | "WORLD: names" | **partial** |
| `/kick`, `/ban`, `/pull`, `/uba`, `/kickall`, `/unaccess` | owner tools; world ban 3600 s | none | **missing** |
| `/trade`, `/ignore`, `/friends`, `/top`, `/rate`, `/report`, `/status`, `/stats`, `/time`, `/mods`, `/news`, `/rules`, `/renderworld` | yes | trade/ignore/friends only through the wrench popup | **partial / missing** |
| Who may use slash commands | everyone for the player list; mod (0x200) and smod (0x4) lists gated | every slash command is limited to the loopback peer; fixture set `/give /find /drop /trash /weather /warp /respawn /doublejump /jumpflags` | **partial**: no role model, remote players get "Admin commands are local-only." |
| Tank type 0 relay | netID overwritten, rebroadcast to world | same | **implemented** |
| Movement validation | NaN ban; speed log 8001 / ban 9000; 300 px limit, points above 700 px; solid-overlap check with `OnSetPos` correction; LOS/A* at every length | finite, in-bounds, `|v| ≤ 1e6` | **partial**: no step, solid or speed rule, no correction |
| Damage from state flags | 0x40 → lava damage, 0x10000 → 1.0; pool 5.0, reset after 3 s | "BURN" logged only; death only through client `respawn*` actions | **missing** |
| Punch limits | 150 ms punch window, 200 ms animation window, > 8 tiles punished, 300/400 per minute | none in session code | **missing** |
| Flood limits | movement 400/min log, 550 ban; ASAP 120 per 10 s | none | **missing** |
| Ping | every 120 s, kick after 3 unanswered | type 21/22 exchange in `app_ping.hpp` | **partial**: no ghost kick |
| Death sequence | `OnKilled`; busy 2600 ms; `OnSetPos` delayed 2000 ms; `audio/teleport.wav` at 2020 ms; unfreeze at 2000 ms; trade aborted; death counter | `OnSetFreezeState(2)` + `OnKilled`; after 1000 ms `OnSetPos` + `OnSetFreezeState(0)` | **partial**: timings, sound, trade abort, "I can't respawn right now!" guard |
| Checkpoints | `SetRespawnPos(tileIndex)`; used only while the tile is still a checkpoint, else main door; reset on entry | index stored, reset on entry, `SetRespawnPos` sent | **partial**: no re-validation at respawn |
| Gems | `OnSetBux(gems, flag, supporter, vec3)`; earned-today counter; daily bonus of `level` gems at `earnedToday ≥ 10·level`; save on gain > 1000 | `OnSetBux(uint)`; 25 starting gems; only spent in the fixture store | **partial** |
| XP / level | need `50·L² + 100`, cap 100, multipliers, level-up message + effect | none | **missing** |
| Daily bonus / daily reset | bonus kinds, Growtoken ultimate bonus, daily counters | none | **missing** |
| Inventory capacity | 16 slots, +10 per upgrade at `base·(n²+1)` gems, 250-type ceiling, per-item max stack | no capacity field; ≤ 98 stored stacks | **partial** |
| Starting items | fist + wrench, random skin colour | fixture kit (dirt, seeds, door, …) | **partial** (deliberate) |
| Clothing | 9 body-part slots, toggle on re-use, unequip when the last item leaves, use cooldown, `OnSetClothing` 3×vec3 + skin + vec3 | 9 persisted slots, `OnSetClothing` in `modern_social.hpp` | **partial**: no cooldown or playmod hooks; confirm unequip-on-loss |
| World name validation | A–Z/0–9, ≤ 24, door ≤ 12, bad-word and reserved lists, daily creation cap | A–Z/0–9, ≤ 24 (`travel::valid`) | **partial** |
| World capacity | 65 players, owner bypass, "Oops, `5NAME`` already has `4N`` people in it." | no per-world cap | **missing** |
| World bans | ban list checked on entry (reason 3) | none | **missing** |
| Enter / leave lines | "World `wNAME`` entered.  There are `wN`` other people here, `wT`` online.", lock-owner line, "`5<NAME entered/left, `wN`` others here>``" + door sounds | none | **missing** |
| World select menu | default = last visited; 4 most populated + 3 random active worlds (15 s cache); ≤ 7 recent; scale 0.4–0.7 | static room list, scale 0.5, category stub | **partial** |
| Recently visited | per-player, persisted | none | **missing** |
| Spawn block | netID, userID, colrect, posXY, name, country, invis, mstate, smstate, `type|local` | `spawn_record` in the 5.63 shape | **implemented** |
| Player persistence | position, world, gems + gem stats, settings, tutorial flags, deaths, doors used, inventory + capacity, recent worlds, playmods, achievements/XP/level, skin, seconds played | `player-<id>.gtp`: starter flag, skin, gems, clothing, inventory; mock accounts only | **partial** |
| Autosave | full flush every 3600 s spread at 800 ms per user/world; save on logoff | all worlds and players every 5000 ms and on disconnect | **implemented differently** (acceptable for a small server) |
| Idle / ghost handling | ~600 s no-logon boot; ping ghost kick | none | **missing** |
| Logon failure texts | `action|log` + `action|logon_fail` with the section 9 strings | `action|logon_fail` with fixture texts | **partial** |

## 13. Open items / uncertain

- Defaults of `spam_filter_max_level_allowed`, `spam_filter_decay_per_second`, the broadcast minimum level, the
  mod-message cooldown and the `/warp` cooldown are config-driven and absent from the shipped `config.txt`.
- `OnDamage` branch layout around effect `0x61` and the lava damage value (`profile+0x29c`) were not traced.
- Punch-other-player effects (knockback, PvP damage) are in `GameWorld::HandlePunchRequest` / `Battle` and were not read
  in this pass; `GameClient::OnPunched` only counts punches for a hack check [C].
- `OnAntiHackMovementCheck` internals, and the bodies of mod / super-mod commands, were not read (names and usage
  strings only).
- `validate_world` appears to have no reply in this build; keep the 5.63 `world_validated` reply on 5.63 evidence.
- Variant argument lists shown as "…" in section 3 were not expanded.
- Awesomeness and per-level rewards: no such rule was found in `GainXP`/`ModGems`; not searched elsewhere.
