"""Stdio MCP that launches the installed 5.63 client with Frida attached and drives its menus.

The client refuses a later attach, so it must be started here (suspended) and stays
attached while this process lives. It is always pointed at a loopback server, and the
agent makes every connection from the game process to any other address fail.
"""
import base64
import hashlib
import os
from pathlib import Path
import shutil
import sys
import time

import frida
import psutil
from cryptography import x509
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
from mcp.server.fastmcp import FastMCP, Image

HERE = Path(__file__).resolve().parent
sys.path.append(str(HERE.parent / "automation"))

GAME = Path(os.environ["LOCALAPPDATA"]) / "Growtopia"
EXE = GAME / "Growtopia.exe"
EXE_SHA256 = "a1cfae9542e76f3da536eaddd664a693f937c673b6129c74fd46bd75032d66b2"
BACKUPS = Path(os.environ["LOCALAPPDATA"]) / "GrowtopiaRewrite" / "automation-563"
AGENTS = (HERE / "agent.js", HERE / "play.js", HERE / "scroll.js")
# Certificate of the local mock login page (tools/private-redirect/runtime-override).
LOGIN_CERT = HERE.parent / "private-redirect" / "runtime-override" / "out" / "mock-login.crt.pem"

mcp = FastMCP("growtopia-native-563")
state = {"pid": None, "session": None, "script": None, "backup": None}


def clients():
    return [p.pid for p in psutil.process_iter(["name"])
            if (p.info["name"] or "").lower() == "growtopia.exe"]


def login_pin():
    """SPKI hash that lets only this client's WebView2 accept the local login certificate."""
    if not LOGIN_CERT.exists():
        return None
    key = x509.load_pem_x509_certificate(LOGIN_CERT.read_bytes()).public_key()
    spki = key.public_bytes(Encoding.DER, PublicFormat.SubjectPublicKeyInfo)
    return base64.b64encode(hashlib.sha256(spki).digest()).decode()


def api():
    if not state["script"]:
        raise RuntimeError("No client. Call gt563_launch first.")
    return state["script"].exports_sync


@mcp.tool()
def gt563_launch(port: int = 17246) -> dict:
    """Start the client against 127.0.0.1:<port>. save.dat is put back by gt563_close.

    Play Online also needs the private server and mock_login_page.py to be running.
    """
    if clients():
        raise RuntimeError(f"Growtopia is already running ({clients()}); the game allows one client.")
    if hashlib.sha256(EXE.read_bytes()).hexdigest() != EXE_SHA256:
        raise RuntimeError("Growtopia.exe is not the analysed 5.63 build; addresses would be wrong.")
    BACKUPS.mkdir(parents=True, exist_ok=True)
    backup = BACKUPS / f"save-{time.strftime('%Y%m%d-%H%M%S')}.dat"
    shutil.copy2(GAME / "save.dat", backup)
    env = dict(os.environ)
    pin = login_pin()
    if pin:
        env["WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS"] = f"--ignore-certificate-errors-spki-list={pin}"
    pid = frida.spawn([str(EXE), "server=127.0.0.1", f"port={int(port)}", "loginurl=127.0.0.1"],
                      cwd=str(GAME), env=env)
    try:
        session = frida.attach(pid)
        script = session.create_script("".join(p.read_text(encoding="utf-8") for p in AGENTS))
        script.load()
        frida.resume(pid)
    except Exception:
        frida.kill(pid)
        raise
    state.update(pid=pid, session=session, script=script, backup=backup)
    deadline = time.monotonic() + 40
    while time.monotonic() < deadline and script.exports_sync.status()["frames"] < 60:
        time.sleep(0.5)
    return {"pid": pid, **script.exports_sync.status()}


@mcp.tool()
def gt563_screen(include_hidden: bool = False, contains: str = "") -> list:
    """List menu entities: path, id, components, position. Filter paths with `contains`."""
    rows = api().screen(include_hidden)
    return [r for r in rows if contains.lower() in r["path"].lower()]


@mcp.tool()
def gt563_press(path: str, entity_id: str = "") -> dict:
    """Click the one visible entity at `path` (as listed by gt563_screen)."""
    return api().press(path, entity_id)


