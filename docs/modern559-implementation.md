# Captured 5.59 interactions in the Rust client

Implementation and verification: 2026-10-16–17. Source recording:
[20261014T225447848Z-pid24316](5.59-packets/20261014T225447848Z-pid24316/README.md).
This extends the existing `title-client` runtime. The default remains2.994;
modern framing and behavior are selected explicitly with `--protocol 5.59`.

## Implemented paths

| Captured flow | Implementation and verification |
|---|---|
| Hello/login | Profile227/5.59; existing private guest login works against the copied listener. Fresh authentication templates are separate; historical credentials are never embedded. |
| Four redirects | Seven variant slots; address/port, token, user, optional name, door and UUID. Flush subtype26 before resetting the old peer. `-1` retains token/UUID as in the recorded transfers. |
| Acceptance/cache | Hash validation remains mandatory; reuse requires completed media validation for that hash. Subtype24 uses the independent captured validation word1125432991, before first enter-game and after later expanded enter-game requests. Its producer is unknown. |
| Item metadata | Existing versions1–26 retained; modern cache27 adds a bounded opaque byte string. All16434 cache records and exact EOF verified, with the same accepted hash in all four captured logons. |
| Inventory before world | Modern subtype9 uses u16 count; read when metadata exists and retain across selector/joins, matching the second captured world without another snapshot. |
| Maps | Version27, five opaque pre-tile bytes, checked tiles/extras1/2/3/4/42, retained36-byte suffix. Both captured100×60 maps parse. Other object-table shapes remain unsupported. |
| Movement/jump | Existing controller reused;61-byte modern snapshots expose reliability, queue jump pulses to snapshot cadence and use an observed idle follow-up model. Captured jump header matches all61 bytes; scheduling remains inferred. |
| Respawn | Freeze/death, position callback at2000ms and teleport audio at2020ms honor their deadlines. Delayed correction releases the recorded death/freeze state. |
| Place/break | Authoritative subtype3/8 changes, inventory costs on reply, damage increments and final clearing. Live fixture verifies the loop. |
| Plant/splice | Permit modern seed requests on occupied trees; inventory removal13 and replacement tile5 remain independent authoritative updates. Captured Lava/Cave splice produces381 and fruit count4. |
| Harvest/pickup | Tree removal12, spawned Sign/Gem objects14, UID/position-sum pickup11 and authoritative removals. Gems use a separate u64 balance, never inventory item112. No immediate balance callback is invented. |
| Trash/drop | Exact form names, ordered fields, embedded pipes and quantity strings such as `01`; mutations follow server replies. |
| Self/sign/lock wrench | Captured self request's leading empty field, repeated embedded netIDs, sign text replacement, lock9640 extra bytes and public/private flag0x80. Changing public access does not remove ownership. |
| Skin/clothing | `setSkin`/`OnChangeSkin`, toggle subtype10, delayed `OnSetClothing` and Cargo Shorts removal. Optional `--skin-color U32` sends once after local spawn. |
| Gazette/dialog state | All seven scripts parse: BOM, images/links, inputs, checkboxes and repeated fields. Honor callback delays and emit subtype18 state2/0. |
| Store | Both full store scripts parse; Locks tab sends `action|buy\nitem|locks\n`; close sends `killstore` before state0. Category browsing is not a purchase. |
| Validation/world lifecycle | Separate type3 validation/join, `invitedWorld|0`, both failed joins, redirected entry, return to selector and no-newline quit. |
| Sound/feedback | Bounded delayed sounds, console messages and talk bubbles. Bubble duration/layout is reconstruction policy, not recovered native geometry. |
| Type22→21 | All five replies match `HashString(decimal ASCII challenge)` in word12. Golden61-byte replies use captured clock/context; runtime uses its own millisecond clock and latest player-parameter block. Context mappings remain inferred. |

Primary files, relative to `title-client/`: `src/protocol.rs`,
`src/network/{modern.rs,session.rs,wire.rs,mod.rs,modern559_ping.rs}`,
`src/{world.rs,inventory.rs,items.rs,avatar.rs,dialog.rs,runtime.rs,world_hud.rs}`.

## Running and verification

Build normally or run `title-client/package.ps1` for the standalone release.
From `title-client/`, select an explicit modern private endpoint:

```powershell
./dist/growtopia-rs.exe --protocol 5.59 --server 127.0.0.1:17236 --assets ../GrowtopiaServer/GrowtopiaGame --items ../GrowtopiaServer/GrowtopiaGame/items.dat
```

Private guest identity is a fixture convenience. Real account authentication
acquisition, machine fields and protected login services are not reconstructed.
`--login-file FILE` accepts fresh initial key/value lines, normalizing CRLF;
a token-only initial login additionally needs `--transfer-login-file FILE`
containing full redirected login fields. Templates have no Debug/log output.
Do not supply expired historical credentials.

