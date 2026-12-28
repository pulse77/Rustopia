"""Tests with synthetic data and fake clients. No game, client or server is started.

    tools/automation/.venv/Scripts/python.exe -m unittest discover -s tools/parity-563
"""
import argparse
import contextlib
import io
import json
import struct
import sys
import tempfile
import threading
import types
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import compare  # noqa: E402
import drivers  # noqa: E402
import parity563  # noqa: E402

BASIC = parity563.load_scenarios(HERE / "scenarios/basic.py")


def trace(inputs=(), updates=20, dt=17, client="native-5.63", pos=(1760, 770), speed=250, scenario="walk"):
    x, rows = pos[0], []
    for keys in compare.held_keys(inputs, updates):
        vx = speed * (keys[1] - keys[0])
        x += vx * dt / 1000
        rows.append([dt, *keys, x, pos[1], vx, 0, 0, 0, 1, keys[0]])
    return dict(format=1, client=client, scenario=scenario, columns=list(compare.COLUMNS),
                start=[*pos, 0, 0, 0, 0, 1, 0], rows=rows, meta={})


def packet(seq, subtype=0, flags=0x20, value=0, pos=(1760, 770), vel=(0, 0), tile=(-1, -1), net=1, conn=1, tail=b"\0"):
    raw = struct.pack("<I4BiiIfI4ff2iI", 4, subtype, 0, 0, 0, net, 0, flags, 0, value, *pos, *vel, 0, *tile, 0) + tail
    return dict(event="packet", direction="rx", seq=seq, elapsed_us=seq * 200000, connection_id=conn, raw_hex=raw.hex())


def text(seq, body, conn=1):
    return dict(event="packet", direction="rx", seq=seq, elapsed_us=seq, connection_id=conn, text=body,
                raw_hex=(struct.pack("<I", 3) + body.encode()).hex())


class Traces(unittest.TestCase):
    walk = [[3, "right", 1], [13, "right", 0]]

    def test_identical(self):
        lines, first = compare.compare_traces(trace(self.walk), trace(self.walk, client="rust"))
        self.assertIsNone(first)
        self.assertIn("identical frame times", "\n".join(lines))

    def test_first_and_largest_difference(self):
        other = trace(self.walk)
        x = other["columns"].index("x")
        other["rows"][7][x] += 1
        other["rows"][9][x] += 4
        lines, first = compare.compare_traces(trace(self.walk), other)
        self.assertEqual(first, 7)
        self.assertTrue(any("first at update 7" in s and "largest 4 at update 9" in s for s in lines), lines)

    def test_frame_time_is_labelled_and_time_table_agrees(self):
        lines, first = compare.compare_traces(trace(self.walk), trace(self.walk, dt=16))
        self.assertEqual(first, 3)
        table = "\n".join(lines).split("By game time")[1]
        self.assertIn("AFFECTED BY FRAME TIME", table)
        self.assertIn("Rust replay test", table)
        self.assertNotIn("first at ms", table)

    def test_wrong_speed_shows_in_the_time_table(self):
        lines, _ = compare.compare_traces(trace(self.walk), trace(self.walk, dt=16, speed=310))
        self.assertIn("first at ms", "\n".join(lines).split("By game time")[1])

    def test_null_is_skipped_and_counted(self):
        other = trace()
        for row in other["rows"][:4]:
            row[compare.COLUMNS.index("rx")] = None
        lines, first = compare.compare_traces(trace(), other)
        self.assertIsNone(first)
        self.assertIn("4 null skipped", "\n".join(lines))

    def test_problems_reported_by_a_client_are_shown(self):
        bad = trace()
        bad["meta"] = dict(frames_with_missed_updates=2, refused=[[3, "too far"]])
        lines = "\n".join(compare.compare_traces(bad, trace())[0])
        self.assertIn("missed updates in 2 frames", lines)
        self.assertIn("too far", lines)

    def test_extra_columns_and_lengths(self):
        other = trace(updates=18)
        other["columns"].append("wet")
        other["start"].append(0)
        for row in other["rows"]:
            row.append(0)
        lines, first = compare.compare_traces(trace(), other)
        self.assertEqual(first, 18)
        self.assertIn("20 / 18 updates", "\n".join(lines))

    def test_check_trace_finds_a_late_input(self):
        late = trace([[4, "right", 1], [13, "right", 0]])
        with self.assertRaisesRegex(ValueError, "update 3 used keys"):
            compare.check_trace(late, self.walk, 20)
        with self.assertRaisesRegex(ValueError, "20 updates recorded"):
            compare.check_trace(late, None, 21)

    def test_pressed_is_one_update(self):
        rows = compare.held_keys([[1, "jump", 1], [3, "jump", 0]], 4)
        self.assertEqual(rows, [[0, 0, 0, 0], [0, 0, 1, 1], [0, 0, 1, 0], [0, 0, 0, 0]])


