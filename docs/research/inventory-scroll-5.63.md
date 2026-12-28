# Inventory scrolling in 5.63

Our bag keeps its old look and scrolls like the original: by pixels, with a glide, and without
snapping to rows.

## The original

Recorded on 2026-12-28 from the running Windows 5.63 client, window 1024x768, on the private server:
[native-5.63.json](../evidence/inventory-scroll/native-5.63.json), one row per frame. The recorder is
[scroll.js](../../tools/automation-563/scroll.js). The wheel went in as `WM_MOUSEWHEEL`, the pointer
as the GUI messages that the window procedure queues.

| Behaviour | Value |
|---|---|
| Wheel step | adds 10 to the speed, by direction only; about 100 px in all |
| Drag | adds 15% of each pointer step to the speed; the glide adds up to 1.5 times the drag |
| Each frame | position += ticks x speed, then speed x= 1 - 0.1 x ticks; a tick is 20 ms |
| Ends | the position stops at them at once, no bounce |
| Tap or swipe | a swipe once the pointer has travelled 25 px |
| Rest position | anywhere, for example -36.0 and -71.6 with 80 px rows |

`ScrollComponent`: OnUpdate `140caca50`, OnInput `140cabfe0`, OnOverMove `140cac130`, SetPosition
`140cacc60`. Items answer when the pointer lets go: `InventoryComponent::OnTouchEnd` (5.43 only,
`140bd98a0`; not checked in 5.63).

## Ours

`store_motion::Drag` already had these rules for the store and now moves the bag too
(`Hud::advance_bag`). The test `drag_moves_like_the_recorded_5_63_inventory` replays every recorded
run and stays within 0.05 px. `the_wheel_and_a_swipe_glide_the_bag_between_rows` runs the client's
own input and frame systems.

Our own additions: the Prev and Next buttons glide by one row, and the scroll bar moves the bag
without a glide.

## Gaps

- The original was recorded with its panel lowered: 34 px of the bag showed.
- The original's end stop leaves room for one more row when the last row is full. Ours stops at the
  last row.
- Our client was not scrolled with a physical mouse; window messages from another process do not
  keep the pointer inside its window.
