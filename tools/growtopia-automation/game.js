// Windows 2.994 only. Dispatch once at the owned window thread's presentation boundary.
'use strict';
const game = Process.mainModule;
const base = game.base;
const at = rva => base.add(rva);
const ref = (p, off) => p.add(off).readPointer();
const app = () => at(0x40a730).readPointer();
const tick = () => app().add(0x2ec).readU32();
function stringAt(p) {
    const n = p.add(16).readU64().toNumber();
    const cap = p.add(24).readU64().toNumber();
    if (cap < n || n > 256) throw Error('Invalid UI name');
    return n ? (cap > 15 ? p.readPointer() : p).readAnsiString(n) : '';
}

function walkList(head, visit) {
    let count = 0;
    for (let p = head.readPointer(); !p.equals(head); p = p.readPointer()) {
        if (++count > 1024) throw Error('Unbounded UI list');
        visit(ref(p,16));
    }
}

function tree() {
    const rows = [];
    function visit(p, parent, depth) {
        if (depth > 48 || rows.length > 2048) throw Error('Unbounded UI tree');
        if (p.add(0x120).readU8()) return;
        const row = {p, parent, name:stringAt(p.add(0x48)), parts:[]};
        const index = rows.push(row)-1;
        walkList(ref(p,0x78), c => row.parts.push({p:c,name:stringAt(c.add(0x20))}));
        walkList(ref(p,0x68), child => visit(child, index, depth+1));
    }
    visit(app().add(0x908), -1, 0);
    return rows;
}

function snapshot(rows) {
    return rows.map(r=>({name:r.name,parent:r.parent,components:r.parts.map(c=>c.name)}));
}

const call = (rva, ret, args) => new NativeFunction(at(rva), ret, args);
const P = 'pointer';
// Short strings are inline. Longer borrowed buffers must stay alive for the
// whole call and must never be passed to a consuming routine.
function str(value) {
    const s = Memory.alloc(32 + value.length + 1);
    if (value.length > 15) {
        s.add(32).writeUtf8String(value);
        s.writePointer(s.add(32));
    } else s.writeUtf8String(value);
    s.add(16).writeU64(value.length);
    s.add(24).writeU64(Math.max(15, value.length));
    return s;
}

function one(rows,name) {
    const matches = rows.filter(r=>r.name===name);
    if (matches.length !== 1) throw Error('Expected one active '+name);
    return matches[0];
}

function press(rows,name,parent) {
    const button = one(rows.filter(r=>rows[r.parent]?.name===parent),name);
    return fire(button);
}

function buttons(rows) {
    const find = call(0x06a5e4,P,[P,P]);
    const get = call(0x06a6c8,P,[P,P]);
    const signal = str('OnButtonSelected');
    const disabled = str('disabled');
    const controls = [];
    const reserved = rows.some(r=>/^(LegalMenu|OnlineMenu)$|password|authentication|registration|growidmenu/i.test(r.name));
    for (const [index,row] of rows.entries()) {
        const part = row.parts.find(c=>c.name==='Button2D');
        if (!part) continue;
        const path = [];
        for(let node=row;node;node=rows[node.parent]) path.unshift(node.name);
        const flag=get(part.p.add(0x48),disabled);
        const inactive=!flag.isNull() && flag.add(16).readU32()!==0;
        const bound=!find(row.p.add(0x88),signal).isNull();
        const identity=JSON.stringify([Process.id,row.p.toString(),index,path]);
        const id=Checksum.compute('sha256',identity).slice(0,24);
        controls.push({id,index,name:row.name,path,disabled:inactive,bound,reserved});
    }
    return controls;
}

function fire(button) {
    const name=button.name;
    one(button.parts,'Button2D');
    const db = button.p.add(0x88);
    const signal = str('OnButtonSelected');
    if (call(0x06a5e4,P,[P,P])(db,signal).isNull()) throw Error('Missing button callback');
    const args = Memory.alloc(6*0x48);
    args.writeU32(3); // vec2
    args.add(0x48).writeU32(6); // entity
    args.add(0x50).writePointer(button.p);
    call(0x06a620,'void',[P,P,P])(db,signal,args);
    return {pressed:name};
}

