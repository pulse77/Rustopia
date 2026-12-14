# December 5.59 gameplay capture

This is an offline client replay and a synthetic loopback server test. The capture has a clean stop and reports 29 drops. It cannot establish complete gameplay parity. The [counts](counts.json) include 1,804 received and 766 transmitted packets. The session came from the user. Neither original client was launched for these checks.

## Evidence and coverage

| Sequence or family | Observed and implemented | Limit |
| --- | --- | --- |
| RX69 | After tiles, 12 opaque bytes, u32 count and last UID, a 16-byte record per object, then 16 opaque bytes. One item 223, UID 1. Rust checks finite positions, UID bounds, duplicates and exact tail length. Fixture maps now carry the live drop ledger across rejoin. | Inferred from this map and two empty October maps. Unknown weather fields and counter wrap remain open. |
| RX95, subtype 34 | One table of 13 tracks followed by 1,294 segments. Rows have kind, ID and seven floats. Subsequent headers carry kind, ID, mode 3, two endpoints and a scalar. Rust keeps the latest segment by ID per map. | No visual assignment, server AI, interpolation, or collision assumed. These are separate from avatar movement. |
| 485 TX state updates | The harness applies recorded position, velocity, grounded and facing flags. RX2082–2086 freeze, kill and schedule correction to (1440,736) and thaw with a 2,000 ms delay. Replay checks death and later recovery. | Input keys, jump timing, exact impact source, camera and intermediate frames need matched video/input evidence. |
| 193 tile requests | 179 fists, three wrenches, eleven placements or seed attempts. 126 consecutive fist requests per coordinate within one second had median spacing 203.985 ms. Existing 200 ms edit cooldown retained. 130 damage packets and 50 tile changes received. RX692/713 permit visual damage on special modern tiles without discarding their extras. | The cooldown is consistent with this session. Hit thresholds, server rejection and drop RNG are not inferred from a median. |
| TX473/567/654 | Sign, boombox and public lock responses serialize against captured controls. RX475/570/658–659 update tiles. The fixture places sign, boombox and lock at (52,24), (53,24), (49,24). | Both boombox boxes off gave flags 0x60. Public and silence bits in the mock are guesses. No music simulation. Lock settings beyond public access are partial. |
| TX951/967, RX974 | Rock Seed 11 plus Cave Background Seed 15 yields Sign Seed 21. | The fixture uses existing recipes and growth policy. |
| TX2388/2392/2426/2446, RX2430/2451 | Lava Seed 5 plus Dirt Seed 3 yields Wood Block Seed 101 at two coordinates. | Exact fruit rolls and mature harvest behavior remain open. |
| TX883, RX885, TX905 | Self wrench opens the diary route. Rust supplies a local instructional dialog, with Done sending the observed completion action. | The route contains no native layout. Collection history, rewards and onboarding progress remain open. |
| TX1033–1372 | 20 store scripts. Two featured navigations, one gem entry, 17 buy requests, three closes. Six category routes plus Home. Negative price fields accepted without treating them as gems. | Home routing and alternate currency presentation are inferred. Selection and timed overlays are retained as data. Only Door Pack purchases are enabled. |
| TX1157, RX1160–1172 | Door Pack costs 15 gems. Balance 25 to 10, subtype 13 grants one Door 12 and one Sign 20. The receipt goes to console and hint. Rust asks before spending. The fixture checks both grants on a copy before committing and rejects repeat purchase at 10 gems. | The mock sends an immediate balance, while RX1160 specifies 400 ms. No real billing, persistence or account operations. |
| TX1291/1300, TX2514/RX2516 | Friends portal and showfriend action. Mock list is empty. Modern chat strips the observed metadata prefixes and accepts the omitted queue flag. | Other moderation and localization envelopes and social relationships remain unknown. |

## Verification boundaries

The Rust test processes 2,326 replay records. It decodes every retained RX through Session, including callbacks that can fall through without an effect. It drives 37 TX actions, checks the generated text or dialog bytes for 35, and lets the two enter_game actions come from the media gate. It injects movement snapshots. The other 244 outgoing packets are counted separately and excluded from this replay, including login and binary requests. No login tokens or raw packet payloads are published.

Outstanding families include subtype 17 and 35, UI event and onboarding payloads, particle visuals, achievement effects, emoticon updates, social/account flags and secondary currency behavior. Outer type 6 telemetry is counted only. The fixture uses placeholder pages outside Item Packs. It does not emulate the full service. The existing 2.994 protocol stays separate.

## Reproduce from the workspace root

The decoded replay uses the native cache at %LOCALAPPDATA%/Growtopia/cache/items.dat, v27, 16,606 records, SHA256 672786329ebeee823c8086b0742809ab852c8db7547015bc33064a279abd697b. The isolated listener uses GrowtopiaServer/GrowtopiaGame/items.dat, v26, 23,617 records, SHA256 8002e037237735170ebc0d5b6210d8e4904cf9f460006db38d9494b570cdce3c. The fixture skips an entire recipe if any name, ID, growth metadata or seed action mismatches. This allowed 745 recipes to load despite a Cigar Seed mismatch. The live fixture does not validate the native cache.

```powershell
$id = '20261213T045828285Z-pid9640'
$capture = "$env:LOCALAPPDATA/GrowtopiaRewrite/analysis/5.59-packets/$id"
python "docs/archive/5.59/5.59-packets/$id/summarize.py" $capture
Set-Location client
$env:GT_MODERN559_REPLAY = "$capture/replay.bin"
python scripts/modern559-prepare-replay.py --capture $capture --output $env:GT_MODERN559_REPLAY
cargo test --locked modern_full_capture_replay -- --ignored --nocapture
$fixture = "$PWD/validation/modern559-$([guid]::NewGuid())"
$env:GT_FIXTURE_PORT = '19364'
./scripts/modern559-build-fixture.ps1 -OutputDirectory $fixture
./scripts/modern559-run-fixture.ps1 -FixtureDirectory $fixture -GamePort 19364
try {
    Start-Sleep -Seconds 2
    cargo test --locked modern559_live_private_fixture_gameplay -- --ignored --nocapture
} finally {
    ./scripts/modern559-run-fixture.ps1 -FixtureDirectory $fixture -Stop
}
```

The private replay contains account data. Keep it outside the repository. Use an unused port pair and a fresh fixture directory. Only the copied listener changes. The supplied server and any existing listeners remain untouched.

## Results on December 13

The standard suite passed 199 tests with seven ignored. Separately, both private capture tests passed (December 1,804 RX and October 562 RX). The synthetic gameplay test passed on ports 19364 and 19365 with headless media substitution, including both splice pairs, one mock motion segment, diary completion, friends list, sign, boombox, lock, block placement and breaking, inventory, Door Pack grant, insufficient funds, death, respawn and rejoin. The release build succeeded. No visual comparison to a running 5.59 client was performed.

For the next comparison, record the same session with the display and inputs visible. Prioritize the jump and hazard sequence through respawn, the moving entities around the player, the first diary visit and store confirmation through receipt. A capture with a full inventory and a denied purchase would also distinguish the mock rejection policy from server behavior.
