"""Read only relevant item metadata / dropped objects from the verified patched client.

No writes, injected code, suspend, UI automation, or credential reads. Provide
the explicit verified PID and module base. Windows offsets come from retained
Ghidra functions1400a20d8,1400a6e70,14029e22c,1402b8488.
"""
import ctypes
from ctypes import wintypes
import json
import struct
import sys
import datetime

pid=int(sys.argv[1]); base=int(sys.argv[2],16)
k=ctypes.WinDLL('kernel32',use_last_error=True)
k.OpenProcess.argtypes=[wintypes.DWORD,wintypes.BOOL,wintypes.DWORD]
k.OpenProcess.restype=wintypes.HANDLE
k.ReadProcessMemory.argtypes=[wintypes.HANDLE,ctypes.c_void_p,ctypes.c_void_p,ctypes.c_size_t,ctypes.POINTER(ctypes.c_size_t)]
k.CloseHandle.argtypes=[wintypes.HANDLE]
h=k.OpenProcess(0x1010,False,pid)
if not h: raise ctypes.WinError(ctypes.get_last_error())
def read(addr,size):
    data=(ctypes.c_ubyte*size)(); count=ctypes.c_size_t()
    if not k.ReadProcessMemory(h,addr,data,size,ctypes.byref(count)) or count.value!=size:
        raise ctypes.WinError(ctypes.get_last_error())
    return bytes(data)
def u64(addr): return struct.unpack('<Q',read(addr,8))[0]
try:
    app=u64(base+0x40a730)
    manager=app+0xb20
    catalog=u64(manager+8)
    result={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'pid':pid,'module_base':hex(base),'app':hex(app),'catalog':hex(catalog),'items':[],'objects':[]}
    for item in [2,3,8]:
        row=read(catalog+item*0x378,0xcc)
        result['items'].append({'id':item,'record_address':hex(catalog+item*0x378),'stored_id':struct.unpack_from('<I',row,0)[0],'action':struct.unpack_from('<I',row,4)[0],'texture_type':struct.unpack_from('<I',row,0x64)[0],'seed_base':row[0xc0],'seed_overlay':row[0xc1],'seed_color':hex(struct.unpack_from('<I',row,0xc4)[0]),'seed_overlay_color':hex(struct.unpack_from('<I',row,0xc8)[0])})
    game=u64(app+0xb10)
    world=u64(game+0x128)
    object_map=world+0x48
    sentinel=u64(object_map+0x10)
    node=u64(sentinel)
    result.update(game=hex(game),world=hex(world),object_map=hex(object_map),object_count=u64(object_map+0x18))
    for _ in range(1024):
        if node==sentinel: break
        row=read(node+0x10,0x20)
        result['objects'].append({'address':hex(node+0x10),'x':struct.unpack_from('<f',row,8)[0],'y':struct.unpack_from('<f',row,12)[0],'item':struct.unpack_from('<H',row,16)[0],'amount':row[18],'flags':row[19],'uid':struct.unpack_from('<I',row,20)[0],'spawn_tick':struct.unpack_from('<I',row,24)[0],'pickup_tick':struct.unpack_from('<I',row,28)[0]})
        node=u64(node)
    else: raise RuntimeError('object list did not reach sentinel')
    print(json.dumps(result,indent=2))
finally:
    k.CloseHandle(h)
