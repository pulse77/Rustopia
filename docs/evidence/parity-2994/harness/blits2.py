"""Draw lists at camera A, after moving to B, and at B with a different zoom."""
import h, json, sys
s = h.session(); out = {}
def rec():
    a = h.Agent(s, "blits.js"); r = a.x.frames(1, 1); a.close(); return (r["frames"] or [[]])[0]
def zoom(n):
    r = h.native.invoke(s, "zoom", n)["result"]; return r["zoom"]
for i in map(int, sys.argv[2:]):
    h.control("pos 1600 770", wait=1.5); h.control(f"cur {i}", wait=3)
    A = rec(); h.control("pos 2200 640", "tile 68 21 102 0 0", "tile 69 21 102 0 0", wait=2.5); B = rec()
    z = zoom(-5); h.time.sleep(1); C = rec(); z2 = zoom(5)
    out[i] = dict(A=A, B=B, C=C, zoom=z); print(i, z, z2, len(A), len(B), len(C), s.status()["x"], s.status()["y"], flush=True)
h.control("tile 68 21 0 0 0", "tile 69 21 0 0 0", "pos 1600 770")
(h.HERE / sys.argv[1]).write_text(json.dumps(out))
