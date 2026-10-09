"""Read-only game-focused OS key and native player/camera polling.

Stream samples so interruptions preserve already-recorded data. This reads key
states; it never injects inputs. Physical key states are not proof of arcade-event
delivery. Retain both for a future synchronized event trace.
"""
import ctypes
from ctypes import wintypes
import importlib.util
import json
from pathlib import Path
import struct
import sys
import time

ROOT=Path(__file__).resolve().parents[3]
spec=importlib.util.spec_from_file_location('reference_reader',ROOT/'docs/avatar-parity-research/evidence/integration/poll_reference.py')
reader=importlib.util.module_from_spec(spec);spec.loader.exec_module(reader)
K32=reader.K32
U32=ctypes.WinDLL('user32',use_last_error=True)
U32.GetForegroundWindow.restype=wintypes.HWND
U32.GetWindowThreadProcessId.argtypes=[wintypes.HWND,ctypes.POINTER(wintypes.DWORD)]
U32.GetAsyncKeyState.argtypes=[ctypes.c_int];U32.GetAsyncKeyState.restype=ctypes.c_short
KEYS={'A':0x41,'D':0x44,'W':0x57,'S':0x53,'Space':0x20,'Left':0x25,'Right':0x27,'Up':0x26}

def main():
    out=Path(sys.argv[1]).resolve()
    assert out.is_relative_to((ROOT/'title-client/validation').resolve())
    session=json.loads((out/'session.json').read_text())
    pid=session['processes']['client']
    snap=K32.CreateToolhelp32Snapshot(0x18,pid)
    mod=reader.Module();mod.size=ctypes.sizeof(mod)
    if not K32.Module32FirstW(snap,ctypes.byref(mod)):raise ctypes.WinError(ctypes.get_last_error())
    K32.CloseHandle(snap)
    assert mod.name=='Growtopia.debuggable.exe'
    handle=K32.OpenProcess(0x10|0x400,False,pid)
    if not handle:raise ctypes.WinError(ctypes.get_last_error())
    def read(addr,n):
        b=ctypes.create_string_buffer(n);got=ctypes.c_size_t()
        if not K32.ReadProcessMemory(handle,addr,b,n,ctypes.byref(got)) or got.value!=n:raise ctypes.WinError(ctypes.get_last_error())
        return b.raw
    def pointer(addr):return struct.unpack('<Q',read(addr,8))[0]
    def scalar(b,o):
        f=struct.unpack_from('<4f',b,o)
        return f[0]-f[3]*0.5
    name=sys.argv[2];duration=float(sys.argv[3]) if len(sys.argv)>3 else 120
    target=out/(name+'.jsonl');assert not target.exists()
    start=time.perf_counter();count=0
    try:
        with target.open('w',encoding='utf-8',buffering=1) as stream:
            stream.write(json.dumps({'kind':'header','pid':pid,'module_base':hex(mod.base),'label':name,
                                     'start_utc':time.strftime('%Y-%m-%dT%H:%M:%SZ',time.gmtime()),
                                     'method':'read-only asynchronous ~100Hz polling; physical keys only when reference foreground'})+'\n')
            while time.perf_counter()-start<duration and not (out/(name+'.stop')).exists():
                item={'kind':'sample','t':time.perf_counter()-start}
                foreground_pid=wintypes.DWORD()
                U32.GetWindowThreadProcessId(U32.GetForegroundWindow(),ctypes.byref(foreground_pid))
                item['focused']=foreground_pid.value==pid
                item['keys']={k:bool(U32.GetAsyncKeyState(v)&0x8000) for k,v in KEYS.items()} if item['focused'] else {}
                app=pointer(mod.base+0x40a730);game=pointer(app+0xb10) if app else 0
                avatar=pointer(game+0x180) if game else 0;renderer=pointer(game+0x130) if game else 0
                item['avatar']=hex(avatar)
                if app:
                    timing=read(app+0x2ec,0x24)
                    item['tick']=struct.unpack_from('<I',timing,0)[0]
                    item['dt_ms']=struct.unpack_from('<I',timing,0x1c)[0]
                if avatar:
                    b=read(avatar,0x290)
                    item.update(pos=struct.unpack_from('<2f',b,8),size=struct.unpack_from('<2f',b,0x10),
                                remainder=struct.unpack_from('<2f',b,0x134),vx=scalar(b,0x18c),vy=scalar(b,0x19c),
                                grounded=b[0x184],pending=b[0x1ad],held=b[0x1d8],gravity=scalar(b,0x250),
                                acceleration=scalar(b,0x260),speed_cap=scalar(b,0x270),
                                flags=struct.unpack_from('<2I',b,0x230),mode=struct.unpack_from('<I',b,0x1e0)[0],
                                animation=read(avatar+0x165c,1)[0],input_gate=struct.unpack('<i',read(avatar+0x1bdc,4))[0])
                    controller=struct.unpack_from('<Q',b,0x1c0)[0]
                    if controller:item['controller_timestamps']=struct.unpack('<6I',read(controller+0x18,24))
                if renderer:
                    c=read(renderer+0x78,0x40)
                    item['camera']={k:struct.unpack_from('<2f',c,o) for k,o in [('origin',0x10),('target',0x18),('scale',0x20),('viewport',0x30),('span',0x38)]}
                    item['ui_edges']=struct.unpack('<2f',read(mod.base+0x40b598,8))
                stream.write(json.dumps(item,separators=(',',':'))+'\n');count+=1
                time.sleep(0.01)
    finally:K32.CloseHandle(handle)
    print(json.dumps({'file':str(target),'samples':count}))

if __name__=='__main__':main()
