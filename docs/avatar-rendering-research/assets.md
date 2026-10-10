# Avatar atlas evidence

This pass reads the supplied 2.994 Windows assets without modifying them. It
does not launch the original client. Asset inspection is static evidence, not
runtime parity verification.

## Provenance and reproduction

`evidence/assets/inspect_atlases.py` mirrors the established RTTXTR/RTPACK
reader in `title-client/src/assets.rs`: zlib payload from RTPACK offset 32,
texture dimensions at 8/12, original dimensions at 20/24, first mip at 124.
Stored image rows have OpenGL lower-left origin; contact sheets flip them to
top-left display coordinates, matching `Canvas::blit`.

`evidence/assets/atlas-metadata.json` retains every supplied file's SHA-256,
dimensions, per-cell alpha bounding boxes, and decoded-cell SHA-256. Bounding
boxes are `[left, top, right-exclusive, bottom-exclusive]`. No proprietary
decoded image is committed: inspection PNGs are under the ignored
`title-client/validation/avatar-atlas/` directory.

Ghidra confirmed `Growtopia.exe`, Windows x86-64, base `0x140000000`, path
`/WindowsGame/Growtopia v2-994/Growtopia.exe`. The loader at `0x1400e1a7c`
is retained by the layers pass in `evidence/layers/1400e1a7c.c`. Windows
grid helpers `0x1400824b0` (grid counts) and `0x1400824f4` (pixel cell sizes)
are retained in `evidence/assets/grid-helpers.json`. Android ABI/layout is
not used in these conclusions.

## Verified dimensions and cells

| Asset | Stored dimensions | Original dimensions | Native cell size | Evidence |
|---|---:|---:|---:|---|
| player_head | 128 x 64 | 128 x 64 | 32 x 32 | Loader +0x50, pixel-size helper |
| player_arm | 8 x 16 | 6 x 10 | 6 x 10 | Loader +0x60, pixel-size helper |
| player_arm_thumbsup | 16 x 16 | 16 x 10 | 8 x 10 | Loader +0x98, pixel-size helper |
| player_puncharm | 256 x 64 | 200 x 48 | 20 x 48 | Loader +0x88, pixel-size helper |
| player_extraleg | 16 x 16 | 16 x 16 | 8 x 16 | Loader +0x90, grid 2 x 1, assembly verified |
| player_face | 256 x 256 | 256 x 256 | 32 x 32 | Loader +0x78, grid 8 x 8 |
| player_eyes | 256 x 256 | 256 x 256 | 32 x 32 | Loader +0x68, grid 8 x 8 |
| player_eyes2 | 256 x 256 | 256 x 256 | 32 x 32 | Loader +0x70, grid 8 x 8 |

The shirts/pants/feet inspection also divides their 256 x 256 originals
into 32 x 32 cells. That segmentation fits their visible artwork; their
equipment atlas selection still requires the item/rendering path. It is
not a claim of complete equipment animation recovery.

## Why the initial renderer had missing limbs

The 4 x 2 `player_head` cells are body/clothing combinations, not a walking
sprite strip. In Windows `0x1400e60c8`, the column is built from whether
shirt and pants item IDs are nonzero: no equipment gives column 0, shirt
gives 1, pants gives 2, both gives 3. The row is separately chosen by
equipment/state conditions. The ordinary zero-equipment row is 0.

Decoded cells corroborate this: all four columns have the same head, but
columns 1/3 have bare chests, while 2/3 have bare hips/legs. Row 0 has opaque
extent `[5,0,27,28]`; row 1 ends at y24 and omits the bottom segment. Advancing
these rows/columns as a walking animation changes clothing and removes
parts of the body.

Arms are separate textures. The head image alone cannot supply them.
`player_arm` is a single 6 x 10 drawing, all within its original dimensions.
Thumbs-up has two 8 x 10 cells; puncharm has ten 20 x 48 cells with differing
alpha extents. Neither ordinary limbs nor puncharm can be implemented as
32 x 32 head frame cycling.

