import sys
img=open(__import__("os").environ["GT563_IMAGE"],"rb").read()
for s in sys.argv[1:]:
    b=s.encode(); i=img.find(b)
    while i!=-1:
        # print with context
        st=img.rfind(b'\0',0,i)+1; en=img.find(b'\0',i)
        print(s, hex(0x140000000+st), repr(img[st:en][:120]))
        i=img.find(b,i+1)
