"""count.py native|rust OUTDIR JOBS [EXE]: counts the live particles of every outfit.

Writes OUTDIR/native.json or rust.json: per outfit and kind the average number and the mean place beside the
avatar, and OUTDIR/native-ID.json or rust-ID.json: the same over time. Outfits already in the file are skipped.
Kinds are "v2 N" (ParticleV2) and "old N" (the numbered ones). The original is only read, never patched."""
import sys,time,json,re
from pathlib import Path
R=Path.cwd()
for p in ('tools/parity-563','tools/parity-563/scenarios','tools/automation-563','tools/automation'): sys.path.insert(0,str(R/p))
import drivers,parity563
who,folder,jobs,exe=sys.argv[1],Path(sys.argv[2]),sys.argv[3],(sys.argv+[''])[4]
folder.mkdir(parents=True,exist_ok=True); out=folder/(who+'.json')
jobs=json.load(open(jobs))
res=json.loads(out.read_text()) if out.exists() else {}
jobs=[j for j in jobs if j[0] not in res]
c=parity563.Control('127.0.0.1',17247); d=drivers.Native('127.0.0.1',17246) if who=='native' else drivers.Rust('127.0.0.1',17246)
d.world='PARITYTL'+who[0].upper()
if who!='native': d.exe=Path(exe)
c('world '+d.world,'clear')
try:
    d.launch(); d.enter_world(d.world); time.sleep(2); sc=None
    if who=='native':
        src=open('tools/automation-563/play.js').read(); i=src.index('function avatar()'); fn=src[src.index('const gameLogic'):src.index('\n}',i)+2]
        ag=open('tools/automation-563/agent.js').read().split('\n')
        head='\n'.join(l for l in ag if re.match(r"(const|function) (at|base|P|APP_GLOBAL)\b",l))
        js=head+'\nconst app = () => at(APP_GLOBAL).readPointer();\n'+fn+'''
let on=false,n=0,sum={},stride=0,bad='',tl=[],T0=0;
function look(){ if(!on)return; const a=avatar(); if(!a)return; const r=a.add(0x368); const X=r.add(0x2518).readFloat(),Y=r.add(0x251c).readFloat();
 const w=gameLogic().add(0x118).readPointer(); if(w.isNull())return; const ps=w.add(0x1a8); const o=ps.add(0x80).readPointer(),v=ps.add(0x90).readPointer();
 if(!stride){const vt=v.readPointer(); for(stride=0x300;!v.add(stride).readPointer().equals(vt);stride+=8);}
 const row=[Date.now()-T0,r.add(0x2620).readU8(),+X.toFixed(1),+Y.toFixed(1),{}]; tl.push(row);
 n++; const A=new DataView(o.readByteArray(512*0x70)),B=new DataView(v.readByteArray(512*stride));
 const add=(k,x,y)=>{const q=row[4][k]||(row[4][k]=[]); q.push([Math.round(x-X),Math.round(y-Y)]); const s=sum[k]||(sum[k]=[0,0,0]); s[0]++; s[1]+=x-X; s[2]+=y-Y;};
 for(let i=0;i<512;i++){let b=i*0x70,k=A.getInt32(b+8,true); if(k)add('old '+k,A.getFloat32(b+12,true),A.getFloat32(b+16,true));
  b=i*stride; k=B.getInt32(b+0x290,true); if(k)add('v2 '+k,B.getFloat32(b+0x1bc,true),B.getFloat32(b+0x1c0,true));}}
setInterval(()=>{try{look();}catch(e){bad=''+e;}},12);
rpc.exports.begin=()=>{n=0;sum={};tl=[];T0=Date.now();on=true;}; rpc.exports.take=()=>{on=false; return {n,sum,bad,stride,tl};};'''
        sc=d.game.state['session'].create_script(js); sc.load()
    for name,scene,wear,pos,inputs,updates,*_ in jobs:
        try: c('world '+d.world,'clear',*scene,'wear '+' '.join(map(str,wear)),'pos %d %d'%tuple(pos))
        except RuntimeError as e: print('skip',name,e); continue
        time.sleep(.9)
        if sc: sc.exports_sync.begin()
        d.script(inputs,updates); r=drivers.wait(lambda:(r:=d.result()).get('done') and r,20,'script')
        t=sc.exports_sync.take() if sc else {'n':updates,'sum':r.get('particles')}
        if t.get('bad'): print(name,t['bad'])
        res[name]={k:[round(v[0]/t['n'],2),round(v[1]/v[0]),round(v[2]/v[0])] for k,v in t['sum'].items()}
        out.write_text(json.dumps(res))
        (folder/f'{who}-{name}.json').write_text(json.dumps(t.get('tl') if sc else r.get('moments')))
finally:
    try: d.close()
    except Exception as e: print('stop',e)
