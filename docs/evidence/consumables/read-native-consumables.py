"""Scoped read-only samples from an explicitly verified patched 2.994 process.

No writes, injection, debugger, pause, UI or credentials. Call with PID, current
module base, output.jsonl, seconds. Roots/layout: Windows1400a6e70 app+b10,
140246ce0 avatar+33c,140289fb4 inventory+20 linked records; existing
avatar-state.md and OnBuild1400b626c. Image base140000000; use live base+RVA.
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
k.ReadProcessMemory.argtypes = [wintypes.HANDLE, ctypes.c_void_p, ctypes.c_void_p,
                                ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t)]
k.QueryFullProcessImageNameW.argtypes = [wintypes.HANDLE, wintypes.DWORD,
                                        wintypes.LPWSTR, ctypes.POINTER(wintypes.DWORD)]
k.CloseHandle.argtypes = [wintypes.HANDLE]
h = k.OpenProcess(0x1010, False, pid)
if not h:
    raise ctypes.WinError(ctypes.get_last_error())

def read(address, size):
    if address < 0x10000 or not 0 < size <= 4096:
        raise ValueError('invalid scoped read')
    data = (ctypes.c_ubyte * size)()
    count = ctypes.c_size_t()
    if not k.ReadProcessMemory(h, address, data, size, ctypes.byref(count)) or count.value != size:
        raise ctypes.WinError(ctypes.get_last_error())
    return bytes(data)

def unpack(fmt, address):
    return struct.unpack(fmt, read(address, struct.calcsize(fmt)))

def pointer(address):
    return unpack('<Q', address)[0]

try:
    name, length = ctypes.create_unicode_buffer(32768), wintypes.DWORD(32768)
    if not k.QueryFullProcessImageNameW(h, 0, name, ctypes.byref(length)):
        raise ctypes.WinError(ctypes.get_last_error())
    expected = Path(__file__).resolve().parents[3] / 'gameFiles/patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe'
    if Path(name.value).resolve() != expected.resolve():
        raise RuntimeError('process is not the approved reference executable')
    if read(base, 2) != b'MZ':
        raise RuntimeError('invalid supplied runtime module base')
    with output.open('x', encoding='utf-8') as stream:
        def emit(record):
            stream.write(json.dumps(record, separators=(',', ':')) + '\n')
            stream.flush()
        app = pointer(base + 0x40a730)
        catalog = pointer(app + 0xb20 + 8)
        game = pointer(app + 0xb10)
        metadata = []
        for item in [3, 228, 822, 1404]:
            address = catalog + item * 0x378
            stored_id, action = unpack('<II', address)
            if stored_id != item:
                raise RuntimeError('catalog ID/stride mismatch')
            metadata.append({'id': item, 'address': hex(address), 'action': action})
        emit({'kind': 'identity', 'utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
              'pid': pid, 'path': name.value, 'module_base': hex(base),
              'static_image_base': '0x140000000', 'app_rva': '0x40a730',
              'app': hex(app), 'game': hex(game), 'catalog': hex(catalog), 'metadata': metadata})
        start, previous = time.monotonic(), None
        while time.monotonic() - start < seconds:
            game = pointer(pointer(base + 0x40a730) + 0xb10)
            avatar = pointer(game + 0x180)
            world = pointer(game + 0x128)
            inventory = game + 0x1b0
            sentinel = pointer(inventory + 0x20)
            node = pointer(sentinel)
            stacks = {}
            for _ in range(256):
                if node == sentinel:
                    break
                item, quantity, flags = unpack('<HBB', node + 0x10)
                if item in (3, 228, 822, 1404):
                    stacks[item] = [quantity, flags]
                node = pointer(node)
            else:
                raise RuntimeError('inventory list exceeds native stack limit')
            position = unpack('<ff', avatar + 8)
            tilemap = world + 0x10  # Windows1401b4bb8 /1401a89d8
            width, height = unpack('<II', tilemap + 8)
            if not (0 < width <= 256 and 0 < height <= 256):
                raise RuntimeError('world dimensions invalid')
            tiles = pointer(tilemap + 0x18)
            nearby = []
            cx, cy = int(position[0] // 32), int(position[1] // 32)
            for y in range(max(0, cy-3), min(height, cy+4)):
                for x in range(max(0, cx-3), min(width, cx+4)):
                    row = tiles + (y * width + x) * 0x80
                    foreground, background, flags = unpack('<HHH', row + 4)
                    nearby.append([x, y, foreground, background, flags])
            record = {'kind': 'sample', 'game': hex(game), 'avatar': hex(avatar),
                      'world': hex(world), 'selected': unpack('<I', game + 0x1f0)[0],
                      'position': position, 'inventory': stacks,
                      'pose': read(avatar + 0x3c8 + 0x1294, 1)[0],
                      'build_item': unpack('<I', avatar + 0x224)[0],
                      'action_tile': unpack('<II', avatar + 0x178), 'nearby_tiles': nearby}
            if record != previous:
                emit(dict(record, utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                          elapsed=time.monotonic()-start))
                previous = record
            time.sleep(0.02)
    print(str(output.resolve()))
finally:
    k.CloseHandle(h)
