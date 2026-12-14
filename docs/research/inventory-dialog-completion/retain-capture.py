"""Retain only inventory fixture dialogs/returns and their authoritative replies.

Raw logs remain local. Login, player identity, chat and unrelated state are omitted.
"""
import argparse
import hashlib
import json
from pathlib import Path

p = argparse.ArgumentParser()
p.add_argument("log", type=Path)
p.add_argument("output", type=Path)
a = p.parse_args()
events = [json.loads(line) for line in a.log.read_text(encoding="utf-8").splitlines()]
selected = []
causes = set()
for e in events:
    text = e.get("text", "")
    if e.get("event") == "packet" and e.get("direction") == "rx" and text.startswith("action|dialog_return\n") and "dialog_name|probe_" in text:
        raw = bytes.fromhex(e["raw_hex"])
        # Native allocates a trailer byte which can contain nonzero garbage.
        # Type2's final framing byte can be nonzero in native allocations.
        # Exclude it, then stop at any text NUL inside the payload.
        body = raw[4:-1].split(b"\x00", 1)[0].decode("ascii")
        selected.append({"seq":e["seq"], "utc":e["utc"], "connection_id":e.get("connection_id"), "direction":"rx", "application_type":2, "text":body, "inventory_before_hex":e.get("context",{}).get("inventory_wire_hex")})
        causes.add(e["seq"])
    update = e.get("update", {})
    if e.get("event") == "packet" and ((e.get("direction") == "tx_queued" and update.get("subtype") in (9,13,14)) or (e.get("direction") == "rx" and update.get("subtype") == 11)):
        selected.append({"seq":e["seq"], "utc":e["utc"], "connection_id":e.get("connection_id"), "cause_rx":e.get("cause_rx"), "direction":e.get("direction"), "raw_hex":e["raw_hex"], "subtype":update["subtype"]})
    variants = update.get("variants", [])
    if variants and variants[0].get("value") == "OnDialogRequest" and len(variants)>1 and "Inventory Fixture:" in variants[1].get("value", ""):
        selected.append({"seq":e["seq"], "utc":e["utc"], "direction":"tx", "cause_rx":e.get("cause_rx"), "dialog":variants[1]["value"]})
for e in events:
    if e.get("cause_rx") not in causes: continue
    if e.get("event") == "diagnostic" and e.get("message", "").startswith("DIALOG_FIXTURE"):
        selected.append({"seq":e["seq"], "utc":e["utc"], "cause_rx":e["cause_rx"], "result":e["message"]})
a.output.parent.mkdir(parents=True, exist_ok=True)
a.output.write_text(json.dumps({"source_path":str(a.log.resolve()), "source_sha256":hashlib.sha256(a.log.read_bytes()).hexdigest(), "events":sorted(selected,key=lambda e:e["seq"])},indent=2)+"\n",encoding="utf-8")
