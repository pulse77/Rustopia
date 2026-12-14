# Windows 2.994 world selection research

Static investigation, 2026-10-09. Existing Ghidra project GrowtopiaReversal-v2.994 was confirmed at live bridge http://127.0.0.1:8089. Windows program explicitly selected as Growtopia.exe; Android supporting analysis explicitly selected /com.rtsoft.growtopia_2.994.apk/lib/arm64-v8a/libgrowtopia.so. No original runtime launch or live-memory observation was performed in this research pass. The user-supplied screenshot is separate visual evidence.

## Behavior contract

The server activates this screen via variant callback OnRequestWorldSelectMenu with one string argument holding newline-separated menu records. Windows registration 1401a33a4 binds handler 1401adad8. The callback removes the connection overlay, kills the previous world and level touch controls, and invokes selector creation 140230884 with the string. An already existing selector applies new data instead of creating a duplicate.

Menu uses interface/large/generic_menu.rttex. Windows setup constructs World Name: label, input name_input_box, Start button labelled Enter World, Back button and txtStatus above input. The starting input comes from app lastworld with START fallback. Input max length is 32, filtering=1, truncateTextIfNeeded=1, borderColor=0. Android supports layout map: label near x45, input fills 60% screen width, Start at mapped (600,630), Back at (100,630), status 40 mapped pixels above input. Windows confirms Start Y630 and X600 for Enter World, X531 for Create World; button font is fitted to nine lines per screen, label/input to 20, status to25. Start hotkey Return, repeat delay1000ms; menu slides in500ms.

OnInputChange 14023224c trims ASCII space/tab/CR/LF from both ends. It compares the trimmed string against lastValidatedWorld. If changed, status becomes Checking..... and stores worldToValidate. Empty or case-insensitive START calls validation completion locally with -1 (special status wording takes precedence); other names set validation deadline to current tick+2000ms. OnUpdate 1402325c4 sends only when no call is in progress, worldToValidate nonempty, it differs from lastValidatedWorld, and deadline has passed.

The outbound validation packet is application type3 text, reliable channel0 through sender14028503c:
```text
action|validate_world
name|TEST
```
A final newline is appended (14035eb24 holds byte0A then NUL). The backslash in the user's example represents a newline; it is not a literal protocol character. Sending sets isCallInProgress=1.

Reply is also application type3 text, NOT a VariantList callback:
```text
action|world_validated
available|0
world_name|TEST
```
Windows text action dispatcher1401a5bfc extracts available| as atoi and world_name| as string, calls140232808. This clears in-flight, records received name and tick as last validated, and invokes ChangeStatus140231bec without comparing reply name against current input. Stale replies are therefore displayed temporarily; the next selector update can schedule validation for the newer current name. No in-flight timeout/retry was found in the selector update/completion path; a server ignoring validation can leave Checking..... indefinitely.

Status meanings:
- case-insensitive START: Enter a world name to join friends or create your own!
- empty name: Enter a unique name to create a new world!
- available=-1: Invalid world name - please try again!
- available=1: Hit Enter or tap 'Create World' to make this world!, button Create World.
- all other integers: Hit Enter or tap 'Enter World' to join this world!, button Enter World.

Validation does not gate joining. Clicking Start/Return calls WorldSelectLaunch1402328fc -> RequestJoinWorld140231974, saves normalized lastworld via existing helper14020e950, sends application type3 text action|join_request newline name|entered-name newline, logs Entering world and disables Start. This function does not add separate creation flags. Fail-to-enter callback/button reactivation remains outside this trace.

Back disables/slides/removes selector over500ms, kills ENet client, clears log/world/touch state, recreates OnlineMenu and queues theme audio after200ms. No additional application packet is directly sent by selector Back handler140232b2c.

## Menu payload records

