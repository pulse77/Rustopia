"""MIT licensed. Sanitized tile/inventory/object packet evidence, offline only.
Reads shared bounded decoder; does not export authentication or callback text.
"""
import json, struct
from pathlib import Path
from analyze import load, DEFAULT
OUT=Path(__file__).resolve().parent
summary, packets=load()
raw=(DEFAULT/'packets.bin').read_bytes()
rows=[]
for p in packets:
 u=p.get('update',{})
 if u.get('subtype') not in (3,5,8,9,10,11,12,13,14): continue
 b=raw[p['blob_offset']:p['blob_offset']+p['captured_length']]
 r={k:p[k] for k in ('sequence','qpc','elapsed','direction','blob_offset','captured_length','connection_id')}
 r['update']=u;r['header_hex']=b[:60].hex();r['trailing_byte_hex']=b[60+u['extension_length']:].hex()
 if u['subtype'] in (5,9):r['extension_hex']=b[60:60+u['extension_length']].hex()
 if u['subtype']==9:
  e=b[60:60+u['extension_length']];count=struct.unpack_from('<H',e,5)[0]
  assert len(e)==7+4*count
  r['inventory']={'version_byte':e[0],'capacity':struct.unpack_from('<I',e,1)[0],'count':count,'stacks':[{'item':struct.unpack_from('<H',e,7+4*i)[0],'amount':e[9+4*i],'flags':e[10+4*i]}for i in range(count)]}
 rows.append(r)
(OUT/'tiles-decoded.json').write_text(json.dumps({'source_hashes':summary['source_hashes'],'capture_clean_stop':summary['clean_stop'],'final_dropped':summary['final']['dropped'],'packets':rows},indent=2),encoding='utf-8')
lines=['# Tile/inventory/object packet index','','All offsets refer to `packets.bin`. QPC frequency is 10,000,000; elapsed uses the first connection event, like the shared decoder. Field offsets use the complete application packet.','','|Seq|QPC|Elapsed s|Offset|Length|Dir|Subtype|Net ID|Word12|Flags|Byte6/7|Float20|Data24|Position28/32|Tile48/52|','|---:|---:|---:|---:|---:|:--|---:|---:|---:|---:|:--|---:|---:|:--|:--|']
for r in rows:
 u=r['update'];lines.append(f"|{r['sequence']}|{r['qpc']}|{r['elapsed']:.7f}|{r['blob_offset']}|{r['captured_length']}|{r['direction']}|{u['subtype']}|{u['net_id']}|{u['word12']}|0x{u['flags']:x}|{u['byte6']}/{u['byte7']}|{u['float20']:g}|{u['data']}|{u['x']:g},{u['y']:g}|{u['tile_x']},{u['tile_y']}|")
(OUT/'tiles-packet-index.md').write_text('\n'.join(lines)+'\n',encoding='utf-8')
print(f'Wrote {len(rows)} sanitized packet records and index')

callback_rows=[]
for p in packets:
 if not p.get('variants') or p['variants'][0]['value'] not in ('OnSetClothing','OnSetBux'):continue
 r={k:p[k] for k in ('sequence','qpc','elapsed','direction','blob_offset','captured_length')}
 r['update']=p['update'];r['variants']=p['variants'];r['header_hex']=p['header_hex']
 callback_rows.append(r)
(OUT/'tiles-clothing-and-balance.json').write_text(json.dumps(callback_rows,indent=2),encoding='utf-8')
