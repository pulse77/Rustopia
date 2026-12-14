"""Read-only PE range/patch audit; never launches or writes either executable."""
import hashlib
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
source = ROOT / 'gameFiles/Growtopia v2-994/Growtopia.exe'
data = source.read_bytes()
pe = struct.unpack_from('<I', data, 0x3c)[0]
opt = pe + 24
base = struct.unpack_from('<Q', data, opt + 24)[0]
code_size = struct.unpack_from('<I', data, pe + 0x1c)[0]
code_rva = struct.unpack_from('<I', data, pe + 0x2c)[0] & ~3
sections = []
table = opt + struct.unpack_from('<H', data, pe + 20)[0]
for i in range(struct.unpack_from('<H', data, pe + 6)[0]):
    pos = table + i * 40
    vs, va, rs, rp = struct.unpack_from('<IIII', data, pos + 8)
    sections.append({'name': data[pos:pos+8].rstrip(b'\0').decode(),
                     'rva': hex(va), 'virtual_size': vs, 'raw_size': rs,
                     'raw_offset': rp})
patched = ROOT / 'gameFiles/patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe'
result = {'source': str(source), 'sha256': hashlib.sha256(data).hexdigest(),
          'image_base': hex(base), 'hash_rva_start': hex(code_rva),
          'hash_length': code_size, 'hash_rva_end_exclusive': hex(code_rva + code_size),
          'sections': sections}
if patched.exists():
    p = patched.read_bytes()
    for section in sections:
        rva = 0x1abc44
        start = int(section['rva'], 16)
        if start <= rva < start + section['raw_size']:
            offset = section['raw_offset'] + rva - start
            result['existing_debuggable'] = {
                'path': str(patched), 'sha256': hashlib.sha256(p).hexdigest(),
                'integrity_gate_rva': hex(rva), 'original_bytes': data[offset:offset+6].hex(),
                'patched_bytes': p[offset:offset+6].hex(),
                'note': 'Existing file only inspected; no patch applied.'}
print(json.dumps(result, indent=2))
