"""Records finger paths against the native 2.994 touch controls, for a running
`parity.py -i touch-controls up` instance. One attach per run: logs button keys
(254c28), tile requests (1a9668) and zoom. native-touch.json was packed from
these runs and from variants that changed only the list of cases."""
import sys,time,json
from pathlib import Path
R=Path(__file__).resolve().parents[3].as_posix()  # run from a checkout that holds the game files
sys.path[:0]=[R+"/.claude/skills/native-parity/scripts",R+"/tools/automation"]
import parity,frida,win32process
s=parity.Instance("touch-controls").session(); h,_=s.target(); tid,pid=win32process.GetWindowThreadProcessId(h)
js=(Path(R)/"tools/automation/game.js").read_text(encoding="utf8")+"""
;const raw=(rva,ret,a)=>new NativeFunction(at(rva),ret,a,{exceptions:'propagate'});
const PM=new NativeFunction(Process.getModuleByName('user32.dll').getExportByName('PostMessageA'),'int',['pointer','uint','uint64','uint64']);
let log=[],frame=0,jobs=[];
const own=t=>t===%d;
Interceptor.attach(at(0x254c28),{onEnter(a){log.push([frame,'key',a[1].toInt32()-500000,a[2].toInt32()&255]);}});
Interceptor.attach(at(0x1a9668),{onEnter(a){log.push([frame,'tile',a[1].add(10).readU8(),a[1].add(11).readU8(),a[2].toInt32()]);}});
Interceptor.attach(Process.getModuleByName('gdi32.dll').getExportByName('SwapBuffers'),{onEnter(){if(!own(this.threadId))return;frame++;if(jobs.length){const j=jobs.shift();try{j();}catch(e){log.push([frame,'err',String(e)]);}}}});
function run(f){return new Promise((ok,no)=>jobs.push(()=>{try{ok(f());}catch(e){no(e);}}));}
rpc.exports.on=function(add){return run(()=>{const rows=tree();for(const [k,v] of [['touch',1],['addJump',add]]){const q=raw(0xa4594,P,[P,P])(app(),str(k));q.writeU32(5);q.add(16).writeU32(v);}
 if(!rows.some(r=>r.name==='TouchControlsBG'))raw(0x1fb5c8,'void',[P])(one(rows,'GameMenu').p);else raw(0x1fc91c,'void',[])();return 1;});};
rpc.exports.dump3=function(names){return run(()=>tree().filter(r=>names.includes(r.name)).map(r=>{const db=r.p.add(0x88),o={name:r.name};for(const k of ['pos2d','size2d','alignment','alpha','visible','touchPadding']){const v=variable(db,k);o[k]=v.isNull()?null:v.readU32()===8?[0,4,8,12].map(i=>v.add(16+i).readFloat()):property(db,k);}return o;}));};
rpc.exports.path=function(hwnd,pts){return new Promise(ok=>{log=[];const f0=frame;const L=p=>(p[1]<<16)|p[0];
 pts.forEach((p,i)=>jobs.push(()=>{log.push([frame,i===0?'down':i===pts.length-1?'up':'move',p[0],p[1]]);PM(ptr(hwnd),i===0?0x201:i===pts.length-1?0x202:0x200,i===pts.length-1?0:1,L(p));}));
 for(let i=0;i<14;i++)jobs.push(()=>{}); jobs.push(()=>ok(log.map(e=>[e[0]-f0,...e.slice(1)])));});};
rpc.exports.multi=function(steps){return new Promise(ok=>{log=[];const f0=frame;const send=raw(0x67264,'void',[P,'int','float','float','int','int','int','int']);const mgr=raw(0xa2098,P,[]);
 steps.forEach(st=>jobs.push(()=>{for(const [ty,x,y,f] of st){if(ty!==2)log.push([frame,['down','up'][ty],x,y,f]);send(mgr(),ty,x,y,f,0,0,0);}log.push([frame,'zoom',ref(ref(app(),0xb10),0x138).readFloat()]);}));
 for(let i=0;i<10;i++)jobs.push(()=>{});jobs.push(()=>ok(log.map(e=>[e[0]-f0,...e.slice(1)])));});};
rpc.exports.where=function(){return run(()=>{const p=avatar();return [p.add(8).readFloat(),p.add(12).readFloat(),p.add(0x1d8).readU8()];});};
""" % tid
t=frida.attach(pid); a=t.create_script(js); a.load(); x=a.exports_sync
names=["TouchControlsBG","TouchLeft","TouchRight","JumpWideButton","JumpButton","PunchButton","ToolSelectMenu","ItemsParent"]
def line(*way,step=12,hold=8):
    o=[list(way[0])]*1
    for p,q in zip(way,way[1:]):
        n=max(1,int(max(abs(q[0]-p[0]),abs(q[1]-p[1]))/step)); o+= [[int(p[0]+(q[0]-p[0])*i/n),int(p[1]+(q[1]-p[1])*i/n)] for i in range(1,n+1)]+[list(q)]*hold
    return o+[list(way[-1])]
