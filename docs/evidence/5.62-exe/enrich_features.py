# SPDX-License-Identifier: MIT
"""Add string references Ghidra did not record to an ExportFunctionFeatures file.

When Ghidra's constant-reference analysis has not run (it takes over a day on
the 5.6x dumps), many `lea reg, [rip+disp]` string loads get no reference, so
ExportFunctionFeatures.java sees no strings. This scans the image's executable
code for RIP-relative LEA/MOV operands, keeps targets that hold a printable
NUL-terminated string (4..256 chars) in a non-executable section, and adds the
string to the function whose [entry, entry+size) range holds the instruction.

Usage: python enrich_features.py <analysis.bin> <in.jsonl> <out.jsonl> [--mapped]

--mapped: the file is a memory image (file offset = RVA) whose section headers
still carry the on-disk raw pointers, as the 5.43 growtopia-mapped-image.bin.
"""
import bisect
import json
import re
import struct
import sys

SCN_EXEC = 0x20000000


def sections(image):
    pe = struct.unpack_from('<I', image, 0x3c)[0]
    count = struct.unpack_from('<H', image, pe + 6)[0]
    opt = struct.unpack_from('<H', image, pe + 20)[0]
    base = struct.unpack_from('<Q', image, pe + 24 + 24)[0]
    out = []
    for i in range(count):
        off = pe + 24 + opt + i * 40
        name = image[off:off + 8].rstrip(b'\0').decode('latin-1')
        vsize, rva, rawsize, raw = struct.unpack_from('<IIII', image, off + 8)
        flags = struct.unpack_from('<I', image, off + 36)[0]
        out.append(dict(name=name, rva=rva, vsize=vsize, raw=raw, rawsize=rawsize, flags=flags))
    return base, out


def main():
    image_path, in_path, out_path = sys.argv[1:4]
    image = open(image_path, 'rb').read()
    base, secs = sections(image)
    if '--mapped' in sys.argv[4:]:
        for s in secs:
            s['raw'], s['rawsize'] = s['rva'], s['vsize']
    def to_off(rva):
        for s in secs:
            if s['rva'] <= rva < s['rva'] + max(s['vsize'], s['rawsize']):
                return s, s['raw'] + rva - s['rva']
        return None, None

    lines = open(in_path, encoding='utf-8').read().splitlines()
    header, functions = lines[0], [json.loads(l) for l in lines[1:] if l.strip()]
    if json.loads(header)['image_base'] != hex(base):
        raise SystemExit('image base mismatch')
    entries = sorted(int(f['entry'], 16) for f in functions)
    by_entry = {int(f['entry'], 16): f for f in functions}
    cache, added = {}, 0
    # REX.W (48/4C) + 8D (lea) or 8B (mov), ModRM with mod=00 rm=101 (RIP-relative)
    pattern = re.compile(rb'[\x48\x4c][\x8d\x8b][\x05\x0d\x15\x1d\x25\x2d\x35\x3d]', re.S)
    for s in secs:
        if not s['flags'] & SCN_EXEC:
            continue
        blob = image[s['raw']:s['raw'] + s['rawsize']]
        for m in pattern.finditer(blob):
            insn_rva = s['rva'] + m.start()
            target = insn_rva + 7 + struct.unpack_from('<i', blob, m.start() + 3)[0]
            if target not in cache:
                tsec, off = to_off(target)
                text = None
                if tsec and not tsec['flags'] & SCN_EXEC:
                    chunk = image[off:off + 257]
                    end = chunk.find(b'\0')
                    if 4 <= end and all(0x20 <= b < 0x7f for b in chunk[:end]):
                        text = chunk[:end].decode('ascii')
                cache[target] = text
            text = cache[target]
            if text is None:
                continue
            va = base + insn_rva
            i = bisect.bisect_right(entries, va) - 1
            if i < 0:
                continue
            f = by_entry[entries[i]]
            if va >= entries[i] + f['size'] or text in f['strings'] or len(f['strings']) >= 200:
                continue
            f['strings'].append(text)
            added += 1
    with open(out_path, 'w', encoding='utf-8', newline='\n') as out:
        out.write(header + '\n')
        for f in functions:
            out.write(json.dumps(f, separators=(',', ':')) + '\n')
    print('added %d string references; functions with strings: %d of %d'
          % (added, sum(1 for f in functions if f['strings']), len(functions)))


if __name__ == '__main__':
    main()
