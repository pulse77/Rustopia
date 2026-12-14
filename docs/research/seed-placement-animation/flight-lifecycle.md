# Seed placement flight lifecycle

These are static Windows 2.994 findings from the explicit Ghidra program
`/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe` in `GrowtopiaReversal-v2.994`.
The supplied executable is unchanged. No original-runtime observation is
claimed in this pass.

`1401c4960` creates a fixed-destination EffectObject (type2), discovered as
Android's named `EffectManager::AddScaleToPosFromPosEffect`, then corroborated
in Windows. Windows `1401c3cb8` updates that record; `1401c41d4` draws it.
Manager `1401c4b54` updates and erases dead records; `1401c4bf0` draws the list.
Callers `1401aba60` and `1401ab92c` put these after the world update/render,
respectively (retained `flight-call-order.json`).

## Windows record fields

Offsets below are relative to the 64-byte value, excluding the linked-list
node's 16-byte links.

| Offset | Meaning | Seed factory value |
| --- | --- | --- |
| 0 | Item ID | Selected seed |
| 4,8 | Destination center | Tile origin + (16,28.8) |
| c,10 | Current center | Avatar collider center x minus20, collider top y |
| 14 | Acceleration ramp | 0.1 |
| 18,1c | Velocity vector | 0,0 |
| 20 | Item quantity | 1 |
| 24 | Sprite scale | 1 for action19; 0.5 otherwise |
| 28 | Target mode | 2 (fixed world position) |
| 2c | Target avatar ID | -1 (unused for type2) |
| 30 | Dead flag | false |
| 34 | Opacity | 1 |
| 38 | Maximum speed | 5 |
| 3c | Expiry tick | Active timing tick +2500ms |

Decompiler `int *` output incorrectly renders many floats as numeric casts;
the retained `flightUpdateAsm.json` confirms MOVSS, ADDSS and MULSS throughout.

## Update formula

Let `d` be BaseApp's float at+30c. For the seed's type2 route, in order:

1. Remove after expiry (strict unsigned `expiry < tick`).
2. Normalize `destination - position` (zero vector stays zero).
3. `ramp = min(1, ramp + d*0.06)`.
4. `velocity += direction*ramp*d*3`; clamp its length to5.
5. `position += velocity*d`.
6. `scale = scale - scale*(d*0.01)`.
7. If the updated position is less than20px from destination, linearly
   approach both scale and opacity toward0.01 by `d*0.1`, clamping at target.
8. Mark dead when scale **or** opacity is below0.02 within that distance.

The motion continues while shrinking/fading; there is no terminal snap or
arc, and there is no flight rotation. `flight-constants.json` retains native
float bytes for0.06,0.01,0.02,0.1,3 and20.

## Timing units

Windows `140007558` updates a GameTimer embedded at BaseApp+2e0 by calling
`140062d4c`. The latter caps each raw millisecond delta at100, averages the
last8 observations and truncates that average to integer milliseconds at
timer+28. It writes timer+2c as `delta_ms/20.0`, proving that BaseApp+30c is
the same value. Thus the reconstruction's unsmoothed seconds conversion is
`d = dt_seconds*50`, not60. Native smoothing is a separate timing behavior.
It also compensates the previous tick when raw-minus-average is1..4ms.
Source and assembly are retained in `timer-update.json`, `timerUpdateAsm.json`
and `baseapp-update.json`.

## Drawing

For type2, `1401c41d4` forms a world top-left equal to
`position - (16*scale,16*scale)`, transforms that position through the camera,
then calls `140234710` with `cameraScale*scale`, white color with opacity
`trunc(alpha*255)`, quantity1 and flags2 (suppressing the quantity label).
There is no rotation parameter. Original seed DrawItem uses16px atlas cells
inset by8px inside the32px item bounds, so visible flight size is
`16*scale` world pixels, centered at the current position. Base and overlay
colors retain original metadata, with the overlay's usual0.6 alpha multiplier.
This is compatible with passing centered32*scale bounds to the existing
`draw_icon` composition.

`flight-item-draw.json` retains the DrawItem seed branch, and
`flightDrawAsm.json` verifies its caller's scale, alpha, quantity and flags.
Saved repeatable Ghidra comments for the update, draw and timer routines are
recorded in `flight-annotations.json`. The remaining acceptance gap is a
matched original-runtime seed-flight recording, especially frame pacing.
