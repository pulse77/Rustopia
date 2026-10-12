# Inventory dialog completion

Implemented2026-10-12 in the existing Rust client. Drop/Trash/Info now have a
disposable authoritative validation fixture, including invalid/stale requests,
confirmation/cancel and world permissions. The client also supports recovered
spacers and named custom buttons. Server replies, never dialog submission,
change inventory and world objects.

## Windows recovery

Ghidra project `GrowtopiaReversal-v2.994`, explicit Windows program
`/WindowsGame/Growtopia v2-994/Growtopia.exe`, image base`0x140000000`.
[Static findings](evidence/static/findings.md) link retained function/assembly
results and font hashes. Verified bookmarks were saved for1401f0658,
1401ea05c and1401e3714; save_program succeeded.

- `add_spacer|selector`: exact `big` selects font1, otherwise font0. Height is
  the loaded font's raw line height:80/30 for this reconstruction's x2 fonts.
- `add_button|name|label|options`: options ignored by Windows helper1401f0658;
  default color retained, `<CR>` becomes LF. Custom button geometry uses the
  recovered font scale/padding and original raised-white artwork.
- Callback1401e8c00 appends `buttonClicked|NAME\n\n` to embedded data before
  serializing input controls. Ordinary footer OK adds no buttonClicked;
  Cancel/cross send no return. Unsupported URL/special records remain explicit.
- [Local submit side-effect handler1401e3714](evidence/static/1401e3714.c)
  branches on world/player reports, with no Drop/Trash/Info inventory branch.

The existing item snapshot/delta and dropped-object handlers perform the
authoritative state changes. New session/serialization checks cover custom
button ordering, repeated/invalid clicks and absence of inventory prediction.

## Disposable fixture

`scripts/build-dialog-fixture.ps1` copies the supplied listener and applies
`server-patches/dialog-fixture.patch` under ignored`target/dialog-fixture`.
Supplied server source/data, original EXEs and assets are preserved. This is
bounded test infrastructure for the client, not a server rewrite.

All wording, Trash's second confirmation, token binding and ten-minute pending
expiry are test-authored policies. They do not establish official server policy.
The fixture rechecks the exact inventory stack, item/token, world phase, player
availability and destination permissions before mutating. Invalid quantities,
replays, expired forms and changed inventory cannot consume items. Ordinary
Cancel cannot immediately invalidate server binding because it sends no packet;
replacement opens and expiry invalidate that state.

Info offers both ordinary OK and `ack_info`/Acknowledge custom submission.
Both are read-only. Drop broadcasts an object and sends an inventory snapshot;
Trash's first submit does neither, and its Confirm sends only the resulting
inventory state. Full-stack removal resets client selection through the existing
inventory handler.

The user reported that the real game drops about32 units ahead of the player's
facing direction. The initial fixture spawned at the player and caused instant
pickup; retained native packets demonstrate this. The corrected **fixture
policy** uses latest full movement flags at offset16, bit0x10, choosing
`player.x+8 +/-32`, `player.y+8`. Facing-bit provenance is Windows movement
recovery in `player-movement-research.md`; the exact server drop-position rule
is based on the user's observation, not recovered Windows/server code. No
client-side drop offset or invented optimistic object was added.

## Native comparison evidence

Only the approved patched reference was launched; one instance, PID31320.
Read-only `docs/dialog-research/read-native-dialog.py` reverified its executable,
hash, module base and current GUI pointers for each snapshot. The observed base
was`0x7ff747520000`, app-global runtime`0x7ff74792a730` calculated from
RVA`0x40a730=0x14040a730-0x140000000`. These are historical observations.
Entity/Variant/control layouts reuse the existing Windows dialog provenance.
No account dialog was automated or credential memory read.

The user prepared the native scene and confirmed successful Drop and Trash.
[Drop held-open state](evidence/native-drop-open.json) measured panel
811.6667x344.4277 at106.1667,211.7862 in logical1024x768. The first Drop3
return was correctly formatted but rejected after48 seconds because the initial
30-second **fixture** timer expired while the form was measured. The timer was
extended, with the expired-form unit check retained.

[Trash confirmation state](evidence/native-trash-confirm-open.json) measured
804.6667x249.1077 at109.6667,259.4462. Its
[observed screenshot](evidence/native-trash-confirm-open.jpg) is retained.
These differing native widths confirm dynamic autosizing remains beyond the
renderer's fixed logical width policy.

