import sys,re,struct
img=open(sys.argv[1],'rb').read();B=0x140000000
for line in open(sys.argv[2]):
    m=re.search(r'; (0x14[0-9a-f]+)',line)
    if m and ('ss ' in line or 'sd ' in line or 'xmm' in line):
        a=int(m.group(1),16)-B
        f=struct.unpack_from('<f',img,a)[0]; d=struct.unpack_from('<d',img,a)[0]
        print(line.rstrip(),' f=',f,' d=',d)
    elif 'call' in line or "'" in line: print(line.rstrip())
