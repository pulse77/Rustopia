from PIL import Image
import numpy as np
from pathlib import Path
root=Path(__file__).resolve().parents[1]
ref=Image.open(Path.home()/'AppData/Local/Temp/codex-clipboard-4917dd42-7824-4648-84a3-3902c92c6d04.png').convert('RGB').crop((1,47,1537,1199))
actual=Image.open(root/'title-client/validation/options.png').convert('RGB')
for name,im in [('reference',ref),('render',actual)]:
    a=np.asarray(im);mask=np.all(a>240,axis=2)
    for r in [(0,0,750,150),(0,150,750,220),(0,230,745,345),(0,530,1200,625)]:
        x0,y0,x1,y1=r;y,x=np.where(mask[y0:y1,x0:x1]);print(name,r,[int(x.min()+x0),int(y.min()+y0),int(x.max()+x0+1),int(y.max()+y0+1)])
