"""Fixed operations for the verified, session-owned 2.994 reference."""

import time
from pathlib import Path

import frida
import win32process

AGENT = Path(__file__).with_name("game.js")


def invoke(session, action, arg=""):
    hwnd, snapshot = session.target()
    tid, pid = win32process.GetWindowThreadProcessId(hwnd)
    if pid != session.child.pid:
        raise RuntimeError("Lost game window")
    app = snapshot.pointer(snapshot.base + 0x40A730)
    if not app:
        raise RuntimeError("Game not initialized")

    def tick():
        return snapshot.unpack(app + 0x2EC, "I")[0]

    before = tick()
    for _ in range(20):
        time.sleep(0.09)
        if before != tick():
            break
    else:
        raise RuntimeError("Game clock stalled")
    target = frida.attach(pid)
    try:
        agent = target.create_script(AGENT.read_text(encoding="utf8"))
        agent.load()
        try:
            if not session.running():
                raise RuntimeError("Client exited")
            return agent.exports_sync.execute(hex(snapshot.base), tid, action, arg)
        finally:
            agent.unload()
    finally:
        target.detach()
