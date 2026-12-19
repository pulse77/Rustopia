# SPDX-License-Identifier: MIT
# Find RIP-relative disp32 operands that point at target addresses in the flat-mapped
# 5.63 runtime analysis image (file offset == RVA, image base 0x140000000).
# Usage: python -I ripref563.py <analysis.bin> name=0x1415f9830 [...]
# A hit is the address of the disp32 field; the instruction starts a few bytes before it.
import sys
import numpy as np

BASE = 0x140000000
CODE = {".text": (0x1000, 0x1000 + 22135296), ".xps0": (0x1E16000, 0x1E16000 + 7158272)}

data = np.fromfile(sys.argv[1], dtype=np.uint8)
targets = {int(v, 16) - BASE: k for k, v in (a.split("=") for a in sys.argv[2:])}
want = np.array(sorted(targets), dtype=np.int64)
for name, (start, end) in CODE.items():
    seg = data[start:end + 3].astype(np.int64)
    disp = seg[:-3] | (seg[1:-2] << 8) | (seg[2:-1] << 16) | (seg[3:] << 24)
    disp = np.where(disp >= 1 << 31, disp - (1 << 32), disp)
    rva = np.arange(start, start + disp.size, dtype=np.int64)
    dest = rva + 4 + disp
    hit = np.isin(dest, want)
    for at, to in zip(rva[hit], dest[hit]):
        print(f"{name} {targets[int(to)]} disp@{BASE + int(at):#x} -> {BASE + int(to):#x}")
