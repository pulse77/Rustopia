// Windows 2.994 debuggable build only. Hooks one per-frame function, applies scripted
// native inputs on exact updates and samples requested fields before and after it runs.
// Addresses are RVAs (static address - 0x140000000). Game state is never written directly.
'use strict';
const base = Process.mainModule.base, at = r => base.add(r);
const app = () => at(0x40a730).readPointer();
const logic = () => app().add(0xb10).readPointer();
const roots = {
    app, logic,
    avatar: () => logic().add(0x180).readPointer(),
    world: () => logic().add(0x128).readPointer(),
    renderer: () => logic().add(0x130).readPointer(),
    module: () => base,
};
const readers = {
    f32: p => p.readFloat(), f64: p => p.readDouble(), u8: p => p.readU8(), u16: p => p.readU16(), u32: p => p.readU32(),
    i32: p => p.readS32(), ptr: p => p.readPointer().toString(),
    // Obfuscated scalar: value = [0] - key * 0.5, with the key in [3].
    enc: p => p.readFloat() - p.add(12).readFloat() * 0.5,
};
const tick = () => app().add(0x2ec).readU32();

function sample(fields, self) {
    const out = {};
    for (const f of fields) {
        let p = f.root === 'this' ? self : roots[f.root]();
        for (const off of f.path || []) p = p.add(off).readPointer();
        out[f.name] = readers[f.type](p.add(f.off));
    }
    return out;
}

rpc.exports = {
    record(o) {
        const hooks = [], rows = [], held = new Set(), inputs = o.inputs.slice();
        const needController = inputs.some(i => i[1] !== 'jump');
        const steer = new NativeFunction(at(0x254c28), 'void', ['pointer', 'int', 'uint8']);
        const jump = new NativeFunction(at(0x24294c), 'void', ['pointer', 'uint8']);
        let controller = null, start = 0, calls = [];
        const press = (key, down) => {
            if (key === 'jump') jump(roots.avatar(), down);
            else if (key === 'left' || key === 'right') steer(controller, 0x7a126 + (key === 'right' ? 1 : 0), down);
            else throw Error('Unknown input ' + key);
            if (down) held.add(key); else held.delete(key);
        };
        return new Promise((resolve, reject) => {
            const stop = (fn, v) => { clearTimeout(timer); hooks.forEach(h => h.detach()); Interceptor.flush(); fn(v); };
            const timer = setTimeout(() => stop(reject, Error(`Only ${rows.length}/${o.frames} updates arrived`)), o.frames * 60 + 5000);
            if (needController) hooks.push(Interceptor.attach(at(0x254e7c), { onEnter(a) {
                if (a[0].add(8).readPointer().equals(roots.avatar()) && a[0].readPointer().add(0x10).readPointer().equals(at(0x254c28))) controller = a[0];
            }}));
            // Optional call log: integer/pointer arguments and return value only, not XMM floats.
            for (const c of o.calls || []) hooks.push(Interceptor.attach(at(c.rva), {
                onEnter(a) { this.row = { name: c.name, args: Array.from({ length: c.args || 0 }, (_, i) => a[i].toString()) }; },
                onLeave(r) { this.row.ret = r.toString(); if (rows.length < o.frames) calls.push(this.row); }
            }));
            hooks.push(Interceptor.attach(at(o.hook), {
                onEnter(a) {
                    this.on = rows.length < o.frames && (!o.self || a[0].equals(roots[o.self]())) && (!needController || controller !== null);
                    if (!this.on) return;
                    try {
                        this.self = a[0]; this.applied = []; calls = [];
                        if (!rows.length) start = tick();
                        while (inputs.length && tick() - start >= inputs[0][0]) {
                            const [, key, down] = inputs.shift();
                            press(key, down); this.applied.push([key, down]);
                        }
                        this.before = sample(o.fields, this.self);
                    } catch (e) { this.on = false; stop(reject, e); }
                },
                onLeave() {
                    if (!this.on) return;
                    try {
                        rows.push({ t: tick() - start, dt: app().add(0x308).readU32(), in: this.applied, before: this.before,
                            after: sample(o.fields, this.self), ...(o.calls ? { calls } : {}) });
                        calls = [];  // Later calls belong to no update.
                        if (rows.length === o.frames) { for (const key of [...held]) press(key, 0); stop(resolve, rows); }
                    } catch (e) { stop(reject, e); }
                }
            }));
        });
    },
    sample(fields) { return sample(fields, NULL); },
    tile(x, y) {
        const w = roots.world(), p = w.add(0x28).readPointer().add((y * w.add(0x18).readU32() + x) * 0x80);
        return { fg: p.add(4).readU16(), bg: p.add(6).readU16(), flags: p.add(8).readU16() };
    }
};
