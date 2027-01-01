# Weather rendering trace, 2026-12-15

The Ghidra bridge returned Android ARM64 2.994 libgrowtopia.so [ForceBackground](../evidence/world-features/00a59fa4.c) and [individual methods](../evidence/weather-render). Windows 2.994 /WindowsGame/Growtopia v2-994/Growtopia.exe xref 140343e58 → 14012915d in 1401290b4 confirms City uses the same five assets and rain_loop. This is historical static evidence. No modern runtime transition was observed.

[World state and callback trace](world-features.md) precedes this switch. Current overrides base unless zero. The scene initializes against world and viewport dimensions, updates with elapsed time and renders relative to camera. 4 and 23 fall through to Default. 21 toggles a default scene flag. Night receives a variant. IDs 28, 29, 34, 41 and 42 depend on tile settings. Haze RGB for 24–27 is magenta, orange, green, cyan. 31 uses green and an additional flag. IDs above 46 need modern evidence. Addresses name individual .c files. Missing methods indicate inheritance or unresolved evidence.

| ID | Scene | Android functions | Texture and audio stems |
|---|---|---|---|
| 0 | Default | Background_Default 00afd5c4, Init 00afdc60, Update 00afded0, Render 00afdee0 | sun, hills3, hills2, hills1, cloud |
| 1 | Sunset | Background_Sunset 00aface0, Init 00afb468, Render 00afb4c8, Update 00afb6c4 | sunset, sunset_water, sun, cloud_red |
| 2 | Night | Background_Night 00afb6d4, Init 00afc2b4, Render 00afcaac, Update 00afcfd0 | night_back, moon, stars, hills3, hills2, hills1 |
| 3 | Desert | Background_Desert 00afe34c, Init 00afed48, Update 00afee00, Render 00aff078 | desert_sky, sun, desert_hills2, desert_hills, desert_wobbly |
| 4 | Default | Background_Default 00afd5c4, Init 00afdc60, Update 00afded0, Render 00afdee0 | sun, hills3, hills2, hills1, cloud |
| 5 | City | Background_City 00aff24c, Init 00b00084, Render 00b004d4, Update 00b00970 | city_sky, city_skyline, city_clouds3, city_clouds2, city_clouds1, rain_loop |
| 6 | Harvest | Background_Harvest 00b00b94, Init 00b0139c, Render 00b015d0, Update 00b01760 | sunset, moon2, field_back, field_front |
| 7 | Mars | Background_Mars 00b01764, Init 00b02334, Render 00b025ac, Update 00b029f4 | mars_back, moon, stars, hills3, hills2, hills1 |
| 8 | Spooky | Background_Spooky 00b02aa4, Init 00b039f0, Render 00b03dc4, Update 00b04444 | evil_sky, moon3, spook_house, field2_back, field2_front, city_clouds3, city_clouds2, city_clouds1 |
| 9 | Maw | Background_Maw 00b048f4, Init 00b04fbc, Render 00b0507c, Update 00b051c8 | sky_twirl, wind_loop |
| 10 | Blank | Background_Blank 00b053ac, Init 00b0540c, Render 00b0545c, Update 00b05534 |  |
| 11 | Snow | Background_Snow 00b05538, Init 00b05d94, Render 00b062d4, Update 00b067cc | snowy_hill, hills2, hills1, snow_clouds1 |
| 12 | Growch | Background_Growch 00b06c94, Init 00b07ea0, Render 00b08294, Update 00b08ba4 | city_sky, snowy_hill, hills2, hills1, city_clouds3, city_clouds2, city_clouds1, wind_loop |
| 13 | GrowchHappy | Background_GrowchHappy 00b096b8, Init 00b09f4c, Render 00b0a324, Update 00b0aafc | snowy_hill, hills2, hills1, snow_clouds1 |
| 14 | Undersea | Background_Undersea 00b1b054, Init 00b1b668, Render 00b1b724, Update 00b1b88c | under_back, water_ray |
| 15 | Warp | Background_Warp 00b1bc34, Init 00b1c110, Render 00b1c3e8, Update 00b1c5a0 | warp_back, stars |
| 16 | Night | Background_Night 00afb6d4, Init 00afc2b4, Render 00afcaac, Update 00afcfd0 | night_back, moon, stars, hills3, hills2, hills1 |
| 17 | Night | Background_Night 00afb6d4, Init 00afc2b4, Render 00afcaac, Update 00afcfd0 | night_back, moon, stars, hills3, hills2, hills1 |
| 18 | Party | Background_Party 00b20cf0, Init 00b20e28, Render 00b21660, Update 00b21930 |  |
| 19 | Pineapple | Background_Pineapple 00b305c0, Init 00b306a8, Render 00b30e34, Update 00b318d4 |  |
| 20 | NightSnow | Background_NightSnow 00b0b5ec, Init 00b0be48, Render 00b0c1d0, Update 00b0c6d8 | snowy_hill, hills2, hills1, city_clouds2 |
| 21 | Default | Background_Default 00afd5c4, Init 00afdc60, Update 00afded0, Render 00afdee0 | sun, hills3, hills2, hills1, cloud |
| 22 | Wolf | Background_Wolf 00b35a50, Init 00b369f4, Render 00b36c70, Update 00b37194 | new_sky, sky_wlf, moon, stars, hills3, hills2, hills1 |
| 23 | Default | Background_Default 00afd5c4, Init 00afdc60, Update 00afded0, Render 00afdee0 | sun, hills3, hills2, hills1, cloud |
| 24 | Haze | Background_Haze 00b2baa8, Init 00b2c368, Update 00b2c4a8, Render 00b2c95c | haze, city2_skyline, sunset |
| 25 | Haze | Background_Haze 00b2baa8, Init 00b2c368, Update 00b2c4a8, Render 00b2c95c | haze, city2_skyline, sunset |
| 26 | Haze | Background_Haze 00b2baa8, Init 00b2c368, Update 00b2c4a8, Render 00b2c95c | haze, city2_skyline, sunset |
| 27 | Haze | Background_Haze 00b2baa8, Init 00b2c368, Update 00b2c4a8, Render 00b2c95c | haze, city2_skyline, sunset |
| 28 | Haze | Background_Haze 00b2baa8, Init 00b2c368, Update 00b2c4a8, Render 00b2c95c | haze, city2_skyline, sunset |
| 29 | Pineapple | Background_Pineapple 00b305c0, Init 00b306a8, Render 00b30e34, Update 00b318d4 |  |
| 30 | Pagoda | Background_Pagoda 00b97230, Init 00b97e08 | sky_pg, moon, stars, hills3_pg, hills2_pg, hills1_pg |
| 31 | Haze | Background_Haze 00b2baa8, Init 00b2c368, Update 00b2c4a8, Render 00b2c95c | haze, city2_skyline, sunset |
| 32 | Jungle | Background_Jungle 00b1c7ac, Init 00b1dfa8, Render 00b1e084, Update 00b1e928 | jungle_hills, jungle_hills2, jungle_zigarat, jungle_tree, jungle_tree02, jungle_fern, jungle_sky, haze, jungle_forground |
| 33 | BalloonWarz | Background_BalloonWarz 00b0fecc, Init 00b10404 | sun, cloud, Balloon_01, Balloon_02, Balloon_03, Balloon_04, Balloon_05, Balloon_06 |
| 34 | Blocks | Background_Blocks 00b114a8, Init 00b11524, Render 00b11720, Update 00b117fc |  |
| 35 | Autumn | Background_Autumn 00b2cf24, Init 00b2cf84, Update 00b2ea78 | autumnsunset, sun, hills2, hills3, hills1, cloud_red, particles, autumn_front |
| 36 | Heart | Background_Heart 00c03c04, Init 00c0419c, Update 00c054e0 | sun, cloud_red, a_heartbg, w_heart_01, w_heart_02, w_heart_03, w_heart_04, w_heart_05, w_heart_06 |
| 37 | StPatricks | Background_StPatricks 00b1e92c, Init 00b1e984, Update 00b20b88 | green_hills3, green_hills2, green_hills1, shamrock_1, shamrock_2, shamrock_3, shamrock_4, shamrock_5, shamrock_6, cloud, sun, b_skybg |
| 38 | IceAge | Background_IceAge 00c06b7c, Init 00c06bd4, Update 00c074d0 | icebg_skybg, icebg_1, icebg_2, icebg_3 |
| 39 | Volcano | Background_Volcano 00c05554, Init 00c05678, Update 00c06778, Render 00c06a80 | mtn_skybg, mtn_vulbg1, mtn_vulbg2, mtn_vulbg3, mtn_vulbg4, mtn_clouds1, particles2 |
| 40 | FloatingIslands | Background_FloatingIslands 00c07694, Init 00c07750, Update 00c0af34 | float_skybg, float_clouds12 |
| 41 | Mascot | Background_Mascot 00bfe924, Init 00bfea40, Update 00c00144 | particles |
| 42 | DigitalRain | Background_DigitalRain 00c01660, Init 00c01ac0, Render 00c02b10, Update 00c0304c | drain_skybg |
| 43 | Monochrome | Background_Monochrome 00c00614, Init 00c00fd4, Update 00c01224, Render 00c01234 | sun_monochrome, hills3_monochrome, hills2_monochrome, hills1_monochrome, cloud_monochrome |
| 44 | Treasure | Background_Treasure 00c0b088, Init 00c0bbf8, Update 00c0c188, Render 00c0c3b4 | mtn_3, mtn_2, mtn_1, cloud, mtn_sky, haze |
| 45 | Surgery | Background_Surgery 00c0caec, Init 00c0dbec, Render 00c0dc90, Update 00c0e4f4 | su_hill2, su_hill3, su_skyline1, su_skyline2, su_skybg, su_hill1, cloud |
| 46 | Bountiful | Background_Bountiful 00c0e52c, Init 00c0ee20, Update 00c0f090, Render 00c0f0a0 | sun, b_hills3, b_hills2, b_hills1, cloud |
| - | Clouds | Background_Clouds 00afa330, Update 00afa94c, Render 00afab5c |  |
| - | Customizable | Background_Customizable 00b0c83c, Init 00b0cb28, RenderObject 00b0cd34, Update 00b0d038, RenderObject 00b0d164, Render 00b0d3bc, RenderObject 00b0d97c |  |

