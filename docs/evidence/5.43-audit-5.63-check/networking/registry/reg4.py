import sys,struct,re
sys.path.insert(0,'.')
from gt import *
exec(open('reg3.py').read().split('TARGET=')[0])
GF=[0x14054de10,0x140ce9e30,0x14050a430,0x14054de00]
sites=[]
for g in GF: sites+=calls_to(g)
funcs={}
for s in sites: funcs.setdefault(containing(s),[]).append(s)
for (fe,fs),cs in sorted(funcs.items()):
    ins=dis(fe,max(fe+fs,max(cs)+0x60)); idx={i.address:k for k,i in enumerate(ins)}
    prev=0
    for c in sorted(cs):
        if c not in idx: print(hex(fe),hex(c),'unaligned');continue
        k=idx[c]; win=ins[max(prev,k-60):k]; prev=k+1
        nm=None
        for j in range(len(win)-1,-1,-1):
            i=win[j]
            if i.mnemonic=='call' and i.op_str=='0x140071360':
                for qq in range(j-1,max(j-4,-1),-1):
                    w=win[qq]
                    if w.mnemonic=='lea' and w.op_str.startswith('rdx'):
                        v=ripval(w)
                        if v: nm=cstr(v).decode('latin1')
                        break
                break
        if nm is None: nm=name_in(win)
        h=None
        for j in range(k+1,min(k+14,len(ins))):
            i=ins[j]
            if i.mnemonic=='call' and int(i.op_str,16) in GF if i.op_str.startswith('0x') else False: break
            if i.mnemonic=='lea':
                v=ripval(i)
                if v and 0x140001000<=v<0x14151e000: h=v;break
        print(hex(fe),hex(c),repr(nm),hex(h) if h else None)
