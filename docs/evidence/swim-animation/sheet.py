"""sheet.py <frames dir> <out.png>: native frames above, our frames for the same poses below."""
import sys
from PIL import Image
d, out = sys.argv[1:3]
n = 6; o = Image.new("RGB", (n * 288, 576))
for i in range(n):
    for row, name in enumerate((f"{d}/{i}.png", f"{d}/ours{i}.png")):
        o.paste(Image.open(name).convert("RGB").crop((464, 492, 560, 588)).resize((288, 288), 0), (i * 288, row * 288))
o.save(out)
