# Generic Dialog Implementation

Update2026-10-12: the former read-only dialog fixture now has disposable
authoritative inventory responses and a test-authored Trash confirmation.
Spacers/named custom buttons are recovered and implemented. See
[inventory completion](../inventory-dialog-completion/README.md) for current
validation; the original read-only fixture results below remain historical.

Update2026-10-12: named checkboxes, Public-door wrench dialogs and confirmed
single-tile updates are implemented. See the
[door-wrench follow-up](../door-wrench-research/README.md) for current coverage;
the original milestone and its verification limits below are historical.

Investigated and implemented 2026-10-11, continuing the [traffic-analysis queue](../server-traffic-analysis/README.md). Windows 2.994 remains the behavior authority. The supplied server previously ignored Drop, Trash and Info, so this pass used a separate **read-only, test-authored dialog fixture**, not invented official server wording or a server gameplay rewrite.

## Evidence

- Ghidra project `GrowtopiaReversal-v2.994`, explicit program `/WindowsGame/Growtopia v2-994/Growtopia.exe`, image base `0x140000000`. [Static grammar, callbacks and provenance](static-records.md), with retained decompilation/assembly and four saved bookmarks.
- The approved patched reference process was verified as PID17024, exact executable path, module base `0x7ff6193e0000`, size5468160. Each memory probe rechecks identity and module base rather than reusing these historical addresses. App-global address: `0x7ff6193e0000 + (0x14040a730 - 0x140000000) = 0x7ff6197ea730`. App pointer `0x520880`, game pointer `0x900eca0`, selected item at `game+0x1f0` was2. [Identity](evidence/runtime-pid17024/identity.json).
- User prepared TEST with Dirt2 x10. Native Info request independently reported count10. User supplied [Drop screenshot](evidence/runtime-pid17024/user-drop-open.png). Screenshot and held-open memory snapshot are separate opens of the same fixture payload, not simultaneous/frame-accurate captures.
- [Held-open geometry](evidence/runtime-pid17024/drop-open.json) and [styles/input properties](evidence/runtime-pid17024/drop-styles.json) were read with `ReadProcessMemory`, without remote writes, suspension or code injection. [Probe source](read-native-dialog.py) reads text only under an explicitly named `probe_*` dialog; an unscoped run collects only basic geometry.
- Sky was initialized through the Windows computer-use skill but exposed only Brave windows, not Growtopia. No automated native clicks or screenshots were obtained. The user performed native actions and supplied the image; shell process inspection was used for identity, not as a screenshot/UI-automation substitute. REA reported available Ghidra support but returned no behavioral dossier; Ghidra provided the actual function evidence.
- [Sanitized native packets](evidence/runtime-pid17024/dialog-packets.json) retain only fixture dialog payloads and inventory action requests. Native Drop submission seq176 is type2 with `dialog_name|probe_drop`, `itemID|2|`, `count|1`; ordinary OK has no `buttonClicked`. Info submission seq254 has no count field. Native allocations included an ignored extra byte, including nonzero garbage on Info; reconstruction sends deterministic framing instead.

### Settled Drop Measurements

Coordinates below are native logical1024x768, relative to each entity's parent. Addresses in raw files are historical heap observations, not reusable constants.

| Entity | Position | Size / Properties |
| --- | --- | --- |
| GenericDialog | 107.5667,230.9861 | 808.8666 x306.0277; border `0xccb887ff`, `game/gui_box_white.rttex` |
| scroll | 10.6667,12 | 778.1999 x284.0277 |
| scroll_child | 0,0 | returnName=`probe_drop`; embed_data=`itemID\|2\|\n` |
| icon / heading | 15,5 /90.0769,5 | icon59.0769 square; heading font1, scale0.73846155 |
| textbox | 15,64.0769 | 761.1999 x76.8; font1, scale0.48 |
| quantity border | 211.7200,150.8769 | 87.7600 x49.9200 |
| quantity input | 8,3 inside border | value1; maxlength3, inputType3, filtering1; scale0.48 |
| cancel / OK borders | 15,209.7969 /223.3077,209.7969 | 168.3077 x67.2308 /156 x67.2308 |
| quick exit | 776.8666,-12 | 45 square |

