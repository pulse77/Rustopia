import h
s=h.session(); _,n=s.target()
for a in (0x40b7b8,0x40b7c8,0x40b818,0x40b828,0x40b888,0x40b898,0x40b8a8,0x40b8b8,0x40b8d8):
    v=n.unpack(n.base+a,"4f"); print(hex(a),"value",v[0]-v[3]*0.5,"key",v[3])
