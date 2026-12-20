import sys
img=open(sys.argv[1],'rb').read()
N=0x1500000
T={int(t,16)-0x140000000:t for t in sys.argv[2:]}
out={t:[] for t in sys.argv[2:]}
for k in range(4):
    mv=memoryview(img[k:k+((N-k)//4)*4]).cast('i')
    p=k+4
    for v in mv:
        x=p+v
        if x in T: out[T[x]].append(hex(0x140000000+p-4))
        p+=4
for t,l in out.items(): print(t,sorted(l)[:20])