@mcp.tool()
def gt563_menu(include_hidden: bool = False, buttons_only: bool = True, contains: str = "") -> list:
    """List RmlUi menu elements: document, id, label text, OnEvent action, position and size.

    The title, popups and in-world windows are RmlUi documents. Older screens such as
    Options, About and world selection are entities: use gt563_screen for those.
    """
    rows = [r for r in api().rml_screen(include_hidden) if r["button"] or not buttons_only]
    needle = contains.lower()
    return [r for r in rows
            if any(needle in r[k].lower() for k in ("doc", "id", "text", "action", "classes"))]


@mcp.tool()
def gt563_menu_events() -> list:
    """List the OnEvent action names that native screen controllers are listening for now."""
    return api().rml_events()


@mcp.tool()
def gt563_press_button(name: str) -> dict:
    """Click the one visible button with this label, id, action or entity name, in either UI.

    Waits up to 3 seconds for a button that is still sliding into view.
    """
    deadline = time.monotonic() + 3
    while True:
        try:
            return api().press_named(name)
        except frida.RPCException as error:
            if "covered or off screen" not in str(error) or time.monotonic() > deadline:
                raise
            time.sleep(0.2)


@mcp.tool()
def gt563_type(text: str, erase: int = 0, enter: bool = False) -> dict:
    """Type into the focused text field, after `erase` backspaces and before an optional Enter.

    Focus the field first: gt563_press for an entity, gt563_press_button for an RmlUi input.
    """
    codes = [8] * erase + [ord(c) for c in text] + [13] * enter
    if any(c > 126 or (c < 32 and c not in (8, 13)) for c in codes):
        raise ValueError("Only printable ASCII is supported.")
    return {"typed": api().type(codes)}


@mcp.tool()
def gt563_player() -> dict:
    """Position, speed and other physics state of the local player, and the selected item."""
    return api().player()


@mcp.tool()
def gt563_script(inputs: list, updates: int) -> dict:
    """Play inputs on exact game updates and record the player after every update.

    An input is [update, key, value]: left, right or jump with 1 or 0, select with an item ID,
    punch with [x, y], place with [item, x, y]. Returns at once; poll gt563_script_result.
    Close every dialog first. Format: tools/parity-563/FORMAT.md.
    """
    return api().script(inputs, updates)


@mcp.tool()
def gt563_script_result() -> dict:
    """The trace of the last script, or {"done": false} while it runs."""
    return api().script_result()


@mcp.tool()
def gt563_screenshot() -> Image:
    """Capture the game window."""
    return Image(data=screenshot_png(), format="png")


def screenshot_png():
    import io
    import win32gui
    import win32process
    from capture import capture_client
    windows = []

    def collect(hwnd, _):
        if win32gui.IsWindowVisible(hwnd) and win32process.GetWindowThreadProcessId(hwnd)[1] == state["pid"]:
            windows.append(hwnd)
    win32gui.EnumWindows(collect, None)
    if not windows:
        raise RuntimeError("The client has no visible window.")
    largest = max(windows, key=lambda h: win32gui.GetClientRect(h)[2] * win32gui.GetClientRect(h)[3])
    out = io.BytesIO()
    capture_client(largest).save(out, "PNG")
    return out.getvalue()


@mcp.tool()
def gt563_status() -> dict:
    """Frames presented, the thread that runs game calls, and connections that were blocked."""
    return {"pid": state["pid"], **api().status()}


@mcp.tool()
def gt563_close() -> dict:
    """Close the launched client and restore save.dat."""
    pid = state["pid"]
    if pid is None:
        return {"closed": False}
    try:
        state["script"].exports_sync.quit()
    except (frida.InvalidOperationError, frida.RPCException):
        frida.kill(pid)
    backup = state["backup"]
    state.update(pid=None, session=None, script=None, backup=None)
    deadline = time.monotonic() + 10
    while pid in clients() and time.monotonic() < deadline:
        time.sleep(0.2)
    restored = False
    if not clients():
        shutil.copy2(backup, GAME / "save.dat")
        restored = True
    return {"closed": pid not in clients(), "save_restored": restored}


if __name__ == "__main__":
    mcp.run()
