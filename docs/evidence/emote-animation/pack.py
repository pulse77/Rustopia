"""Packs traces/*.json into native.json: pack.py <trace folder>
Each row is the state after one native update, then the C rand() values that update drew and the
particles it added. A row with more fields had that chat action, spoken text or jump applied just before it; the
extra fields are its name, the state after it and the rand() values it drew."""
import json, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parents[2] / ".claude/skills/native-parity/scripts"), str(HERE)]
import scenarios

KEEP = "state face phase sub step timer aux a ta b tb ra rb fx fy oy blink left mood grounded wet vx vy pdt x y emit side".split()
DRAWS = {"8c431", "8c45f", "8c491"}  # return addresses in the three range helpers; others are code padding
out = {}
for name, c in scenarios.SCENARIOS.items():
    d = json.loads((Path(sys.argv[1]) / f"{name}.json").read_text())
    pick = [d["columns"].index(k) for k in KEEP]
    texts = [t for _, t in c["events"]]
    rows = []
    for r in d["rows"]:
        draws = lambda events: [e[1] for e in events if e[0] == "rand" and e[2] in DRAWS]
        row = [[r["after"][i] for i in pick], r["tick"], draws(r["events"]), [e[1:] for e in r["events"] if e[0] == "particle"]]
        if any(e[0] == "action" for e in r["between"]):
            # `before` already holds the freshly started emote.
            row += [texts.pop(0), [r["before"][i] for i in pick], draws(r["between"])]
        elif rows and r["before"][d["columns"].index("state")] != rows[-1][0][0]:
            row += ["jump", [r["before"][i] for i in pick], []]  # the only input that changes the state by itself
        rows.append(row)
    while len(rows) > 2 and rows[-1][0][:16] == rows[-2][0][:16] and not rows[-1][2]:
        rows.pop()  # still afterwards
    assert not texts, (name, texts)
    out[name] = rows
decode = lambda line: bytes.fromhex(line[4:])
for rows in out.values():
    for row in rows:
        if len(row) > 4:
            row[4] = row[4] if row[4].startswith(("say ", "jump")) else decode(row[4])[60:].split(b"OnAction", 1)[1][6:].decode()
body = ",\n".join(json.dumps(k) + ":" + json.dumps(v, separators=(",", ":")) for k, v in out.items())
(HERE / "native.json").write_text('{"columns":%s,\n"traces":{\n%s\n}}\n' % (json.dumps(KEEP), body), newline="\n")
print(sum(map(len, out.values())), "updates", (HERE / "native.json").stat().st_size)
