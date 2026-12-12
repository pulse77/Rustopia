"""Single-owner Windows client. No system-wide input or foreground activation."""

import ctypes
import hashlib
import io
import json
import os
import subprocess
import time
from pathlib import Path

import psutil
import win32api
import win32con as wc
import win32event
import win32gui as gui
import win32process as proc

from state import Snapshot

EXE = (
    Path(__file__).resolve().parents[2]
    / "patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe"
)
DIGEST = "fa718d125327c089f17bc07970d10e6dc807d178b34aeca916359fb3720e1a73"
MARKER = Path(__file__).parent / ".venv" / "native-session.json"


class RecoveredChild(psutil.Process):
    def poll(self):
        return None if self.is_running() else 1


def identify(pid):
    return [pid, psutil.Process(pid).create_time()]


def remember(pid):
    MARKER.parent.mkdir(exist_ok=True)
    MARKER.write_text(
        json.dumps({"game": identify(pid), "owner": identify(os.getpid())})
    )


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

    def recover(self):
        if self.running():
            return self.status()
        mutex = win32event.CreateMutex(None, False, r"Local\GrowtopiaAutomation2994")
        if win32event.WaitForSingleObject(mutex, 0) not in (0, 128):
            raise RuntimeError("Another session is starting")
        try:
            marker = json.loads(MARKER.read_text())
            owner = marker["owner"][0]
            if psutil.pid_exists(owner) and identify(owner) == marker["owner"]:
                raise RuntimeError("Original server is still running")
            pid = marker["game"][0]
            if references() != [pid] or identify(pid) != marker["game"]:
                raise RuntimeError("Original automation client is gone")
            child = RecoveredChild(pid)
            if Path(child.exe()) != EXE or child.create_time() != marker["game"][1]:
                raise RuntimeError("Wrong game process")
            verify_file()
            remember(pid)
            self.child = child
        finally:
            win32event.ReleaseMutex(mutex)
        return self.status()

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
            remember(self.child.pid)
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

    def screenshot(self):
        hwnd, _ = self.target()
        if gui.IsIconic(hwnd):
            raise RuntimeError("Window minimized")
        w, h = gui.GetClientRect(hwnd)[2:]
        if not 0 < w * h <= 16_777_216:
            raise RuntimeError("Invalid capture size")
        from capture import capture_client

        out = io.BytesIO()
        capture_client(hwnd).save(out, "PNG")
        return out.getvalue()