function avatar() {
    const logic = ref(app(),0xb10);
    if (logic.isNull() || ref(logic,0x128).isNull()) throw Error('No world');
    const p = ref(logic,0x180);
    if (p.isNull()) throw Error('No avatar');
    return p;
}

function dispatch(action, arg, controller) {
    const rows = tree();
    if (action === 'tree') return snapshot(rows);
    if (action === 'buttons') return buttons(rows);
    if (action === 'button') {
        const control=buttons(rows).find(b=>b.id===arg);
        if (!control || control.disabled || !control.bound || control.reserved ||
            /^(Quit|Accept|check_tankid)$|password|growid|privacy|security/i.test(control.name))
            throw Error('Stale, disabled, reserved or unsupported button');
        return fire(rows[control.index]);
    }
    if (action === 'worldName') {
        avatar();
        return stringAt(ref(ref(app(),0xb10),0x128).add(0x68));
    }
    if (action === 'options') return press(rows,'Options','MainMenu');
    if (action === 'play') {
        one(rows,'MainMenu');
        const online = one(rows,'Online');
        one(online.parts,'Button2D');
        call(0x207ff4,'void',[P])(online.p);
        return {pressed:'Online'};
    }
    if (action === 'join') {
        one(rows,'WorldSelectMenu');
        if (arg !== 'TEST') throw Error('Private TEST fixture only');
        call(0x231974,'void',[P])(str(arg));
        return {requested:arg};
    }
    const player = avatar();
    const logic = ref(app(),0xb10);
    if (stringAt(ref(logic,0x128).add(0x68)).toUpperCase() !== 'TEST')
        throw Error('Expected TEST');
    one(rows,'GameMenu');
    if (action === 'resume') {
        call(0x21dd18,'void',[P])(one(rows,'PauseMenu').p);
        return {closing:'PauseMenu'};
    }
    if (action === 'exit') {
        const net = ref(app(),0x1010);
        if (net.isNull() || !net.add(0x125).readU8() || ref(net,0xe8).isNull())
            throw Error('Disconnected');
        if (rows.some(r=>r.name==='PauseMenu' || r.name==='ConsoleInputBG'))
            throw Error('Close overlay before exiting');
        call(0x28503c,'void',['int',P,P])(3,str('action|quit_to_exit'),ref(net,0xe8));
        return {requested:'exit'};
    }
    if (action === 'closeChat') {
        one(rows,'ConsoleInputBG');
        call(0x1deec0,'void',[])();
        return {closed:true};
    }
    if (rows.some(r=>r.name==='PauseMenu')) throw Error('Pause menu open');
    if (action === 'chat') {
        if (!/^[A-Za-z0-9][A-Za-z0-9 .,!?'-]{0,47}$/.test(arg)) throw Error('Plain chat only');
        const box = one(rows,'ConsoleInputBox');
        const input = one(box.parts,'InputTextRender').p;
        const text = call(0x06a6c8,P,[P,P])(input.add(0x48),str('text'));
        if (text.isNull() || text.readU32()!==2 || stringAt(text.add(32))!=='')
            throw Error('Draft not empty or invalid');
        call(0x0985f0,'void',[P,P])(text,str(arg));
        if (stringAt(text.add(32))!==arg) throw Error('Draft changed');
        const args = Memory.alloc(6*0x48);
        args.writeU32(6);
        args.add(8).writePointer(input);
        call(0x1dfbdc,'void',[P])(args);
        return {submitted:true,terminator_checked:chatObserved};
    }
    if (rows.some(r=>r.name==='ConsoleInputBG')) throw Error('Chat editor open');
    if (action === 'openChat') {
        call(0x1df008,P,[])();
        return {opened:true};
    }
    if (action === 'pause') return press(rows,'MENU','GameMenu');
    if (action === 'zoom') {
        if (!Number.isInteger(arg) || !arg || Math.abs(arg)>8) throw Error('Invalid steps');
        const scale = ref(logic,0x138);
        const before = scale.readFloat();
        const adjust = call(0x1bc4b4,'void',[P,'float','uint8']);
        for (let i=0; i<Math.abs(arg); ++i) adjust(NULL,0.1,arg<0 ? 1 : 0);
        return {before,zoom:scale.readFloat()};
    }
    if (action === 'left' || action === 'right') {
        if (!Number.isInteger(arg) || arg < 20 || arg > 1500) throw Error('Invalid duration');
        const dir = action === 'left' ? 0 : 1;
        const input = at(0x40b4d0).readPointer();
        if (!controller || !ref(controller,8).equals(player) ||
            input.isNull() || input.add(0xe0+dir*12).readU8())
            throw Error('Direction unavailable');
        const set = call(0x254c28,'void',[P,'int','uint8']);
        const beforeX = player.add(8).readFloat();
        set(controller,0x7a126+dir,1);
        return () => {
            if (!avatar().equals(player) || !ref(controller,8).equals(player)) throw Error('Avatar changed');
            set(controller,0x7a126+dir,0);
            return {beforeX,x:player.add(8).readFloat()};
        };
    }
    if (action === 'jump') {
        if (player.add(0x1d8).readU8()) throw Error('Already jumping');
        const set = call(0x24294c,'void',[P,'uint8']);
        const beforeY = player.add(12).readFloat();
        set(player,1);
        return () => {
            if (!avatar().equals(player)) throw Error('Avatar changed');
            set(player,0);
            return {beforeY,y:player.add(12).readFloat(),grounded:!!player.add(0x184).readU8()};
        };
    }
    throw Error('Unknown action');
}

let chatObserved = false;
function observeChat(thread,arg) {
        // 28503c allocates text.length + 5 but only copies type and text.
        // Initialize the spare terminator only on this exact outgoing TEST line.
        const expected = 'action|input\n|text|' + arg;
        
        
        const send = Interceptor.attach(at(0x0705d8), {
            onEnter(params) {
                if (this.threadId !== thread || chatObserved || (params[1].toInt32() & 255) !== 0) return;
                const packet = params[2];
                if (packet.add(0x18).readU64().toNumber() !== expected.length+5) return;
                const data = ref(packet,0x10);
                if (data.readU32() !== 2 || data.add(4).readUtf8String(expected.length) !== expected) return;
                data.add(4+expected.length).writeU8(0);
                chatObserved = true;
            }
        });
        return send;
}

rpc.exports = {
    execute(expectedBase, thread, action, arg) {
        if (game.name.toLowerCase() !== 'growtopia.debuggable.exe' ||
            !base.equals(ptr(expectedBase))) throw Error('Unexpected executable');
        const present = Process.getModuleByName('gdi32.dll').getExportByName('SwapBuffers');
        return new Promise((resolve,reject)=>{
            let done = false, release = null, start, wallStart;
            let controller;
            const chat = action==='chat' && observeChat(thread,arg);
            const movement = action==='left' || action==='right';
            const update = movement && Interceptor.attach(at(0x254e7c), {
                onEnter(args) {
                    if (this.threadId === thread && ref(args[0],8).equals(avatar()) &&
                        ref(args[0].readPointer(),0x10).equals(at(0x254c28))) controller=args[0];
                }
            });
            const hold = action === 'jump' ? 90 : arg;
            const timer = setTimeout(()=>{
                done = true;
                hook.detach();
                if (update) update.detach();
                if (chat) chat.detach();
                reject(Error(release ? 'Game thread stalled during hold; release unconfirmed' : 'No matching game frame'));
            },2500);
            const hook = Interceptor.attach(present, {
                onEnter() {
                    if (done || this.threadId !== thread) return;
                    if (movement && !controller) return;
                    try {
                        if (release && ((tick()-start)>>>0)<hold && Date.now()-wallStart<hold+250) return;
                        if (!release) {start = tick(); wallStart=Date.now();}
                        const result = release ? release() : dispatch(action,arg,controller);
                        if (typeof result === 'function') {release = result; return;}
                        done = true;
                        resolve({start,tick:tick(),result});
                    } catch (e) {done = true; reject(Error(e.stack || String(e)));}
                    finally {if (done) {clearTimeout(timer); hook.detach(); if(update) update.detach(); if(chat) chat.detach();}}
                }
            });
        });
    }
};
