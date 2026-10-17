# Growtopia Wiki splicing tables

Scraped on2026-10-17 via the public MediaWiki API. The17 UTF-8 files
`tier-01.txt` through `tier-17.txt` contain **810 table entries**. Tier1 has26
base items with obtaining notes; tiers2-17 have784 recipe-table entries.
These are community reference data, not verified Windows2.994 recipes or
an exhaustive list of every item in Growtopia. The import described below maps
the unambiguous ordinary recipes to seed IDs for the private server.

Each row is `Result item | Recipe or obtaining notes`. Ingredient names and
special conditions are retained as published. Rows remain in source order.
The `sources/` directory preserves the exact wikitext used. `manifest.json`
records retrieval time, page IDs, source SHA256s, licensing and row counts.

## Refresh

From the repository root, using Python3 with no extra dependencies:

```powershell
python title-client/scripts/scrape-splicing-wiki.py
```

Rebuild from the saved sources without accessing the network:

```powershell
python title-client/scripts/scrape-splicing-wiki.py --offline
```

Use `--output DIRECTORY` for another destination. Online refresh replaces the
scraped snapshot and tier exports in that destination. The scraper validates
all pages before writing exports and fails on unrecognized templates/table rows.
It supports the wiki's shared recipe cells instead of dropping their second item.

## Source attribution and license

The exported content and source snapshots are by **Growtopia Wiki contributors**,
under **CC-BY-SA**, as reported by the site's `rightsinfo` API. See
[Fandom licensing](https://www.fandom.com/licensing) for the applicable terms.
The surrounding project's MIT license does not relicense this third-party data.
Adaptations remove wiki markup and expand the supported Growch template into
plain text; the original text is retained for comparison and attribution.

- [Tiers1-5](https://growtopia.fandom.com/wiki/Guide:Splicing/Recipe_T1),
  [contributors/history](https://growtopia.fandom.com/wiki/Guide:Splicing/Recipe_T1?action=history).
- [Tiers6-10](https://growtopia.fandom.com/wiki/Guide:Splicing/Recipe_T6),
  [contributors/history](https://growtopia.fandom.com/wiki/Guide:Splicing/Recipe_T6?action=history).
- [Tiers11-17](https://growtopia.fandom.com/wiki/Guide:Splicing/Recipe_T11),
  [contributors/history](https://growtopia.fandom.com/wiki/Guide:Splicing/Recipe_T11?action=history).
- [Growch requirement template](https://growtopia.fandom.com/wiki/Template:TableRequireGrowch),
  [contributors/history](https://growtopia.fandom.com/wiki/Template:TableRequireGrowch?action=history).

## Source quirks and verification

- Tier12 shares Magic Egg + Fishbowl between Cuddly Bunny and Psychotic Bunny.
  Both rows are retained and marked as sharing a source recipe cell. This is not
  represented as two independently guaranteed deterministic outcomes.
- Tier11's Winterfest Checkpoint row passes `Witerfest Checkpoint` to the Growch
  template, while that template lists `Winterfest Checkpoint`. Its requirement
  is explicitly marked unresolved; the scraper does not silently repair it.
- Item display names/disambiguation are retained; name-to-ID matching still
  needs review before importing recipes into gameplay.

Verification: all810 source item rows have corresponding exported rows, no
unparsed wiki templates/links remain, and offline regeneration produced
byte-identical tier text files. Source hashes allow the snapshot to be audited.

## Server recipe import

`import-report.json` contains748 unique accepted seed pairs,33 excluded rows
with reasons, and3 identical duplicate rows collapsed. The26 Tier1 obtaining
entries are not recipes. Input ordering is normalized by numeric seed ID, so
`(Dirt Seed3, Rock Seed11) -> Grass Seed17` works in either order.

The importer uses the existing C++ modern decoder directly on the main
`Growtopia v2-994/items.dat`, version26, SHA256
`0482dec215c2a579e1dab182016d0d11c7fe24ec73f53243e871795a66230b2a`.
It matches full item names without case sensitivity, requires action19, and
uses the actual catalog name/ID rather than assuming seed IDs are block ID+1.
The explicit Magic Egg Seed -> Magic Egg alias handles that plantable item's
actual catalog name. Whitespace around '+' and missing terminal punctuation
are accepted. Other misspellings, groups/variants, shared outcomes and special
conditions are excluded for review rather than guessed.

Refresh the mapping after refreshing the wiki export:

```powershell
python title-client/scripts/import-splicing-recipes.py
```

This requires `g++` and the supplied server source. It generates the JSON audit
report and `title-client/server-data/splice-recipes.hpp`. The server uses that
compiled table at runtime; it does not parse the scraped text files or JSON.
Startup validates every referenced seed name/action/ID against the loaded
catalog before replacing the recipe map. A mismatched catalog fails startup
instead of silently applying recipes to different IDs.

The current gameplay launcher starts/reuses `login-listener-recipes.exe` on
**127.0.0.1:17350**, with media on17351. Earlier listeners on17330/17340 are
left intact with their separate in-memory worlds/inventories. Relaunch using
`run-rust-2.994.bat` to connect to the new server. For Grass, use `/give 3 1`
and `/give 11 1`, plant either and splice the other before maturity.

The wiki integration patch is retained in
`title-client/server-patches/wiki-recipes.patch`, applied after the previous
splicing stage; the generated header is copied into the supplied server source
by `apply-wiki-recipes-server.ps1`. Input assets/databases remain unchanged.
All748 recipes passed server handler tests in both input orders; startup also
passed validation against the actual modern catalog. The isolated two-client
Rust ENet test passed captured Lava Rock plus imported Grass, reversed Door,
and Tier17 Mini Mammoth Leash, including inventory isolation and rejoin.
This verifies private-fixture interoperability, not official historical rules.
