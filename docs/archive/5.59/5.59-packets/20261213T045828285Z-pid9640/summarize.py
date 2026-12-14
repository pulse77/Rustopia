# SPDX-License-Identifier: MIT
"""Emit aggregate packet counts and timing only. Never emit payloads or account fields."""
import collections
import hashlib
import json
from pathlib import Path
import re
import statistics
import struct
import sys


def summarize(root):
    events = (root / "events.jsonl").read_bytes()
    blob = (root / "packets.bin").read_bytes()
    rows = [json.loads(line) for line in events.splitlines()]
    freq = rows[0]["qpc_frequency"]
    counts = {d: collections.Counter() for d in ("tx", "rx")}
    hits = collections.Counter()
    previous = {}
    intervals = []
    offset = 0
    for event in rows:
        if event["kind"] not in ("packet", "event"):
            continue
        if event["blob_offset"] != offset:
            raise ValueError("non-contiguous payload")
        end = offset + event["captured_length"]
        packet = blob[offset:end]
        offset = end
        if event["kind"] != "packet":
            continue
        if len(packet) != event["declared_length"] or not event["packet_valid"]:
            raise ValueError("incomplete packet")
        direction = event["direction"]
        kind, = struct.unpack_from("<I", packet)
        body = packet[4:]
        label = f"outer/{kind}"
        if kind in (2, 3):
            match = re.match(rb"action\|([a-zA-Z_]{1,64})(?:\n|$)", body[:-1])
            if match:
                label += "/" + match[1].decode()
        if kind == 4:
            subtype = body[0]
            label = f"update/{subtype}"
            if subtype == 1 and body[57:59] == b"\x00\x02":
                size, = struct.unpack_from("<I", body, 59)
                name = body[63:63+size]
                if len(name) == size and re.fullmatch(rb"[A-Za-z0-9_]{1,80}", name):
                    label += "/" + name.decode()
            if direction == "tx" and subtype == 3:
                item, = struct.unpack_from("<I", body, 20)
                hits[item] += 1
                if item == 18:
                    xy = struct.unpack_from("<ii", body, 44)
                    now = event["qpc"]
                    if xy in previous and 0 < now - previous[xy] < freq:
                        intervals.append((now - previous[xy]) * 1000 / freq)
                    previous[xy] = now
        counts[direction][label] += 1
    if offset != len(blob):
        raise ValueError("unreferenced bytes")
    return dict(events_sha256=hashlib.sha256(events).hexdigest(),
                packets_sha256=hashlib.sha256(blob).hexdigest(),
                dropped=rows[-1].get("dropped"), clean_stop=rows[-1]["kind"] == "stop",
                totals={d: sum(c.values()) for d, c in counts.items()},
                packets=counts, tile_requests_by_item=hits,
                same_tile_fist_intervals_under_one_second=len(intervals),
                median_ms=statistics.median(intervals) if intervals else None)


if __name__ == "__main__":
    print(json.dumps(summarize(Path(sys.argv[1])), indent=2, sort_keys=True))
