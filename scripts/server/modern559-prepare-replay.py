#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Prepare a private offline Session replay; never writes capture bytes into source.

The file contains all retained RX application packets, TX action text and TX
movement snapshots. Login TX is omitted. RX may still contain account/session
data, so keep the generated file private. The default native cache matches the
recorded accepted hash; Rust replay checks its hash and record framing.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import struct

CAPTURE = "20261014T225447848Z-pid24316"


def prepare(capture, catalog, output, repository):
    output = output.resolve()
    if output.is_relative_to(repository.resolve()):
        raise ValueError("Replay contains private receive data; output must be outside the repository")
    events_bytes = (capture / "events.jsonl").read_bytes()
    packet_bytes = (capture / "packets.bin").read_bytes()
    records = [json.loads(line) for line in events_bytes.splitlines()]
    session = records[0]
    if session.get("kind") != "session" or session.get("format") != 1:
        raise ValueError("Unsupported capture header")
    frequency = session["qpc_frequency"]
    if frequency <= 0:
        raise ValueError("Invalid QPC frequency")
    first = next(r["qpc"] for r in records if r["kind"] in ("packet", "event"))
    selected = []
    offset = sequence = 0
    rx = actions = movement = 0
    for event in records[1:]:
        if event["kind"] not in ("packet", "event"):
            continue
        sequence += 1
        if event["sequence"] != sequence or event["blob_offset"] != offset:
            raise ValueError("Capture sequence/range gap")
        size = event["captured_length"]
        if size < 0 or offset + size > len(packet_bytes):
            raise ValueError("Truncated packet data")
        payload = packet_bytes[offset:offset + size]
        offset += size
        if event["kind"] != "packet":
            continue
        if not event["packet_valid"] or size != event["declared_length"] or size < 4:
            raise ValueError("Replay requires complete retained application packets")
        kind = struct.unpack_from("<I", payload)[0]
        if kind != event["application_type"]:
            raise ValueError("Application envelope mismatch")
        if event["direction"] == "rx":
            direction = 1
            rx += 1
        elif kind in (2, 3) and size >= 5 and payload[4:-1].startswith(b"action|"):
            direction = 2
            actions += 1
        elif kind == 4 and size >= 60 and payload[4] == 0:
            direction = 2
            movement += 1
        else:
            continue  # Includes every TX login/token packet.
        selected.append((event["sequence"], event["connection_id"],
                         event["qpc"] - first, direction, payload))
    if offset != len(packet_bytes):
        raise ValueError("Unreferenced packet bytes")
    catalog_bytes = catalog.read_bytes()
    if not 6 <= len(catalog_bytes) <= 64 * 1024 * 1024:
        raise ValueError("Catalog length outside supported range")
    version, count = struct.unpack_from("<HI", catalog_bytes)
    if not 12 <= version <= 27:
        raise ValueError("Replay requires a supported modern catalog")
    digests = [hashlib.sha256(data).digest()
               for data in (events_bytes, packet_bytes, catalog_bytes)]
    output.parent.mkdir(parents=True, exist_ok=True)
    with output.open("wb") as stream:
        stream.write(struct.pack("<8sQII", b"GT559RP1", frequency,
                                 len(selected), len(catalog_bytes)))
        for digest in digests:
            stream.write(digest)
        stream.write(catalog_bytes)
        for seq, connection, ticks, direction, payload in selected:
            stream.write(struct.pack("<IIQBI", seq, connection, ticks, direction, len(payload)))
            stream.write(payload)
    summary = dict(format=1, private_output=str(output), records=len(selected),
                   rx_packets=rx, tx_actions=actions, tx_movement=movement,
                   catalog=dict(source=str(catalog.resolve()), version=version,
                                count=count, sha256=digests[2].hex()),
                   events_sha256=digests[0].hex(), packets_sha256=digests[1].hex(),
                   dropped=records[-1].get("dropped"), clean_stop=records[-1]["kind"] == "stop",
                   limitation="Matching cache hash checked by Rust replay; authentication, media and native physics are not validated")
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    repository = Path(__file__).resolve().parents[2]
    local = Path(os.environ.get("LOCALAPPDATA", Path.home() / "AppData/Local"))
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--capture", type=Path, default=local / "GrowtopiaRewrite/analysis/5.59-packets" / CAPTURE)
    parser.add_argument("--catalog", type=Path, default=local / "Growtopia/cache/items.dat")
    parser.add_argument("--output", type=Path, default=local / "GrowtopiaRewrite/analysis/5.59-packets" / ("replay-" + CAPTURE + ".bin"))
    args = parser.parse_args()
    prepare(args.capture, args.catalog, args.output, repository)
