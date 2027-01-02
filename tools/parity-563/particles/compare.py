"""compare.py NATIVE.json OURS.json [ID...]: outfits whose counts or places differ. With ids, everything of those."""
import json,sys
n=json.load(open(sys.argv[1])); r=json.load(open(sys.argv[2]))
only=set(sys.argv[3:]); rows=[]
for k,v in r.items():
    for p in [p for p in v if p.startswith('own ')]:
        q=next((t+p[4:] for t in ('v2 ','old ') if t+p[4:] in n.get(k,{})),'old '+p[4:]); a=v.pop(p); b=v.get(q)
        v[q]=a if not b else [a[0]+b[0]]+[(a[0]*a[i]+b[0]*b[i])/max(a[0]+b[0],.01)//1 for i in (1,2)]
for k in n:
    if k not in r or only and k not in only: continue
    for p in sorted(set(n[k])|set(r[k])):
        a=n[k].get(p,[0,0,0]); b=r[k].get(p,[0,0,0]); m=max(a[0],b[0])
        if m<.25 or p=='v2 1675': continue
        if not only and any(v[0]>.2 and v[1]>60 for v in (a,b)) : continue   # left behind by the outfit before
        ratio=max(a[0],b[0])/max(min(a[0],b[0]),.01); far=max(abs(a[1]-b[1]),abs(a[2]-b[2])) if min(a[0],b[0])>.3 else 0
        if only or ratio>1.3 or far>14: rows.append((k,p,a,b))
print(len([k for k in n if k in r]),'compared'); last=None
for k,p,a,b in rows:
    print(f"{k if k!=last else '':>6} {p:9} native {a}  ours {b}"); last=k
