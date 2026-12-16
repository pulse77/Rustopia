import h, json, time, sys
import profiles
d = profiles.instance_dir()
if h.psutil.pid_exists(json.loads(h.STATE.read_text()).get("server", 0)) if h.STATE.exists() else False:
    h.control(*[f"tile {x} {y} 0 0 0" for y in range(2, 25) for x in range(2, 48)], "cur 0")
else: print("server", h.start_server())
used = {h.Path(m["profile"]).name for m in h.client.records().values() if m.get("profile")}
for p in sorted(d.iterdir(), key=lambda p: p.stat().st_mtime, reverse=True):
    if p.name in used or not (p/"Growtopia/save.dat").is_file(): continue
    s = h.client.Session()
    try: st = s.launch(p.name)
    except Exception as e: print(p.name, "launch failed", e); s.running() and s.child.kill(); continue
    h.save(client=s.child.pid, profile=p.name); print(st)
    time.sleep(2)
    try: g = h.native.invoke(s, "guestState")["result"]
    except Exception as e: print("guestState", e); g = {}
    print(p.name, g)
    if g.get("title") and g.get("saved_guest") and g.get("setup_complete"): break
    s.child.kill(); time.sleep(1)
else: sys.exit("no usable profile")
h.fixture.check_guest_endpoint()
print(h.native.invoke(s, "guestConnect"))
for _ in range(60):
    time.sleep(0.5)
    rows = h.native.invoke(s, "tree")["result"]
    if any(r["name"] == "WorldSelectMenu" for r in rows): break
print(h.native.invoke(s, "join", "TEST"))
for _ in range(40):
    time.sleep(0.5)
    if s.status().get("state") == "world_loaded": break
print(s.status())
