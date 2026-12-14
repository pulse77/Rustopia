"""Check the local capture fixture and correlate fresh chat packets to this client."""

import json
import socket
import struct
import time
from pathlib import Path

import psutil

ROOT = Path(__file__).resolve().parents[2] / "GrowtopiaServer/server"


def check_guest_endpoint():
    log = fixture()
    listeners = {
        c.pid
        for c in psutil.net_connections(kind="tcp4")
        if c.laddr == ("127.0.0.1", 80) and c.status == psutil.CONN_LISTEN
    }
    if len(listeners) != 1 or not log.parent.name.endswith(
        f"-pid{next(iter(listeners))}"
    ):
        raise RuntimeError("Private HTTP and game listeners must match")
    for host in ("growtopia1.com", "growtopia2.com"):
        if {r[4][0] for r in socket.getaddrinfo(host, 80)} != {"127.0.0.1"}:
            raise RuntimeError("Discovery is not loopback-only")


def fixture():
    owners = {
        c.pid
        for c in psutil.net_connections(kind="udp4")
        if c.laddr == ("127.0.0.1", 17091) and c.pid
    }
    if len(owners) != 1:
        raise RuntimeError("Expected the private loopback fixture on UDP 17091")
    listener = psutil.Process(owners.pop())
    if Path(listener.exe()) != ROOT / "login-listener-capture.exe":
        raise RuntimeError("Unexpected private listener")
    return max(
        (ROOT / "logs").glob(f"session-*-pid{listener.pid}*/traffic.jsonl"),
        key=lambda f: f.stat().st_mtime,
    )


def channel(pid):
    ports = {a.laddr.port for a in psutil.Process(pid).net_connections(kind="udp4")}
    path = fixture()
    # Read a bounded tail. Only inspect routing metadata and world join events.
    with path.open("rb") as f:
        start = max(0, path.stat().st_size - 4_000_000)
        f.seek(start)
        if start:
            f.readline()
        joined = None
        for line in f:
            if not line.endswith(b"\n"):
                break
            row = json.loads(line)
            if row.get("endpoint") not in {f"127.0.0.1:{p}" for p in ports}:
                continue
            if row.get("direction") == "rx" and row.get("application_type") == 3:
                body = bytes.fromhex(row["raw_hex"])[4:].rstrip(b"\0\n")
                if body.startswith(b"action|join_request\n"):
                    joined = (
                        row["connection_id"]
                        if b"NAME|TEST" in body.upper().splitlines()
                        else None
                    )
                if body.startswith(b"action|quit"):
                    joined = None
        if joined is None:
            raise RuntimeError(
                "Cannot confirm this client's TEST join on the private fixture"
            )
    return path, joined


def tile_receipt(stream, connection, x, y, item, timeout=0.55):
    """Correlate the exact native tile request and causal fixture update."""
    deadline = time.monotonic() + timeout
    rx = None
    while time.monotonic() < deadline:
        pos = stream.tell()
        line = stream.readline()
        if not line.endswith(b"\n"):
            stream.seek(pos)
            time.sleep(0.025)
            continue
        row = json.loads(line)
        if row.get("connection_id") != connection:
            continue
        data = bytes.fromhex(row.get("raw_hex", ""))
        if (
            len(data) < 60
            or data[:4] != b"\x04\0\0\0"
            or struct.unpack_from("<ii", data, 48) != (x, y)
        ):
            continue
        kind = data[4]
        value = struct.unpack_from("<i", data, 24)[0]
        if row.get("direction") == "rx" and kind == 3 and value == item:
            rx = row["seq"]
        elif (
            rx
            and row.get("direction") == "tx_queued"
            and row.get("cause_rx") == rx
            and (
                (kind == 8 and item == 18)
                or (kind == 3 and value == item)
                or (
                    kind == 12
                    and item == 18
                    and struct.unpack_from("<i", data, 12)[0] == -1
                )
            )
        ):
            return {
                "rx": rx,
                "tx": row["seq"],
                "verified": True,
                "update_type": kind,
                "update_value": value,
            }
    return {"rx": rx, "verified": False}


def receipt(stream, connection, message, timeout=3):
    deadline = time.monotonic() + timeout
    rx = None
    while time.monotonic() < deadline:
        pos = stream.tell()
        line = stream.readline()
        if not line.endswith(b"\n"):
            stream.seek(pos)
            time.sleep(0.05)
            continue
        row = json.loads(line)
        if row.get("connection_id") != connection:
            continue
        raw = bytes.fromhex(row.get("raw_hex", ""))[4:].rstrip(b"\0\n")
        if row.get("direction") == "rx" and raw in (
            b"action|input\n|text|" + message.encode(),
            b"action|input\ntext|" + message.encode(),
        ):
            rx = row["seq"]
        elif (
            rx
            and row.get("direction") == "tx_queued"
            and row.get("cause_rx") == rx
            and b": " + message.encode() in raw
        ):
            return {"received": True, "echo_queued": True, "rx": rx, "tx": row["seq"]}
    return {"received": bool(rx), "echo_queued": False, "rx": rx}
