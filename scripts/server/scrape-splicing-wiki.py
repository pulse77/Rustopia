#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Export the wiki's three splicing tables into UTF-8 files for tiers 1..17.

Python standard library only. Source text/data retains the wiki's CC-BY-SA
license; this script's MIT license does not relicense the exported content.
"""
import argparse
import hashlib
import html
import json
import re
from datetime import datetime, timezone
from pathlib import Path
from urllib.parse import quote
from urllib.request import Request, urlopen

BASE = "https://growtopia.fandom.com"
PAGES = [("Guide:Splicing/Recipe_T1", range(1, 6)),
         ("Guide:Splicing/Recipe_T6", range(6, 11)),
         ("Guide:Splicing/Recipe_T11", range(11, 18))]
TEMPLATE = "Template:TableRequireGrowch"


def request_json(query):
    req = Request(BASE + "/api.php?" + query,
                  headers={"User-Agent": "GrowtopiaRewriteRecipeResearch/1.0"})
    with urlopen(req, timeout=30) as response:
        obj = json.load(response)
    if "error" in obj:
        raise ValueError(obj["error"])
    return obj


def page_url(page):
    return BASE + "/wiki/" + quote(page, safe=":/_")


def snapshot(page, sources, offline):
    filename = sources / (page.split(":", 1)[1].replace("/", "-") + ".wikitext")
    if offline:
        text = filename.read_text(encoding="utf-8")
        pageid = None
    else:
        # Colons/slashes are legal query characters; no authentication is used.
        obj = request_json("action=parse&page=" + quote(page, safe=":/_")
                           + "&prop=wikitext&format=json")["parse"]
        text, pageid = obj["wikitext"]["*"], obj["pageid"]
    return filename, text, {"page": page, "url": page_url(page),
                           "page_id": pageid,
                           "sha256": hashlib.sha256(text.encode("utf-8")).hexdigest()}


def clean(text, growch):
    def template(match):
        args = [p.strip() for p in match.group(1).split("|")]
        kind = args[0].lower()
        if kind == "itemlink" and len(args) >= 2:
            return args[1]
        if kind == "sprite":
            return ""  # Adjacent wiki link names the actual item.
        if kind == "tablerequiregrowch" and len(args) == 2:
            size = growch.get(args[1])
            if size is None:
                return " [Growch requirement unresolved; source template argument: " + args[1] + "]"
            return " [Requires Growch heart size " + size + "]"
        raise ValueError("Unhandled template: " + match.group(0))
    text = re.sub(r"\{\{([^{}]*)\}\}", template, text)
    text = re.sub(r"\[\[([^\[\]]+)\]\]", lambda m: m[1].split("|")[-1], text)
    text = re.sub(r"<br\s*/?>", "; ", text, flags=re.I)
    text = re.sub(r"<[^>]*>", "", text)
    text = text.replace("'''", "").replace("''", "")
    text = " ".join(html.unescape(text).split())
    if any(marker in text for marker in ("{{", "}}", "[[", "]]")):
        raise ValueError("Unparsed markup: " + text)
    return text


def parse(text, growch):
    tiers = {}
    tier, row, table = None, [], False
    shared_detail, shared_remaining = None, 0

    def flush():
        nonlocal row, shared_detail, shared_remaining
        if row:
            if len(row) == 1 and shared_remaining:
                row.append(shared_detail)
                shared_remaining -= 1
            if tier is None or len(row) != 2:
                raise ValueError(f"Expected two cells in tier {tier}: {row}")
            span = re.match(r'^\s*[^|]*rowspan="?(\d+)"?[^|]*\|(.*)$', row[1])
            if span:
                shared_remaining = int(span[1]) - 1
                shared_detail = span[2] + " [Recipe cell shared by multiple source items]"
                row[1] = shared_detail
            row = [re.sub(r'^\s*(?:colspan|rowspan|style|class)\s*=[^|]*\|', '', cell) for cell in row]
            item, detail = [clean(cell, growch) for cell in row]
            if not item or not detail:
                raise ValueError(f"Empty item/detail: {row}")
            tiers[tier].append((item, detail))
        row = []

    for line in text.splitlines():
        heading = re.fullmatch(r"==\s*Tier\s+(\d+)\s*==", line.strip())
        if heading:
            flush()
            tier = int(heading[1])
            if tier in tiers:
                raise ValueError(f"Duplicate tier {tier}")
            tiers[tier] = []
        elif line.startswith("{|"):
            table = True
        elif line.startswith("|-") or line.startswith("|}"):
            flush()
            if line.startswith("|}"):
                table = False
        elif table and line.startswith("|"):
            row.extend(line[1:].split("||"))
        elif table and line and not line.startswith("!"):
            if not row:
                raise ValueError("Unexpected table content: " + line)
            row[-1] += " " + line
    flush()
    if any(not rows for rows in tiers.values()):
        raise ValueError("Empty tier")
    return tiers


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--output", type=Path, default=Path(__file__).resolve().parents[2] / "docs/research/splicing-recipes")
    cli.add_argument("--offline", action="store_true", help="Rebuild text files from saved wikitext without network access")
    args = cli.parse_args()
    sources = args.output / "sources"
    sources.mkdir(parents=True, exist_ok=True)
    manifest_file = args.output / "manifest.json"
    old = json.loads(manifest_file.read_text(encoding="utf-8")) if args.offline and manifest_file.exists() else {}
    fetched = old.get("retrieved_utc", datetime.now(timezone.utc).isoformat(timespec="seconds"))
    rights = old.get("rights") if args.offline else request_json(
        "action=query&meta=siteinfo&siprop=rightsinfo&format=json")["query"]["rightsinfo"]
    if not rights:
        raise ValueError("Offline export requires manifest with source rights")
    snapshots = [snapshot(TEMPLATE, sources, args.offline)]
    growch = dict(re.findall(r"^\s*\|\s*([^=\n]+?)\s*=\s*(\d+)", snapshots[0][1], re.M))
    exports = []
    for page, expected in PAGES:
        saved = snapshot(page, sources, args.offline)
        snapshots.append(saved)
        tiers = parse(saved[1], growch)
        if set(tiers) != set(expected):
            raise ValueError(f"Unexpected tiers on {page}: {sorted(tiers)}")
        for tier, rows in tiers.items():
            lines = [f"Growtopia Wiki - Splicing - Tier {tier}",
                     "Source: " + page_url(page), "Retrieved (UTC): " + fetched,
                     "Attribution: Growtopia Wiki contributors; see source page history.",
                     "Source license: " + rights["text"] + " (" + rights["url"] + ")",
                     "Export: wiki markup removed; recipe conditions retained.",
                     "Community reference; not verified for Windows 2.994.",
                     f"Entries: {len(rows)}", ""]
            for item, detail in rows:
                lines.append(item + " | " + detail)
            exports.append((f"tier-{tier:02}.txt", "\n".join(lines) + "\n", len(rows)))
    # Parse and validate every source before replacing exports.
    for path, text, _ in snapshots:
        path.write_text(text, encoding="utf-8", newline="\n")
    for filename, text, count in exports:
        (args.output / filename).write_text(text, encoding="utf-8", newline="\n")
        print(f"{filename}: {count} entries")
    if not args.offline:
        manifest_file.write_text(json.dumps({"retrieved_utc": fetched, "rights": rights,
            "sources": [meta for _, _, meta in snapshots],
            "tiers": [{"file": filename, "entries": count} for filename, _, count in exports],
            "total_entries": sum(count for _, _, count in exports)}, indent=2) + "\n", encoding="utf-8")
    print(f"Saved {len(exports)} tiers, {sum(count for _, _, count in exports)} entries to {args.output.resolve()}")


if __name__ == "__main__":
    main()
