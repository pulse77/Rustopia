import sys
B=open(sys.argv[1],'rb').read()
base=0x140000000
n=0x15e0000
T={}
for a_ in sys.argv[2:]:
    t=int(a_,16)-base
    for k in range(5): T.setdefault(t-4-k,[]).append((a_,k))
for r in range(4):
    L=(n-r)//4
    arr=memoryview(B[r:r+4*L]).cast('i')
    for j,x in enumerate(arr):
        s=x+4*j+r
        if s in T:
            for a_,k in T[s]: print(a_,'k',k,'disp@',hex(base+r+4*j))
