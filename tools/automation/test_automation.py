import asyncio
import io
import json
import struct
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

import client
import server
from fixture import receipt, tile_receipt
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

    def test_stacks(self):
        self.put(0x201D0, "QQ", 0x60000, 1)
        self.put(0x201E0, "H", 32)
        self.put(0x201F0, "I", 18)
        self.put(0x201E8, "I", 16)
        self.put(0x60000, "Q", 0x60100)
        self.put(0x60100, "Q", 0x60000)
        self.put(0x60110, "HBB", 18, 5, 1)
        result = self.snap.stacks()
        self.assertEqual(result["selected"], 18)
        self.assertEqual(
            result["stacks"], [{"item": 18, "amount": 5, "flags": 1, "equipped": True}]
        )
        self.put(0x60100, "Q", 0x60100)
        with self.assertRaises(RuntimeError):
            self.snap.stacks()

    def test_tile(self):
        self.put(0x50004 + (24 * 100 + 50) * 128, "HHH", 6, 0, 1)
        self.assertEqual(self.snap.tile(50, 24)["foreground"], 6)
        for point in [(-1, 0), (0, 60), (100, 0)]:
            with self.assertRaises(ValueError):
                self.snap.tile(*point)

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


class NativeActions(unittest.TestCase):
    def test_recorded_tile_responses(self):
        path = (
            Path(__file__).resolve().parents[2]
            / "docs/native-automation/evidence/tile-ack.jsonl"
        )
        data = path.read_bytes()
        stream = io.BytesIO(data)
        for item, kind, seq in [(2, 3, 689), (18, 8, 779), (3, 3, 807), (18, 12, 843)]:
            result = tile_receipt(stream, 1, 53, 24, item)
            self.assertEqual((result["tx"], result["update_type"]), (seq, kind))
        for connection, x in [(2, 53), (1, 54)]:
            self.assertFalse(
                tile_receipt(io.BytesIO(data), connection, x, 24, 2, 0.01)["verified"]
            )
        other = data.replace(b'"cause_rx": 684', b'"cause_rx": 685')
        self.assertFalse(
            tile_receipt(io.BytesIO(other), 1, 53, 24, 2, 0.01)["verified"]
        )

    def test_drop_guard_and_receipt(self):
        for item, amount in [(18, 1), (32, 1), (0, 2), (2, 201), (3, 0)]:
            with self.assertRaises(ValueError):
                server.gt_drop_item(item, amount)
        command = b"action|input\n|text|/drop 2 1"
        ack = b"drop: item 2 x1."

        def line(seq, direction, body, cause):
            return (
                json.dumps(
                    {
                        "connection_id": 5,
                        "seq": seq,
                        "direction": direction,
                        "raw_hex": (bytes(4) + body).hex(),
                        "cause_rx": cause,
                    }
                ).encode()
                + b"\n"
            )

        data = line(10, "rx", command, 0) + line(11, "tx_queued", ack, 9)
        self.assertFalse(
            server.drop_receipt(io.BytesIO(data), 5, command, ack, 0.01)["verified"]
        )
        data += line(12, "tx_queued", ack, 10)
        self.assertEqual(
            server.drop_receipt(io.BytesIO(data), 5, command, ack)["tx"], 12
        )

    def test_movement_and_option_limits(self):
        with patch("server.perform") as dispatch:
            for level in [-0.1, 1.1, float("nan")]:
                with self.assertRaises(ValueError):
                    server.gt_set_slider("a" * 24, level)
            with self.assertRaises(ValueError):
                server.gt_walk_to(20, timeout_ms=2000)
            with (
                patch("server.gt_get_player", return_value={"width": 100}),
                self.assertRaises(ValueError),
            ):
                server.gt_walk_to(3200)
            dispatch.assert_not_called()

    def test_guest(self):
        with (
            patch("server.session"),
            patch("server.check_guest_endpoint") as check,
            patch("server.perform") as dispatch,
            patch("server.gt_screen", return_value={"screen": "title"}),
            patch("server.wait_screen", return_value={"screen": "world_selector"}),
        ):
            for key in ("saved_guest", "setup_complete", "title"):
                dispatch.return_value = {
                    "title": True,
                    "setup_complete": True,
                    "saved_guest": True,
                    key: False,
                }
                self.assertTrue(server.gt_guest_connect()["user_action_required"])
                dispatch.assert_called_once_with("guestState")
                dispatch.reset_mock()
            dispatch.return_value = {
                "title": True,
                "setup_complete": True,
                "saved_guest": True,
            }
            self.assertEqual(server.gt_guest_connect()["screen"], "world_selector")
            dispatch.assert_called_with("guestConnect")
            self.assertEqual(check.call_count, 4)

    def test_field_validation(self):
        with patch("server.perform") as dispatch:
            for name, value in [("bad", "A"), ("a" * 24, "A" * 33), ("a" * 24, "/cmd")]:
                with self.assertRaises(ValueError):
                    server.gt_set_text(name, value)
            dispatch.assert_not_called()

    def test_workflow_stops_for_user(self):
        for screen in ["account", "legal"]:
            with (
                patch("server.session") as active,
                patch("server.gt_screen", return_value={"screen": screen}),
                patch("server.gt_chat") as chat,
            ):
                active.child.pid = 42
                self.assertEqual(
                    server.gt_test_world_chat(),
                    {"pid": 42, "screen": screen, "user_action_required": True},
                )
                chat.assert_not_called()

    def test_dynamic_button_names_require_unique_match(self):
        with (
            patch(
                "server.gt_screen",
                return_value={"screen": "unknown", "buttons": ["Next"]},
            ),
            patch(
                "server.gt_list_buttons",
                return_value={"result": [{"name": "Next"}] * 2},
            ),
            patch("server.gt_activate_button") as activate,
        ):
            with self.assertRaisesRegex(RuntimeError, "Ambiguous"):
                server.gt_press_button("Next")
            activate.assert_not_called()

    def test_chat_receipt_after_rejected_packet(self):
        path = (
            Path(__file__).resolve().parents[2]
            / "docs/native-automation/evidence/profile-chat.jsonl"
        )
        result = receipt(io.BytesIO(path.read_bytes()), 10, "hello world")
        self.assertEqual((result["rx"], result["tx"]), (3433, 3438))

    def test_recorded_screens(self):
        root = Path(__file__).resolve().parents[2] / "docs/native-automation/evidence"
        snapshots = [
            json.loads(line) for line in (root / "live.jsonl").read_text().splitlines()
        ]
        screens = [
            server.describe(row["result"]) for row in snapshots if row["op"] == "tree"
        ]
        self.assertEqual(
            {s["screen"] for s in screens},
            {"pause", "chat", "world_selector", "world_loaded"},
        )
        self.assertIn("Quit", screens[0]["buttons"])

    def test_receipt(self):
        path = (
            Path(__file__).resolve().parents[2]
            / "docs/native-automation/evidence/fixture.jsonl"
        )
        data = path.read_bytes()
        self.assertTrue(receipt(io.BytesIO(data), 8, "hello world")["echo_queued"])
        wrong = data.replace(b'"cause_rx":2809', b'"cause_rx":1000')
        self.assertFalse(
            receipt(io.BytesIO(wrong), 8, "hello world", 0.01)["echo_queued"]
        )
        self.assertFalse(receipt(io.BytesIO(data), 9, "hello world", 0.01)["received"])

    def test_wrong_menu(self):
        with (
            patch(
                "server.gt_screen",
                return_value={"screen": "title", "buttons": ["Quit"]},
            ),
            patch("server.perform") as dispatch,
        ):
            with self.assertRaises(RuntimeError):
                server.gt_press_button("Quit")
            dispatch.assert_not_called()

    def test_invalid_action(self):
        with self.assertRaises(ValueError):
            server.gt_chat("/drop 2")
        with self.assertRaises(ValueError):
            server.gt_enter_world("OTHER")


