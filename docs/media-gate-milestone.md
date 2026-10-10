# Media gate through the world-selection response

2026-10-09. The existing Rust/Bevy client now checks required item media, updates
missing/mismatched files into a separate overlay, sends `enter_game` after
successful validation and receives the server's world-selection callback.
This is a historical milestone snapshot: later work added selector input, world
loading, avatar movement, inventory and ordinary interactions. The current
package is `growtopia-rs`; see the repository README for the current run flow.
This slice stops at that callback; it does not implement the native world
selector's input/buttons, a join request, world rendering or player movement.

## Implemented flow

After ItemsValidated, GUI Connect progresses through CheckingMedia ->
AwaitWorldSelect -> WorldSelectReady. The item database is shared with the media
worker through an Arc. ENet remains serviced on the normal Bevy update loop
while the worker performs disk reads and HTTP requests. Results cross a bounded
lifecycle channel; cancellation/disconnect/failure cannot complete the session's
media gate or queue `enter_game` afterward.

`media.rs` collects nonempty texture/extra filenames with nonzero hashes.
Textures gain the `game/` prefix, extra files keep their logical path. Required
files are deduplicated and checked against their exact raw byte hashes, including
RTPACK wrappers/compressed data. An existing overlay file takes precedence over
a bundled file. Conflicting hashes or Windows case aliases fail explicitly.
See [media recovery](media-recovery.md) for exact Windows evidence and policies.

`network/media_job.rs` processes updates from the back of the collected list,
matching the recovered native queue order. It uses the acceptance callback's
CDN host and prefix. A bare host selects HTTP, including an explicit fixture
port; an explicit HTTP/HTTPS origin is supported. URL segments are constructed
from confined relative filenames. Credentials in origins, alternate schemes,
queries/fragments and origin path components are rejected. Redirects and proxies
are disabled; cookies/login fields are not sent.

Downloads are bounded to 64 MiB, with five-second connect and twenty-second
request timeouts. Hash validation precedes publication. Files are written to
new temporary files and renamed atomically into the client-owned cache; only
temporary files actually created by this operation are cleaned up on failure.
All requirements are checked again before successful completion. The cache must
be disjoint from the supplied asset root, and logical paths/ancestors/final files
are checked for confinement. Original asset files are never update destinations.
Filesystem confinement is not a guarantee against hostile concurrent directory
replacement; that scenario is outside this local validation workflow.

After success the session queues one reliable channel-0 type-2
`action|enter_game\n` packet and waits for `OnRequestWorldSelectMenu`. It accepts
the callback's string only in AwaitWorldSelect, retains its byte payload and
shows completion in the existing message panel. Premature callbacks cannot
skip the media gate. The native world-selection layout is not yet rendered.

The GUI uses `%LOCALAPPDATA%/GrowtopiaRewrite/media` by default (temporary-folder
fallback if LOCALAPPDATA is unavailable). `--media-cache DIR` selects a separate
overlay. Closing the connection cooperatively cancels work; an HTTP request
already in progress can take its bounded timeout to finish, but cannot send a
late `enter_game`. The overall media deadline is 120 seconds; world-selection
response timeout is ten seconds. These bounds are rewrite policies.

`--network-probe` continues to stop at item validation for the earlier check.
`--world-select-probe` runs the longer flow, needs an asset root (explicit or
workspace discovery), and logs media file/download counts plus callback byte
length. No raw callback/login data or account identifiers are logged.

## Windows provenance

The existing `GrowtopiaReversal-v2.994` project and explicit `Growtopia.exe`
program were reused. After a temporary disconnected/empty Ghidra session, the
user restored the existing project and the remaining world-menu trace succeeded.
Verified media helper names and world-callback bookmarks were saved there.

