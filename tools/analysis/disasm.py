"""disasm.py ADDRESS LENGTH: 5.63 code without Ghidra, both in hex. PARTICLE_IMAGE is the mapped image."""
import os,struct,sys
B=open(os.environ['PARTICLE_IMAGE'],'rb').read()
from capstone import *
m=Cs(CS_ARCH_X86,CS_MODE_64)
a=int(sys.argv[1],16); n=int(sys.argv[2],16)
for i in m.disasm(B[a-0x140000000:a-0x140000000+n],a):
    s=i.op_str
    import re
    g=re.search(r'rip ([+-]) (0x[0-9a-f]+)',s); e=''
    if g:
        t=i.address+i.size+(1 if g[1]=='+' else -1)*int(g[2],16); e=' ; %x %r %s'%(t,struct.unpack_from('<f',B,t-0x140000000)[0],struct.unpack_from('<i',B,t-0x140000000)[0])
    print('%x %s %s%s'%(i.address,i.mnemonic,s,e))