class Packets(unittest.TestCase):
    def test_header_offsets(self):
        # Absolute offsets as in state_packet (client) and packet_decode (server).
        raw = bytearray(61)
        raw[0], raw[4] = 4, 3
        for at, fmt, value in ((16, "<I", 0xA20), (24, "<I", 18), (28, "<f", 5), (32, "<f", 6),
                               (36, "<f", 7), (40, "<f", 8), (48, "<i", 9), (52, "<i", 10)):
            struct.pack_into(fmt, raw, at, value)
        p = compare.decode(dict(raw_hex=raw.hex()))
        self.assertEqual((p["subtype"], p["pos"], p["vel"]), (3, (5, 6), (7, 8)))
        self.assertIn("flags 0xa20 bytes 0,0,0 value 18 pos (5, 6) vel (7, 8) tile (9, 10)", p["text"])

    def test_unwritten_text_terminator(self):
        a, b = (compare.decode(dict(raw_hex=(b"\x02\0\0\0action|quit\n" + end).hex())) for end in (b"\0", b"\x12"))
        self.assertEqual((a["key"], b["key"]), ((2, "action|quit"),) * 2)

    def test_noise_is_not_a_difference(self):
        a = [packet(1), packet(2, 21), packet(3), packet(4, 3, value=18, tile=(56, 24)), packet(5, 11, value=7)]
        b = [packet(1, net=9, tail=b"\x5c"), packet(4, 3, value=18, tile=(56, 24)), packet(6, 11, value=8)]
        lines, found = compare.compare_packets(a, b)
        self.assertEqual(found, 0, lines)
        self.assertIn("1 x type 21 ignored", "\n".join(lines))

    def test_first_real_difference(self):
        a = [packet(1), packet(2, 3, value=18, tile=(56, 24)), packet(3)]
        b = [packet(1), packet(2, 3, value=18, tile=(57, 24)), packet(3)]
        lines, found = compare.compare_packets(a, b, "native", "rust")
        self.assertEqual(found, 1)
        self.assertTrue(any(s.startswith("  native: seq 2") and "tile (56, 24)" in s for s in lines), lines)
        self.assertTrue(any(s.startswith("  rust: seq 2") and "tile (57, 24)" in s for s in lines), lines)

    def test_missing_packet_and_place(self):
        a = [packet(1), packet(2, flags=0x30), packet(3)]
        self.assertEqual(compare.compare_packets(a, [a[0]])[1], 1)
        far = [packet(1, pos=(1800, 770))]
        self.assertIn("different place", "\n".join(compare.compare_packets([packet(1)], far)[0]))
        walking = [packet(1, pos=(1800, 770), vel=(250, 0))]
        self.assertEqual(compare.compare_packets([packet(1)], walking)[1], 0)

    def test_starts_after_own_join(self):
        join = "action|join_request\nname|parityn\ninvitedWorld|0\n"
        records = [packet(1, conn=2), text(2, "tankIDName|x"), text(3, join), packet(4, conn=2), packet(5)]
        packets, _ = compare.sent_packets(records)
        self.assertEqual([p["seq"] for p in packets], [5])
        self.assertEqual(compare.joined_world(records[2]), "PARITYN")
        with self.assertRaises(ValueError):
            compare.sent_packets([packet(1, conn=1), packet(2, conn=2)])


