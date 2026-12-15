# World features, Windows 5.62 target, 2026-12-15

## Evidence

The Rust offline reader decoded version 27 from %LOCALAPPDATA%/Growtopia/cache/items.dat, SHA-256 672786329EBEEE823C8086B0742809AB852C8DB7547015BC33064A279ABD697B. The fixture GrowtopiaServer/GrowtopiaGame/items.dat is v26, SHA-256 8002E037237735170EBC0D5B6210D8E4904CF9F460006DB38D9494B570CDCE3C. It gives different durations. Use the session catalog.

REA reported no open binary session. The Ghidra bridge returned the [static Android 2.994 ARM64 routines](../evidence/world-features/) from libgrowtopia.so, with filenames equal to Ghidra addresses. The open Windows program was /Growtopia 5.62/Growtopia.exe. Searching it for the literal current weather callback did not establish a handler. Older Windows addresses below refer only to retained 2.994 evidence. There was no matched native gameplay run or new live packet capture.

## Weather trace

1. A punch targets a tile through the ordinary edit request. The client cannot infer permission, a successful change, or an environment ID from damage. In particular, 41, 81, 89 and 134 are inventory action classes. They are not background IDs. No local sky toggle occurs on a speculative hit. The exact 5.62 server response sequence, including which machine updates come as tile changes, remains unobserved.
2. Android OnSetBaseWeather (0097e78c) updates the world short at +0x74. OnSetCurrentWeather (0097e844) updates +0x78. GetActiveWeatherType (0094a440) returns current if nonzero, otherwise base. The Rust client implements the two named callbacks for loaded modern worlds and tests base changes while overridden and clearing the override. The 16 opaque bytes after modern objects remain unassigned. Initial weather on entry without callbacks is unresolved.
3. Effective changes trigger InitWeather (00a59f78) and ForceBackground (00a59fa4). Current weather also refreshes unchanged IDs 28, 29, 34, 41 and 42. The callback handles terraform.wav and special transitions between 0 and 4. The Rust implementation currently refreshes on effective ID changes only.
4. ForceBackground dispatches by environment. The Rust first pass uses installed textures for Sunset 1, Night 2/16/17, Desert 3, City 5 and Mars 7, black for Blank 10 and the existing default sky otherwise. These layers approximate composition. City precipitation, night variants, parallax, audio and the other effects still need work.
5. The older dispatch includes Harvest 6, Spooky 8, Maw 9, Snow 11, Growch 12/13, Undersea 14, Warp 15, Party 18, Pineapple 19, NightSnow 20, Wolf 22, haze variants 24–28 and 31, Pagoda 30, Balloon Warz 33, Autumn 35, Heart 36, St Patricks 37 and Surgery 45. Follow the switch in 00a59fa4 for constructor arguments and fallback paths. A machine name alone is insufficient to assign a 5.62 enum.
6. For configurable scenes the old renderer looks up tiles. Examples include 28 reading color from 3694, 29 using 3832, 34 calling Blocks::SetupFromTile, 41 using 6280 and guild state, and 42 using 6854 for Digital Rain. These require refreshed settings even when the ID stays the same. CheckWeatherCycle (00946d2c) counts enabled bits 2–4 and uses an interval in seconds. GetCurrentWeather (00946dbc) indexes enabled entries 38, 39 and 40 in order, returning zero outside that list. This is not evidence for modern Infinity machine configuration.
7. Remaining test sequence on a controlled world should record the initial map, first permitted punch, same-ID configuration change, second punch, competing machines and rejoin. Compare tile extras, callback values, active sky and any sound. Include denied edits. The supplied fixture has no established implementation of this full sequence.

## Other observations

