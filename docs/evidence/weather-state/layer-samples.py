from pathlib import Path
import os,zlib,struct,re
p=Path(os.environ["LOCALAPPDATA"])/'Growtopia/game'
for f in sorted(p.glob('*.rttex')):
 if not re.match(r'(wm-|bg_(PPH_|EC_|pc_|cl_|SP_|black|BN_|acwm|NWM_))',f.stem,re.I):continue
 b=f.read_bytes()
 if b.startswith(b'RTPACK'):b=zlib.decompress(b[32:])
 h,w,typ,oh,ow=struct.unpack_from('<IIIII',b,8)
 print(f.stem,ow,oh,typ,' '.join(str(sum(b[127+4*w*(h-oh+int((oh-1)*y)):127+4*w*(h-oh+int((oh-1)*y))+4*ow:4])//ow) for y in [1,.75,.5,.25,0]) if len(b)>=124+4*w*h else 'other')

