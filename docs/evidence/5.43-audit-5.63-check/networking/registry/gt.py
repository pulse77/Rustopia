import sys, re, numpy as np, capstone, os
IMG=os.path.expandvars(r'%LOCALAPPDATA%/GrowtopiaRewrite/analysis/5.63-runtime/snapshot-20261217T153153340Z/Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin')
B=open(IMG,'rb').read()
BASE=0x140000000
md=capstone.Cs(capstone.CS_ARCH_X86,capstone.CS_MODE_64); md.detail=False
TEXT_END=0x14151e000-BASE
_arrs=None
def arrs():
    global _arrs
    if _arrs is None:
        _arrs=[]
        for r in range(4):
            L=(TEXT_END-r)//4
            a=np.frombuffer(B,dtype='<i4',count=L,offset=r).astype(np.int64)
            tgt=a+np.arange(L,dtype=np.int64)*4+r+4
            _arrs.append(tgt)
    return _arrs
def refs(va):
    """displacement locations d such that d+4+disp == va (k=0) ; instructions may have trailing imm (k up to 4)"""
    t=va-BASE; out=[]
    for r,tgt in enumerate(arrs()):
        for k in range(5):
            idx=np.nonzero(tgt==t-k)[0]
            for j in idx: out.append((BASE+r+4*j, k))
    return sorted(out)
def dis(start,stop):
    o=start-BASE
    return list(md.disasm(B[o:stop-BASE],start))
def pr(start,stop):
    for i in dis(start,stop): print(hex(i.address),i.mnemonic,i.op_str)
def cstr(va,n=200):
    o=va-BASE; e=B.index(b'\0',o,o+n); return B[o:e]
def find(s):
    return [m.start()+BASE for m in re.finditer(re.escape(s),B)]
def calls_to(va):
    """E8 rel32 call sites targeting va"""
    out=[]
    for r,tgt in enumerate(arrs()):
        idx=np.nonzero(tgt==va-BASE)[0]
        for j in idx:
            d=BASE+r+4*j
            if B[d-1-BASE]==0xE8: out.append(d-1)
    return sorted(out)
def jmps_to(va):
    out=[]
    for r,tgt in enumerate(arrs()):
        idx=np.nonzero(tgt==va-BASE)[0]
        for j in idx:
            d=BASE+r+4*j
            if B[d-1-BASE]==0xE9: out.append(d-1)
    return sorted(out)
