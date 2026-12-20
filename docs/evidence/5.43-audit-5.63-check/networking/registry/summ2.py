import sys;sys.path.insert(0,'.')
from summ import *
def body(h,maxn=3000):
    out=[];a=h
    ins=dis(h,h+0x3000)
    for k,i in enumerate(ins):
        if i.mnemonic=='int3' and out and out[-1].mnemonic in('ret','jmp'): break
        out.append(i)
        if len(out)>maxn: break
    return out
rows=[l.rstrip('\n').split('\t') for l in open('table563.tsv')]
for nm,reg,site,h in rows:
    if h=='None': print(f'{nm}\t{reg}\tNOHANDLER');continue
    b=body(int(h,16))
    calls=[];strs=[]
    for i in b:
        if i.mnemonic in('call','jmp') and i.op_str.startswith('0x'):
            t=int(i.op_str,16)
            if not(int(h,16)<=t<b[-1].address+8): calls.append(NAMES.get(t,hex(t)))
        v=rv(i)
        if v:
            s=pstr(v)
            if s: strs.append(s)
    kind='EMPTY' if len(b)==1 and b[0].mnemonic=='ret' else f'n={len(b)}'
    print(f'{nm}\t{reg.split()[0]}\t{h}\t{kind}\tcalls={",".join(dict.fromkeys(calls))[:300]}\tstrs={" | ".join(dict.fromkeys(strs))[:300]}')
