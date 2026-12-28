# 5.43 audit: tile interactions, inventory, dialogs, trade, prompts, world HUD

Scope: static, read-only comparison of the Rust client (`client/src`, HEAD `f5dc72f`) against the
decompiled Windows x64 **5.43** client (`references/growtopia-5.43-usable`, real PDB names).
Target is 5.63; every 5.43 difference below is a *candidate* that may be a 5.43→5.63 version change.
No game, server, Ghidra or debugger was run. Addresses are 5.43 static addresses.

## 1. Summary

56 table rows: **Match 15 / Partial 22 / Mismatch 7 / Missing in Rust 5 / Rust-only 3**; 4 more rows were only surveyed ("Not compared (in depth)").
These are the main findings:
1. The 5.43 command dispatcher `GenericDialogMenuAddScrollContent` (140d8c1d0, 26 426 bytes) **was not
   decompiled**. It is listed in `MISSING.tsv`. The original command table therefore cannot be
   enumerated from this reference. The 5.43 `Add*` builder family (≈60 functions) is the best proxy.
2. Rust (modern profile) **refuses the whole dialog** for about 30 commands it knows from its 5.63 list but
   does not build, including `add_label_with_icon_button`, `add_button_with_icon`, `add_checkicon`,
   `add_text_box_input`, `add_searchable_item_list`, `add_achieve_button`, `add_friend_image_label_button`,
   `add_label_with_counter` and `add_clock`. 5.43 has a builder for each of these.
3. The layout constants match 5.43 at 1024×768. Label sizes 59.08/38.4 = 768/13 and 768/20. Button text
   = 768/15.6. The input minimum is 1.3·line, and the 712 px visible height = 768 − 2·28. The exception is
   `add_smalltext`: 5.43 `AddTextBoxSmall` uses 27 lines/screen (28.4 px), while Rust uses the 38.4 px textbox.
4. The inventory sort priority is **bit-identical** to 5.43 `ItemInfo::GetInventorySortPriority`. `AddItem`
   also matches, including the 477-stack cap, the currency skip and the max-0 rule. The quick-slot logic does
   not match: 5.43 has type exclusions, a FIFO shift, slot-clearing on removal and a blank-slot fill.
5. Punch and build range are `(mod+2)*32`, which matches. The ray-item and bypass rules match. The touch
   preconditions differ: 5.43 has about a dozen gates and alternative routes that Rust lacks (dialog open,
   punch reload, a fist tap on the door underfoot, water-bucket placement on an occupied tile, the no-item
   fallback to wrench or fist, supermod bypass and others).
6. Trade: Rust has no `trade_lock` sender, the "Check Prices" button does nothing (no
   `trade_check_price`), and Rust parses `locked`/`accepted`/`reset_locks` more strictly than 5.43.

## 2. Comparison table

Paths: Rust relative to `client/src/`; 5.43 relative to `references/growtopia-5.43-usable/code/game/`.

