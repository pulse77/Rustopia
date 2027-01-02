"""vtable.py VTABLE SLOT...: the functions in those slots of a 5.63 vtable, all in hex. PARTICLE_IMAGE is the mapped image."""
import os,sys,struct
f=open(os.environ['PARTICLE_IMAGE'],'rb')
v=int(sys.argv[1],16)
for s in sys.argv[2:]:
    f.seek(v+int(s,16)-0x140000000); print(s,hex(struct.unpack('<Q',f.read(8))[0]))
