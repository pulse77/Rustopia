"""Retain only consumable binary packets/causal replies; exclude login/chat context.

Source is a local private-fixture capture. The retained prefix hash identifies
the bytes read at extraction time; the running source may later grow.
"""
import hashlib
import json
from pathlib import Path
import struct
import sys

source, output = Path(sys.argv[1]), Path(sys.argv[2])
data = source.read_bytes()
lines = data.splitlines(keepends=True)
if lines and not lines[-1].endswith(b'\n'):
    data = b''.join(lines[:-1])
records = [json.loads(line) for line in data.splitlines()]
causes = set()
for record in records:
    if record.get('event') != 'packet' or record.get('direction') != 'rx':
        continue
    raw = bytes.fromhex(record.get('raw_hex', ''))
    if len(raw) >= 60 and raw[:4] == b'\x04\x00\x00\x00' and raw[4] == 3:
        if struct.unpack_from('<I', raw, 24)[0] in (3, 228, 822):
            causes.add(record['seq'])
kept = []
for record in records:
    if record.get('event') != 'packet':
        continue
    if record['seq'] not in causes and record.get('cause_rx') not in causes:
        continue
    raw = bytes.fromhex(record.get('raw_hex', ''))
    # No text/authentication/chat packet or contextual profile is published.
    if len(raw) < 60 or raw[:4] != b'\x04\x00\x00\x00' or raw[4] not in (3, 5, 12, 13):
        continue
    kept.append({key: record[key] for key in
                 ('seq', 'utc', 'elapsed_us', 'cause_rx', 'direction', 'enet_flags',
                  'size', 'raw_hex', 'update') if key in record})
result = {'source': str(source.resolve()), 'source_prefix_bytes': len(data),
          'source_prefix_sha256': hashlib.sha256(data).hexdigest(),
          'selection': 'RX item3/228/822 subtype3 and their causal binary3/5/12/13 replies',
          'packets': kept}
output.write_text(json.dumps(result, indent=2) + '\n', encoding='utf-8')
print(f'Retained {len(kept)} packets from {len(causes)} use requests')
