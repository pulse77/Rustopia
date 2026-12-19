import json,re,sys
img=open(sys.argv[1],'rb').read()
ins=json.load(open(sys.argv[2]))['instructions']
def cstr(a):
    o=a-0x140000000; b=img[o:o+90]; e=b.find(b'\0'); b=b[:e]
    return b.decode('latin1') if b and all(32<=c<127 for c in b) else None
for k,i in enumerate(ins):
    t=i['instruction']; m=re.match(r'LEA (\w+),\[(0x14[0-9a-f]{7})\]$',t)
    if not m: continue
    s=cstr(int(m.group(2),16))
    if not s or s.startswith('Error') or s=='``': continue
    nxt=[x['instruction'] for x in ins[k+1:k+5]]
    call=next((x for x in nxt if x.startswith('CALL')),None)
    # find min-field check after
    mn=None
    for x in ins[k+1:k+40]:
        mm=re.match(r'CMP R13,0x([0-9a-f]+)$',x['instruction'])
        if mm: mn=int(mm.group(1),16); break
    print(i['address'],m.group(1),repr(s),call,mn)
