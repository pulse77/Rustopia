import sys
B=open(sys.argv[1],'rb').read()
h=0x55555555
for c in B: h=(((h<<5)|(h>>27))+c)&0xffffffff
print('fz',len(B),'zf',h-2**32 if h>=2**31 else h)