class Ownership(unittest.TestCase):
    def test_protect(self):
        session = client.Session()
        with (
            patch("client.records", return_value={}),
            self.assertRaisesRegex(RuntimeError, "No automation"),
        ):
            session.recover(123)
        with self.assertRaisesRegex(RuntimeError, "No client"):
            session.target()

    def test_independent_selection(self):
        from unittest.mock import Mock

        a, b = Mock(), Mock()
        a.status.return_value = {"pid": 10}
        b.status.return_value = {"pid": 20}
        with (
            patch.object(server, "session", a),
            patch.object(server, "clients", {10: a, 20: b}),
        ):
            for pid in (20, 10, 20):
                self.assertEqual(server.gt_select_instance(pid)["pid"], pid)
                self.assertEqual(server.gt_status()["pid"], pid)
            with self.assertRaises(RuntimeError):
                server.gt_select_instance(123)
            self.assertFalse(server.session.running())

    def test_launch_new(self):
        from unittest.mock import Mock

        a, b = Mock(), Mock()
        b.child.pid = 20
        with (
            patch.object(server, "session", a),
            patch.object(server, "clients", {10: a}),
            patch.object(server, "Session", return_value=b),
        ):
            server.gt_launch()
            b.launch.assert_not_called()
            server.gt_launch(new_instance=True)
            b.launch.assert_called_once()
            self.assertEqual(server.clients, {10: a, 20: b})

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
            self.assertTrue(
                {
                    "gt_ui_tree",
                    "gt_select_item",
                    "gt_place",
                    "gt_punch",
                    "gt_plant",
                    "gt_drop_item",
                    "gt_walk_to",
                    "gt_set_slider",
                    "gt_set_checkbox",
                    "gt_inventory_panel",
                    "gt_toggle_inventory",
                    "gt_get_tile",
                    "gt_get_stacks",
                    "gt_list_controls",
                    "gt_set_text",
                    "gt_guest_connect",
                    "gt_chat",
                    "gt_exit_world",
                    "gt_enter_world",
                    "gt_press_button",
                }
                <= set(names)
            )
            self.assertNotIn("gt_click", names)
            result = await mcp.call_tool("gt_status", {})
            self.assertFalse(json.loads(result.content[0].text)["owned"])
            print(len(names), "tools", result.content[0].text)
            self.assertTrue((await mcp.call_tool("gt_jump", {})).isError)


if __name__ == "__main__":
    unittest.main()
