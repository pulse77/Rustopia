"""Isolated native 2.994 client + private server for exact behaviour comparison.

Run with tools/automation/.venv/Scripts/python.exe. See ../SKILL.md.
"""
import argparse
import importlib.util
import json
import os
import socket
import subprocess
import sys
import time
from pathlib import Path

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "tools/automation/client.py").is_file())
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(ROOT / "tools/automation"), str(HERE)]
import frida  # noqa: E402
import psutil  # noqa: E402
import build_server  # noqa: E402
import client  # noqa: E402
import native  # noqa: E402
import profiles  # noqa: E402

# NetAvatar::OnUpdate and the local avatar's movement state. Provenance: references/native-map.md
AVATAR = [dict(name=n, root="avatar", off=o, type=t) for n, o, t in [
    ("x", 8, "f32"), ("y", 12, "f32"), ("rx", 0x134, "f32"), ("ry", 0x138, "f32"),
    ("vx", 0x18C, "enc"), ("vy", 0x19C, "enc"), ("ground", 0x184, "u8"), ("held", 0x1D8, "u8"),
    ("wet", 0x249, "u8"), ("extra", 0x284, "u8"), ("ledge", 0x1E8, "u8"), ("flags", 0x1DC, "u32"),
    ("s0", 0x230, "u32"), ("s1", 0x234, "u32"), ("gravity", 0x250, "enc"), ("accel", 0x260, "enc"),
    ("cap", 0x270, "enc"), ("swim", 0x280, "f32")]]


def alive(record):
    try:
        return bool(record) and psutil.Process(record[0]).create_time() == record[1]
    except psutil.NoSuchProcess:
        return False