def compact(log):
    return [e for e in log if e[1]!="move"], {e[0]:e[2:] for e in log if e[1]=="move"}
def go(name,*way,**k):
    log=x.path(int(h),line(*way,**k)); ev,mv=compact(log); out=[]
    for e in ev:
        near=[mv[f] for f in sorted(mv) if f<=e[0]]; out.append(e+([near[-1]] if near and e[1] in("key","tile") else []))
    print(name,json.dumps(out)); time.sleep(.5); return dict(name=name,path=way,log=log)
if __name__=="__main__":
    res={}
    try:
        x.on(1); time.sleep(1.5); res["layout"]=x.dump3(names)
        L,Rr,J=(90,700),(250,700),(767,700)
        cases=[("wide top half",(171,580),(171,580)),("wide low half right",(220,620),(220,620)),("left up to wide",L,(90,575)),("wide to left",(90,575),L),
          ("right to jump y700",Rr,J),("right to jump y650",(250,650),(767,650))]+[(f"quickbar slot {i} to jump",(385+80*i,715),J) for i in range(4)]
        
        def m(name,steps):
            log=x.multi(steps); z=[]; 
            for e in log:
                if e[1]=="zoom":
                    if not z or z[-1]!=e[2]: z.append(e[2])
            print(name,json.dumps([e for e in log if e[1]!="zoom"]),"zoom",[round(v,4) for v in z]); time.sleep(.5); return dict(name=name,steps=steps,log=log)
        hold=[[]]*6
        res["multi"]=[
          m("jump to punch, left held",[[[0,90,700,0]]]+hold+[[[0,767,700,1]]]+[[[2,767+12*i,700,1]] for i in range(1,15)]+[[[1,935,700,1]],[[1,90,700,0]]]),
          m("left+jump",[[[0,90,700,0]]]+hold+[[[0,767,700,1]]]+hold+[[[1,90,700,0]]]+hold+[[[1,767,700,1]]]),
          m("pinch out",[[[0,400,450,0]],[[0,600,450,1]]]+[[[2,600+6*i,450,1]] for i in range(1,31)]+[[[1,780,450,1]],[[1,400,450,0]]]),
          m("pinch in both",[[[0,300,450,0]],[[0,700,450,1]]]+[[[2,300+4*i,450,0],[2,700-4*i,450,1]] for i in range(1,31)]+[[[1,580,450,1]],[[1,420,450,0]]]),
          m("pinch first finger only",[[[0,400,450,0]],[[0,600,450,1]]]+[[[2,400-6*i,450,0]] for i in range(1,31)]+[[[1,220,450,0]],[[1,600,450,1]]]),
          m("left held + world finger + third",[[[0,90,700,0]]]+hold+[[[0,400,450,1]],[[0,600,450,2]]]+[[[2,600+6*i,450,2]] for i in range(1,21)]+[[[1,720,450,2]],[[1,400,450,1]],[[1,90,700,0]]]),
        ]
    finally:
        Path(__file__).with_name("rec3.json").write_text(json.dumps(res)); a.unload(); t.detach()
