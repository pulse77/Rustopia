"""Summarise a draw list: consecutive draws of one texture become one line."""
import json, sys
d = json.load(open(sys.argv[1])); want = sys.argv[2:] or d.keys()
R = lambda v: f"{min(v):g}" if max(v) - min(v) < .005 else f"{min(v):g}..{max(v):g}"
for k in want:
    if not d[k]["frames"]: continue
    print("##", k); fr = d[k]["frames"]; L = fr[0]; M = fr[1] if len(fr) > 1 and len(fr[1]) == len(L) else None; i = 0
    while i < len(L):
        j = i
        while j < len(L) and L[j][0] == L[i][0] and L[j][1] == L[i][1]: j += 1
        g = L[i:j]
        w = [r[2][2] - r[2][0] for r in g]; h = [r[2][3] - r[2][1] for r in g]
        src = sorted({tuple(r[3]) for r in g}); col = sorted({r[4] for r in g})
        mv = ""
        if M: dx = [M[n][2][0] - L[n][2][0] for n in range(i, j)]; dy = [M[n][2][1] - L[n][2][1] for n in range(i, j)]; dr = [M[n][5] - L[n][5] for n in range(i, j)]; mv = f"move {R(dx)},{R(dy)} drot {R(dr)}"
        print(f" {g[0][0]} {g[0][1]} n={j-i} x={R([r[2][0] for r in g])} y={R([r[2][1] for r in g])} w={R(w)} h={R(h)} src={src[:3]}{len(src) if len(src)>3 else ''} col={[hex(c) for c in col[:3]]}{len(col) if len(col)>3 else ''} rot={R([r[5] for r in g])} {mv}")
        i = j
