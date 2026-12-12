"""Print only local movement fields from one server-side JSONL connection."""
import argparse
import json
import struct


def movement_rows(stream, connection):
    previous = None
    for line in stream:
        record = json.loads(line)
        if (record.get("connection_id") != connection or record["event"] != "packet"
                or record["direction"] != "rx" or record["application_type"] != 4
                or record.get("update", {}).get("subtype") != 0):
            continue
        data = bytes.fromhex(record["raw_hex"])
        if len(data) != record["size"] or len(data) not in (60, 61) or data[:5] != b"\x04\0\0\0\0":
            raise ValueError("unexpected movement frame")
        now = int(record["elapsed_us"])
        delta = "-" if previous is None else str(now - previous)
        previous = now
        yield (int(record["seq"]), delta, int(record["enet_flags"]) & 1,
               hex(struct.unpack_from("<I", data, 16)[0]), *struct.unpack_from("<4f", data, 28))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=argparse.FileType("rb"))
    parser.add_argument("connection", type=int)
    args = parser.parse_args()
    print("seq delta_us reliable flags x y vx vy")
    count = 0
    for row in movement_rows(args.capture, args.connection):
        print(*row)
        count += 1
    if not count:
        parser.error("no movement for this connection")
