"""Read-only samples of the owned patched client's verified player fields.

Polling is asynchronous and cannot establish per-instruction update order.
No process writes, injections, account fields, or gameplay implementation.
"""
import ctypes
from ctypes import wintypes
import json
from pathlib import Path
import struct
import sys
import time

K32 = ctypes.WinDLL('kernel32', use_last_error=True)
K32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
K32.OpenProcess.restype = wintypes.HANDLE
K32.CloseHandle.argtypes = [wintypes.HANDLE]
K32.ReadProcessMemory.argtypes = [wintypes.HANDLE, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t)]
K32.CreateToolhelp32Snapshot.argtypes = [wintypes.DWORD, wintypes.DWORD]
K32.CreateToolhelp32Snapshot.restype = wintypes.HANDLE

class Module(ctypes.Structure):
    _fields_ = [('size',wintypes.DWORD),('module_id',wintypes.DWORD),('pid',wintypes.DWORD),
                ('global_usage',wintypes.DWORD),('usage',wintypes.DWORD),('base',ctypes.c_void_p),
                ('base_size',wintypes.DWORD),('module',wintypes.HMODULE),
                ('name',wintypes.WCHAR*256),('path',wintypes.WCHAR*260)]

K32.Module32FirstW.argtypes = [wintypes.HANDLE, ctypes.POINTER(Module)]

def main():
    out = Path(sys.argv[1]).resolve()
    session = json.loads((out/'session.json').read_text())
    pid = session['processes']['client']
    snap = K32.CreateToolhelp32Snapshot(0x18,pid)
    entry = Module(); entry.size=ctypes.sizeof(entry)
    if not K32.Module32FirstW(snap,ctypes.byref(entry)): raise ctypes.WinError(ctypes.get_last_error())
    K32.CloseHandle(snap)
    assert entry.name == 'Growtopia.debuggable.exe'
    handle = K32.OpenProcess(0x10|0x400,False,pid)
    if not handle: raise ctypes.WinError(ctypes.get_last_error())
    def read(addr,n):
        b=ctypes.create_string_buffer(n); got=ctypes.c_size_t()
        if not K32.ReadProcessMemory(handle,addr,b,n,ctypes.byref(got)) or got.value!=n:
            raise ctypes.WinError(ctypes.get_last_error())
        return b.raw
    def pointer(addr): return struct.unpack('<Q',read(addr,8))[0]
    def scalar(b,o):
        values=struct.unpack_from('<4f',b,o)
        return {'encoded':values,'effective':values[0]-values[3]*0.5}
    target=out/(sys.argv[2]+'.json')
    assert not target.exists()
    duration=float(sys.argv[3]) if len(sys.argv)>3 else 0
    start=time.perf_counter(); samples=[]
    try:
        while True:
            record={'t':time.perf_counter()-start}
            app=pointer(entry.base+0x40a730)
            game=pointer(app+0xb10) if app else 0
            avatar=pointer(game+0x180) if game else 0
            renderer=pointer(game+0x130) if game else 0
            record.update(app=hex(app),game=hex(game),avatar=hex(avatar),renderer=hex(renderer))
            record['ui_boundaries']=struct.unpack('<2f',read(entry.base+0x40b598,8))
            if app:
                timing=read(app+0x2ec,0x24)
                record['timing']={'tick':struct.unpack_from('<I',timing,0)[0],
                                  'delta_ms':struct.unpack_from('<I',timing,0x1c)[0],
                                  'scale_unconfirmed_units':struct.unpack_from('<f',timing,0x20)[0]}
            if avatar:
                b=read(avatar,0x290)
                record.update(position=struct.unpack_from('<2f',b,8),size=struct.unpack_from('<2f',b,0x10),
                              remainder=struct.unpack_from('<2f',b,0x134),
                              vx=scalar(b,0x18c),vy=scalar(b,0x19c),gravity=scalar(b,0x250),
                              acceleration=scalar(b,0x260),speed_cap=scalar(b,0x270),
                              grounded=b[0x184],pending_jump=b[0x1ad],held_jump=b[0x1d8],
                              mode=struct.unpack_from('<I',b,0x1e0)[0],state=struct.unpack_from('<2I',b,0x230),
                              controller=hex(struct.unpack_from('<Q',b,0x1c0)[0]),
                              receiver=hex(struct.unpack_from('<Q',b,0x1c8)[0]),
                              sender=hex(struct.unpack_from('<Q',b,0x1d0)[0]))
                pose=read(avatar+0x1654,0x10)
                record['visual_position_special']=struct.unpack_from('<2f',pose,0)
                record['animation_state']=pose[8]
                record['input_gate']=struct.unpack('<i',read(avatar+0x1bdc,4))[0]
                record['jump_count']=struct.unpack_from('<I',b,0x174)[0]
            if renderer:
                c=read(renderer+0x78,0x40)
                record['camera']={name:struct.unpack_from('<2f',c,off) for name,off in
                                  [('position',0x10),('target',0x18),('scale',0x20),('offset',0x28),('viewport',0x30),('span',0x38)]}
            samples.append(record)
            if time.perf_counter()-start>=duration: break
            time.sleep(0.01)
    finally:
        K32.CloseHandle(handle)
        target.write_text(json.dumps({'pid':pid,'module':entry.name,'module_base':hex(entry.base),
                                     'method':'ReadProcessMemory asynchronous polling ~100Hz; no breakpoints',
                                     'label':sys.argv[2],'samples':samples},indent=2))
    print(json.dumps({'file':str(target),'samples':len(samples),'last':samples[-1] if samples else None}))

if __name__=='__main__': main()
