import sys,struct
img=open(sys.argv[1],'rb').read(); B=0x140000000
T=[int(t,16) for t in sys.argv[2:]]
N=min(len(img),0x1300000)
for i in range(N-5):
    if img[i] in (0xe8,0xe9):
        t=B+i+5+struct.unpack_from('<i',img,i+1)[0]
        if t in T: print(hex(t),hex(B+i),hex(img[i]))
