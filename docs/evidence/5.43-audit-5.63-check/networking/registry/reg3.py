import sys,struct,re
sys.path.insert(0,'.')
from gt import *
exec(open('reg.py').read().split('GF={')[0])
def ripval(i):
    m=re.search(r'\[rip ([+-]) (0x[0-9a-f]+)\]',i.op_str)
    if m: return i.address+i.size+int(m.group(2),16)*(1 if m.group(1)=='+' else -1)
def rdata(v): return 0x14151e000<=v<0x141a5c000
def q(v): return struct.unpack_from('<Q',B,v-BASE)[0]
def name_in(win):
    n=None;loads=[];regval={};by={}
    for i in win:
        v=ripval(i)
        if v is not None and rdata(v) and i.mnemonic!='lea':
            if i.mnemonic in('movdqa','movdqu'):
                a,b=struct.unpack_from('<QQ',B,v-BASE)
                if a<=b<256 and b%16==15:
                    if a>0: n=a
                    continue
            loads.append(v)
        if i.mnemonic=='movabs':
            r,vv=i.op_str.split(', '); regval[r]=int(vv,16)
        m=re.match(r'^(byte|word|dword|qword) ptr \[(r\w+) \+ (0x[0-9a-f]+)\], (\w+)$',i.op_str) if i.mnemonic=='mov' else None
        if m and m.group(4) in regval: by[int(m.group(3),16)]=regval[m.group(4)].to_bytes(8,'little')
    if n and loads:
        A=min(loads); return B[A-BASE:A-BASE+n].decode('latin1')
    if n and by:
        o=min(by); s=b''.join(by[k] for k in sorted(by)); return s[:n].decode('latin1')
    return None
TARGET=int(sys.argv[1],16) if len(sys.argv)>1 else 0x140b36ba0
sites=calls_to(TARGET)
funcs={}
for s in sites: funcs.setdefault(containing(s),[]).append(s)
for (fe,fs),cs in sorted(funcs.items()):
    ins=dis(fe,max(fe+fs,max(cs)+0x40)); idx={i.address:k for k,i in enumerate(ins)}
    prev=0
    for c in sorted(cs):
        if c not in idx: print(hex(fe),hex(c),'unaligned');continue
        k=idx[c]; win=ins[max(prev,k-60):k]; prev=k+1
        nm=name_in(win)
        vt=None
        for i in win:
            v=ripval(i)
            if i.mnemonic=='lea' and v and rdata(v) and 0x140001000<=q(v)<0x14151e000: vt=v
        print(hex(fe),hex(c),nm, 'vt='+hex(vt) if vt else '', 'docall='+hex(q(vt+16)) if vt else '')
