"""Read-only 2.994 particle sampler. PID/base are explicitly supplied, never reused.

Layout proven by Windows1401b4b9c,140199ef4,14019a410 and14015f718.
No writes, injection, pause, debugger, UI or credential access.
"""
import ctypes
from ctypes import wintypes
import datetime
import json
from pathlib import Path
import struct
import sys
import time

pid, base = int(sys.argv[1]), int(sys.argv[2], 16)
output, seconds = Path(sys.argv[3]), float(sys.argv[4])
k = ctypes.WinDLL('kernel32', use_last_error=True)
k.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
k.OpenProcess.restype = wintypes.HANDLE
k.ReadProcessMemory.argtypes = [wintypes.HANDLE, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t)]
k.QueryFullProcessImageNameW.argtypes = [wintypes.HANDLE,wintypes.DWORD,wintypes.LPWSTR,ctypes.POINTER(wintypes.DWORD)]
k.CloseHandle.argtypes = [wintypes.HANDLE]
h = k.OpenProcess(0x1010, False, pid)
if not h:
    raise ctypes.WinError(ctypes.get_last_error())

def read(address, size):
    if address < 0x10000 or not 0 < size <= 4096:
        raise ValueError('scoped read bounds')
    data = (ctypes.c_ubyte * size)()
    count = ctypes.c_size_t()
    if not k.ReadProcessMemory(h,address,data,size,ctypes.byref(count)) or count.value != size:
        raise ctypes.WinError(ctypes.get_last_error())
    return bytes(data)

def unpack(fmt, address):
    return struct.unpack(fmt,read(address,struct.calcsize(fmt)))

def ptr(address):
    return unpack('<Q',address)[0]

try:
    name, length = ctypes.create_unicode_buffer(32768), wintypes.DWORD(32768)
    if not k.QueryFullProcessImageNameW(h,0,name,ctypes.byref(length)):
        raise ctypes.WinError(ctypes.get_last_error())
    expected = Path(__file__).resolve().parents[3] / 'gameFiles/patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe'
    if Path(name.value).resolve() != expected.resolve():
        raise RuntimeError('unexpected reference executable')
    if read(base,2) != b'MZ':
        raise RuntimeError('invalid current module base')
    with output.open('x',encoding='utf-8') as stream:
        def emit(value):
            stream.write(json.dumps(value,separators=(',',':'))+'\n')
            stream.flush()
        emit({'kind':'identity','utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),
              'pid':pid,'path':name.value,'module_base':hex(base),
              'static_image_base':'0x140000000','app_global_rva':'0x40a730',
              'layout':{'game_renderer':0x130,'renderer_particle_system':200,
                        'pool_count':0,'pool_pointer':8,'particle_stride':64}})
        start, previous = time.monotonic(), None
        while time.monotonic()-start < seconds:
            app = ptr(base+0x40a730)
            game = ptr(app+0xb10)
            renderer = ptr(game+0x130)
            system = renderer+200
            count = unpack('<I',system)[0]
            pool = ptr(system+8)
            if count != 512 or pool < 0x10000:
                raise RuntimeError('unexpected native particle pool bounds')
            active, type_counts = [], {}
            # Read each bounded4KiB page, retaining only active known particle records.
            for first in range(0,count,64):
                raw = read(pool+first*64,4096)
                for offset in range(0,len(raw),64):
                    record = raw[offset:offset+64]
                    kind = struct.unpack_from('<I',record,8)[0]
                    type_counts[kind] = type_counts.get(kind,0)+1
                    if kind not in (1,35):
                        continue
                    x,y,vx,vy,angle,scale,aux,remaining = struct.unpack_from('<8f',record,12)
                    active.append({'slot':first+offset//64,'type':kind,'position':[x,y],
                                   'velocity':[vx,vy],'angle':angle,'scale':scale,'aux':aux,
                                   'remaining':remaining,'frame':struct.unpack_from('<I',record,52)[0],
                                   'priority':record[60],'raw_hex':record.hex()})
            sample = {'game':hex(game),'renderer':hex(renderer),'system':hex(system),
                      'pool':hex(pool),'count':count,'selected':unpack('<I',game+0x1f0)[0],
                      'type_counts':type_counts,'known_active':active}
            if sample != previous:
                emit(dict(sample,kind='sample',elapsed=time.monotonic()-start,
                          utc=datetime.datetime.now(datetime.timezone.utc).isoformat()))
                previous=sample
            time.sleep(0.01)
    print(str(output.resolve()))
finally:
    k.CloseHandle(h)
