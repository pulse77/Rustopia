import sys
img=open(__import__("os").environ["GT563_IMAGE"],"rb").read()
for s in sys.argv[1:]:
    b=s.encode(); i=img.find(b); n=0
    while i!=-1 and n<20:
        print(s, hex(0x140000000+i)); n+=1
        i=img.find(b,i+1)
