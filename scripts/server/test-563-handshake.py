"""Regression check for 5.63 Windows client-to-server ENet framing.

The real 5.63 client prefixes each UDP frame with six bytes before the classic
ENet header/checksum/command stream and includes those bytes in the checksum.
Server-to-client frames remain classic ENet. This test sends a prefixed
CONNECT directly to an isolated server on loopback, verifies the classic
VERIFY_CONNECT reply, and checks a bad prefix is ignored.
"""
import argparse
import os
from pathlib import Path
import random
import socket
import struct
import subprocess
import tempfile
import time
import zlib

ROOT = Path(__file__).resolve().parents[2]
SERVER = ROOT / "GrowtopiaServer/server"


def free_port(kind):
    with socket.socket(socket.AF_INET, kind) as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def enet_crc_wire(data: bytes) -> bytes:
    crc = zlib.crc32(data) & 0xFFFFFFFF
    swapped = struct.unpack("<I", struct.pack(">I", crc))[0]
    return struct.pack("<I", swapped)


def make_prefix(port: int, valid: bool = True) -> bytes:
    a = random.randrange(0, port + 1)
    b = (a ^ port) if valid else (a ^ port ^ 1)
    c = (random.randrange(0, 0x8000) & 0xF3DF) | 0x920D
    return struct.pack(">HHH", a, b, c)


def connect_command(connect_id: bytes = bytes.fromhex("deadbeef")) -> bytes:
    assert len(connect_id) == 4
    cmd = bytearray()
    cmd += bytes([0x82, 0xFF, 0x00, 0x01])  # CONNECT|ACKN, control channel, seq 1
    cmd += struct.pack(">H", 0)             # outgoingPeerID
    cmd += bytes([0xFF, 0xFF])              # incoming/outgoing session id
    cmd += struct.pack(">I", 1392)          # mtu (5.63 ENet default)
    cmd += struct.pack(">I", 65536)         # window size
    cmd += struct.pack(">I", 2)             # channels
    cmd += struct.pack(">I", 0)             # incoming bandwidth
    cmd += struct.pack(">I", 0)             # outgoing bandwidth
    cmd += struct.pack(">I", 5000)          # throttle interval
    cmd += struct.pack(">I", 2)             # throttle acceleration
    cmd += struct.pack(">I", 2)             # throttle deceleration
    cmd += connect_id                         # raw host-order bytes
    cmd += struct.pack(">I", 0)             # connect data
    assert len(cmd) == 48
    return bytes(cmd)


def prefixed_packet(port: int, valid: bool, connect_id: bytes = bytes.fromhex("deadbeef")) -> bytes:
    prefix = make_prefix(port, valid)
    header = struct.pack(">HH", 0x8FFF, 0x1234)  # SENT_TIME | unassigned peer 0xFFF
    command = connect_command(connect_id)
    checksum_input = prefix + header + bytes(4) + command
    checksum = enet_crc_wire(checksum_input)
    return prefix + header + checksum + command


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--server", type=Path, default=SERVER / "login-listener-growid.exe")
    args = parser.parse_args()
    server_exe = args.server.resolve()
    flags = subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0
    subprocess.run([str(server_exe), "--self-test"], check=True, capture_output=True,
                   creationflags=flags)
    with tempfile.TemporaryDirectory(prefix="gt-563-handshake-") as tmp:
        root = Path(tmp)
        udp, http = free_port(socket.SOCK_DGRAM), free_port(socket.SOCK_STREAM)
        captures = root / "captures"
        output = root / "server.out.txt"
        with output.open("w") as out:
            process = subprocess.Popen(
                [str(server_exe), "--port", str(udp), "--http-port", str(http),
                 "--no-compression", "--capture-dir", str(captures)],
                stdout=out, stderr=out, creationflags=flags)
            try:
                deadline = time.monotonic() + 10
                session = None
                while time.monotonic() < deadline:
                    if process.poll() is not None:
                        raise AssertionError(output.read_text(errors="replace"))
                    dirs = list(captures.glob("session-*")) if captures.exists() else []
                    if dirs:
                        log = dirs[0] / "server.log"
                        if log.exists() and "Ready." in log.read_text(errors="replace"):
                            session = dirs[0]
                            break
                    time.sleep(0.05)
                if session is None:
                    raise AssertionError("server readiness timeout: " + output.read_text(errors="replace"))

                connect_id = bytes.fromhex("deadbeef")
                with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
                    sock.bind(("127.0.0.1", 0))
                    sock.settimeout(2.0)
                    # Invalid prefix must not produce a VERIFY_CONNECT.
                    sock.sendto(prefixed_packet(udp, valid=False, connect_id=connect_id), ("127.0.0.1", udp))
                    try:
                        sock.recvfrom(4096)
                        raise AssertionError("server accepted a malformed 5.63 prefix")
                    except socket.timeout:
                        pass

                    sock.sendto(prefixed_packet(udp, valid=True, connect_id=connect_id), ("127.0.0.1", udp))
                    reply, _ = sock.recvfrom(4096)
                word = struct.unpack_from(">H", reply, 0)[0]
                sflags = word & 0xC000
                sid = word & 0x0FFF
                header_size = (4 if (sflags & 0x8000) else 2) + 4
                if sflags & 0x4000:
                    raise AssertionError("unexpected compressed verify-connect in --no-compression run")
                desired = reply[header_size - 4:header_size]
                check_input = bytearray(reply)
                check_input[header_size - 4:header_size] = connect_id
                if enet_crc_wire(bytes(check_input)) != desired:
                    raise AssertionError(f"server verify-connect checksum mismatch: {desired.hex()}")
                command = reply[header_size:header_size + 44]
                if len(command) != 44 or command[0:2] != b"\x83\xff":
                    raise AssertionError("missing VERIFY_CONNECT command: " + command.hex())
                if command[40:44] != connect_id:
                    raise AssertionError("verify-connect did not echo connectID")
                if sid != 0:
                    raise AssertionError(f"unexpected server peer id {sid}")
                (session / "stop-request").touch()
                if process.wait(timeout=10) != 0:
                    raise AssertionError("server did not stop cleanly")
            finally:
                if process.poll() is None:
                    process.terminate()
                    process.wait(timeout=5)
        print("5.63 HANDSHAKE PASS: prefixed CONNECT accepted, malformed prefix ignored, classic VERIFY_CONNECT checksum verified.")


if __name__ == "__main__":
    main()