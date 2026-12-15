"""blits.py out.json id...  Record the draw list of each native weather (third sampled frame onwards)."""
import h, json, sys
s = h.session(); out = {}
for i in map(int, sys.argv[2:]):
    h.control(f"cur {i}", wait=4)
    a = h.Agent(s, "blits.js"); r = a.x.frames(2, 60); a.close(); out[i] = r
    print(i, r.get("bg"), r.get("back"), [len(f) for f in r["frames"]], flush=True)
(h.HERE / sys.argv[1]).write_text(json.dumps(out))
