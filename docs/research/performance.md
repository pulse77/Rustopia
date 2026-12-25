# Reconstruction performance investigation — 2026-10-10

The current bottleneck is full-resolution CPU image composition. Bevy displays a
single sprite containing the completed RGBA canvas; tiles, fonts, HUD panels and
avatars are sampled and blended by the Rust application before upload. This is
the rewrite's implementation, not an architectural requirement recovered from
the original client.

## Measurement method

Machine: Intel Core i7-1360P (12 cores/16 logical processors), Iris Xe integrated
graphics, driver 31.0.101.3688. Rust 1.99.0, Bevy 0.18.1. Measurements are sequential;
no builds or other benchmark instances ran during the retained CPU samples.
External application activity and laptop power/thermal state were not controlled,
so compare distributions and regard the numbers as machine-specific.
Resolution labels describe CPU canvas/logical window dimensions. Windows DPI
scaling can increase the physical swapchain/screenshot dimensions; the normal
1024×768 smoke window produced a 1536×1152 GPU screenshot on this desktop.

The baseline source is commit `75cacd9` (benchmark instrumentation, preceding
renderer changes). CPU cases run the existing production composer with original
textures/fonts and deterministic synthetic state. Each has 10 warmups and 120
measured iterations; movement has 12,000 measured iterations. Timers cover the
named operation only, excluding asset/item decoding, scene setup, filesystem/PNG
output and hash computation. Pixel hashes are FNV-1a over the final RGBA canvas;
they are equality checks, not cryptographic proofs of compatibility.

