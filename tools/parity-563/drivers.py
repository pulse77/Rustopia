"""The two clients behind one interface: launch, enter_world, script, result, close.

close() only ever touches a process that launch() started, and does nothing if there is none.
"""
import hashlib
import importlib.util
import json
import os
import shutil
import socket
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
POLL = 0.25


def wait(done, seconds, what):
    """Call done() until it returns something true."""
    deadline = time.monotonic() + seconds
    while True:
        value = done()
        if value:
            return value
        if time.monotonic() > deadline:
            raise TimeoutError(f"{what}: nothing after {seconds} s")
        time.sleep(POLL)


class Native:
    """The installed 5.63 game through tools/automation-563/server.py."""
    name = "native"
    world = "PARITYN"

    def __init__(self, host, port):
        if host != "127.0.0.1":
            raise ValueError("the native client can only be pointed at 127.0.0.1")
        self.port, self.game, self.process, self.refused = port, None, None, None

    def launch(self):
        import psutil
        with socket.socket() as login:
            login.settimeout(2)
            if login.connect_ex(("127.0.0.1", 443)):
                raise RuntimeError("the local login page is not running; see README.md")
        path = ROOT / "tools/automation-563/server.py"
        spec = importlib.util.spec_from_file_location("gt563_server", path)
        self.game = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.game)
        if not hasattr(self.game, "gt563_script"):
            raise RuntimeError("tools/automation-563/server.py has no gt563_script yet")
        self.game.gt563_launch(self.port)
        self.process = psutil.Process(self.game.state["pid"])

    def _shown(self, part):
        return self.game.gt563_screen(contains=part)

    def _press(self, name, seconds=30):
        def attempt():
            try:
                return self.game.gt563_press_button(name) or True
            except self.game.frida.RPCException as error:
                self.refused = error
        try:
            wait(attempt, seconds, f"press {name}")
        except TimeoutError as error:
            raise TimeoutError(f"{error} ({self.refused})") from None

    def enter_world(self, world):
        self._press("Play Online")
        wait(lambda: self._shown("WorldSelectMenu"), 60, "world selection")
        # A rules dialog normally covers the menu, a moment after it opens.
        try:
            wait(lambda: self._shown("GenericDialog"), 5, "rules dialog")
            def closed():  # A press while the dialog slides in is lost.
                if not self._shown("GenericDialog"):
                    return True
                self._press("Continue", 5)
                time.sleep(0.75)
            wait(closed, 15, "closing the rules dialog")
        except TimeoutError:
            if self._shown("GenericDialog"):
                raise
        self.game.gt563_press("root/GUI/OldUIScreenEntity/WorldSelectMenu/name_input_box")
        self.game.gt563_type(world, erase=24)  # 24 is the longest world name.
        self._press("Enter World")
        wait(lambda: self._shown("WorldSpecificGUI/GameMenu"), 30, "entering the world")

    def clear_view(self):
        """Drag the inventory off the screen by its handle, so that pictures show the world."""
        rpc = self.game.state["script"].exports_sync
        path = "root/GUI/WorldSpecificGUI/GameMenu/ItemsParent/InventoryGrab"
        rows = {r["path"]: r for r in rpc.screen(True)}
        x, y = 0, -rows[path]["size"][1] / 2  # Its place is that of its lower edge.
        parts = path.split("/")
        for i in range(len(parts)):
            pos = (rows.get("/".join(parts[:i + 1])) or {}).get("pos") or [0, 0]
            x, y = x + pos[0], y + pos[1]
        rpc.bag_scroll([[5, "press", x, y], *([6 + i, "move", x, y + (766 - y) * (i + 1) / 25] for i in range(25)),
                        [40, "release", x, 766]], 60)
        wait(lambda: rpc.bag_scroll_result()["done"], 10, "moving the inventory")

    def script(self, inputs, updates):
        self.game.gt563_script(inputs, updates)

    def result(self):
        return self.game.gt563_script_result()

    def close(self):
        if not self.game:
            return
        import psutil
        backup = self.game.state["backup"]
        try:
            self.game.gt563_close()
        finally:
            # Left over only if the normal close failed, or launch was interrupted half-way.
            left = [self.process] if self.process else [
                p for p in psutil.Process().children(recursive=True) if p.name().lower() == "growtopia.exe"]
            for process in left:
                if process.is_running():
                    process.kill()
                    process.wait(10)
                    if backup:
                        shutil.copy2(backup, self.game.GAME / "save.dat")
            self.game = self.process = None


