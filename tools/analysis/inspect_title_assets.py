"""Read-only title asset inspection; PNG previews are written separately."""
import struct, zlib, binascii
from pathlib import Path
def png(path,w,h,channels,data):
    def chunk(t,d): return struct.pack('>I',len(d))+t+d+struct.pack('>I',binascii.crc32(t+d)&0xffffffff)
    scan = b''.join(b'\0'+data[y*w*channels:(y+1)*w*channels] for y in range(h))
    path.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,6 if channels==4 else 2,0,0,0))+chunk(b'IDAT',zlib.compress(scan))+chunk(b'IEND',b''))
root = Path(__file__).resolve().parents[1]
out = root / 'client' / 'validation' / 'assets'
out.mkdir(parents=True, exist_ok=True)
names = ['interface/large/game_title.rttex','interface/large/generic_menu.rttex','game/sun.rttex','game/hills1.rttex','game/hills2.rttex','game/hills3.rttex','game/cloud.rttex','game/gui_box_upwhite.rttex','game/gui_box_white.rttex','interface/checkbox.rttex','interface/slider_button.rttex']
for name in names:
    d = (root / 'gameFiles/Growtopia v2-994' / name).read_bytes()
    if d.startswith(b'RTPACK'): d = zlib.decompress(d[32:])
    h,w,fmt,oh,ow = struct.unpack_from('<5I',d,8)
    mode = 'RGBA' if d[28] else 'RGB'
    png(out / (Path(name).stem+'.png'),w,h,len(mode),d[124:124+w*h*len(mode)])
    print(name, w,h,'original',ow,oh,mode)
