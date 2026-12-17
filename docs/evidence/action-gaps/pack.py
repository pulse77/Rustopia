"""Pack recorded traces with what the Rust replay needs besides the rows.

pack.py <trace folder> <scenarios.py> <target.json>
Adds the area setup, the worn items in slot order and `[action, collision, 0]` per item.
"""
import importlib.util
import json
import sys
from pathlib import Path

ROOT = next(p for p in Path(__file__).resolve().parents if (p / ".claude/skills/native-parity").is_dir())
sys.path[:0] = [str(ROOT / ".claude/skills/native-parity/scripts"), str(Path(__file__).parent)]
SLOTS = "hat shirt pants feet face hand back hair neck".split()


def main(folder, module, target):
    from parity import pack
    spec = importlib.util.spec_from_file_location("scenario_module", module)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    pack(folder, target)
    data = json.loads(Path(target).read_text())
    for name, trace in data["traces"].items():
        worn = getattr(mod, "WORN", {}).get(name, {})
        trace["worn"] = [worn.get(s, 0) for s in SLOTS]
        # Packets are already represented by the rows and `worn`.
        trace["before"] = [c for c in trace["before"] if not c.startswith("raw ")]
    head = {"items": mod.ITEMS, "setup": mod.SETUP, "columns": data["columns"]}
    body = ",\n".join(json.dumps(k) + ":" + json.dumps(v, separators=(",", ":")) for k, v in data["traces"].items())
    rest = ",\n".join(json.dumps(k) + ":" + json.dumps(v, separators=(",", ":")) for k, v in head.items())
    Path(target).write_text("{" + rest + ',\n"traces":{\n' + body + "\n}}\n", newline="\n")


if __name__ == "__main__":
    main(*sys.argv[1:])
