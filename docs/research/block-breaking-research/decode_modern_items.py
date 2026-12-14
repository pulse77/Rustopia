"""Read-only modern catalog probe; follows client/src/items.rs boundaries.

Offsets are serialized absolute byte positions, not native object offsets.
This script records raw fields; field vocabulary does not prove game semantics.
"""
import hashlib
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
KEY = b"PBG892FXX982ABC*"

def decode(path, selected_ids=(), collision_types=()):
    data = path.read_bytes()
    pos = 0
    def take(n):
        nonlocal pos
        if pos + n > len(data):
            raise ValueError(f"truncated at {pos}, need {n}")
        start = pos
        pos += n
        return data[start:pos]
    def integer(n):
        return int.from_bytes(take(n), "little")
    def string():
        return take(integer(2))
    version, count = integer(2), integer(4)
    assert 11 <= version <= 26
    found = []
    property_bit_matches = []
    for expected in range(count):
        rec = {"record_start": pos, "fields": {}, "offsets": {}}
        def field(name, n):
            rec["offsets"][name] = pos
            rec["fields"][name] = integer(n)
        field("id", 4)
        assert rec["fields"]["id"] == expected, (expected, rec)
        field("flags", 2); field("action", 1); field("material", 1)
        enc = string()
        name = bytes(b ^ KEY[(expected+i) % len(KEY)] for i,b in enumerate(enc)).decode("utf-8", "replace")
        rec["fields"]["name"] = name
        rec["fields"]["texture"] = string().decode("utf-8", "replace")
        for label,n in [("texture_hash",4),("visual_effect",1),("cooking_time",4),
                        ("texture_x",1),("texture_y",1),("texture_type",1),
                        ("stripey_wallpaper",1),("collision_type",1),("break_hits",1),
                        ("reset_time",4),("clothing_type",1),("rarity",2),("max_amount",1)]:
            field(label,n)
        rec["fields"]["extra_file"] = string().decode("utf-8", "replace")
        field("extra_file_hash",4); field("audio_volume",4)
        rec["fields"]["auxiliary_strings"] = [string().decode("utf-8", "replace") for _ in range(4)]
        for label,n in [("seed_base",1),("seed_overlay",1),("tree_base",1),("tree_leaves",1),
                        ("seed_color",4),("seed_overlay_color",4),("ingredient_1",2),("ingredient_2",2),
                        ("grow_time",4),("extension_v7_integer",4)]:
            field(label,n)
        rec["fields"]["extension_v7_string"] = string().decode("utf-8", "replace")
        rec["fields"]["extension_v8_strings"] = [string().decode("utf-8", "replace") for _ in range(2)]
        field("extension_v8_u64",8)
        rec["offsets"]["extension_v9_integers"] = pos
        rec["fields"]["extension_v9_integers"] = [integer(4) for _ in range(16)]
        rec["fields"]["extension_v10_integers"] = [integer(4) for _ in range(2)]
        rec["fields"]["extension_v11_string"] = string().decode("utf-8", "replace")
        suffix_start = pos
        for gate,n in [(12,13),(13,4),(14,4),(15,25)]:
            if version >= gate:
                rec["offsets"][f"v{gate}_raw"] = pos
                rec["fields"][f"v{gate}_raw"] = take(n).hex()
        if version >= 15: rec["fields"]["v15_string"] = string().decode("utf-8", "replace")
        if version >= 16: rec["fields"]["v16_string"] = string().decode("utf-8", "replace")
        for gate,n in [(17,4),(18,4),(19,9),(21,2)]:
            if version >= gate:
                rec["offsets"][f"v{gate}_raw"] = pos
                rec["fields"][f"v{gate}_raw"] = take(n).hex()
        if version >= 22: rec["fields"]["v22_string"] = string().decode("utf-8", "replace")
        for gate,n in [(23,4),(24,1)]:
            if version >= gate:
                rec["offsets"][f"v{gate}_raw"] = pos
                rec["fields"][f"v{gate}_raw"] = take(n).hex()
        if version >= 25:
            rec["fields"]["v25_string"] = string().decode("utf-8", "replace")
            field("v25_integer",4)
        if version >= 26: field("v26_byte",1)
        rec["record_end"] = pos
        rec["modern_suffix_hex"] = data[suffix_start:pos].hex()
        if rec["fields"]["extension_v9_integers"][0] & 0x40000:
            property_bit_matches.append({k: rec["fields"][k] for k in ["id", "name", "action", "clothing_type", "extension_v9_integers"]})
        if expected in selected_ids or rec["fields"]["collision_type"] in collision_types or name in {"Dirt", "Rock", "Crystal Block", "Pickaxe", "Dirt Seed", "Rock Seed", "Crystal Seed", "Crystal Block Seed", "Pickaxe Seed"}:
            rec["raw_record_hex"] = data[rec["record_start"]:pos].hex()
            found.append(rec)
    assert pos == len(data), (pos, len(data))
    native_hash = 0x55555555
    for b in data:
        native_hash = (((native_hash << 5) | (native_hash >> 27)) + b) & 0xffffffff
    return {"path": path.relative_to(ROOT).as_posix(), "byte_length": len(data),
            "sha256": hashlib.sha256(data).hexdigest(), "native_hash_hex": f"{native_hash:08x}",
            "version":version,"count":count,"consumed_bytes":pos,"trailing_bytes":len(data)-pos,
            "selected_records":found,
            "first_v9_word_bit_0x40000_match_count": len(property_bit_matches),
            "first_v9_word_bit_0x40000_first_40_matches": property_bit_matches[:40]}

if __name__ == "__main__":
    result = [decode(ROOT / p) for p in ["GrowtopiaServer/GrowtopiaGame/items.dat", "gameFiles/Growtopia v2-994/items.dat"]]
    print(json.dumps(result, indent=2))