| Rust item (file:line) | 5.43 counterpart (name, address, c file:line) | Status | What differs (concrete) | Priority |
|---|---|---|---|---|
| `dialog.rs:103` `modern_min_fields` (5.63 vocabulary, 60 commands) | `GenericDialogMenuAddScrollContent` 140d8c1d0, **not decompiled** (MISSING.tsv); builders `Add*` in `GUI/GenericDialogMenu.c:1864-28850` | Partial | The command→builder table cannot be checked against 5.43. Every Rust command has a plausible 5.43 builder. 5.43 also has builders with no Rust command: `AddPuzzleCaptcha` 140d842c0 (:24069), `AddOverlay` 140d80b80 (:21669), `AddLabelButton` 140d7b490 (:17546), `AddInnerLabelButton` 140d791f0 (:15800), `AddLabelButtonList_itemID_transID` 140d7ef90 (:20187). These may have been removed in 5.63 or reached through other commands | Med |
| `dialog.rs:294-306` modern unknown/short records go to `ignored` | (dispatcher missing) | Match (inferred) | Rust skips unknown commands, as the native code does according to Rust's own 5.63 provenance. 5.43 cannot confirm this | Low |
| `dialog.rs:565-567` the catch-all `command =>` returns `Err` → `session.rs:1643-1654` drops the **whole** dialog | 5.43 builds each of these: `AddButtonIcon` 140d6a110 (:3820), `AddLabelButtonList` 140d7c240 (:18201), `AddCustomTextBox` 140d6f7a0 (:8161), `AddTextBoxInput` 140d86ba0 (:26194), `AddSearchableItemList` 140d85a40 (:25293), `AddRatingItem` 140d84b40 (:24533), `AddFishInfo` 140d72db0 (:11001), `AddIapButton` 140d75270 (:12683), `AddFriendImageLabelButton` 140d73da0 (:11678), `AddLabelWithCounter` 140d80550 (:21310), `AddTextClock` 140d87450 (:26646), `AddSmallFontButton` 140d85f90 (:25545), `AddInnerImageLabelButton` 140d787f0 (:15313), `AddPlayerInfoSmall` 140d81f20 (:22504), `AddADWatchButton` 140d67b10 (:1864), `AddItemPickerWithConfirmation` 140d7a260 (:16645), `AddSeedColourIcons` 140d85d40 (:25459), `AddAchieve` 140d67f20/140d68ac0 | Mismatch | Any server dialog that contains one of these ~30 commands is not shown at all. Rust shows "Dialog not implemented" instead. The native client renders every other row. The test `dialog_modern_tests.rs:113-134` enforces this refusal on purpose | **High** |
| `dialog.rs:565` legacy profile: an unknown command is an error | (dispatcher missing) | Mismatch | The 2.994 profile is stricter than any native client. This is low priority because 5.63 is the target | Low |
| `dialog.rs:257,289,336,365,434` 64 KiB / 256 records / 32 inputs / 4096 max length / 32 checkboxes | none | Rust-only | These limits are hardening policy. Native has no such caps in the builders that were viewed | Low |
| `dialog.rs:308` `set_default_color` prefixes each text with ``color…`` `` | (dispatcher missing); `StringToFont` 140d9dab0 (:39469), `StringToAlignment` 140d9da60 (:39449) | Partial | The colour handling cannot be verified against the missing dispatcher | Low |
| `dialog.rs:309-327` `add_label`/`add_label_with_icon` (size, text, align, icon) | `AddLabel` 140d7a430 (`GUI/GenericDialogMenu.c:16736`), source line 1845 | Partial | 5.43 `AddLabel` has extra params (int ×2, an output name) and icon scaling (`GetIconSize` 140d96ac0 :33529: small font at 13 lines ×1.5, aspect-fit). Rust parses the icon ID but its layout ignores the icon size | Med |
| `dialog_view.rs:483-486` label heights 59.076923 / 38.4 | `AddLabel` :17073-17079 → `GetFontAndScaleToFitThisLinesPerScreenY(…,13.0)` for big, `20.0` for small | Match | 768/13 = 59.077 and 768/20 = 38.4. Rust hard-codes the values at 768 px instead of deriving them from screen height | Low |
| `dialog_view.rs:487-490,524-526` textbox: 38.4 line, +5 after | `AddTextBox` 140d866f0 (:25940), line 2817: `y+5`, 20 lines/screen, x+10 | Match | Wrap width: Rust uses body−17, native uses `param_3.x − (x+10)`. This is close but not proven equal | Low |
| `dialog.rs:392-400` `add_smalltext`/`_forced` → `Record::Textbox` (38.4 px) | `AddTextBoxSmall` 140d86ff0 (:26409), line 2857: **27.0** lines/screen | Mismatch | Small text is drawn 35% too large (38.4 vs 28.44 px at 768), so rows are too tall and wrap differently. `add_smalltext_forced_alpha` (:402) is affected the same way. 5.43 `AddEmoticonText(WithAlpha)` 140d70cb0/140d71300 is a likely builder; this is unconfirmed | Med |
| `dialog_view.rs:477-481,655-669` button: scale 0.61538, line 49.23, text at cursor+(20,5), border (10,6) | `AddButton` 140d69690 (:3248): `y+5`, `EnforceMinimumFontLineToScreenRatio(FONT_LARGE,1,15.6)` (`GetButtonTextScale` 140d96a90 :33507), text x+20, `AddBMPRectAroundEntity(…,0xccb887ff,…,10.0)` | Match | 768/15.6 = 49.23. Border colour 0xccb887ff = Rust `[135,184,204,255]` in ABGR order | Low |
| `dialog.rs:332-356`, `dialog_view.rs:493-497` text input: label wrap 0.5·width, height max(…, 49.92) | `AddTextInput` 140d87940 (:26912): 20 lines/screen, y+5, x+10, height `max(30, line·1.3)`, `gui_box_white.rttex` border | Match (at 768) | 38.4·1.3 = 49.92. Rust uses the constant as its minimum, so at other resolutions the 30-px floor is not reproduced | Low |
| `dialog.rs:364-377`, `dialog_view.rs:499-508` checkbox: big font ×0.48, +5 before and after | `AddCheckbox` 140d6c070 (:5187): y+5, `CreateCheckbox(…,FONT_SMALL,1.0,…)`, then y += h+5 | Partial | Native uses FONT_SMALL at scale 1.0. Rust uses the big font ×0.48. Glyph metrics differ unless the two are proven equivalent | Med |
| `dialog_view.rs:469-476` spacer = line height of big/normal font | `AddSpacer` 140d866a0 (:25925): `y += RTFont::GetLineHeight(font, 1.0)` | Match | Which font the dispatcher passes for small/big is not visible (dispatcher missing) | Low |
| `dialog_view.rs:417-434` body width fixed per dialog (778.2 / 688 / 880 / 557.3) | `GenericDialogMenuCreate` 140d92910 (:30454 ff., :30604-30612): max area X = screenX − 2·max(0.05·screenX, iPadMapX(28)); the panel then fits its content (:30980-31080) | Partial | Native sizes the panel to its content within that maximum. Rust uses widths fitted from captures, keyed on the dialog name | Med |
| `dialog_view.rs:535,589-595` visible 690 (+22 frame) | same, :30612: Y = screenY − 2·iPadMapX(28) = 712 at 768 | Match | Panel overlay colour 0x9f7d27d2 = Rust `[39,125,159,210]` | Low |
| `dialog_view.rs:555` scale `min(w/1024, h/768)` | `GetFontAndScaleToFitThisLinesPerScreenY` (screen-Y based) | Partial | Equivalent when width ≥ 4/3·height. Rust shrinks on narrow windows, where native does not | Low |
| `dialog_view.rs:539-543` 0.16 s entry slide | none found | Rust-only | Rust's own comment calls this a "local presentation choice" | Low |
| `dialog.rs:737-772` `response_with_button`: `action|dialog_return\ndialog_name|…\n` + embed + `buttonClicked|…\n\n` + inputs/checkboxes in record order; `|`→`[` in values | `SendGenericDialogResultsToServer` 140d9a2a0 (:36290-38146): same header (:36491); `embed_data` (:36517); also `multi_input_string` (:36577), `<CR>`↔`\n` conversion (:36697-36710), `captcha_answer`/`|CaptchaID|` (:36819,:37098), `input_string|` (:37369), `input_checkbox|` (:37524), `rating_item|` (:37592), `input_checkicon|` (:37689) | Partial | Rust has no multi-line text, captcha, rating or checkicon values. Newline→`<CR>` encoding is not reproduced. The `input_string|`/`input_checkbox|` prefixes may be entity-name prefixes rather than wire text; this is unconfirmed. Rust's `|`→`[` substitution has no 5.43 counterpart in the viewed code | Med |
| `dialog.rs:721-727` `picker_response`: appends `field|id` **after** inputs | `ItemPickOnPlayerClicked` 140dce820 (`GUI/ItemPickMenu.c:1264`) → `GenericDialogAddDataToSend(dialog, var+"|"+id)` 140d8be80 (:30256), which appends to the `embed_data` var (:30317) → `OnGenericDialogPlayerChosen` 140d997c0 | Mismatch (order) | In 5.43 the picked item goes into embed_data, which is sent right after `dialog_name`, before buttonClicked and inputs. Rust sends it last. Rust has no `OnItemPicker_Cancelled` path (`ItemPickMenu.c:1240`) | Med |
| `dialog.rs:538-540` an `add_button` name containing `_button_`/`_url_` → `Err` | `GenericDialogMenuOnSelect` 140d93ba0 (:31220): `_button_claimbutton` (:31459), `_button_resetclaim` (:31518), generic `_button_` (:32351), `url`/`urlPrompt` (:32396-32421), `SearchableListEntity`/`searchableItemListButton_` (:32440), `params`/`|params_` (:32470-32495) | Mismatch | These buttons have defined native behaviour. Rust drops the whole dialog | Med |
| `dialog.rs:171-180,546-564` 8 special end-dialog names refused | `GenericDialogMenuOnSelect` cancel path :33087-33150 (give_ring, check_ring, mpsuperhero, crime_edit, prezgob, surgery) and OK path :33210-33305 (+dialog_growpedia, login_page_rules_ui, `user_accepted_rules`); also `survey` (:33009), `gazette_` (:32965), `worldreport` (:33711), `reportthisplayer` (:33957), `megaphone` (:30081), `pve_respawn` (:34688), `purchaseconfirmation` (:1579) | Partial | The set matches 5.43's, but Rust refuses these dialogs instead of reconstructing them. 5.43 has more name-specific branches (survey, gazette, world/player report, megaphone, PvE), which Rust handles as plain dialogs or does not handle at all | Med |
| `dialog.rs:595-597` cancel reply only for `gazette`/`popup` | `GenericDialogMenuOnSelect` `button_cancel` (:31428) → `buttonClicked|button_cancel` (:33133) | Partial | Native sends a cancel return in more cases than these two names | Med |
| `dialog.rs:378` `add_quick_exit` flag | `AddQuickExit` 140d84640 (:24241); `button_quick_exit` handling (:31561) | Partial | Rust only records the flag. Native builds a close button whose click goes through `OnSelect` | Low |
| `runtime.rs:1138-1183` link commands: `STORE_TAB`, `STORE_ITEM door_pack`, `URL` | `GenericDialogMenuOnSelect`: `OPENWORLD` (:32539), `OPENSTORE` → `action|storenavigate\nitem|…\nselection|` (:32560-32641), `OPENSURVEY` (:32701), `OPENCOMMUNITY` → `action|communitytabs\ntype|…\ncategory|/selection|` (:32706-32868), url prompt "`wLaunch"/"`wCancel" (:32936-32945) | Partial | OPENWORLD, OPENSTORE, OPENSURVEY and OPENCOMMUNITY fall through to "not recovered yet" in Rust, although the parser keeps `OPENWORLD` (`dialog_modern_tests.rs:110`) | Med |
| `dialog.rs:528-534` `add_item_picker` button | `AddItemPicker` 140d79c20/140d7a180 (:16325/:16598), `CreateItemPickMenu` 140dccf40 (`ItemPickMenu.c:2`) | Partial | Rust uses no `simple_item_picker_`/`confirm_item_picker_`/`item_picker_` name prefixes (`GenericDialogMenu.c:31711,31931,32116`). The confirmation variant (`ItemPickWithConfirmOnPlayerClicked` 140dced90) is missing | Med |
| `dialog.rs:433-447` `add_player_picker` as an optional text input (max 10) | `AddPlayerPicker` 140d83060 (:23229); `player_picker_` prefix (:31606); `PlayerPickMenu.c` | Partial | Native opens a player-pick menu. Rust has a placeholder "Select a player" overlay (`dialog_view.rs:556-585`) with no list | Med |
| `inventory.rs:295-367` `sort_priority` | `ItemInfo::GetInventorySortPriority` 140c933a0 (`Server/ItemInfoManager.c:7179`) | Match | Checked against the enum values in `types.h:15008-15130`. The 17000/16000/7000/2000/11000/10000/12000/18000 sets, 18999 (id 0x263 or CRYSTAL), PETFISH 37000, ROOT_CUTTING 0x1f7e8, CLOTHES 0x23a50, +rarity, id 0x18c0 → 2000, and the Superpower/Cosmic Power formulas are all identical | Low |
| `inventory.rs:267-275` comparator: priority, then `item.name` | `InventoryItem::operator<` 140cb7d50 (`Server/PlayerItems.c:228`) | Match | 5.43 compares `m_displayName` (`std::string <`). Rust uses `item.name`; these are the same only if display name = items.dat name. 5.43 returns false when either item is unknown | Low |
| `inventory.rs:215-239` `add` | `PlayerItems::AddItem` 140cb7f60 (`Server/PlayerItems.c:356`) | Match | Currency skip; new stack pushed to the back; cap `size < 0x1dd` (477); `max==0 && add==1 → 1`; clamp to max. Native also fires `OnAddNewItem` and sets dirty | Low |
| `inventory.rs:241-255` `remove` | `PlayerItems::RemoveItem` 140cba9a0 (`Server/PlayerItems.c:2769`) | Partial | When a stack reaches 0, native clears every `m_quickSlots[0..3]` that holds the item. Rust only resets `selected` to 18, so `world_hud.rs` `quick` keeps the removed ID | Med |
| `world_hud.rs:304-314` `Hud::selected` (quick slots) | `PlayerItems::UpdateQuickSlotsWithUsedItem` 140cbb4f0 (`Server/PlayerItems.c:3430`) | Mismatch | Native excludes NONE, currencies, PROFILE, ROYAL_WINTER_SEAL, CLOTHES, ARTIFACT, BEGINNER_GROWPEDIA, COMPONENT, COMMAND, ROOT_CUTTING and PETFISH. Fist, wrench and weapon icon (0x25a6) go to slot 0, which is forced to fist during FTUE. When slots 1-3 are full, native shifts 1←2←3 and puts the new item in 3 (FIFO). Rust overwrites slot 3 and has none of the exclusions | **High** |
| `world_hud.rs:79` default `quick = [18, -, -, -]` | `PlayerItems::FillBlankQuickToolSlotsWithStuff` 140cb8bb0 (:1042), `SetDefaultQuickTools` 140cbb010, `RemoveAnyIllegalQuickTools` 140cba800 | Missing in Rust | Native fills empty slots from the inventory list with non-clothes, non-artifact items whose type > WRENCH (not PROFILE) | Med |
| `world_hud.rs` slot 0 shared by 18/32 (test `:1182`) | `PlayerItems::ToggleFistOrWrench` 140cbb410 (:3367), `OnToggleFistOrWrench` 140dc0e00 (`GUI/InventoryMenu.c:4677`) | Partial | Native toggles 0x12 ↔ 0x20, or 0x12 ↔ 0x25a6 when the flag is set. Rust has no weapon-icon variant | Low |
| `inventory.rs:98-152` snapshot read + sort | `PlayerItems::Serialize` 140cbaaf0 (:2843) | Not compared in depth | The wire format was taken from captures, so it was not re-derived here | Low |
| `inventory.rs:79-95` favourite request (1000 ms gate) | `HandleItemFavouriteAction` 140dbcf70 (`GUI/InventoryMenu.c:1573`), `PlayerItems::IsFavouriteBeingHandled` 140cb9310, `OnSendFavRequestToServer` 140cb9610 | Not compared in depth | Listed so it is not forgotten | Low |
| `network/diagnostics.rs:60-91` punch/build range `(mod+2)*32` | `GameLogicComponent::GetPunchRange` 140bb1330 (`Component/GameLogicComponent.c:3741`), `GetBuildRange` 140bb0e60 (:3574) | Match | The fist (id 0x12) uses the punch range and everything else the build range, as at `Component/LevelTouchComponent.c:321-343` | Low |
| — | `GameLogicComponent::GetArchitectRange` 140bb0d60 (:3530) `(buildMod+8)*32` | Missing in Rust | No architect range. Its callers were not traced | Low |
| `interaction.rs:65-73` `consumable_reach` (0x12ec..0x12f0 +32, or +96 with clothing[5]==0x12e8; 0xe78/0x10bc/0x18b6 bypass) | `LevelTouchComponent::HandleTouchAtWorldCoordinates` 140bdcab0 (`Component/LevelTouchComponent.c:325-371`) | Match | Native applies the ray rule to any active item with that ID; Rust applies it only to action-8 items (the same items in practice). Native also bypasses range when `m_bIsSuperMod` (:364) | Low |
| `network/session.rs:2099-2105` rectangle-overlap reach test | same, :347-363: `AddTilesInWorldRect` on the expanded collision rect, then tile membership | Partial | The edge handling of `AddTilesInWorldRect` (inclusive/exclusive) was not verified. Rust returns an error message, while native sets `g_bIsTouchingTooFarAway` | Med |
| `network/session.rs:2044-2060` preconditions (world loaded, inventory ready, 200 ms clock, frozen/dead) | `HandleTouchAtWorldCoordinates` :163-290 | Partial | Native returns early when: there is no local player, a pet battle is running (`m_petBattleID`), `DialogIsOpened`, clothing[4]==0x10a4, `!CanPunchOrBuildNow` (140a29310, `AvatarRenderData.c:7956`: punch reload, power-up, avatar action states 7/10), `m_freezeState`, or flags bit 11. Native also skips a repeat touch on the same tile for non-fist items (`m_lastTileIndexTouched`). Rust has none of these except frozen | **High** |
| `network/session.rs:2053,2058-2060` "Select an item" error when quantity 0 | same, :290-300 | Mismatch | With no active item (0), native uses the wrench (0x20) if `Tile::IsEditable`, otherwise the fist if it is owned | Med |
| — (fist on tile) | same, :252-268, :304-313 | Missing in Rust | Native fist branches: tapping the door you stand on calls `NetAvatar::OnUseDoor` 140b827a0 (except SUNGATE). Tiles 0x1268 with adventure item 0x6a4, and 0x1f1a with 0x1f18, call `RequestTileActivate`. `PUNCH_TYPE_MUSIC` calls `OnPunchStart` only. `UsedDungeonPunch` returns early. `ClientNPCList::HandlePlayerPunch`. Item 0xc54 is refused on an empty background. Fish ports play `audio/cant_place_tile.wav` | Med |
| `network/session.rs:2107-2129` foreground/background occupied → hand animation only | same, :421 ff.: placement proceeds when the tile is empty **or the item is 0x336 (822, Water Bucket)** | Partial | Native lets the Water Bucket target an occupied tile. Rust instead keeps a "fixture hypothesis" in `interaction.rs:136-141` on receipt | Med |
| `network/session.rs:2079-2088` placeable allow-list; others refused locally | same → `GameLogicComponent::RequestTileChange` (:881) for general items; seed/sucker via `IsSeedOrSuckerPlantingSeed`; COMPONENT/PETFISH/ROOT_CUTTING target rules (:200-216: tile IDs 0x76e, 0xb82, 0x101c, 0x1652, 0x10a8, 0x11e6, OVEN) | Rust-only (refusal) | Rust blocks items it has not classified. Native sends the request and the server decides | Med |
| `network/session.rs:2151,2168` throttles 333 ms consumable, 80 ms anim, 200 ms edit | `LevelTouchComponent::CanUseItemAgain` 140bdca70 (`+0x14d`), `CanSendAnimPacketAgain` 140bdca30 (`+0x50`), `CanPunchOrBuildNow` (`m_punchReload`) | Partial | 333/80 match. The 200 ms edit reload is fixed in Rust; native reads the avatar's `m_punchReload` (it varies by item or effect) | Med |
| `network/session.rs:2144-2147` packet: type 3, flag 0x10 when the tile is left of centre | `GameLogicComponent::RequestTileChange` (not opened) | Not compared | Wire format already established from captures | Low |
| `network/trade.rs:204-216` `mod_trade` / `rem_trade` | `TradeMenu::OnOwnTradeBoxClicked` 140e13c70 (`GUI/TradeMenu.c:2018`): `action|mod_trade\nitemID|` / `action|rem_trade\nitemID|`; "Select one of your items first!" | Match | The Rust command path (`/offer`) differs from the native one (click a box with the selected item); the wire text is the same | Low |
| `network/trade.rs:217-228` accept + `item|id|count` for the partner's first 4 | `OnTradeMenuButtonPressed` 140e141f0 (:2297): `AcceptTrade` (:2443) → `action|trade_accept\nstatus|` + `GetRemoteTradeDataAsString` 140e12510 (:901); then `SetAccept(!accepted)` locally (:2566) | Partial | Wire text matches (4 boxes: `TradeWindow::m_icons[4]`, `types.h:159110`). Native flips its own accept state immediately; Rust waits for `OnTradeStatus` | Low |
| `network/trade.rs:229-233` cancel | same, `CancelTrade` (:2381) → `action|trade_cancel\n` | Match | — | Low |
| — (lock) | same, `LockTrade` (:2654) → `action|trade_lock\nstatus|` + `!m_bLocked`; `TradeMenu::m_pLockButton` (`types.h:159062`) | Missing in Rust | No lock button or sender. Rust only parses `locked` | Med |
| `network/trade_view.rs:140-147` "Check Prices" button with action `TradePanel` (no-op, `runtime.rs:1244`) | same, price-check branch (:2595-2629) → `action|trade_check_price\n` | Missing in Rust | The button is drawn but does nothing | Low |
| `network/trade.rs:16-50` `Offer::read` | `TradeWindow::UpdateItemData` 140e163b0 (:4040), `TradeMenu::UpdateTradeStatus` 140e167b0 (:4268) | Partial | Native: `locked`/`accepted` = `atoi != 0`; `reset_locks` sets the flag on the key alone (:4191-4199; value apparently unchecked). Rust requires `=="1"`. Rust rejects the whole status on zero values, duplicate IDs or more than 200 slots; native fills 4 icons. Native also shows "Waiting for …"/"Error occured.  Just cancel." status texts | Med |
| `network/trade.rs:116-137` `OnStartTrade` → `trade_started` | `TradeMenu::Init` 140e12b30 (:1222) / strings `action|trade_started\nnetid|` | Match | — | Low |
| `special_prompts.rs`, `tile_prompt.rs` (underfoot captions) | `NetAvatar::ProcessTileWeAreDirectlyOver` 140b845b0 (`Net/NetAvatar.c:13979`, 14 218 bytes) | Partial (not compared line by line) | 5.43 strings Rust should cover: "`wOUT OF ORDER``" vending, " per World Lock"/" World Locks each", "\nBuying `2"/"\nSelling `2", "\nA root is growing...", " Chance to Explode``", "`w<Locked>``", "Only zombies can read this mess…", "This only works during `2Balloon Warz``", "\nStatus: "/"Online"/"`4Offline``" (portrait/friends), plastic ghost audio | Med |
| `network/doors.rs:138-230` E / right-click activation | `NetAvatar::OnUseDoor` 140b827a0 (`Net/NetAvatar.c:12907`), called from the fist tap (`LevelTouchComponent.c:257-262`) and `NetAvatar.c:8980` | Partial | Rust uses its own input bindings. The native trigger is a fist tap on the door underfoot (not SUNGATE) | Med |
| `world_hud.rs` inventory panel geometry | `InventoryMenuCreate` 140dbd280 (`GUI/InventoryMenu.c:1723`), `InventoryMenuCreate_CalculateInventoryScrollSize` 140dbf400 (:3409: 0.6·Y × 0.89·X special cases; 0.82·X above 2500 px; left/right UI offsets) | Not compared in depth | Rust geometry comes from 2.994 runtime measurements (`docs/research/item-selection-popup/`). Scrolling matches 5.63: `docs/research/inventory-scroll-5.63.md` | Low |

