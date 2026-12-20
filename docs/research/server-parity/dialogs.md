# Server parity: dialogs, wrench menus, trade, friends

Static audit of the historical Linux game server (symbols present) against `server/src/`.
No binary was run. The reference speaks an OLD protocol; use the scripts, strings, rules and
sequences below, not byte layouts. Target client is 5.63: every script here must still be
checked against a 5.63 capture before it is claimed as live parity.

## Sources and method

- Decompile: `references/server-binaries/ghidra_srv/out_server/by_class/{ClientDialog,ClientFriend,FriendsDB,TradeManager,NotesDB,Telephone,PhoneCall,GameClient}.c`, `../strings.tsv`.
- String constants that Ghidra printed as bare addresses (`append(x,0x94e070)`) were resolved from
  the ELF `.rodata` (`vaddr - 0x400000` = file offset) of `references/server-binaries/SomeSandboxGameBinary/server`.
- Config defaults: `references/server-binaries/SomeSandboxGameBinary/config.txt`.
- Addresses below are function entry addresses in that ELF (`Class::Method @ addr`).

Labels: **[C]** confirmed in decompile/strings. **[I]** inferred (stated why). **[U]** uncertain / not read.

Known decompile limits (apply everywhere):
- `std::string::compare` literals are dropped by the decompiler. Dialog-name → handler and
  button-name → branch mappings are **[I]**: the name table in `.rodata` is in the same order as
  the compare chain, and each name appears in exactly one `end_dialog|name|` script.
- Some `append` literals are dropped; those script fragments were filled from the adjacent
  string pool and are marked [I].
- Item-info field `+0x42` (u16 flags): bit `0x8000` = untradeable **[I]** (every "untradeable"
  message is gated on it); `ItemInfo+4` = item type; `ItemInfo+0x6c` = rarity; `+0x6e` = max stack.

