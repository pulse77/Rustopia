# Touch controls

The iPhone build draws the original arrows, jump and punch buttons and follows the original touch rules. The evidence is from 2.994: named Android functions, the matching Windows functions, and the running patched Windows client. No 5.62 comparison was made. String searches for these functions and files in the available 5.59 and 5.62 programs returned nothing. The button artwork is byte-identical between 2.994 and the installed modern client.

## Recovered functions

| Role | Android | Windows |
|---|---|---|
| Create the buttons | 009d3cc8 `AddTouchControls` | 1401fb5c8 |
| Place and size them | 009d32e8 `UpdateTouchControlPositions` | 1401fbe24 |
| Re-read the options | 009d2904 `OnControlsChanged` | 1401fc91c |
| Button touches | 009037fc, 00903e74, 00904584, 009042ec, 00904fc8 `TouchHandlerArcadeComponent` | |
| Second finger | 009053dc, 009054a8 | |
| World touches | 00997c5c, 00997a00, 00997b44, 00997be4, 00998a00 `LevelTouchComponent` | |
| Zoom | 0097aa24 `OnPinchMod`, 0098f1e8 `ModExistingZoom` | |
| Keys to movement | 00a81200, 00a81464 `NetControllerLocal` | |
| Punch button | 00a9cda8 `OnPressedPunchButton` | |

Decompiled text is in `docs/evidence/touch-controls/`.

## Layout

`W` and `H` are the screen size, `B` is the left edge of the quick bar, `m = 30 * W / 1024` and `a = (B - m) / 2 - m`.

* The arrows are `a` wide. The left one starts at `m`, the right one ends at `B - m`.
* The optional wide jump bar is `2a` wide, centred on `B / 2`, and sits directly above the arrows. It needs the "Add jump button to the left too" option (`addJump`).
* The space right of the quick bar is split in two. Jump is centred in the first half and punch in the second, each `0.4` of that space wide. Above 1600 pixels of screen width only `0.7` of the space is used.
* Arrows and round buttons are centred on each other vertically. The taller one ends at the bottom of the quick bar, so everything rises with the inventory panel.
* Opacity is 50%, after a 500 ms fade. The buttons are under the rest of the HUD. A held button does not change appearance.

Padding enlarges the touch area: half an arrow on the outer sides and below, half the gap between the arrows on the inner sides, and `0.1a` above, or `0.5a` with `addJump`. Round buttons get `0.25` of their width above and `0.5` below.

`native-layout.json` holds the values read from the client at 1024x768. The unit test `matches_the_measured_native_layout` checks them with the inventory lowered and raised.

## Touch rules

* A touch presses a button at once. Sliding off releases it, and sliding onto another presses that one. A finger can come from the world or the quick bar, but not from another HUD button.
* Arrows, round jump and punch claim one finger each. The wide bar does not claim, so its lower part and an arrow can be held by the same finger.
* The right arrow is checked before the left. A left-to-right slide therefore presses right one movement after left releases, while right-to-left switches at once.
* A finger that slides off a button becomes the world touch.
* A world touch acts on contact, with no delay, and repeats while held.
* A second world finger starts a pinch once the distance changes by 5% of the screen diagonal. After that, each movement of the second finger changes the zoom by three times the relative change. World touches pause during the pinch and resume when the second finger lifts.
* Held arrows expire after 16 seconds. Held punches and world touches expire after 11 seconds.

`native-touch.json` holds 33 recorded finger paths. `native_touch_paths_replay_exactly` replays them through the Rust code and requires every key change on the same frame and every zoom step to match within 0.002.

## Punch button

The button uses the fist whatever item is selected. It probes 32 and then 64 pixels ahead of the avatar's left edge and hits the first tile with a foreground or background. With nothing there it only swings. On a door it uses the door. `native-punch.json` holds ten recorded cases, repeating about every 200 ms.

## End-to-end check

A scratch Windows build with the iPhone input path switched on ran against the private 2.994 server in a 926x428 window, with scripted finger events. One finger went right, left and onto jump. The wide bar and the right arrow worked under one finger. The punch button and a world tap reached the server as tile requests, the pinch zoomed, and Options scrolled by dragging and toggled the extra jump button on a tap. The normal iPhone target cannot be compiled on Windows because dependencies need Apple's SDK.

## Differences and gaps

* Nothing here has run on an iPhone.
* The phone layout uses the native formulas on this client's HUD, which stretches a 4:3 layout. Native phone quick bar sizes were not measured.
* The 1600-pixel rule uses the physical width of the safe area. That choice is an inference.
* Where an arrow's touch area overlaps the quick bar, a new touch selects the slot. Native behavior there was not recorded.
* Touches starting on the wide bar never hit the world behind it. This was not recorded.
* The controls disappear at once when a menu, chat or trade opens. Native has a fade function whose callers were not found.
* Minimum zoom keeps this client's existing limit instead of the native one.
* The door under the avatar is used once per press. Native asks on every update.
* `touch` starts on for iPhone, whatever the imported save says, because a PC save would leave a phone without controls. It can be turned off in Options for the session.
* Lists and dialogs scroll by dragging. A drag that starts on a slider moves the slider instead. Their native touch scrolling, including momentum, was not investigated.
* The Windows build saves these options but does not draw the buttons.