## 3. Missing in Rust

These dialog builders exist in 5.43 but Rust refuses or lacks the matching command. The command names
are the Rust 5.63 names; the 5.43 mapping is inferred because the dispatcher is missing:
- `add_label_with_icon_button` / `add_label_with_icon_button_list`: `AddLabelButtonList` 140d7c240, `AddLabelButtonList_itemID_transID` 140d7ef90
- `add_button_with_icon`: `AddButtonIcon` 140d6a110
- `add_text_box_input`: `AddTextBoxInput` 140d86ba0
- `add_custom_textbox`: `AddCustomTextBox` 140d6f7a0
- `add_searchable_item_list`: `AddSearchableItemList` 140d85a40 (+ OnSelect `SearchableListEntity`)
- `add_rating_item`: `AddRatingItem` 140d84b40 (+ `rating_item|` result, `link_to_rating_item`)
- `add_checkicon`: result `input_checkicon|` (builder probably `AddCheckbox`/`AddImageButton`)
- `dud_checkbox`: `AddCheckbox` 140d6c070 (disabled variant, assumed)
- `add_label_with_counter`: `AddLabelWithCounter` 140d80550
- `add_clock`: `AddTextClock` 140d87450
- `add_small_font_button`: `AddSmallFontButton` 140d85f90
- `add_inner_image_label_button`: `AddInnerImageLabelButton` 140d787f0; also `AddInnerLabelButton` 140d791f0
- `add_friend_image_label_button`: `AddFriendImageLabelButton` 140d73da0
- `add_player_info_small`: `AddPlayerInfoSmall` 140d81f20
- `add_fish_info`: `AddFishInfo` 140d72db0
- `add_iap_button`: `AddIapButton` 140d75270
- `add_adwatch_button`: `AddADWatchButton` 140d67b10
- `add_confirm_item_picker`: `AddItemPickerWithConfirmation` 140d7a260, `ItemPickWithConfirmOnPlayerClicked` 140dced90
- `add_seed_color_icons`: `AddSeedColourIcons` 140d85d40
- `add_achieve_button` / `add_achieve_custom(_btn)`: `AddAchieve` 140d67f20 / 140d68ac0
- `add_label_with_ele_icon`, `add_community_button`, `add_cmmnty_top*_bttn`, `add_embedded_url_button`: likely `AddLabelButton` 140d7b490 / `AddImageButton` 140d76970 / `AddCustomButton` 140d6c4d0 (unconfirmed)
- 5.43-only builders: `AddPuzzleCaptcha` 140d842c0 (+ `CaptchaSlider` / `captcha_answer` / `|CaptchaID|` result), `AddOverlay` 140d80b80, `AddDualLayerLabel` 140d704d0 (Rust keeps only its text)

