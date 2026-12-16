"""Parity harness over tools/automation. Isolated server + pinned patched client only."""
import json, os, subprocess, sys, time
from pathlib import Path
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "tools/automation"))
import frida, psutil, win32process
import fixture
fixture.ROOT = HERE / "server"
import client, native
STATE = HERE / "state.json"
CONTROL = HERE / "server/logs/control.txt"

def start_server():
    logs = HERE / "server/logs"; logs.mkdir(exist_ok=True)
    assert not any(c.laddr and c.laddr.port == 17091 for c in psutil.net_connections("udp4")), "17091 in use"
    exe = HERE / "server/login-listener-capture.exe"
    p = subprocess.Popen([str(exe), "--port", "17091", "--http-port", "80", "--gameDir",
        str(ROOT / "gameFiles/Growtopia v2-994"), "--capture-dir", str(logs)], cwd=exe.parent,
        stdout=open(HERE / "server.out", "w"), stderr=subprocess.STDOUT,
        creationflags=subprocess.CREATE_NEW_PROCESS_GROUP | 0x08000000)
    time.sleep(4); assert p.poll() is None, (HERE / "server.out").read_text()[-800:]
    save(server=p.pid); return p.pid

def save(**kw):
    s = json.loads(STATE.read_text()) if STATE.exists() else {}
    s.update(kw); STATE.write_text(json.dumps(s)); return s

def session():
    s = client.Session(); s.recover(json.loads(STATE.read_text())["client"]); return s

def control(*lines, wait=0.4):
    for _ in range(100):
        if not CONTROL.exists(): break
        time.sleep(0.02)
    tmp = CONTROL.with_suffix(".tmp"); tmp.write_text("\n".join(lines) + "\n"); tmp.replace(CONTROL)
    for _ in range(200):
        if not CONTROL.exists() and not Path(str(CONTROL) + ".taken").exists(): break
        time.sleep(0.02)
    time.sleep(wait)

class Agent:
    def __init__(self, s, file="trace.js"):
        _, snap = s.target(); self.snap = snap
        self.dev = frida.attach(s.child.pid)
        self.script = self.dev.create_script((HERE / file).read_text())
        self.script.on("message", lambda m, d: print("AGENT", m, file=sys.stderr) if m["type"] == "error" else None)
        self.script.load(); self.x = self.script.exports_sync
    def close(self):
        self.script.unload(); self.dev.detach()
