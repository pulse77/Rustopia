# Windows 2.994 renderer and animation observations, 2026-12-12

## Scope

Reused the supplied patched Growtopia.debuggable.exe in TEST. Verified the
path and module base for PID 8080. The SHA256 guard is in trace.py. Ghidra
HTTP bridge 8089 confirmed /WindowsGame/Growtopia v2-994/Growtopia.exe at
0x140000000 in GrowtopiaReversal-v2.994. The JSON decompilations and core.txt
came from that program. Saved and read back comments for cloud draw, cloud
step and walk. Runtime probes used local Frida Python 17.31.1, separate from
the REA provider. No on-disk patch was applied. Each probe unloaded and
detached. The client stayed responsive. Timestamps are UTC epoch milliseconds.

The graphics probe observed GDI SwapBuffers and OpenGL glDrawArrays, and
captured the back buffer at frame 5. Vertex samples on frame 4 contain up
to six vertices per draw. Only the fixed 1024 by 768 viewport was compared.
Static VA minus image base gives the RVA added to the current module base
(0x7ff6b3890000 here). Graphics D recorded two sequences of core 1400da838,
rear arm 1400e4a9c, body 1400e60c8, face 1400e6794, pants 1400e6dc8,
front arm 1400ec798 and 1400e0e6c. The foreground body covered x486..537,
y435..486. Graphics F records cloud motion. Graphics I confirms cadence.

## Animation

The second animation run started at tick 2026236 and ended at 2146254.
The first run saw only idle. The hooked handlers were idle 1400bf0d4, walk
1400bfff0, air 1400bf68c and transition 1400c4fb4. At the first core draw
per tick the script read the local actor via module+40a730 -> app+b10 ->
game+180 and the embedded state at avatar+3c8. Field offsets are in animation.js
and ../../animation.md. The last handler observed per tick can be overwritten
by nested calls. This is a local single-player trace.

poses.jsonl.gz contains the second run. walk-jump.tsv contains its last idle
sample before walking plus 226 active samples. Columns are dt, grounded,
vx, vy, state, body frame, limb A/B and angle A/B. The replay supplies only
the first four fields to Rust and checks the rest within 0.001. The observed
+135c value of 250 replaces a constructor default of 400 for ordinary poses.
The trace covers four jump starts and ends in the air. Equipment, actions,
remote interpolation and other speed limits require separate validation.

## Background and UI

The native render and hill functions are 14012d1e8 and 14012d6dc. Camera
origin was (1786.0884,497.9481), zoom 1.6105101, local XY (2094,770), UI
edges (801,187.6). Three hill layers started at (-358,166), (-715,378)
and (-48,514). Cloud draw 14012a488 used the virtual dispatch at +8,
50 depth-sorted records with stride 28, bounds (0,0,3200,1920), unit scale.
Creation 14012a058, advance 14012a658, step 14012a208 and sort 14012a750
support the projected cloud positions and reset logic. Local randomness,
elapsed-time integration and the population in other worlds remain estimates.

The Rust test uses synthetic flat dirt with original assets, matched HUD
positions, an independent cloud seed, a placeholder name and no console text.
Its earlier capture also lacked the flag and inventory stack. The comparison
is diagnostic, not an identical-input benchmark. Body alignment, handle
direction and label placement are estimates fitted at this zoom. The renderer
still uses CPU sampling and blending. Other panel positions, weather, menus,
clipping and frame pacing have not been verified.

## Local reproduction

Run cargo test --locked --bin growtopia-rs test_world_reference_view in
title-client for target/reference-view.png. The native and Rust images and
compare.html stay local in title-client/validation/render-dec12-d. compare.py
takes a native image and one or more Rust PNGs. Columns below are mean
absolute RGB error on a 0–255 scale and percent of exactly equal RGB pixels.
The crop boundaries are in compare.py. Offline comparison used Pillow 13
and NumPy 2.5.5. These Python tools are optional and are not linked into Rust.

| Region | Before error | After error | After exact % |
|---|---:|---:|---:|
| Full |21.574|7.801|47.43|
| Sky |19.959|10.991|47.32|
| Terrain |10.934|0.436|93.79|
| Avatar |57.712|4.910|45.03|
| Right HUD |33.435|7.536|44.82|
| Quick bar |31.502|10.592|23.49|
