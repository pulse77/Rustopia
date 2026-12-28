// Windows 5.63 only. RVAs are from the 20261217 runtime dump (image base 0x140000000).
// Game calls run on the window thread, at the next frame presentation.
'use strict';
const base = Process.getModuleByName('Growtopia.exe').base;
const at = rva => base.add(rva);
const P = 'pointer';
const APP_GLOBAL = 0x1b132d0;            // App* singleton, read by 0x1403949d0
const getVarIfExists = () => new NativeFunction(at(0xcea490), P, [P, P]);
const fakeInput = () => new NativeFunction(at(0xc76e80), 'void', [P, 'int', P, 'int'],
                                           { exceptions: 'propagate' });

function str(p) {                        // MSVC std::string
    const n = p.add(16).readU64().toNumber(), cap = p.add(24).readU64().toNumber();
    if (n > cap || n > 256) return null;
    return n ? (cap > 15 ? p.readPointer() : p).readUtf8String(n) : '';
}
function makeStr(value) {                // short, inline strings only
    if (value.length > 15) throw Error('name too long');
    const s = Memory.alloc(32);
    s.writeUtf8String(value);
    s.add(16).writeU64(value.length);
    s.add(24).writeU64(15);
    return s;
}
function list(head, count) {
    const out = [];
    if (count > 1000 || head.isNull()) return out;
    for (let p = head.readPointer(); !p.equals(head) && out.length <= count; p = p.readPointer()) {
        const v = p.add(0x10).readPointer();
        if (!v.isNull()) out.push(v);
    }
    return out;
}
function variant(entity, key) {
    const v = getVarIfExists()(entity.add(0x118), makeStr(key));
    if (v.isNull()) return null;
    const type = v.readU32(), d = v.add(16);
    if (type === 1) return d.readFloat();
    if (type === 3) return [d.readFloat(), d.add(4).readFloat()];
    if (type === 5) return d.readU32();
    if (type === 9) return d.readS32();
    return null;
}
function componentName(c) {
    try { const p = c.add(0x18).readPointer(); return p.isNull() ? '' : str(p); }
    catch (e) { return null; }
}
function tree() {
    const app = at(APP_GLOBAL).readPointer();
    if (app.isNull()) throw Error('App not created yet');
    const rows = [];
    const TEXTS = { TextRender: 0xe0, InputTextRender: 0xf0 };
    const label = (c, name) => { try { return name in TEXTS ? longStr(c.add(TEXTS[name]).readPointer()) : ''; }
                                 catch (e) { return ''; } };
    (function visit(e, parent, depth) {
        if (depth > 48 || rows.length > 3000) throw Error('unbounded tree');
        if (e.add(0x1b0).readU8()) return;               // being destroyed
        const comps = list(e.add(0xb8).readPointer(), e.add(0xc0).readU64().toNumber());
        const parts = comps.map(componentName);
        const index = rows.push({ e, parent, name: str(e.add(0x38)), parts,
                                  text: comps.map((c, i) => label(c, parts[i])).join('') }) - 1;
        for (const child of list(e.add(0x58).readPointer(), e.add(0x60).readU64().toNumber()))
            visit(child, index, depth + 1);
    })(app.add(0x9f0).readPointer(), -1, 0);
    rows.forEach((r, i) => {
        r.index = i;
        const up = rows[r.parent];
        r.path = up ? up.path + '/' + r.name : r.name;
        r.hidden = (up && up.hidden) || variant(r.e, 'visible') === 0 || variant(r.e, 'alpha') === 0;
        // A checkbox keeps its label in a child named _text<name>.
        if (up && r.text && !up.text && r.name === '_text' + up.name) up.text = r.text;
    });
    return rows;
}
function screen(all) {
    return tree().filter(r => all || !r.hidden).map(r => ({
        index: r.index, path: r.path, text: r.text, id: r.e.toString(), parts: r.parts, hidden: r.hidden,
        pos: variant(r.e, 'pos2d'), size: variant(r.e, 'size2d'),
    }));
}
// Same sequence as the game's FakeClickAnEntityByName (0x140c6f200): touch down then up at pos2d.
function press(path, id) {
    const matches = tree().filter(r => !r.hidden && r.path === path && (!id || r.e.toString() === id));
    if (matches.length !== 1) throw Error(matches.length + ' visible entities at ' + path);
    const pos = variant(matches[0].e, 'pos2d');
    if (!Array.isArray(pos)) throw Error('entity has no position');
    const point = Memory.alloc(8);
    point.writeFloat(pos[0]); point.add(4).writeFloat(pos[1]);
    fakeInput()(matches[0].e, 0, point, 0);
    fakeInput()(matches[0].e, 1, point, 0);
    return { pressed: path, pos };
}

