"""outfits.py OUT [ID...]: jobs for count.py and film.py. Without ids, all of outfits.txt.

A job is [name, scene lines, worn items, position, inputs, updates]. Every outfit gets the same 205 updates:
three punches at a wall, a walk to the right, a jump. 0 is an avatar without clothes."""
import json, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
ids = sys.argv[2:] or (ROOT / "docs/evidence/5.63-worn-particles/outfits.txt").read_text().split()
scene = [f"tile {x} {y} 0 14 0" for y in range(14, 25) for x in range(44, 76) if (x, y) != (57, 24)]
scene += [f"tile {x} 25 2 14 0" for x in range(44, 76)]
inputs = [[at, "punch", [57, 24]] for at in (62, 76, 90)]
inputs += [[118, "right", 1], [142, "right", 0], [148, "jump", 1], [165, "jump", 0]]
jobs = [[i, scene, [int(i)] if int(i) else [], [1760, 770], inputs, 205] for i in ids]
Path(sys.argv[1]).write_text(json.dumps(jobs))
