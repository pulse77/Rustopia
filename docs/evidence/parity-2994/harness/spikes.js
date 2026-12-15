'use strict';
// Evaluates WorldRenderer::PickVisualOnTheFly (RVA 2bd8e4) for a list of tiles on the game thread.
const base = Process.mainModule.base;
rpc.exports = { pick(cells) { return new Promise(resolve => {
    const pick = new NativeFunction(base.add(0x2bd8e4), 'uint', ['pointer','pointer','uint8']);
    const go = (r, t, b) => { try { return pick(r, t, b); } catch (e) { return -1; } };
    let done = false;
    const hook = Interceptor.attach(base.add(0x2bd8e4), { onEnter(a) { this.r = a[0]; }, onLeave() {
        if (done) return; done = true;
        const w = base.add(0x40a730).readPointer().add(0xb10).readPointer().add(0x128).readPointer();
        const tiles = w.add(0x28).readPointer(), width = w.add(0x18).readU32();
        const out = cells.map(([x, y, b]) => { const t = tiles.add((y * width + x) * 0x80);
            return [x, y, b, t.add(4).readU16(), t.add(6).readU16(), t.add(8).readU16(), go(this.r, t, b), t.add(14).readU16()]; });
        hook.detach(); resolve(out);
    }}); }); } };
