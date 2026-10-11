# Windows 2.994 Generic Dialog Records

Static recovery dated 2026-10-11. Target: `/WindowsGame/Growtopia v2-994/Growtopia.exe`, Ghidra project `GrowtopiaReversal-v2.994`, PE x86-64 Windows, image base `0x140000000`. Source SHA-256: `924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`. [Identity](evidence/static/target-identity.json).

This pass used Ghidra MCP decompilation and disassembly. Read-only string xrefs came from the current bridge's advertised `GET /get_xrefs_to` endpoint at `http://127.0.0.1:8089`, discovered through `list_instances` and `/mcp/schema`. REA skill supplied the staged workflow; REA did not return function evidence in this pass. No process, debugger, server or UI was controlled by this pass. Static addresses below are not live addresses.

## Confirmed Record Grammar

The parser is [1401e51a4](evidence/static/1401e51a4.c). It splits on newline, removes carriage returns, then splits each nonempty line on pipe. [Splitter](evidence/static/14008d238.c) retains empty fields, including the last field after a trailing delimiter. There is no recovered escape syntax. Command matching is exact.

Fields below include the command in the field count.

| Record | Minimum fields | Confirmed behavior |
| --- | --- | --- |
| `add_label\|size\|text\|align` | 4 | `big` selects font 1; other size values select 0. `center` maps to alignment 5; otherwise 0. |
| `add_label_with_icon\|size\|text\|align\|item_id` | 5 | Same size/alignment mappings. Item ID is integer field 4, passed to helper `1401eb8d4`; extra trailing fields are ignored. |
| `add_textbox\|text\|align` | 3 | Wrapped text in helper `1401ee728`; alignment mapping is the same. |
| `add_text_input\|name\|label\|initial\|maxlength` | 5 | Named input `input_string\|name`; max length converted with atoi. Helper `1401ef618` creates its label, border and InputTextRender component. |
| `add_checkbox\|name\|label\|initial` | 4 (rewrite guard) | Named `input_checkbox\|name`, checked iff initial string differs from literal `0`; original checkbox artwork and bool0/1 submission. Recovered in the [door-wrench pass](../door-wrench-research/README.md). |
| `embed_data\|key\|value` | 2 | All fields after command are copied verbatim, each followed by a pipe, then one newline. Multiple embed records accumulate in order. |
| `end_dialog\|name\|cancel_label\|ok_label` | 4 | Sets scroll-child property `returnName`; creates cancel/OK buttons only for nonempty labels. Extra trailing fields are ignored. |
| `add_quick_exit` | 1 | Creates cross image `interface/cross.rttex`, entity `button_quick_exit`, with the same button callback. |

The ordinary icon label is confirmed by assembly `1401e55e6..1401e56a5` in [parser assembly](evidence/static/parser-1401e51a4-assembly.json). The separate eight-field `add_dual_layer_icon_label` branch must not be confused with it.

Default color is bytes 0x60,0x24; `set_default_color` changes the prefix applied to visible labels/text. Visible string constructors concatenate the selected default prefix, record text, and color reset bytes 0x60,0x60. Color-code parsing remains the existing font renderer's responsibility. Spacers and many other records are present in the parser but are outside this focused recovery.

### Input Filtering

Generic `add_text_input` is **not numeric-only**. [Constructor](evidence/static/1401ef618.c) sets `inputType=3`, `filtering=1`, `truncateTextIfNeeded=1` and `inputLengthMax=maxlength`. [OnInput](evidence/static/140037c78.c) calls [filter](evidence/static/14008e540.c) with `filtering==0`. With this false argument the [byte predicate](evidence/static/14008e608.c) admits ASCII bytes `0x20..0x7e`. Native keyboard inputType 3 is forwarded by [ActivateKeyboard](evidence/static/140037230.c); the platform-specific meaning was not recovered here.

Keyboard Backspace removes one byte; Enter finalizes text and closes keyboard focus. Character input respects maxlength before appending. Pasted text is truncated before filtering. Do not force all generic input fields to numbers merely because drop/trash use a quantity field.

## Confirmed Submission

[Submit1401e82e8](evidence/static/1401e82e8.c) traverses descendants of the scroll child in pre-order and emits:

```text
action|dialog_return
dialog_name|NAME
EMBEDDED_ROWS
INPUT_NAME|INPUT_VALUE
```

The header name is the `returnName` property. Embedded rows precede input rows and preserve record order. Text inputs are identified through entity names beginning `input_string|`; the field name is token 1. Values come from their `InputTextRender` component's `text` Variant. Literal pipe bytes in input values are replaced with `[` before serialization. Input records end with newline. Checkbox/checkicon descendants are also serialized as named values.

