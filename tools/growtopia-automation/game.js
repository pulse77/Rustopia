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

function property(db,key) {
    const v=variable(db,key);
    if (v.isNull()) return null;
    const data=v.add(16);
    switch(v.readU32()) {
        case 1: return data.readFloat();
        case 3: return [data.readFloat(),data.add(4).readFloat()];
        case 5: return data.readU32();
        case 9: return data.readS32();
        default: return null;
    }
}

function buttons(rows, detailed=false) {
    const find = call(0x06a5e4,P,[P,P]);
    const get = call(0x06a6c8,P,[P,P]);
    const signal = str('OnButtonSelected');
    const disabled = str('disabled');
    const controls = [];
    const reserved = rows.some(r=>/^(LegalMenu|OnlineMenu)$|password|authentication|registration|growidmenu|privacymenu|securitymenu|accountmenu/i.test(r.name));
    const hidden=[];
    const overlay=['OptionsMenu','ConsoleInputBG','PauseMenu'].find(name=>rows.some(r=>r.name===name));
    for (const [index,row] of rows.entries()) {
        const db=row.p.add(0x88);
        hidden[index]=!!hidden[row.parent] || property(db,'visible')===0 || property(db,'alpha')===0;
        const part = row.parts.find(c=>c.name==='Button2D');
        const input=row.parts.find(c=>c.name==='InputTextRender');
        const slider=row.parts.find(c=>/Slider/i.test(c.name));
        const label=row.parts.find(c=>/^(TextRender|TextBoxRender)$/.test(c.name));
        const drag=row.parts.find(c=>c.name==='TouchDrag');
        if (!part && !(detailed && (input || slider || label || drag))) continue;
        const path = [];
        for(let node=row;node;node=rows[node.parent]) path.unshift(node.name);
        const flag=part ? get(part.p.add(0x48),disabled) : NULL;
        const inactive=hidden[index] || (!!overlay && path.includes('GameMenu') && !path.includes(overlay)) ||
            (!flag.isNull() && flag.add(16).readU32()!==0);
        const bound=!!part && !find(db,signal).isNull();
        const identity=JSON.stringify([Process.id,row.p.toString(),index,path]);
        const id=Checksum.compute('sha256',identity).slice(0,24);
        const control={id,index,name:row.name,path,disabled:inactive,bound,reserved};
        if (detailed) {
            control.components=row.parts.map(p=>p.name);
            control.position=property(db,'pos2d');
            control.size=property(db,'size2d');
            if (drag) control.tap_enabled=!!drag.p.add(0x138).readU8();
            if (!reserved) {
                control.checked=property(db,'checked');
                if (slider) {
                    control.progress=property(slider.p.add(0x48),'progress');
                    if (path.includes('OptionsMenu')) {
                        const caption=controls.at(-2)?.label;
                        if (['SFX volume','Music volume','Graphic Detail'].includes(caption))
                            control.label=caption;
                    }
                }
                if (input) {
                    control.max_length=property(input.p.add(0x48),'inputLengthMax');
                    control.editable=!inactive && !property(input.p.add(0x48),'disabled') &&
                        (row.name==='ConsoleInputBox' && path.includes('ConsoleInputBG') ||
                         row.name==='name_input_box' && path.includes('WorldSelectMenu'));
                }
                if (label && !input && !path.some(s=>/console|chat|password|token|email|user|player|DNA ID/i.test(s))) {
                    const v=variable(label.p.add(0x48),'text');
                    if (!v.isNull() && v.readU32()===2 && v.add(48).readU64().toNumber()<=256)
                        control.label=stringAt(v.add(32));
                }
            }
        }
        controls.push(control);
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
    // 21df00 logs the clicked entity via 0999a8 (Windows debug event).
    new NativeFunction(at(0x06a620),'void',[P,P,P],{exceptions:'propagate'})(db,signal,args);
    return {pressed:name};
}

function avatar() {
    const logic = ref(app(),0xb10);
    if (logic.isNull() || ref(logic,0x128).isNull()) throw Error('No world');
    const p = ref(logic,0x180);
    if (p.isNull()) throw Error('No avatar');
    return p;
}

function variable(db,key) {
    return call(0x06a6c8,P,[P,P])(db,str(key));
}

function guestState(rows) {
    const db=app().add(0x1088);
    const setting=(key,type)=>{
        const v=variable(db,key);
        return !v.isNull() && v.readU32()===type ? v.add(16).readS32() : null;
    };
    const name=variable(db,'name');
    const gdpr=setting('GDPR',9), age=setting('player_age',9);
    return {
        title:rows.some(r=>r.name==='MainMenu') && !rows.some(r=>['LegalMenu','OnlineMenu','InitConnection','OptionsMenu'].includes(r.name)),
        saved_guest:setting('tankid_checkbox',5)===0 && !name.isNull() && name.readU32()===2 && name.add(48).readU64().toNumber()>0,
        setup_complete:gdpr>0 && age>0,
        loaded:gdpr===app().add(0x1380).readS32() && age===app().add(0x1384).readS32()
    };
}

function stack(logic,item,amount=1) {
    if (!Number.isInteger(item) || item<1 || item>32767 ||
        !Number.isInteger(amount) || amount<1 || amount>200) throw Error('Invalid stack');
    const record=call(0x289fb4,P,[P,'int'])(logic.add(0x1b0),item);
    if (record.isNull() || record.add(2).readU8()<amount) throw Error('Insufficient stack');
    return record;
}

function selectItem(logic,item) {
    stack(logic,item);
    const gui=at(0x40b3b0).readPointer();
    if (gui.isNull()) throw Error('Inventory unavailable');
    const selected=logic.add(0x1f0);
    const before=selected.readS32();
    if (before!==item) {
        call(0x1a9860,'void',[P,'int'])(logic,item);
        new NativeFunction(at(0x1b6dbc),'void',[P,'int'],{exceptions:'propagate'})(gui,item);
    }
    if (selected.readS32()!==item) throw Error('Selection changed');
    return {before,selected:item};
}

function interact(logic,player,action,{item,x,y}) {
    const world=ref(logic,0x128);
    const w=world.add(0x18).readU32(),h=world.add(0x1c).readU32();
    const tiles=ref(world,0x28);
    if (![x,y].every(Number.isInteger) || x<0 || y<0 || x>=w || y>=h ||
        w*h>1000000 || tiles.isNull() || !tiles.add(w*h*128).equals(ref(world,0x30)))
        throw Error('Invalid target map or coordinates');
    const tile=tiles.add((y*w+x)*128);
    if (tile.add(10).readU8()!==x || tile.add(11).readU8()!==y) throw Error('Tile changed');
    const punch=action==='punch';
    const reach=call(punch?0x1aa994:0x1aa8f4,'float',[P])(logic);
    const dx=x*32+16-(player.add(8).readFloat()+10);
    const dy=y*32+16-(player.add(12).readFloat()+15);
    if (!(reach>=0 && reach<1024 && Math.abs(dx)<=reach+10 && Math.abs(dy)<=reach+15))
        throw Error('Target out of reach');
    stack(logic,item);
    const items=ref(app(),0xb28),end=ref(app(),0xb30);
    const entry=items.add(item*0x378);
    if (items.isNull() || entry.add(0x378).compare(end)>0) throw Error('Missing item metadata');
    const type=entry.add(4).readS32();
    const fg=tile.add(4).readU16(),bg=tile.add(6).readU16();
    if (punch) {
        if (item!==18 || !(fg || bg) || [6,8].includes(fg)) throw Error('Expected breakable tile and fist');
    } else if (action==='plant') {
        if (type!==19 || fg || y+1>=h || !tile.add(w*128+4).readU16())
            throw Error('Expected a seed and clear tile above ground');
    } else {
        if (![6,7,9,11,12,14,16,17,18,21,24,25,29,136].includes(type) ||
            (type===18 ? bg : fg) || (type!==18 && Math.abs(dx)<26 && Math.abs(dy)<31))
            throw Error('Expected ordinary placeable item and empty layer away from player');
    }
    selectItem(logic,item);
    call(0x1a9668,'void',[P,P,'int'])(logic,tile,item);
    return {requested:action,x,y,item,type,reach};
}

function dispatch(action, arg, controller) {
    const rows = tree();
    if (action === 'tree') return snapshot(rows);
    if (action === 'guestState') return guestState(rows);
    if (action === 'guestConnect') {
        const state=guestState(rows);
        if (!state.title || !state.saved_guest || !state.setup_complete)
            throw Error('Requires an already configured guest at the title screen');
        const menu=one(rows,'MainMenu');
        const net=ref(app(),0x1010);
        if (net.isNull() || net.add(0x125).readU8() || rows.some(r=>r.name==='GameMenu' || r.name==='WorldSelectMenu'))
            throw Error('Client not idle');
        // Replay the two saved settings loads from 207ff4 unchanged. Never
        // accept supplied values, synthesize defaults, or edit the profile.
        const db=app().add(0x1088);
        for (const [key,off] of [['GDPR',0x1380],['player_age',0x1384]]) {
            const saved=variable(db,key).add(16).readS32();
            const current=app().add(off).readS32();
            if (saved<=0 || (current>0 && current!==saved)) throw Error('Profile state mismatch');
        }
        for (const [key,off] of [['GDPR',0x1380],['player_age',0x1384]])
            app().add(off).writeS32(variable(db,key).add(16).readS32());
        if (!guestState(rows).loaded) throw Error('Profile changed');
        // Let Windows handle OutputDebugStringA's continuable debug event
        // inside 20a070 instead of translating it into an RPC exception.
        new NativeFunction(at(0x2c3c54),'void',[],{exceptions:'propagate'})();
        call(0x026198,'void',[P,'int','int'])(menu.p,1,0);
        return {requested:'guest'};
    }
    if (action === 'buttons' || action === 'controls') return buttons(rows,action==='controls');
    if (action==='slider' || action==='checkbox') {
        const c=buttons(rows,true).find(c=>c.id===arg.id);
        if (!c || c.disabled || c.reserved || !c.path.includes('OptionsMenu'))
            throw Error('Expected a current Options control');
        const row=rows[c.index];
        if (action==='checkbox') {
            if (!c.bound || ![0,1].includes(c.checked) || !c.name.startsWith('check_') ||
                typeof arg.value!=='boolean') throw Error('Invalid checkbox');
            if (!!c.checked!==arg.value) fire(row);
            return {name:c.name,before:!!c.checked};
        }
        if (!Number.isFinite(arg.value) || arg.value<0 || arg.value>1 || !c.label)
            throw Error('Expected a named Options slider and progress from 0 to 1');
        const v=variable(one(row.parts,'Slider').p.add(0x48),'progress');
        if (v.isNull() || v.readU32()!==1 || ref(v,0x40).isNull())
            throw Error('No native progress listener');
        // Mirror the float Variant setter in 216720, including its change signal.
        if (c.progress!==arg.value) {
            v.add(16).writeFloat(arg.value);
            new NativeFunction(at(0x00b018),'void',[P,P],{exceptions:'propagate'})(ref(v,0x40),v);
        }
        return {name:c.label,before:c.progress};
    }
    if (action === 'setText') {
        const control=buttons(rows,true).find(c=>c.id===arg.id);
        if (!control?.editable || !/^[a-zA-Z0-9 ]{0,32}$/.test(arg.value) ||
            (control.max_length>0 && arg.value.length>control.max_length))
            throw Error('Stale, unsupported or invalid text field');
        const part=one(rows[control.index].parts,'InputTextRender');
        const text=variable(part.p.add(0x48),'text');
        if (text.isNull() || text.readU32()!==2) throw Error('Invalid text variant');
        if (control.name==='ConsoleInputBox' && arg.value && stringAt(text.add(32)))
            throw Error('Draft already occupied');
        call(0x0985f0,'void',[P,P])(text,str(arg.value));
        return {updated:stringAt(text.add(32))===arg.value,field:control.name};
    }
    if (action === 'button') {
        const control=buttons(rows).find(b=>b.id===arg);
        if (!control || control.disabled || !control.bound || control.reserved ||
            /^(Accept|check_tankid)$|password|growid|privacy|security/i.test(control.name))
            throw Error('Stale, disabled, reserved or unsupported button');
        if (control.path.includes('PauseMenu')) {
            if (control.name==='Back') return dispatch('resume','',controller);
            if (control.name==='Quit') throw Error('Use gt_exit_world after resuming');
        }
        if (control.name==='Quit') throw Error('Client shutdown is unsupported');
        if (control.name==='CHAT' && control.path.includes('GameMenu'))
            return dispatch('openChat','',controller);
        if (control.name==='Start' && control.path.includes('WorldSelectMenu'))
            throw Error('Use gt_enter_world for the private TEST fixture');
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
    if (['select','plant','place','punch','drop','walk'].includes(action)) {
        if (rows.some(r=>['PauseMenu','OptionsMenu','DialogMenu'].includes(r.name) ||
            r.name==='ConsoleInputBG')) throw Error('Close overlay first');
        const net=ref(app(),0x1010);
        if (net.isNull() || !net.add(0x125).readU8() || ref(net,0xe8).isNull()) throw Error('Disconnected');
        if (action==='select') return selectItem(logic,arg);
        if (action==='drop') {
            const record=stack(logic,arg.item,arg.amount);
            if ([18,32].includes(arg.item) || (record.add(3).readU8()&1)) throw Error('Cannot drop tool or equipped item');
            // Fixed local fixture command. 28503c leaves the final byte uninitialized,
            // which could silently change a numeric quantity. Use its native copy path.
            const line='action|input\n|text|/drop '+arg.item+' '+arg.amount;
            const bytes=Memory.alloc(line.length+5);
            bytes.writeU32(2);
            bytes.add(4).writeUtf8String(line);
            const packet=call(0x07036c,P,[P,'uint64','uint'])(bytes,line.length+5,1);
            if (packet.isNull()) throw Error('Command allocation failed');
            if (call(0x0705d8,'int',[P,'uint8',P])(ref(net,0xe8),0,packet)!==0)
                throw Error('Drop queue failed');
            return {requested:'drop',item:arg.item,amount:arg.amount};
        }
        if (['plant','place','punch'].includes(action)) return interact(logic,player,action,arg);
    }
    if (action === 'camera') return {zoom:ref(logic,0x138).readFloat()};
    if (action === 'panel' || action === 'toggleInventory') {
        const panel=one(rows,'ItemsParent');
        const handle=one(rows,'InventoryGrab');
        const drag=one(handle.parts,'TouchDrag').p;
        if (rows[handle.parent]!==panel || !ref(drag,0x40).equals(handle.p) ||
            !drag.add(0x138).readU8()) throw Error('Unexpected inventory handle');
        const position=property(panel.p.add(0x88),'pos2d');
        if (!Array.isArray(position)) throw Error('No panel position');
        const state={expanded_target:!!drag.add(0x139).readU8(),y:position[1]};
        if (action==='panel') return state;
        if (rows.some(r=>r.name==='PauseMenu' || r.name==='ConsoleInputBG'))
            throw Error('Close overlay first');
        const args=Memory.alloc(6*0x48);
        args.writeU32(6);
        args.add(8).writePointer(drag);
        call(0x201430,'void',[P])(args);
        return state;
    }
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
    if (action==='walk') {
        const input=at(0x40b4d0).readPointer();
        if (!controller || !ref(controller,8).equals(player) || input.isNull() ||
            input.add(0xe0).readU8() || input.add(0xec).readU8()) throw Error('Controller busy');
        const set=call(0x254c28,'void',[P,'int','uint8']);
        const jump=call(0x24294c,'void',[P,'uint8']);
        const start=tick(), wall=Date.now(), beforeX=player.add(8).readFloat();
        const dir=arg.x>beforeX?1:0,sign=dir?1:-1;
        let lastX=beforeX,lastMove=start,jumpStart=null,jumps=0,braking=false;
        if (Math.abs(arg.x-beforeX)<=4) return {beforeX,x:beforeX,reason:'target',jumps};
        set(controller,0x7a126+dir,1);
        function step() {
            if (!avatar().equals(player) || !ref(controller,8).equals(player)) throw Error('Avatar changed');
            const now=tick(), x=player.add(8).readFloat();
            if (jumpStart!==null && ((now-jumpStart)>>>0)>=90) {jump(player,0);jumpStart=null;}
            if ((x-lastX)*sign>1) {lastMove=now;lastX=x;}
            const stuck=(now-lastMove)>>>0;
            const remaining=(arg.x-x)*sign;
            if (!braking && remaining<=22 && x!==beforeX) {
                set(controller,0x7a126+dir,0);braking=true;
            }
            const reason=remaining<=4?'target':
                ((now-start)>>>0)>=arg.ms || Date.now()-wall>=arg.ms+100?'timeout':
                stuck>500?'blocked':null;
            if (reason) {
                set(controller,0x7a126+dir,0);
                if (jumpStart!==null) jump(player,0);
                return {beforeX,x,reason,jumps};
            }
            if (braking && stuck>75) {
                set(controller,0x7a126+dir,1);braking=false;
            }
            if (!braking && arg.jump && stuck>=120 && jumps<2 && jumpStart===null &&
                player.add(0x184).readU8() && !player.add(0x1d8).readU8()) {
                jump(player,1);jumpStart=now;lastMove=now;jumps++;
            }
            return step;
        }
        return step;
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
            const movement = action==='left' || action==='right' || action==='walk';
            const update = movement && Interceptor.attach(at(0x254e7c), {
                onEnter(args) {
                    if (this.threadId === thread && ref(args[0],8).equals(avatar()) &&
                        ref(args[0].readPointer(),0x10).equals(at(0x254c28))) controller=args[0];
                }
            });
            const hold = action==='walk'?0:action === 'jump' ? 90 : arg;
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
