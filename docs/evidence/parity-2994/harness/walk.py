import h, json, time
s = h.session(); out = {}
for i in (33, 35, 36, 37, 38, 39, 40, 45):
    h.control("pos 1600 770", wait=1); h.control(f"cur {i}", wait=2)
    a = h.Agent(s, "blits.js"); A = a.x.frames(1, 1)["frames"][0]; a.close(); x0 = s.status()["x"]
    w = h.native.invoke(s, "walk", {"x": 1900, "ms": 2500}); time.sleep(.7)
    a = h.Agent(s, "blits.js"); B = a.x.frames(1, 1)["frames"][0]; a.close(); x1 = s.status()["x"]
    out[i] = [A, B]; print("##", i, x0, x1)
    seen = set()
    for p, q in zip(A, B):
        n = p[1].split()[0]
        if n == "camera" or n in seen or p[1] != q[1]: continue
        seen.add(n); print("  ", n, p[2][:2], "->", q[2][:2], "blend", p[6])

(h.HERE / "wx-walk.json").write_text(json.dumps(out))
