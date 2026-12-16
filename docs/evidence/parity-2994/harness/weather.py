"""Native weather scenes: hide the HUD, switch weather through the server, capture frames."""
import h, sys, time
src = h.native.AGENT.read_text(encoding="utf8")
key = "    if (action === 'tree') return snapshot(rows);"
assert src.count(key) == 1
js = h.HERE / "game-hide.js"
js.write_text(src.replace(key, key + """
    if (action === 'hide') {
        const under = r => { for (; r; r = rows[r.parent]) if (r.name === 'GameMenu' || r.name === 'ConsoleLogParent') return true; };
        const found = [];
        for (const r of rows.filter(under)) {
            const v = variable(r.p.add(0x88), 'visible');
            if (v.isNull() || v.readU32() !== 5) continue;
            v.add(16).writeU32(arg ? 0 : 1); found.push(r.name);
        }
        for (const r of rows.filter(under)) {
            const v = variable(r.p.add(0x88), 'alpha');
            if (v.isNull() || v.readU32() !== 1) continue;
            v.add(16).writeFloat(arg ? 0 : 1); found.push('alpha ' + r.name);
        }
        return found;
    }"""), encoding="utf8")
h.native.AGENT = js
if __name__ == "__main__":
    s = h.session(); ids = [int(a) for a in sys.argv[2:]]
    W = [f"tile {x} {y} 0 0 0" for y in range(2, 25) for x in range(35, 66)] + ["tile 50 24 6 0 0"]
    h.control(*W, "pos 1600 770", wait=1)
    print(h.native.invoke(s, "hide", True))
    out = h.HERE / "weather"; out.mkdir(exist_ok=True)
    for i in ids:
        h.control(f"cur {i}", wait=float(sys.argv[1]))
        if not h.psutil.pid_exists(s.child.pid): sys.exit(f"client exited at {i}")
        (out / f"native-{i}.png").write_bytes(s.screenshot())
        print(i, end=" ", flush=True)
