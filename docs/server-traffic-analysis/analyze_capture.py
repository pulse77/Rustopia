"""Summarize local JSONL captures without publishing login values or chat prose."""
import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import re
import struct
import sys


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("capture", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--items", type=Path, help="Optional modern offline item input; decoded with supplied server reader")
    parser.add_argument("--compact", action="store_true", help="Omit redundant per-word float interpretations from retained examples")
    args = parser.parse_args()
    raw = args.capture.read_bytes()
    records = [json.loads(line) for line in raw.splitlines() if line]
    assert [r["seq"] for r in records] == list(range(1, len(records) + 1))
    packets = [r for r in records if r["event"] == "packet"]
    rx_ids = {p["seq"] for p in packets if p["direction"] == "rx"}
    assert all(r["cause_rx"] in rx_ids for r in records if r.get("cause_rx"))
    for packet in packets:
        assert len(bytes.fromhex(packet["raw_hex"])) == packet["size"]
    correlated = defaultdict(list)
    for record in records:
        if record.get("cause_rx"):
            correlated[record["cause_rx"]].append(record)
    groups = {}
    for packet in packets:
        if packet["direction"] != "rx":
            continue
        lines = packet.get("lines", [])
        fields = {line.get("key"): line.get("value") for line in lines if "key" in line}
        normalized = dict(fields)
        for line in lines:
            if line.get("key") == "" and "|" in line.get("value", ""):
                key, value = line["value"].split("|", 1)
                normalized[key] = value
        login = "requestedName" in fields or "tankIDName" in fields
        action = fields.get("action", "(no action)")
        subtype = packet.get("update", {}).get("subtype")
        key = f"type{packet.get('application_type', '?')} " + ("login" if login else f"subtype{subtype}" if subtype is not None else action)
        group = groups.setdefault(key, {"count": 0, "first_seq": packet["seq"], "last_seq": 0,
                                       "sizes": Counter(), "flags": Counter(), "field_keys": set(),
                                       "data_values": Counter(), "replies": Counter(), "diagnostics": Counter(),
                                       "examples": [], "command_verbs": Counter(), "field_values": defaultdict(Counter)})
        group["count"] += 1
        group["last_seq"] = packet["seq"]
        group["sizes"][packet["size"]] += 1
        group["field_keys"].update(fields.keys())
        allowed = ("action", "dialog_name", "buttonClicked", "itemID", "count", "netid", "netID", "tileX", "tileY", "x", "y", "location")
        if not login:
            for key in allowed:
                if key in normalized:
                    group["field_values"][key][normalized[key]] += 1
        update = packet.get("update")
        if update:
            group["flags"][update["flags"]] += 1
            group["data_values"][update["data_u32"]] += 1
        if action == "input":
            text = normalized.get("text", "")
            group["command_verbs"][text.split()[0] if text.startswith("/") else "(chat prose omitted)"] += 1
        for response in correlated[packet["seq"]]:
            if response["event"] == "packet":
                variants = response.get("update", {}).get("variants", [])
                callback = next((v.get("value") for v in variants if v["index"] == 0 and v["tag"] == 2), None)
                response_fields = {line.get("key"): line.get("value") for line in response.get("lines", [])}
                label = callback or f"type{response.get('application_type')} " + str(response.get("update", {}).get("subtype", response_fields.get("action", "")))
                group["replies"][label] += 1
            if response["event"] == "diagnostic":
                message = response["message"]
                if message.startswith(("UNEXPECTED", "GAMEPLAY", "REJECT", "ERROR")):
                    message = re.sub(r"\b\d+\.\d+\.\d+\.\d+:\d+\b", "<peer>", message)
                    group["diagnostics"][message] += 1
        if len(group["examples"]) < (64 if action == "input" else 8):
            example = {"seq": packet["seq"], "utc": packet["utc"], "connection_id": packet["connection_id"], "size": packet["size"]}
            if login:
                example["login"] = {key: fields[key] for key in ("protocol", "game_version") if key in fields}
            else:
                example["fields"] = {key: value for key, value in normalized.items() if key in allowed}
                if action == "input" and text.startswith(("/give ", "/drop ", "/find ")):
                    tokens = text.split()
                    example["command"] = tokens[0]
                    example["argument_count"] = len(tokens)-1
                    if tokens[0] in ("/give", "/drop"):
                        example["numeric_arguments"] = [int(v) if v.isdecimal() else "(non-numeric)" for v in tokens[1:]]
                    example["result_messages"] = []
                    example["reply_packet_count"] = sum(r["event"] == "packet" for r in correlated[packet["seq"]])
                    for response in correlated[packet["seq"]]:
                        if response["event"] != "packet":
                            continue
                        response_fields = {line.get("key"): line.get("value") for line in response.get("lines", [])}
                        message = response_fields.get("msg", "")
                        if message.startswith(("give:", "drop:", "Usage:", "Invalid item", "You do not", "Cannot give", "Cannot drop")):
                            example["result_messages"].append(message)
            if update:
                example["update"] = update
                # Header-only byte evidence contains no login or chat payload.
                example["header_hex"] = packet["raw_hex"][:120]
            group["examples"].append(example)
    for group in groups.values():
        group["field_keys"] = sorted(group["field_keys"])
        group["field_values"] = {key: dict(value) for key, value in group["field_values"].items()}
        for key in ("sizes", "flags", "data_values", "replies", "diagnostics", "command_verbs"):
            group[key] = dict(group[key])
    assert sum(group["count"] for group in groups.values()) == len(rx_ids)
    callbacks = Counter()
    for packet in packets:
        if packet["direction"] == "tx_queued":
            for variant in packet.get("update", {}).get("variants", []):
                if variant["index"] == 0 and variant["tag"] == 2:
                    callbacks[variant["value"]] += 1
    summary = {"source_path": str(args.capture.resolve()), "sha256": hashlib.sha256(raw).hexdigest(),
               "bytes": len(raw), "records": len(records), "first_utc": records[0]["utc"],
               "last_utc": records[-1]["utc"], "clean_end": records[-1]["event"] == "session_end",
               "events": dict(Counter(r["event"] for r in records)),
               "directions": dict(Counter(p["direction"] for p in packets)),
               "connections": [{"id": r["connection_id"], "seq": r["seq"], "utc": r["utc"]}
                               for r in records if r["event"] in ("connect", "disconnect")],
               "http_requests": [{"seq": r["seq"], "size": r["size"], "complete": r["complete"]}
                                 for r in records if r["event"] == "http_request"],
               "tx_callbacks": dict(callbacks), "rx_groups": groups}
    summary["unknown_update_timeline"] = [
        {"seq": p["seq"], "utc": p["utc"], "elapsed_us": p["elapsed_us"], "update": p["update"], "header_hex": p["raw_hex"][:120]}
        for p in packets if p["direction"] == "rx" and p.get("update", {}).get("subtype") in (18, 24, 25)]
    if args.items:
        sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "GrowtopiaServer/server"))
        import convert_items
        item_bytes = args.items.read_bytes()
        version, count, items = convert_items.parse(item_bytes, 2811)
        summary["modern_offline_metadata"] = {
            "source_path": str(args.items.resolve()), "version": version, "count": count,
            "sha256": hashlib.sha256(item_bytes).hexdigest(),
            "records": [{"id": i["id"], "name": i["name"], "action": i["action"],
                         "collision": i["fields"][13], "durability": i["fields"][14],
                         "reset_seconds": struct.unpack_from("<I", i["fields"], 15)[0]}
                        for i in items if i["id"] in (2, 14, 18, 32, 242, 1404, 2796, 2810)]}
    if args.compact:
        for group in groups.values():
            for example in group["examples"]:
                example.get("update", {}).pop("words", None)
        for example in summary["unknown_update_timeline"]:
            example["update"].pop("words", None)
    output = json.dumps(summary, indent=2, ensure_ascii=True) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(output, encoding="utf-8")
    else:
        print(output, end="")


if __name__ == "__main__":
    main()
