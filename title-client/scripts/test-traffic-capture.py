"""Synthetic capture checks. Does not establish native client protocol parity."""
import argparse
import json
import os
from pathlib import Path
import socket
import struct
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]
SERVER = ROOT / "GrowtopiaServer/server"


def free_port(kind):
    with socket.socket(socket.AF_INET, kind) as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def wait_for(predicate, process, output):
    deadline = time.monotonic() + 10
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise AssertionError(output.read_text(errors="replace"))
        value = predicate()
        if value:
            return value
        time.sleep(0.05)
    raise AssertionError("readiness timeout: " + output.read_text(errors="replace"))


def read_records(session):
    lines = (session / "traffic.jsonl").read_text(encoding="ascii").splitlines()
    records = [json.loads(line) for line in lines]
    assert [r["seq"] for r in records] == list(range(1, len(records) + 1))
    assert all(a["elapsed_us"] <= b["elapsed_us"] for a, b in zip(records, records[1:]))
    for record in records:
        if "raw_hex" in record:
            assert len(bytes.fromhex(record["raw_hex"])) == record["size"]
    assert records[0]["event"] == "session_start"
    assert records[-1]["event"] == "session_end"
    return records


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--server", type=Path, default=SERVER / "login-listener-capture.exe")
    args = parser.parse_args()
    server_exe = args.server.resolve()
    flags = subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0
    build = ROOT / "title-client/validation/traffic-capture-build"
    build.mkdir(parents=True, exist_ok=True)
    edge = build / "capture-edge-probe.exe"
    objects = [SERVER / "build" / (s + ".o") for s in
               ("callbacks", "compress", "host", "list", "packet", "peer", "protocol", "win32")]
    subprocess.run(["g++", "-std=c++17", "-O2", "-Wall", "-Wextra", "-static",
                    "-I", str(SERVER), "-I", str(SERVER / "vendor/enet/include"),
                    str(ROOT / "title-client/server-support/capture_edge_probe.cpp"),
                    *map(str, objects), "-lws2_32", "-lwinmm", "-o", str(edge)], check=True)
    subprocess.run([str(server_exe), "--self-test"], check=True, capture_output=True, creationflags=flags)
    with tempfile.TemporaryDirectory(prefix="gt-traffic-capture-") as tmp:
        root = Path(tmp)
        items = root / "SYNTHETIC-TEST-ONLY.dat"
        db = bytearray(struct.pack("<HI", 3, 834))
        for item_id in range(834):
            db += struct.pack("<IHBBHH", item_id, 0, 18 if item_id == 14 else 17, 0, 0, 0)
            primary = bytearray(23)
            primary[14] = 18
            primary[15:19] = struct.pack("<I", 60)
            db += primary + struct.pack("<H", 0) + bytes(28)
        items.write_bytes(db)
        captures = root / "sessions"
        previous = set()
        packet_total = 0
        for run in range(2):
            udp, http = free_port(socket.SOCK_DGRAM), free_port(socket.SOCK_STREAM)
            output_path = root / f"stdout-{run}.txt"
            with output_path.open("w") as output:
                process = subprocess.Popen([str(server_exe), "--port", str(udp), "--http-port", str(http),
                                            "--items", str(items), "--capture-dir", str(captures)],
                                           stdout=output, stderr=output, creationflags=flags)
                try:
                    wait_for(lambda: "Ready." in output_path.read_text(errors="replace"), process, output_path)
                    sessions = set(captures.iterdir())
                    new = sessions - previous
                    assert len(new) == 1
                    session = new.pop()
                    previous = sessions
                    body = b"version=2.994&password=capture-fixture-only"
                    headers = (f"POST /growtopia/server_data.php?test=yes HTTP/1.1\r\nHost: localhost\r\n"
                               f"Content-Length: {len(body)}\r\nX-Test: capture\r\n\r\n").encode()
                    with socket.create_connection(("127.0.0.1", http), timeout=5) as sock:
                        sock.sendall(headers)
                        time.sleep(0.05)  # Ensure the body arrives in a separate recv.
                        sock.sendall(body)
                        response = bytearray()
                        while chunk := sock.recv(4096):
                            response.extend(chunk)
                    assert b"200 OK" in response
                    probe = subprocess.run([str(server_exe), "--probe", "--port", str(udp),
                                            "--http-port", str(http), "--items", str(items),
                                            "--probe-game-version", "2.994"], capture_output=True,
                                           text=True, timeout=25, creationflags=flags)
                    assert probe.returncode == 0 and "PROBE PASS" in probe.stdout, probe.stdout + probe.stderr + output_path.read_text(errors="replace")[-8000:]
                    result = subprocess.run([str(edge), str(udp)], capture_output=True, text=True,
                                            timeout=10, creationflags=flags)
                    assert result.returncode == 0, result.stderr
                    expected = [line[4:] for line in result.stdout.splitlines() if line.startswith("HEX ")]
                    assert len(expected) == 8
                    (session / "stop-request").touch()
                    assert process.wait(timeout=10) == 0
                    records = read_records(session)
                    packets = [r for r in records if r["event"] == "packet"]
                    packet_total += len(packets)
                    rx = [r for r in packets if r["direction"] == "rx"]
                    assert all(raw in [r["raw_hex"] for r in rx] for raw in expected)
                    dialog = next(r for r in rx if r["raw_hex"] == expected[0])
                    assert [line["value"] for line in dialog["lines"] if line.get("key") == "repeat"] == ["one", "two"]
                    assert dialog["trailing_nul"] and "capture-test-only" in dialog["text"]
                    binary = next(r for r in rx if r["raw_hex"] == expected[2])["update"]
                    assert binary["net_id"] == -42 and binary["tile"] == [-7, 88]
                    assert binary["position"] == [12.5, -30.25] and binary["velocity"][1] is None
                    assert len(binary["words"]) == 13 and binary["trailer_size"] == 4
                    callback = next(r for r in rx if r["raw_hex"] == expected[3])["update"]["variants"]
                    assert callback[0]["value"] == "CaptureFixture" and callback[2]["i32"] == -5
                    assert "decode_error" in next(r for r in rx if r["raw_hex"] == expected[4])["update"]
                    assert "decode_error" in next(r for r in rx if r["raw_hex"] == expected[6])
                    assert any(r["direction"] == "tx_queued" and r["cause_rx"] > 0 for r in packets)
                    rx_by_seq = {r["seq"]: r for r in rx}
                    assert all(r["cause_rx"] in rx_by_seq for r in records if r["cause_rx"])
                    assert any(r["event"] == "request_done" and r["context"]["phase"] == "WORLD_AND_SPAWN_SENT" for r in records)
                    assert len({r["connection_id"] for r in rx}) == 2
                    http_rx = [r for r in records if r["event"] == "http_rx_chunk"]
                    assert b"".join(bytes.fromhex(r["raw_hex"]) for r in http_rx) == headers + body
                    assert next(r for r in records if r["event"] == "http_request")["complete"]
                    assert bytes.fromhex(next(r for r in records if r["event"] == "http_tx")["raw_hex"]) == response
                    assert any(r["event"] == "diagnostic" and "outside 4..65536" in r["message"] for r in records)
                finally:
                    if process.poll() is None:
                        process.terminate()
                        process.wait(timeout=5)
        assert len(previous) == 2
    print(f"CAPTURE PASS: two independent runs, {packet_total} packets, full gameplay probe, HTTP body, exact raw bytes, malformed/unknown packets, variants, request correlation and graceful stop.")


if __name__ == "__main__":
    main()