def free_port(kind):
    with socket.socket(socket.AF_INET, kind) as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class Instance:
    def __init__(self, name):
        if not name.replace("-", "").isalnum():
            raise SystemExit("Instance names use letters, digits and dashes")
        self.dir = ROOT / "client/validation/parity" / name
        self.file = self.dir / "state.json"
        self.logs = self.dir / "server/logs"
        self.state = json.loads(self.file.read_text()) if self.file.exists() else {}

    def save(self, **kw):
        self.state.update(kw)
        self.dir.mkdir(parents=True, exist_ok=True)
        self.file.write_text(json.dumps(self.state, indent=1))

    def session(self):
        if not alive(self.state.get("client")):
            raise SystemExit("This instance has no running client; run: parity.py up")
        s = client.Session()
        s.recover(self.state["client"][0])
        return s

    def up(self):
        if alive(self.state.get("client")) and alive(self.state.get("server")):
            return self.session().status()
        self.down()
        exe = build_server.build(ROOT, self.dir / "server")
        self.logs.mkdir(exist_ok=True)
        udp, http = free_port(socket.SOCK_DGRAM), free_port(socket.SOCK_STREAM)
        with open(self.dir / "server.out", "w") as out:
            server = subprocess.Popen(
                [str(exe), "--port", str(udp), "--http-port", str(http), "--gameDir",
                 str(ROOT / "gameFiles/Growtopia v2-994"), "--capture-dir", str(self.logs)],
                cwd=exe.parent, stdout=out, stderr=subprocess.STDOUT, creationflags=0x08000200)
        self.save(server=client.identify(server.pid), udp=udp, http=http)
        for _ in range(60):
            time.sleep(0.25)
            if "Ready." in (self.dir / "server.out").read_text(errors="replace"):
                break
        else:
            raise SystemExit("Server not ready; read " + str(self.dir / "server.out"))
        s = self.launch(http)
        native.invoke(s, "guestConnect")
        for _ in range(60):
            time.sleep(0.5)
            if any(r["name"] == "WorldSelectMenu" for r in native.invoke(s, "tree")["result"]):
                break
        else:
            raise SystemExit("No world selector; use shot and read the server log")
        # The only connection must be this client's, on this fixture.
        if "CONNECT 127.0.0.1" not in (self.dir / "server.out").read_text(errors="replace"):
            raise SystemExit("Client reached a different server; stop and investigate")
        native.invoke(s, "join", "TEST")
        for _ in range(40):
            time.sleep(0.5)
            status = s.status()
            if status.get("state") == "world_loaded":
                return status
        raise SystemExit("World did not load: " + json.dumps(status))

    def launch(self, http):
        """Use a guest profile that is already set up. First-run screens belong to the user."""
        live = {Path(m["profile"]).name for m in client.records().values() if m.get("profile")}
        wanted = self.state.get("profile")
        found = [p for p in profiles.instance_dir().iterdir() if (p / "Growtopia/save.dat").is_file() and p.name not in live]
        for profile in sorted(found, key=lambda p: (p.name != wanted, -p.stat().st_mtime)):
            s = client.Session()
            try:
                s.launch(profile.name)
                self.save(client=client.identify(s.child.pid), profile=profile.name)
                time.sleep(2)
                state = native.invoke(s, "guestState")["result"]
                if state["title"] and state["saved_guest"] and state["setup_complete"]:
                    device = frida.attach(s.child.pid)
                    script = device.create_script(f"const HTTP = {http};\n" + (HERE / "redirect.js").read_text())
                    script.load()
                    script.eternalize()
                    device.detach()
                    return s
            except (RuntimeError, ValueError, frida.core.RPCException) as e:
                print(profile.name, "not usable:", e, file=sys.stderr)
            if s.running():
                s.child.kill()
                s.child.wait(10)
        raise SystemExit("No configured guest profile is free. Ask the user to finish first-run setup in one.")

    def down(self):
        """Stop only the two processes this instance recorded, checked by creation time."""
        if alive(self.state.get("client")):
            p = psutil.Process(self.state["client"][0])
            p.kill()
            p.wait(10)
        if alive(self.state.get("server")):
            pid = self.state["server"][0]
            for folder in self.logs.glob(f"session-*-pid{pid}"):
                (folder / "stop-request").touch()
            try:
                psutil.Process(pid).wait(10)
            except psutil.TimeoutExpired:
                psutil.Process(pid).kill()
        if self.state:
            self.save(client=None, server=None)

    def control(self, *lines, wait=0.4):
        if not lines:
            return time.sleep(wait)
        target, taken = self.logs / "control.txt", self.logs / "control.txt.taken"
        log = self.dir / "server.out"
        seen = log.stat().st_size
        temp = self.logs / "control.tmp"
        temp.write_text("\n".join(lines) + "\n")
        temp.replace(target)
        deadline = time.monotonic() + 5
        while target.exists() or taken.exists():
            if time.monotonic() > deadline:
                raise SystemExit("Server did not take the commands")
            time.sleep(0.005)
        with open(log, errors="replace") as f:
            f.seek(seen)
            bad = [x.strip() for x in f if "CONTROL_ERROR" in x]
        if bad:
            raise SystemExit("\n".join(bad))
        time.sleep(wait)

    def agent(self, session):
        device = frida.attach(session.child.pid)
        script = device.create_script((HERE / "agent.js").read_text(encoding="utf8"))
        script.on("message", lambda m, _: m["type"] == "error" and print("AGENT", m, file=sys.stderr))
        script.load()
        return device, script

    def record(self, module, names):
        spec = importlib.util.spec_from_file_location("scenarios", module)
        mod = importlib.util.module_from_spec(spec)
        sys.path.insert(0, str(HERE))
        spec.loader.exec_module(mod)
        unknown = set(names) - set(mod.SCENARIOS)
        if unknown:
            raise SystemExit(f"Unknown scenarios: {sorted(unknown)}")
        out = self.dir / "traces" / Path(module).stem
        out.mkdir(parents=True, exist_ok=True)
        session = self.session()
        self.control(*mod.SETUP, wait=1)
        device, script = self.agent(session)
        fields = getattr(mod, "FIELDS", AVATAR)
        try:
            for name in names or mod.SCENARIOS:
                c = mod.SCENARIOS[name]
                pos = c.get("pos")
                begin = [*c.get("before", []), *([f"pos {pos[0]} {pos[1]}"] if pos else [])]
                try:
                    self.control(*begin, wait=c.get("settle", 0.6))
                    rows = script.exports_sync.record(dict(
                        hook=getattr(mod, "HOOK", 0x23E024), self=getattr(mod, "SELF", "avatar"), fields=fields,
                        calls=getattr(mod, "CALLS", None), inputs=sorted(c.get("inputs", []), key=lambda i: i[0]), frames=c["frames"]))
                finally:
                    if c.get("after"):
                        self.control(*c["after"])
                (out / f"{name}.json").write_text(json.dumps(dict(name=name, **{k: c.get(k) for k in ("before", "pos", "inputs")}, rows=rows)))
                print(f"{name}: {len(rows)} updates, dt {sorted({r['dt'] for r in rows})}")
        finally:
            script.unload()
            device.detach()
        return out


