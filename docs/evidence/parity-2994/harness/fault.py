import h, json, time, sys
pid = json.loads(h.STATE.read_text())["client"]
s = h.session(); a = h.Agent(s, "fault.js")
sc = getattr(a, "script", None)
if sc: sc.on("message", lambda m, d: print(json.dumps(m), flush=True))
print("agent attrs", [k for k in vars(a)])
for t in sys.argv[1:]:
    h.control(f"tile 46 22 {t.replace(',', ' ')}", wait=2)
    if not h.psutil.pid_exists(pid): sys.exit(f"CRASH {t}")
    print("ok", t, flush=True)
