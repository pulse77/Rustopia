"""Read hand-item render fields from a modern items.dat (v<=27).

Field order follows client/src/items.rs (ItemDatabase::parse). flags2 is the
first u32 of the v9 block (5.43 Server/ItemInfo.c:975, ItemInfo::Serialize).
Usage: python -I read_hand_items.py <items.dat> [ids...]
"""
import hashlib, struct, sys

KEY = b"PBG892FXX982ABC*"

class R:
    def __init__(s, b): s.b, s.p = b, 0
    def take(s, n):
        v = s.b[s.p:s.p + n]; s.p += n; return v
    def u8(s): return s.take(1)[0]
    def u16(s): return struct.unpack("<H", s.take(2))[0]
    def u32(s): return struct.unpack("<I", s.take(4))[0]
    def st(s): return s.take(s.u16())

def parse(data):
    r = R(data)
    ver, count = r.u16(), r.u32()
    out = []
    for i in range(count):
        it = {"id": r.u32()}
        assert it["id"] == i
        it["flags"] = r.u16(); it["action"] = r.u8(); it["material"] = r.u8()
        n = r.st(); it["name"] = bytes(c ^ KEY[(i + j) % 16] for j, c in enumerate(n)).decode("latin1")
        it["texture"] = r.st().decode("latin1"); r.u32()
        it["visual_effect"] = r.u8(); r.u32()
        it["tex_x"] = r.u8(); it["tex_y"] = r.u8(); it["storage"] = r.u8(); r.u8()
        it["collision"] = r.u8(); r.u8(); r.u32()
        it["clothing_type"] = r.u8(); r.u16(); r.u8()
        it["extra_file"] = r.st().decode("latin1"); r.u32()
        it["anim_ms"] = r.u32()
        for _ in range(4 if ver >= 5 else 3): r.st()
        r.take(4); it["seed_color"] = r.u32(); it["seed_overlay_color"] = r.u32(); r.take(4); r.u32()
        if ver >= 7: r.u32(); r.st()
        if ver >= 8: r.st(); r.st(); r.take(8)
        if ver >= 9:
            v9 = struct.unpack("<16I", r.take(64)); it["flags2"] = v9[0]
        if ver >= 10: r.take(8)
        if ver >= 11: r.st()
        if ver >= 12: r.take(13)
        if ver >= 13: r.take(4)
        if ver >= 14: r.take(4)
        if ver >= 15: r.take(25); r.st()
        it["item_renderer"] = r.st().decode("latin1") if ver >= 16 else ""
        if ver >= 17: r.take(4)
        if ver >= 18: r.take(4)
        if ver >= 19: r.take(9)
        if ver >= 21: r.take(2)
        if ver >= 22: r.st()
        if ver >= 23: r.take(4)
        if ver >= 24: r.u8()
        if ver >= 25: r.st(); r.take(4)
        if ver >= 26: r.u8()
        if ver >= 27: r.st()
        out.append(it)
    assert r.p == len(data), (r.p, len(data))
    return ver, out

if __name__ == "__main__":
    path = sys.argv[1]
    data = open(path, "rb").read()
    ver, items = parse(data)
    print(f"version {ver} count {len(items)} sha256 {hashlib.sha256(data).hexdigest().upper()}")
    ids = [int(a) for a in sys.argv[2:]]
    for i in ids:
        it = items[i]
        print({k: (hex(v) if k in ("flags", "flags2") else v) for k, v in it.items()})