Other missing behaviour:
- Dialog OnSelect routes: `OPENWORLD`, `OPENSTORE` (`action|storenavigate`), `OPENSURVEY`, `OPENCOMMUNITY` (`action|communitytabs`), `_button_claimbutton`, `_button_resetclaim`, generic `_button_`, `url`/`urlPrompt` (`GenericDialogMenuOnSelect` 140d93ba0); `HandleAdditionalDialogTask` 140d96d20; `OnMegaPhoneTextChanged` 140d99930.
- Multi-line input (`multi_input_string`, `<CR>` encoding) in `SendGenericDialogResultsToServer` 140d9a2a0.
- Item picker cancel (`OnItemPicker_Cancelled`), the picker confirmation flow, and a real player picker list (`PlayerPickMenu.c`).
- Quick tools: `UpdateQuickSlotsWithUsedItem` 140cbb4f0 rules, `FillBlankQuickToolSlotsWithStuff` 140cb8bb0, `RemoveAnyIllegalQuickTools` 140cba800, slot clearing in `RemoveItem`.
- `GetArchitectRange` 140bb0d60.
- Touch routes in `HandleTouchAtWorldCoordinates` 140bdcab0: fist on the door underfoot → `OnUseDoor`; adventure activation (0x1268/0x6a4, 0x1f1a/0x1f18); music punch; NPC punch; dungeon punch; Water Bucket on an occupied tile; the no-item wrench/fist fallback; supermod range bypass; the `DialogIsOpened`/pet-battle/hat 0x10a4/`CanPunchOrBuildNow` gates; repeat-tile suppression.
- Trade: `trade_lock` (LockTrade), `trade_check_price` (Check Prices), local optimistic `SetAccept`, status texts.

