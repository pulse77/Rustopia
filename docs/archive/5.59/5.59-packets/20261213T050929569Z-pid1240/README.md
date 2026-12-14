# 5.62 multiplayer foundation

The second December 13 recording identifies game version 5.62 and protocol 228 in seven full login packets. The initial token packet has protocol 228 without a game version. This supersedes the modern 5.59 selection. The older folder, script and replay variable names are preserved so existing capture paths keep working. Windows 2.994 remains selectable separately.

## Play on a private fixture

Choose 5.62 in the launcher. Existing saved 2.994 choices are respected. With the matching installed catalog, the standard client and server fields point to %LOCALAPPDATA%/Growtopia and its cache/items.dat. The ordinary launcher server hosts TEST. For two worlds, use the commands below instead of the launcher's Start server button. Connect two Rust guests to the same TEST endpoint. Use distinct guest names. No official service or native client is required.

| Action | Control or location |
| --- | --- |
| Choose a world | Use the category menu, world name field or a world button. In a world use `/go BUYWINGS` or `/go TEST` on the paired fixture. |
| Interact with a player | Select the wrench, then click the avatar. The fixture offers Trade, Message, Add Friend, Show Clothes, Ignore and Report. Reporting displays a local unavailable notice. Friends are a one-way session list. |
| Trade | Select Trade, select an inventory item and press F6. Enter the quantity. F7 approves the offer, F8 cancels. Review the separate final dialog. See [trade details](trade.md) for chat commands and server checks. |
| Use a door | Press E near the tile or right-click it. TEST (46,24) leads to (54,24). The Adventure Door returns on the second choice. The exit at (50,24) returns to the menu. |
| Set a checkpoint | Walk onto (55,24). Respawn returns there. Activate (56,24) for the trade reminder. |
| Chat and emote | Send normal chat or try `/omg` and `/troll`. The fixture sends actor-targeted actions. The Rust effect is a short speech bubble. |
| Shop | Open Store, select Item Packs, then Door and Sign. The 25-gem starter balance covers one 15-gem pack. The server checks funds and inventory space. |

Run from client in PowerShell. The two isolated processes use ports 19364 to 19367. Each has its own map, players, inventory and currency. Transfer creates a new guest on the destination. It does not transport possessions or trade state. Never use these mocks for real transactions.

```powershell
$fixture = "$PWD/validation/modern559-$([guid]::NewGuid())"
./scripts/modern559-build-fixture.ps1 -OutputDirectory $fixture
./scripts/modern559-travel-fixture.ps1 -FixtureDirectory $fixture -GamePort 19364 -InstalledMedia
$game = "$env:LOCALAPPDATA/Growtopia"
./dist/growtopia-rs.exe --protocol 5.62 --server 127.0.0.1:19364 --assets $game --items "$game/cache/items.dat" --screen online
# After play
./scripts/modern559-travel-fixture.ps1 -FixtureDirectory $fixture -Stop
```

## Capture evidence

[Packet counts and source hashes](counts.json) cover 2,240 incoming packets, 268 outgoing packets and 34 reported drops. The clean stop cannot recover missing packets. Use the [aggregate reader](../20261213T045828285Z-pid9640/summarize.py) to regenerate counts. Raw data and replay files stay private.

- RX70, 257, 496 and 2469 load four 100 by 60 maps. BUYWINGS has 19 drops with a last UID of 56. The parser retains newly aligned extra bodies without interpreting unfamiliar gameplay semantics. After the discriminator, types 14 and 21 contain a length-prefixed string plus 23 or 5 bytes. Types 22 and 58 are empty, 23 and 40 have four bytes, 24 has eight, 35 has four plus a string, 44 has five plus a counted u32 list, 47 has seven and 54 has a length-prefixed body. Auction block 15546 has a u32-sized blob even with the extra bit clear.
- Of 42 spawns, only the four local spawns carried the type marker. The other 38 were remote. 809 received movement updates use the existing avatar interpolation. Modern skin colors accept signed or unsigned 32-bit values. Actor-specific country, role, guild, billboard, equipment and transform state is retained or applied and cleared on removal or transfer. Some fields still lack a visual interpretation.
- World menu RX239 and TX244–253 establish categories. Four level denials precede BUYWINGS. The mock rejects guests below the observed thresholds for BUYWORLD (35), BUYPLAT (20), BUYGRASS (25) and BUYWING (15). TX2432 demonstrates direct joining from a loaded world.
- TX729, 777, 846, 1234 and 1298 use subtype 7. The matched tile IDs at those locations are 11136, 1682, 4722, 4722 and 410. RX1302 sets respawn index 3355. RX731, 785 and 818 request a 1,000 ms camera transition. Linear interpolation and the fixture door destinations are provisional.
- RX659 names TRADE, NOPUNCH, IMMUNE, NOWAR and ANTIGRAVITY. All four map headers have the same flags value, so the client reads the anchored world-entry notice. On the paired fixture BUYWINGS denies fist edits and the Rust client halves base gravity. These are mock choices. TRADE, IMMUNE and NOWAR are retained labels without independent combat or permission rules.
- TX1340 and 1436 lead to two player popups. TX1465 through RX1808 cover a one-sided 131-Dirt offer cancelled by the other player. Completion is demonstrated only by the synthetic two-client test. RX850 carries a notification and sound. RX1424 and RX1766 carry action strings.
- Auction browsing at TX2199 and TX2279, the join at TX2432 and the final bid UI route at RX2515 are evidence only. No bid submission was observed.