def pack(folder, target):
    """Write self-describing columns so the Rust test needs no knowledge of the raw trace."""
    traces, columns = {}, None
    for file in sorted(Path(folder).glob("*.json")):
        d = json.loads(file.read_text())
        names = list(d["rows"][0]["after"])
        if columns not in (None, names):
            raise SystemExit("Traces use different fields; pack them separately")
        columns = names
        values = lambda s: [float(f"{s[n]:.9g}") if isinstance(s[n], float) else s[n] for n in names]  # exact f32: ties decide branches
        held, rows = dict(left=0, right=0, jump=0), []
        for r in d["rows"]:
            pressed = 0
            for key, down in r["in"]:
                held[key] = down
                pressed |= int(key == "jump" and down)
            rows.append([r["dt"], *held.values(), pressed, *values(r["after"])])
        traces[d["name"]] = dict(before=d["before"] or [], start=values(d["rows"][0]["before"]), rows=rows)
    if not traces:
        raise SystemExit("No traces in " + str(folder))
    head = json.dumps(["dt", "left", "right", "jump", "pressed", *columns])
    body = ",\n".join(json.dumps(k) + ":" + json.dumps(v, separators=(",", ":")) for k, v in traces.items())
    Path(target).parent.mkdir(parents=True, exist_ok=True)
    Path(target).write_text(f'{{"columns":{head},\n"traces":{{\n{body}\n}}}}\n', newline="\n")
    print(target, len(traces), "traces")


def keep_pipes_private():
    """Spawned games must not inherit our output, or a caller's pipe never closes."""
    import win32api
    import win32con
    for which in (win32api.STD_OUTPUT_HANDLE, win32api.STD_ERROR_HANDLE, win32api.STD_INPUT_HANDLE):
        handle = win32api.GetStdHandle(which)
        if handle:
            try:
                win32api.SetHandleInformation(handle, win32con.HANDLE_FLAG_INHERIT, 0)
            except win32api.error:
                pass


def main():
    keep_pipes_private()
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("-i", "--instance", default=os.environ.get("PARITY_INSTANCE", "default"))
    sub = cli.add_subparsers(dest="op", required=True)
    for name in ("up", "down", "status"):
        sub.add_parser(name)
    sub.add_parser("control").add_argument("lines", nargs="+")
    p = sub.add_parser("record")
    p.add_argument("module")
    p.add_argument("names", nargs="*")
    p = sub.add_parser("pack")
    p.add_argument("folder")
    p.add_argument("target")
    sub.add_parser("shot").add_argument("file")
    p = sub.add_parser("tile")
    p.add_argument("x", type=int)
    p.add_argument("y", type=int)
    p = sub.add_parser("act", help="One fixed operation from tools/automation/game.js")
    p.add_argument("action")
    p.add_argument("arg", nargs="?", default='""', help="JSON")
    a = cli.parse_args()
    if a.op == "pack":
        return pack(a.folder, a.target)
    me = Instance(a.instance)
    if a.op == "up":
        print(json.dumps(me.up()))
    elif a.op == "down":
        me.down()
    elif a.op == "status":
        print(json.dumps(dict(me.state, server_alive=alive(me.state.get("server")), client_alive=alive(me.state.get("client")))))
    elif a.op == "control":
        me.control(*a.lines)
    elif a.op == "record":
        print(me.record(a.module, a.names))
    elif a.op == "shot":
        Path(a.file).write_bytes(me.session().screenshot())
    elif a.op == "act":
        print(json.dumps(native.invoke(me.session(), a.action, json.loads(a.arg))))
    elif a.op == "tile":
        device, script = me.agent(me.session())
        print(json.dumps(script.exports_sync.tile(a.x, a.y)))
        script.unload()
        device.detach()


if __name__ == "__main__":
    main()
