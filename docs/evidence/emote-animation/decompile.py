"""decompile.py <prefix> <program> <addresses...>: saves Ghidra pseudocode next to this file."""
import json, sys, urllib.parse, urllib.request
from pathlib import Path
out = Path(__file__).parent / "decompiled"; out.mkdir(exist_ok=True)
prefix, program, *todo = sys.argv[1:]
for a in todo:
    q = urllib.parse.urlencode(dict(address="0x" + a, program=program, timeout=120))
    t = urllib.request.urlopen("http://127.0.0.1:8089/decompile_function?" + q, timeout=180).read().decode()
    try: t = json.loads(t); t = t.get("decompiled", t.get("result", t)) if isinstance(t, dict) else t
    except ValueError: pass
    t = t if isinstance(t, str) else json.dumps(t)
    (out / f"{prefix}{a}.c").write_text("\n".join(l.rstrip() for l in t.splitlines() if l.strip()) + "\n", newline="\n"); print(a, len(t), t[:60].replace("\n", " "))
