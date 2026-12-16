import h, json, time, sys
pid = json.loads(h.STATE.read_text())["client"]
for t in sys.argv[1:]:
    h.control(f"tile 46 22 {t.replace(',', ' ')}", wait=0)
    for k in range(6):
        time.sleep(.25)
        if not h.psutil.pid_exists(pid): sys.exit(f"CRASH {t} after {k*.25}s")
    print("ok", t, flush=True)
