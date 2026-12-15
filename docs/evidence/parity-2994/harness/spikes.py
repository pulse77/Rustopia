import h, json, random
items = json.load(open(h.HERE / "native-items.json")); r = random.Random(2994)
ATT = [162, 162, 162, 2008, 608, 8252, 4342, 3580]
SOLID = [2, 2, 2, 102, 102, 1774, 60, 598, 1926, 4658, 3796, 3798, 4706, 1226, 3772, 4834, 5818, 7202, 11138, 4, 4392, 6748]
cells = []; cmds = []
for y in range(2, 21):
    for x in range(2, 48):
        fg = r.choice(ATT) if r.random() < .4 else r.choice(SOLID) if r.random() < .55 else 0
        bg = r.choice([14, 14, 988]) if r.random() < .4 else 0
        fl = r.choice([0, 0, 0x20, 0x40, 0x80, 0xc0]) if fg not in ATT else 0
        cmds.append(f"tile {x} {y} {fg} {bg} {fl}"); cells.append([x, y, 0])
        if bg == 988: cells.append([x, y, 1])
h.control(*cmds, "pos 1600 770", wait=2)
s = h.session(); a = h.Agent(s, "spikes.js"); out = a.x.pick(cells); a.close()
print('failed calls', [o for o in out if o[6] == -1][:8], sum(o[6] == -1 for o in out), 'of', len(out))
rows = []; cols = set()
for x, y, b, fg, bg, fl, frame, raw in out:
    if frame == -1: continue
    it = items[str(bg if b else fg)]
    if it["tex"] not in (4, 9): continue
    off = frame - it["ax"] - it["ay"] * 32
    if off < 0: off += it["ay"] * 16  # 16-column sheets
    rows.append([x, y, b, fg, bg, fl, off]); cols.add(rows[-1][-1])
used = {int(c.split()[3]) for c in cmds} | {14, 988, 0}
p = h.ROOT / "docs/evidence/parity-2994/native-attachments.json"
d = lambda v: json.dumps(v, separators=(",", ":"))
p.write_text('{\n"items":' + d({i: [items[str(i)][k] for k in ("action", "col", "tex")] for i in sorted(used)}) + ',\n"tiles":' + d([list(map(int, c.split()[1:])) for c in cmds]) + ',\n"frames":' + d(rows) + "\n}\n", newline="\n")
live = {(x, y): (fg, bg, fl) for x, y, b, fg, bg, fl, *_ in out}
print(len(rows), "offsets", sorted(cols), "mismatched tiles", sum(live[tuple(map(int, c.split()[1:3]))] != tuple(map(int, c.split()[3:6])) for c in cmds))
import collections
bad = collections.Counter()
for c in cmds:
    v = list(map(int, c.split()[1:])); w = live[tuple(v[:2])]
    if w != tuple(v[2:]): bad[(v[2], v[4], "live", w[0], w[2], "bgsame", v[3] == w[1])] += 1
for k, n in bad.most_common(20): print(n, k)
print(collections.Counter(r[4 if r[2] else 3] for r in rows if r[-1] < 0))
