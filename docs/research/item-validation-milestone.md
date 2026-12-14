# Item validation milestone

2026-10-09. The existing Rust/Bevy client now validates the item database after
private-server login. It supports a matching read-only cache and a downloaded
subtype-16 database. This completes this bounded item-validation slice; media
validation and world entry remain separate work.

The subsequent [media gate milestone](media-gate-milestone.md) now completes
media checking/downloads and receives the world-select response. The item-only
probe described here remains available; GUI Connect continues beyond it.

## Runtime behavior

The session progresses through Connecting -> AwaitHello -> AwaitAcceptance ->
AwaitItems -> ItemsValidated. A matching cached hash can proceed directly from
AwaitAcceptance to ItemsValidated. The item model stays available in the
existing connection/session for subsequent gameplay work.

The accepted callback supplies the expected hash. The rewrite hashes the exact
encoded cache bytes with Windows's rotate/add algorithm. A matching cache must
also pass the checked Windows network-layout reader. An absent or stale cache
sends one reliable channel-0 type-2 `action|refresh_item_data\n` packet. The
subtype-16 extension is checked against the accepted hash and parsed completely
before the active database/state is published. A hash mismatch or parser error
fails the connection; matching hashes do not excuse malformed data. Unsolicited
subtype-16 responses cannot replace the active database.

`--items FILE` selects a read-only cache. GUI Connect otherwise considers
`items.dat` in the asset directory if present; this candidate selection is a
rewrite policy, not a recovered native cache-path claim. The supplied modern
candidate's differing hash causes refresh before attempting to parse it.
Headless probes default to no cache. Downloaded bytes/records are held in memory;
no supplied database is overwritten and no proprietary fixture is embedded in
source or tests. Persistent client-owned cache export remains future work.

`--check-items FILE` parses and hashes a network-format database offline, with
no assets, save or network needed. `--network-probe --server IP:PORT` now exits
zero only at ItemsValidated, rather than the earlier acceptance gate. It logs
only state and item version/count/hash/source, using a synthetic guest name.
The menu displays the item count, format version and cached/downloaded source.
Cancel, Escape and navigation still close the connection.

## Recovered boundaries and provenance

See [the recovered reader/schema](items-recovery.md) for detailed fields,
version gates, XOR names, fixture inspection and Windows/Android correspondence.
The authoritative Ghidra program is `/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe`
in `GrowtopiaReversal-v2.994`; calls used explicit program names. Relevant new
functions/annotations were saved in that project.

| Behavior | Windows source | Evidence |
|---|---|---|
| Cache hash match -> network reader; mismatch -> refresh_item_data | `1402c49ac` | Existing `server-connection/cache-1402c49ac.c` |
| Hash seed 0x55555555, rotate left five, add unsigned byte | `14008c084` | `items/windows-14008c084.c`, `items/14008c084.c` |
| Header and record serialization in network mode | `1402795a4`, `1402753f4` | `items/windows-1402795a4.c`, `items/windows-1402753f4.c` |
| Subtype 16 loads raw extension in network mode, writes cache, then media scan | `1401a66b8` | Existing `server-connection/next-1401a66b8.c`, bounded branch around lines 759–802 |
| Item media requirements collected from texture and extra-file fields | `140275e38`, `1402c4d2c` | `items/140275e38.c`, existing `server-connection/cachecheck-1402c4d2c.c` |
| Empty media-update queue sends enter_game; nonempty queue downloads files | `1402c50f0` | `items/1402c50f0.c` |

Evidence paths in this table are relative to `docs/evidence/`. Exact serialized
widths/order come from Windows. Familiar primary-field names in the Rust model
reuse server vocabulary; not every gameplay meaning has been independently
confirmed in Windows consumers. Android names corroborate discovery only.

The original subtype-16 path does not independently check the expected item
hash before loading. The rewrite adds that check, strict complete consumption,
sequential IDs, bounded counts/lengths and state gating. These are explicit
validation policies. The format reader allows only the recovered network
headers 1–11; it rejects modern version 26 rather than treating its extensions
as supported. The standalone reader has a 64 MiB cap; the current ENet envelope
and cache-loader path retain the earlier 16 MiB cap. Item-transfer timeout is
30 seconds after acceptance/refresh, a rewrite policy rather than a recovered
native timer. No new third-party dependency was introduced by this slice.

ItemsValidated intentionally sends no enter_game. Static evidence now confirms
that the original checks/downloads required media first (with a beta bypass).
That flow has not been implemented or runtime-verified, so an item hash/format
match is not presented as readiness to enter a world.

## Verification

- `cargo test --locked`: 18 passed, 0 failed. Four parser tests cover all recovered
  versions, binary names, XOR/hash vectors, truncated prefixes, invalid counts,
  IDs, extra bytes and unsupported versions. Session tests cover matching cache,
  stale-cache refresh, successful transfer, bad hash, matching-hash malformed
  cache/download, deferred acceptance and no premature enter_game.
- `cargo build --locked`: passed. An earlier reconstructed client had locked
  its executable; that generated build was renamed under `target/debug` so its
  existing running session could continue while the updated build was written.
- Clippy passed with `-D warnings` after excluding the three known title-code
  lint categories (`chunks_exact_to_as_chunks`, `too_many_arguments`,
  `collapsible_if`). This is not a clean unrestricted strict-Clippy claim.
- Offline check from a validation directory without assets/save: avatar fixture
  accepted (version 3, 834 records, hash 1740554172); modern version 26 rejected
  with nonzero exit and an explicit unsupported-format message.
- `scripts/network-smoke.ps1 -WindowSmoke`: passed with an isolated copy of the
  supplied C++ server on loopback UDP 17194, HTTP disabled, CRC/range coding on.
  No-cache probe requested refresh, received the 81,127-byte database and
  reported source=Downloaded. Matching-cache probe reported source=Cached and
  its server session contained no refresh request. Actual Bevy menu Connect
  also requested refresh and displayed item validation. All reported 834
  records, version 3 and hash 1740554172. The owned validation server was stopped.
- SHA-256 checks before/after confirmed unchanged supplied avatar fixture
  (`f16950453622395f33ea05a4aeee6ca29c97241dc14b43e159b17e45ff99ee8d`)
  and modern original `items.dat`
  (`0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a`).

Logs are ignored local outputs under `client/validation/`; a sanitized
summary is retained in `evidence/items/item-validation-runtime.json`. The
validation script does not start/stop the user's existing server or overwrite
its logs/data. The supplied Windows reference executable's SHA-256 still matches
the recorded identity `924df8d59c759f61233eb6ee7b154ecbe73cba6be65081a485a26bfe35a006df`.

## Coverage limits and next work

The converted legacy fixture has format compatibility with the statically
recovered Windows 2.994 network reader; it is not an authentic 2.994 item-value
database. This slice has no observation of the patched original client's item
transfer or media flow, no native debugger attachment, no full login/wire parity
claim, and no offline modern-item conversion. The original executable was not
launched. Full primary-field gameplay semantics, media hash/path resolution and
downloads, enter_game/world selection, redirect/reconnect, world serialization,
inventory and player behavior remain pending.

Next, implement the recovered media gate and compare the prescribed patched
original client's item/media completion sequence against the controlled server.
Then handle enter_game and world selection before recovering world/tile data.
