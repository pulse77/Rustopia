"""Read-only bounded anchor/call scan of the hash-verified historical main image."""
import bisect
import hashlib
import json
from pathlib import Path
import re
import struct

path = Path.home() / 'AppData/Local/GrowtopiaRewrite/analysis/5.59-runtime/snapshot-20261013T201111498Z/growtopia-mapped-image.bin'
data = path.read_bytes()
digest = hashlib.sha256(data).hexdigest()
assert digest == '3630c73a0e271510f56a2cad1b90b6d229e8e9004c4b9610512f2b815f214d32'
base = 0x140000000
pe = struct.unpack_from('<I', data, 0x3c)[0]
directory, size = struct.unpack_from('<II', data, pe + 24 + 112 + 3 * 8)
entries = sorted(struct.unpack_from('<III', data, pos) for pos in range(directory, directory + size, 12))
starts = [entry[0] for entry in entries]


def owner(rva):
    index = bisect.bisect_right(starts, rva) - 1
    if index >= 0 and rva < entries[index][1]:
        return hex(base + entries[index][0])
    return None


anchors = []
for needle in [b'Internal memory error 49', b'NET_GAME_PACKET_APP_INTEGRITY_FAIL', b'integrity_check', b'IntegrityCk']:
    start = 0
    while True:
        index = data.find(needle, start)
        if index < 0:
            break
        anchors.append({'text': needle.decode(), 'va': hex(base + index)})
        start = index + 1

lea_refs = []
targets = {int(row['va'], 16) - base for row in anchors}
for match in re.finditer(rb'[\x48-\x4f]\x8d[\x05\x0d\x15\x1d\x25\x2d\x35\x3d]', data):
    index = match.start()
    target = index + 7 + struct.unpack_from('<i', data, index + 3)[0]
    if target in targets:
        lea_refs.append({'va': hex(base + index), 'target': hex(base + target), 'unwind_owner': owner(index)})

calls = []
for match in re.finditer(rb'\xe8', data):
    index = match.start()
    if index + 5 > len(data):
        continue
    target = index + 5 + struct.unpack_from('<i', data, index + 1)[0]
    if target in {0xb25cd0, 0xb3db50, 0x1264f40}:
        calls.append({'va': hex(base + index), 'target': hex(base + target),
                      'unwind_owner': owner(index), 'preceding_96_bytes': data[max(0, index-96):index].hex()})

# Candidate RIP-relative references: validate opcodes separately in Ghidra.
# Try zero, one and four immediate bytes following a disp32 field.
flag_refs = []
for match in re.finditer(rb'[\x00-\xff][\x05\x0d\x15\x1d\x25\x2d\x35\x3d]', data):
    index = match.start()
    if index + 10 > len(data):
        continue
    for immediate_size in (0, 1, 4):
        target = index + 6 + immediate_size + struct.unpack_from('<i', data, index + 2)[0]
        if target == 0x22df9a0:
            flag_refs.append({'va': hex(base + index), 'unwind_owner': owner(index),
                              'bytes': data[max(0,index-2):index+14].hex()})

print(json.dumps({'path': str(path), 'sha256': digest, 'historical_base': hex(base),
                  'anchors': anchors, 'rip_lea_candidates': lea_refs,
                  'direct_call_candidates': calls, 'renderer_flag_rip_candidates': flag_refs,
                  'limits': 'Byte-pattern scan, not exhaustive control-flow analysis. Indirect/protected/inlined paths can be missed. Unwind metadata is a boundary hint, not proof of a valid full function.'}, indent=2))
