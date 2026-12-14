"""Read only recovered inventory geometry from a verified patched native client.

No writes, debugger attachment, pause, injected code, UI control, or credential
access. Supply the explicit verified PID/module base. Offsets are supported by
Windows InventoryComponent constructor1401b6288, OnAdd1401b63d0 and
inventory renderer1401b7178; Android layout is not used.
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
def f32(addr): return struct.unpack('<f',read(addr,4))[0]
try:
    inventory=u64(base+0x40b3b0)
    if not inventory: raise RuntimeError('native inventory GUI unavailable')
    position=u64(inventory+0xd8)
    begin=u64(inventory+0xe0); end=u64(inventory+0xe8)
    count=(end-begin)//12
    if end<begin or (end-begin)%12 or count>4096:
        raise RuntimeError('invalid GUI record vector')
    result={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'pid':pid,'module_base':hex(base),'inventory':hex(inventory),'entity_position_address':hex(position),'entity_position':struct.unpack('<ff',read(position,8)),'gui_record_begin':hex(begin),'gui_record_end':hex(end),'gui_record_count':count,'icon_scale':f32(base+0x40b4f4),'margin':f32(base+0x40b500),'cell_icon_width':f32(base+0x40b504),'viewport_raw_hex':read(base+0x40a530,8).hex(),'records':[]}
    for index in range(count):
        item,x,y=struct.unpack('<iff',read(begin+index*12,12))
        if item in (2,18,32) or x!=0 or y!=0:
            result['records'].append({'index':index,'item':item,'center_x':x,'icon_top_y':y})
    print(json.dumps(result,indent=2))
finally:
    k.CloseHandle(h)