## 4. Needs 5.63 confirmation

- The full 5.63 `GenericDialogMenuAddScrollContent` command table. Rust cites 5.63 `14073a2b0` via `docs/research/5.63-audit/ui.md`; 5.43 cannot confirm it. In particular: are `add_puzzle_captcha`/overlay commands still present, and do the 5.43 `AddEmoticonText*` builders back `add_smalltext_forced(_alpha)`?
- The font used for `add_smalltext`: 5.43 `AddTextBoxSmall` uses 27 lines/screen. Confirm the 5.63 constant before changing `dialog_view.rs:487-491`.
- The checkbox font (FONT_SMALL ×1.0 in 5.43) against Rust's big font ×0.48.
- The order of item-picker data in the dialog return. 5.43 puts it in `embed_data`, ahead of buttonClicked and inputs; Rust appends it last.
- Whether `input_string|`/`input_checkbox|`/`input_checkicon|` are wire prefixes or entity-name prefixes in 5.63's `SendGenericDialogResultsToServer`.
- Trade `reset_locks` semantics (key only vs `|1`) and `locked`/`accepted` = `atoi != 0`; whether 5.63 still has `LockTrade` and the price check.
- Quick-slot rules (exclusions and FIFO shift), weapon icon 0x25a6 and FTUE forcing in 5.63.
- `CanPunchOrBuildNow` (punch reload instead of a fixed 200 ms) and the `DialogIsOpened` gate on tile touches in 5.63.
- The Water Bucket (822) occupied-tile route at touch time (5.43 `LevelTouchComponent.c:421`) against Rust's receipt-side fixture hypothesis (`interaction.rs:136-141`).
- `m_displayName` vs items.dat `name` as the inventory sort tie-break.
- Whether `ProcessTileWeAreDirectlyOver` captions (vending, portrait online status, zombie sign, Balloon Warz) changed in 5.63.

