"""sheet.py OUT.png OUTDIR t,t,... NAME...: films side by side, the original above ours, at those seconds."""
import sys,numpy as np
from PIL import Image
out,S,ts=sys.argv[1:4]; o=[]
for n in sys.argv[4:]:
    for w in('native','rust'):
        z=np.load(f'{S}/{w}/{n}.npz'); t,im=z['t'],z['im']; r=[]
        for s in map(float,ts.split(',')):
            f=im[np.abs(t-s).argmin()]; r.append(f[40 if w=='native' else 2:][20:300,40:240])
        o.append(np.concatenate(r,1))
i=Image.fromarray(np.concatenate(o)); i.save(out); print(i.size)
