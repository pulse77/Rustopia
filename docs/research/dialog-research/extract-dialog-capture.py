"""Retain only fixture dialog packets; never publish login/chat records."""
import argparse
import hashlib
import json
from pathlib import Path
import struct


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("capture", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    raw = args.capture.read_bytes()
    records = [json.loads(line) for line in raw.splitlines() if line]
    retained = []
    for row in records:
        if row.get("event") != "packet": continue
        fields = {r.get("key"): r.get("value") for r in row.get("lines", [])}
        callbacks = {v["index"]: v.get("value") for v in row.get("update", {}).get("variants", []) if v["tag"] == 2}
        request = row["direction"] == "rx" and fields.get("action") in ("drop", "trash", "info")
        response = row["direction"] == "rx" and fields.get("action") == "dialog_return" and fields.get("dialog_name") in ("probe_drop", "probe_trash", "probe_info")
        fixture = row["direction"] == "tx_queued" and callbacks.get(0) == "OnDialogRequest" and "Dialog Probe:" in callbacks.get(1, "")
        if not (request or response or fixture): continue
        data = bytes.fromhex(row["raw_hex"])
        retained.append({key: row[key] for key in ("seq", "utc", "direction", "cause_rx", "application_type", "size", "raw_hex") if key in row})
        if request or response:
            # Native text allocations can include garbage after the meaningful records.
            retained[-1]["text_bytes_hex"] = data[4:].hex()
            retained[-1]["fields"] = {k: v for k, v in fields.items() if k in ("action", "dialog_name", "itemID", "count", "")}
        else: retained[-1]["fixture_dialog_text"] = callbacks[1]
        assert struct.unpack_from("<I", data)[0] == row["application_type"]
    output = {"source": str(args.capture.resolve()), "snapshot_sha256": hashlib.sha256(raw).hexdigest(),
              "source_event_count_at_snapshot": len(records), "packets": retained,
              "scope": "Only probe dialogs and inventory action requests. Fixture wording is test-authored."}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(output, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__": main()
