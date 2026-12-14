"""Capture the selected game's OpenGL surface using Windows Graphics Capture."""

import ctypes
import threading
from ctypes import wintypes

import win32gui as gui
from PIL import Image
from windows_capture import WindowsCapture


def capture_client(hwnd):
    capture = WindowsCapture(cursor_capture=False, window_hwnd=hwnd)
    done = threading.Event()
    frames = []

    @capture.event
    def on_frame_arrived(frame, control):
        try:
            if not frames:
                frames.append(Image.fromarray(frame.frame_buffer[:, :, 2::-1].copy()))
        finally:
            control.stop()
            done.set()

    @capture.event
    def on_closed():
        done.set()

    controller = capture.start_free_threaded()
    if not done.wait(3):
        controller.stop()
        raise TimeoutError("No game frame after 3 seconds")
    controller.wait()
    if not frames:
        raise RuntimeError("Game capture closed")
    size = gui.GetClientRect(hwnd)[2:]
    dpi = ctypes.windll.user32.SetThreadDpiAwarenessContext
    dpi.restype = ctypes.c_void_p
    dpi.argtypes = [ctypes.c_void_p]
    previous = dpi(-4)
    try:
        return crop_client(hwnd, frames[0]).resize(size)
    finally:
        dpi(previous)


def crop_client(hwnd, image):
    w, h = gui.GetClientRect(hwnd)[2:]
    x, y = gui.ClientToScreen(hwnd, (0, 0))
    rect = wintypes.RECT()
    bounds = [gui.GetWindowRect(hwnd)]
    if not ctypes.windll.dwmapi.DwmGetWindowAttribute(
        ctypes.c_void_p(hwnd), 9, ctypes.byref(rect), ctypes.sizeof(rect)
    ):
        bounds.insert(0, (rect.left, rect.top, rect.right, rect.bottom))
    if image.size != (w, h):
        for left, top, right, bottom in bounds:
            if image.size == (right - left, bottom - top):
                image = image.crop((x - left, y - top, x - left + w, y - top + h))
                break
        else:
            raise RuntimeError(f"Frame size {image.size} did not match {bounds}")
    if all(a == b for a, b in image.getextrema()):
        raise RuntimeError("Blank game surface")
    return image