## Particle paths

* City 00b00084/00b00970/00b004d4 owns raindrop position, scale and depth. Drops recycle at bounds and move down 600 and left 200 times (0.5 + depth/2) per second. Clouds advance at 10, 20 and 30. Rendering subtracts camera X times depth and rotates atlas cell (1,3) by 20 degrees. Audio loops separately.
* Snow 00b05d94/00b067cc/00b062d4 creates a viewport-dependent snowflake vector, advances it and draws from the shared particle image. Growch, GrowchHappy and NightSnow also call Snowflake::Init or Update.
* Customizable 00b0cb28/00b0d038/00b0cd34 owns render objects at stride 0x428 in this build. Balloon Warz, Autumn, Heart, St Patricks, Volcano, Ice Age and Floating Islands configure layers or sprite sets in Init. See 00bad5d4, 00ae04d8 and 00a73c54 for emitter construction, individual flake and bubble handling. These are separate from weather-specific parameters.
* Digital Rain 00c01ac0/00c0304c/00c02b10 maintains two sets of DigitalRainString records, initializes them using the view rectangle and updates each string. Maw 00b051c8 submits types 54 and 56. Warp uses stars. Undersea draws rays.

## Windows modern extensions surveyed before implementation

Replaced by "The weathers of 5.x" below; kept for the item numbers.

