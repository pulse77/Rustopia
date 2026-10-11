# Door Wrenching And Public Access

## Implemented

Wrench requests use the existing tile request (subtype3, item32, tile coordinates).
Server-supplied `OnDialogRequest` dialogs can now contain named
`add_checkbox|name|label|initial` controls. The checkbox and its label are
clickable; Save emits the named value as0/1, in the same control order as text
inputs. Cancel/quick exit send no return. The UI uses the original
`interface/checkbox.rttex`, with stable hit regions and responsive fitting.

Changing the checkbox does not predict a permission change. Subtype5 replies
replace one tile through the same checked reader used for world loading, then
invalidate the scene. Public bit0x80 immediately changes collision3/6 access
without rejoining. Turning Public off again blocks actors lacking owner or
explicit access; authorized actors remain allowed. Same-item tile replies
retain existing runtime damage. Malformed extras, coordinates or trailing bytes
cannot partially commit tile/lock state.

The supplied server source/data remains unchanged. The copied door fixture now
supplies a test-authored `door_edit` form with a Public checkbox and Save/Cancel.
It validates the requesting session, pending tile, reach, permission and0/1
state again on Save, then broadcasts subtype5. Public passage does not grant
permission to edit somebody else's door. World-lock-only scenes now use global
permissions, **without artificial per-door parent regions**. Fixture dialog
names, labels and permission policy are not recovered official server wording.
The client accepts the server's field/dialog names rather than hardcoding this
particular test form.

## Windows Provenance

Target: `/WindowsGame/Growtopia v2-994/Growtopia.exe`, existing project
`GrowtopiaReversal-v2.994`, image base0x140000000. Identity was reconfirmed
through Ghidra MCP. Ghidra supplied this pass's new decompilations; REA did not
return these functions. Verified bookmarks were saved under `Door wrench UI`.

| Contract | Evidence |
| --- | --- |
| Named checkbox record/construction | Existing parser1401e51a4, [constructor1401f2570](evidence/static/1401f2570.c) |
| Initial state is string != literal `0` | [1401f34a4](evidence/static/1401f34a4.c), static bytes at1403534fc=`30 00` |
| Checkbox texture, checked Variant, label child | [140022b38](evidence/static/140022b38.c) |
| Checked state getter | [140023060](evidence/static/140023060.c) |
| Boolean0/1 submission | Existing submit1401e82e8 (`input_checkbox\|`), [1401ddacc](evidence/static/1401ddacc.c) |
| Subtype5 normal tile reader | Existing [dispatch](../interaction-research/evidence/windows-dispatch.c), [14028e2cc](evidence/static/14028e2cc.c) |

Subtype5 reads payload+0x2c/+0x30 as coordinates; its extension is foreground,
background, parent, flags, optional duplicate parent(bit1), extra(bit0) and
metadata-dependent guild tail. The normal reader is shared rather than
duplicated in Rust. Guild-only grants and unknown extras retain the earlier
[collision limitations](../door-collision-research/README.md).

## Verification And Limits

- Rust suite passed131 tests during implementation. New tests cover mixed
  checkbox/text submission order, bounded checkbox count, modal hit regions
  and differing checked pixels at1024x768,1536x1152,400x800 and800x400.
- Session tests check exact type2 Save bytes, no message on Cancel, no predicted
  tile mutation, subtype5 commitment and atomic rejection. Model movement tests
  cover public on/off updates across14 ordinary access-door IDs and VIP3798.
- Actual Rust ENet fixture exchanges passed all five permission modes plus
  wrench, Cancel, Save on/off, confirmed subtype5 and unauthorized wrench refusal.
  A deliberately different userID was simulated against the received maps:
  private vent stop1708, public vent passage then next private door stop1836.
  This is not a second live native player comparison.
- CPU modal captures are retained in [evidence/validation](evidence/validation/).
  These are not Bevy GPU screenshots. A separate Bevy window smoke timed out
  during focus-dependent movement setup before reaching the checkbox. Its
  optional new smoke path was removed; no window-input pass is claimed.
  Failed logs remain in `title-client/target/door-validation/window-*.txt` and
  `target/door-fixture-wrench/logs/session-2026-10-11T23-32-19.988Z-pid36512`.
- The user confirmed that the requested original-client wrench dialog works
  and explicitly declined further checks. No new matched native checkbox
  screenshot/geometry or on/off memory capture is claimed. An earlier scoped
  read found no named dialog; it was not used as checkbox evidence. The existing
  read-only dialog probe now permits the explicit fixture name `door_edit` for
  a later user-authorized investigation. No further native control/probing was
  performed after the user declined checks.

The native comparison fixture was restarted with the corrected global-lock
scene and Save validation on UDP17091/HTTP80. Automated checks used separate
UDP17360/HTTP17361 and stopped only their owned listener. Supplied assets,
original EXEs and existing server data were unchanged. This implements the
bounded checkbox/tile-update workflow, not complete native dialog parity or
every door's official settings form.

Final release/package build succeeded. Updated `title-client/dist/growtopia-rs.exe`
SHA256:`5fbe557ae39bb9f02edd092e3e5c1f85b303c5fc8a7a078fb596b3ed2366fe5d`.
The final damage-preservation follow-up is Windows-static evidence, not a newly
recorded runtime comparison; checks were not rerun after the user declined more.

Repeatable checks, when further validation is requested:

```powershell
cd title-client
cargo test --locked --no-default-features
cargo build --release --locked
./scripts/build-door-fixture.ps1 -FixtureName door-fixture-wrench
./scripts/validate-doors.ps1 -FixtureName door-fixture-wrench
```

The named copied fixture allows independent validation while the native scene
stays open; folder names are confined to `target/door-fixture[-suffix]`.