## Verification and limits

The Rust suite passed 204 tests with nine ignored by default. Three private replays passed separately, with 562, 1,804 and 2,240 received packets. The newest replay injects 180 local motion snapshots, drives join and leave transitions and checks four maps, seven redirects, six dialog callbacks, world flags, checkpoint and trade lifecycle. Peak simultaneous actor count was 31. Passing this replay does not prove that every callback has a visible effect or that all outgoing packets match.

The three loopback tests passed with the explicit headless media substitution. They exercised movement replication and removal, skin and chat, the player popup, a cancelled trade and completed gift, door and adventure choices, checkpoint respawn, both splice recipes, the store, category navigation, level denial and TEST to BUYWINGS to TEST. To repeat, use a fresh fixture without -InstalledMedia, set GT_FIXTURE_PORT to 19364, then run each command separately.

```powershell
cargo test --locked
cargo test --locked modern559_live_private_fixture_gameplay -- --ignored --nocapture
cargo test --locked modern_trade_loopback -- --ignored --nocapture
cargo test --locked modern_travel_loopback -- --ignored --nocapture
$capture = "$env:LOCALAPPDATA/GrowtopiaRewrite/analysis/5.59-packets/20261213T050929569Z-pid1240"
$env:GT_MODERN559_REPLAY = "$capture/replay.bin"
python scripts/modern559-prepare-replay.py --capture $capture --output $env:GT_MODERN559_REPLAY
cargo test --locked modern_full_capture_replay -- --ignored --nocapture
```

Separate packaged-client checks used local media validation, rendered the TEST world to a PNG, walked, jumped and landed, and followed a redirect to BUYWINGS. The v27 loopback policy skipped 43 missing optional MP3 tracks. The older 2.994 asset folder failed the modern media gate on game/pets/ptdag_immortal.rttex. No original client was launched and no interactive GUI or native timing parity is claimed.

| Catalog source | Version and count | SHA256 |
| --- | --- | --- |
| %LOCALAPPDATA%/Growtopia/cache/items.dat, capture and packaged checks | 27, 16606 | 672786329ebeee823c8086b0742809ab852c8db7547015bc33064a279abd697b |
| GrowtopiaServer/GrowtopiaGame/items.dat, headless tests | 26, 23617 | 8002e037237735170ebc0d5b6210d8e4904cf9f460006db38d9494b570cdce3c |
| gameFiles/Growtopia v2-994/items.dat, older asset check | 26, 16434 | 0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a |

## Future work

| Theme | Next evidence and implementation |
| --- | --- |
| Multiplayer | Match a two-view recording of interpolation, packet loss, appearance transforms, guild and billboard artwork. Verify late joins and liveness over longer runs. |
| Movement, damage and modifiers | Compare simultaneous inputs and video for jumps, hits, knockback, respawn, immunity, combat restrictions and normal versus anti-gravity movement. Replace provisional strengths and rules. |
| Trade | Capture a successful two-sided transfer, multi-stack editing, inventory-full rejection, timeouts, disconnects and confirmation layout. Add persistence only with an authoritative inventory service. |
| Travel | Match selector pagination and search visuals, guest identity continuity, account inventory handoff, failed transfers and production world directory behavior. |
| Doors and checkpoints | Verify auto-activation, zoom curves and exact trigger range. Add configurable destinations, access checks and persistent checkpoints. |
| Player menus and social | Match controls and icon layers, native messaging, mutual friendship, ignore and reporting flows, overhead effects and multilingual chat. |
| Auction | Implement listing pagination, sorting, bid validation, close times and results after observing submitted and rejected bids. |
| Shop, diary and events | Keep the basic pack transaction. Defer full store layouts, Battle Pass, limited offers, alternate currencies, diary collection and reward persistence. |
| Moving entities and visual effects | Identify subtype 34 sprites, speed units, collision and AI. Recover particle, achievement, onboarding, clothing, sound and event effects. |

## December 13 screenshot follow-up

The first five supplied window captures use a 1024 by 768 client area. The Rust client uses these dimensions for the remote wrench popup, [trade controls](trade.md), selector console, world field and wrapping button rows. The selector keeps packet targets separate from labels and places headings at their packet positions. Extra pages are a local fallback. Home routing remains unknown. The copied listener supplies the six remote actions and static battle notices. It has no player guild, rank or level source.

The crowded world image documents overlapping names, flags, effects and HUD elements. Their exact layering and animation remain open. These screenshots guide layout only. No matched native runtime comparison was made in this pass.

The Rust suite passed 206 tests with nine ignored by default. The separate two-guest trade loopback passed on the rebuilt private listener. A render test checks both trade button positions at two inventory heights and writes target/trade-panels.png when the local reference assets are available.
