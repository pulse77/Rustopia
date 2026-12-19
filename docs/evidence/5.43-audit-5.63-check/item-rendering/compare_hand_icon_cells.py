"""Compare an item's cell in its hand sheet and its *_icon sheet (5.63 install).

RTPACK/RTTXTR layout follows client/src/assets.rs. Rows are stored with an
OpenGL lower-left origin, so image row r (top-down) is stored row height-1-r.
Prints sheet sizes and the opaque bounding box of each 32x32 cell. With --png DIR
it also writes the cells (proprietary art: keep DIR outside the repository).
Usage: python -I compare_hand_icon_cells.py <game dir> <sheet.rttex> <cx> <cy> [--png DIR]
"""
import struct, sys, zlib, os

def load(path):
    d = open(path, "rb").read()
    if d[:6] == b"RTPACK":
        packed, unpacked = struct.unpack_from("<II", d, 8)
        d = zlib.decompress(d[32:32 + packed])
    assert d[:6] == b"RTTXTR"
    h, w, fmt, oh, ow = struct.unpack_from("<5i", d, 8)
    alpha = d[28]
    size = struct.unpack_from("<I", d, 108)[0]
    payload = d[124:124 + size]
    ch = 4 if alpha else 3
    assert fmt == 5121 and len(payload) == w * h * ch, (fmt, len(payload))
    def px(x, y):  # top-down image coordinates
        o = ((h - 1 - y) * w + x) * ch
        p = payload[o:o + ch]
        return tuple(p) + ((255,) if ch == 3 else ())
    return w, h, ow, oh, px

def cell(px, cx, cy, size=32):
    return [[px(cx * size + x, cy * size + y) for x in range(size)] for y in range(size)]

def bbox(c):
    pts = [(x, y) for y, row in enumerate(c) for x, p in enumerate(row) if p[3] > 0]
    if not pts:
        return None
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    return (min(xs), min(ys), max(xs), max(ys), len(pts))

def ascii_art(c):
    return "\n".join("".join("#" if p[3] > 128 else ("+" if p[3] > 0 else ".") for p in row) for row in c)

if __name__ == "__main__":
    root, sheet, cx, cy = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
    png = sys.argv[sys.argv.index("--png") + 1] if "--png" in sys.argv else None
    base, ext = os.path.splitext(sheet)
    for name in (sheet, base + "_icon" + ext):
        path = os.path.join(root, "game", name)
        if not os.path.isfile(path):
            print(name, "missing"); continue
        w, h, ow, oh, px = load(path)
        c = cell(px, cx, cy)
        print(f"{name}: texture {w}x{h} original {ow}x{oh}; cell ({cx},{cy}) opaque bbox (x0,y0,x1,y1,n) = {bbox(c)}")
        print(ascii_art(c))
        if png:
            try:
                from PIL import Image
            except ImportError:
                print("PIL unavailable; no PNG"); continue
            img = Image.new("RGBA", (32, 32))
            img.putdata([p for row in c for p in row])
            img.resize((128, 128), Image.NEAREST).save(os.path.join(png, f"{os.path.basename(base)}{'_icon' if name != sheet else ''}_{cx}_{cy}.png"))
