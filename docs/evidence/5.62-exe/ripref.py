# SPDX-License-Identifier: MIT
# Find RIP-relative references to target addresses in the 5.62 analysis image.
# Usage: python ripref.py <analysis.bin> name=0x141d694e0 [...]
import sys
path=sys.argv[1]; data=open(path,'rb').read()
secs={'.text':(0x1000,0x1c853ff),'.xps0':(0x26f3000,0x2e75dff),'.xps2':(0x2e77000,0x4527dff)}
targets={int(v,16)-0x140000000:k for k,v in [a.split('=') for a in sys.argv[2:]]}
lo=min(targets); hi=max(targets)
fb=int.from_bytes
for name,(s,e) in secs.items():
    hits={}
    for i in range(s,e-3):
        d=fb(data[i:i+4],'little',signed=True)
        t=i+4+d
        if lo<=t<=hi and t in targets:
            hits.setdefault(targets[t],[]).append(hex(0x140000000+i))
    print(name,{k:(len(v),v[:5]) for k,v in hits.items()},flush=True)