ApplyWorldSelectData140234078 parses line records, then pipe fields:
- default|NAME stores NAME in app lastworld. It does not constitute a recovered recent-world database; initial input was created earlier from lastworld and generic SetVar signal behavior was not separately verified.
- add_floater|NAME|INTEGER|FLOAT|COLOR_U32 forwards fields to AddFloater14023325c. NAME is the world button text, integer and float affect display/placement behavior, color is strtoul(base0). Do not invent semantic names for integer/float yet. Float is multiplied by1.8 above width1439, otherwise1.
- add_button|LABEL|TARGET|FLOAT|COLOR_U32 forwards label,target,float,color to AddFloaterButton140233920. Follow-up analysis corrected the initially inferred field names: the button displays field1 and its entity name is button|field2.

Records replace prior floaters. Buttons remove button| prefix, set world input and immediately launch if Start is enabled. A target containing underscore instead invokes WorldButtonLaunch140232a04, which sends application type3 text action|world_button newline name|TARGET newline without disabling Start. Memory14035ebc4 confirms underscore,14035eb5c confirms appended newline. Label <CR> marker is removed and starts a new row after this button (14035eb04/14035eb0c; AddFloaterButton140233920).

Follow-up: OnFailedToEnterWorld registration targets1401adbd8, which has no stored Ghidra function. Raw static bytes ff05...e9193c0800 show a global counter increment then a tail jump to1402317fc (relative displacement from1401adbe3). This helper finds WorldSelectMenu and Start; if menu exists, fades Start back to alpha1 over300ms, calls KillLoadingMessage14020b35c, and enables Start. It consumes no callback parameters, sends no new application packet, and changes no validation text. Android0097b2a8 simply calls WorldSelectReActivateEnterButton00a4c8b8 with matching behavior. Raw helper evidence:selection-failure-reactivate.c; button evidence:selection-140232a04.c and selection-140233920.c.

## Provenance ledger

Raw decompilations retain Ghidra warnings under docs/evidence/selection-*.c:
- winmain140230884 screen construction; winmain140231bec ChangeStatus; winmain140231974 RequestJoinWorld.
- winhandlers14023224c input debounce; winhandlers1402325c4 update; validate1402326a0 request send; reply validation completion; textdispatch application action response.
- requestmenu callback; winhandlers140234078 payload parser; winhandlers140232b2c Start/Back/floater selection; launch1402328fc join and disable.
- android00a4fb20 and android00a504cc support names/layout; androidstatus00a53ae8 corroborates completion,00a538bc request,00a52eb8 status.

String cross-reference recovery used the advertised read-only /get_xrefs_to endpoint with explicit program:
14035ef20 ->14023271a in1402326a0;
14035efe0 ->140231adc in140231974;
14035eea0 ->140231f08 in140231bec;
14035ec58 ->140230b36 in140230884;
140232808 ->1401a665b in1401a5bfc;
14034a260 ->1401a39b1 in1401a33a4.
Memory reads:14035ef3c and14035ef44 are bytes20 09 0D 0A (trim sets);14035eb24 and14035eb4c are newline;14034aba8 is world_validated,14034abb8 is available|. Windows decompiler drops arguments in some functions; data xrefs/string bytes and Android supporting evidence compensate, not Android ABI assumptions.

## Remaining boundaries

Input filtering's complete native character/case behavior is unresolved: selector does not explicitly uppercase submitted text. Android InputTextRenderComponent OnInput shows printable ASCII filtering and no direct uppercase operation, but Windows correspondence/platform text editing must be checked before claiming parity. Preserve case in outbound request until established otherwise. Case-insensitive START recognition is confirmed.

The controlled fixture currently sends default|TEST plus add_floater|TEST|0|0.5|3529161471 and has no validate_world handler; its behavior cannot prove native validation reply handling. Parent validation work can use a separately built copied fixture handler for known response shapes. Do not mutate supplied server/data. Map parsing, post-load acknowledgment, avatar spawn and world rendering are separate research/implementation scopes. No complete gameplay parity is claimed here.