class Scenarios(unittest.TestCase):
    def solid(self, scenario, x, y):
        """Whether the 20x30 avatar at x, y overlaps ground or a scene tile."""
        tiles = {tuple(map(int, line.split()[1:3])) for line in scenario["scene"]}
        return any(ty >= 25 or (tx, ty) in tiles
                   for tx in range(x // 32, (x + 19) // 32 + 1) for ty in range(y // 32, (y + 29) // 32 + 1))

    def test_every_start_is_free_and_supported(self):
        for name, s in BASIC.items():
            with self.subTest(name):
                self.assertFalse(self.solid(s, *s["pos"]))
                self.assertTrue(self.solid(s, s["pos"][0], s["pos"][1] + 1))

    def test_obstacles_are_where_the_comments_say(self):
        wall, ceiling, ledge = BASIC["wall"], BASIC["ceiling"], BASIC["ledge"]
        self.assertFalse(self.solid(wall, 1900, 770))
        self.assertTrue(self.solid(wall, 1901, 770))
        self.assertFalse(self.solid(ceiling, 1990, 736))
        self.assertTrue(self.solid(ceiling, 1990, 735))
        self.assertTrue(self.solid(ledge, 2047, 675))
        self.assertFalse(self.solid(ledge, 2048, 675))
        self.assertFalse(self.solid(ledge, 2048, 770))

    def test_there_is_time_to_reach_them(self):
        def walked(updates, speed=250, acceleration=1200, dt=0.016):  # The slowest case.
            v = x = 0
            for _ in range(updates):
                v = min(speed, v + acceleration * dt)
                x += v * dt
            return x
        self.assertGreater(walked(60), 100)
        self.assertGreater(walked(60), 88)
        self.assertGreater(450 ** 2 / 2000, 34)

    def test_bad_scenarios(self):
        for inputs in ([[0, "right", 1]], [[9, "jump", 0]], [[3, "fly", 1]], [[3, "jump", 1], [2, "jump", 0]]):
            with self.subTest(inputs), self.assertRaises(ValueError):
                parity563.check_scenario("x", dict(inputs=inputs, updates=9))
        with self.assertRaisesRegex(ValueError, "unknown scenarios: nope"):
            parity563.load_scenarios(HERE / "scenarios/basic.py", ["nope"])


class FakeClient:
    def __init__(self, name="native", world="PARITYN", log=None, late=False, fail=None, hang=False):
        self.name, self.world, self.log, self.late, self.fail, self.hang = name, world, log, late, fail, hang
        self.calls, self.pos, self.seq = [], [0, 0], 0

    def control(self, *lines):
        self.calls.append(lines)
        self.pos = [int(v) for v in lines[-1].split()[1:]] if lines[-1].startswith("pos") else self.pos

    def launch(self):
        self.calls.append("launch")

    def enter_world(self, world):
        self.write(text(1, f"action|join_request\nname|{world}\n"))

    def write(self, record):
        if self.log:
            with open(self.log, "a", encoding="utf-8", newline="\n") as f:
                f.write(json.dumps(record) + "\n")

    def script(self, inputs, updates):
        if inputs and self.fail:
            raise self.fail
        shifted = [[at + 1, k, v] for at, k, v in inputs] if self.late else inputs
        self.trace = trace(shifted, updates, client=f"{self.name}-5.63", pos=self.pos)
        del self.trace["scenario"]
        self.write(packet(2, pos=self.pos))
        self.polls = 0

    def result(self):
        self.polls += 1
        done = self.polls > 1 and not self.hang
        return dict(done=True, trace=self.trace) if done else dict(done=False)

    def close(self):
        self.calls.append("close")


class Runs(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.out = Path(folder.name)
        quiet = contextlib.redirect_stdout(io.StringIO())
        quiet.__enter__()
        self.addCleanup(quiet.__exit__, None, None, None)
        for target, name, value in ((drivers, "POLL", 0.001), (parity563, "APPLY_SECONDS", 0),
                                    (parity563, "TAIL_SECONDS", 0), (parity563, "SETTLE_SECONDS", 0.05)):
            patch = mock.patch.object(target, name, value)
            patch.start()
            self.addCleanup(patch.stop)
        self.scenarios = {n: BASIC[n] for n in ("stand", "walk_right")}

    def test_both_clients_report_and_pack(self):
        log = self.out / "traffic.jsonl"
        log.write_text("")
        for client in (FakeClient(log=log), FakeClient("rust", "PARITYR", log)):
            errors = parity563.run_client(client, client.control, self.scenarios, self.out, parity563.Traffic(log))
            self.assertEqual(errors, {})
            self.assertEqual(client.calls[0], (f"world {client.world}", "clear"))
            self.assertEqual(client.calls[2], (f"world {client.world}", "clear", "pos 1760 770"))
            self.assertEqual(client.calls[-1], "close")
        report = parity563.report(self.scenarios, self.out)
        self.assertEqual(report.count("First difference: none"), 2)
        self.assertEqual(report.count("No difference in order"), 2)
        target = self.out / "packed.json"
        self.assertEqual(parity563.pack(self.out / "native", target), 2)
        packed = json.loads(target.read_text())
        self.assertEqual(packed["format"], 1)
        self.assertEqual(set(packed["traces"]["walk_right"]), {"scene", "pos", "columns", "start", "rows"})
        with self.assertRaisesRegex(ValueError, "not from the native client"):
            parity563.pack(self.out / "rust", target)

    def test_late_input_fails_the_scenario_only(self):
        stale = self.out / "native/walk_right.json"
        stale.parent.mkdir()
        stale.write_text("{}")
        client = FakeClient(late=True)
        errors = parity563.run_client(client, client.control, self.scenarios, self.out)
        self.assertEqual(list(errors), ["walk_right"])
        self.assertFalse(stale.exists())
        self.assertTrue((self.out / "native/stand.json").exists())

    def test_client_is_closed_after_errors_and_ctrl_c(self):
        for error in (RuntimeError("lost"), KeyboardInterrupt()):
            client = FakeClient(fail=error)
            with self.assertRaises(type(error)):
                parity563.run_client(client, client.control, self.scenarios, self.out)
            self.assertEqual(client.calls[-1], "close")

    def test_script_deadline(self):
        client = FakeClient(hang=True)
        with mock.patch.object(drivers.time, "monotonic", side_effect=range(0, 10000, 5)), \
                self.assertRaises(TimeoutError):
            parity563.play(client, [], 10)

    def test_script_that_ends_without_a_trace(self):
        client = FakeClient()
        client.result = lambda: dict(done=True, error="left the world")
        with self.assertRaisesRegex(RuntimeError, "left the world"):
            parity563.play(client, [], 10)

    def test_no_client_starts_without_server_control(self):
        client = FakeClient()
        with self.assertRaises(RuntimeError):
            parity563.run_client(client, mock.Mock(side_effect=RuntimeError("404")), self.scenarios, self.out)
        self.assertEqual(client.calls, [])

    def test_not_settled(self):
        client = FakeClient()
        errors = parity563.run_client(client, lambda *lines: None, self.scenarios, self.out)
        self.assertIn("not at rest", errors["stand"])

    def test_only_loopback(self):
        self.assertEqual(parity563.server_address("127.0.0.1:17246"), ("127.0.0.1", 17246))
        for bad in ("10.0.0.1:17246", "example.com:1", "127.0.0.1", "127.0.0.1:0"):
            with self.subTest(bad), self.assertRaises(argparse.ArgumentTypeError):
                parity563.server_address(bad)


class Wire(unittest.TestCase):
    def test_control_request_and_error(self):
        seen, replies = [], [{"ok": True}, {"ok": False, "line": 2, "error": "bad tile"}]

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                seen.append((self.path, self.rfile.read(int(self.headers["Content-Length"]))))
                body = json.dumps(replies.pop(0)).encode()
                self.send_response(200)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *args):
                pass
        server = HTTPServer(("127.0.0.1", 0), Handler)
        self.addCleanup(server.server_close)
        thread = threading.Thread(target=lambda: [server.handle_request() for _ in range(2)])
        thread.start()
        control = parity563.Control(*server.server_address)
        control("world PARITYN", "clear")
        with self.assertRaisesRegex(RuntimeError, "line 2: bad tile"):
            control("world PARITYN", "tile")
        thread.join()
        self.assertEqual(seen[0], ("/parity/control", b"world PARITYN\nclear\n"))


class Drivers(unittest.TestCase):
    def test_close_without_launch_does_nothing(self):
        with mock.patch.object(drivers.subprocess, "Popen", side_effect=AssertionError):
            drivers.Rust("127.0.0.1", 1).close()
            drivers.Native("127.0.0.1", 1).close()

    def test_native_only_accepts_the_address_it_can_use(self):
        with self.assertRaises(ValueError):
            drivers.Native("127.0.0.2", 1)

    def test_native_steps(self):
        """The menu steps of tools/automation-563/README.md, on a fake of its server.py."""
        done, shown = [], {"WorldSelectMenu": 1, "GenericDialog": 1}

        class RPCException(Exception):
            pass

        def press(name):
            if name == "Play Online" and name not in done and "retry" not in done:
                done.append("retry")
                raise RPCException("no such button")
            done.append(name)
            if name == "Continue":
                shown.pop("GenericDialog")
            if name == "Enter World":
                shown["WorldSpecificGUI/GameMenu"] = 1
            return {"kind": "entity"}
        native = drivers.Native("127.0.0.1", 1)
        native.game = types.SimpleNamespace(
            frida=types.SimpleNamespace(RPCException=RPCException), gt563_press_button=press,
            gt563_screen=lambda contains: [1] * shown.get(contains, 0),
            gt563_press=lambda path: done.append(path.rsplit("/", 1)[1]),
            gt563_type=lambda text, erase: done.append(text))
        with mock.patch.object(drivers, "POLL", 0.001):
            native.enter_world("PARITYN")
        self.assertEqual(done, ["retry", "Play Online", "Continue", "name_input_box", "PARITYN", "Enter World"])

    def test_native_kills_only_its_own_process_if_closing_fails(self):
        native, process = drivers.Native("127.0.0.1", 1), mock.Mock()
        process.is_running.return_value = True
        with tempfile.TemporaryDirectory() as folder:
            backup = Path(folder) / "backup.dat"
            backup.write_text("original")
            native.process = process
            native.game = types.SimpleNamespace(
                state={"backup": backup}, GAME=Path(folder), gt563_close=mock.Mock(side_effect=OSError("gone")))
            with self.assertRaises(OSError):
                native.close()
            process.kill.assert_called_once()
            self.assertEqual((Path(folder) / "save.dat").read_text(), "original")

    def test_rust_refuses_a_second_client(self):
        with tempfile.TemporaryDirectory() as folder, contextlib.closing(drivers.socket.create_server(
                ("127.0.0.1", 0))) as other, mock.patch.object(drivers.subprocess, "Popen", side_effect=AssertionError):
            rust = drivers.Rust("127.0.0.1", 1)
            rust.info = Path(folder) / "control.json"
            rust.info.write_text(json.dumps(dict(port=other.getsockname()[1], token="t", pid=1)))
            with self.assertRaisesRegex(RuntimeError, "already running"):
                rust.launch()

    def test_rust_request_format(self):
        with contextlib.closing(drivers.socket.create_server(("127.0.0.1", 0))) as server:
            seen = []

            def serve():
                for reply in ({"done": False}, {"ok": False, "error": "no world"}):
                    peer, _ = server.accept()
                    with peer, peer.makefile() as lines:
                        seen.append(json.loads(lines.readline()))
                        peer.sendall((json.dumps(reply) + "\n").encode())
            thread = threading.Thread(target=serve)
            thread.start()
            rust = drivers.Rust("127.0.0.1", 1)
            rust.channel = dict(port=server.getsockname()[1], token="t")
            self.assertEqual(rust.result(), {"done": False})
            with self.assertRaisesRegex(RuntimeError, "no world"):
                rust.script([[1, "jump", 1]], 5)
            thread.join()
        self.assertEqual(seen, [dict(cmd="script_result", token="t"),
                                dict(cmd="script", inputs=[[1, "jump", 1]], updates=5, token="t")])


if __name__ == "__main__":
    unittest.main()
