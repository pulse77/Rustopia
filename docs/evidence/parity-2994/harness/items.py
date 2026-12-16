import h, json, struct
s=h.session(); _,n=s.target(); app=n.pointer(n.base+0x40a730)
a,b=n.pointer(app+0xb28),n.pointer(app+0xb30); N=(b-a)//0x378; raw=b"".join(n.read(a+i*0x378,0x378) for i in range(N))
def text(rec,o):
    size,cap=struct.unpack_from("<QQ",rec,o+16)
    if size>80 or cap<size: return None
    return (rec[o:o+size] if cap<16 else n.read(struct.unpack_from("<Q",rec,o)[0],size)).decode("latin1")
rec=raw[0x378*2:0x378*3]
no=next(o for o in range(0,0x340,8) if text(rec,o)=="Dirt")
to=next(o for o in range(no+0x20,0x340,8) if (text(rec,o) or "").endswith(".rttex"))
out={}
for i in range(N):
    r=raw[i*0x378:(i+1)*0x378]; out[i]=dict(name=text(r,no),file=text(r,to),action=struct.unpack_from("<i",r,4)[0],tex=struct.unpack_from("<i",r,0x64)[0],ax=r[0x60],ay=r[0x61],ms=struct.unpack_from("<i",r,0x10c)[0],kind58=struct.unpack_from("<i",r,0x58)[0],col=struct.unpack_from("<i",r,0x6c)[0])
json.dump(out,open("native-items.json","w"))
print(N,hex(no),out[2],out[162])
for act in (29,128,60): print(act,[(i,v["name"],v["col"]) for i,v in out.items() if v["action"]==act][:30])
for i in (0x15e2,0x13f4,0x1514,0x1f10,0x1a5c,4992,162,6): print(i,out[i])
for k in (0x40b7e8,0x40b7d8,0x40b8c8,0x40b808): v=n.unpack(n.base+k,"4f"); print(hex(k),v[0]-v[3]*.5)
