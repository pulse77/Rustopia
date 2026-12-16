import json
d=json.load(open("wx-cam.json")); za=2.0; nxt=2.0
Z={2:2.0,3:1.90198,5:1.808764,6:1.7201166,8:1.6358138}
for k,v in d.items():
    z=Z.get(int(k),1.61051)
    print(f"## {k} zoomA={z} originA={1610-512/z:.2f} originB={2210-512/z:.2f} zoomC={v['zoom']:.4f} originC={2210-512/v['zoom']:.2f}")
    seen={}
    for p in "ABC":
        cnt={}
        for r in v[p]:
            n=r[1].split()[0]; c=cnt.get(n,0); cnt[n]=c+1
            if c==0: seen.setdefault((r[0],n),{})[p]=r[2]
    for key,q in seen.items():
        if any(t in key[1] for t in("cloud.rttex","stars","particles","Balloon","w_heart","shamrock","haze","fern")): continue
        print("  ",key[0],key[1]," | ".join(f"{q[p][0]:.1f},{q[p][1]:.1f} {q[p][2]-q[p][0]:.0f}x{q[p][3]-q[p][1]:.0f}" for p in "ABC" if p in q))
