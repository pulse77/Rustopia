"""Single-owner Windows client. No system-wide input or foreground activation."""

import ctypes
import hashlib
import io
import subprocess
import time
from pathlib import Path

import psutil
import win32api
import win32con as wc
import win32event
import win32gui as gui
import win32process as proc
import win32ui
from PIL import Image

from state import Snapshot

EXE = (
    Path(__file__).resolve().parents[2]
    / "patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe"
)
DIGEST = "fa718d125327c089f17bc07970d10e6dc807d178b34aeca916359fb3720e1a73"
KEYS = {
    "left": wc.VK_LEFT,
    "right": wc.VK_RIGHT,
    "jump": wc.VK_UP,
    "back": wc.VK_ESCAPE,
}


def references():
    names = {EXE.name.lower(), "growtopia.exe", "growtopia.multi-instance.exe"}
    return [
        p.pid
        for p in psutil.process_iter(["name"])
        if (p.info["name"] or "").lower() in names
    ]


def verify_file():
    if EXE.is_symlink() or hashlib.sha256(EXE.read_bytes()).hexdigest() != DIGEST:
        raise RuntimeError("Unexpected patched executable")


def game_window(pid):
    windows = []

    def consider(hwnd, _):
        if (
            proc.GetWindowThreadProcessId(hwnd)[1] == pid
            and gui.IsWindowVisible(hwnd)
            and gui.GetWindowText(hwnd) == "Growtopia"
            and not gui.GetWindow(hwnd, wc.GW_OWNER)
        ):
            windows.append(hwnd)
        return True

    gui.EnumWindows(consider, None)
    if len(windows) != 1:
        raise RuntimeError("Expected exactly one owned Growtopia window")
    return windows[0]


