from pathlib import Path
import gzip
import numpy as np
from PIL import Image

root = Path(__file__).resolve().parents[4] / "title-client"
def rgb(p):
    with Image.open(p) as im:
        return np.asarray(im.convert("RGB"), dtype=np.int16)

for suffix, name in [("", "normal"), ("zoom", "zoom")]:
    folder = root / "validation" / ("hud22212" + suffix)
    native = rgb(folder / "native.png")
    for source in [folder / "before.png", root / "target" / f"hud-{name}.png"]:
        delta = abs(native - rgb(source))
        border = delta[:154, :934]
        mask = np.ones(border.shape[:2], bool)
        mask[10:-10, 10:-10] = False
        print(name, source.name, "mean absolute RGB error")
        for region, pixels in [("console", border), ("border", border[mask]),
                               ("bar", delta[668:,342:682]), ("buttons", delta[:265,938:])]:
            print(region, round(pixels.mean(), 3))
