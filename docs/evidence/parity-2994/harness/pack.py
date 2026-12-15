"""Compact traces/*.json into the retained replay fixture used by the Rust test."""
import json
from pathlib import Path
here = Path(__file__).resolve().parent; out = {}; ids = {0, 2}
items = json.loads((here / "native-items.json").read_text()); setup = json.loads((here / "setup.json").read_text())
for f in sorted((here / "traces").glob("*.json")):
    d = json.loads(f.read_text()); held = {"left": 0, "right": 0, "jump": 0}; rows = []
    v = lambda s: [round(s[k], 5) for k in ("x", "y", "vx", "vy", "rx", "ry")] + [s[k] for k in ("ground", "wet", "extra", "ice", "mud", "gear")]
    for r in d["rows"]:
        pressed = 0
        for k, down in r["i"]:
            held[k] = down; pressed |= k == "jump" and down
        rows.append([r["dt"], held["left"], held["right"], held["jump"], int(pressed), r["a"]["flags"] & 0x100080] + v(r["a"]))
    b = d["rows"][0]["b"]; ids |= {int(c.split()[3]) for c in d["before"] if c[:4] == "tile"}
    out[d["name"]] = {"before": d["before"], "worn": b["worn"], "state": [b["s0"], b["s1"]], "params": [b["acc"], b["cap"], b["swim"], b["grav"]], "start": v(b), "rows": rows}
ids |= {int(c.split()[3]) for c in setup}
head = {"setup": setup, "items": {i: [items[str(i)]["action"], items[str(i)]["col"]] for i in sorted(ids)}}
p = here.parents[2] / "docs/evidence/parity-2994/native-trajectories.json"
dump = lambda v: json.dumps(v, separators=(",", ":"))
p.write_text("{\n" + "".join(f'"{k}":{dump(v)},\n' for k, v in head.items()) + '"traces":{\n' + ",\n".join(f'"{k}":{dump(v)}' for k, v in out.items()) + "\n}}\n", newline="\n")
print(p, p.stat().st_size, len(out), sum(len(t["rows"]) for t in out.values()))
