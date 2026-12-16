// Windows 2.994 only. Records NetAvatar::OnUpdate (RVA 23e024) for the local avatar and
// applies scripted native inputs at exact update indices. No state is written directly.
'use strict';
const base = Process.mainModule.base, at = r => base.add(r);
const app = () => at(0x40a730).readPointer();
const logic = () => app().add(0xb10).readPointer();
const avatar = () => logic().add(0x180).readPointer();
const enc = (p, o) => p.add(o).readFloat() - p.add(o + 12).readFloat() * 0.5;
let controller = null, rows = null, script = [], total = 0, n = 0, t0 = 0, done = null, hooks = [];
function state(p) {
    return {x:p.add(8).readFloat(), y:p.add(12).readFloat(), w:p.add(16).readFloat(), h:p.add(20).readFloat(),
        rx:p.add(0x134).readFloat(), ry:p.add(0x138).readFloat(),
        vx:enc(p,0x18c), vy:enc(p,0x19c), ground:p.add(0x184).readU8(), pend:p.add(0x1ad).readU8(),
        held:p.add(0x1d8).readU8(), hurt:p.add(0x1d9).readU8(), wet:p.add(0x249).readU8(), extra:p.add(0x284).readU8(),
        ledge:p.add(0x1e8).readU8(), flags:p.add(0x1dc).readU32(), s0:p.add(0x230).readU32(), s1:p.add(0x234).readU32(),
        gear:p.add(0x162f).readU8(), jumps:p.add(0x174).readS32(),
        grav:enc(p,0x250), acc:enc(p,0x260), cap:enc(p,0x270), swim:p.add(0x280).readFloat(),
        worn:Array.from({length:9},(_, i)=>p.add(0x33c+2*i).readU16()), ice:p.add(0x185).readU8(), mud:p.add(0x186).readU8(), since:p.add(0x14c).readU32(), touch:p.add(0x1627).readU8()};
}
rpc.exports = {
    begin(inputs, count) {
        script = inputs; total = count; n = 0; rows = [];
        const set = new NativeFunction(at(0x254c28),'void',['pointer','int','uint8']);
        const jump = new NativeFunction(at(0x24294c),'void',['pointer','uint8']);
        hooks.push(Interceptor.attach(at(0x254e7c), { onEnter(a) {
            if (a[0].add(8).readPointer().equals(avatar()) && a[0].readPointer().add(0x10).readPointer().equals(at(0x254c28))) controller = a[0];
        }}));
        const finished = new Promise(r => { done = r; });
        hooks.push(Interceptor.attach(at(0x23e024), {
            onEnter(a) {
                this.me = a[0].equals(avatar()) && controller !== null && n < total;
                if (!this.me) return;
                this.p = a[0];
                if (n === 0) t0 = app().add(0x2ec).readU32();
                const now = app().add(0x2ec).readU32() - t0;
                while (script.length && now >= script[0][0]) {
                    const [, key, down] = script.shift();
                    if (key === 'jump') jump(this.p, down); else set(controller, 0x7a126 + (key === 'right' ? 1 : 0), down);
                    this.inputs = (this.inputs || []).concat([[key, down]]);
                }
                this.before = state(this.p);
            },
            onLeave() {
                if (!this.me) return;
                rows.push({t:app().add(0x2ec).readU32() - t0, dt:app().add(0x308).readU32(), i:this.inputs || [], b:this.before, a:state(this.p)});
                if (++n === total) { jump(this.p, 0); set(controller, 0x7a126, 0); set(controller, 0x7a127, 0); done(); }
            }
        }));
        return finished.then(() => { hooks.forEach(h => h.detach()); hooks = []; Interceptor.flush(); return rows; });
    },
    // Read a tile by coordinates.
    tile(x, y) {
        const w = logic().add(0x128).readPointer(), p = w.add(0x28).readPointer().add((y * w.add(0x18).readU32() + x) * 0x80);
        return [p.add(4).readU16(), p.add(6).readU16(), p.add(8).readU16()];
    }
};