The installed %LOCALAPPDATA%/Growtopia/cache/items.dat is v27 with SHA256 672786329EBEEE823C8086B0742809AB852C8DB7547015BC33064A279ABD697B. Decoded via the Rust ItemDatabase reader, the field named audio_volume supplies the numeric selector on these conventional action 41 records. These are proposed visual associations based on name, file presence and image dimensions under %LOCALAPPDATA%/Growtopia/game, not observed native rendering. cache/game only supplied bg_pc among the matching bg_* names.

| ID | Item | Proposed layers or unresolved association |
|---|---|---|
|47|8896 Meteor Shower|night and moving stars, no dedicated meteor file found|
|48|8836 Stargazing|night and stars, no dedicated stargazing file found|
|51|10286 Celebrity Hills|hills*_growtopia, association uncertain|
|59|11880 Plaza|bg_pp sky, cloudsmoonstars, mountains2 and cityfront1|
|60|12054 Nebula|bg_nb sky and layers 1–3|
|61|12056 Protostar Landing|bg_stp sky, 1, 2_1, 2_2, 3, 4|
|62|12408 Dark Mountains|bg_dm sky and layers 1–4|
|64|12844 Mt. Growmore|bg_mg sky and 1, 2_1, 2_2, 3|
|65|13004 Crack in Reality|bg_cir pieces 1–8, including 480x480 central texture and two 800x900 sides|
|66|13070 Nian’s Mountains|bg_lnynn sky, layers 1–3 and clouds 1–3|
|69|13640 Realm of Spirits|bg_rlm sky and layers 1–8, 96x32 sprite strip unresolved|
|70|13690 Black Hole|bg_bh sky, sta, hal, pivot and rings 1, 2-4, 3, fx strip unresolved|
|71|14032 Rainin’ Gems|item 112 in tiles_page1 (22,1), falling over a default landscape, specific background unresolved|
|72|14094 Holiday Haven|bg_hhvn sky and layers 1–4, car animation unresolved|
|76|14598 Neptune’s Weather Machine – Atlantis|all seven bg_NWM 1920x1080 layers share screen registration. Proposed order bg, shadow, RaysBack, castle, frontRock, RaysFront, frontLayer. Ray pulsing is approximate.|

