import asyncio
import io
import json
import struct
import sys
import unittest
from pathlib import Path
from unittest.mock import Mock, patch

import win32api
import win32con as wc
import win32gui as gui
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
from PIL import Image

import client
from state import Snapshot


class NativeData(unittest.TestCase):
    def setUp(self):
        self.mem = {}
        self.base = 0x140000000
        self.snap = Snapshot(self.base, lambda a, n: self.mem[a][:n])
        self.put(self.base + 0x40A730, "Q", 0x10000)
        self.put(0x10B10, "Q", 0x20000)
        self.put(0x20128, "Q", 0x30000)
        self.put(0x20180, "Q", 0x40000)
        self.put(0x30018, "II", 100, 60)
        self.put(0x30028, "QQ", 0x50000, 0x50000 + 6000 * 128)
        self.put(0x40008, "ff", 256, 400)
        self.put(0x40184, "B", 1)

    def put(self, addr, fmt, *values):
        self.mem[addr] = struct.pack("<" + fmt, *values)

    def test_scene(self):
        self.assertEqual(
            self.snap.player(),
            {
                "state": "world_loaded",
                "x": 256,
                "y": 400,
                "width": 100,
                "height": 60,
                "grounded": True,
            },
        )
        self.put(0x30028, "QQ", 1, 2)
        self.assertIsNone(self.snap.world())
        self.put(self.base + 0x40A730, "Q", 0)
        self.assertEqual(self.snap.player()["state"], "no_valid_world")

    def test_objects(self):
        self.put(0x30058, "QQ", 0x60000, 1)
        self.put(0x60000, "Q", 0x70000)
        self.put(0x70000, "Q", 0x60000)
        self.put(0x70018, "ffHBBIII", 20, 32, 2, 11, 0, 100, 212, 0)
        self.assertEqual(self.snap.objects()["objects"][0]["amount"], 11)
        self.put(0x70000, "Q", 0x70000)
        with self.assertRaises(RuntimeError):
            self.snap.objects()

    def test_inventory(self):
        self.put(self.base + 0x40B3B0, "Q", 0x80000)
        self.put(0x800D8, "Q", 0)
        self.put(0x800E0, "QQ", 0x90000, 0x9000C)
        self.put(0x90000, "iff", 18, 30, 60)
        self.assertEqual(self.snap.inventory()["records"][0]["item"], 18)
        self.put(0x800E0, "QQ", 0x90000, 0x9000D)
        with self.assertRaises(ValueError):
            self.snap.inventory()


class Ownership(unittest.TestCase):
    def test_protect(self):
        session = client.Session()
        with (
            patch("client.references", return_value=[123]),
            patch("client.verify_file"),
            patch("client.subprocess.Popen") as start,
        ):
            with self.assertRaisesRegex(RuntimeError, "protected"):
                session.launch()
            start.assert_not_called()
        with self.assertRaisesRegex(RuntimeError, "No client"):
            session.click(10, 10, 100, 100)

    def test_window(self):
        received = []

        def handler(hwnd, msg, wp, lp):
            if msg in (wc.WM_KEYDOWN, wc.WM_KEYUP, wc.WM_LBUTTONDOWN, wc.WM_LBUTTONUP):
                received.append((msg, wp, lp))
            if msg in (wc.WM_PRINT, wc.WM_PRINTCLIENT):
                gui.FillRect(wp, (0, 0, 120, 80), gui.GetStockObject(wc.WHITE_BRUSH))
                gui.FillRect(wp, (0, 0, 30, 20), gui.GetStockObject(wc.BLACK_BRUSH))
                return 0
            return gui.DefWindowProc(hwnd, msg, wp, lp)

        cls = gui.WNDCLASS()
        cls.hInstance = win32api.GetModuleHandle(None)
        cls.lpszClassName = "AutomationTestOnly"
        cls.lpfnWndProc = handler
        atom = gui.RegisterClass(cls)
        hwnd = gui.CreateWindow(
            atom, "Synthetic", wc.WS_POPUP, 0, 0, 120, 80, 0, 0, cls.hInstance, None
        )
        self.addCleanup(gui.UnregisterClass, atom, cls.hInstance)
        self.addCleanup(gui.DestroyWindow, hwnd)
        session = client.Session()
        session.child = Mock(pid=win32api.GetCurrentProcessId())
        session.child.poll.return_value = None
        with patch.object(
            session,
            "target",
            return_value=(
                hwnd,
                Mock(base=1, player=Mock(return_value={"state": "world_loaded"})),
            ),
        ):
            with self.assertRaises(RuntimeError):
                session.click(12, 18, 121, 80)
            session.click(12, 18, 120, 80)
            session.key("jump", 30)
            gui.PumpWaitingMessages()
            self.assertEqual(
                [m[0] for m in received],
                [wc.WM_LBUTTONDOWN, wc.WM_LBUTTONUP, wc.WM_KEYDOWN, wc.WM_KEYUP],
            )
            self.assertEqual(received[0][2], 12 | 18 << 16)
            self.assertEqual(received[2][1], wc.VK_UP)
            session.child.pid += 1
            with self.assertRaisesRegex(RuntimeError, "Lost target"):
                session.key("back", 30)
            session.child.pid -= 1
            frame = Image.open(io.BytesIO(session.screenshot()))
            self.assertEqual(frame.size, (120, 80))
            self.assertEqual(frame.getpixel((80, 50)), (255, 255, 255))
            self.assertEqual(frame.getpixel((5, 5)), (0, 0, 0))

    def test_transport(self):
        asyncio.run(self.transport())

    async def transport(self):
        params = StdioServerParameters(
            command=sys.executable, args=[str(Path(__file__).with_name("server.py"))]
        )
        async with stdio_client(params) as streams, ClientSession(*streams) as mcp:
            await mcp.initialize()
            names = [tool.name for tool in (await mcp.list_tools()).tools]
            self.assertIn("gt_screenshot", names)
            result = await mcp.call_tool("gt_status", {})
            self.assertFalse(json.loads(result.content[0].text)["owned"])
            print(len(names), "tools", result.content[0].text)
            self.assertTrue((await mcp.call_tool("gt_jump", {})).isError)


if __name__ == "__main__":
    unittest.main()