The sender is `14028503c` with message type **2**. The native runtime capture in the parent investigation also observed type2 initial Drop/Trash/Info requests; this static pass alone did not recover every initial sender. The submit path also calls local handler `1401e3714`; its dialog-specific branches were not recovered in this pass.

Example without trailing empty input records:

```text
embed_data|itemID|2
add_text_input|count|How many?|1|3
end_dialog|drop_item|Cancel|Drop
```

Submits:

```text
action|dialog_return
dialog_name|drop_item
itemID|2|
count|1
```

A trailing pipe on the embed_data source record produces another trailing pipe in the serialized row because the splitter retains its empty field.

## Confirmed Button Behavior

[Constructor1401f2a1c](evidence/static/1401f2a1c.c) registers [callback1401e8c00](evidence/static/1401e8c00.c) for end-dialog buttons. [Quick-exit constructor](evidence/static/1401f27d8.c) registers the same callback. [Assembly](evidence/static/callback-1401e8c00-assembly.json) resolves a missing decompiler string argument to `button_quick_exit` at `1401e9221`.

- Ordinary OK calls close `1401e2a48(scroll_child,0,0)`, then submit `1401e82e8`.
- Ordinary Cancel calls close `1401e2a48(scroll_child,1,1)` and sends no return.
- Quick exit finds `scroll_child` under its parent, then calls close with flags 1,1. Ordinary dialog names send no return.
- `give_ring`, `check_ring`, `crime_edit`, `prezgob`, `surgery` receive special `buttonClicked|button_ok\n` or `buttonClicked|button_cancel\n` embedded rows. Cancel for the first two explicitly submits after close; cancel for the latter three submits inside close. Quick exit also reaches the latter-three close special case, but no appended buttonClicked row is recovered for that path.
- Custom `_button_` names with no URL append `buttonClicked|BUTTON_NAME\n`, close and submit. This is a different flow from ordinary end-dialog OK, which does not automatically add buttonClicked.

[Close1401e2a48](evidence/static/1401e2a48.c) disables interaction, renames the top entity `GenericDialogClosing`, schedules shrink operations of 500 ms and 450 ms and deletion after 500 ms, and plays close/cancel audio. [Embed append1401e34a4](evidence/static/1401e34a4.c) appends rows to `scroll_child.embed_data`.

## Runtime Probe Layout

Recovered exclusively from Windows routines [named lookup](evidence/static/14001dc6c.c), [descendant traversal](evidence/static/14001f544.c), [Variant lookup](evidence/static/14006a64c.c), [input setup](evidence/static/140035724.c), and submission. Verify live bounds and pointers before use.

| Object | Field | Static recovered offset |
| --- | --- | --- |
| Entity | name MSVC std::string | +0x48 (length +0x58, capacity +0x60) |
| Entity | child-list sentinel pointer | +0x68 |
| Child list node | next / entity pointer | +0 / +0x10 |
| Entity | VariantDB | +0x88 |
| Entity | parent pointer | +0x118 |
| Entity | named lookup skipped flag | byte +0x120 |
| Variant | payload value / string | +0x10 / +0x20 |
| InputTextRender component | owning entity / VariantDB | +0x40 / +0x48 |
| InputTextRender component | pointer to text std::string | +0x110 |
| InputTextRender component | pointers to maxlength/inputType/filtering payload | +0x150 / +0x168 / +0x170 |

MSVC std::string is 32 bytes with inline buffer capacity up to 15, length at +0x10 and capacity at +0x18. Beyond capacity 15, the first qword points at bytes. Entity and Variant offsets above are separate from these relative string offsets.

## Coverage And Open Questions

Answered statically: ordinary label/icon/text/input record grammar; field names/max length; embedded-row order and exact delimiters; ordinary OK/Cancel/quick-exit return semantics; Windows GUI pointers needed for focused runtime reads. Four verified bookmarks were saved to the existing Windows program under category `Dialog reconstruction`.

Partial: wrapped text and layout helpers retained, but pixel dimensions/scaling/font sizes require matched runtime measurements. Special cancel callbacks were traced, but ring/crime/surgery gameplay behavior is outside scope.

Unresolved: exact server-generated Drop/Trash/Info body strings, quantities/defaults, confirmation stages, item-specific Info descriptions, clipboard/native text-entry parity, and local `1401e3714` side effects. No matched runtime or screenshot claim is made by this static report. Parent investigation handles server fixture, native screenshots and live-memory verification.

