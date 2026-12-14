const game = Process.mainModule;
if (game.path.toLowerCase() !== EXPECTED_PATH.toLowerCase()) throw Error("wrong target");
const app=game.base.add(0x40a730).readPointer();
const tick=()=>app.add(0x2ec).readU32();
send({pid:Process.id,base:game.base,utc:Date.now(),tick:tick()});
let handler='',last=0;
for(const rva of [0xbf0d4,0xbfff0,0xbf68c,0xc4fb4]){
    Interceptor.attach(game.base.add(rva),function(){handler=rva.toString(16)});
}
Interceptor.attach(game.base.add(0xda838),function(){
    const t=tick(); if(t===last) return; last=t;
    const world=app.add(0xb10).readPointer(); if(world.isNull())return;
    const a=world.add(0x180).readPointer(); if(a.isNull())return;
    const r=a.add(0x3c8);
    const f=o=>r.add(o).readFloat(), b=o=>r.add(o).readU8();
    send({tick:t,handler,dt:f(0x1314),state:b(0x1294),frame:b(0x12d0),ground:b(0x125f),
      velocity:[f(0x1238),f(0x123c)],limbs:[f(0x12b4),f(0x12bc)],angles:[f(0x12c4),f(0x12c8)],
      position:[a.add(8).readFloat(),a.add(12).readFloat()]});
    handler='';
});