The extra leg texture is particularly easy to misread. Its two 8 x 16
cells have only a one-pixel-tall opaque strip at the top: cell 0 has alpha
at x0..5, cell 1 at x4..7. All other rows are transparent. The native leg
draw path stretches the cell vertically using `(leg_delta + 2)`; the
one-pixel strip becomes the visible leg extension. A whole 16-pixel opaque
rectangle would be incorrect. Native positions/scales come from the leg
draw function retained as `evidence/render/legs-1400e60c8.c`.

The decompiler omitted the extraleg loader's grid arguments. Focused
assembly at `0x1400e207e` sets R8D=1; at `0x1400e2081` EDX=RSI-0x12 with
RSI=0x14; `0x1400e208b` calls the grid-count helper. Thus the grid is 2 x 1,
not a guess from visible pixels. The narrowed instruction evidence is
`evidence/assets/loader-extra-leg-assembly.json`.

`player_face`, `player_eyes` and `player_eyes2` are overlapping expression
layers. Eyes includes eye whites/black pupils and expression shapes;
eyes2 contains thin highlights/pupil overlays. The prior face-only pass
cannot reproduce the large white eyes visible in the user's Windows
comparison. Choosing and tinting those layers must follow the render path.

## Remaining limits

This evidence establishes supplied atlas contents, row orientation and
the loader divisions. It does not establish all skin replacements,
special equipment exceptions, sprite pivot behavior, rotation filtering,
or state-to-expression timing on its own. Those depend on Windows callers
and animation state, documented by the complementary render/animation
passes. Original-client direct measurements remain deferred by user
instruction.

## Native rotation and tint backend follow-up

Windows `SurfaceAnim` constructor `0x140082408` writes vtable
`0x140331188`; its slot +0x18 contains `0x140080764`, the `BlitEx` backend.
The table bytes are retained in `evidence/assets/windows-surfaceanim-vtable.json`.
`BlitEx` calls `0x140081538` (SetupForRender), which calls `0x140089a68`
with the angle and pivot. That routine pushes the matrix, translates by
the pivot, and calls `glRotatef(angle,0,0,+1)` without negating the angle.
Windows orthographic setup `0x140089690` uses `glOrtho(0,w,h,0,-1,+1)`.
Thus a positive rotation is clockwise in top-left screen coordinates:
`x'=pivot_x+cos(angle)*dx-sin(angle)*dy`,
`y'=pivot_y+sin(angle)*dx+cos(angle)*dy`.

When rotation is nonzero, `BlitEx` subtracts the pivot from both rectangle
coordinates before submitting vertices. The decompiler omitted those
arguments, but assembly `0x140080841` through `0x14008085b` loads both
coordinates, XORs their sign bits, and calls the rectangle-adjust routine.
Combined with the caller's screen-anchor-plus-pivot calculation, the
transform rotates the sprite around an absolute screen pivot.

Windows `0x1400815f8` implements tint/blending. Packed color is
`0xBBGGRRAA`: red bits 8..15, green 16..23, blue 24..31, alpha 0..7.
For normal blending each byte is scaled by **1/256**, as shown by the
shift-by-eight followed by `1/65536` multiplication passed to `glColor4f`.
The maximum byte 255 therefore becomes 0.99609375. The special completely
white/non-alpha/mode-zero early return relies on the existing white GL
state instead. Mode 2 additionally premultiplies RGB by the alpha byte;
other nondefault blend modes have distinct GL blend factors.

Android names corroborate these matches: `Surface::BlitEx` at `00851438`,
`Surface::SetupForRender` at `0085122c`, `PushRotationMatrix` at `00854544`,
and `Surface::ApplyBlendingMode` at `0085114c` have the corresponding
call structure and formulas. The Windows routines and assembly establish
the behavior; Android is supporting discovery evidence. Raw Windows and
Android backend results are retained under `evidence/assets/`.
