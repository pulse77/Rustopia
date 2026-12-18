# 5.63 audit: UI, HUD, menus and dialogs

Started 2026-12-18. Static analysis of the Ghidra program
`Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin` (image base `0x140000000`), part of
the audit in `../5.63-audit.md`. Evidence came from Ghidra MCP decompilation and from capstone
disassembly of the raw dump image (raw output kept outside the repository). No 5.63 client was
run. Nothing here establishes live 5.63 parity: the claims are about the shipped code.

Status values follow `../5.63-audit.md`. **Decompiled** means read in Ghidra pseudocode or
disassembly of the 5.63 function. **Inferred** means the meaning is reasoned from call shape,
argument order or names, without reading the callee.

## Dialog parser

The 5.63 generic-dialog parser is `14073a2b0` (Android-matched name
`GenericDialogMenuAddScrollContent`; the logic agrees: it splits on newline and `|`, builds
controls under `scroll_child`, and handles every `add_*` record). It replaces 2.994 `1401e51a4`.

**Changed: unknown and short records are skipped, not fatal (decompiled).** Each command is an
`if` in one long chain. A command that matches no branch falls through to the loop increment
(`140741893`). A record with too few fields logs `Error with <command> parms` through
`140c39b70` and is skipped. The rest of the dialog is still built.

The client used to refuse the whole dialog on either. For the modern profile it now skips such
records, as 5.63 does, and keeps them in `Dialog::ignored` for diagnostics. The legacy 2.994
profile keeps its strict policy.

Other confirmed details (decompiled):

