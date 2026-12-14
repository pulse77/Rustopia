"""Decode the modern metadata authority directly; names do not define collision."""
import importlib.util
import json
from pathlib import Path

root = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("modern_items", root / "docs/research/block-breaking-research/decode_modern_items.py")
reader = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reader)
catalog = reader.decode(root / "gameFiles/Growtopia v2-994/items.dat", selected_ids=(2796, 2810), collision_types=(3, 4, 6, 8, 9, 10, 11, 12))
result = {key: catalog[key] for key in ("path", "byte_length", "sha256", "version", "count", "consumed_bytes", "trailing_bytes")}
result["records"] = [{**{key: row["fields"][key] for key in ("id", "name", "flags", "action", "collision_type")},
                      "native_property_flags": row["fields"]["extension_v9_integers"][0]}
                     for row in catalog["selected_records"]]
output = Path(__file__).resolve().parent / "evidence/catalog.json"
output.parent.mkdir(parents=True, exist_ok=True)
output.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
print(json.dumps(result, indent=2))
