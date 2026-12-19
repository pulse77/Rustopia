import sys,struct
img=open(sys.argv[1],'rb').read();B=0x140000000
T={int(t,16)-B:t for t in sys.argv[2:]}
out={t:[] for t in sys.argv[2:]}
for o in range(0,0x1500000-5):
    if img[o]==0xE8 or img[o]==0xE9:
        d=struct.unpack_from('<i',img,o+1)[0]
        x=o+5+d
        if x in T: out[T[x]].append(hex(B+o))
for t,l in out.items(): print(t,l[:20])
