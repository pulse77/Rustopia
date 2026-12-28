// In-world control and recording for Windows 5.63. Loaded after agent.js; same rules: calls run
// between frames on the game thread, and no game function is hooked.
const KEYS = { jump: 500004, left: 500006, right: 500007 };              // NetControllerLocal::OnArcadeInput
const CLOCK = 0x304, DELTA = 0x318;                                      // App: GameTimer +0x14, +0x28
const f32 = (p, o) => p.add(o).readFloat();
const enc = (p, o) => f32(p, o) - f32(p, o + 12) * 0.5;                  // LockFloat
const app = () => at(APP_GLOBAL).readPointer();
const gameLogic = () => new NativeFunction(at(0x54de20), P, [])();       // GetGameLogic
function avatar() {
    if (app().isNull()) return null;
    const g = gameLogic();
    if (g.isNull()) return null;
    const a = g.add(0x1d0).readPointer();                                // GetLocalPlayer 0x14054e180
    return a.isNull() ? null : a;
}
function needAvatar() {
    const a = avatar();
    if (!a) throw Error('not in a world');
    return a;
}
function dialogOpen() { return new NativeFunction(at(0x54d1a0), 'uint8', [P])(gameLogic()) !== 0; }

function key(name, down) {                                              // the slot a key press reaches
    const c = needAvatar().add(0x120).readPointer();
    if (c.isNull()) throw Error('no controller');
    const slot = c.readPointer().add(0x10).readPointer();
    if (!slot.equals(at(0x531650))) throw Error('unexpected controller type');
    new NativeFunction(slot, 'void', [P, 'int', 'uint8'], { exceptions: 'propagate' })(c, KEYS[name], down ? 1 : 0);
}
function component(name) {
    for (const r of tree()) {
        const i = r.parts.indexOf(name);
        if (i >= 0) return list(r.e.add(0xb8).readPointer(), r.e.add(0xc0).readU64().toNumber())[i];
    }
    throw Error('no component ' + name);
}
const found = {};
function cached(name) { return found[name] || (found[name] = component(name)); }

function select(item) {
    new NativeFunction(at(0x5785c0), 'void', [P, 'int'], { exceptions: 'propagate' })(cached('Inventory'), item);
    new NativeFunction(at(0x56bde0), 'void', [P, 'int'], { exceptions: 'propagate' })(gameLogic(), item);    // SetActiveItem
    const now = gameLogic().add(0x2c8).readU32();
    if (now !== item) throw Error('item ' + item + ' was not selected; still ' + now);
}
function touchTile(x, y) {
    const c = cached('LevelTouch'), v = Memory.alloc(8);
    v.writeFloat(x * 32 + 16); v.add(4).writeFloat(y * 32 + 16);
    c.add(0xb8).writeS32(-1);                                            // a new finger press
    new NativeFunction(at(0x57c170), 'void', [P, P, 'uint8'], { exceptions: 'propagate' })(c, v, 1);
    c.add(0xb8).writeS32(-1);
}

const COLUMNS = ['x', 'y', 'vx', 'vy', 'rx', 'ry', 'ground', 'facing_left',
                 'extra', 's0', 's1', 'gravity', 'accel', 'cap', 'swim', 'wet',
                 'slick', 'sticky', 'hurt', 'held', 'jelly', 'jelly_pull', 'freeze', 'reload', 'powers', 'drop'];
function sample(a) {
    return [f32(a, 8), f32(a, 12), enc(a, 0xec), enc(a, 0xfc), f32(a, 0x64), f32(a, 0x68),
            a.add(0xe0).readU8(), a.add(0x61).readU8(), a.add(0x208).readU8(),
            a.add(0x190).readU32(), a.add(0x194).readU32(),
            enc(a, 0x1d4), enc(a, 0x1e4), enc(a, 0x1f4), f32(a, 0x204), a.add(0x1a9).readU8(),
            a.add(0xe1).readU8(), a.add(0xe2).readU8(), a.add(0x139).readU8(), a.add(0x138).readU8(),
            a.add(0x3708).readU8(), f32(a, 0x370c), a.add(0x140).readU32(), enc(a, 0x84), a.add(0x1b0).readU32(), a.add(0x1b8).readU32()];
}

// The first other player. Pose values are AvatarRenderData fields (avatar +0x368); `packet_*` and `from_*`
// are the newest packet and the state before it in its AvatarPacketReceiver (+0x128).
const OTHER = ['clock', 'x', 'y', 'vx', 'vy', 'rx', 'ry', 'ground', 'facing_left', 'slick', 'hand', 'back', 'double',
               'reload', 'action', 'timer', 'arm1', 'arm2', 'foot1', 'foot2', 'face', 'phase', 'scale_x', 'scale_y',
               'target_x', 'target_y', 'packet_at', 'received_at', 'packet_x', 'packet_y', 'packet_vx', 'packet_vy',
               'packet_item', 'packet_tile_x', 'packet_tile_y', 'from_x', 'from_y',
               'elapsed', 'view_left', 'view_top', 'view_right', 'view_bottom'];
