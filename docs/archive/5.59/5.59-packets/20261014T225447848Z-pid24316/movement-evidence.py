# SPDX-License-Identifier: MIT
"""Extract non-identifying movement/header evidence from an offline logger capture."""
import argparse,csv,json,struct,collections,statistics
from pathlib import Path

def variants(b):
 p=1;d={}
 for _ in range(b[0]):
  ix,t=b[p:p+2];p+=2
  if t==2:
   n=struct.unpack_from('<I',b,p)[0];p+=4;v=b[p:p+n].decode('utf8','replace');p+=n
  else:
   fmt={1:'f',3:'2f',4:'3f',5:'I',8:'4f',9:'i'}[t];v=struct.unpack_from('<'+fmt,b,p);p+=struct.calcsize('<'+fmt);v=v[0] if len(v)==1 else v
  d[ix]=v
 return d

def main():
 a=argparse.ArgumentParser();a.add_argument('capture',type=Path);a.add_argument('out',type=Path);a=a.parse_args()
 rr=[json.loads(x) for x in (a.capture/'events.jsonl').read_text().splitlines()];raw=(a.capture/'packets.bin').read_bytes();first=next(e['qpc'] for e in rr if e['kind'] in ('packet','event'));freq=rr[0]['qpc_frequency'];rows=[];calls=[]
 for e in rr:
  if e['kind']!='packet':continue
  b=raw[e['blob_offset']:e['blob_offset']+e['captured_length']]
  if e['application_type']!=4 or len(b)<60:continue
  if b[4]==0:
   row={k:e[k] for k in ('sequence','qpc','direction','connection_id','blob_offset','captured_length','packet_flags','channel')};row['seconds']=(e['qpc']-first)/freq;row['subtype']=b[4]
   for name,off,fmt in [('b1',5,'B'),('b2',6,'B'),('b3',7,'B'),('net_id',8,'i'),('word8',12,'i'),('state_flags',16,'I'),('float16',20,'f'),('item_or_delay',24,'i'),('x',28,'f'),('y',32,'f'),('vx',36,'f'),('vy',40,'f'),('float40',44,'f'),('tile_x',48,'i'),('tile_y',52,'i'),('extension_length',56,'I')]:row[name]=struct.unpack_from('<'+fmt,b,off)[0]
   row['trailer_hex']=b[60:].hex();rows.append(row)
  if b[4]==1:
   n=struct.unpack_from('<I',b,56)[0]
   try:d=variants(b[60:60+n])
   except Exception:continue
   if d.get(0) in ('OnSetPos','OnKilled','OnPlayPositioned','OnSetFreezeState','OnSetRespawnPos','OnSetCameraPos','OnZoomCamera','OnSetCurrentWeather'):
    calls.append({'sequence':e['sequence'],'qpc':e['qpc'],'seconds':(e['qpc']-first)/freq,'connection_id':e['connection_id'],'blob_offset':e['blob_offset'],'captured_length':len(b),'packet_flags':e['packet_flags'],'net_id':struct.unpack_from('<i',b,8)[0],'delay':struct.unpack_from('<i',b,24)[0],'variants':d})
 a.out.mkdir(parents=True,exist_ok=True)
 with (a.out/'movement-state.csv').open('w',newline='') as f:
  w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
 (a.out/'movement-callbacks.json').write_text(json.dumps(calls,indent=2)+'\n')
 print('states',len(rows),'flags',dict(collections.Counter(r['state_flags'] for r in rows)));print(json.dumps(calls,indent=2))
 for x in rows:print(x['sequence'],round(x['seconds'],3),hex(x['state_flags']),x['x'],x['y'],round(x['vx'],3),round(x['vy'],3),x['item_or_delay'],x['tile_x'],x['tile_y'])
if __name__=='__main__':main()
