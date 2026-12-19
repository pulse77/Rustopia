import sys
img=open(sys.argv[1],'rb').read();B=0x140000000
def fstart(a):
    o=a-B
    while o>0 and not (img[o-1]==0xcc and img[o]!=0xcc): o-=1
    return o+B
for a in sys.argv[2:]: print(a,hex(fstart(int(a,16))))
