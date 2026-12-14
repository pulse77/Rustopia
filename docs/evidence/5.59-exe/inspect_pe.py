# SPDX-License-Identifier: MIT
"""Read-only PE inventory; no target execution or third-party dependencies."""
import argparse
import collections
import hashlib
import json
import math
from pathlib import Path
import re
import struct


def inspect(path):
    data = path.read_bytes()
    def u16(offset):
        return struct.unpack_from('<H', data, offset)[0]
    def u32(offset):
        return struct.unpack_from('<I', data, offset)[0]
    def u64(offset):
        return struct.unpack_from('<Q', data, offset)[0]
    assert data[:2] == b'MZ'
    pe = u32(0x3c)
    assert data[pe:pe+4] == b'PE\0\0'
    opt = pe + 24
    assert u16(opt) == 0x20b, 'Expected PE32+'
    base = u64(opt+24)
    sections = []
    for i in range(u16(pe+6)):
        off = opt + u16(pe+20) + i*40
        name = data[off:off+8].rstrip(b'\0').decode('ascii', 'replace')
        size, rva, raw_size, raw = struct.unpack_from('<IIII', data, off+8)
        block = data[raw:raw+raw_size] if raw_size else b''
        counts = collections.Counter(block)
        entropy = -sum((n/len(block))*math.log2(n/len(block)) for n in counts.values()) if block else None
        sections.append(dict(name=name,rva=hex(rva),va=hex(base+rva),virtual_size=size,
                             raw_offset=raw,raw_size=raw_size,entropy=entropy,
                             characteristics=hex(u32(off+36)),sha256=hashlib.sha256(block).hexdigest() if block else None))
    def file_offset(rva):
        if rva < u32(opt+60):
            return rva
        for section in sections:
            delta = rva-int(section['rva'],16)
            if 0 <= delta < section['raw_size']:
                return section['raw_offset']+delta
        raise ValueError(f'RVA has no raw bytes: {rva:x}')
    def cstring(offset):
        end = data.index(b'\0', offset)
        return data[offset:end].decode('ascii','replace')
    directories = []
    for i in range(min(u32(opt+108),16)):
        rva, size = struct.unpack_from('<II',data,opt+112+i*8)
        directories.append(dict(index=i,rva=hex(rva),size=size))
    imports = []
    import_rva = int(directories[1]['rva'],16)
    if import_rva:
        desc = file_offset(import_rva)
        while any(data[desc:desc+20]):
            original, _, _, name_rva, first = struct.unpack_from('<IIIII',data,desc)
            dll = cstring(file_offset(name_rva))
            thunk = file_offset(original or first)
            symbols = []
            j = 0
            while u64(thunk+j*8):
                value = u64(thunk+j*8)
                symbol = dict(iat_va=hex(base+first+j*8),lookup=hex(value))
                if value >> 63:
                    symbol['ordinal'] = value & 0xffff
                else:
                    symbol['name'] = cstring(file_offset(value)+2)
                symbols.append(symbol)
                j += 1
            imports.append(dict(dll=dll,symbols=symbols))
            desc += 20
    needles = [b'5.59',b'VMProtect',b'Themida',b'ENet',b'enet',b'server_data.php',
               b'OnSendToServer',b'OnSuperMainStartAcceptLogon',b'tankIDName|',b'game_version|',
               b'sendto',b'recvfrom',b'WSASendTo',b'WSARecvFrom',b'getaddrinfo',
               b'WSAStartup',b'LoadLibrary',b'GetProcAddress',b'VirtualProtect']
    matches = []
    for needle in needles:
        for encoding, encoded in [('ascii',needle),('utf16le',needle.decode().encode('utf-16le'))]:
            offsets = [m.start() for m in re.finditer(re.escape(encoded),data)]
            matches.append(dict(needle=needle.decode(),encoding=encoding,count=len(offsets),file_offsets=offsets[:20]))
    tls = None
    tls_rva = int(directories[9]['rva'],16)
    if tls_rva:
        off = file_offset(tls_rva)
        start,end,index,callbacks,zero,flags = struct.unpack_from('<QQQQII',data,off)
        entries = []
        if callbacks:
            cb = file_offset(callbacks-base)
            for i in range(128):
                value = u64(cb+i*8)
                if not value:
                    break
                entries.append(hex(value))
        tls = dict(start=hex(start),end=hex(end),index=hex(index),callbacks_va=hex(callbacks),callbacks=entries,zero_fill=zero,flags=hex(flags))
    entry_rva = u32(opt+16)
    entry_off = file_offset(entry_rva)
    return dict(path=str(path.resolve()),size=len(data),sha256=hashlib.sha256(data).hexdigest(),
                machine=hex(u16(pe+4)),timestamp=u32(pe+8),image_base=hex(base),
                entry_rva=hex(entry_rva),entry_va=hex(base+entry_rva),entry_file_offset=entry_off,
                entry_bytes=data[entry_off:entry_off+40].hex(),image_size=u32(opt+56),
                sections=sections,directories=directories,imports=imports,tls=tls,
                literal_search=matches,limitations=['Raw literal search is case sensitive and does not search decoded/decompressed payloads.',
                'Packed image inventory does not recover game functions or prove protector vendor/version.'])


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('target',type=Path)
    parser.add_argument('--output',type=Path)
    args = parser.parse_args()
    report = json.dumps(inspect(args.target),indent=2)
    if args.output:
        args.output.write_text(report+'\n',encoding='utf-8')
    else:
        print(report)