World fixtures are 100×60 and 250×250 (62,500 tiles, within the reader's limit),
with ordinary dirt/rock/cave gaps/backgrounds, one local avatar and five inventory
stacks. Zooms are 2 and 1; the default inventory and console panels are open.
These are renderer fixtures, not world dumps from the server or original game.
The movement microbenchmark exercises one ordinary player step; it excludes
network polling, multiplayer and the complete session update.

Selected metadata authority:
`gameFiles/Growtopia v2-994\items.dat`,
version 26, 16,434 records, SHA-256
`0482DEC215C2A579E1DAB182016D0D11C7FE24EC73F53243E871795A66230B2A`.
The file is read directly, with no legacy catalog substitution. Supplied assets,
saves, server data and executables were not modified.

The separate window benchmark runs synthetic walking/jumping gameplay through
an actual Bevy window with the same full-frame image path and default VSync.
It discards 60 warmup frames, then measures 120 update intervals, CPU composition
and CPU image assignment. Update intervals include rendering/presentation waits
and scheduling between updates, but are **not** GPU timestamps or an independent
measurement of displayed FPS. This harness omits the normal network/input/session
systems. It checks renderer performance, not live multiplayer performance.

## Findings and priorities

Retained comparisons cover 1024×768 and 1536×1152. An incomplete exploratory
1920×1080 run and an early pilot overlapping a build were excluded. The larger
CPU baseline had substantial timing variation; report medians and tails rather
than treating one average as a universal result.

CPU composition, release profile, **median milliseconds**:

| Case | Resolution | Before | After | Speedup | Before/after p95 |
| --- | --- | ---: | ---: | ---: | ---: |
| Title | 1024×768 | 55.34 | 27.33 | 2.02× | 58.86 / 29.81 |
| Gameplay, 100×60, zoom 2 | 1024×768 | 64.70 | 14.63 | 4.42× | 70.48 / 15.96 |
| Gameplay, 100×60, zoom 1 | 1024×768 | 64.67 | 15.16 | 4.27× | 69.36 / 16.78 |
| Gameplay, 250×250, zoom 2 | 1024×768 | 66.22 | 14.90 | 4.44× | 71.99 / 16.77 |
| Title | 1536×1152 | 126.92 | 64.21 | 1.98× | 165.64 / 68.22 |
| Gameplay, 100×60, zoom 2 | 1536×1152 | 181.74 | 34.70 | 5.24× | 266.67 / 40.39 |
| Gameplay, 100×60, zoom 1 | 1536×1152 | 165.87 | 36.19 | 4.58× | 280.58 / 44.59 |
| Gameplay, 250×250, zoom 2 | 1536×1152 | 145.54 | 34.37 | 4.24× | 168.26 / 42.09 |

Actual Bevy window harness, release profile:

| Resolution | Mean update interval before → after | Median before → after | p95 before → after | Mean CPU composition before → after |
| --- | ---: | ---: | ---: | ---: |
| 1024×768 | 76.58 → 17.69 ms | 76.31 → 17.64 ms | 82.25 → 19.07 ms | 73.41 → 14.78 ms |
| 1536×1152 | 163.91 → 39.95 ms | 160.93 → 39.40 ms | 182.19 → 44.48 ms | 159.14 → 34.92 ms |

CPU image assignment in the window was still about 1.0/2.1 ms after the change,
versus 0.8/1.7 ms before. No upload optimization is claimed; the speedup came
from composition. The 1536×1152 harness still exceeds the 16.67 ms budget for
60 updates/second. These timings support the GPU migration below, not a claim
that all resolutions now reach 60 FPS.

Raw retained CSVs and optimized-run machine/executable metadata are in
`evidence/performance/`. The preserved baseline window
executable SHA-256 is
`E73FFA0175615D698816FB224696F02A3B43E268CC87A71755BAE09D7AF99817`;
optimized release SHA-256 is
`30987806EE7C7B58784B4858F02A77DA2CDD688309D307622EF7F712620C936A`.

## Implemented changes and checks

* Skip menu composition on the world page, including its overwritten message
  overlay; the world caller draws the overlay after gameplay as before.
* Reuse a scratch buffer of horizontal texture coordinates/weights for all rows
  of a blit; calculate vertical samples/row offsets once per row. Split nearest
  and bilinear loops, skip identity tint arithmetic and blend contiguous pixel
  slices after clipping once. Preserve the original interpolation/rounding and
  lower-left texture origin, rather than changing filtering quality.
* Restrict tile traversal to camera-visible rows/columns with conservative edge
  padding. Keep original world indices, neighbor lookups and layer order. Search
  for the fallback door only when there is no local player.
* Package `dist/growtopia-rs.exe` from `cargo build --locked --release`.

All rendered CPU fixture hashes matched the baseline at both resolutions.
`cargo test --locked` passed all 81 tests, including a new 960-case comparison
against the pre-optimization sampler covering filtering, flip, tint/alpha,
padded textures, offscreen quads, cropping and fractional clipping. Existing
avatar, crack, HUD, network and original-asset checks also passed. Both baseline
and optimized real-window runs collected all 120 frames per resolution.
The packaged release also passed `--smoke-test` with a synthetic absent-save
path: GPU screenshot, keyboard text event, settings and menu flow. The screenshot
was inspected after capture; the package hash matches the measured release.
No original-client comparison or live-server benchmark was performed, and these
changes do not establish native behavior/protocol parity.

* Gameplay previously drew the bilinearly filtered generic menu texture across
  the whole canvas, then immediately replaced every pixel in the world renderer.
  At 1024×768 that unused draw took a median 26.7 ms in release.
* The sampler repeated source-coordinate calculation, clamping, rounding,
  row-address arithmetic and clip/bounds checks for every destination pixel.
  Scaled title/HUD textures make this work proportional to window pixel count.
* Every world pass inspected every tile, including offscreen tiles; the camera
  also scanned for a main door even when a local player supplied its center.
* The package script selected the development profile (`opt-level=1` for the
  client). At 1024×768 the baseline gameplay median was 74.9 ms in development
  versus 64.7 ms in release. Release alone did not solve the rendering bottleneck.
* The synthetic movement step was below 0.001 ms. Full-frame cloning was roughly
  0.5 ms at 1024×768 and 1.2 ms at 1536×1152. These did not account for the large
  composition times; this does not rule out server, network or crowd costs.

## Next architectural optimization

Move gameplay tiles, avatar layers and bitmap-font/HUD quads to GPU drawing with
the existing original asset readers. Upload decoded atlases once, retain texture
handles and batch visible quads. Preserve layer ordering, atlas origin/padding,
nearest/bilinear selection, clipping, tint/alpha, camera and glyph metrics. Compare
against the CPU composer and retained captures as each pass migrates; GPU blending
can otherwise change colors/edges. This remains implementation work, not a measured
speedup or a completed migration.

In the pinned Bevy source, the MAIN_WORLD|RENDER_WORLD image path clones modified
images during extraction (`bevy_render/src/render_asset.rs`), and `GpuImage` prepares
data-backed images using `create_texture_with_data`
(`bevy_render/src/texture/gpu_image.rs`). Thus the full-frame canvas path also has
extraction and texture creation/upload costs beyond the timed CPU image assignment.
A persistent texture updated via the render queue is an intermediate option;
direct GPU drawing addresses the much larger measured sampling cost as well.

After that migration, profile real connected play (many avatars, dropped objects,
edits, resize/zoom and cold startup). Cache tile batches/chunks and stable HUD
geometry with invalidation on acknowledged edits, neighboring connection changes,
inventory/chat updates and settings. Avoid reducing physics frequency to hide
rendering lag, since rendering—not the isolated controller—dominated these cases.

## Reproduce

From `client/`:

```powershell
.\scripts\benchmark.ps1
.\scripts\benchmark.ps1 -Profile debug -Sizes 1024x768
.\scripts\benchmark.ps1 -Window -Sizes 1024x768,1536x1152
```

The script builds before measuring, runs resolutions sequentially and records
environment, executable hash, items hash and Git state beside the CSVs under
`validation/performance/`. It refuses existing result files. CPU cases can also be
run directly with `--benchmark NEW.csv --benchmark-samples 120 --size 1024x768`;
window mode uses `--benchmark-window NEW.csv`. Both exit automatically and use
synthetic state without opening the native save or connecting to a server.
## December 12 engine review

The Update chain in runtime/mod.rs runs input, network polling, player movement,
smoke checks, drawing and exit persistence in order. Several systems mutate the
same Client resource. Keeping this ordering preserves same-frame responses
and input. CPU rasterization dominates the measured cases. Splitting systems
alone would still leave that work on the frame path.

The release CPU benchmark uses a synthetic world and original assets. From
client run growtopia-rs.exe with --assets "..\gameFiles/Growtopia v2-994"
--benchmark NEW.csv --benchmark-samples 35. The five files in
evidence/engine-dec12 are in run order before,
after, control, repeat, final. Before and control use the previously packaged
9bf34a9 renderer. After and repeat include the sampler, atlas and buffer
changes. Final also reuses the scene camera for bubbles and defers connection
status formatting. Each number is a median in milliseconds at 1024 by 768.
External machine load varied. The runs measure combined changes, without
isolating the time saved by individual sampler or tile optimizations.

| CPU operation | Before | Control | After | Repeat | Final |
|---|---:|---:|---:|---:|---:|
| Title |48.59|37.72|15.25|18.33|15.52|
| Online |38.90|24.91|6.11|7.01|5.63|
| Gameplay 100x60 zoom 2 |49.42|51.81|19.54|24.80|18.21|
| Gameplay 100x60 zoom 1 |47.79|47.95|22.06|28.55|17.81|
| Gameplay 250x250 zoom 2 |47.74|48.17|18.83|25.91|17.19|

All common image hashes matched. The final same-size image copy took 0.114 ms
versus 0.730 ms for a fresh clone in the same run. This covers CPU memory
only. No GPU frame times, native runtime or network throughput were measured.
The 100x60 zoom 2 p95 of 21.24 ms still exceeds a 60 Hz budget before upload.

Rendering now skips transparent and uniform straight-alpha filter taps.
The world pass caches a tile atlas only across consecutive matching IDs,
and validates each distinct item once per load. HUD and talk bubbles share
one camera projection. The benchmark and presenter use the same buffer
update method. Resize still recreates the image.

Next measure the live presentation path separately from composition. A useful
boundary for further changes is an immutable per-frame scene containing
camera, actor poses and HUD state. Keep network and physics updates independent
of whether a frame is presented. Track dirty tile regions and animation clocks
before skipping any draws. The current full redraw still covers moving clouds,
avatar animation, particles, timers and overlays.

## December 23 pass: parallel world drawing

Compared with the renderer at `e37ffc4`, using the installed 5.63 assets and
`items.dat` v27 (16,622 records, read in place) on the same i7-1360P laptop.
The benchmark now reads that catalog and has a `busy` scene: rain, many block
kinds, water, damaged tiles, 21 dressed players, 200 drops, a full console and
talk bubbles. `--benchmark-window` draws that scene.

Median milliseconds, alternating runs of both builds, best of four:

| Case | 1024x768 before | after | 1920x1080 before | after |
|---|---:|---:|---:|---:|
| Gameplay 100x60 zoom 2 | 24.3 | 4.9 | 59.1 | 10.9 |
| Gameplay 100x60 zoom 1 | 26.1 | 5.3 | 60.4 | 12.5 |
| Busy zoom 2 | 62.3 | 10.5 | 117.4 | 20.7 |
| Busy zoom 1 | 50.2 | 10.7 | 95.1 | 18.4 |
| Title | 6.9 | 5.7 | 15.9 | 12.9 |

The busy scene in a real 1920x1080 window went from 77-80 ms to 25-26 ms a
frame. Absolute times moved by up to 60% between sessions on this laptop (an
earlier run of the old renderer measured 35-38 ms for gameplay at 1080p), so
compare only alternating runs. All pixel hashes matched. The live game path was
not measured against a server.

Changes:

* The world view runs the same draw pass once per horizontal band, one band per
  core (at most 16). Each thread rasterizes only its rows, so blend order per
  pixel is unchanged. Draw code must depend only on the canvas it is given, and
  code that edits `pixels` directly must use `held_rows` and `row_start`.
* Filtered sampling computes the four channels together with SSE2 on x86-64.
  Other targets, iOS included, keep the scalar formula and were not measured.
* Unfiltered sampling skips clear texels before tinting them.

Tried without a measurable gain, and not kept: a cheaper `round`, and a thread
pool that lives between frames (starting 15 threads costs about 1.2 ms a frame).
More than one band per thread was slower, because each band repeats the tile
walk.

Where the time goes now: per-pixel work. The sky layers, HUD panels and tile
shadows are the largest parts. A GPU renderer remains the larger step.

## December 23 GPU canvas prototype

With `Canvas::list` set, the canvas primitives list quads instead of painting
(`gpu_list.rs`). `gpu.rs` draws them with wgpu 27 into an offscreen RGBA8
image, and `gpu.wgsl` repeats the CPU sampling per pixel. Only `--benchmark`
uses it; the game still draws on the CPU. It runs the plain and busy scenes,
times record plus GPU completion, and writes a CPU and a GPU PNG of each.

Median milliseconds on the Iris Xe (Vulkan), against the parallel CPU path:

| Case | 1024x768 CPU | GPU | 1920x1080 CPU | GPU | 2560x1440 CPU | GPU |
|---|---:|---:|---:|---:|---:|---:|
| Gameplay zoom 2 | 4.4 | 4.5 | 12.5 | 7.5 | 18.4 | 5.0 |
| Gameplay zoom 1 | 4.9 | 4.8 | 13.8 | 7.9 | 21.6 | 6.2 |
| Busy zoom 2 | 10.1 | 9.3 | 21.4 | 6.0 | 30.4 | 8.1 |
| Busy zoom 1 | 10.0 | 3.9 | 19.9 | 7.0 | 30.1 | 10.7 |

GPU times jitter by several milliseconds between cases. Recording alone took
0.6-2.2 ms at 1080p. A frame is 8,000-25,000 quads in 100-4,600 draw calls.
At 1080p, 0.02-0.22% of pixels differ from the CPU at all and about 0.01% by
more than 16 levels.

## December 23: the game draws on the GPU

The window now shows an image the GPU draws (`gpu_present.rs`), using Bevy's
device. The CPU canvas remains the fallback: it is used with `--cpu-render`, on
a software adapter, and when the adapter cannot view an sRGB texture as plain
RGBA8 or the pipelines fail to build. Input still uses the canvas's hit boxes.

Effects that changed pixels already drawn (avatar shadows and afterimages, the
light and flash avatar looks, the shop fade) are drawn into a layer and laid on
the frame through a colour matrix. The title sky's sun is one textured quad.
Textures are identified by a key held in `TextureData` and freed when dropped.
A clone gets its own key: the mirrored cloud is a changed clone, and sharing the
key drew it unmirrored.

Offscreen medians in milliseconds on the Iris Xe (Vulkan), CPU against GPU,
from one run per size:

| Case | 1024x768 CPU | GPU | 1920x1080 CPU | GPU | 2560x1440 CPU | GPU |
|---|---:|---:|---:|---:|---:|---:|
| Gameplay zoom 2 | 5.1 | 4.9 | 10.6 | 3.4 | 21.1 | 5.4 |
| Gameplay zoom 1 | 5.7 | 5.1 | 12.8 | 4.0 | 24.0 | 6.7 |
| Busy zoom 2 | 10.9 | 7.9 | 21.2 | 7.1 | 33.2 | 9.9 |
| Busy zoom 1 | 11.1 | 8.8 | 19.8 | 8.1 | 32.7 | 12.3 |

No pixel differs from the CPU renderer by more than 2 levels in any of these
scenes (0.01-0.33% differ at all). `cargo test gpu_effects -- --ignored` compares
the fade, flash recolour, changed texture copy and title sky.

In a real 1920x1080 window on the busy scene, two alternating runs each:

| | Frame | Drawing on the main thread |
|---|---:|---:|
| CPU | 42.7-44.7 | 36.1-37.9 |
| GPU | 16.5-16.7 | 2.8-3.0 |

16.7 ms is the display's 60 Hz limit. The laptop's speed drifts: an earlier pair
measured 24.6 ms (CPU) against 16.6 ms (GPU).

Not verified: iOS, a second GPU vendor, and a live world with these effects.
The title screen and a window resize were compared by screenshot.
`--smoke-test` failed at its first menu assertion both with this change and
without it; it was repaired on 2026-12-25.

## December 25: textures share pages

The GPU's time followed the number of draw calls, not the pixels: 1,623 calls at 640x360 took
7.9 ms, 3,367 at 1920x1080 took 8.7 ms. `gpu_sheets.rs` now packs textures onto up to eight
2048x2048 layers of one array, so a run of quads only ends where the blending changes.

Offscreen medians at 1920x1080 on the same Iris Xe, one build with the pages off and on, four
alternating runs each. The laptop ran on battery, so compare the columns, not other sections:

| Case | Draw calls | Prepare, ms | GPU, ms |
|---|---:|---:|---:|
| Gameplay zoom 2 | 169 to 6 | 2.07 to 1.58 | 4.26 to 3.40 |
| Gameplay zoom 1 | 484 to 6 | 2.72 to 1.83 | 4.71 to 3.98 |
| Busy zoom 2 | 2,144 to 46 | 6.37 to 3.16 | 8.82 to 7.02 |
| Busy zoom 1 | 3,367 to 46 | 6.87 to 3.50 | 9.50 to 5.49 |

The pixels are identical. Tried and not kept: reordering quads that do not overlap so that equal
textures meet, which saved only a tenth of the calls in busy scenes and no time.

Not measured: a real window in a live world, and iOS.