The ten later machines that survey missed are 79 Dragon's Keep (`WM-Draconic_Layer*`), 80 Emerald City (`bg_EC`), 81 Ancestral Plane (`bg_acwm`), 82 Black Digital Rain, 83 South Pole (`bg_SP`), 85 Concert Lights (`bg_cl`), 87 Bedawang Nala (`bg_BN`), 88 Paradise City (`bg_pc`), 77 Pinuski's Petal (`bg_PPH`) and 500 Infinity (unresolved). A test checks the whole item-to-ID table against the installed catalogue.

## State and settings

```mermaid
flowchart LR
  M[Map trailer: base at 20, current at 24] --> S[World state]
  B[OnSetBaseWeather] --> S
  C[OnSetCurrentWeather] --> S
  S --> A{current nonzero?}
  A -->|yes| I[active = current]
  A -->|no| J[active = base]
  I --> K[scene + 1 s white fade]
  J --> K
  T[Machine tile extra / world-lock mascot] --> K
  K --> R[back pass, world, front pass, labels and HUD]
```

Punching a machine sends an ordinary punch. The server decides and replies with a callback; the client never toggles weather on its own.

* Map trailer: 36 bytes, u16 base at offset 20 and u16 current at offset 24. Corroboration: one 5.59 live capture (docs/evidence/5.59-packets/.../world-structure.json) has 4 at offset 20. No capture with a nonzero current value exists yet, so offset 24 rests on the 2.994 field order.
* Windows 1401b1350 (current) and 1401b11dc (base). Current plays `terraform.wav` on a change and on a repeat of 28, 29, 34, 41 or 42. Base is silent. 0 and 4 swap silently when the base is 0.
* `TileExtra::Serialize` (Android 00942f30): kind 0x28 is one u32; kind 0x31 is item u32, gravity i32, flags u8 (1 spin, 2 invert sky).
  * 3694: bytes 1..3 are RGB. 5000: background item, default 14. 6854: nonzero plays music. 3832: item, gravity, flags. 6280: gravity and flags, with both items packed in the second guild word of the world lock. Without a mascot, 41 shows the default sky.

## Implementation

`client/src/weather.rs` holds state and settings, `weather_scenes.rs` the back-to-front scene tables, `weather_sim.rs` the integrating particles and `weather_draw.rs` the drawing. `weather_layers.rs` and `weather_config.rs` run the weathers of 5.x.

