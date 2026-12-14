"""MIT licensed. Retain a strict allowlist of interaction packets; exclude login/session data."""
import json, os, re
player = os.environ["LOCAL_PLAYER_NAME"].strip()
if not player:
    raise ValueError("Set LOCAL_PLAYER_NAME before exporting")
from pathlib import Path
from analyze import load,DEFAULT
OUT=Path(__file__).resolve().parent
SEQS=[293,294,295,296,297,298,299,300,301,302,303,304,305,306,307,309,310,311,312,313,318,319,320,321,322,323,350,351,352,368,369,371,372,373,375,376,377,382,383,384,385,386]
s,packets=load(); raw=(DEFAULT/'packets.bin').read_bytes(); rows=[]
for p in packets:
 if p['sequence'] not in SEQS:continue
 r={k:p[k] for k in ('sequence','direction','qpc','elapsed','connection_id','event_line','blob_offset','captured_length','application_type','channel','packet_flags','result','suppressed','sha256')}
 if 'text' in p:r['text']=p['text'];r['trailer_hex']=p['trailer_hex']
 if 'update' in p:
  r['update']=p['update'];r['trailing_bytes']=p['trailing_bytes']
  b=raw[p['blob_offset']:p['blob_offset']+p['captured_length']]
  n=p['update']['extension_length'] if p['update']['flags']&8 else 0
  r['extension_hex']=b[60:60+n].hex() if p['update']['subtype']!=1 else None
  r['trailer_hex']=b[60+n:].hex()
 if 'variants' in p:r['variants']=[dict(v,value=re.sub(re.escape(player), '<local-player>', v['value'], flags=re.IGNORECASE)) if isinstance(v['value'],str) else v for v in p['variants']]
 rows.append(r)
(OUT/'dialogs-evidence.json').write_text(json.dumps(dict(source_path=DEFAULT.name,source_hashes=s['source_hashes'],scope='Only allowlisted dialog/action/update packets; player display name replaced by <local-player>. No login/session or spawn credentials retained.',packets=rows),indent=2)+'\n',encoding='utf8')
