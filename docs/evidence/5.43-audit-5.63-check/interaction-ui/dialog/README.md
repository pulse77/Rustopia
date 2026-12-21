# 5.63 check: dialog link buttons, item lists, pickers and builder fields

Date: 2026-12-19/20. Static only: no game, server or debugger was run; nothing was
renamed, annotated or saved in Ghidra.

## How the evidence was produced

- Source: the 5.63 runtime dump's mapped image (`growtopia-mapped-image.bin` in the
  local `GrowtopiaRewrite\analysis\5.63-runtime\snapshot-*` folder; file offset = RVA,
  image base 0x140000000). Not copied into the repo.
- `scripts/dis563.py <image> <addr> f|a <len-hex>` disassembles with capstone and
  annotates RIP-relative string references. `find_string.py`, `read_string.py`,
  `rip_refs.py` (RIP-relative xrefs) and `call_scan.py` (E8/E9 callers) are the helpers.
- 5.43 names come from the private PDB decompile (`GenericDialogMenu.c`,
  `ItemPickMenu.c`, `SearchableItemListComponent.c`, `EmoticonUtils.c`).

## Files

| File | Content |
|---|---|
| `open.asm`, `open2.asm` | Generic dialog button OnSelect from 0x140744a80: `url`/`urlPrompt` vars, generic `_button_` click, OPENWORLD / OPENSTORE / OPENSURVEY / OPENCOMMUNITY, URL prompt |
| `achieve.asm` | Dispatcher branches add_achieve 0x14073c58e, add_achieve_button 0x14073c78d, add_achieve_custom 0x14073c9ef, add_achieve_custom_btn 0x14073cc0b |
| `a_140716750.asm` | add_achieve builder: atoi(field 4) = achievement ID, button entity `"_button_"+ID` (0x140716f7b), optional `params` var (0x140717085) |
| `a_140715a70.asm` | add_achieve_custom builder (5.43 AddAchieve 0x140d67f20) |
| `clock.asm` | add_clock branch 0x14073e099 → builder 0x140734d90 (`<CR>` replacement, entity `_clock_`) |
| `confirm-cancel-14077a5c0.asm` | Confirm-picker cancel: kills picker (0x14077c6e0) and submits the generic dialog (0x140748b70) without the item |
| `confirm-yes-button-14077bf73.asm` | Confirm popup "Yes!" label (imm 0x21736559) |

## Findings (confirmed in 5.63 unless marked)

- Generic button click: "You clicked button " (0x140744a3a); name = `"_button_"+name` with
  every `_button_` removed (StringReplace 0x140d13050); `|params_`+params appended when the
  entity has a `params` var (0x140745577).
- OPENWORLD (0x140744b57): "Opening world %s", RequestJoinWorld(urlPrompt), dialog killed.
- OPENSTORE (0x140744bd6): urlPrompt split on `/`; `action|storenavigate\nitem|t0\n`, plus
  `selection|t1\n` when a second token exists; dialog killed.
- OPENSURVEY (0x140744dee): sends `action|survey\n`, dialog killed (0x140746e50).
- OPENCOMMUNITY (0x140744ea0): `action|communitytabs\ntype|t0\n`; second token starting
  `cat` → `category|rest`, else `selection|t1`; third token → `selection|t2`; other token
  counts send nothing; dialog killed.
- Other URLs: GDPR check 0x140739f10; empty urlPrompt launches directly (0x1405bac10),
  otherwise a "`wLaunch"/"`wCancel" popup. The rewrite always confirms (policy).
- `_button_claimbutton` / `_button_resetclaim` belong to the daily-reward and winter-rally
  menus (refs 0x1407438ab / 0x1407439c4), not to generic dialogs.
- add_smalltext_forced 0x14071e850: text = ConvertTextToEmoticon(colored) + " " + colored
  (GetInstance 0x14044a5b0, convert 0x140cfc7a0). Emoticon table is server-supplied and not
  modelled, so the conversion is the identity.
- add_clock 0x14073e099 → 0x140734d90: `<CR>` → newline, fields text 1, font 2 (unused),
  alignment 3, optional params 4.
- add_achieve / add_achieve_button: title 1, description 2, alignment 3, achievement ID 4,
  add_achieve_button optional params 5. add_achieve_custom(_btn): title 1, description 2,
  alignment 3, ID 4, texture 5, frame 6/7, optional params 8 (params setting not traced).
- Confirm item picker: "Yes!" (0x14077bf73) adds `varName|id` and submits; cancel
  (0x14077a5c0) submits without the item. "No!" label: 5.43 only, unverified in 5.63.
- Captcha: no dispatcher command in 5.63. AddPuzzleCaptcha 0x1407145d0
  (`gui_puzzle_scroll_bar.rttex`, `CaptchaSlider`) is reached only through thunk
  0x14074d600 in std::function vtable 0x141669de0; reply builder 0x140749e54 reads
  `CaptchaSlider` → `captcha_answer` / `|CaptchaID|`. Not implemented.
- Searchable item list filter: lower-case substring match on item name, empty text shows
  all, stops at the result limit, "`4No item names match this criteria!``" (string
  0x1415fbfda in 5.63). The matching loop itself is 5.43 only (UpdateFilteredList
  0x140bf19f0), unverified in 5.63.
- Cancel rule: 5.43 OnSelect adds `buttonClicked|button_cancel` only for named special
  dialogs; generic cancel kills the dialog. Not re-checked in 5.63; client unchanged.
