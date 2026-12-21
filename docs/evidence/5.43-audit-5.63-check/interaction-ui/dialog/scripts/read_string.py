import sys
img=open(sys.argv[1],'rb').read()
for a in sys.argv[2:]:
    o=int(a,16)-0x140000000; b=img[o:o+80]; print(a,repr(b[:b.find(b'\0')]))