[Sanitized comparison packets](evidence/native-comparison-capture.json)
retain only fixture forms/returns and inventory/object/pickup messages, with
source path/hash. In connection1, Drop3 returnsseq159/262 created objects and
reduced Dirt200->197, immediately followed by native pickupseq173/276 and
restoration to200. Trash quantity4 seq341 opened confirmation without mutation;
Confirmseq364 produced inventory196 inseq371. The initial expired attempt is
retained separately in `native-first-capture.json`. Raw logs remain local.

## Automated and visible verification

- `cargo test --locked`:142 passed after the dialog/input changes.
- Release build passed. Existing dependency/license inventory is unchanged.
- Copied C++ listener self-test and adversarial fixture assertions passed,
  including both facing directions, map edges without consumption, and
  destination-specific permission denial.
- Real two-peer ENet probe passed seventeen submissions: authoritative Drop3,
  Trash4, cancellation at both stages, custom Info, invalid quantities, replay,
  inventory changed at either stage, World Lock guest rejection, full-stack
  removal and selection reset. Right/left positions are explicitly asserted.
  [Sanitized directional packets](evidence/directional-smoke-packets.json) and
  [state/assertion record](evidence/directional-smoke-state.json) retain hashes.
- Four CPU renderer sizes passed bounded modal controls; the1024x768 custom
  confirmation capture was visually inspected. These are not GPU snapshots.
- Windows Computer Use opened Drop, focused/edited its quantity, cancelled,
  opened Info and clicked Acknowledge in an actual Rust Bevy window.
  [Rust Info screenshot](evidence/rust-info-window.jpg) and comparison capture
  retain that interaction. Custom return used the expected doubled LF.
  This discovered a quick Ctrl+A chord appending `a`, and a held close-button
  click reaching gameplay. Dialog input now consumes modifier events in order
  and blocks the mouse until release after modal interaction.

The final user-prepared native Info scene was inspected live and retained in
[native Info state](evidence/native-info-open.json) and
[screenshot](evidence/native-info-open.jpg). Its panel was804.6667x390.9692;
`_button_ack_info` text entity was at25,219.2769, size284.3077x50.4615,
scale0.6153846. Computer Use clicked Acknowledge; native returnseq1178 in
[final comparison packets](evidence/native-final-capture.json) exactly contains
`buttonClicked|ack_info\n\n`, and the fixture acknowledged without mutation.
The native framing trailer included nonzero allocator residue, so the sanitizer
excludes that known final byte before decoding text.

The rebuilt Rust window recheck used the actual fast Ctrl+A chord followed by
physical3: the field became3, rather than13 or1a3. Retained
[quantity screenshot](evidence/rust-quantity-replaced.jpg). Dropseq1229 reduced
Dirt186->183 and left stack3 ahead of the actor, visible in
[authoritative result](evidence/rust-directional-drop-inventory.jpg). No subtype3
edit followed that modal submit in the scoped traffic interval. Existing old
interaction-hint text is not evidence of a new edit. The final native run also
included directional drops; packet results do not establish a complete official
placement algorithm.

After fresh [process/module verification](evidence/native-final-identity.json),
the existing read-only `dropped-item-animation/evidence/read-native-items.py`
probe reread live catalog and object pointers. [Final object state](evidence/native-final-objects.json)
confirms real native Dirt objects uid3/amount13 at1875,778 and uid4/amount3
at1882,778, both with pickup_tick0. Catalog stored IDs2/3/8 matched the0x378
stride checks. These corroborate actual rendering/state, not just server logs;
they are not a frame-accurate position/animation comparison. This probe reuses
Windows1400a20d8,1400a6e70,14029e22c,1402b8488 provenance.

## Remaining limits

This completes a bounded client inventory-dialog flow against the private
fixture. Official wording/confirmation policy, every item-specific Info record,
URL/special buttons, full text editing/clipboard/IME, dynamic native sizing,
open/close animation/audio and long-session parity remain open. Native Drop
location was initially wrong in the fixture and has synthetic directional
validation; that is not proof of the official server's exact placement algorithm.

```powershell
./title-client/scripts/build-dialog-fixture.ps1
./title-client/scripts/dialog-smoke.ps1
./title-client/scripts/start-dialog-fixture.ps1
# Native comparison UDP17091 / HTTP80; automated smoke UDP17350 / HTTP17351.
```
