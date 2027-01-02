"""timeline.py DIR ID KIND...: count over the script's time as ms:action:count@mean place; only where there are any."""
import json,sys
D,I=sys.argv[1:3]
for k in sys.argv[3:]:
    t=json.load(open(f'{D}/native-{I}.json')); t=[r for r in t if r[0]>=t[-1][0]-205*1000/60]; z=t[0][0]
    out=[]
    for r in t[::max(1,len(t)//30)]:
        v=r[4].get(k,[])
        if v: out.append(f"{r[0]-z}:{r[1]}:{len(v)}@{sum(a for a,_ in v)//len(v)},{sum(b for _,b in v)//len(v)}")
    print(k,' '.join(out) or 'none')
    try: m=json.load(open(f'{D}/rust-{I}.json'))
    except OSError: m=None
    if m: print('  ours',' '.join('%d:%d@%d,%d'%(u*1000//60,*v[k]) for u,v in m if k in v) or 'none')