* Units: s = width/512 for hill strips, S = width/1024 for sprites. Strips wrap at -(camera.x * depth), times zoom only in snow scenes 11, 12, 13 and 20, rounded as in Windows 14012d6dc. RenderObject layers move at speed/60 of the camera.
* Hills: offsets -46, +60, 0 and depths 0.2, 0.4, 0.6. Clouds are drawn between them by depth band.
* Native particle budgets are kept: 250 flakes and 100 items scale with detail * min(1, 2/zoom); 200 raindrops, 200 stars, 50 bats, 30 rays, 20 hazes, 200 + 30 digit strings, 64 balloons or hearts, 256 ash flakes.
* Foreground pass: snow (11, 12, 13, 20), half the haze (24-28, 31), jungle fog and ferns, autumn leaves, eight shamrocks, ash, half the mascot items.
* Detail 0.1 or lower keeps only the sky; clouds need more than 0.4; front haze needs 0.6.
* Loops: rain 5; wind 9 and 12; 37 and 42 name MP3s that the installed game ships as OGG.
* Mars (7) multiplies gravity by 0.75. See [swimming.md](swimming.md) for the antigravity branch.

## Accuracy and gaps

* Scenes 0-46 except 34 were recorded in the patched 2.994 client; see Native comparison below. Automatic checks cover strip offsets, walking scroll, rain columns and machine state; the rest was compared by eye, in frozen pictures. Nothing here is a parity claim for 5.62.
* 0-46 follow the decompiled classes. Placement and motion of random objects use our own random stream, so individual clouds, plants, leaves and hazes sit elsewhere than in a given native session. Still approximate: cloud sizes and drift in 33-37, sway curves, aurora phase and hue timing, smoke lifetime, jungle plant order, Party's random stream, Growch2's extra particles.
* 47 and above: see "The weathers of 5.x" below.
* 500 Infinity shows the default sky in the original too. Its cycle list is for the server, which sends each weather in turn; nothing in the client reads it (5.43).
* CheckWeatherCycle (00946d2c), the timed 38/39/40 rotation, has no callers in the client: the server sends each weather.

## The weathers of 5.x

Traced 2027-01-01. Names and structure come from the 5.43 classes `Background_*` and
`Background_ConfigRenderObject`. Every scene's setup function was found in the 5.63 dump by its file
names; constants marked "confirmed" were compared there, the others are 5.43 only. Nothing was compared
with the running original yet.

| ID | Scene | 5.63 setup | Constants |
|---|---|---|---|
| 47, 48 | Night and Warp again | `WorldRenderer::ForceBackground` | 5.43 only |
| 49 | Ascended | 14027281b | 5.43 only |
| 50 | Destroyed | 140276893 | 5.43 only |
| 51 | Default with the Growtopia hills | 14025c4e1 | 5.43 only |
| 52 | Dungeon; its art is not installed: ordinary sky | 1402772eb | - |
| 53 | Legendary City | 140279ca0 | 5.43 only |
| 54 | Blood Dragon | 14027579a | 5.43 only |
| 55 | Prince of Persia | 14027c577 | 5.43 only |
| 56, 57 | no scene of their own: ordinary sky | `ForceBackground` | 5.43 only |
| 58 | Radical City | 14027ca8e | 5.43 only |
| 59 | Plaza | 14027c2c7 | confirmed |
| 60 | Nebula | 14027af44 | confirmed |
| 61 | Protostar | 14027c824 | 5.43 only |
| 62 | Dark Mountains | 140276128 | 5.43 only |
| 63 | Assassin's Creed | 140272f3e | 5.43 only |
| 64 | Mt. Growmore | 14027ad14 | 5.43 only |
| 65 | Crack in Reality | 140012b19 | 5.43 only |
| 66 | Nian's Mountains | 14027b284, 14026ccd0 | layers confirmed |
| 67 | Rayman | 14027cd68 | confirmed |
| 68 | Steampunk | 14027ec7f | 5.43 only |
| 69 | Realm of Spirits | 14027d1ef | confirmed |
| 70 | Black Hole | 140275349, 1402a5840 | confirmed |
| 71 | Gems | 140268050 | number of gems confirmed |
| 72 | Holiday Haven | 14027962c | 5.43 only |
| 73 | Fenyx | 140277c03 | 5.43 only |
| 74-81, 83-88 | `GameData/WeatherRenderers/*.xml` of the installed game | 140a96b60-140a975f0 | rules confirmed |