// ---- RmlUi menus. The game links RmlUi with its Lua plugin, so the document tree is read
// through the plugin's own Lua API; only geometry and hit tests use C++ calls.
const CONTROLLER = 0x1b132b8;            // RmlUIController* singleton (0x140395200)
const fn = (rva, ret, args) => { let f; return (...a) => (f = f || new NativeFunction(at(rva), ret, args))(...a); };
const lua = {
    state: fn(0x1026560, P, []),         // Rml::Lua::Interpreter::GetLuaState
    gettop: fn(0x1044900, 'int', [P]),
    settop: fn(0x1045750, 'void', [P, 'int']),
    tolstring: fn(0x1045a30, P, [P, 'int', P]),
    touserdata: fn(0x1045bc0, P, [P, 'int']),
    pushcclosure: fn(0x1044d90, 'void', [P, P, 'int']),
    loadbufferx: fn(0x1047600, 'int', [P, P, 'size_t', P, P]),
    pcallk: fn(0x1044c30, 'int', [P, 'int', 'int', 'int', 'int64', P]),
};
const rml = {
    absoluteOffset: fn(0xefd310, P, [P, P, 'int']),       // Element::GetAbsoluteOffset(BoxArea::Border)
    width: fn(0xefe6c0, 'float', [P]),
    height: fn(0xefe640, 'float', [P]),
    transform: fn(0xf88df0, P, [P]),                      // TransformState::GetTransform, may be null
    isVisible: fn(0xf00130, 'uint8', [P, 'uint8']),       // with ancestors
    elementAtPoint: fn(0xeeb710, P, [P, 'uint64', P, P]), // Context::GetElementAtPoint
    touchStart: fn(0x9e1220, 'uint8', ['int', 'int', 'uint', 'int']),
    touchEnd: fn(0x9e0c70, 'uint8', ['int', 'int', 'uint', 'int']),
};
const PARENT = 0x80, TRANSFORM = 0x188, TEXT = 0x1b0, TOUCH_ID = 0;

