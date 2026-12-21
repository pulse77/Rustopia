import sys,re
from capstone import *
img=open(sys.argv[1],'rb').read()
B=0x140000000
def cstr(a):
    o=a-B
    if not (0<=o<len(img)): return None
    b=img[o:o+90]; e=b.find(b'\0'); b=b[:e]
    return b.decode('latin1') if len(b)>=2 and all(32<=c<127 for c in b) else None
def fstart(a):
    o=a-B
    while o>0 and not (img[o-1]==0xcc and img[o]!=0xcc): o-=1
    return o+B
md=Cs(CS_ARCH_X86,CS_MODE_64); md.detail=False
a=int(sys.argv[2],16)
start=fstart(a) if sys.argv[3]=='f' else a
n=int(sys.argv[4],16)
print('start',hex(start))
for ins in md.disasm(img[start-B:start-B+n],start):
    s=ins.op_str; ann=''
    m=re.search(r'\[rip ([+-]) (0x[0-9a-f]+)\]',s)
    if m:
        t=ins.address+ins.size+(int(m.group(2),16)*(1 if m.group(1)=='+' else -1))
        st=cstr(t); ann=' ; '+hex(t)+(' '+repr(st) if st else '')
    print(hex(ins.address),ins.mnemonic,s+ann)
