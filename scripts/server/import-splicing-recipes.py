#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Map scraped wiki recipes to the main modern catalog via the existing decoder.

Requires the supplied server source and g++; does not modify items.dat.
Generated recipe data retains the wiki's CC-BY-SA attribution.
"""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def write_changed(path, text):
    if not path.exists() or path.read_text(encoding="utf-8") != text:
        path.write_text(text, encoding="utf-8", newline="\n")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--items", type=Path, default=ROOT / "gameFiles/Growtopia v2-994/items.dat")
    args = cli.parse_args()
    source = ROOT / "docs/research/splicing-recipes"
    output = ROOT / "server/data"
    output.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="growtopia-recipes-") as temporary:
        cpp = Path(temporary) / "catalog.cpp"
        exe = Path(temporary) / "catalog.exe"
        cpp.write_text('''#include "items.hpp"
#include <iostream>
int main(int argc,char**argv){
 if(argc!=2)return 2;
 auto bytes=itemdb::read_file(argv[1]); auto db=itemdb::decode_modern(bytes);
 std::cout<<"version\\t"<<db.version<<"\\n";
 for(const auto&i:db.records)std::cout<<i.id<<"\\t"<<int(i.action)<<"\\t"<<i.name<<"\\n";
}
''', encoding="utf-8")
        subprocess.run(["g++", "-std=c++17", "-O1", "-I", str(ROOT / "GrowtopiaServer/server"), str(cpp), "-o", str(exe)], check=True)
        catalog = subprocess.check_output([str(exe), str(args.items.resolve())]).decode("utf-8").splitlines()
    version = int(catalog.pop(0).split("\t")[1])
    names = collections.defaultdict(list)
    for line in catalog:
        item, action, name = line.split("\t", 2)
        names[name.casefold()].append({"id": int(item), "action": int(action), "name": name})

    def seed(name):
        # The wiki sometimes says Magic Egg Seed, but the catalog's plantable
        # action19 item is named Magic Egg. This explicit alias is not ID arithmetic.
        if name == "Magic Egg Seed":
            name = "Magic Egg"
        hits = [x for x in names[name.casefold()] if x["action"] == 19]
        if not hits:
            hits = [x for x in names[(name + " Seed").casefold()] if x["action"] == 19]
        return hits[0] if len(hits) == 1 else None

    accepted, excluded, duplicates = [], [], []
    for path in sorted(source.glob("tier-*.txt")):
        tier = int(path.stem.split("-")[1])
        if tier == 1:
            continue  # Obtaining notes are not splicing recipes.
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if " | " not in line:
                continue
            result, detail = line.split(" | ", 1)
            row = {"tier": tier, "source_file": path.name, "source_line": number,
                   "result": result, "source_recipe": detail}
            # Missing terminal punctuation and spaces around '+' are formatting,
            # not changes to the recipe's ingredient names.
            match = re.fullmatch(r"Splicing (.*?)\s*\+\s*(.*?)(?:\.)?(?: (\[.*))?", detail)
            if not match:
                excluded.append(dict(row, reason="Unrecognized recipe syntax")); continue
            a, b, condition = match.groups()
            b = b.removesuffix(".")
            if condition:
                excluded.append(dict(row, reason="Conditional or shared outcome: " + condition)); continue
            mapped = [seed(x) for x in (a, b, result)]
            if any(x is None for x in mapped):
                missing = [n for n, item in zip((a, b, result), mapped) if item is None]
                excluded.append(dict(row, reason="No unique action19 catalog match: " + "; ".join(missing))); continue
            first, second = sorted(mapped[:2], key=lambda x: x["id"])
            row.update(first=first, second=second, output=mapped[2])
            accepted.append(row)
    by_pair = collections.defaultdict(list)
    for row in accepted:
        by_pair[row["first"]["id"], row["second"]["id"]].append(row)
    recipes = []
    for pair, rows in sorted(by_pair.items()):
        if len({r["output"]["id"] for r in rows}) != 1:
            excluded.extend(dict(r, reason="Conflicting outcomes for pair") for r in rows)
        else:
            recipes.append(rows[0])
            duplicates.extend(rows[1:])
    manifest = json.loads((source / "manifest.json").read_text(encoding="utf-8"))
    report = {"catalog_path": str(args.items.resolve()), "catalog_version": version,
              "catalog_sha256": hashlib.sha256(args.items.read_bytes()).hexdigest(),
              "source": "Growtopia Wiki contributors", "rights": manifest["rights"],
              "source_manifest_sha256": hashlib.sha256((source / "manifest.json").read_bytes()).hexdigest(),
              "recipe_count": len(recipes), "excluded_count": len(excluded),
              "duplicate_count": len(duplicates), "recipes": recipes,
              "excluded": excluded, "duplicates": duplicates}
    write_changed(source / "import-report.json", json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    lines = ["// Generated by import-splicing-recipes.py; do not hand-edit.",
             "// Data: Growtopia Wiki contributors, CC-BY-SA; see docs/research/splicing-recipes/README.md.",
             "// Current community recipes; not verified historical Windows2.994 recipe rules.",
             "#pragma once", "#include <cstdint>", "namespace wiki_splicing {",
             "struct Recipe { uint16_t first,second,result; const char *first_name,*second_name,*result_name; };",
             "inline constexpr Recipe recipes[] = {"]
    for row in recipes:
        a, b, c = [row[x] for x in ("first", "second", "output")]
        labels = ",".join(json.dumps(x["name"], ensure_ascii=True) for x in (a, b, c))
        lines.append(f'    {{{a["id"]},{b["id"]},{c["id"]},{labels}}},')
    lines += ["};", "} // namespace wiki_splicing", ""]
    write_changed(output / "splice-recipes.hpp", "\n".join(lines))
    print(f"Mapped {len(recipes)} unique seed pairs; excluded {len(excluded)} rows; collapsed {len(duplicates)} duplicate rows.")
    for row in excluded:
        print(f'Tier {row["tier"]}: {row["result"]}: {row["reason"]}')


if __name__ == "__main__":
    main()
