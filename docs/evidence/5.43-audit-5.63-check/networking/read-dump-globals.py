import sys,struct
D=sys.argv[1]; A=sys.argv[2]
img=open(A,'rb').read()
app=struct.unpack_from('<Q',img,0x141b132d0-0x140000000)[0]
client=None
print('App*',hex(app))
f=open(D,'rb'); h=f.read(32)
sig,ver,nstreams,rva=struct.unpack_from('<IIII',h,0)
f.seek(rva); dirs=[struct.unpack('<III',f.read(12)) for _ in range(nstreams)]
ranges=[]
for t,sz,r in dirs:
    if t==9:
        f.seek(r); n,base=struct.unpack('<QQ',f.read(16))
        off=base
        for i in range(n):
            s,l=struct.unpack('<QQ',f.read(16)); ranges.append((s,l,off)); off+=l
def read(addr,n):
    for s,l,o in ranges:
        if s<=addr<s+l: f.seek(o+addr-s); return f.read(n)
    return None
b=read(app+0xf00,4); print('app+0xf00',b and b.hex())
cl=read(app+0xaf0,8)
if cl:
    c=struct.unpack('<Q',cl)[0]; print('client',hex(c))
    for off in (0xa0,0xcc,0xcd,0xf0):
        x=read(c+off,4); print(' client+%x'%off, x and x.hex())
