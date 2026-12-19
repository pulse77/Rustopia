# SPDX-License-Identifier: MIT
"""Validate a full minidump and inspect only its recorded Growtopia image.

Outputs are mapped analysis bytes, not a reconstructed runnable PE. Missing
memory is explicitly recorded and zero-filled in the optional mapped image.
Other modules and unrelated heap contents are not extracted or string-scanned.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import mmap
from pathlib import Path
import re
import struct


def inspect(path, output):
    with path.open('rb') as source, mmap.mmap(source.fileno(), 0, access=mmap.ACCESS_READ) as data:
        def check(offset, size):
            if offset < 0 or size < 0 or offset+size > len(data):
                raise ValueError('Truncated minidump range')
        def unpack(fmt, offset):
            check(offset, struct.calcsize(fmt))
            return struct.unpack_from(fmt, data, offset)
        sig, version, count, directory, checksum, timestamp, flags = unpack('<4sIIIIIQ',0)
        if sig != b'MDMP' or not flags & 2:
            raise ValueError('Expected full-memory minidump')
        check(directory,count*12)
        streams = {}
        for i in range(count):
            kind,size,rva = unpack('<III',directory+i*12)
            check(rva,size)
            if kind:
                if kind in streams:
                    raise ValueError('Duplicate stream type')
                streams[kind] = dict(size=size,rva=rva)
        def stream(kind):
            return streams[kind]['rva']
        def text(rva):
            length, = unpack('<I',rva)
            check(rva+4,length)
            return data[rva+4:rva+4+length].decode('utf-16le')
        module_count, = unpack('<I',stream(4))
        if 4+module_count*108 > streams[4]['size']:
            raise ValueError('Truncated module list')
        modules = []
        for i in range(module_count):
            base,size,check_sum,stamp,name = unpack('<QIIII',stream(4)+4+i*108)
            modules.append(dict(path=text(name),base=base,size=size,timestamp=stamp))
        selected = [m for m in modules if m['path'].replace('\\','/').rsplit('/',1)[-1].lower() == 'growtopia.exe']
        if len(selected) != 1:
            raise ValueError('Expected one recorded Growtopia.exe module')
        module = selected[0]
        base,end = module['base'],module['base']+module['size']
        range_count,payload = unpack('<QQ',stream(9))
        if 16+range_count*16 > streams[9]['size']:
            raise ValueError('Truncated memory descriptor list')
        ranges = []
        for i in range(range_count):
            address,size = unpack('<QQ',stream(9)+16+i*16)
            check(payload,size)
            ranges.append((address,address+size,payload))
            payload += size
        ranges.sort()
        for prior,current in zip(ranges,ranges[1:]):
            if prior[1] > current[0]:
                raise ValueError('Overlapping memory descriptors')
        image = bytearray(module['size'])
        covered = []
        for start,stop,offset in ranges:
            a,b = max(base,start),min(end,stop)
            if a < b:
                image[a-base:b-base] = data[offset+a-start:offset+b-start]
                covered.append((a-base,b-base))
        missing = []
        cursor = 0
        for a,b in covered:
            if a > cursor:
                missing.append(dict(rva=hex(cursor),size=a-cursor))
            cursor = b
        if cursor < module['size']:
            missing.append(dict(rva=hex(cursor),size=module['size']-cursor))
        if image[:2] != b'MZ':
            raise ValueError('Recorded module does not have PE headers')
        pe, = struct.unpack_from('<I',image,0x3c)
        if image[pe:pe+4] != b'PE\0\0':
            raise ValueError('Invalid recorded PE signature')
        machine,nsections = struct.unpack_from('<HH',image,pe+4)
        optional_size, = struct.unpack_from('<H',image,pe+20)
        optional = pe+24
        magic, = struct.unpack_from('<H',image,optional)
        if machine != 0x8664 or magic != 0x20b:
            raise ValueError('Expected AMD64 PE32+')
        preferred_base, = struct.unpack_from('<Q',image,optional+24)
        image_size, = struct.unpack_from('<I',image,optional+56)
        if image_size != module['size']:
            raise ValueError('Module and PE image sizes disagree')
        sections = []
        for i in range(nsections):
            off = optional+optional_size+i*40
            name = image[off:off+8].rstrip(b'\0').decode('ascii','replace')
            size,rva,raw_size,raw_offset = struct.unpack_from('<IIII',image,off+8)
            if rva+size > len(image):
                raise ValueError('Section outside mapped module')
            body = image[rva:rva+size]
            gaps = [gap for gap in missing if int(gap['rva'],16) < rva+size and int(gap['rva'],16)+gap['size'] > rva]
            sections.append(dict(name=name,rva=hex(rva),runtime_va=hex(base+rva),virtual_size=size,
                                 raw_size_in_recorded_header=raw_size,missing_ranges=gaps,
                                 nonzero_bytes=sum(byte != 0 for byte in body),
                                 sha256=hashlib.sha256(body).hexdigest(),prefix_hex=body[:32].hex()))
        needles = ['server_data.php','OnSendToServer','OnSuperMainStartAcceptLogon',
                   'tankIDName|','game_version|','enet','ENet','sendto','recvfrom',
                   'WSASendTo','WSARecvFrom','getaddrinfo','WSAStartup','5.62','5.63','accountAge','logon-name']
        matches = []
        for needle in needles:
            for encoding,raw in [('ascii',needle.encode()),('utf16le',needle.encode('utf-16le'))]:
                found = [m.start() for m in re.finditer(re.escape(raw),image)]
                if found:
                    matches.append(dict(needle=needle,encoding=encoding,count=len(found),
                                        rvas=[hex(rva) for rva in found[:20]],
                                        runtime_vas=[hex(base+rva) for rva in found[:20]]))
        pid = None
        if 15 in streams:
            misc_size,misc_flags,process_id = unpack('<III',stream(15))
            if misc_flags & 1:
                pid = process_id
        report = dict(dump_path=str(path.resolve()),dump_size=len(data),
                      dump_sha256=hashlib.sha256(data).hexdigest(),
                      dump_timestamp_utc=datetime.fromtimestamp(timestamp,timezone.utc).isoformat(),
                      flags=hex(flags),stream_count=count,memory_range_count=range_count,
                      memory_payload_end=payload,process_id=pid,module_count=module_count,
                      module_path=module['path'],runtime_base=hex(base),preferred_base=hex(preferred_base),
                      module_size=module['size'],mapped_image_sha256=hashlib.sha256(image).hexdigest(),
                      missing_module_ranges=missing,sections=sections,literal_matches=matches,
                      limitations=['Historical process snapshot, not current live memory.',
                                   'Only the main module is inspected; heap strings, other modules, imports and VM semantics remain outside this pass.',
                                   'Mapped image has virtual section layout and zero-filled recorded gaps; not a runnable unpacked PE.'])
        output.mkdir(parents=True,exist_ok=True)
        image_path = output/'growtopia-mapped-image.bin'
        if image_path.exists():
            raise FileExistsError('Mapped output already exists; select a fresh directory')
        image_path.write_bytes(image)
        report['mapped_image_path'] = str(image_path.resolve())
        (output/'runtime-image-report.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
        return {key:report[key] for key in ('process_id','runtime_base','module_size','missing_module_ranges','sections','literal_matches','mapped_image_path')}


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('dump',type=Path)
    parser.add_argument('--output',type=Path,required=True)
    args = parser.parse_args()
    print(json.dumps(inspect(args.dump,args.output),indent=2))
