"""Exercise the independent title executable; preserve every supplied fixture."""
import hashlib, subprocess, time
from pathlib import Path
from decode_save import decode_save
root=Path(__file__).resolve().parents[1]
client=root/'title-client'
source=root/'GrowtopiaServer/GrowtopiaGame/save.dat'
before=hashlib.sha256(source.read_bytes()).digest()
original=decode_save(source.read_bytes())
out=client/'validation'/f'edited-save-{time.time_ns()}.dat'
exe=client/'target/debug/growtopia-title.exe'
result=subprocess.run([str(exe),'--smoke-test','--save',str(source),'--write-save',str(out)],cwd=client,timeout=45,capture_output=True,text=True)
print(result.stdout,end='')
if result.returncode:
    print(result.stderr,end='')
    raise SystemExit(result.returncode)
decoded=decode_save(out.read_bytes())
bykey={r['key']:r for r in decoded['records']}
assert bykey['name']['value']=='TestUser'
assert bykey['music_vol']['value']==0.5
for r in original['records']:
    if r['key'].startswith('tankid_password'):
        assert bykey[r['key']].get('raw_hex',bykey[r['key']]['value']) == r.get('raw_hex',r['value']), 'Untouched credential record was changed'
assert hashlib.sha256(source.read_bytes()).digest()==before, 'Original save changed'
print('Exported edits verified; untouched credential records and source file preserved (redacted).')
# The save contains user-provided data and is not a deliverable.
out.unlink()
