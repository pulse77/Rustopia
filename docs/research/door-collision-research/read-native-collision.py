"""Focused read-only Windows probe; verifies PID/path/module base on every run.

Windows provenance:1401a9618,1401b4bb8,14028e780,1402928b8,1402972f0.
No writes, code injection, suspension, account UI or credential reads.
"""
import argparse
import ctypes as c
from ctypes import wintypes as w
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import struct
import time

class Module(c.Structure):
    _fields_=[('size',w.DWORD),('module_id',w.DWORD),('pid',w.DWORD),('global_usage',w.DWORD),
              ('usage',w.DWORD),('base',c.c_void_p),('base_size',w.DWORD),('handle',w.HMODULE),
              ('name',w.WCHAR*256),('path',w.WCHAR*260)]

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('pid',type=int)
    parser.add_argument('output',type=Path)
    parser.add_argument('--duration',type=float,default=0)
    parser.add_argument('--tile',action='append',default=[],help='additional bounded X,Y tile to capture')
    args=parser.parse_args()
    if not 0<=args.duration<=30: raise ValueError('duration must be 0..30 seconds')
    additional_tiles=[]
    for value in args.tile:
        xy=tuple(map(int,value.split(',')))
        if len(xy)!=2 or not (0<=xy[0]<100 and 0<=xy[1]<60): raise ValueError('tile must be X,Y inside TEST')
        additional_tiles.append(xy)
    if len(additional_tiles)>32: raise ValueError('too many additional tiles')
    k=c.WinDLL('kernel32',use_last_error=True)
    k.OpenProcess.argtypes=[w.DWORD,w.BOOL,w.DWORD];k.OpenProcess.restype=w.HANDLE
    k.CloseHandle.argtypes=[w.HANDLE]
    k.QueryFullProcessImageNameW.argtypes=[w.HANDLE,w.DWORD,w.LPWSTR,c.POINTER(w.DWORD)]
    k.CreateToolhelp32Snapshot.argtypes=[w.DWORD,w.DWORD];k.CreateToolhelp32Snapshot.restype=w.HANDLE
    k.Module32FirstW.argtypes=[w.HANDLE,c.POINTER(Module)];k.Module32NextW.argtypes=[w.HANDLE,c.POINTER(Module)]
    k.ReadProcessMemory.argtypes=[w.HANDLE,c.c_void_p,c.c_void_p,c.c_size_t,c.POINTER(c.c_size_t)]
    h=k.OpenProcess(0x1010,False,args.pid)
    if not h: raise c.WinError(c.get_last_error())
    try:
        path=c.create_unicode_buffer(32768);length=w.DWORD(len(path))
        if not k.QueryFullProcessImageNameW(h,0,path,c.byref(length)):raise c.WinError(c.get_last_error())
        expected=Path(__file__).resolve().parents[2]/'gameFiles/patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe'
        if Path(path.value).resolve()!=expected.resolve():raise RuntimeError('PID is not the approved reference executable')
        snap=k.CreateToolhelp32Snapshot(0x18,args.pid)
        if snap==c.c_void_p(-1).value:raise c.WinError(c.get_last_error())
        try:
            entry=Module();entry.size=c.sizeof(entry);found=k.Module32FirstW(snap,c.byref(entry));base=None
            while found:
                if Path(entry.path).resolve()==expected.resolve():base=entry.base;size=entry.base_size;break
                found=k.Module32NextW(snap,c.byref(entry))
            if base is None:raise RuntimeError('approved module not found')
        finally:k.CloseHandle(snap)
        def read(address,size):
            if not address or not 0<size<=65536:raise RuntimeError('invalid bounded read')
            data=(c.c_ubyte*size)();got=c.c_size_t()
            if not k.ReadProcessMemory(h,address,data,size,c.byref(got)) or got.value!=size:raise c.WinError(c.get_last_error())
            return bytes(data)
        def q(address):return struct.unpack('<Q',read(address,8))[0]
        def d(address):return struct.unpack('<I',read(address,4))[0]
        def scalar(address):
            values=struct.unpack('<4f',read(address,16))
            return {'raw':list(values),'effective':values[0]-values[3]*0.5}
        started=time.perf_counter();samples=[]
        while True:
            app=q(base+0x40a730);game=q(app+0xb10);world=q(game+0x128);avatar=q(game+0x180)
            if not world or not avatar:raise RuntimeError('enter TEST before taking collision samples')
            width,height=struct.unpack('<II',read(world+0x18,8));tiles=q(world+0x28);end=q(world+0x30)
            if (width,height)!=(100,60) or end-tiles!=6000*0x80:raise RuntimeError('fixture dimensions/tile stride mismatch')
            catalog=q(app+0xb28)
            row={'utc':datetime.now(timezone.utc).isoformat(),'elapsed':time.perf_counter()-started,
                 'app':hex(app),'game':hex(game),'world':hex(world),'avatar':hex(avatar),'tiles':hex(tiles),
                 'world_lock':hex(q(world+0x138)),'position':list(struct.unpack('<ff',read(avatar+8,8))),
                 'size':list(struct.unpack('<ff',read(avatar+0x10,8))),'user_id':d(avatar+0x1e4),
                 'grounded':read(avatar+0x184,1)[0],'vx':scalar(avatar+0x18c),'vy':scalar(avatar+0x19c),
                 'selected_item':d(game+0x1f0),'build_range_extension':d(game+0x230),
                 'menu_overlay':read(app+0x1324,1)[0],
                 'protocol':d(base+0x3fed70),'tile_records':[]}
            for x,y in list(dict.fromkeys([(49,23),(54,24),(56,24),(58,24),(62,24),(66,24),(70,24),(74,24),(76,24)]+additional_tiles)):
                address=tiles+(y*100+x)*0x80;data=read(address,0x80)
                foreground=struct.unpack_from('<H',data,4)[0]
                tile={'xy':[x,y],'address':hex(address),'raw_hex':data.hex(),'foreground':foreground,
                      'flags':struct.unpack_from('<H',data,8)[0],'parent':struct.unpack_from('<H',data,0x5c)[0],
                      'enabled':data[0x12],'classification':struct.unpack_from('<I',data,0x14)[0]}
                item=read(catalog+foreground*0x378,0x78)
                if struct.unpack_from('<I',item)[0]!=foreground:raise RuntimeError('item stride/stored ID mismatch')
                tile['item_record']={'address':hex(catalog+foreground*0x378),'category':struct.unpack_from('<I',item,4)[0],
                                     'collision':struct.unpack_from('<I',item,0x6c)[0],'flags':struct.unpack_from('<H',item,0x72)[0],
                                     'property_flags':struct.unpack_from('<I',item,0x74)[0]}
                extra=struct.unpack_from('<Q',data,0x28)[0]
                if extra:
                    kind=read(extra+8,1)[0]
                    detail={'address':hex(extra),'kind':kind,'flags':read(extra+9,1)[0],
                            'owner':struct.unpack('<i',read(extra+0xc,4))[0]}
                    begin=q(extra+0x98);finish=q(extra+0xa0)
                    if finish<begin or (finish-begin)%4 or finish-begin>16384:raise RuntimeError('invalid access vector')
                    detail['access']=list(struct.unpack('<'+'i'*((finish-begin)//4),read(begin,finish-begin))) if finish!=begin else []
                    tile['extra']=detail
                row['tile_records'].append(tile)
            samples.append(row)
            if time.perf_counter()-started>=args.duration:break
            time.sleep(0.01)
        result={'pid':args.pid,'executable':path.value,'module_base':hex(base),'module_size':size,
                'sha256':hashlib.sha256(expected.read_bytes()).hexdigest(),'ghidra_image_base':'0x140000000',
                'app_global_rva':'0x40a730','app_global_runtime':hex(base+0x40a730),'samples':samples}
        args.output.parent.mkdir(parents=True,exist_ok=True)
        args.output.write_text(json.dumps(result,indent=2,allow_nan=False)+'\n',encoding='utf-8')
        last=samples[-1]
        print(json.dumps({'output':str(args.output),'samples':len(samples),'base':hex(base),'position':last['position'],
                          'user_id':last['user_id'],'world_lock':last['world_lock'],
                          'tiles':[{k:t[k] for k in ('xy','foreground','flags','parent','classification')} for t in last['tile_records']]}))
    finally:k.CloseHandle(h)

if __name__=='__main__':main()