## 5. Caveats

- This is a static read of Ghidra output only. As the reference README warns, arguments of indirect/virtual calls
  may be missing or wrong. Font/scale arguments passed through vtables (e.g. `SetupTextEntity`)
  were not re-checked in disassembly.
- The most important function for the dialog comparison (`GenericDialogMenuAddScrollContent`) is absent
  from the decompile. Command-name mappings in §3 are inferred from builder names, result strings and
  Rust's 5.63 list.
- `GenericDialogMenu.c` line references are approximate within large functions. Offsets inside
  `GenericDialogMenuOnSelect` and `SendGenericDialogResultsToServer` were computed from grep line offsets.
- "Match" for layout constants means equal at the 1024×768 logical space Rust uses. Native derives
  them from screen height, so other resolutions were not compared.
- `ProcessTileWeAreDirectlyOver` (14 KB), `InventoryMenuCreate` (8.5 KB), the wrench dialogs (server
  driven) and `PlayerItems::Serialize` were surveyed, not compared line by line.
- A 5.43 difference is not proof of a 5.63 bug. Rust provenance comments frequently cite 5.63 addresses,
  and those should win where they conflict with 5.43.

## Implementation status (interactions, dialogs, trade, HUD, inventory)

Date: 2026-12-20. These are static 5.63 checks against the runtime dump image
(`growtopia-mapped-image.bin`, snapshot `20261217T153153340Z`) made with capstone or objdump; Ghidra
was not used. No game, server or live comparison was run. Evidence lives in
`docs/evidence/5.43-audit-5.63-check/interaction-ui/`, in `dialog/`, `trade-touch/` and
`inventory-hud/`, each with its own README. The 5.63 item catalog was not needed for these items.