Windows input constructor `1401ef618` measures lowercase `w` at `14035382c`, not uppercase W. [Static literal](evidence/static/input-width-literal.json), [font helper recovery](evidence/static/font-sizing.json), and native width agree. Parser size tokens are initial selectors; layout helpers can choose the actual font, as the measured font1 textbox/input illustrates.

## Implemented

`title-client/src/dialog.rs` parses the verified subset: default color, ordinary label/icon label, wrapped textbox, named text input, ordered embed_data, quick exit and end_dialog. Submission preserves trailing embedded pipes, precedes inputs with embedded rows, replaces input pipes with `[`, and sends type2. Generic input admits printable ASCII, not just digits. Ordinary Cancel/quick exit close without a return; known special cancel-flow names are rejected until their full side effects are reconstructed.

`network/session.rs` consumes OnDialogRequest, replaces prior dialogs, clears on disconnect/failure/world-menu transition, and queues replies without predicting inventory/world mutations. Unsupported/malformed records are reported instead of producing partial forms or failing the entire connection. UTF-8,64KiB,256-record,32-input and4096-byte input bounds are reconstruction policies, stricter than some native parser cases.

`dialog_view.rs` uses original fonts, item textures, frames and cross artwork. The held-open Drop establishes base geometry/font scales. Text fields, Ctrl+A, append/backspace/delete, Enter-to-release-focus, ordinary buttons and wheel scrolling are connected. Gameplay clicks/chat/movement input are blocked while a dialog is open. Long text/button labels and scroll bounds receive reconstruction safeguards. Logical fitting is responsive policy, not recovered device/layout equivalence.

## Verification And Limits

- C++ fixture assertions and existing listener self-test passed. Fixture is copied under ignored `title-client/target/dialog-fixture/`; supplied server source/data and original executable/assets were not edited in this pass.
- Rust suite passed120 tests, including seven new parser/session/render checks. Four generated render sizes had nonblank pixels and bounded modal hit regions. These are CPU-compositor captures, **not a new Bevy input/window smoke or a frame-timing comparison**.
- Real Rust ENet exchange passed against a separate listener on UDP17350/HTTP17351. Drop count3, Trash count4 and Info returns were checked byte-for-byte; Trash Cancel sent no return; inventory stayed10 in the intentionally read-only fixture. Local output: `title-client/validation/dialogs-ea039ea12b6e4c34b0a85e3c4bd6a1dd/`. The owned listener shut down cleanly. This is reconstruction/fixture interoperability, not evidence that official drop/trash gameplay succeeded.
- Final build includes additional layout/scroll/long-label safeguards after that automated run. Further native Trash/Info measurements and confirmation/cancel experiments were skipped at the user's explicit request. No further native UI actions were performed.
- Release packaged successfully at `title-client/dist/growtopia-rs.exe`, SHA-256 `dce73df70324c22418b5054ed29d12764ef6885b9d085bebae0b8ecd53010f82`.
- Remaining: official/server-specific wording and confirmation stages; all other dialog records, checkboxes/custom buttons/special returns; local handler `1401e3714` side effects; exact dynamic native autosizing and viewport adaptation; open/close animation/audio; full caret/selection/clipboard/IME/scrollbar behavior; matched native Trash/Info geometry and Rust Bevy event-flow verification. This is a usable bounded generic-dialog implementation, not complete 1:1 dialog parity.

## Fixture Workflow

```powershell
.\title-client\scripts\build-dialog-fixture.ps1
.\title-client\scripts\start-dialog-fixture.ps1 -ReplaceCapture
.\title-client\scripts\dialog-smoke.ps1
.\title-client\scripts\start-dialog-fixture.ps1 -Stop
```

The visible native fixture uses UDP17091/HTTP80 and stays running for the user's current client. Drop/Trash/Info display explicitly labeled probe content; Submit only logs a return and never changes items. Existing normal capture listener PID35008 was shut down orderly, retaining its per-session log. The separate hazards listener was preserved. No second reference-game instance was launched.