| Windows source | What was established |
|---|---|
| `140275e38`, `140280d44` | Texture/extra requirements, hash conditions and native first-path-wins dedup |
| `14008c0e4` + focused assembly | Hash FileManager bytes with auto-decompression disabled |
| `1400a5b5c`, `1400a5a88` | Existing application cache precedes base assets |
| `1402c4d2c`, `1402c50f0` | Media scanning/filtering, reverse queue consumption and enter_game after empty queue |
| `1401a245c` | HTTPComponent file output and host/path setup, nominal port 80 |
| `1401a2dec`, vtable `14034a180+0x18`, `1401a2c18` | Download completion advances to next file/enter_game; no immediate post-download rehash established |
| `1401adad8` | Registered world-select handler consumes its string argument and calls `140230884` |
| `140230884`, `140234078` | Native selector construction and default/add_floater/add_button records; retained for the next UI slice |

New evidence is under `docs/evidence/media/`; prior collector/queue evidence is
under `docs/evidence/items/`. A sanitized runtime summary is
`docs/evidence/media/media-runtime-validation.json`.

Rust download rehashing, resource limits, strict origins/path spelling and
conflict rejection are stronger explicit policies than the recovered native
checks. The native completion path directly advances; HTTPS/TLS behavior and
all original URL normalization remain unverified. The reqwest API was checked
through Context7 `/seanmonstar/reqwest` and downloaded 0.13.5 source. Reqwest
0.13.5 uses blocking/native-tls-no-alpn features here; resolved dependency/license
metadata was regenerated in `title-client/DEPENDENCIES.md`.

## Verification

- `cargo test --locked`: 27 passed, zero failed. New coverage checks raw RTPACK
  hashing, requirement dedup/conflicts, path aliases, cache precedence, bounded
  reads, real loopback HTTP success/404/wrong hash, source preservation, cached
  reuse, cancelled work, disjoint roots, one enter_game and callback gating.
- `cargo build --locked`: passed. Existing original assets/executable and fixture
  data were read without modification. No original-client runtime was launched.
- Clippy passed with `-D warnings`, excluding the three known title-code lint
  categories used in the earlier milestone. Unrestricted strict Clippy remains
  subject to those existing warnings.
- `scripts/network-smoke.ps1 -WindowSmoke`: passed with a separate server copy,
  UDP 17194/HTTP 17195, legacy avatar database and server GrowtopiaGame assets.
  Existing user server ports/logs are not changed by this validation script.
- The 834-item fixture requires eleven textures. Six original 2.994 files match;
  five have different hashes. The first world-select probe downloads exactly
  those five into the fresh overlay, validates all eleven and receives the
  47-byte selector response. A second probe reuses the overlay with zero downloads.
- Actual Bevy menu Connect also completed the media gate and received world
  selection. Server logs show reliable `enter_game` after media downloads and
  `OnRequestWorldSelectMenu`; no join_request was sent. The owned server stopped
  after the checks. Generated logs/cache stay under ignored validation output.

The converted fixture's expected media agrees with its server's older bundled
assets, not necessarily the supplied original 2.994 textures. Updating the
separate cache follows the server's declared hashes; it does not establish
authentic 2.994 art, gameplay behavior or full native protocol parity. Native
runtime comparison is still pending.

## Run from the workspace root

The earlier server command disabled HTTP. This flow requires asset serving
when hashes differ. For normal use, select the supplied modern database and its
assets with `--gameDir`; the server converts to network version 3 in memory:

```powershell
.\GrowtopiaServer\server\run.cmd --http-port 17092 --gameDir ".\Growtopia v2-994"
.\title-client\target\debug\growtopia-rs.exe --server 127.0.0.1:17091
```

For a headless check with an isolated overlay:

```powershell
.\title-client\target\debug\growtopia-rs.exe --world-select-probe --server 127.0.0.1:17091 --assets "$PWD\Growtopia v2-994" --media-cache "$PWD\title-client\validation\manual-media-cache"
```

Next work: render the recovered world selector, implement its join action, then
recover/validate the world and tile serialization before adding in-world
rendering and the local player controller. Redirect/reconnect and native runtime
acceptance remain open work.
