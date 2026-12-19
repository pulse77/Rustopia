import sys,struct
B=open(sys.argv[1],'rb').read()
for off,ln in [(526,177),(14911,132),(144160,131),(182308,131)]:
    p=B[off:off+ln]; ext=struct.unpack_from('<I',p,4+0x34)[0]; d=p[60:60+ext]; n=d[0]; i=1; out={}
    delay=struct.unpack_from('<i',p,4+0x14)[0]
    for _ in range(n):
        idx,ty=d[i],d[i+1]; i+=2
        if ty==2: L=struct.unpack_from('<I',d,i)[0]; v=('str',L); i+=4+L
        elif ty in (5,9): v=struct.unpack_from('<i',d,i)[0]; i+=4
        elif ty==1: v=struct.unpack_from('<f',d,i)[0]; i+=4
        else: v='?'; break
        out[idx]=(ty,v)
    # print only slot 5 (lmode) and types; hide tokens/addresses
    print('types',{k:out[k][0] for k in out},'slot5 lmode =',out.get(5))
