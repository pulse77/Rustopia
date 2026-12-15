import json,sys
d=json.load(open(f"traces/{sys.argv[1]}.json")); a,b=int(sys.argv[2]),int(sys.argv[3])
for i,r in enumerate(d["rows"][a:b],a):
    s=r["a"]; print(i,r["t"],r["i"],"x%.3f y%.3f v(%.2f,%.2f) r(%.3f,%.3f)"%(s["x"],s["y"],s["vx"],s["vy"],s["rx"],s["ry"]),"g%d p%d h%d w%d e%d l%d f%x s%x/%x gear%d j%d"%tuple(s[k] for k in "ground pend held wet extra ledge flags s0 s1 gear jumps".split()), s["grav"],s["acc"],s["cap"],s["swim"])
