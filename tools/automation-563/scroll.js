// Records how the inventory scrolls in Windows 5.63. Loaded after play.js; same rules. The mouse goes
// in as the GUI messages that the window procedure queues, the wheel as its window message.
const CLICKS = { press: 0, release: 1, move: 2 };
const user32 = (name, ret, args) => new NativeFunction(Process.getModuleByName('user32.dll').getExportByName(name), ret, args);
function wheel(x, y, delta) {
    const dc = new NativeFunction(Process.getModuleByName('opengl32.dll').getExportByName('wglGetCurrentDC'), P, [])();
    const window = user32('WindowFromDC', P, [P])(dc), p = Memory.alloc(8);
    p.writeS32(Math.round(x)); p.add(4).writeS32(Math.round(y));
    user32('ClientToScreen', 'int', [P, P])(window, p);
    const at_ = (p.readS32() & 0xffff) | (p.add(4).readS32() << 16);
    user32('PostMessageW', 'int', [P, 'uint', 'uint64', 'int64'])(window, 0x20a, (delta & 0xffff) * 65536, at_);
}
function bag() {
    const rows = tree(), inside = r => r && (r.parts.includes('Inventory') ? r : null);
    const list_ = rows.find(inside);
    if (!list_) throw Error('no inventory');
    const scroll = rows[list_.parent];
    const i = scroll.parts.findIndex(p => p === 'Scroll');
    if (i < 0) throw Error('no Scroll next to the inventory: ' + scroll.parts + ' at ' + scroll.path);
    const component = list(scroll.e.add(0xb8).readPointer(), scroll.e.add(0xc0).readU64().toNumber())[i];
    let pos = [0, 0];
    for (let r = scroll; r; r = rows[r.parent]) { const p = variant(r.e, 'pos2d') || [0, 0]; pos = [pos[0] + p[0], pos[1] + p[1]]; }
    return { path: scroll.path, component, pos, size: variant(scroll.e, 'size2d'), content: variant(list_.e, 'size2d') };
}
let roll = null;
const playSwap = onSwap;
onSwap = function () {
    playSwap();
    if (!roll || roll.done) return;
    try {
        const c = roll.component, clock = app().add(CLOCK).readU32();
        if (clock === roll.clock) return;
        roll.clock = clock;
        roll.rows.push([f32(app(), 0x31c), f32(c, 0xfc), f32(c, 0xe4), c.add(0x118).readU8()]);
        const n = roll.rows.length;
        for (const [at_, kind, x, y] of roll.events) if (at_ === n - 1) {
            if (kind === 'wheel') wheel(x, roll.middle, y);
            else sendGui(messages(), CLICKS[kind], x, y, 0, 0);
        }
        if (n >= roll.frames) roll.done = true;
    } catch (e) { roll.done = true; roll.error = String(e); }
};
Object.assign(rpc.exports, {
    bagInfo: () => onFrame(() => {
        const b = bag(), bounds = b.component.add(0xd0).readPointer();
        const value = o => b.component.add(o).readPointer();
        return { path: b.path, pos: b.pos, size: b.size, content: b.content, y: f32(b.component, 0xfc),
                 bounds: [0, 4, 8, 12].map(o => f32(bounds, o)), style: value(0xd8).readU32(),
                 friction: value(0xe8).readFloat(), swipe: value(0x128).readFloat(), wait_for_swipe: value(0x130).readU32() };
    }),
    // events: [frame, 'press' | 'move' | 'release', x, y] or [frame, 'wheel', x, delta]
    bagScroll: (events, frames) => onFrame(() => {
        const b = bag();
        roll = { component: b.component, middle: b.pos[1] + b.size[1] / 2, events, frames, rows: [], clock: 0, done: false };
        return true;
    }),
    bagScrollResult: () => ({ done: roll.done, error: roll.error, rows: roll.rows }),
});
