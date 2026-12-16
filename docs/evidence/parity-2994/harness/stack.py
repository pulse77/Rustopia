# stack.py out.png top bottom native.png ours.png [...pairs]
import sys
from PIL import Image
out, y0, y1, *f = sys.argv[1:]; y0, y1 = int(y0), int(y1); h = y1 - y0
o = Image.new("RGB", (1024, h * len(f)))
for i, n in enumerate(f): o.paste(Image.open(n).convert("RGB").crop((0, y0, 1024, y1)), (0, i * h))
o.save(out)