let view = null;                                                         // CL_Rectf
function other() {
    const manager = new NativeFunction(at(0x5334d0), P, [])(), head = manager.add(0x18).readPointer();
    for (let n = head.readPointer(); !n.equals(head); n = n.readPointer()) {
        const a = n.add(16).readPointer();
        if (a.add(0x4c).readU8() || a.add(0x128).readPointer().isNull()) continue;
        view = view || Memory.alloc(16);
        new NativeFunction(at(0x44f980), P, [P, P])(new NativeFunction(at(0x44f930), P, [])(), view);
        const d = a.add(0x368 + 0x58), r = a.add(0x128).readPointer();
        return [app().add(CLOCK).readU32(), f32(a, 8), f32(a, 12), enc(a, 0xec), enc(a, 0xfc), f32(a, 0x64), f32(a, 0x68),
                a.add(0xe0).readU8(), a.add(0x61).readU8(), a.add(0xe1).readU8(), a.add(0xe8).readU8(), a.add(0xe9).readU8(),
                a.add(0xea).readU8(), enc(a, 0x84), d.add(0x25c8).readU8(), f32(d, 0x2620), f32(d, 0x2648), f32(d, 0x264c),
                f32(d, 0x2638), f32(d, 0x2640), d.add(0x2654).readU8(), d.add(0x2655).readU8(), f32(d, 0x2624), f32(d, 0x2628),
                f32(d, 0x2684), f32(d, 0x2688), r.add(0xb8).readU32(), r.add(0xc0).readU32(), f32(r, 0x28), f32(r, 0x2c),
                f32(r, 0x30), f32(r, 0x34), r.add(0x24).readS32(), r.add(0x3c).readS32(), r.add(0x40).readS32(),
                f32(r, 0x98), f32(r, 0x9c), f32(d, 0x26b0), ...[0, 4, 8, 12].map(o => f32(view, o))];
    }
    return null;
}

let run = null;
function applyInputs() {
    for (; run.next < run.inputs.length && run.inputs[run.next][0] === run.rows.length; run.next++) {
        const [, name, value] = run.inputs[run.next];
        if (name in KEYS) {
            if (name === 'jump' && value && !run.keys.jump) run.pressed = 1;
            key(name, value);
            run.keys[name] = value ? 1 : 0;
        } else if (name === 'select') select(value);
        else if (name === 'punch') { select(18); touchTile(value[0], value[1]); }
        else { select(value[0]); touchTile(value[1], value[2]); }
    }
}
function finish(error) {
    try { for (const name in KEYS) if (run.keys[name]) key(name, 0); } catch (e) { error = error || String(e); }
    run.done = true;
    if (error) run.error = error;
}
function onSwap() {
    if (!run || run.done) return;
    try {
        const a = avatar();
        if (!a || !a.equals(run.avatar)) return finish('left the world');
        const clock = app().add(CLOCK).readU32(), dt = app().add(DELTA).readS32();
        const passed = (clock - run.clock) >>> 0;
        run.clock = clock;
        if (run.started) {
            if (passed === 0) { run.idle++; return; }
            if (passed !== dt) run.missed++;
            run.rows.push([dt, run.keys.left, run.keys.right, run.keys.jump, run.pressed, ...sample(a)]);
            run.others.push(other());
            run.pressed = 0;
            if (run.rows.length >= run.updates) return finish();
        } else {
            run.started = true;
            run.start = sample(a);
        }
        applyInputs();
    } catch (e) { finish(String(e)); }
}

const NAMES = ['left', 'right', 'jump', 'select', 'punch', 'place'];
Object.assign(rpc.exports, {
    script: (inputs, updates) => onFrame(() => {
        if (run && !run.done) throw Error('a script is already running');
        if (!(updates > 0 && updates <= 20000)) throw Error('updates must be 1 to 20000');
        let last = 0;
        for (const [n, name] of inputs) {
            if (!NAMES.includes(name)) throw Error('unknown input ' + name);
            if (n < last || n >= updates) throw Error('input times must be sorted and below updates');
            last = n;
        }
        const a = needAvatar();
        if (dialogOpen()) throw Error('a dialog is open, so the game ignores keys');
        for (const name in found) delete found[name];
        run = { avatar: a, inputs, updates, next: 0, rows: [], others: [], keys: { left: 0, right: 0, jump: 0 }, pressed: 0,
                clock: app().add(CLOCK).readU32(), idle: 0, missed: 0, started: false, done: false };
        return { started: true };
    }),
    scriptResult: () => {
        if (!run) throw Error('no script was started');
        if (!run.done) return { done: false, rows: run.rows.length };
        if (run.error) return { done: true, error: run.error };
        return { done: true, trace: { format: 1, client: 'native-5.63',
            columns: ['dt', 'left', 'right', 'jump', 'pressed', ...COLUMNS], start: run.start, rows: run.rows,
            ...(run.others.some(Boolean) ? { other: { columns: OTHER, rows: run.others } } : {}),
            meta: { frames_without_update: run.idle, frames_with_missed_updates: run.missed } } };
    },
    player: () => onFrame(() => {
        const s = sample(needAvatar()), out = { selected_item: gameLogic().add(0x2c8).readU32(), dialog_open: dialogOpen() };
        COLUMNS.forEach((c, i) => { out[c] = s[i]; });
        return out;
    }),
});