class Session:
    def __init__(self):
        self.child = None

    def running(self):
        return self.child is not None and self.child.poll() is None

    def launch(self):
        if self.running():
            return self.status()
        verify_file()
        mutex = win32event.CreateMutex(None, False, r"Local\GrowtopiaAutomation2994")
        if win32event.WaitForSingleObject(mutex, 0) not in (0, 128):
            raise RuntimeError("Another launch in progress")
        try:
            if references():
                raise RuntimeError(
                    "Existing reference protected. No launch or attachment."
                )
            startup = subprocess.STARTUPINFO()
            startup.dwFlags |= subprocess.STARTF_USESHOWWINDOW
            startup.wShowWindow = wc.SW_SHOWNOACTIVATE
            self.child = subprocess.Popen(
                [str(EXE)],
                cwd=EXE.parent,
                startupinfo=startup,
                stdin=subprocess.DEVNULL,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
        finally:
            win32event.ReleaseMutex(mutex)
        deadline = time.monotonic() + 12
        while time.monotonic() < deadline and self.running():
            try:
                game_window(self.child.pid)
            except RuntimeError:
                time.sleep(0.15)
            else:
                return self.status()
        raise RuntimeError(
            "Client exited or window not ready. Check gt_status before retrying."
        )

    def target(self):
        if not self.running():
            raise RuntimeError("No client launched by this session")
        pid = self.child.pid
        hwnd = game_window(pid)
        handle = win32api.OpenProcess(
            wc.PROCESS_QUERY_INFORMATION | wc.PROCESS_VM_READ, False, pid
        )
        base = proc.EnumProcessModules(handle)[0]
        if Path(proc.GetModuleFileNameEx(handle, base)) != EXE or not self.running():
            raise RuntimeError("Client identity changed")
        verify_file()
        if ctypes.windll.user32.IsHungAppWindow(hwnd):
            raise RuntimeError("Client unresponsive")
        return hwnd, Snapshot(base, lambda a, n: proc.ReadProcessMemory(handle, a, n))

    def status(self):
        if not self.running():
            return {"owned": False, "protected_pids": references()}
        hwnd, snap = self.target()
        info = {
            "owned": True,
            "pid": self.child.pid,
            "base": hex(snap.base),
            "size": gui.GetClientRect(hwnd)[2:],
            "minimized": bool(gui.IsIconic(hwnd)),
        }
        try:
            info.update(snap.player())
        except (ValueError, RuntimeError, win32api.error, OSError) as exc:
            info.update(state="unknown", reason=str(exc))
        return info

    def send(self, hwnd, message, wparam, lparam):
        if (
            not self.running()
            or proc.GetWindowThreadProcessId(hwnd)[1] != self.child.pid
        ):
            raise RuntimeError("Lost target")
        gui.PostMessage(hwnd, message, wparam, lparam)

    def key(self, name, ms):
        if not 20 <= ms <= 2000:
            raise ValueError("Expected 20..2000 ms")
        hwnd, snap = self.target()
        if name in ("jump", "left", "right") and not snap.world():
            raise RuntimeError("World required")
        vk = KEYS[name]
        code = 1 | (win32api.MapVirtualKey(vk, 0) << 16)
        if vk in (wc.VK_LEFT, wc.VK_RIGHT, wc.VK_UP):
            code |= 1 << 24
        self.send(hwnd, wc.WM_KEYDOWN, vk, code)
        try:
            time.sleep(ms / 1000)
        finally:
            self.send(hwnd, wc.WM_KEYUP, vk, code - 0x40000000)
        return self.after()

    def click(self, x, y, width, height):
        hwnd, _ = self.target()
        if gui.IsIconic(hwnd) or gui.GetClientRect(hwnd)[2:] != (width, height):
            raise RuntimeError("Minimized or resized. Capture a new frame.")
        if not (0 <= x < width <= 32767 and 0 <= y < height <= 32767):
            raise ValueError("Outside client")
        point = x | y << 16
        self.send(hwnd, wc.WM_MOUSEMOVE, 0, point)
        self.send(hwnd, wc.WM_LBUTTONDOWN, wc.MK_LBUTTON, point)
        try:
            time.sleep(0.06)
        finally:
            self.send(hwnd, wc.WM_LBUTTONUP, 0, point)
        return self.after()

    def zoom(self, steps):
        if not 1 <= abs(steps) <= 8:
            raise ValueError("Use 1..8 signed wheel steps")
        hwnd, snap = self.target()
        if not snap.world() or gui.IsIconic(hwnd):
            raise RuntimeError("Visible world required")
        w, h = gui.GetClientRect(hwnd)[2:]
        x, y = gui.ClientToScreen(hwnd, (w // 2, h // 2))
        point = x & 0xFFFF | ((y & 0xFFFF) << 16)
        delta = (120 if steps > 0 else -120) << 16
        for _ in range(abs(steps)):
            self.send(hwnd, wc.WM_MOUSEWHEEL, delta, point)
            time.sleep(0.05)
        return self.after()

    def after(self):
        time.sleep(0.12)
        return {"delivery": "posted", "after": self.status()}

    def screenshot(self):
        hwnd, _ = self.target()
        if gui.IsIconic(hwnd):
            raise RuntimeError("Window minimized")
        w, h = gui.GetClientRect(hwnd)[2:]
        if not 0 < w * h <= 16_777_216:
            raise RuntimeError("Invalid capture size")
        dc = gui.GetDC(hwnd)
        source = win32ui.CreateDCFromHandle(dc)
        dest = source.CreateCompatibleDC()
        bitmap = win32ui.CreateBitmap()
        try:
            bitmap.CreateCompatibleBitmap(source, w, h)
            old = dest.SelectObject(bitmap)
            try:
                # PW_CLIENTONLY | PW_RENDERFULLCONTENT. Never fall back to desktop pixels.
                if not ctypes.windll.user32.PrintWindow(
                    ctypes.c_void_p(hwnd), ctypes.c_void_p(dest.GetSafeHdc()), 3
                ):
                    raise RuntimeError("PrintWindow failed")
                frame = Image.frombytes(
                    "RGB", (w, h), bitmap.GetBitmapBits(True), "raw", "BGRX"
                )
                if all(a == b for a, b in frame.getextrema()):
                    gui.SendMessageTimeout(
                        hwnd,
                        wc.WM_PRINTCLIENT,
                        dest.GetSafeHdc(),
                        4,
                        wc.SMTO_ABORTIFHUNG,
                        500,
                    )
                    frame = Image.frombytes(
                        "RGB", (w, h), bitmap.GetBitmapBits(True), "raw", "BGRX"
                    )
            finally:
                dest.SelectObject(old)
        finally:
            dest.DeleteDC()
            gui.ReleaseDC(hwnd, dc)
            if bitmap.GetHandle():
                gui.DeleteObject(bitmap.GetHandle())
        if all(a == b for a, b in frame.getextrema()):
            raise RuntimeError("Blank or mismatched window capture")
        out = io.BytesIO()
        frame.save(out, "PNG")
        return out.getvalue()
