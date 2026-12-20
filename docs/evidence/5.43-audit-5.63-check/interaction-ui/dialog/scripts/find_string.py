import sys
img=open(sys.argv[1],'rb').read()
for s in sys.argv[2:]:
    b=s.encode()
    i=img.find(b); r=[]
    while i!=-1 and len(r)<8:
        r.append(hex(0x140000000+i)); i=img.find(b,i+1)
    print(repr(s),r)
