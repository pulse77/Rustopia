import sys,struct
B=open(sys.argv[1],'rb').read()
def hs(b):
    h=0x55555555
    for c in b: h=(((h<<5)|(h>>27))+c)&0xffffffff
    return h
for off,ln in [(2146,5686),(16477,5686),(145716,5685),(183864,5685)]:
    p=B[off:off+ln]
    mt=struct.unpack_from('<I',p,0)[0]; t=p[4]; ext=struct.unpack_from('<I',p,4+0x34)[0]
    d=p[4+56:4+56+ext]; n=d[0]; i=1; vals={}
    for _ in range(n):
        idx,ty=d[i],d[i+1]; i+=2
        if ty==2: L=struct.unpack_from('<I',d,i)[0]; v=d[i+4:i+4+L]; i+=4+L
        elif ty in (5,9): v=struct.unpack_from('<I',d,i)[0]; i+=4
        elif ty==1: v=struct.unpack_from('<f',d,i)[0]; i+=4
        elif ty==3: i+=8; v='vec2'
        elif ty==4: i+=12; v='vec3'
        else: v='?'; break
        vals[idx]=(ty,v)
    print('msgtype',mt,'tank',t,'count',n,'types',{k:vals[k][0] for k in vals})
    ty,s=vals[4]
    names=s.split(b' ')
    tot=0
    for nm in names:
        if not nm: break
        tot=(tot+hs(nm))&0xffffffff
    print(' slot4 len',len(s),'tokens',len(names),'sum',tot, tot-2**32 if tot>=2**31 else tot)
    print(' slot4 text:',s[:400])
