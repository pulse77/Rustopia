"""Compare supplied reference captures with independently rendered title frames."""
from pathlib import Path
from PIL import Image
import numpy as np
root = Path(__file__).resolve().parents[1]
references = {
    'title': ('739c1433-2bfd-4fe3-8d30-66e2455327fc', [(500,625,1040,740),(1300,1060,1536,1152)]),
    'online': ('59f535e1-5238-4ec2-b8cb-573dc1d8d764', [(60,120,740,230),(65,500,1450,620)]),
    'options': ('4917dd42-7824-4648-84a3-3902c92c6d04', [(10,0,660,140),(10,140,740,210)])
}
out = root/'title-client'/'validation'
for name, (key, regions) in references.items():
    ref = Image.open(Path.home()/'AppData'/'Local'/'Temp'/('codex-clipboard-'+key+'.png')).convert('RGB').crop((1,47,1537,1199))
    actual = Image.open(out/(name+'.png')).convert('RGB')
    a,b = np.asarray(ref),np.asarray(actual)
    print(name, 'shape', a.shape,b.shape)
    for region in regions:
        x0,y0,x1,y1=region
        def bounds(im):
            pixels=im[y0:y1,x0:x1];ys,xs=np.where(np.all(pixels>240,axis=2))
            return [int(xs.min()+x0),int(ys.min()+y0),int(xs.max()+x0+1),int(ys.max()+y0+1)] if len(xs) else []
        print('white-text bounds reference/render',bounds(a),bounds(b))
    if name != 'title':
        # Empty upper-right area tests decoded backdrop, orientation and original-size crop.
        roi=(slice(0,85),slice(1330,1480))
        print('backdrop mean absolute channel error',float(np.abs(a[roi].astype(float)-b[roi]).mean()))
    combined = Image.new('RGB',(3072,1152));combined.paste(ref,(0,0));combined.paste(actual,(1536,0));combined.save(out/(name+'-comparison.png'))
