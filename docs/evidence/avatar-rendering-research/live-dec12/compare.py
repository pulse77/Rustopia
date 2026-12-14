from pathlib import Path
from PIL import Image
import numpy as np
import sys
def image(path):
    with Image.open(path) as im:
        assert im.size == (1024,768)
        return np.asarray(im.convert('RGB'), dtype=np.int16)
native = image(sys.argv[1])
for path in sys.argv[2:]:
    diff = np.abs(native-image(path))
    print(Path(path).name)
    for label,area in [('full',diff),('sky',diff[215:400,:918]),('terrain',diff[486:670]),('avatar',diff[435:486,480:538]),('hud',diff[:330,938:]),('bar',diff[678:,340:684])]:
        print(label, round(area.mean(),3), round(100*(area==0).all(2).mean(),2))
