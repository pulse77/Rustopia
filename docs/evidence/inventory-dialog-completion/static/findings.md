# Inventory confirmation dialog static recovery

Recovered 2026-10-12 using Ghidra MCP in project `GrowtopiaReversal-v2.994`, explicit Windows program `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`, image base `0x140000000`. Identity was checked with `get_current_program_info`: x86-64 Windows PE, original workspace executable. The prior identity/hash record is `../../../dialog-research/evidence/static/target-identity.json`. This pass used the reverse-engineer-anything skill's evidence workflow; Ghidra, not REA, returned these function results. No native process or server was launched or observed by this static pass.

## Spacers

The existing parser `../../../dialog-research/evidence/static/1401e51a4.c` dispatches `add_spacer` to `1401e9fac(field1)` then `1401ea05c(cursor, selector)` (lines 632-633). The selector compares exactly with `big`, returning 1 only for that three-byte string and 0 otherwise. See `spacer-selector-literal.json` and the earlier `1401e9fac.c`.

`spacer-1401ea05c.json` shows that the helper only adds `font_line_height(selector, 1.0)` to cursor Y. `line-height-14005ef08.json` reads signed short font-object+0x12 and multiplies by its scale. Font objects are at app+0x3a0+400*selector. The helper creates no entity and adds no horizontal offset or other padding.

The unchanged supplied font files decode to raw line heights: normal=23, normalx2=30, big=36, bigx2=80. Reader: `client/src/assets.rs` (RTPACK zlib bytes from offset32, RTFONT line-height ushort at offset10). The reconstruction loads the x2 pair. **For that loaded pair a spacer adds 30 logical pixels for non-big and 80 for big, with scale1; there is no screen-height-dependent multiplier in the spacer helper.** Native current font-slot identity remains a runtime acceptance check; the static helper itself is confirmed.

## Custom buttons

`add_button|name|label|options` needs at least four fields including command. The parser passes name, default-color-prefixed/reset-suffixed label, and options to helper `1401f0658`; URL and URL prompt are empty. Extra fields are ignored. The fourth field is copied and eventually destroyed but **the options string has no behavioral read in this helper**. Thus interpreting `noflags`, numeric options, or arbitrary option strings as button alignment or submit flags would invent behavior. `add_url_button` uses the same helper with URL/prompt fields; it is a distinct record branch.

See `button-helper-1401f0658.json` and assembly. It replaces `<CR>` with LF in the label, creates the entity `_button_` concatenated with the supplied name, connects `OnButtonSelected` to `1401e8c00`, adds cursor Y+5 before construction, and places text at cursor X+20, cursor Y. It sets font1 and scale through `14002f8d4(1,1,15.6)`; the value15.6 is float bits0x4179999a. The getter in `screen-height-getter-14008fc78-assembly.json` returns global `14040a530` as float.

**Custom button text scale is min(1, screen_height/(font1_line_height*15.6)).** At logical1024x768 with bigx2 height80 this is0.6153846, producing a nominal49.23077-pixel line. This reproduces the height scale independently observed for ordinary footer buttons in the prior native snapshot; custom buttons themselves still need a matched runtime capture.

The call to `14021eea0` is confirmed in assembly `1401f08f9..1401f0920`: fill and border both `0xccb887ff`, padding10, raised-white=true, minimum font-line scale equal to text scale, font index1. The background uses `game/gui_box_upwhite.rttex`. Its width is text entity width+20; height is max(text entity height, scaled font line height)+18. Its position is text position minus anchor offset minus(10,6). For a one-line top-left text anchor this means text at cursor+(20,5), background at cursor+(10,-1), one-line background height67.23077, and total cursor increment72.23077. Text width must be measured from the actual font, including inline colors/newlines. The helper advances cursor by the returned background height after the initial5. It invokes `1400300c8(button,150)`; this pass does not claim the effect or exact runtime timing of that call.

## Custom submission and URL branching

Reuse earlier callback `../../../dialog-research/evidence/static/1401e8c00.c` and its assembly. It recognizes a button entity containing `_button_` and removes that substring with the string replacement helper before creating the submitted name. Non-URL custom selection constructs `buttonClicked|NAME` plus LF, appends that through `1401e34a4` to the scroll child's `embed_data`, invokes `1401e2a48(parent,0,0)`, then calls submit `1401e82e8(parent)`.

**Exact ordering is header, prior embedded rows, custom button row, blank row, then input rows.** Callback suffix `140353354` is LF (`callback-button-row-suffix.json`); embed append helper also appends LF at `140352e64` (`custom-button-append-delimiter.json`), so a normal custom click adds `buttonClicked|NAME\n\n`. Embedded rows already preserve every trailing pipe. Input rows are generated by the unchanged submit traversal. Ordinary footer OK does not create a custom clicked row; ordinary cancellation closes without submission except previously documented special dialog names.

If the button's `url` property is nonempty, that branch does not perform ordinary dialog submission/close. It obtains `urlPrompt`; an empty prompt routes to URL-opening helper `14009fff4`, while nonempty prompt constructs a separate confirmation dialog. This static pass does not follow host browser policy or claim URL runtime parity. Button helper stores URL only for nonempty supplied URL and URL prompt only for nonempty supplied prompt.

## Retained evidence and annotations

New JSON files in this directory retain complete tool responses for button helper/decompilation/assembly, background helper/decompilation/assembly, spacer helper, font-height helper and literal reads. Existing parser, callback and embed-append/submit evidence are reused through the paths above rather than duplicated. Verified Ghidra Note bookmarks were created at `1401f0658` and `1401ea05c` under category `Inventory dialog completion`; `save_program` returned success. Findings are static observations/derived formulas; native custom button geometry, current font-slot identity, actual click packets and inventory changes remain runtime checks.
