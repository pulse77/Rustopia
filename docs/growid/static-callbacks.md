# Windows 2.994 GrowID callbacks and password inputs

Static recovery on 2026-10-17, existing Ghidra project `GrowtopiaReversal-v2.994`, explicit program `/WindowsGame/Growtopia v2-994/Growtopia.exe`, image base `0x140000000`. Source hash recorded in [existing identity](../dialog-research/evidence/static/target-identity.json). Addresses here are static VAs, not runtime addresses. This pass did not launch or inspect a running process. The REA skill supplied the workflow; evidence came from Ghidra MCP and the bridge's advertised read-only xref endpoint, discovered using `list_instances` and `/mcp/schema`.

Raw decompilations, instance identity and focused SetHasGrowID assembly are retained in [callback evidence](evidence/static-callbacks-raw.json). Three verified bookmarks were added under `GrowID reconstruction` and the Windows program saved.

## Callbacks

The registration routine `1401a33a4` binds `SetHasGrowID` to `1401adbec`, `GrowIDChanged` to `1401ade94`, and `SetHasAccountSecured` to `1401ade48`. String xrefs: `SetHasGrowID` at `14034a3a0` is referenced at `1401a41d8`; `GrowIDChanged` at `14034a3c8` is referenced at `1401a430c`.

The callbacks receive a pointer to the first payload Variant, after the callback-name Variant has been stripped. Each Variant is 0x48 bytes. Their slot numbers below refer to wire VariantList indices, where index0 is the callback name.

| Callback | Confirmed local effect |
| --- | --- |
| `SetHasGrowID` | Slot1 numeric payload at callback argument+0x10 sets owning object byte+0x1f4 to nonzero. When true, slot2 string at argument+0x68 becomes `tankid_name`, slot3 string at argument+0xb0 is passed to secure password setter `1400a4c10` for `tankid_password`, and numeric `tankid_checkbox` becomes1. When false, credentials and checkbox are untouched. |
| `GrowIDChanged` | Same slot1-to-byte+0x1f4 behavior. When true, updates only `tankid_name` from slot2. Does not replace password or checkbox. |
| `SetHasAccountSecured` | Slot1 numeric sets separate owning object byte+0x1f5. |

No callback above explicitly flushes a save file. The secure password writer updates the app's VariantDB using recovered encryption/checksum rules; see [save recovery](../title-save.md). The broader automatic native save lifecycle is outside this pass. Invalid/mistyped payload behavior was not runtime tested.

Pause menu constructor `14021c940` shows `growID` only when the NetGame byte+0x1f4 is zero. When true it instead constructs `mainStore` labelled `Store` in that position. This uses server callback state, rather than the login settings checkbox. The `Get GrowID` label string at `14035bbf0` is referenced at `14021d0e4`. A separate `Secure My Account` entry requires hasGrowID true, hasAccountSecured false, and app+0x1358 greater than0x22. [Pause evidence](evidence/static-pause-raw.json).

Authenticated legacy login is independently established by `1401c5c08`: it reads `tankid_checkbox` (existing [decompilation](../evidence/server-connection/winlogin-1401c5c08.c), lines261-271). When nonzero it appends `tankIDName` from `tankid_name`, and `tankIDPass` from secure getter `1400a4e10` for `tankid_password` (lines381-418). Account credentials are added to the ordinary login fields; see [connection research](../server-connection-research.md).

## Generic password record

Parser `1401e51a4` handles `add_text_input_password|name|label|initial|maxlength` with at least five pipe-separated fields. A trailing empty field is permitted by the existing splitter. It uses atoi for maxlength, then calls constructor `1401e48cc`. This record's source is the server's generic dialog body; the client-side parser does not establish a registration form's labels, field names, or acceptance policy.

The constructor creates `input_string|NAME`, uses supplied label/initial text, sets `truncateTextIfNeeded=1`, `inputType=3`, `filtering=1`, `visualStyle=1`, and `inputLengthMax=maxlength`. These settings match the ordinary text constructor except for visualStyle1. The width estimate uses the font width of literal `w` (`1403538b4`, static bytes `77000000`), multiplied by maxlength and capped to available width. Other generic input behavior and submission are described in [dialog recovery](../dialog-research/static-records.md).

[Password render evidence](evidence/static-password-render-raw.json) confirms the mask: OnAdd `140035724` stores visualStyle's payload pointer at component+0x138; OnTextChanged `140036f5c` sees value1 and fills the display string at component+0x190 with `*` (0x2a), one per original text byte. The original text string remains pointed to by component+0x110 and is used by the ordinary submit path. OnRender `140036ca0` draws the display string. This confirms masking without treating `inputType=3` as a password flag.

## Remaining acceptance gaps

This pass confirms static client semantics only. Server registration policies, exact registration dialog body, server account creation/persistence, success/rejection callback sequence, automatic native save timing and matched runtime parity are not established here. Those require the parent investigation's listener and native-client observations. No real password or user-entered registration data is retained in this static evidence.