### Dialogs

| Item | Status | 5.63 verification |
|---|---|---|
| OPENWORLD / OPENSTORE / OPENSURVEY / OPENCOMMUNITY link buttons | Done. OPENWORLD joins the world. OPENSTORE sends `action\|storenavigate\nitem\|…[\nselection\|…]`. OPENSURVEY sends `action\|survey`. OPENCOMMUNITY sends `action\|communitytabs\ntype\|…` with `category\|`/`selection\|`. Each closes the dialog | Click handler `140744a80` (`140744b57`, `140744bd6`, `140744dee`, `140744ea0`) |
| `_button_` names | Done. The button is no longer dropped. The reply strips every `_button_`, so `x_button_y` replies `buttonClicked\|xy` | `140744a3a`, replace `140d13050` |
| url / urlPrompt | Partial. 5.63 opens the URL directly when `urlPrompt` is empty and shows `` `wLaunch``/`` `wCancel`` otherwise (GDPR check `140739f10`). The client always asks first | — |
| `_button_claimbutton` / `_button_resetclaim` | Not applicable. These belong to the daily-reward and winter-rally menus, not to generic dialogs | `1407438ab`, `1407439c4` |
| "Item N" names | Done. Names come from the session item database, with "Item N" as the fallback | The flag-0x800 base name (`140c8ffd0`) is not applied |
| Searchable list filtering | Done. Lower-case substring match, at most `resultLimit` results, and "`4No item names match this criteria!``" when nothing matches | The string is confirmed (`1415fbfda`). The matching rule is **5.43 only, unverified in 5.63** (`UpdateFilteredList` 140bf19f0). Whole-catalogue search mode is not built |
| Rating-icon click | Done. A local selection that does not bump `dialog_revision`, so the view keeps its scroll | — |
| Item picker with confirmation | Done. After a pick a ConfirmMsg shows "Yes!" and "No!". Yes submits with `field\|id`; No submits without it | "Yes!" `14077bf73`; No path `14077a5c0` → `140748b70`; the "No!" label is 5.43 only |
| `add_smalltext_forced` prefix | Done. The text becomes the emoticon-converted copy + " " + the text. There is no emoticon table yet, so both halves are identical | `14071e850` |
| `add_clock` | Done. `<CR>` becomes a newline; the fields are text, font (unused), alignment and params | `14073e099` → `140734d90` |
| Achievement commands | Done. Fields are title, description, alignment and ID. The button name is the ID; `add_achieve_button` field 5 is sent as `\|params_…`. Achievement icons are not drawn, and the custom params are not traced | `140716750`, `140716f7b`, `140717085`, `140715a70` |
| Captcha values | Not done. No 5.63 dialog command builds a captcha. The slider builder `1407145d0` is reached only through an internal callback (`14074d600`) | — |
| Cancel reply rule | Unchanged (`gazette`/`popup` only). Not re-checked in 5.63 | — |

