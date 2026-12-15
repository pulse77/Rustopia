'use strict';
// Records every sprite the active weather background draws in one frame.
const base = Process.mainModule.base, at = r => base.add(r);
const f = (p, o) => p.add(o).readFloat();
const names = new Map(); let nameAt = -1;
function str(p) { try { const n = p.add(16).readU64().toNumber(), c = p.add(24).readU64().toNumber();
    if (!n || n > 200 || c < n || c > 4096) return null; return (c > 15 ? p.readPointer() : p).readAnsiString(n); } catch (e) { return null; } }
function name(s) { const k = '' + s; if (names.has(k)) return names.get(k);
    let r = null;
    for (let o = nameAt < 0 ? 8 : nameAt; o < 0x200; o += 8) { const v = str(s.add(o)); if (v && /rttex|rtfont/.test(v)) { r = v; nameAt = o; break; } if (nameAt >= 0) break; }
    r = (r ? r.split(/[\\/]/).slice(-1)[0] : '?' + k) + ' ' + s.add(0x2c).readS32() + 'x' + s.add(0x30).readS32(); names.set(k, r); return r; }
const rect = p => [f(p, 0), f(p, 4), f(p, 8), f(p, 12)].map(v => +v.toFixed(2));
let blend = '';
const pt = p => { try { return [+f(p, 0).toFixed(2), +f(p, 4).toFixed(2)]; } catch (e) { return null; } };
const gl = Process.getModuleByName('opengl32.dll').getExportByName('glBlendFunc');
Interceptor.attach(gl, { onEnter(a) { blend = a[0].toInt32().toString(16) + '/' + a[1].toInt32().toString(16); } });
rpc.exports = { frames(count, gap) { return new Promise(done => {
    const out = []; let on = null, list = null, n = 0, depth = 0; const hooks = [];
    const renderer = () => at(0x40a730).readPointer().add(0xb10).readPointer();
    const put = r => { if (on) on.push(r); };
    const blit = { onEnter(a) { if (!on || depth++) return;
        put([on.part, name(a[0]), rect(a[1]), rect(a[2]), a[3].toUInt32(), this.context.rsp.add(0x28).readFloat(), blend, pt(this.context.rsp.add(0x30).readPointer())]); }, onLeave() { if (depth) depth--; } };
    const batch = { onEnter(a) { if (!on || depth++) return;
        put([on.part, name(a[1]), rect(a[2]), rect(a[3]), this.context.rsp.add(0x28).readU32(), 0, blend, 'batch']); }, onLeave() { if (depth) depth--; } };
    let ready = false, wr = null;
    function arm(bg) { ready = true;
        const vt = bg.readPointer(); const back = vt.add(8).readPointer(), front = vt.add(0x20).readPointer();
        for (const [fn, part] of [[back, 'back'], [front, 'front']]) try { hooks.push(Interceptor.attach(fn, {
            onEnter(a) { if (!a[0].equals(bg)) return; this.mine = true; if (part === 'back') { list = []; const c = pt(a[1]); list.push(['camera', 'camera', c, c, 0, 0]); } on = list; if (on) { on.part = part; depth = 0; } },
            onLeave() { if (this.mine) on = null; } })); } catch (e) { if (part === 'back') throw e; }
        hooks.push(Interceptor.attach(at(0x2a8484), { onLeave() { if (!list) return; const l = list; list = null;
            if (n++ % gap === 0) out.push(l); if (out.length >= count) { hooks.forEach(h => h.detach());
            done({bg: '' + vt.sub(base), back: '' + back.sub(base), front: '' + front.sub(base), frames: out}); } } }));
    }
    // Surface vtable slot 3 is BlitEx; learn it from the first surface seen by Blit.
    const seen = new Set();
    hooks.push(Interceptor.attach(at(0x80b2c), { onEnter(a) { const fn = a[0].readPointer().add(0x18).readPointer(); if (!seen.has('' + fn)) { seen.add('' + fn); hooks.push(Interceptor.attach(fn, blit)); } } }));
    hooks.push(Interceptor.attach(at(0x7bf80), batch));
    hooks.push(Interceptor.attach(at(0x2ad0e4), { onEnter(a) { if (!ready) { const bg = a[0].add(0xb8).readPointer(); if (!bg.isNull()) arm(bg); } } }));
    setTimeout(() => { if (out.length < count) { hooks.forEach(h => h.detach()); done({timeout: true, frames: out}); } }, 6000);
}); } };