The layered scenes (`Background_Customizable`):
* Layers are sorted by depth once. Each frame a layer moves by camera way * seconds * its rate. A jump of
  more than 100 pixels keeps the last way. At an edge it starts again at the other one.
* Scales follow the width or height of the window, so a new size sets the scene up again.
* The floating ship of 68 and the dragon and wisps of 53 are pushed once per frame in the original.
  Ours scales the push by time, as at 60 frames a second.
* 66 really has the height of the window as its right bound (confirmed in 5.63). Its fog therefore
  jumps when it starts again, as in the original.

The XML weathers: the file's root name gives the number through `GameData/Configs/WeatherTypes.yaml`.
Files are read from the installed game and never copied. Turns and tints a file sets last into its next
frame, which is why the sky of South Pole (83) is upside down. `SetFlip` with a period is not
supported; no installed file uses it. A weather whose files or art are missing shows the ordinary sky.

## Native comparison (patched 2.994, private server)

Raw data in docs/evidence/parity-2994: `native-weather-draws.json` (every sprite per frame), `native-weather-camera*.json` (three camera/zoom states), `native-weather-walk.json` (before and after walking). Scripts are in `harness/`.

Observed and implemented:
* Strip offsets ignore zoom, except in 11, 12, 13 and 20. `parallax_offsets_match_native_recordings` checks this.
* Scene 44's half-width mountains repeat once per screen.
* Star type 0 is invisible; 16 and 17 have 100 fixed stars and a 100-particle tail.

* Object scenes (33, 35-40) scroll by walking only: shift = dt * speed * camera delta, ignored when the delta exceeds 100 px. Balloons and hearts have speeds 33..49 and widths 0.2..0.8.
* Star glyphs are types 0..6. A star spinning backwards stops at angle 0. Colours per scene are in `star_tint`.
* Comet (16, 17; Android 00afc87c, 00afcfd0, 00afd31c): 100 additive particles steering toward a point ahead of the head. The orbit uses the game clock: a day for 16, two minutes for 17. That clock counts from zero when the game starts until the server sets it (00991128, 0098f4f0). The message that sets it is not identified, so ours always counts from start.
* Colour haze (24-28, 31): channels vary independently between half and full. Back hazes cover the sky. Front hazes add light: in the native pixels the grey avatar turns white while the dirt stripes keep their contrast. The hooked GL blend state did not show this, so it is inferred from pixels.
* 32, 38, 39, 40, 44, 45 use recorded positions, speeds and sizes. 22 draws wolves in front of the hills, with the moon cut by the top edge.
* Digital rain (42; 00c01f20, 00c0320c): all strings share 16 px columns, one string per column; a string without a free column waits. Front strings fade over their own length after the head leaves the bottom.
* 34: smart-edged items use their surrounded frame, so the wallpaper has no seams. Compared by screenshot only; the draw hook could not attach.

* Black hole (9): 20 swirls a second spiral into (width / 2, height / 4) of the world, with a tentacle for every fifth, drawn over the tiles (Android 00b051c8, 00951b24, 009561d8). Desert (3): the sun is 3.0-3.1 times its art and ignores zoom.

### Machines

`harness/machines.py` drove the native client through 28 steps and read World +8c/+90 and the scene built by the renderer (+c0); result in `native-weather-machines.json`, replayed by `machines_match_the_recorded_native_client`.

* Confirmed: current overrides base, clearing it returns to base, a base change under an active machine stays hidden, both survive leaving and rejoining, 41 without a guild mascot builds scene 0, and the settings of 3694 and 3832 decode as listed above. An unknown item in 3832 becomes dirt.
* Native reads the packed 3694 colour as signed: blue above 127 turns negative. Ours keeps the intended blue. Whether 5.62 still has this is unknown.
* Not covered: the punch itself came from server commands, not a click in the native client. For 5000, 6280 and 6854 only the built scene was read, not the setting. Nothing was compared with live 5.62.