class Rust:
    """Our client through its --control channel (client/src/control.rs)."""
    name = "rust"
    world = "PARITYR"

    def __init__(self, host, port, exe=None):
        self.server = f"{host}:{port}"
        self.exe = Path(exe or ROOT / "client/dist/growtopia-rs.exe").resolve()
        # Its own settings folder: the user's mod menu and options would change the physics.
        self.profile = ROOT / "client/validation/parity-563/rust-profile"
        self.info = self.profile / "GrowtopiaRewrite/control.json"
        self.process = self.channel = self.sha256 = None

    def _read_info(self):
        try:
            return json.loads(self.info.read_text())
        except (OSError, ValueError):
            return None

    def _request(self, cmd, **fields):
        line = json.dumps(dict(fields, cmd=cmd, token=self.channel["token"])) + "\n"
        with socket.create_connection(("127.0.0.1", self.channel["port"]), 5) as s:
            s.settimeout(35)
            s.sendall(line.encode())
            with s.makefile(encoding="utf-8") as replies:
                reply = json.loads(replies.readline() or '{"ok":false,"error":"connection closed"}')
        if reply.get("ok") is False:
            raise RuntimeError(f"Rust client, {cmd}: {reply.get('error', reply)}")
        return reply

    def launch(self):
        # A second --control client would overwrite the first one's control.json.
        old = self._read_info()
        if old:
            with socket.socket() as s:
                s.settimeout(1)
                if s.connect_ex(("127.0.0.1", old["port"])) == 0:
                    raise RuntimeError("a Rust client with --control is already running")
        self.sha256 = hashlib.sha256(self.exe.read_bytes()).hexdigest()
        game = Path(os.environ["LOCALAPPDATA"]) / "Growtopia"
        self.profile.mkdir(parents=True, exist_ok=True)
        # No mod is on, and none of the overlays that are on for a new player.
        mods = self.profile / "GrowtopiaRewrite/mods.json"
        mods.parent.mkdir(exist_ok=True)
        mods.write_text('{"flags": []}', encoding="utf-8")
        self.process = subprocess.Popen(
            [str(self.exe), "--control", "--protocol", "5.62", "--server", self.server, "--no-audio",
             "--assets", str(game), "--items", str(game / "cache/items.dat")],
            env=dict(os.environ, LOCALAPPDATA=str(self.profile)),
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            creationflags=subprocess.CREATE_NEW_PROCESS_GROUP)  # Ctrl+C reaches only this tool.

        def ready():
            if self.process.poll() is not None:
                raise RuntimeError(f"the Rust client stopped with code {self.process.returncode}")
            info = self._read_info()
            if info and info.get("pid") == self.process.pid:
                self.channel = info
                return True
        wait(ready, 30, "Rust control channel")
        self._request("status")

    def _wait_status(self, done, seconds, what):
        last = {}

        def ready():
            last.update(self._request("status"))
            return done(last)
        try:
            wait(ready, seconds, what)
        except TimeoutError as error:
            raise TimeoutError(f"{error}; page {last.get('page')}, message {last.get('message')}") from None

    def enter_world(self, world):
        self._request("connect")
        self._wait_status(lambda s: s["page"] == "WorldSelect", 60, "world selection")
        self._request("join", world=world)
        self._wait_status(lambda s: s["page"] == "World" and s.get("world", {}).get("name") == world
                          and s.get("player"), 30, "entering the world")

    def clear_view(self):
        self._request("clear_view")

    def script(self, inputs, updates):
        self._request("script", inputs=inputs, updates=updates)

    def result(self):
        return self._request("script_result")

    def close(self):
        process, self.process = self.process, None
        if not process or process.poll() is not None:
            return
        try:
            if self.channel:
                self._request("quit")
                process.wait(10)
        except (OSError, ValueError, RuntimeError, subprocess.TimeoutExpired):
            pass
        finally:
            if process.poll() is None:
                process.kill()
                process.wait(10)