function rmlContext() {
    const c = at(CONTROLLER).readPointer();
    const context = c.isNull() ? c : c.add(8).readPointer();
    if (context.isNull()) throw Error('RmlUi is not initialised yet');
    return context;
}
// Runs a chunk that returns one string. mark(element) inside it records the native pointer.
let marked = [];
const mark = new NativeCallback(L => { marked.push(lua.touserdata(L, 1).readPointer()); return 0; }, 'int', [P]);
function runLua(source) {
    const L = lua.state();
    if (L.isNull()) throw Error('no Lua state');
    const top = lua.gettop(L), code = Memory.allocUtf8String(source), name = Memory.allocUtf8String('=automation');
    let size = 0; while (code.add(size).readU8()) size++;
    marked = [];
    try {
        let failed = lua.loadbufferx(L, code, size, name, ptr(0));
        if (!failed) {
            lua.pushcclosure(L, mark, 0);
            failed = lua.pcallk(L, 1, 1, 0, 0, ptr(0));
        }
        const s = lua.tolstring(L, -1, ptr(0));
        const text = s.isNull() ? '' : s.readUtf8String();
        if (failed) throw Error('Lua: ' + text);
        return text;
    } finally { lua.settop(L, top); }
}
const WALK = `
local mark = ...
local out, n = {}, 0
local function clean(v) return (tostring(v == nil and '' or v):gsub('[%c]', ' ')) end
local function visit(e, parent, doc)
    local index = n
    n = n + 1
    mark(e)
    local tag = e.tag_name
    out[#out + 1] = table.concat({parent, doc, clean(tag), clean(e.id), clean(e.class_name),
        clean(e:GetAttribute('onclick') or e:GetAttribute('data-event-click')),
        clean(e:GetAttribute('actionkey') or e:GetAttribute('hotkey'))}, '\\31')
    for _, child in ipairs(e.child_nodes) do visit(child, index, doc) end
end
for _, doc in pairs(rmlui.contexts['MainUI'].documents) do visit(doc, -1, clean(doc.title)) end
return table.concat(out, '\\30')`;
// Rectangle as drawn: layout box, then the element's accumulated CSS transform.
function bounds(e, scratch) {
    rml.absoluteOffset(e, scratch, 1);
    const x = scratch.readFloat(), y = scratch.add(4).readFloat(), w = rml.width(e), h = rml.height(e);
    const state = e.add(TRANSFORM).readPointer(), m = state.isNull() ? state : rml.transform(state);
    if (m.isNull()) return { pos: [x, y], size: [w, h] };
    const f = i => m.add(i * 4).readFloat();                         // column-major 4x4
    const corners = [[x, y], [x + w, y], [x, y + h], [x + w, y + h]].map(([a, b]) => {
        const d = f(3) * a + f(7) * b + f(15);
        return [(f(0) * a + f(4) * b + f(12)) / d, (f(1) * a + f(5) * b + f(13)) / d];
    });
    const xs = corners.map(c => c[0]), ys = corners.map(c => c[1]);
    const left = Math.min(...xs), top = Math.min(...ys);
    return { pos: [left, top], size: [Math.max(...xs) - left, Math.max(...ys) - top] };
}
function longStr(p) {
    const n = p.add(16).readU64().toNumber();
    return n && n < 65536 ? (p.add(24).readU64().toNumber() > 15 ? p.readPointer() : p).readUtf8String(n) : '';
}
function rmlTree() {
    rmlContext();
    const text = runLua(WALK), pointers = marked, offset = Memory.alloc(8);
    if (!text) return [];
    const rows = text.split('\x1e').map((line, index) => {
        const [parent, doc, tag, id, cls, onclick, key] = line.split('\x1f'), e = pointers[index];
        return { index, parent: +parent, doc, tag, id, cls, onclick, key, e,
                 text: tag === '#text' ? longStr(e.add(TEXT)).trim() : '',
                 action: (/OnEvent\([^,]*,\s*'([^']+)'/.exec(onclick) || [])[1] || '',
                 hidden: !rml.isVisible(e, 1), ...bounds(e, offset) };
    });
    // Labels are the text of all descendants, so walk back to front into the parents.
    for (let i = rows.length - 1; i > 0; i--) {
        const r = rows[i], up = rows[r.parent];
        if (up && r.text && (!r.hidden || up.hidden)) up.text = (r.text + ' ' + up.text).trim();
    }
    return rows;
}
const isButton = r => !!r.onclick || r.tag === 'button';
function rmlScreen(all) {
    return rmlTree().filter(r => (all || !r.hidden) && r.tag !== '#text')
        .map(({ e, cls, ...r }) => ({ ...r, classes: cls, element: e.toString(), button: isButton(r) }));
}
// Names of the OnEvent actions that native controllers currently listen for.
function rmlEvents() {
    const c = at(CONTROLLER).readPointer(), names = [];
    if (c.isNull()) return names;
    for (let p = c.add(0x28).readPointer(), end = c.add(0x30).readPointer(); p.compare(end) < 0; p = p.add(16)) {
        const listener = p.readPointer();
        if (listener.isNull() || listener.readU8()) continue;       // slot released
        const head = listener.add(0x10).readPointer();
        for (let n = head.readPointer(); !n.equals(head) && names.length < 2000; n = n.readPointer())
            names.push(str(n.add(0x10)));
    }
    return names.sort();
}
function point(x, y) { const b = Memory.alloc(8); b.writeFloat(x); b.add(4).writeFloat(y); return b.readU64(); }
const plain = value => value.replace(/`./g, '').trim();             // drop colour codes
const same = (value, name) => !!value && plain(value).toLowerCase() === plain(name).toLowerCase();
// Centre of an RmlUi element if a touch there would reach it, else null.
function reachable(b) {
    const x = Math.round(b.pos[0] + b.size[0] / 2), y = Math.round(b.pos[1] + b.size[1] / 2);
    let hit = rml.elementAtPoint(rmlContext(), point(x, y), ptr(0), ptr(0));
    while (!hit.isNull() && !hit.equals(b.e)) hit = hit.add(PARENT).readPointer();
    return hit.isNull() ? null : [x, y];
}
function findButtons(name) {
    let menus = rmlTree().filter(r => !r.hidden && (isButton(r) || r.tag === 'input' || r.tag === 'textarea') &&
        (same(r.id, name) || same(r.action, name) || same(r.text, name))).map(r => ({ kind: 'rml', ...r }));
    const entities = tree().filter(r => !r.hidden && r.parts.includes('Button2D') &&
        (same(r.name, name) || same(r.path, name) || same(r.text, name))).map(r => ({ kind: 'entity', ...r }));
    // A popup can repeat a label of the screen it covers; keep the one a touch would reach.
    if (menus.length > 1) menus = menus.filter(reachable);
    // The label a player sees wins over internal names: the "Enter World" entity is named Start.
    const all = menus.concat(entities), labelled = all.filter(r => same(r.text, name));
    return labelled.length ? labelled : all;
}
async function pressNamed(name) {
    let release = null;
    const result = await onFrame(() => {
        const found = findButtons(name);
        if (found.length !== 1) throw Error(found.length + ' visible buttons named ' + name);
        const b = found[0];
        if (b.kind === 'entity') return { kind: b.kind, ...press(b.path, b.e.toString()) };
        const at = reachable(b);
        if (!at) throw Error(name + ' is covered or off screen');
        const [x, y] = at;
        rml.touchStart(x, y, TOUCH_ID, 0);
        release = () => rml.touchEnd(x, y, TOUCH_ID, 0);
        return { kind: b.kind, doc: b.doc, id: b.id, action: b.action, text: b.text, at };
    });
    if (release) await onFrame(release);
    return result;
}

// ---- Typing. The window procedure turns key presses into these GUI messages, but only while the
// window has focus; queueing them here leaves the user's focus alone.
const messages = fn(0x395740, P, []);                                // GetMessageManager
const sendGui = fn(0xcde110, 'void', [P, 'int', 'float', 'float', 'int', 'int']); // MessageManager::SendGUI
const GUI_CHAR = 6;
const rmlChar = fn(0x9e0b50, 'void', ['char']);                      // RmlUIController::ProcessTextInput
const rmlKeyDown = fn(0xeecad0, 'uint8', [P, 'uint8', 'int']);       // Rml::Context::ProcessKeyDown
const rmlKeyUp = fn(0xeecc50, 'uint8', [P, 'uint8', 'int']);         // Rml::Context::ProcessKeyUp
const RML_KEYS = { 8: 0x45, 13: 0x48 };                              // Backspace, Enter
const FOCUS = 0x108, TAG = 0x38;
function rmlFieldFocused() {
    const e = rmlContext().add(FOCUS).readPointer();
    return !e.isNull() && ['input', 'textarea'].includes(str(e.add(TAG)));
}
function typeOne(code) {
    if (!rmlFieldFocused()) sendGui(messages(), GUI_CHAR, code, 1, 0, 0);
    else if (code >= 32) rmlChar(code);
    else { rmlKeyDown(rmlContext(), RML_KEYS[code], 0); rmlKeyUp(rmlContext(), RML_KEYS[code], 0); }
}
async function type(codes) {
    for (const code of codes) await onFrame(() => typeOne(code));
    return codes.length;
}

// ---- Private server only: every address outside loopback fails inside this process.
const blocked = {};
function local(sa) {
    const family = sa.readU16();
    if (family === 2) return sa.add(4).readU8() === 127 || sa.add(4).readU32() === 0;
    if (family !== 23) return true;                                 // not an internet address
    const b = new Uint8Array(sa.add(8).readByteArray(16));
    return b.slice(0, 15).every(v => v === 0) || (b[10] === 255 && b[11] === 255 && b[12] === 127);
}
function noteBlocked(what) { blocked[what] = (blocked[what] || 0) + 1; }
function isRemote(sa) {
    if (sa.isNull() || local(sa)) return false;
    noteBlocked('connect port ' + ((sa.add(2).readU8() << 8) | sa.add(3).readU8()));
    return true;
}
{
    const ws = Process.findModuleByName('ws2_32.dll') || Module.load('ws2_32.dll');
    for (const [name, index] of [['connect', 1], ['WSAConnect', 1], ['sendto', 4], ['WSASendTo', 5]]) {
        Interceptor.attach(ws.getExportByName(name), {
            onEnter(args) { if (isRemote(args[index])) args[0] = ptr(-1); }     // fails with WSAENOTSOCK
        });
    }
    const isLocalName = n => !n || n === 'localhost' || /^127\.|^::1$|^0\.0\.0\.0$/.test(n);
    for (const [name, read] of [['getaddrinfo', p => p.readAnsiString()], ['gethostbyname', p => p.readAnsiString()],
                                ['GetAddrInfoW', p => p.readUtf16String()], ['GetAddrInfoExW', p => p.readUtf16String()]]) {
        Interceptor.attach(ws.getExportByName(name), {
            onEnter(args) {
                const host = args[0].isNull() ? '' : read(args[0]);
                if (isLocalName(host) || host === 'blocked.invalid') return;
                noteBlocked('lookup ' + host);
                this.name = name[0] === 'G' ? Memory.allocUtf16String('blocked.invalid') : Memory.allocUtf8String('blocked.invalid');
                args[0] = this.name;
            }
        });
    }
}

let pending = null, frames = 0, frameThread = 0;
// The game presents through wglSwapBuffers; the gdi32 SwapBuffers export is not always on that path.
Interceptor.attach(Process.getModuleByName('opengl32.dll').getExportByName('wglSwapBuffers'), {
    onEnter() {
        frames++;
        frameThread = Process.getCurrentThreadId();
        onSwap();                                        // play.js
        if (!pending) return;
        const job = pending; pending = null;
        try { job.resolve(job.run()); } catch (e) { job.reject(e); }
    }
});
function onFrame(run) {
    if (pending) return Promise.reject(Error('busy'));
    return new Promise((resolve, reject) => {
        pending = { run, resolve, reject };
        setTimeout(() => { if (pending && pending.run === run) { pending = null; reject(Error('no frame in 5 s')); } }, 5000);
    });
}
rpc.exports = {
    status: () => ({ frames, frameThread, blocked }),
    // Killing the protected process from outside is unreliable; exit from within.
    quit: () => { setTimeout(() => new NativeFunction(
        Process.getModuleByName('kernel32.dll').getExportByName('ExitProcess'), 'void', ['uint'])(0), 100); },
    screen: all => onFrame(() => screen(all)),
    press: (path, id) => onFrame(() => press(path, id)),
    rmlScreen: all => onFrame(() => rmlScreen(all)),
    rmlEvents: () => onFrame(rmlEvents),
    pressNamed,
    type,
};