### Trade

| Item | Status | 5.63 verification |
|---|---|---|
| Looser `locked`/`accepted`/`reset_locks` parsing | Done. Numbers use `atoi` rules, and `locked`/`accepted` are true for any non-zero value. A bare `reset_locks` key counts. Only the first 4 boxes are filled. A malformed line is logged, not rejected. A third player's net ID shows "Error occured.  Just cancel." | UpdateItemData `1407c4910`, UpdateTradeStatus `1407c4cb0`, SetAccept `1407c34e0` |
| Optimistic accept | Done. The local accepted flag flips right after sending | `1407c2930` |
| "Check Prices" | Done. The button sends `action\|trade_check_price\n`. The protocol-feature check (`1405ebe90(10)`) is not applied | `1407c29be` |
| `trade_lock` | Sender only (`action\|trade_lock\nstatus\|1\n`), with no button. 5.63 never creates a LockTrade button, and its locked field is only zeroed in the constructor | `1407c2b44`, `1407bf911` |
| "Waiting for …" status texts | Not done | `0x14166c3d8` |

### Tile touches (`HandleTouchAtWorldCoordinates` 14057c170)

| Item | Status | 5.63 verification |
|---|---|---|
| Adventure activation | Done. Packet 35 stores or resets the adventure item. A fist tap on 4712 with item 1700 and tile flag 0x40 sends packet 7 (RequestTileActivate). The 7962/7960 branch is unreachable in 5.63, because SetItem never stores 7960 | `14057c42d`–`14057c4bc`, `140550e30`, `14062bfc0`, `140568f20` |
| Music punch | Done. The punch type comes from packet 20 byte 1. With type 18 a fist starts the punch but sends no tile packet | `140521904`, `14057c50b` |
| Supermod range bypass | Done. The flag comes from the own-spawn `smstate` (SetSecurityStates `1405226e0`) and from OnDataConfig | `14057c685`, `14050d630` |
| Vaporizer 3156 on an empty background | Done (found while tracing): it needs a background to act | `14057c743` |
| Pet-battle gate | Partial. The gate is implemented, but nothing sets it, because the client has no pet battles | `14057c1d6`, setter `14082ad92` |
| Action 7 (damaged) | Partial. OnDamage sets action 7 unless the player is dead. "Ends on landing" is **5.43 only, unverified in 5.63** (AvatarRenderData.c:17557-17611) | OnDamage `1403bcf10` |
| FTUE check for quick-slot 0 | Done. IsInFTUE is the OnFTUEWorldSwitchSetActive flag or packet-20 flag 0x8000 | `1405522f0`, `14055a130` |
| Punch power-up | Not done. It is the local Rayman's Fist charge state, set in OnPunchStart; no server packet sets it | `140510650` (+0x3720) |
| NPC and dungeon punch | Not done. They need ClientNPCList (packet 0x22) and the dungeon systems | UsedDungeonPunch `140527eb0` |

### Inventory, HUD and underfoot captions

| Item | Status | 5.63 verification |
|---|---|---|
| Inventory snapshot format | Done (`Inventory::read_snapshot`). The count is a u16 only when acceptance sent `bigBackpack=1` **and** the version byte is non-zero; otherwise it is a u8. The list is never rejected: IDs outside the catalog, ID 0 and count 0, IsIllegalItem (ported in full) and Guild Lock 5814 are logged and skipped. Trailing bytes are ignored. 18/32/9638 count 1. A repeated ID keeps the first. A list shorter than its count is still an error (native would over-read) | Serialize `140688050`, `bigBackpack` `140b09287`, IsIllegalItem `140668ca0`. flags2 is taken as the first u32 of the items.dat v9 block (5.43 layout) |
| Inventory panel geometry | Partial. Horizontal layout now follows the 5.63 formulas at the 1024×768 reference: 9 columns (GetGUIItemsPerRow), grid panel 756 px, menu rectangle at x 841, 116 × 356.4/300 px, buttons 80 × 38.4 with 18 px spacing. The quick bar (340 × 100 at x 342) already matched | `14076b680`, live InventoryMenuInfo globals at `0x141c17c00`. Still open: the tab column (55 px) and its tabs, the search bar (58.4 px), the extra top menu row, the vertical layout (inventorySize.y 476.8, totalHeight 576.8, drag limits) and resolutions other than 1024×768 |
| Underfoot captions | Partial. Zombie sign 4470 now shows "Only zombies can read this mess of slimy handprints!" unless avatar flags +0x190 bit 16 are set. Empty and single-space signs show nothing | `140519b76`–`140519bd7`. Not done: IsModOrSuperModAndGhost (`14050b6e0`), billboard "Buying/Selling" (no billboard state), " Chance to Explode" (branch condition not recovered), `plastic_ghost.wav` |

Runtime comparison with the native 5.63 client is still required for the inventory layout and every
caption before any parity claim.
