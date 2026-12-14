const game = Process.mainModule;
if (game.path.toLowerCase() !== EXPECTED_PATH.toLowerCase()) throw Error("wrong target");
const gl = Process.getModuleByName("opengl32.dll");
const get = new NativeFunction(gl.getExportByName("glGetIntegerv"),"void",["uint","pointer"]);
const pixels = new NativeFunction(gl.getExportByName("glReadPixels"),"void",["int","int","int","int","uint","uint","pointer"]);
const tick = () => game.base.add(0x40a730).readPointer().add(0x2ec).readU32();
send({base:game.base,pid:Process.id,utc:Date.now(),tick:tick()});
let frames=0, calls=[];
for (const rva of [0xda838,0xe4a9c,0xe60c8,0xe6794,0xe6dc8,0xec798,0xe0e6c]) {
    Interceptor.attach(game.base.add(rva),function() {
        if(frames<12 && calls.length<64) calls.push(rva.toString(16));
    });
}
Interceptor.attach(Process.getModuleByName("gdi32.dll").getExportByName("SwapBuffers"),function(){
    if (++frames>12) return;
    const v=Memory.alloc(16);
    get(0xba2,v);
    const w=v.add(8).readS32(), h=v.add(12).readS32();
    const entry={frames, size:[w,h], tick:tick(), calls, end:frames===12};
    calls=[];
    if(frames===5 && w===1024 && h===768) {
        const buf=Memory.alloc(w*h*4);
        pixels(0,0,w,h,0x1908,0x1401,buf);
        send(entry,buf.readByteArray(w*h*4));
    } else send(entry);
});
Interceptor.attach(game.base.add(0x12d6dc),function(args) {
    if (frames!==3) return;
    const bg=args[0]; if (args[1].toInt32()===0) send({cloudRender:bg.add(0x110).readPointer().readPointer().add(8).readPointer().sub(game.base)});
    send({hill:args[1].toInt32(),layout:[40,44,48].map(o=>bg.add(o).readFloat()),
          offset:[0,4].map(o=>args[2].add(o).readFloat()),variant:bg.add(0x108).readU8()});
});
let uv=null;
const texParam=new NativeFunction(gl.getExportByName("glGetTexParameteriv"),"void",["uint","uint","pointer"]);
const getFloat=new NativeFunction(gl.getExportByName("glGetFloatv"),"void",["uint","pointer"]);
Interceptor.attach(gl.getExportByName("glTexCoordPointer"),function(a){
    if(frames===3)uv=[a[0].toInt32(),a[1].toInt32(),a[2].toInt32(),a[3]];
});
let pos=null;
Interceptor.attach(gl.getExportByName("glVertexPointer"),function(a){
    if(frames===3)pos=[a[0].toInt32(),a[1].toInt32(),a[2].toInt32(),a[3]];
});
Interceptor.attach(gl.getExportByName("glDrawArrays"),function(a){
    if(frames!==3 || !pos || pos[1]!==0x1406) return;
    const n=a[2].toInt32(), stride=pos[2]||pos[0]*4;
    if(n<1 || n>6000 || pos[3].isNull())return;
    const verts=[];
    for(let i=0;i<Math.min(6,n);i++) {
        const p=pos[3].add((i+a[1].toInt32())*stride);
        verts.push([p.readFloat(),p.add(4).readFloat()]);
    }
    const state=Memory.alloc(16);
    const integer=k=>{get(k,state);return state.readS32()};
    const texture=integer(0x8069);
    const filter=k=>{texParam(0xde1,k,state);return state.readS32()};
    const coords=[];
    if(uv && uv[1]===0x1406 && !uv[3].isNull()){
        for(let i=0;i<Math.min(n,4);i++){
            const p=uv[3].add((i+a[1].toInt32())*(uv[2]||uv[0]*4));
            coords.push([p.readFloat(),p.add(4).readFloat()]);
        }
    }
    getFloat(0xb00,state);
    const color=[0,4,8,12].map(i=>Math.round(state.add(i).readFloat()*255));
    send({count:n,verts,texture,coords,color,filters:texture?[filter(0x2801),filter(0x2800)]:[],
        blend:[integer(0xbe1),integer(0xbe0)]});
});

Interceptor.attach(game.base.add(0x12a488),function(args){
    if (frames!==3 && frames!==10) return;
    const c=args[0], n=c.add(0xa0).readU32(); if(frames===3)send({bounds:[48,52,56,60,64,68].map(i=>c.add(0xb0).readPointer().add(i).readFloat())});
    if(n>64) return;
    const p=c.add(0xa8).readPointer();
    const data=[];
    for(let i=0;i<n;i++){
        const e=p.add(28*i);
        data.push([...([0,4,8,12,16].map(o=>e.add(o).readFloat())),e.add(20).readU8()]);
    }
    send({clouds:data,frame:frames,offset:[args[1].readFloat(),args[1].add(4).readFloat()]});
});


Interceptor.attach(game.base.add(0xda838),function(){
    if(frames!==4) return;
    const world=game.base.add(0x40a730).readPointer().add(0xb10).readPointer();
    if(world.isNull())return;
    const avatar=world.add(0x180).readPointer();
    if(!avatar.isNull())send({cadence:avatar.add(0x3c8+0x135c).readFloat()});
});