- The default color prefix is `` `$ `` (`14073a5c6`). Visible text is built as
  prefix + text + `` `` `` (`14058a870`, then `1403a3b90` with `` `` `` at `1415f6fa4`). The client
  does the same.
- Alignment helper `14074cd20`: exactly `center` gives alignment 5, anything else 0. Size helper
  `14074cd60`: exactly `big`, anything else small. The client agrees.
- `add_checkbox` compares field 3 to `"0"` (`1401b63e0`, string at `1415efa70`): checked unless
  it is `0`. Unchanged from 2.994.
- `embed_data` appends each field after the command followed by `|`, then always `\n`
  (`140740c2b`). A bare `embed_data` appends an empty row. The modern profile now does this too.
- The first text input built by `add_text_input`, `add_text_box_input` or
  `add_text_input_password` gets keyboard focus: the parser counts them and calls
  `ActivateTextInputEntity` on the first (`140740883`, `140740a30`, `140740c14`). The client
  now focuses that input when a modern dialog opens. The player picker (`1407309f0`) is not a
  text input there, and the client skips it.
- `add_text_box_input` builds a `multi_input_string|NAME` entity (`140734530`), unlike the
  `input_string|NAME` of `add_text_input`. Submit `140749720` also serializes `input_checkicon|`,
  `input_checkbox|`, `rating_item|`, `multi_input_string` and a captcha answer.

### Command vocabulary

"Min" is the field count, command included, below which 5.63 skips the record. "Opt" is the
count at which an optional extra field is read. "—" means no count check: native reads field 1
anyway. The client then requires 2, since it does not reproduce the out-of-range read.

| Command | Min | Opt | Client (modern) | Status |
| --- | --- | --- | --- | --- |
| `add_label` | 4 | 6 | label | confirmed; optional field 5 ignored |
| `add_label_with_icon` | 5 | 6 | label + icon (field 4) | confirmed |
| `add_inline_label` | 4 | 6 | label; int field 4 kept as presentation | added |
| `add_textbox` | 3 | 4 | textbox | confirmed |
| `add_smalltext` | 3 | 4 | textbox, alignment field 2 | changed: was 2 fields, always left |
| `add_smalltext_forced` | 3 | 4 | textbox, alignment field 2 | added |
| `add_smalltext_forced_alpha` | 4 | 5 | textbox; alpha field 2, alignment field 3 | added |
| `add_text_input` | 5 | 6 | input | confirmed |
| `add_text_input_password` | 5 | 7 | password input | confirmed |
| `add_checkbox` | 3 | 5/6 (`useLabel`, extra) | checkbox, needs 4 | confirmed; field 3 is read unchecked natively |
| `add_button` | 4 | 7 (int == 1 flag), 8 (string) | button | confirmed; extra fields ignored |
| `add_spacer` | — | | spacer | confirmed |
| `add_quick_exit` | — | | quick exit | confirmed |
| `set_default_color` | — | | color prefix | confirmed |
| `embed_data` | 1 | | embed rows | changed: bare record allowed |
| `end_dialog` | 4 | | name/cancel/ok | confirmed |
| `add_item_picker` | 4 | 5 | picker | changed: min was 3 |
| `add_player_picker` | 3 | 4 | optional net-ID input | confirmed |
| `add_player_info` | 5 | 6 | label + level text | confirmed |
| `add_dual_layer_icon_label` | 8 | 9 | textbox of field 2 | changed: min was 4 |
| `add_custom_label` | 3 | | textbox / Achievements suffix | confirmed |
| `add_custom_button` | 2 | | button | changed: min was 3 |
| `add_url_button` | 6 | 7 | link | confirmed |
| `add_image_button` | 6 | 7 | link / image | changed: min was 5 |
| `add_popup_name` | — | | popup name | confirmed |
| `add_achieve`, `add_custom_margin`, `set_custom_spacing` | 5, 2, 2 | | presentation | confirmed |
| `add_custom_break`, `set_survey_enabled` | — | | presentation | confirmed |
| `add_image`, `add_custom_image` | 4, 2 | | presentation | added |
| `add_progress_bar`, `add_textured_progress_bar`, `add_textured_progress_bar_with_icon` | 5, 13, 15 | | presentation | added |
| `add_layout_spacer`, `add_custom_spacer` | —, 2 | | presentation | added |
| `disable_resize`, `set_border_color`, `set_bg_color`, `set_labelXMult`, `text_scaling_string` | —, —, —, —, 2 | | presentation | added |
| `start_custom_tabs`, `end_custom_tabs`, `set_custom_start`, `reset_placement_x` | —, —, 2, — | | presentation | added |
| `add_entity_animation` | 2 | | presentation | added |
| `max_checks`, `min_checks` | — | | presentation | added; checkbox limits not enforced (open) |
| `add_label_with_counter` | 4 | 6 | refused | missing |
| `add_label_with_ele_icon` | 6 | 7 | refused | missing |
| `add_label_with_icon_button`, `add_label_with_icon_button_list` | 6, 7 | 9, 8 | refused | missing |
| `add_searchable_item_list` | 3 | 5 | refused | missing (builds `input_string|`) |
| `add_rating_item` | 3 | | refused | missing (submits `rating_item|`) |
| `add_seed_color_icons` | 2 | 3 | refused | missing |
| `add_achieve_button`, `add_achieve_custom`, `add_achieve_custom_btn` | 5, 8, 8 | 7, 9, 9 | refused | missing |
| `add_player_info_small`, `add_fish_info`, `add_clock`, `add_custom_textbox` | 5, 5, 4, 3 | | refused | missing |
| `add_confirm_item_picker` | 5 | 6 | refused | missing |
| `add_community_button`, `add_iap_button`, `add_adwatch_button` | 4, 5, 3 | | refused | missing |
| `add_inner_image_label_button`, `add_friend_image_label_button`, `add_small_font_button` | 4, 10, 4 | 9, 11, 5 | refused | missing |
| `add_cmmnty_toptoday_bttn`, `add_cmmnty_toptotal_bttn`, `add_cmmnty_toprated_bttn` | 6 | 7 | refused | missing |
| `add_embedded_url_button` | 6 | 7 | refused | missing |
| `add_checkicon`, `add_button_with_icon` | 7, 6 | 8 | refused | missing (toggle `140718100`, submits `input_checkicon|`) |
| `dud_checkbox` | 3 | 5/6 | refused | missing (same builder as `add_checkbox`, last flag 0) |
| `add_text_box_input` | 6 | 7 | refused | missing (`multi_input_string|`) |

"Refused" keeps the rewrite policy for 5.63 commands that submit a value or act on click but
are not reconstructed: the dialog reports "not implemented" rather than being answered without
that control. "Presentation" commands add no submitted value or action. They are kept in
`Dialog::presentation`, and the scrollable-list renderer does not draw them.

The client accepts no command that 5.63 lacks. Store records (`OnStoreRequest`) use a separate
grammar and were not re-checked here.

## Dialog buttons

The 5.63 end-dialog/button callback is `140742f30`, replacing 2.994 `1401e8c00`. It could not be
decompiled (Ghidra timeout), so these findings come from disassembly.

- OK-special dialog names (`14074313f..1407433a1`): `give_ring`, `check_ring`, `crime_edit`,
  `prezgob`, `surgery`, **`mpsuperhero`, `dialog_growpedia`, `login_page_rules_ui`** (new).
- Cancel-special names (`140743599..1407437cb`): `give_ring`, `check_ring`, **`mpsuperhero`**
  (new), `crime_edit`, `prezgob`, `surgery`.
- **Changed:** the modern profile now refuses all eight, as it already refused the five
  2.994 names. Their `buttonClicked|button_ok/button_cancel` return flow is not reconstructed.
- Also present: the `_button_` custom-name path, `button_quick_exit`, item- and player-picker
  prefixes (`item_picker_`, `simple_item_picker_`, `confirm_item_picker_`, `player_picker_`),
  link commands `OPENWORLD`, `OPENSTORE` (`action|storenavigate`), `OPENSURVEY`
  (`action|survey`) and `OPENCOMMUNITY` (`action|communitytabs`), and searchable-list buttons.
  Open: the client routes only some of these; see open questions.
- `1407481b0` drops a second `dialog_return` in the same tick ("You seem clicked buttons twice
  in a tick..."). Open: the client has no equivalent guard.

## HUD, emotes and item names

| 2.994 | 5.63 | Topic | Status |
| --- | --- | --- | --- |
| `140272220` ItemInfo::GetBaseName | `14065cdf0` | Seed family names for the selection label | **changed**: `0x20c8`×8 is "Mutant Mixers" (client had "Gross Mixers"); new `0x2e02`×6 "Gummy Bear Block" and `0x3404`×4 "Denim". All other 36 ranges confirmed. 5.63 reads the flag word at ItemInfo `+0x72` (`0x800`) |
| `1402459fc` speech smileys | `140504ac0` | Face from chat text | confirmed: same 13 groups, order, faces and durations (3 s; `;)` 1 s); fallback to face 6 when the mood is 0. **Open:** new `0-0` → face 25 and `-_-` → face 26, both only when `[App+0xdc0] >= 140` (`140445340`); the field is unidentified, so not implemented |
| `14024fde8` OnAction | `14050bbe0` (Android-matched `NetAvatar::OnAction`) | Emote actions | open |
| `1402d3d58` rand | — | MSVC `rand` | open |
| `140234710` | — | Equipped tick offset | open |
| `1402478d4` / `1402761e4` | — | Wrench marker / selector | open |
| — | `14056d660`, `140560f20` | TalkBubbleCommon / OnTalkBubble (Android names, unverified) | open |

## Tests added

In `client/src/dialog_modern_tests.rs`:

- `modern_563_skips_unknown_and_short_records_like_the_native_parser`
- `modern_563_layout_only_commands_are_presentation_not_errors`
- `modern_563_small_text_and_inline_labels_use_their_alignment_fields`
- `modern_563_bare_embed_data_appends_an_empty_row`
- `modern_563_focuses_the_first_text_input_but_not_player_pickers`
- `modern_support_does_not_loosen_legacy_or_drop_known_controls` (reworked from the earlier
  rejection test)

In `client/src/world_hud.rs`: the base-name test now covers the three 5.63 families.

## Open questions

1. What do the eight special end-dialog names send on OK, Cancel and quick exit in 5.63? Read
   `140742f30` from `1407433b5` (calls `140739f30`, `140746e50`, `140749720`).
2. Repeated `end_dialog` calls `14071efa0` again in 5.63. Whether that duplicates buttons or
   renames the dialog is unread, so the client still refuses it. A dialog without `end_dialog`
   is also still refused.
3. `max_checks` and `min_checks` set properties on the dialog. Whether submit enforces them is
   unread.
4. Field meanings for the refused controls above, especially `add_text_box_input` (fields 4
   and 5 are integers) and `add_checkicon`/`add_button_with_icon`.
5. Whether 5.63 replaces `|` with `[` in submitted values, and turns newlines into `<CR>` for
   `multi_input_string`: `140749720` references `<CR>`, but the code is unread.
6. `App+0xdc0` gating the `0-0` and `-_-` faces.
7. Whether "WHAT!?!" gets the " Seed" suffix in 5.63 `14065cdf0` (the client returns it bare,
   as before).
8. World selector, title/options menus and HUD layout constants were not re-checked in this
   pass.
