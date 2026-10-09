# World selection and initial loading

2026-10-09. Implemented in the existing Rust/Bevy client, following the Windows
2.994 static contracts in [selection research](world-selection-research.md) and
[world reader research](world-loading-research.md). The supplied screenshot is
visual evidence; no original game process was launched or debugged in this stage.

## Implemented flow

Guest login and existing item/media validation lead to the world selector.
The screen uses original generic-menu artwork, bitmap fonts and GUI textures,
with the name field, status, server-provided world buttons, console panel, Back
and Enter/Create World. Return joins; Ctrl+A and Backspace/Delete edit the field.
Names retain case. Editing schedules validation after two seconds of idle time,
with one request in flight. The text response clears it and applies availability:
-1 invalid, 1 Create World, otherwise Enter World. Joining is independent of
validation. Empty/START input uses the recovered special prompts.

`default`, `add_floater` and `add_button` menu records are parsed. A later menu
callback replaces the buttons and releases previous world state. Button targets
containing an underscore send `world_button`; ordinary buttons select and join a name.
Floater position/animation and row-break handling are approximate. The rewritten
field excludes pipe separators/control bytes to prevent packet-field injection;
exact Windows filter behavior remains unresolved. Native strings remain bytes in
the world reader; the current menu converts display strings with UTF-8 replacement.

Enter sends reliable channel-0 type-3 `join_request`. Subtype-4 world data is
accepted only during a pending join and committed only after a complete checked
parse. Failed-entry callbacks restore the selector button without disconnecting.
A 30-second join deadline is a reconstruction policy. Selector Back drops ENet;
map Back sends `quit_to_exit` and waits for the server menu. The latter action is
corroborated by the fixture and native strings; full native exit-button behavior
has not been recovered. No unconditional map acknowledgment is sent.

`world.rs` reads version/name/dimensions, tiles and recovered extra branches,
dropped objects and environment footer. Doors consume the confirmed network
string-plus-byte payload. Parent extension flags are honored. Unsupported extras,
invalid IDs, truncated data and unreasonable dimensions fail explicitly rather
than shifting the reader by an invented size. These stricter error policies and
the opaque preserved footer are documented in the reader research.

Initial rendering resolves foreground/background texture filenames through the
validated item database and the existing asset/cache confinement rules. It loads
original RTTEX data and draws the base texture coordinates at 32-pixel tile size.
Local spawn pixel coordinates can center the provisional camera. No avatar is
drawn and movement is not implemented. Autotiling, animation, dropped-object
presentation, weather/environment backgrounds, inventory UI and interactions
remain pending; this is initial world loading, not playable gameplay parity.

## Validation

All 33 tests passed. The parser suite covers the supplied 100x60 TEST layout (6000 tiles, EXIT door),
parent extensions, dropped-object values, dimensions, truncated prefixes,
unrecognized extras, invalid IDs and footer boundaries. Session checks cover
validation envelope/case/one-in-flight behavior, independent joining, failure
reactivation, button actions, late/unsolicited map rejection, atomic parsing and
return to menu. Menu tests distinguish display label from action target.

Two isolated server paths passed: an unchanged copied supplied listener and a
separately built fixture copy adding the recovered `world_validated` reply.
The latter probe decoded `available=0` before joining. Both loaded TEST as
100x60/6000 tiles/zero dropped objects and produced inspected PNG captures of
the sky, EXIT door and terrain. The original supplied server ignores validation,
so a probe-only two-second fallback allows its map check; GUI validation has no
invented timeout. Fixture results establish limited interoperability, not native
runtime equivalence or authenticity of the converted item values.

Bevy window checks passed menu/settings/keyboard behavior, private login through
selection, Enter World through loaded TEST and map Back through a fresh selector.
The world button then joined TEST again successfully. The release executable was
built, copied to `title-client/dist/Growtopia.exe`, and passed the same headless
validation/reply/join/map/capture check against the isolated validation fixture.
Validation scripts stop only their own processes and write generated artifacts
under ignored `title-client/validation`. Supplied binaries, assets, data and saves
were preserved. Dependency set/licenses are unchanged.

## Reproduce

From `title-client`, build and run `scripts/network-smoke.ps1 -WindowSmoke`,
`scripts/world-smoke.ps1`, and `scripts/world-smoke.ps1 -ValidationFixture`.
The latter uses existing MinGW tools/vendored server ENet to build its isolated
fixture. `--world-load-probe NAME` runs the shared session headlessly;
`--world-capture NEW.png` captures the parsed map and refuses an existing file.
`--screen world-select --capture ...` previews the empty selector offline.

Research agents read REA instructions and reused the live Ghidra project with
explicit Windows/Android program selection. Behavioral evidence came from Ghidra
and retained binary results; no REA function dossier or runtime comparison was
claimed. Windows annotations/evidence and supporting Android discoveries remain
linked in the two research documents for later milestones.