- Death Spikes 162 use action 6, texture type 4. Installed game/tiles_page1.rttex SHA-256 F5977FBB3DDF2E7F2AC2DFE9B8DE5DAF5EA27303D9CD698C14CEF0A1DC84B367 has right, down, left, up and radial alpha silhouettes at row 0 columns 25–29. Android ChooseVisual (0094e398) has no type 4 case. The Rust fallback always selects 25. Test an isolated tile, each cardinal support, conflicting supports and adjacent spikes before assigning precedence.
- Android IsProvider (0093cdac) tests extra 9. GetProviderString (00940178) subtracts growth from the catalog duration. Science Station 928 uses 43200 seconds, Cow 866 and Chicken 872 use 86400, ATM 1008 uses 79200. The client shares whole-second clock handling with trees and preserves the longer 10656 record separately. Permission-specific wording is incomplete.
- Windows [DrawTile](../evidence/tile-prompts/1402aed48.c#L1340) scales action 51 at bottom center by 0.3 + 1.2 times growth / 1000. Android 0093eb68 computes percentage. The client applies this to Bunny Egg 610 with extra 15. Decorative Easter Eggs 2544–2554 are ordinary action 17. Missing instances in the reported world still need a tile sample.
- Android DrawWater (00a6ed04) uses flag 0x400 and opacity 170. ChooseVisual_Flag (0094fd78) treats boundaries as wet. The client reuses the eight-neighbor frame table, with no claim of exact diagonal parity. Subtype 5 full tiles replace flags. The subtype 3 bucket 822 toggle is a tested hypothesis. Swimming is visual only. No movement or buoyancy changes.
- Local session logs ending pid18488-1, pid18488-0, pid3304-4 and pid3304-3 failed after Screen Door 858 at [58,23]. The reason was not logged. In pid7352-0 an explicit entry denial was followed by a successful map in the same session. Nothing establishes a level restriction. Modern destination map parse errors now request the selector and retain the error. Real server disconnects and login failures remain distinct.

## Modern machine catalog

Filtered by action 41 or the English name containing Weather Machine. This is a discovery list and may omit differently named devices.

| Item | Name | Action |
| --- | --- | --- |
| 932 | Weather Machine - Sunny | 41 |
| 934 | Weather Machine - Night | 41 |
| 946 | Weather Machine - Arid | 41 |
| 984 | Weather Machine - Rainy City | 41 |
| 1210 | Weather Machine - Spooky | 41 |
| 1364 | Weather Machine - Snowy | 41 |
| 1490 | Weather Machine - Nothingness | 41 |
| 1750 | Weather Machine - Warp Speed | 41 |
| 2046 | Weather Machine - Comet | 41 |
| 2284 | Weather Machine - Party | 41 |
| 2744 | Weather Machine - Pineapples | 41 |
| 3252 | Weather Machine - Snowy Night | 41 |
| 3446 | Weather Machine - Spring | 41 |
| 3534 | Weather Machine - Howling Sky | 41 |
| 3694 | Weather Machine - Heatwave | 81 |
| 3832 | Weather Machine - Stuff | 89 |
| 4242 | Weather Machine - Pagoda | 41 |
| 4486 | Weather Machine - Apocalypse | 41 |
| 4776 | Weather Machine - Jungle | 41 |
| 4892 | Weather Machine - Balloon Warz | 81 |
| 5000 | Weather Machine - Background | 81 |
| 5112 | Weather Machine - Autumn | 41 |
| 5654 | Weather Machine - Valentine's | 81 |
| 5716 | Weather Machine - St. Paddy's Day | 81 |
| 6280 | Weather Machine - Guild | 89 |
| 6854 | Weather Machine - Digital Rain | 81 |
| 7644 | Weather Machine - Frozen Cliffs | 41 |
| 8836 | Weather Machine - Stargazing | 41 |
| 8896 | Weather Machine - Meteor Shower | 41 |
| 10058 | Infinity Weather Machine | 134 |
| 10286 | Weather Machine - Celebrity Hills | 41 |
| 11880 | Weather Machine - Plaza | 41 |
| 12054 | Weather Machine - Nebula | 41 |
| 12056 | Weather Machine - Protostar Landing | 41 |
| 12408 | Weather Machine - Dark Mountains | 41 |
| 12844 | Weather Machine - Mt. Growmore | 41 |
| 13004 | Weather Machine - Crack in Reality | 41 |
| 13070 | Weather Machine - Nian's Mountains | 41 |
| 13640 | Weather Machine - Realm of Spirits | 41 |
| 13690 | Weather Machine - Black Hole | 41 |
| 14032 | Weather Machine - Rainin' Gems | 41 |
| 14094 | Weather Machine - Holiday Haven | 41 |
| 14598 | Neptune's Weather Machine - Atlantis | 41 |
| 14802 | Weather Machine - Pinuski's Petal Purrfect Haven | 41 |
| 15150 | Draconic Weather Machine - Dragon's Keep | 41 |
| 15240 | Weather Machine - Emerald City | 41 |
| 15764 | Weather Machine - Ancestral Plane | 41 |
| 15802 | Weather Machine - Black Digital Rain | 81 |
| 15860 | Weather Machine - South Pole WinterFest | 41 |
| 16094 | Weather Machine - Concert Lights | 89 |
| 16282 | Weather Machine - Bedawang Nala | 41 |
| 16406 | Weather Machine - Paradise City | 41 |
