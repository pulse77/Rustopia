# Modern item database integration

The user requires the supplied modern `Growtopia v2-994/items.dat` as the
database input and the existing modern decoder as the reference for its
format. This file's presence beside the Windows 2.994 assets does not make
its modern header/record layout part of the original 2.994 format.

## Decoder provenance and boundary

The supplied server's `GrowtopiaServer/server/items/modern.hpp` supports
modern server/offline header versions 11–26. Its recorded provenance is a
port of the supplied `convert_items.py`, referencing `grow-items` 1.3.5
`Items.ts` under the MIT license. `items/README.md`, `record.hpp`,
`modern.hpp` and `compatibility.hpp` describe the shared record prefix,
XOR name decoding, version-gated extension boundaries and compatibility
policy. This is supplied decoder evidence, not recovered Windows 2.994
modern-item support. Original Windows network/cache findings remain
separately retained in the existing item research.

The reconstruction's modern reader follows those version-gated boundaries
to read the modern input directly. Modern extensions consumed solely to
establish record boundaries are not claims of implemented modern gameplay.
Item IDs, texture selection and equipment metadata must be interpreted
from the selected database rather than invented fallback item numbers.

Rust retains the checked common fields and the modern suffix bytes for each
record. It automatically loads `items.dat` beside the selected assets, or an
explicit modern `--items` file. After the server wire hash/media gate, it checks
that every record's ID, name, action and collision classification correspond to
the modern catalog before using the full modern records for gameplay. This
keeps the modern data and extensions instead of using the adapter's stripped
catalog as gameplay state. Supplied assets and databases remain read-only.

## Bare-foot rendering correction

The shoe was a separate renderer error, not fixed merely by decoding more
records: the modern database also names item250 Asbestos Boots and item832
Coral. Windows' zero-footwear helper uses item250 to obtain the whole feet atlas
and item832 for default frame coordinates. Those IDs do not mean the plain
avatar equips those named items. The two bare feet use the **same column** and
rows `2*texture_y+1` and `2*texture_y`, displaced by the two independent limb
values. The earlier implementation incorrectly used adjacent columns, choosing
a brown shoe in column1 and covering the other leg. The source sheet confirms
column0/rows0 and1 contain bare gray feet; column1 contains brown footwear.

The corrected renderer now selects both bare-foot rows, and its supplied-atlas
test checks both cell selections using the modern database. The earlier
"default pants" semantic label for Windows `1400e6dc8` was incorrect: its
retained diagnostic string is `Error with shoes!`. Raw findings remain retained
for audit; the corrected shared avatar report supersedes that interpretation.

## Private fixture wire adaptation

The supplied listener reads the modern source and converts its primary
records to its legacy network-v3 payload **in memory**. It retains all
item IDs, clears modern extension/extra-file/ingredient dependencies,
recalculates installed texture hashes, and omits missing nonessential
texture references with a diagnostic report. Required core textures must
exist. That is an explicit fixture compatibility policy; it does not prove
the modern catalog's visual or gameplay compatibility with Windows 2.994.

The original modern source bytes therefore differ from the listener's
adapted wire bytes and advertised wire hash. Giving `--items` the modern
source during a connection must trigger refresh of the adapted payload.
An assertion of `source=Cached` for that source would be incorrect. The
smoke script calls this out and requires `source=Downloaded` after
providing the modern source as the read-only candidate cache. Matching
wire-cache coverage remains in the synthetic session tests; this scenario
does not claim to exercise it.

## Validation inputs and preservation

`title-client/scripts/world-smoke.ps1` and `network-smoke.ps1` now provide
the supplied `Growtopia v2-994/items.dat` and asset root to both client and
copied listener. They no longer select a preconverted legacy fixture.
Downloaded media and listener logs go to isolated ignored validation
directories. No supplied item file, server source/data or original asset
is written by these scripts.

Media validation checks the catalog's reported file count dynamically,
requires a nonempty validated set, and requires the second pass to validate
the same set with **zero downloads**. It no longer assumes an eleven-file
legacy-fixture catalog or five initial downloads. Missing-texture omissions
are properties of the supplied adapter and are not counted as rendered
modern-item support.

Direct original-client measurements and recordings remain deferred at the
user's request. Build, parser, fixture and rendered reconstruction checks
must be recorded separately from native runtime parity evidence.

## Completed checks

- `cargo test --locked`:44 passed, including every modern suffix gate through26 and complete parsing of the supplied version26/16,434-record database.
- Release build succeeded; `title-client/dist/Growtopia.exe` refreshed.
- Modern-input world/movement fixture passed: runtime reported modern version26/16,434 records, TEST100x60/6000 tiles, walking/jumping/landing passed. Logs/frame: `title-client/validation/world-cacaf27a58844c04a841cf59966148c7/`.
- Modern-input network/window checks passed, including correspondence of modern gameplay records with the wire catalog, held input, leave/rejoin, and84 media files validated with zero downloads on the cached pass. Logs: `title-client/validation/network-703f58a5a1e94568a78e1f5a2586c3f7/`.
- Inspected the rebuilt pose sheet: two bare feet at idle in both facings, no brown shoe. Generated preview remains ignored at `title-client/validation/avatar-atlas/reconstructed-poses.png`.