Item ids used (decimal): 18 fist, 32 wrench, 242 World Lock, 1796 Diamond Lock, 1424 World Key,
2946 Display Block, 4994 lock with build-only/admin options (Builder's Lock [I]), 4802 lock with
royal options (Royal Lock [I]), 3694 heatwave weather machine, 5000 background weather machine,
1682 Gateway to Adventure, 4718 Mystery Door, 428 race start flag, 3552 Battle Leash, 6 main door.
Item types: 3 lock, 0x40 fish, 0x2f donation box, 0x54 VIP entrance, 0x55 challenge timer,
0x56 challenge flag, 0x61 storage block.

## 1. Plumbing

- `ClientDialog::SendDialogRequest @ 006129e0` sends variant call `OnDialogRequest(script)`. [C]
- Client reply is text `action|dialog_return\ndialog_name|<name>\n<fields>`; dispatcher
  `ClientDialog::OnDialogReturn @ 0062ff30` string-compares the name and calls one handler. [C]
- Field readers: `GetIntFromText(text,"key|",&out)`, `GetStringFromText(...)`. Every tile dialog
  embeds `embed_data|tilex|X` / `embed_data|tiley|Y` and the handler re-fetches the tile with
  `GetTileSafe`, re-checks its type and the player's access, and answers a talk-bubble if it changed. [C]
- Common header: `set_default_color|`o\nadd_label_with_icon|big|`wEdit <ItemName>``|left|<itemID>|\n`. [C]
- Common guards in wrench path `ClientDialog::OnRequestEditTile @ 00624d50`: [C]
  - game (Game Generator battle) running and tile != 1660 and not mod → bubble `No wrenching while a game is running.`
  - if the player is in a trade → `TradeManager::AbortTradeWithMessage("<name> is too busy to trade.")`
  - fallthrough for unknown tiles → bubble `I can't modify that!`
- Text hygiene used by handlers: `StripDangerousFromChat`, `StripColorCodes`, `SwearFilter`;
  muted or duct-taped players get `You can't do that while muted!` on any text-writing dialog. [C]

### Dialog name → handler (order of the compare chain) [I]

`advdocs`→HandleAdventureDocs, `tombrob`→HandleTombRobber, `advbegins`→HandleAdventureResetEdit,
`oven`, `storage`→HandleStorageDialog, `chemsynth`→Chemsynth::HandleDialog, `blaster`, `autoclave`,
`surge`, `prezgob`, `stuff4toys`, `przladder`, `masterpeng`, `tbanner`, `snackfu`, `dnaget`,
`dnaproc`, `acceptaccess`→HandleAccessDialog, `unaccess`→HandleUnaccessDialog,
`phonecall`→HandleTelephoneDialog, `toprated`, `worldcategory`, `worldreport`, `portrait`,
`fishmount`, `chal_edit`, `vip_edit`, `dispshelf`, `weatherspcl`, `petinstruct`, `petwrench`,
`leashsaddle`, `pettrainer`, `battlecage`, `artcanvas`, `sewing`, `silkworm`, `organ`, `solar`,
`fishtank`, `vending`, `displayblock`, `spotlight`, `megaphone`, `locke`, `crime_edit`,
`crystal_edit`, `xenonite_edit`, `ring_quests/begin/turnin/quit`, `wizard_quests/begin/turnin/quit`,
`game_edit/game_view/game_inprog`, `superduperbc`, `sdbrespond`, `adventure_door`,
`adventure_edit`, `team_edit`, `sign_edit`, `door_edit`, `gateway_edit`, `lock_edit`, `drop_item`,
`trash_item`, `trash_item2`, `growid_apply`, `gazette`, `generic`, `popup`→HandlePlayerPopUpItem,
`trade_item`, `race_edit`, `ranking`, `votwlist`, `switcheroo_edit`, `boombox_edit`,
`mailbox_edit`, `bulletin_edit`, `remove_bulletin`, `punish`, `camera_edit`, `donation_box_edit`,
`password_reply`, `terraformer_reply`, `achieve_reply`, `goalslist`/`alist` (→ reopen self popup),
`surgery`, `name_change`, `world_swap`, `friends`, `friends_options`, `friends_edit`,
`friends_message`, `friends_remove`, `friends_remove_finish`, `give_item`, `trade_confirm`,
`mannequin_edit`, `compactor`, `grinder`, `dressup_edit`, `dressup_ask`, `ticket_booth`,
`render_reply`, `supermusic`, `random_door`, `balloono_matic`, `bounty`, `artifact_upgrade`.

## 2. Inventory dialogs: drop, trash, trade amount, item info

Client actions (GameClient text handler, around `GameClient.c` line 31790): `action|drop`,
`action|trash`, `action|trade` each carry `itemID|N` and call `OnDropItem/OnTrashItem/OnTradeItem(id,1,fromButton=true)`;
the dialog reply calls the same function with the typed count and `false`. `action|info` carries
`itemID|` (+ optional `count|`) → `OnRequestItemInfoDialog`. `trash`/`trade_started` answer
console `Now is a bad time.` while the player is in surgery (`+0x5e8 != -1`). [C]

### drop_item — `OnRequestDropItemDialog @ 0061c900`, `HandleDropItem @ 006127f0`, `GameClient::OnDropItem @ 0054ddb0` [C]

Script:
```
set_default_color|`o
add_label_with_icon|big|`wDrop <ItemName>``|left|<itemID>|
add_textbox|How many to drop?|left|
add_text_input|count||<owned count>|5|
embed_data|itemID|<itemID>
[one random warning, only when the player has no key to the world lock (Random(5))]
end_dialog|drop_item|Cancel|OK|
```
Warnings (pick one): `add_textbox|`4Warning:`` Once you drop an item, it is no longer yours. Anyone can take it from you and we CANNOT return it!|left|`;
`...If someone is asking you to drop items, they are DEFINITELY trying to scam you. Do not drop items in other players' worlds.`;
`...We cannot restore items you lose because you dropped them. Do not drop items you want to keep!`;
`add_textbox|If you are trying to trade an item with another player, use your wrench on them instead to use our Trade System! `4Dropping items is not safe!``|left|`;
`...Any player who asks you to drop items is scamming you. We cannot restore scammed items.`

Rules, in order (the same function validates before showing the dialog and again on reply):
1. Not in a world / world closing → ignore. In a trade → abort it: `Canceling trade since `w<name>`` is so busy.`
2. Within 5000 ms of the last trade end, or a per-player drop cooldown → bubble `You can't drop items right now.`
3. World drop-jammed (Mini-Mod) → bubble `The Mini-Mod says no dropping items in this world!` (reply path: `...no dropping allowed in this world!`).
4. Item not owned → log only. `count > owned` → log `over-dropping`, nothing happens. `count < 0` → bubble `Nice try.  You remind me of myself at that age.` `count == 0` → nothing.
5. Fish (type 0x40) must be dropped whole: partial count → overlay `Please don't chop up the fish.`
6. Unlimited item (fist/wrench), untradeable, or World Key (1424) → overlay `You can't drop that.` + `audio/cant_place_tile.wav`.
7. Target tile = the tile in front of the player (half a tile toward facing, `±0.75*32` px). Missing or collidable → overlay `You can't drop that here, face somewhere with open space.`
8. Target tile already holds ≥ 20 dropped stacks of that item → overlay `You can't drop that here, find an emptier spot!`
9. Target tile is the main door (6) → overlay `You can't drop items on the white door.`
10. If called from the button (`fromButton && count==1`) → show the dialog. Otherwise remove the items, unequip if the last one was worn (broadcast clothing), spawn the drop with a random offset inside the tile, log to security cameras (event 3).

Text-input max is 5 characters; the effective maximum is the owned count (stack ≤ 200).

### trash_item / trash_item2 — `OnRequestTrashItemDialog @ 0061d280`, `HandleTrashItem @ 0061b980`, `HandleTrashItem2 @ 00611920`, `GameClient::OnTrashItem @ 0054f050` [C]

Non-supporter script:
```
set_default_color|`o
add_label_with_icon|big|`4Trash`` `w<ItemName>``|left|<itemID>|
add_textbox|How many to `4destroy``? (you have <n>)|left|
add_text_input|count||0|5|
embed_data|itemID|<itemID>
end_dialog|trash_item|Cancel|OK|
```
Supporter ("Recycle") variant: title `` `4Recycle`` `w<Item> ``, plus
`add_label|small|You will get <n> gems per item.|left|` (or `0-<n>` when `GetRecycleValues` reports a range), then the same question/input. Item 2408 shows only `add_textbox|`4This item has been temporarily disabled while we investigate the current issue.``|left|` + `end_dialog|trash_item|Cancel|`.

Reply rules: count 0 → nothing; count < 0 → bubble `That would only have worked if Hamumu programmed this function!`.
If the item is untradeable or is Diamond Lock (1796) → second confirmation `trash_item2`:
```
set_default_color|`o
add_label_with_icon|big|`4Trash`` <count> `w<ItemName>``|left|<itemID>|
embed_data|itemID|<itemID>
embed_data|count|<count>
add_textbox|You are trashing an `9UNTRADABLE`` item. Are you absolutely sure you want to do this? There is no way to get the item back if you click yes.|left|
   (Diamond Locks: "You are trashing `9DIAMOND LOCKS``. ... get your items back if you click yes.")
end_dialog|trash_item2|NO!|Yes, I am sure|
```
(supporter wording: `Recycle` / `You are recycling ...`). `trash_item2` then calls `OnTrashItem(id,count,false)`.

`OnTrashItem` rules: in a trade → abort (`Canceling trade since ... is so busy.`); in surgery → ignore;
not owned / `count > owned` → log only; fish partial → overlay `You can only dispose of whole fish!`;
unlimited items (fist, wrench) → overlay `You'd be sorry if you lost that!`; else remove, achievement
event 5, console `<count> `w<Item>`` trashed.` (supporter: recycled message + gems via
`RecycleGemAmount`), `audio/trash.wav`. Untradeables CAN be trashed (after trash_item2).

### trade_item — `OnRequestTradeItemDialog @ 0061de20`, `HandleTradeItem @ 00611a30`, `GameClient::OnTradeItem @ 0051bd20` [C]

Shown only when the stack is > 1 (single items are added directly; fish always add the whole stack):
```
set_default_color|`o
add_label_with_icon|big|`2Trade`` `w<ItemName>``|left|<itemID>|
add_textbox|`2Trade how many?``|left|
add_text_input|count||<owned count>|5|
embed_data|itemID|<itemID>
end_dialog|trade_item|Cancel|OK|
```
Reply: 0 → nothing; < 0 → bubble `Whatever scammer.  Bet you liked the game more before this cool trade system!`;
else `OnTradeItem(id,count,false)` → rules in §6.

### Item info (`action|info`) — `OnRequestItemInfoDialog @ 006296e0` [C, script only skimmed]
`set_default_color|`o\nadd_label_with_ele_icon|big|`wAbout <Item>``|left|<id>|<element>|\nadd_spacer|small|\nadd_textbox|<description + property lines>|left|\nadd_spacer|small|\nembed_data|itemID|<id>\nend_dialog|continue||OK|`.
Property lines are `<CR>`-separated, e.g. `<CR>`1This item cannot be dropped or traded.``,
`<CR>`1This item has special properties you can adjust with the Wrench.``,
`<CR>`1This item never drops any seeds.``, `<CR>This item can't be spliced.`, seeds:
`Plant this seed to grow a `w<Item>``, `<CR>To grow, splice a `wA`` with a `wB``.<CR>`. Requesting an item
the player does not own is logged as a hack.

## 3. GrowID and name dialogs

### growid_apply — `OnRequestGrowIDDialog @ 006135d0`, `HandleGrowIDApply @ 00613b40`, `GameClient::OnGrowIDRequest @ 0052a530` [C]

Opened by `action|growid` and by the nag dialog button `growid` (`ShowGetGrowIDNag @ 00613100`:
`add_label_with_icon|big|`w`4Warning!``|left|18|`, `add_textbox|`oYou are currently using a `4temporary account``.|left|`,
`add_button|growid|`w`2Get a GrowID``|noflags|0|0|`, `add_button||`wNo thanks, I'll live dangerously``|noflags|0|0|`).
If `CanCreateGrowID` fails: bubble `` `4Oops!``  You've reached the max `5GrowID`` accounts you can make for this device or IP address! ``.

```
set_default_color|`o
add_label_with_icon|big|`wGet a GrowID``|left|206|
add_spacer|small|
add_textbox|<error from last attempt, or: A `wGrowID`` means you can use a name and password to logon from any device.>|left|
add_spacer|small|
add_textbox|This `wname`` will be reserved for you and `wshown to other players``, so choose carefully!|left|
add_text_input|logon|Name|<prev>|12|
add_text_input|password|Password|<prev>|12|
add_text_input|password_verify|Password Verify|<prev>|12|
add_textbox|Your `wemail address`` will only be used for account verification purposes and won't be spammed or shared. If you use a fake email, you'll never be able to recover or change your password.|left|
add_text_input|email|Email|<prev>|64|
end_dialog|growid_apply|Cancel|Get My GrowID!|
```
Validation (first failure re-opens the dialog with the message in the textbox and the typed values kept):
1. name contains a space → `` `4Oops!``  Your `$GrowID`` name can't have spaces in it. ``
2. name contains a backtick → `` `4Oops!`` You can't use color codes in your `$GrowID``. ``
3. name changed by `HighScoreNameFilter` → `` `4Oops!`` You can only use letters and numbers in your GrowID. ``
4. cursed/muted → `` `4Oops!``  Cursed or muted people cannot create a `$GrowID``. ``; duct-taped → `...Duct-taped people cannot ... Wait for it to wear off first.`; name-locked → `...Namelocked people cannot ...`
5. `password != password_verify` → `` `4Oops!``  Passwords don't match.  Try again. ``
6. email shorter than 6 or without `@` → `` `4Oops!``  Look, if you'd like to be able try retrieve your password if you lose it, you'd better enter a real email.  We promise to keep your data 100% private and never spam you. ``
7. password length not 3..12 → `` `4Oops!``  Your password must be between `$3`` and `$12`` characters long. ``
8. name length not 3..12 → `` `4Oops!``  Your `wGrowID`` must be between `$3`` and `$12`` characters long. ``
9. per IP/device cap → `` `4Oops!``  You cannot create another `wGrowID`` for this IP and device right now. ``
10. reserved name (`IsNameAllowed`) → `` `4Oops!``  To reduce confusion, that `wname`` has been `$reserved``.  Please choose a different `wGrowID`` name. ``
11. name taken → `` `4Oops!`` The name `w<name>`` ... `` (rest of sentence not recovered [U])
12. `IsBadPassword(lower(password), lower(name))` → `` `4Oops!`` That is not a safe password.  You tryin' to get hacked?! Enter a better one. ``
13. swear filter changes the name → `` `4Oops!``  That is not a great choice for a name... kids play on here, man! ``

Success: account stored, `SendHasGrowID(true)`, display name changed for everyone, `audio/piano_nice.wav`, then
```
set_default_color|`o
add_label_with_icon|big|`wGrowID GET!``|left|206|
add_textbox|A `wGrowID`` with the log on of `w<name>`` and the password of `w<password>`` created.  Write them down, they will be required to log on from now on!|left|
end_dialog|growid_apply|Continue||
```
A player who already has a GrowID is ignored (log `Can't, he already has a tankID`).

### name_change (Birth Certificate), world_swap (Change of Address) — `OnRequestNameChangeDialog @ 00614120`, `HandleNameChange @ 0061a800`, `HandleWorldNameSwapDialog @ 0067e3e0` [C strings, logic skimmed]
`add_label_with_icon|big|`wChange your GrowID``|left|<id>|`, `add_smalltext|This will change your GrowID `4permanently``.  You can't change it again for 30 days.<CR>...`,
`add_textbox|Enter your new name:|left|\nadd_text_input|name_box|||32|`, `end_dialog|name_change|Cancel|Change it!|`.
Two-step: first reply re-opens with `embed_data|name_box|<name>` + `embed_data|okay|1` and
`Are you absolutely sure you want to use up 1 `2Birth Certificate`` to permanently change your name to "`9<name>``"?`.
Same validation as GrowID name. Needs a GrowID (`You need a `$GrowID`` to change your `$GrowID!``).

## 4. Tile wrench dialogs

Dispatch order in `OnRequestEditTile @ 00624d50` [C]: door → (1682 adventure gateway, 4718 mystery door,
plain door); specific items (portrait 3818, challenge board 3142, tomb robber 4742, tournament banner 4238,
artifact 5086, fish mount 3810); item types (0x36 xenonite, 0x38 crystal, ringmaster 1900, Locke 2398/3682,
type 9 gateway, type 0x1f/item 3768 switcheroo, types 0x24 and 0xc boombox-style, 0x34 game team, 0x35 game generator);
sign family (challenge flag, path marker, sign, race flag 428); lock; VIP entrance; challenge timer;
mailbox; donation box; storage; bulletin (camera when type 0x32); achievement block; wizard 1790;
spotlight 2646; mannequin; dressup; adventure begins; super music; display block 2946; and a long
tail of event machines; vending; solar; fish tank 3002; default `I can't modify that!`.

### sign_edit — builder in `OnRequestEditTile`, `HandleSignEdit @ 00614d10` [C]

Three flavours share the name and the `sign_text` field (input max 128 in all three):
```
<Edit header>
add_textbox|What would you like to write on this sign?``|left|
add_text_input|sign_text||<current text>|128|
embed_data|tilex|X
embed_data|tiley|Y
end_dialog|sign_edit|Cancel|OK|
```
- path marker: textbox `Enter an ID. You can use this as a destination for Doors.```
- challenge flag (type 0x56): textbox `Enter an ID. This flag will be connected to the Challenge Timer with the same ID.```

Handler: tile must still be a sign (`Huh? The sign is gone!`); muted/taped refused; needs
`Tile::PlayerHasAccessToEdit` or mod (same "gone" message, so access is not revealed).
- plain sign: text passes `StripDangerousFromChat` + `SwearFilter`; if changed, store, log
  `<name> set sign on <world> to say <text>`, `BroadcastFullTileUpdate`.
- path marker / flag: upper-cased, colour codes stripped, swear-filtered; length must be < 12 else
  `That door ID is too long!` / `That ID is too long!`. IDs of 1–2 characters or one of a short
  built-in list (includes `DOOR1`, `DOORA`; 5 entries, others not recovered [U]) trigger the bubble
  `` `4Warning:`` That doorID is easy to guess.  People can use a doorID to warp directly in to this point from another world! `` but are accepted.
- Zombie sign (4470) refuses non-zombies: `You can't write in zombese!`

### door_edit — builder in `OnRequestEditTile`, `HandleDoorEdit @ 00615950` [C]

Requires `PlayerHasAccessToEdit` or mod, otherwise silently logged as a hack.
```
<Edit header>
add_text_input|door_target|Target World|<target>|24|
add_text_input|door_name|Label|<label>|100|
add_text_input|door_id|ID (optional)|<id>|11|          (normal door)
add_text_input|door_id|Password|<password>|23|          (password door: tile flag byte5 & 2)
add_checkbox|checkbox_locked|Is open to public|<1 or 0>   (only when the tile is inside a lock or the world is locked)
embed_data|tilex|X
embed_data|tiley|Y
end_dialog|door_edit|Cancel|OK|
```
Handler rules:
- tile must be a door and not the main door (6): `I was looking at a door but now it's gone.  Magic is real!`
- muted/taped: `You can't do that while muted!`
- `door_target`: upper-cased; > 24 chars → `That target world name is too long!`; colour codes stripped;
  swear-filtered and `IsBadWorldName` (offending value replaced [I]); format is `WORLD`, `WORLD:DOORID` or `:DOORID` [I — both halves go through `IsValidWorldOrDoorName`];
  invalid characters → `Sorry, spaces and special characters are not allowed in world or door names.`
- `door_name` (label): `StripDangerousFromChat`; length must be < 64 else `That door name is too long!` (the input allows 100, the handler 63).
- `door_id`: upper-cased; normal door: < 12 else `That door ID is too long!`, plus the easy-to-guess warning above; password door: < 24 else `That password is too long!`.
- access re-checked, then stored; label / id changes are logged (`set door on`, `set doorid on`).
- `checkbox_locked` read only if the tile is locked/world-locked (default 1). 1 → clear extra-flag bit 8 (public), 0 → set bit 8 (private). `BroadcastFullTileUpdate`.

### password_reply — `OnRequestPasswordedDoorDialog @ 00629180`, `HandlePasswordReply @ 006145a0` [C]
Opened when a player enters a password door.
`add_textbox|The door requires a password.|left|\nadd_text_input|password|Password||24|\nembed_data|tilex|..\nembed_data|tiley|..\nend_dialog|password_reply|Cancel|OK|`.
Reply: too far → `The door can't hear me say the password from this distance.`; mismatch (compared upper-case [I]) → `` `4Wrong password!`` ``;
match → `` `2The door opens!`` `` and the normal door transfer, or `` `2The door opens! But nothing is behind it.`` `` when it has no target.

### gateway_edit / switcheroo_edit / boombox_edit / race_edit — handlers `@ 00611c50`, `@ 00611e40`, `@ 00612020`, `@ 00611760` [C]
All: Edit header, one or two checkboxes, tilex/tiley, `end_dialog|<name>|Cancel|OK|`. When the tile is
not in a locked area the checkbox is replaced by `add_textbox|This object has additional properties to edit if in a locked area.|left|`.
- `gateway_edit` (entrance-type tiles): `add_checkbox|checkbox_public|Is open to public|v` → tile flag 0x80.
- `switcheroo_edit`: `add_checkbox|checkbox_public|Usable by public|v` → tile flag 0x80.
- `boombox_edit`: `checkbox_public|Usable by public` (0x80) and `add_checkbox|checkbox_silence|Silenced|v` (tile flag 0x200).
- `race_edit` (428): `add_checkbox|checkbox_playmod|`wDisable Playmods for the race``|v`, `add_checkbox|checkbox_death|`wLose the race on death``|v`,
  `add_textbox|(Players who aren't set to a checkpoint will lose the race either way)|left|`.
- Tile vanished: `I was looking at something but now it's gone.  Magic is real!` / `Huh? The race flag is gone!`

### lock_edit — `OnRequestDialogLock @ 00622f00`, `HandleLockEdit @ 006185d0` [C]

Who may open: owner or mod → full dialog. A player on the access list → short dialog. Anyone else →
bubble `` I'm `4unable`` to pick the lock. ``

Access-holder dialog:
```
<Edit header>
embed_data|tilex|X
embed_data|tiley|Y
add_label|small|This lock is owned by `w<owner>``, but I have access on it.|left
end_dialog|lock_edit|Cancel|Remove My Access|
```
OK removes the player's own access: bubble `I've removed my access!`, `audio/dialog_cancel.wav`, tile
update to that player, name-state rebroadcast, world message `<name> removed their access from a <Lock>.`

Owner dialog:
```
<Edit header>
[mod viewing someone else's lock: add_label|small|`wOwner:`` <name>|left]
add_label|small|`wAccess list:``|left
embed_data|tilex|X
embed_data|tiley|Y
add_spacer|small|
add_checkbox|checkbox_<userID>|`w<display name>``|1        (one per player with access)
[none:  add_label|small|Currently, you're the only one with access.``|left]
[<26:   add_spacer|small| + add_player_picker|playerNetID|`wAdd``|]
[>=26:  add_spacer|small| + add_label|small|`4(max players added)``|left]
add_checkbox|checkbox_public|Allow anyone to build|v              (4994: "Allow anyone to Build or Break")
-- area locks (not a World Lock):
add_checkbox|checkbox_ignore|Ignore empty air|v
add_button|recalcLock|`wRe-apply lock``|noflags|0|0|
   4994 only: add_smalltext|This lock allows Building or Breaking.|left| ; add_smalltext|(ONLY if "Allow anyone to Build or Break" is checked above)!|left| ;
              add_smalltext|Leaving this box unchecked only allows Breaking.|left| ; add_checkbox|checkbox_buildonly|Only Allow Building!|v ;
              add_smalltext|People with lock access can both build and break unless you check below. The lock owner can always build and break.|left| ;
              add_checkbox|checkbox_admins|Admins Are Limited|v
-- world locks:
add_checkbox|checkbox_disable_music|Disable Custom Music Blocks|v
add_text_input|tempo|Music BPM|<bpm>|3|
add_checkbox|checkbox_disable_music_render|Make Custom Music Blocks invisible|v
   4802 only: add_textbox|Ye Royal Options|left| ; add_checkbox|checkbox_silence|Silence, Peasants!|v ; add_checkbox|checkbox_rainbow|Royal Rainbows!|v
add_button|changecat|`wCategory: <name>``|noflags|0|0|     (non-owner viewer: add_textbox|Category: <name>|left|)
[owner without a World Key: add_button|getKey|Get World Key|noflags|0|0|]
end_dialog|lock_edit|Cancel|OK|
```
Handler (owner or mod; anyone else with no access is logged `tried to hack lock?`):
- `checkbox_ignore` → lock-extra flag bit 0x01. `checkbox_public` → tile flag 0x80.
- 4994: `checkbox_buildonly` → extra flag 0x40; `checkbox_admins` → extra flag 0x80.
- World lock public toggle broadcasts `<name> has set the `$World Lock`` to `$PUBLIC`` / `` `4PRIVATE`` ``.
- World lock: `checkbox_disable_music` → extra 0x10; `checkbox_disable_music_render` → extra 0x20;
  `tempo` default 100, 0 → 100, clamped to 20..200 with bubble `Tempo must be from 20-200 BPM.`
  BPM is stored as a NEGATIVE entry in the access list (`-bpm`), only when != 100.
- 4802: `checkbox_silence` → extra 0x40 with world console+bubble `<name> has silenced the peasants!` / `<name> has allowed the peasants to speak.`; `checkbox_rainbow` → extra 0x80.
- Any flag change → `BroadcastFullTileUpdate`.
- Removal: every `checkbox_<userID>|0` line removes that user: tile update to them, bubble to them
  `` `w<owner>`` has `4removed`` your access from a lock on world `w<world>``. ``, `audio/dialog_cancel.wav`, world message `<name> was removed from a <Lock>.`
- Add (`playerNetID|N` present): target must be in the world (`Unable to add person to lock.  Try again.`);
  self → `I already have access!`; already on list → `` `w<name>`` already has access to the lock. ``;
  26 or more → `` `w<name>`` can't be added, the lock is full! `` (max 26 = `0x1a`);
  otherwise `GameClient::SendLockRequest @ 00533cc0`: 5 s cooldown per owner (`` `4You need to wait a little bit before accessing someone else.`` ``),
  console to target `<owner> wants to add you to a <Lock>. Wrench yourself to accept.` + `audio/secret.wav`,
  bubble to owner `Offered <name> access to lock.` Access is only granted when the target accepts (see `acceptaccess`).
- `buttonClicked|recalcLock` (area locks): recompute covered tiles with `ItemInfo::GetMaxTilesToLock`, honouring "ignore empty air", `ApplyAndBroadcastLockChange`, `audio/use_lock.wav`.
- `buttonClicked|changecat` (world lock, owner/mod) → `OnRequestCategoryDialog` (`worldcategory`).
- `buttonClicked|getKey` (world lock owner): requires no World Key held (`You already have a World Key!`),
  exactly one lock in the world (`To trade a world, you can only have one lock on it, the `5World Lock``.  Remove the rest!`),
  no co-owners (`You'll first need to `4remove all co-owners`` from your `5World Lock`` to get a `#World Key`` to trade this world.`),
  no uncovered floating items (`` `4Oop - Can't trade a world with floating items that are unblocked or in treasure chests!`` ``),
  no untradeable blocks placed (`` `4Oop - Can't trade a world with Untradeable blocks in it!`` ``);
  then give item 1424, bubble `You got a `#World Key``! You can now trade this world to other players.`, `audio/use_lock.wav`.

### acceptaccess / unaccess — `OnAcceptAccessDialog @ 006b3d40`, `HandleAccessDialog @ 00696560`, `OnRequestUnaccessDialog @ 006b3a20`, `HandleUnaccessDialog @ 00696240` [C strings, handler bodies skimmed]
- `acceptaccess` opens from the self-wrench button `acceptlock` (shown while a lock offer is pending):
  `add_label_with_icon|small|Accept Access To World|left|<id>|`,
  `add_smalltext|When you have access to a world, you are responsible for anything the world's owners or other admins do.|left|`,
  `add_smalltext|Don't accept access to a world unless it is from people you trust.|left|`,
  `add_smalltext|You can remove your access later by either wrenching the lock, or typing `2/unaccess`` to remove yourself from all locks in the world.|left|`,
  `end_dialog|acceptaccess|No|Yes|`. Yes adds the user to the offered lock (offer is dropped if the lock owner changed or the owner left).
- `unaccess` (command `/unaccess`): `add_label_with_icon|small|Remove Your Access From World|left|..`,
  `add_textbox|Any locks you placed will still be owned by you, but you will be removed from any other locks that you have access on.|left|`,
  `end_dialog|unaccess|No|Yes|`. Yes → `Removed your access from all locks.` (world message `<name> removed their own access from all locks.`) or `You didn't have access on any locks!`

### vip_edit — `OnRequestVIPDialog @ 006a49e0`, `HandleVIPEdit @ 006a24f0` [C]
Same shape as the lock dialog with its own list: `add_label|small|`wVIP list:``|left`, per-user
`checkbox_<id>`, `add_player_picker|playerNetID|`wAdd``|`, `add_checkbox|checkbox_public|Allow anyone to enter|v`,
`end_dialog|vip_edit|Cancel|OK|`. Non-owner views: `You're on the VIP list!` (+ `Cancel|Remove My Access`),
`You're not on the VIP list, but the door is unlocked anyway!`, `You're not on the VIP list!` (`Cancel||`).
Adding is immediate (no accept step): bubble `Put `w<name>`` on the VIP List.`, `audio/secret.wav`, world message
`<name> was added to a VIP List.`; errors `Unable to add person to list. Try again.`, `I'm already a VIP!`,
`<name> is already on the VIP list.`; public toggle broadcasts `<name> has set a `$VIP Entrance`` to PUBLIC/PRIVATE`.

### mailbox_edit — `OnRequestDialogMailbox @ 00650880`, `HandleMailboxEdit @ 00653320` [C]
Owner view (anyone with edit access, or mod): `add_textbox|Your mailbox is currently empty.|left|` or
`add_textbox|You have `w<n>`` letter[s]:|left|`, then per letter
`add_label_with_icon|small|`#"<text>" - `w<sender>``|left|<icon>|` + `add_spacer|small|`
(text replaced by `` `#(text hidden due to personal settings)`` `` when the viewer's chat filter is on),
`add_spacer|small|\nadd_button|clear|`4Empty Mailbox``|noflags|0|0|`, and — if fewer than 20 letters —
`add_textbox|Write a letter to yourself?|left|\nadd_text_input|sign_text|||128|\nadd_spacer|small|\nadd_button|send|`2Send Letter``|noflags|0|0|`
(else `This mailbox already has `w<n>`` letters in it, can't add more until you clear them.`).
Visitor view: `add_textbox|Want to leave a message for the owner?|left|\nadd_text_input|sign_text|||128|...send|`2Send Letter``` or
`This mailbox already has `w20`` letters in it.  Try again later.` / `You've already crammed `w3 ``of your letters into the mailbox, better wait.`
End: `end_dialog|mailbox_edit|Cancel||`.
Handler: `clear` needs access (`You can't figure out how to open it.`) → `` `2Mailbox emptied.`` ``, `audio/page_turn.wav`, clear tile flag 0x40.
`send`: muted refused; text after colour strip must be 3..200 chars (`That's not interesting enough to mail.`; > 200 = hack `Sent way too large letter?`);
capacity 20 (`You aren't able to fit another letter inside, it's jammed full.`); non-owners max 3 letters each (`Don't flood the mailbox.`);
swear-filtered; stored as (senderID, text); `` `2You place your letter in the mailbox.`` ``; first letter sets tile flag 0x40 ("has mail" visual) and broadcasts the tile.

### bulletin_edit / remove_bulletin — `OnRequestDialogBulletin @ 00654270`, `HandleBulletinEdit @ 00659650`, `OnRequestDeleteBulletinBoardEntry @ 00658d60`, `HandleRemoveBulletin @ 00655d10` [C]
Body: `add_spacer|small|\nadd_textbox|The <Board> is empty.|left|` or one row per post:
`add_label_with_icon|small|`w<name>: ```2<text>``|left|<icon>|` (names hidden → `add_label|small|`2<text>``|left|`).
For the owner with names shown, rows are `add_label_with_icon_button|...|edit<index>|` so a click deletes.
Posting block (if public-can-add or viewer has access, and viewer has < 3 posts):
`add_textbox|Add to conversation?|left|\nadd_text_input|sign_text|||128|\nadd_spacer|small|\nadd_button|send|`2Add``|noflags|0|0|`;
otherwise `add_textbox|You already have `w3 ``posts up, take a break!|left|`.
Owner block: `add_spacer|small|\nadd_label_with_icon|big|`wOwner Options|left|<id>|`,
`add_textbox|Uncheck `5Hide names`` to enable individual comment removal options.|left|` or `To remove an individual comment, click the icon to the left of it.`,
`add_spacer|small|\nadd_button|clear|`4Clear Board``|noflags|0|0|`, `add_checkbox|checkbox_locked|Public can add|v`, `add_checkbox|checkbox_hide|Hide names|v`,
`end_dialog|bulletin_edit|Cancel|OK|` (visitors: `Cancel||` or `Continue||`).
Handler: owner flags `checkbox_locked` (0 → extra flag 8 = private) and `checkbox_hide` (extra flag 0x10);
`clear` (owner) → `` `2Text cleared.`` ``; non-owner → `It's not yours, don't do that!`; visitor posting on a private board → `The board was just set to private!`;
`send`: 3..200 chars after colour strip (`That's not interesting enough to post.`), swear-filtered, flood `Don't flood the board.`, success `` `2Bulletin posted.`` `` + `audio/page_turn.wav`;
when full the oldest post is dropped [I — loop pops the front before pushing].
`edit<N>` → confirmation `set_default_color|`o\nadd_label_with_icon|small|Remove`` "`w<text>``"`` from your board?|left|<id>|\nembed_data|tilex..\nembed_data|tiley..\nembed_data|delete_index|N\nend_dialog|remove_bulletin|Cancel|OK|`
→ `` `2Bulletin removed.`` `` or `Can't remove that, it's not there anymore!`
The security camera reuses this path: `camera_edit` (`OnRequestDialogCamera @ 0065a720`, `HandleCameraEdit @ 0063e660`) lists log rows and checkboxes
`checkbox_showpick|Show Item Taking`, `checkbox_itemdrop|Show Item Dropping`, `checkbox_showenter|Show People Entering`, `checkbox_showexit|Show People Exiting`,
`checkbox_noshowowner|Don't Show Owner`, `checkbox_noshowadmin|Don't Show Admins`, `checkbox_noshowother|Don't Show People Without Access`, button `clear|`4Clear Log``,
`end_dialog|camera_edit||OK|`; non-owners see `Camera logs can only be read by their owner!` (`Security cameras are private business!` on reply).

### donation_box_edit / give_item — `OnRequestDialogDonationBox @ 00660c70`, `HandleDonationBoxEdit @ 0065f070`, `ShowDonationBoxItemGive @ 00641f90`, `HandleGiveItem @ 006622e0` [C]
Must stand within reach (`` `5[`2I'll need to get closer``]`` ``).
Owner: `add_textbox|The box is currently empty.|left|` or `add_textbox|You have `w<n>`` gift[s] waiting:|left|` + rows
`add_label_with_icon|small|<Item> (`w<count>``) from `w<sender>```#- "<note>"``|left|<itemID>|`, then
`add_spacer|small|\nadd_button|clear|`4Retrieve Gifts``|noflags|0|0|`, and if < 20 gifts
`add_spacer|small|\nadd_item_picker|itemid|`wGive Gift`` (Min rarity: `5<r>``)|Choose an item to give yourself|`.
Visitor: `add_textbox|You see `w<n>`` gift[s] in the box!|left|`, `add_textbox|Want to leave a gift for the owner?|left|\nadd_spacer|small|\nadd_item_picker|itemid|`wGive Gift`` (Min rarity: `5<r>``)|Choose an item to give|`,
or `This box already has `w20`` gifts in it.  Try again later.` / `You've already crammed `w3 ``of your gifts into the box, better wait.`
End `end_dialog|donation_box_edit|Cancel||`.
Picking an item (`itemid|N`) opens `give_item`:
```
set_default_color|`o
add_label_with_icon|big|<Item>|left|<id>|
add_textbox|How many to put in the box as a gift? (Note: You will `4LOSE`` the items you give!)|left|
add_text_input|count|Count:|<owned>|5|
add_text_input|sign_text|Optional Note:||128|
add_spacer|small|
embed_data|itemID|<id> + tilex/tiley
add_button|give|`4Give the item(s)``|noflags|0|0|
add_spacer|small|
add_button|cancel|`wCancel``|noflags|0|0|
end_dialog|give_item|||
```
(no such item: `add_textbox|You don't seem to have any of those.|left|` + `add_button|cancel|Continue|`).
Rules: box warm-up 5 s after placement (`` `7[```4The donation box needs to warm up for 5 seconds before use!`7]`` ``); muted refused;
count < 0 → Hamumu message; note ≤ 200; capacity 20 (`You aren't able to fit another gift inside, it's jammed full.`);
3 gifts per non-owner (`` `4Woah nelly, you don't want to be TOO nice.  Try again later.`` ``);
must own count (`You don't have that to give!`); untradeable/unlimited → `You can't give that away!`; fish → `You can't put a live fish in the box!  That would just be mean.`;
rarity below the box minimum → `` `7[```4This box only accepts items rarity <r>+ or greater`7]`` ``;
success: items removed, world bubble `` `5[```w<name>`` places `5<n>`` `2<Item>`` into the <Box>`5]`` `` [I assembly], `audio/page_turn.wav`, tile flag 0x40 set on first gift.
`clear` (owner): items go to the backpack; if they do not fit: `I don't have enough room in my backpack to get `5<Item>`` ...` and `` `2(Couldn't get all of the gifts)`` ``; else `` `2Box emptied.`` ``.

### vending — `OnWrenchVendingMachine @ 0066c440`, `VendingMachineVerify @ 0067ebc0`, `HandleVendingMachineDialog @ 006912b0` [C]
State on the tile extra: item id, stock (`GetGrowth`), price (`GetLockOwner` field): `> 0` = World Locks per item, `< 0` = items per World Lock, 0 = disabled; plus earned World Locks.
The player must stand ON the machine tile (`Get closer!`).
Header `set_default_color|`o\nadd_label_with_icon|big|`wVending Machine``|left|<id>|\nadd_spacer|small|\nembed_data|tilex|..\nembed_data|tiley|..`.

Customer view (no access): empty/unpriced → `add_textbox|... not currently for sale.` [I wording] + `end_dialog|vending|Close||`;
lock public → `add_textbox|Vending machines can't be used by customers when the lock is set to public!|left|`;
otherwise `add_label_with_icon|sml|The machine contains <n> `2<Item>``, on sale for <p> World Locks each. | <p> per World Lock.|left|<itemID>|`,
`add_textbox|You have <n> World Locks.|left|` [I], `embed_data|expectprice|<p>\nembed_data|expectitem|<id>`,
`add_text_input|buycount|How many would you like to buy?|0|3|` [I field label], `end_dialog|vending|Close|Buy|`;
stock below one World Lock's worth: `add_textbox|You'll need to wait for the owner to stock up to at least 1 World Lock's worth before you can buy.|left|`.

Owner view: empty → `add_item_picker|stockitem|`wPut an item in``|Choose an item to put in the machine!|`;
stocked → `add_textbox|The machine contains <n> `2<Item>``.`, `add_smalltext|You have <n> in your backpack.|` + `add_button|addstock|Add them to the machine|noflags|0|0|` (stock < 5000),
`add_button|pullstock|Empty the machine|noflags|0|0|`,
`add_smalltext|`4(You need to add more items or people can't purchase at this price!)``|left|` / `add_smalltext|`5(Vending Machine will not function when price is set to 0)``|left|`,
`add_text_input|setprice|Price|<abs price>|5|`, `add_checkbox|chk_peritem|World Locks per Item|v`, `add_checkbox|chk_perlock|Items per World Lock|v`,
`add_smalltext|You have earned <n> World Locks.|left|` + `add_button|withdraw|Withdraw World Locks|noflags|0|0|`, `end_dialog|vending|Close|Update|`.

Buy flow: reply with `buycount` → checks `expectprice`/`expectitem` still match (`The Vending Machine has changed!`), count ≥ 0 (`NEGATIVE, DOES NOT COMPUTE`),
lock not public (`The lock was set to public, sale aborted!`), stock, buyer's World Locks + 100×Diamond Locks (`You can't afford that many!`),
earnings cap 1,000,000, backpack room → `VendingMachineVerify` shows `Purchase Confirmation`
(`add_label_with_icon|small|(`w<n>``) <Item>|left|<id>|` for goods and price, `embed_data|verify|1\nembed_data|buycount|<n>\nembed_data|expectprice|..\nembed_data|expectitem|..`, `end_dialog|vending|Cancel|OK|`);
second reply with `verify|1` re-validates and executes: takes World Locks (breaking a Diamond Lock into change when needed), gives items, reduces stock,
world bubble `` `9[<buyer> bought <n> <Item> for <p> World Locks.]`` `` [I assembly], `audio/cash_register.wav`. Per-items price must buy whole multiples.
Owner actions: `stockitem|id` (must own; refused: untradeable/flagged `Can't put that in a vending machine.`, fish `Fish would rot in a vending machine.`, World Lock/Diamond Lock/World Key `No no no.` [I]) moves the whole stack in;
`addstock` adds all owned up to 5000; `pullstock` returns up to backpack capacity (`You picked up <n> <Item>, leaving <m> in the machine.` / `Nothing to remove!` / `You can't carry any of those!`);
`withdraw` pays out as Diamond Locks + World Locks as space allows (`You collected ...`);
price: both checkboxes → `You can't have it both ways.`; 0 disables (world message `<name> disabled the Vending Machine.`); max 20000 (`Well, that's a silly price.`);
per-lock price larger than a stack → `That price is so low, nobody can carry a World Lock worth of items!`; stock too small for price → `You don't have enough in there for anyone to buy at that price!`;
change broadcast `<name> changed the price of `2<Item>`` to `5<p> World Locks each.`` / `` `6<p> per World Lock.`` ``.

### displayblock — `OnWrenchDisplayBlock @ 0066be20`, `HandleDisplayBlockDialog @ 00665f60`, `OnDropItemOnDisplayBlock @ 006658e0` [C]
`set_default_color|`o\nadd_label_with_icon|big|`wDisplay Block``|left|2946|\nadd_spacer|small|\nembed_data|tilex..\nembed_data|tiley..`
+ `add_textbox|The Display Block is empty. Use an item on it to display the item!|left|` or `add_textbox|A[n] <Item> is on display here.|left|`
+ `end_dialog|displayblock|Leave it|Pick it up|` (owner with an item inside) or `end_dialog|displayblock|Okay||`.
Pick up: `There's nothing in there!`, `You don't have room to pick that up!`, success `You removed `5<Item>`` from the Display Block.`
Placing = using an inventory item on the block: area must be locked (`This area must be locked to put your item on display!`), owner only
(`Only the block's owner can place items in it.`), must be empty (`Remove what's in there first!`), refused items: Display Blocks and locks
(`Sorry, no displaying Display Blocks or Locks.`), item 858 (`Don't be a scammer.`), untradeable (`You can't display untradeable items.`), fish
(`If you wanna display a fish, use a fish tank!`), World Key (`No sir.`); 5 s warm-up after placing the block and 5 s after the last trade
(`` `5[`2Wait a few seconds!``]`` ``); takes 1 item, `audio/blorb.wav`.
Display Shelf (`dispshelf`, `OnWrenchDisplayShelf @ 00698e30`, `HandleDisplayShelf @ 006a3910`): four `add_item_picker|replace1..4|`4Display an item``|Select any item to display|` slots, same refusal rules, `end_dialog|dispshelf|Okay||`.

### weatherspcl — `OnWrenchSpecialWeather @ 00698030`, `HandleSpecialWeatherDialog @ 006957c0` [C]
Access: edit access or mod, else nothing. Header + tilex/tiley, then by machine:
- Heatwave 3694: `add_text_input|red|Red|<r>|3|`, `add_text_input|green|Green|<g>|3|`, `add_text_input|blue|Blue|<b>|3|`. Each clamped 0..255; all three < 40 → `You can't make a heatwave that dark (one of the colors must be 40+)!`. Stored `r<<8 | g<<16 | b<<24`.
- Background 5000: `add_textbox|You can scan any Background Block to set it up in your weather machine.|left|`, `add_item_picker|choose|Item: `2<current>``|Select any Background Block|`. Must own the item; item flags `0x500` refused; item type must be a background family (types 0x12, 0x16, 0x17, 0x1c) else `That's not a background!`.
- "Stuff" machine (tile-extra type 0x31): `add_item_picker|choose|Item: `2<current>``|Select any item to display|`, `add_text_input|gravity|Gravity:|<g>|4|` [I max], `add_checkbox|spin|Spin Items|v`, `add_checkbox|invert|Invert Sky Colors|v`. Gravity clamped −500..500; spin = extra flag 1, invert = flag 2.
End `end_dialog|weatherspcl|Cancel|Okay|`; any change broadcasts the tile (and the weather if active [I]).

### storage — `OnRequestStorageBlock @ 006c38e0`, `HandleStorageDialog @ 006c50b0`, `IsValidForStorage @ 006b9810` [C strings, logic skimmed]
Requires a World Lock (`` `5[`2World Lock the world first!``]`` ``) and the world owner (`add_textbox|Only the World Lock owner has access to this box.`, `That's not your box!`).
Lists contents as item buttons, `add_item_picker|itemid|`wDeposit Untradeable Item``|Choose an Untradeable item|` (one storage family takes only untradeables, the other only tradeables:
`You can't store tradeable items there!` / `You can't store Untradeable items there!`), then per item a count dialog
`add_textbox|You have `w<n>`` ...`, `embed_data|itemid|<id>`, `add_text_input|itemcount||<n>|3|`; messages `Stored `w<n> <Item>`` ...`, `Removed `w...`,
`The box is already full!`, `You can't fit any more of those in the box!`, `You don't have room to carry those!`. End `end_dialog|storage|Exit||` / `Cancel||`.

### Other tile/NPC dialogs present in the reference (names + entry points; not reconstructed) [C existence, U details]
`achieve_reply` (Achievement Block etch, owner only), `mannequin_edit`, `dressup_edit`/`dressup_ask` (phone booth outfit), `team_edit`, `game_edit`/`game_inprog` (Game Generator: name 64, teams 2, lives 3, time 6, score 8, min/max team 3, six point inputs 4, nine checkboxes, punch/block hits 2),
`xenonite_edit` (15 force/block power checkboxes), `crystal_edit`, `adventure_edit`/`adventure_door`/`advbegins`/`advdocs`/`random_door`/`tombrob` (adventure pack; adventure_edit = 5 `story<N>` lines of 128 + 5 `button<N>`/`doorid<N>` pairs),
`supermusic` (`text` notes + `volume`), `spotlight` (`add_player_picker|playerNetID|`), `fishtank`, `fishmount`, `portrait`, `artcanvas`, `sewing`, `silkworm`, `solar`, `organ`, `battlecage`/`pettrainer`/`petinstruct`/`petwrench`/`leashsaddle`,
`chal_edit` (Challenge Timer), `challenge`, `bounty`, `locke`, `ticket_booth`, `balloono_matic`, `compactor`, `grinder`, `oven`, `chemsynth`, `autoclave`, `surge`, `dnaget`/`dnaproc`, `stuff4toys`/`prezgob`, `przladder`, `masterpeng`, `tbanner`, `snackfu`, `blaster`, `gvirussign`,
`terraformer_reply` (item that creates a world: `add_text_input|worldname|New World Name||24|`, `end_dialog|terraformer_reply|Cancel|`5Create!``|`), `megaphone` (`words`), `superduperbc` (`line1..3`, 128 each), `render_reply` (world render), `worldreport` (`report_reason`, 32), `worldcategory`, `toprated`, `ranking`, `votwlist`, `gazette`, `surgery`, `punish` (mods), `phonecall`.

## 5. Player wrench menus — `OnRequestPlayerPopUpDialog @ 0062bc70`, `HandlePlayerPopUpItem @ 0062e320` [C]

Opened by `action|wrench\n|netid|N`. Target missing or not fully in the world → bubble `Hmm, that person left.`
Both menus end with `add_spacer|small|\nend_dialog|popup||Continue|` and start with `set_default_color|`o`.

### Self menu (old-protocol content)
```
add_player_info|<formatted name>|<level>|<xp>|<xp needed>|
add_spacer|small|
[add_button|acceptlock|`2Accept Access on <Lock>``|noflags|0|0|]        (pending lock offer still valid)
add_button|goals|`$Goals & Quests``|noflags|0|0|
add_button|bonus|`$Daily Bonuses (<done>/<total>)``|noflags|0|0|        (or add_textbox|Complete 5 Life Goals and reach Level 5 to unlock Daily Bonuses!|left|)
add_button|alist|`$Achievements (<earned>`5/``<total>)``|noflags|0|0|
[add_button|battleoff|`$End Game``|noflags|0|0|]                         (game running and player has world access or is mod)
[embed_data|netID|<own> + add_button|pets|`wBattle Pets!``|noflags|0|0|] (Battle Leash 3552 worn and has pets)
[add_textbox|`wActive effects:``|left| + one line per play mod / item effect]
[add_smalltext|Fires Put Out: N|left|] [add_smalltext|Carnival games won: N|left|] [add_smalltext|Surgeon Skill: N|left|]
add_spacer|small|
add_textbox|`oYou have `w<n>`` backpack slots.``|left|
add_textbox|`oCurrent world: `w<WORLD>`` (`w<x>``, `w<y>``) (`w<n>`` people)````|left|
[add_textbox|`oWorlds owned :<list>``|left|]
add_textbox|`oYou are not yet a `2Supporter`` or `5Super Supporter``.``|left|   (or "You are a `5Supporter`` and have the `wRecycler``." / "...`5Super Supporter`` and have the `wRecycler`` and `w/warp``.")
[add_textbox|`oYou are standing on the note "<note>".``|left|]            (world locked)
add_textbox|`oTotal time played is `w<h.hh>`` hours.  This account was created `w<n>`` days ago.``|left|
```
Buttons: `alist` → achievement list (`end_dialog|alist||Back|`), `goals` → `goalslist`, `bonus` → bonus list,
`acceptlock` → `acceptaccess` dialog, `battleoff` → ends the game with world message `<name> cancelled the game!`, `pets` → `petwrench`.
Returning from `alist`/`goalslist` with Back re-opens the self menu.

### Other-player menu
```
add_label_with_icon|big|`w<name> (`2<level>``)``|left|18|        (level shown as "?" for super-mods / theater)
[add_button|surgery|`$Perform Surgery``|noflags|0|0|]  or  add_textbox|Recovering from surgery...|left|  /  add_textbox|You aren't allowed to do surgery right now.|left|
     (only when the target is within 128 px and stands on item 1256; + add_smalltext|Surgeon Skill: N)
embed_data|netID|<target netID>
add_spacer|small|
add_button|trade|`wTrade``|noflags|0|0|                 (replaced by add_textbox|You can trade with this player when their Pet Battle is done!|left| during a pet battle)
[pet battle button, or add_textbox|(No Battle Leash equipped)|left|]
[mods: add_button|freeze|`1Freeze``|noflags|0|0| , add_button|punish|`1Punish/View``|noflags|0|0|]
[HasPermissionToKick:     add_button|kick|`4Kick``|noflags|0|0| , add_button|pull|`5Pull``|noflags|0|0|]
[HasPermissionToWorldBan: add_button|worldban|`4World Ban``|noflags|0|0|]
[friends enabled and not already a friend: add_button|friend_add|`wAdd as friend``|noflags|0|0|]
```
There is no ignore, mute, report, "view clothes" or "send message" button in this reference version.

Permission rules:
- `GameClient::HasPermissionToKick @ 005196c0`: target is not a mod; actor is mod → yes; otherwise the tile the
  target stands on must not itself be a lock and must be governed by a lock (area lock or world lock) OWNED by the actor, and the target is not that owner. [C/I — body partly read]
- `GameClient::HasPermissionToWorldBan @ 005197a0`: target not mod, and the actor owns the WORLD lock (mods implied). [I — body partly read; message `Can't `4world ban``, is not in a world you control!`]
- Non-mod actor who is frozen: overlay `You're frozen!`, nothing happens.

Button effects (all re-check permission at click time):
- `kick`: world message `<actor> `4kicks`` <target>` [I exact text], target's respawn point is set to the main door and it is killed (`OnDamage`), i.e. respawns at the white door. Failure: `Can't `4kick``, is no longer in a locked area you control!`
- `pull`: actor must stand on a tile governed by a lock they have access to (`You can only pull someone to an area you have lock access to!`; no tile: `You can't pull someone there.`);
  smoke puff at old and new position, target moved to the actor's position (`SendPositionCorrection`), world message `<actor> `5pulls`` <target>` [I], overlay to target `You were pulled by <actor>`, `audio/object_spawn.wav`. Failure: `Can't `5pull``, is no longer in a locked area you control!`
- `worldban`: `audio/repair.wav` to the world, world message `<actor> `4world bans`` <target> from `w<WORLD>``!` [I assembly], ban entry (IP + user id) for **3600 s** of world uptime in the world's own ban list, target is sent to `EXIT` (world select), console to actor `You've banned <target> from `w<WORLD>`` for one hour ...` [I tail]. Failure: `Can't `4world ban``, is no longer in a locked area you control!`
- `freeze` (mods): applies the freeze play mod, world message `<mod> `1freezes`` <target>`. `punish` (mods) → `OnPunishDialog`.
- `friend_add` → §7. `trade` → §6. `surgery` → `SurgeryManager::StartSurgery`. Trophy button → bubble `GIMMEH TROAFY!` (event leftover).

## 6. Trade — `TradeManager` (one per player at `GameClient+0x508`) [C]

State per side: partner pointer (`+0x28`), slot vector of (itemID,count) (`+8..`, **max 4 slots**), `accepted` (`+0x30`),
accept-enable tick (`+0x34`, set to now+2000 at construction and on every offer change), final-confirm flag (`+0x38`), next-operation tick (`+0x3c`).

Sequence:
1. A clicks `trade` in B's wrench menu (`HandlePlayerPopUpItem`). If B is trading with someone else → bubble `That person is busy.`
   Else the server sends ONLY to A: `OnStartTrade(<B display name>, <B netID>)`.
2. A's client opens the trade window and sends `action|trade_started\nnetid|<B>` → `StartTradingWith @ 006007e0`:
   kills A's previous trade; fishing → `Sit still if you wanna fish!`; B gone → overlay `That person left!!`;
   B trading with a third party → `OnForceTradeEnd` to A + overlay `<B> is trading with someone else now!`;
   B already targeting A → `SendFullTradeStatus` both ways (trade is live);
   otherwise console to B: `` `#TRADE ALERT:`` `w<A>`` wants to trade with you!  To start, use the `wWrench`` on that person's wrench icon, or type `w/trade <A>`` `` + `audio/cash_register.wav`. B joins by repeating steps 1–2 toward A.
3. Offer change. `action|trade\nitemID|N` (button) → `OnTradeItem` → amount dialog when stack > 1, else `TradeManager::OnAddItem @ 006010c0`.
   `action|rem_trade\nitemID|N` → `OnRemItem @ 006017c0`.
   - Refused items (`OnTradeItem`): unlimited or untradeable → overlay `You'd be sorry if you lost that!` + `audio/cant_place_tile.wav`; count > owned → log only.
   - World Key 1424: only in a world whose World Lock the player owns (`You can only trade World Keys in a world you own!`), no co-owners
     (`You must remove all co-owners from the World Lock first!`), lock not public (`You must uncheck "Anyone Can Build" before you can sell the world.`),
     no untradeable blocks (`There are Untradeable blocks in the world!`), no uncovered floating items (`There are floating items that are unblocked or in treasure chests!`).
   - Rate limit: 500 ms between add/remove → overlay `Slow down!  Please wait a second between adding and removing items`.
   - A 5th distinct item → overlay `Can't add another item!`. Adding an item already offered replaces its count.
   - Partner console: `` `1TRADE CHANGE: `` <name> added `w<count>`` <Item> `` / `... removed `w<count>`` <Item>` (fish show weight `<n> lb.`).
   - Then `SendFullTradeStatus(reset=true)`: both `accepted` flags cleared, overlay `The deal has changed` + `audio/tile_removed.wav` to both (when someone had accepted, or always for add/remove),
     and the 2 s accept delay restarts on both sides (`ForceDelayOfAcceptButton`).
4. Status packet (to both players, for each side): `OnTradeStatus(<owner netID>, "", "`o<owner name>`o's offer.``", <text>)` where text =
   `add_slot|<itemID>|<count>\n` per slot + `locked|<0/1>\n` + optional `reset_locks|1\n` + `accepted|<0/1>\n` (`GetSlotsAndStatusAsTextToSend @ 005fd140`).
   `locked|1` is sent while the 2 s delay is running (accept button disabled); `action|trade_lock` exists but `OnSetLock @ 005fcd10` is an empty stub in this version.
5. Accept. `action|trade_accept\nstatus|<0/1>` (+ the client's view of the partner's offer as `itemID|count` lines) → `OnSetAccept @ 006028e0`:
   - ignored if nothing changes or both already accepted; within the 2 s delay → resend locked status;
   - the client's echoed partner offer must match the server's (`ValidateExpectedTradeItemsFromText @ 005fc8e0`), else status is re-sent with reset;
   - when this makes BOTH accepted, run the completion checks below; on failure send the message as overlay to both and un-accept; on success `DoDoubleAcceptDialog`.
6. Completion checks (`HasStuffRequiredForTrade @ 005fcd60`, run for both sides at accept, at final confirm, and again inside the final transaction):
   - items still owned in the offered count → `` `4Oop - Items missing from trade!`` ``
   - World Key: `` `4This world doesn't exist!?!`` ``, `` `4Oop - This world isn't locked!`` ``, `` `4Oop - You don't own this world!`` ``, `` `4Oop - World has extra locks on it.  Remove them first!`` ``,
     `` `4Oop - World needs all co-owners removed from World Lock first`` ``, `` `4Oop - Can't trade a world that's set to Public!`` ``,
     `` `4Oop - Can't trade a world with floating items that are unblocked or in treasure chests!`` ``, `` `4Oop - Can't trade a world with Untradeable blocks!`` ``
   - fish: receiver must not already hold that fish type → `` `4Oops - can't trade a fish to someone already holding that fish type!`` ``
   - stack limit: receiver's count + offered count ≤ item max stack → `` `4Oops - <name> needs more backpack space. `` ``
   - free slots: receiver's free backpack slots (+ slots freed by what they give away) must cover the new item types → overlay `<name> needs more backpack room first!`
   - `CanHandleAllItemStacks @ 005fc6d0`: `<name> can't fit another `$<Item>``!` / `<name> can't fit `$<n>`` of `$<Item>``!`
7. Confirmation dialog (`ShowDoubleAcceptDialog @ 006018e0`), sent to both after `OnForceTradeEnd` closes the trade window:
```
set_default_color|`o
add_label_with_icon|big|`wTrade Confirmation``|left|1366|
add_spacer|small|
add_textbox|`4You'll give:``|left|
add_spacer|small|
add_label_with_icon|small|(`w<count>``) <Item>|left|<itemID>|     (per item; or add_textbox|Nothing!``|left|)
add_spacer|small|
add_textbox|`2You'll get:``|left|
add_spacer|small|
<same list for the partner's offer>
add_spacer|small|
[buying a World Key: add_textbox|`4SCAM WARNING: ``You are buying this world, `#<WORLD>``. Don't buy a world just to get its rare items, because scammers can easily place secret doors allowing someone to jump in and `4steal the items back`` after a trade!|left|
   + add_textbox|Also, all ratings will be removed from a world when it is traded. Don't buy a world for its ranking!|left|
   + add_textbox|To be safe, only buy a world for its name and placed blocks, not loose items or high ratings. Consider yourself warned!|left|
   + add_textbox|This world is locked by <Lock item>.|left|]
[selling a World Key: add_textbox|`4WARNING: ``You are about to sell your world `#<WORLD>`` - the world lock ownership will be transferred over to `w<buyer>``.|left|]
[Battle Leash in either offer: matching SCAM WARNING / WARNING textboxes]
add_button|accept|Do The Trade!|noflags|0|0|
add_button|back|Cancel|noflags|0|0|
end_dialog|trade_confirm|||
```
8. `trade_confirm` reply (`HandleTradeAccept @ 00605380`): partner gone → overlay `The other person left the trade!`; partner un-accepted → `The other person changed their mind!`;
   partner now with someone else → `The other person is now trading with someone else!`; checks of step 6 re-run (failure aborts with that message).
   - `accept`, partner has not confirmed yet: set own confirm flag; bubble to partner `` `6[``Trade accepted by other player, waiting for you`6]`` ``, bubble to self `` `6[``Trade accepted, waiting for other player to accept`6]`` ``.
     Exception: if the PARTNER is selling a World Key, the buyer may not confirm first: overlay `` `6[``you must wait for the other player to accept first`6]`` ``, own dialog re-shown, bubble to partner `` `6[``You must accept first because you're selling a World Key`6]`` ``.
   - `accept`, partner already confirmed → `DoFinalTransaction @ 00604fd0`: re-check both sides, `TransferItems` each way, `audio/keypad_hit.wav`, close both windows.
     Failure → `AbortTradeWithMessage("`4Trade Aborted for some reason!``")` or the specific check message.
   - any other button (`back`) → abort for both with `` `6[```4Trade canceled by`w <name>``!```6]`` `` (console + overlay), `OnForceTradeEnd`.
9. `TransferItems @ 006039c0`: removes/gives each stack (unequipping worn items), world key transfers world ownership, then a world-wide console broadcast
   `` `1<A> traded <n> <Item>[, <n> <Item> and <n> <Item>] to <B>.`` `` (`nothing` for an empty side; fish as `[<n> lb. <Fish>]`), `audio/change_clothes.wav`; logged with `[R]`/`[W]` tags for tracked items.
10. Cancellation paths (all send `OnForceTradeEnd` to the affected side, clear slots, stamp "last trade ended" used by the 5 s drop/display cooldown):
    - `action|trade_cancel` or client-reported window close → `KillTrades @ 005fece0`: partner (if mutually linked) gets overlay `<name> has canceled the trade`.
    - disconnect / leaving the world → same via the destructor or `KillTrades`.
    - doing something else: drop or trash → `Canceling trade since `w<name>`` is so busy.`; wrenching a tile → `<name> is too busy to trade.` (`AbortTradeWithMessage @ 005feaa0`: console + overlay to both).
    - `action|trade_started` toward a different player replaces the current trade.

## 7. Friends — `ClientFriend` (at `GameClient+0x638`), `FriendsDB` [C]

Storage: `FriendsDB` MySQL table of directed links (owner, TargetID, Flags); flag 1 = friend, flag 2 = ignore
(`AddFriendLink @ 008a5310`, `RemoveFriendLink @ 008a5a50`, `GetFriends @ 008a5fe0`, `RemoveByID @ 008a6380`). A friendship is two links.
Config: `enable_friends|1`, `max_friends|400`, `warp_to_friend_enabled|1`, `friend_update_interval_ms|10000`.

Add (`OnInitiateFriendRequest @ 0071e5c0`), checks in order:
- target is ignoring me → bubble `` `5[``Sorry, but <name> is totally ignoring you.`5]`` ``
- I am ignoring target → `` `5You can't friend someone you're already ignoring.`` ``
- already friends → `That's already my friend!`
- my friend count ≥ max → `You've got too many friends!  Remove some old ones maybe?`; target's ≥ max → `Hmm, that player has already reached the maximum friends allowed.`
- my device setting disables friends → `Adding friends have been disabled in the personal settings on this device, from the Options menu.`
- if the target's last request was aimed at me → `Add` (below);
- distance > 96 px → `` `5[```4Too far away`` - Stand closer to <name> first!`5]`` ``
- target has friend requests disabled → `That user has chosen to not see friend requests.`
- else remember the request (one pending target per player), bubble `` `5[``Friend request sent to <name>`5]`` ``, console to target
  `` `3FRIEND REQUEST:`` You've received a `wfriend request`` from <name>! To accept, click the `wwrench by his/her name`` and then choose `wAdd as friend``. `` + `audio/tip_start.wav`.
- `Add @ 0071e000`: two DB links, both get console `` `3FRIEND ADDED:`` You're now friends with <name>! `` + `audio/love_in.wav`.

Online notification (`OnEvent @ 00717f30`, driven by the periodic friend update): unless the player disabled notifications (settings bit 0x40000),
console `` `3FRIEND ALERT:`` <name> has `2logged on``. `` + `audio/friend_logon.wav`, and `... has `4logged off``.` + `audio/friend_logoff.wav`.

Friend list (`action|friends` → `ShowFriendMenu @ 0071c7a0`; disabled server-side → `Friends list is disabled right now ...` with `end_dialog|friends|OK||`):
```
set_default_color|`o
add_label_with_icon|big|<online> of <total> `wFriends Online``|left|1366|
add_spacer|small|
add_button|<userID>|`2ONLINE: ``<display name>|0|0|          (one per online friend; with "show all": add_button|<id>|`4OFFLINE: ``<name>|0|0|)
[more than 10 rows: add_button|close|`wClose``|noflags|0|0| inserted]
[no friends: add_textbox|`oYou currently have no friends.  That's just sad.  To make some, click a person's wrench icon, then choose `5Add as friend``.``|left|]
[none online: add_textbox|`oNone of your friends are currently online.``|left|]
add_spacer|small|
[show all: ignore list as add_button|<id>|`4Stop ignoring <name>``|0|0|, or add_textbox|`oYou aren't currently ignoring anyone.``|left|]
add_spacer|small|
[add_button|friend_all|Show offline and ignored too|noflags|0|0|]
add_button|friends_options|Friend Options|noflags|0|0|
add_button||Close|noflags|0|0|
end_dialog|friends|||
```
`friends` reply: `friend_all` → list with offline + ignored; `friends_options` → options; a numeric button = user id → friend page (or remove-ignore page for an ignored id).

Friend page (`ShowEditFriend @ 00719af0`):
`add_label_with_icon|big|`w<name>`` (`2online``|`4offline``)|left|1366|`, `add_spacer|small|`, `embed_data|friendID|<id>`, then one of
`add_textbox|`o<name> is `4offline``.|left|`;
`add_textbox|`o<name> is `2online`` now in the world `5<WORLD>``.|left|` + (`warp_to_friend_enabled`) `add_spacer|small|\nadd_button|goto|Warp to `5<WORLD>``|noflags|0|0|` + `add_button|msg|`5Send message``|noflags|0|0|`;
`... is `2online`` now, but has not made his/her location public to friends.` (+ msg button); hidden mod: `... is `2online`` now, but is undercover.`
then `add_spacer|small|\nadd_button|remove|Remove as friend|noflags|0|0|\nadd_button|back|Back|noflags|0|0|\nend_dialog|friends_edit|||`.

Warp (`WarpToFriend @ 007183f0`): still a friend (`That user is no longer your friend.  People can be cruel.`); friend online; friend's location public
(setting bit 0x20000 = hidden; mods see anyway) else overlay `Some friends don't want to be found.`; warper not cursed (`Cursed people don't get to play with their friends.`);
friend in a world (`Hmm, my friend isn't in a world right now.`); not the same world (`You want to warp to the same world you're in?  That's illogical, captain.`);
then overlay `Moving to friend location (`2<WORLD>``) ...`, `audio/object_spawn.wav`, smoke puff, player frozen, normal world join (so entry rules/bans of the target world apply).

Message (`ShowMessageFriend @ 0071bf50`, `HandleFriendsMessage @ 0071ac30`): `add_label_with_icon|big|`5Message to ``<name>|left|660|`, `add_text_input|text|||80|left|`,
`embed_data|friendID|..`, `add_button|send|`5Send``|noflags|0|0|`, `add_button|back|Back|...`, `end_dialog|friends_message|||`. Send = a `/msg`: sender console
`` `6/msg /<name> <text>`` ``, private message delivery, duct-taped refused (`` `6>> `4Oops:`` You can't `$/msg`` people until the tape comes off your mouth.`` ``), offline → `` `4[```5Uh oh, that user has logged off!`4]`` ``.

Remove (`ShowRemoveFriend @ 0071b7d0` → `ShowFriendRemoved @ 0071f230`): confirmation
`add_label_with_icon|big|`4Remove Friend``|left|1366|`, `add_textbox|`oAre you sure you wish to `4remove`` <name> as a friend?|left|`, `add_button|remove|`4Remove Friend``|noflags|0|0|`,
`embed_data|friendID|..`, `add_button|back|Back|..`, `end_dialog|friends_remove|||` → both links deleted, result page `add_label_with_icon|big|`4Friend removed``|left|1366|`,
`add_textbox|`oOk, you are no longer friends with <name>.|left|`, `add_button|back|OK|`, `end_dialog|friends_remove_finish|||`; the other player (if online on any server) gets console
`` `3FRIEND ALERT:`` <name> has removed you as a friend. `` and a friend-cache refresh. Ignore removal uses the same dialogs with `Remove ignore` / `Ok, you will now be able to see chat from <name>.`

Options (`ShowFriendOptions @ 0071d770`, `HandleFriendsOptions @ 0071d4e0`): `add_label_with_icon|big|`wFriend Options``|left|1366|`,
`add_checkbox|checkbox_public|Show location to friends|v`, `add_checkbox|checkbox_notifications|Show friend notifications|v`, `add_button|back|OK|noflags|0|0|`, `end_dialog|friends_options|||`.
Stored as inverted settings bits 0x20000 / 0x40000 in the account settings.

Ignore: `IgnorePerson @ 0071df70` (from `/ignore`, not from the wrench menu) adds a flag-2 link and clears a pending friend request toward that id. [C]

## 8. NotesDB, Telephone, PhoneCall (summary)

- `NotesDB` (`AddNote @ 00877da0`, `PrintNotesForID @ 0087a1e0`, `SearchNotes @ 0087aaa0`, `UndoNote @ 0087c3b0`): moderator notes about accounts
  (UserID, PlacerID, NoteTime, Note) in MySQL, shown in the mod `punish` dialog and by mod commands. Not player-facing; no dialog of its own. [C]
- `Telephone` (item 3898, wrench → `ClientDialog::OnUseTelephone @ 006960a0`; needs reach: `The phone cord doesn't reach that far!`) builds dialog `phonecall`:
  `Dial a number to call somebody in Growtopia. Phone numbers have 5 digits. Most numbers are not in service!`, `add_text_input|dial|Phone #||5|`, `end_dialog|phonecall|Hang Up|Dial|`.
  `Telephone::Telephone @ 006f0b50` registers numbered `PhoneCall` scripts (text + `AddChoice` menu entries): Operator, GrowTech Pharma, Crazy Jim (daily quest, goals, epic quests, soul quests),
  Growtopizza, Sales-Man (surgery / wolfworld / zombie / cooking shops paid in event currencies, `HandleSalesmanBuy @ 006ec360`), joke numbers. Unknown number:
  `The number you have tried to reach is disconnected. Please check yourself before you wreck yourself.` Pages end `end_dialog|phonecall|Hang Up||`. [C strings; menu tree not reconstructed]

## 9. Comparison with `server/src/`

Our files read: `session.hpp`, `modern_social.hpp`, `modern_special.hpp`, `modern_trade.hpp`, `commands.hpp`, `gameplay.hpp` (`/drop`, `/trash`).

| dialog / feature | reference | our server | gap |
|---|---|---|---|
| Dialog plumbing (`OnDialogRequest`, `dialog_return`, tile re-check) | generic, per-dialog `tilex/tiley` re-validation | implemented; door/sign use a session `edit_door` + revision instead of trusting tilex/tiley | fine (ours is stricter) |
| `drop_item` | named script with item icon, owned count default, random scam warning; rules 1–10 | **partial**: "Synthetic drop" script, default count 1, routed to `/drop` (amount 1..200, position check, object cap) | wrong script/strings; no untradeable/World Key refusal, no fish rule, no "face open space"/20-stack/white-door rules, no trade abort, no 5 s post-trade cooldown, no unequip-on-last-item check verified |
| `trash_item` / `trash_item2` | trash dialog with owned count; second confirmation for untradeables and Diamond Locks; `<n> <Item> trashed.` + sfx | **partial**: synthetic script via `/trash` | no `trash_item2`, no item name/count text, no console/sfx, fist/wrench message differs, no recycle (out of scope unless supporters exist) |
| `trade_item` amount dialog | `Trade how many?`, default owned count, shown only for stacks > 1 | **partial**: `Offer item #id` + `Amount` input | strings/icon differ; fish whole-stack rule missing |
| Item info (`action|info`) | `About <Item>` dialog with property lines | missing (not found in the files read) | whole dialog |
| `growid_apply` | name/password/verify/email, 3..12 limits, 13 validation messages, `GrowID GET!` result dialog | **partial**: own dialog `growid_create` (name 3..18, password ≤ 64, no email), console messages | dialog name, fields, limits, error text shown in-dialog, result dialog, sfx all differ |
| GrowID nag dialog | `Warning!` + `Get a GrowID` button | missing | whole dialog |
| `name_change`, `world_swap` | Birth Certificate / Change of Address | missing | whole feature |
| `sign_edit` | `What would you like to write on this sign?`, 128, swear filter, muted check | **partial**: bare `add_text_input|sign_text|Text|..|128|`, no header | header/strings; muted/filters; path-marker and challenge-flag ID variants (uppercase, < 12) missing |
| `door_edit` | fields `door_target` 24, `door_name` (<64), `door_id` (<12), `checkbox_locked` only in locked areas; easy-ID warning; password doors | **partial**: fields named `label`/`destination`/`door_id`/`public`, different limits (32/49/24), duplicate-ID rejection (not in reference) | field names and limits differ from the reference script; no password door, no easy-to-guess warning, no muted check, checkbox shown even when unlocked |
| `password_reply` | password prompt on entering a password door | missing | whole dialog |
| `gateway_edit`, `switcheroo_edit`, `race_edit` | public / playmod / death checkboxes | missing | whole dialogs |
| `boombox_edit` | `Usable by public` + `Silenced` | **partial**: one hard-coded fixture tile (53,24) | not generic per tile; strings differ |
| `lock_edit` (owner) | access list checkboxes, player picker with accept step, public, ignore-air, re-apply, world-lock music/BPM, royal options, category, World Key | **partial**: public checkbox + player picker that grants access immediately; text count of extra players | no per-user removal checkboxes, no offer/accept flow, no max 26, no ignore-air/re-apply, no BPM/music flags, no category, no `getKey`, no world broadcast on public toggle, hard-coded title "My First World Lock" |
| `lock_edit` (access holder) | `Remove My Access` dialog | missing (non-owner gets "Only the owner can change this lock.") | whole branch |
| `acceptaccess` / `unaccess` | accept pending lock offer from self menu; `/unaccess` | missing | whole feature |
| `vip_edit` | VIP entrance list | missing | whole dialog |
| `mailbox_edit` | 20 letters, 3 per visitor, 3..200 chars | missing (mailbox tile extra is written empty only) | whole dialog + storage |
| `bulletin_edit` / `remove_bulletin` | posts, owner options, per-post delete | missing | whole dialog + storage |
| `donation_box_edit` / `give_item` | 20 gifts, 3 per visitor, min rarity, note | missing (extra written empty) | whole dialog + storage |
| `vending` | stock/price/buy with two-step confirmation | missing (extra written empty) | whole feature |
| `displayblock` / `dispshelf` | show / pick up, item placement rules | missing (extra written empty) | whole feature |
| `weatherspcl` | heatwave RGB, background picker, stuff machine | missing (`/weather` command only) | whole dialog |
| `storage`, `camera_edit`, `achieve_reply`, mannequin, game generator, xenonite, adventure pack, pets, event machines, `phonecall` | present (§4 tail, §8) | missing (only a fixture `adventure_door` with fixed buttons) | low priority side systems |
| Self wrench menu | `add_player_info` + goals / bonus / achievements / accept access + stats text | **partial**: 5.63-style `add_popup_name|WrenchMenu` with custom buttons; only `seed_diary_customization` does anything | buttons are inert; no stats lines, no `acceptlock`; content must come from a 5.63 capture, not from this old script |
| Other-player wrench menu | trade, kick, pull, world ban, friend add (+ mod freeze/punish, surgery, pets) | **partial**: trade, send message, friend add, view clothes, ignore, report | **kick / pull / world ban missing** with their lock-ownership permission rules; level not shown; (send message / clothes / ignore / report are not in this reference version — verify against 5.63) |
| Trade start | `OnStartTrade` to the clicker → `trade_started` → `TRADE ALERT` console to partner; live once both target each other | **partial**: both must click Trade within 30 s, then `OnStartTrade` to both | sequence and strings differ; no `/trade`; no "busy" / "trading with someone else" handling |
| Trade offer changes | 4 slots, 500 ms rate limit, `TRADE CHANGE` console lines, 2 s accept delay (`locked|1`), `The deal has changed` + sfx | **partial**: 4 slots, `The deal has changed`, `reset_locks` | no rate limit, no accept delay, no `TRADE CHANGE` console, no sfx; untradeable/unlimited items not refused (only ids 18/32); no World Key rules; no fish rules |
| Trade accept / completion checks | echoed-offer validation; missing items, stack limit, free slots, fish duplicate, World Key world checks with specific messages | **partial**: echoed-offer validation; atomic remove/add with one generic failure message | specific failure messages and pre-confirm checks missing; failure cancels instead of un-accepting |
| `trade_confirm` | icon lists `You'll give` / `You'll get`, scam warnings, `Do The Trade!` / `Cancel`, waiting bubbles | **partial**: one-line text summary with item numbers, own revision field | script/strings differ; no waiting bubbles; cancel text differs; World Key ordering rule missing |
| Trade completion broadcast | world console `<A> traded ... to <B>.` + sfx | missing (`Trade complete.` to the two players) | broadcast + sfx |
| Trade cancellation | on drop, trash, tile wrench, leave, new trade; named messages | **partial**: `trade_cancel`, partner left | no abort on drop/trash/wrench; messages differ; no 5 s post-trade drop cooldown |
| Friends: add | mutual request, distance ≤ 96 px, max 400, ignore checks, persisted | **partial**: instant one-sided add into a per-session set keyed by net id | no request/accept, no persistence, no limits, no messages to the other player |
| Friends: list / page / remove / options | `friends`, `friends_edit`, `friends_remove`, `friends_remove_finish`, `friends_options`, `friends_message` | **partial**: `socialportal` stub listing online session friends as text | no online/offline rows, no warp, no remove, no options, no message dialog |
| Friends: online / offline alerts | `FRIEND ALERT` console + sfx | missing | whole feature |
| Friends: warp to friend | rules in §7 | missing | whole feature |
| Ignore | `/ignore` + list in friends dialog, persisted (flag 2) | **partial**: wrench button toggles a session set; used by `/msg` | not persisted; no list/remove UI; chat filtering scope not verified |
| NotesDB / punish dialog | mod tooling | missing | out of gameplay scope |

## 10. Open questions

- All strings and scripts here are from the old server. 5.63 scripts (e.g. `add_popup_name|WrenchMenu`, custom buttons) differ; keep rules and limits, re-take wording/layout from 5.63 captures.
- Not recovered: exact kick / pull / world-ban broadcast sentences (fragments ` `4world bans`` `, `You've banned ` confirmed), the "name taken" GrowID sentence tail, the full easy-door-ID list, customer vending field label, default donation-box minimum rarity.
- `HasPermissionToKick` / `HasPermissionToWorldBan` bodies were read only as skeletons; confirm the exact lock-ownership test before relying on edge cases (target standing on the lock tile, public locks).
- Handlers for `acceptaccess`, `unaccess`, `storage`, `camera_edit` and the side-system dialogs were classified from strings and call structure, not read line by line.
