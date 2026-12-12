"""Compare the first guest join in two single-client server captures.

Only fixed labels, counts and numeric packet types are printed. No field values
or arbitrary field names are emitted. Run on separate sessions for each client.
"""
import argparse
import json
from pathlib import Path

ACTIONS = {"refresh_item_data", "enter_game", "validate_world", "join_request"}


def first_join(path):
    steps = []
    login = None
    connects = 0
    with path.open("rb") as stream:
        for seq, line in enumerate(stream, 1):
            row = json.loads(line)
            if row["seq"] != seq:
                raise ValueError("capture sequence gap")
            if row["event"] == "connect":
                connects += 1
                if connects > 1:
                    raise ValueError("multiple connections before join")
            if row["event"] != "packet" or row["direction"] != "rx":
                continue
            kind = int(row["application_type"])
            fields = {f["key"]: f.get("value") for f in row.get("lines", []) if "key" in f}
            action = fields.get("action")
            if "requestedName" in fields:
                if login is not None or "tankIDName" in fields:
                    raise ValueError("expected one guest login")
                login = set(fields)
                label = "guest"
            elif kind == 4:
                label = f"subtype {int(row['update']['subtype'])}"
            else:
                label = action if action in ACTIONS else "other"
            steps.append(f"{kind}/{label}")
            if kind == 3 and action == "join_request" and login is not None:
                return login, steps
    raise ValueError("no complete guest join request")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path)
    parser.add_argument("candidate", type=Path)
    args = parser.parse_args()
    ref, left = first_join(args.reference)
    candidate, right = first_join(args.candidate)
    print("Reference", " -> ".join(left))
    print("Candidate", " -> ".join(right))
    print("Guest keys shared", len(ref & candidate), "reference only", len(ref - candidate),
          "candidate only", len(candidate - ref))
