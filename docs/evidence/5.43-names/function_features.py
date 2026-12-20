# SPDX-License-Identifier: MIT
"""Build per-function features from ExportFunctionRanges.java output and the image.

Writes the ExportFunctionFeatures.java format (JSON Lines) that
match_functions.py and match_versions.py read, plus code hashes:

  callees    direct call/jump targets that are function entries; a thunk is
             replaced by its target ("ext:name" for imports)
  strings    NUL-terminated printable ASCII (>= 4 chars) at RIP-relative
             operands in non-executable sections
  constants  operand values 0x100..0xffffffff outside the image
  inline     4- and 8-byte immediates that read as text (MSVC builds short
             strings from immediates)
  exact      hash of the normalized instructions: RIP-relative operands,
             address-sized immediates and branches leaving the function are
             masked; branches inside keep their offset from the entry
  shape      hash of the mnemonics only

The image must be a memory image (file offset = RVA), as the 5.43
growtopia-mapped-image.bin and the 5.6x *.analysis.bin files are.

Usage: python function_features.py ranges.jsonl image.bin features.jsonl
"""
import hashlib
import json
from pathlib import Path
import re
import struct
import sys

import capstone

SCN_EXEC = 0x20000000
HEX = re.compile(r'(?<![\w])(-?)0x([0-9a-f]+)')
RIP = re.compile(r'\[rip ([+-]) 0x([0-9a-f]+)\]')
BRANCH = re.compile(r'^(call|j[a-z]+|loop[a-z]*)$')
MAX_ITEMS = 200


def sections(image):
    pe = struct.unpack_from('<I', image, 0x3c)[0]
    count = struct.unpack_from('<H', image, pe + 6)[0]
    opt = struct.unpack_from('<H', image, pe + 20)[0]
    base = struct.unpack_from('<Q', image, pe + 24 + 24)[0]
    size = struct.unpack_from('<I', image, pe + 24 + 56)[0]
    out = []
    for i in range(count):
        off = pe + 24 + opt + i * 40
        vsize, rva = struct.unpack_from('<II', image, off + 8)
        flags = struct.unpack_from('<I', image, off + 36)[0]
        out.append((rva, rva + vsize, bool(flags & SCN_EXEC)))
    return base, size, out


def printable(value):
    data = value.to_bytes(8, 'little')
    nbytes = 8 if value > 0xffffffff else 4
    text = data[:nbytes].split(b'\0')[0]
    if len(text) >= 4 and all(0x20 <= b < 0x7f for b in text) and not any(data[nbytes:]):
        return text.decode('ascii')
    return None


def main():
    ranges_path, image_path, out_path = sys.argv[1:4]
    image = Path(image_path).read_bytes()
    base, image_size, secs = sections(image)
    lines = Path(ranges_path).read_text(encoding='utf-8').splitlines()
    header = json.loads(lines[0])
    if int(header['image_base'], 16) != base:
        raise SystemExit('image base mismatch: %s vs 0x%x' % (header['image_base'], base))
    funcs = [json.loads(l) for l in lines[1:] if l.strip()]
    thunks = {int(f['entry'], 16): f['thunk'] for f in funcs if 'thunk' in f}
    entries = {int(f['entry'], 16) for f in funcs}

    def data_section(rva):
        for lo, hi, ex in secs:
            if lo <= rva < hi:
                return not ex
        return False

    string_cache = {}

    def string_at(va):
        if va in string_cache:
            return string_cache[va]
        rva, text = va - base, None
        if data_section(rva):
            chunk = image[rva:rva + 257]
            end = chunk.find(b'\0')
            if end >= 4 and all(0x20 <= b < 0x7f for b in chunk[:end]):
                text = chunk[:end].decode('ascii')
        string_cache[va] = text
        return text

    def resolve(target):
        if target in thunks:
            return thunks[target]
        return '0x%x' % target if target in entries else None

    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64)
    out_funcs = []
    for f in funcs:
        if 'thunk' in f:
            continue
        entry = int(f['entry'], 16)
        size = sum(hi - lo for lo, hi in f['ranges'])
        callees, strings, constants, inline = {}, {}, {}, {}
        exact, shape, insns = hashlib.sha1(), hashlib.sha1(), 0
        for lo, hi in f['ranges']:
            code = image[lo - base:hi - base]
            for address, length, mnemonic, ops in md.disasm_lite(code, lo):
                insns += 1
                norm = ops
                if BRANCH.match(mnemonic) and ops.startswith('0x'):
                    target = int(ops, 16)
                    inside = any(a <= target < b for a, b in f['ranges'])
                    norm = 'L%x' % (target - entry) if inside else 'EXT'
                    if not inside:
                        name = resolve(target)
                        if name:
                            callees[name] = None
                elif 'rip' in ops:
                    m = RIP.search(ops)
                    if m:
                        disp = int(m.group(2), 16) * (1 if m.group(1) == '+' else -1)
                        text = string_at(address + length + disp)
                        if text and len(strings) < MAX_ITEMS:
                            strings[text] = None
                    norm = RIP.sub('[rip]', ops)
                    for m in HEX.finditer(norm):
                        if not m.group(1):
                            value = int(m.group(2), 16)
                            if 0x100 <= value <= 0xffffffff and len(constants) < MAX_ITEMS:
                                constants[str(value)] = None
                else:
                    def mask(m):
                        value = int(m.group(2), 16)
                        if m.group(1):
                            return m.group(0)
                        text = printable(value)
                        if text and len(inline) < MAX_ITEMS:
                            inline[text] = None
                        in_image = base <= value < base + image_size
                        if 0x100 <= value <= 0xffffffff and not in_image and len(constants) < MAX_ITEMS:
                            constants[str(value)] = None
                        return 'IMM' if value >= 0x10000 else m.group(0)
                    norm = HEX.sub(mask, ops)
                exact.update(('%s %s;' % (mnemonic, norm)).encode())
                shape.update((mnemonic + ';').encode())
        out_funcs.append(dict(entry=f['entry'], name=f['name'], default_name=f['default_name'], size=size,
                              callees=list(callees), strings=list(strings), constants=list(constants),
                              inline=list(inline), exact=exact.hexdigest(), shape=shape.hexdigest(),
                              insns=insns))
    callers = {}
    for f in out_funcs:
        for c in f['callees']:
            callers[c] = callers.get(c, 0) + 1
    with open(out_path, 'w', encoding='utf-8', newline='\n') as out:
        out.write(json.dumps(header, separators=(',', ':')) + '\n')
        for f in out_funcs:
            f['callers'] = callers.get(f['entry'], 0)
            out.write(json.dumps(f, separators=(',', ':')) + '\n')
    print('%d functions (%d thunks skipped); with strings %d, with callees %d'
          % (len(out_funcs), len(thunks), sum(1 for f in out_funcs if f['strings']),
             sum(1 for f in out_funcs if f['callees'])))


if __name__ == '__main__':
    main()
