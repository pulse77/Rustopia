# Growtopia Wiki splicing tables

Scraped on2026-10-17 via the public MediaWiki API. The17 UTF-8 files
`tier-01.txt` through `tier-17.txt` contain **810 table entries**. Tier1 has26
base items with obtaining notes; tiers2-17 have784 recipe-table entries.
These are community reference data, not verified Windows2.994 recipes or
an exhaustive list of every item in Growtopia. They have not been installed
into the local server's recipe table or mapped to item IDs.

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
