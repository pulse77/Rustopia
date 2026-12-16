# sheet.py out.png id...   native left, ours right, 2 pairs per row
import sys
from pathlib import Path
from PIL import Image, ImageDraw
here = Path(__file__).resolve().parent; ids = sys.argv[2:]; W, H = 480, 280
o = Image.new("RGB", (W * 4, H * ((len(ids) + 1) // 2)))
for n, i in enumerate(ids):
    for k, f in enumerate((here / f"weather/native-{i}.png", here.parents[1] / f"target/parity-scene{i}.png")):
        x, y = (n % 2 * 2 + k) * W, n // 2 * H
        if f.exists(): o.paste(Image.open(f).convert("RGB").crop((0, 0, 1024, 597)).resize((W - 4, H - 4)), (x, y))
        ImageDraw.Draw(o).text((x + 6, y + 4), f"{i} {'native' if k == 0 else 'ours'}", fill=(255, 0, 0))
o.save(sys.argv[1])
