import re
from collections import deque
L=open(r'references\Growtopia_RE_Report\server_assembly.txt',encoding='utf-8',errors='replace').read().splitlines()
start=next(i for i,l in enumerate(L) if l.startswith('000000000051f960 <'))
end=next(i for i in range(start+1,len(L)) if re.match(r'^[0-9a-f]{16} <',L[i]))
F=[]
for l in L[start:end]:
    p=l.split('\t')
    if len(p)>=3 and re.match(r'\s*[0-9a-f]+:',p[0]):
        F.append((int(p[0].strip().rstrip(':'),16),p[2].strip()))
idx={a:i for i,(a,_) in enumerate(F)}; byaddr=dict(F)
notable={0x51e890:'OnHack',0x51e130:'HardBanMe',0x515930:'WarnAndKick',0x518cf0:'TriggerMaxOncePerSecond'}
def tgt(s):
    m=re.match(r'([0-9a-f]+)\s*(?:<|$)',s.strip()); return int(m.group(1),16) if m else None
FLAGWRITE=re.compile(r'^(cmp|test|ucomiss|comiss|add|sub|xor|and|or|inc|dec|shl|shr|sar|imul|neg|mul|div|idiv|bt|bts|btr|btc)\b')
def analyze(reason):
    stack=[(0x51f994,reason,None)]
    seen=set(); calls={}; edges={}
    while stack:
        a,known,pending=stack.pop()
        if a not in byaddr: continue
        key=(a,known,pending)
        if key in seen: continue
        seen.add(key)
        ins=byaddr[a]; parts=ins.split(None,1); op=parts[0]; arg=parts[1] if len(parts)>1 else ''
        newpending=pending; newknown=known
        if op=='mov' and arg.startswith('eax,DWORD PTR [rbp+0x14]'): newknown=reason
        if op=='cmp' and re.match(r'eax,0x[0-9a-f]+',arg):
            newpending=int(arg.split(',')[1],16)
        elif FLAGWRITE.search(op): newpending=None
        fall=[F[idx[a]+1][0]] if idx[a]+1<len(F) else []
        if op.startswith('call'):
            ct=tgt(arg.split(',')[0])
            if ct in notable: calls.setdefault(notable[ct],[]).append(a)
            for s in fall: stack.append((s,None,None))
            continue
        if op.startswith('ret'): continue
        if op.startswith('jmp'):
            t=tgt(arg.split(',')[0])
            if t in byaddr: stack.append((t,newknown,newpending))
            continue
        if op.startswith('j'):
            t=tgt(arg.split(',')[0]); take=None
            if newknown is not None and newpending is not None:
                imm=newpending; eq=newknown==imm
                if op=='je': take=eq
                elif op=='jne': take=not eq
                elif op=='jbe': take=(newknown&0xffffffff)<=imm
                elif op=='ja': take=(newknown&0xffffffff)>imm
                elif op=='jl': take=newknown<imm
                elif op=='jle': take=newknown<=imm
                elif op=='jg': take=newknown>imm
                elif op=='jge': take=newknown>=imm
                elif op=='jb': take=(newknown&0xffffffff)<imm
                elif op=='jae': take=(newknown&0xffffffff)>=imm
            if take is True:
                if t in byaddr: stack.append((t,newknown,newpending))
            elif take is False:
                for s in fall: stack.append((s,newknown,newpending))
            else:
                if t in byaddr: stack.append((t,newknown,newpending))
                for s in fall: stack.append((s,newknown,newpending))
            continue
        for s in fall: stack.append((s,newknown,newpending))
    return calls
for r in range(0,0x1d):
    c=analyze(r)
    print(f"reason {r:2d} (0x{r:02x}): " + ', '.join(f"{n}@0x{min(v):x}" + (f"x{len(v)}" if len(v)>1 else '') for n,v in sorted(c.items())))
