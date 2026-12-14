"""Compare retained scoped CE reads with the hash-verified historical image."""
import hashlib
import json
from pathlib import Path

here = Path(__file__).resolve().parent
capture = json.loads((here / 'evidence/live-ce-20261014.json').read_text())
snapshot = (Path.home() / 'AppData/Local/GrowtopiaRewrite/analysis/5.59-runtime/snapshot-20261013T201111498Z/growtopia-mapped-image.bin').read_bytes()
assert hashlib.sha256(snapshot).hexdigest() == '3630c73a0e271510f56a2cad1b90b6d229e8e9004c4b9610512f2b815f214d32'
base = int(capture['module']['modules'][0]['address'], 16)
rows = []
for name, result in capture['bytes'].items():
    live = bytes(result['bytes'])
    rva = int(result['address'], 16) - base
    old = snapshot[rva:rva + len(live)]
    rows.append({'name': name, 'rva': hex(rva), 'length': len(live),
                 'equal': live == old, 'live_sha256': hashlib.sha256(live).hexdigest(),
                 'snapshot_sha256': hashlib.sha256(old).hexdigest()})
print(json.dumps({'captured_at': capture['time'], 'pid': capture['process_id'],
                  'module_base': hex(base), 'comparisons': rows}, indent=2))