The server's accepted item hash must match. Production media validation remains
enabled. The supplied assets do not establish a complete modern asset set:
validation stopped at missing `game/rainbow_phoenix_crown_23614_v2.rttex`, and
the fixture HTTP request returned404. No gate was disabled to claim a successful
interactive modern-world result.

Regression and private replay commands, from `title-client/`:

```powershell
cargo test --locked
cargo fmt --all --check
python scripts/modern559-prepare-replay.py
cargo test --locked modern_full_capture_replay -- --ignored --nocapture
cargo test --locked modern559_full_original_maps_and_catalog -- --ignored
cargo test --locked modern559_catalog27_full_native_cache -- --ignored
```

The generator validates the supplied capture and writes private replay bytes
outside the repository. The replay consumes all562 retained RX packets, two maps,
one inventory snapshot, seven dialogs/submissions, two stores and four redirects.
It checks meaningful outgoing action text and selected authoritative state changes.
It validates the matching native cache through the real hash/parser gate, explicitly
advances the headless media gate and injects recorded movement positions;
it does not establish native authentication, input physics or rendering. Some
initialization/analytics/control families intentionally have no implemented effect.

Start the [synthetic copied listener](modern559-private-fixture.md), then run:

```powershell
cargo test --locked modern559_live_private_fixture_gameplay -- --ignored --nocapture
```

This uses real loopback ENet and tests login/cache, validation, maps/inventory,
self/sign/lock forms, place/break, drop/pickup/trash, clothing/store, respawn and
leave/rejoin. The headless harness explicitly advances media without asset
validation; production has no bypass option. Position setup is controlled fixture
scene setup, not native physics validation. Fixture dialogs/timing, opaque fields
and reset-on-join empty object ledger are synthetic policies.

Dialog tests generated38 paginated local PNGs at
`title-client/validation/modern-dialog-gallery/`, covering all seven dialogs and
both stores. Available original fonts/assets and scrollable controls are used;
custom native layout, player selection and missing modern artwork differ.
No proprietary textures, complete maps/databases, account credentials or raw
private replay are committed.

## Evidence boundaries and gaps

- The capture reports five dropped records and lacks a clean stop. Modern outgoing
  chat is absent; the existing shared chat route is not newly verified for5.59.
- Only captured empty-object map shapes are admitted. Unknown extras/nonzero
  candidate object fields fail explicitly. Zero initial UID is inferred from the
  subsequent pickups, with `object_counter_verified:false` retained in state.
- Main offline metadata: version26,23617 records, SHA256
  `8002e037237735170ebc0d5b6210d8e4904cf9f460006db38d9494b570cdce3c`,
  hash3865452893. Separate native cache: version27,16434 records, hash966734738.
  The native cache matches all four recorded accepted hashes. Subtype24 carries
  independent1125432991; its producer remains unknown. [Cache evidence](modern559-native-cache/README.md)
  retains exact sources and the native/offline item9640 naming discrepancy.
- The checksum matches five recorded replies; the complete native routine,
  clock epoch and context semantics remain unverified. REA bound the correct
  modern artifact, but function analysis did not return. Its owned session was
  closed; no returned static function evidence is claimed.
- Exact movement-bit meanings, repeated spawn markers, idle/reliability timing,
  local physics, camera, bubble animation and full equipment effects need matched
  native-runtime comparison. Shared older behavior and inferred policies are
  labeled in source.
- Unexercised menu actions, arbitrary categories/purchases, native player-picker
  layout, feature flags, item transformations and analytics effects remain outside
  verified coverage. External links require user click/confirmation.

ENet delivery/reset semantics were checked through Context7's upstream
[/lsalzman/enet documentation](https://github.com/lsalzman/enet/blob/master/docs/tutorial.dox)
and installed `rusty_enet0.4.0` source. Game fields come from captured bytes and
existing Windows research, not the library docs.

## Final local validation, 17 October 2026

- `cargo test --locked`:176 passed, four local-input tests ignored by default.
- `cargo test --locked -- --ignored --nocapture`:all four passed, covering the
  full private replay, both captured maps, cache27 and loopback gameplay.
- `cargo fmt --all --check`:passed. `package.ps1`:release built and copied to
  `title-client/dist/growtopia-rs.exe` (compiler dead-code warnings remain).
- Packaged release, default2.994 profile:TEST load, chat, break/pickup/place and
  request-route probes passed against an existing isolated legacy listener.
  Evidence:`title-client/validation/modern559-legacy-regression-3de3ae1bb28a4bc3be6d47415552627b/`.
  The old `world-smoke.ps1 -ValidationFixture` builder could not apply its
  historical multiplayer patch to the current supplied source; the regression
  reused a previously built fixture executable in a new output directory.
- Review fixes:top message overlays own input above dialogs; departed actor
  parameter blocks are removed; incomplete media validation cannot be reused
  across redirects. The latter two have regression tests.

These checks validate captured handler behavior and synthetic interoperability.
Full production modern-world startup remains blocked by the incomplete supplied
media set. Native5.59 physics/rendering and authentication remain unverified.
