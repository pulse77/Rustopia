# SPDX-License-Identifier: MIT
"""Wrap verified mapped snapshot bytes for Ghidra PE import, never execution.

Only PE headers are changed: raw section offsets/sizes describe the captured
virtual layout; entry, checksum, and loader data directories are cleared.
The original mapped image and packed executable are preserved unchanged.
"""
import argparse
import hashlib
import json
from pathlib import Path
import struct


def build(source, report_path, destination):
    report = json.loads(report_path.read_text(encoding='utf-8-sig'))
    original = source.read_bytes()
    source_hash = hashlib.sha256(original).hexdigest()
    if source_hash != report['mapped_image_sha256'] or report['missing_module_ranges']:
        raise ValueError('Snapshot hash mismatch or incomplete module coverage')
    image = bytearray(original)
    if image[:2] != b'MZ':
        raise ValueError('Missing PE headers')
    pe, = struct.unpack_from('<I',image,0x3c)
    if image[pe:pe+4] != b'PE\0\0':
        raise ValueError('Invalid PE signature')
    machine,count = struct.unpack_from('<HH',image,pe+4)
    opt = pe+24
    magic, = struct.unpack_from('<H',image,opt)
    if machine != 0x8664 or magic != 0x20b:
        raise ValueError('Expected AMD64 PE32+')
    optional_size, = struct.unpack_from('<H',image,pe+20)
    header_size, = struct.unpack_from('<I',image,opt+60)
    alignment, = struct.unpack_from('<I',image,opt+36)
    if alignment != 512:
        raise ValueError('Unexpected file alignment')
    if int(report['runtime_base'],16) != int(report['preferred_base'],16):
        raise ValueError('This helper requires equal recorded and preferred module bases')
    patches = []
    def patch(offset, raw, purpose):
        patches.append(dict(offset=hex(offset),before=image[offset:offset+len(raw)].hex(),
                            after=raw.hex(),purpose=purpose))
        image[offset:offset+len(raw)] = raw
    patch(opt+16,bytes(4),'Clear packed entry point; original entry is not recovered')
    patch(opt+64,bytes(4),'Clear invalidated PE checksum')
    directories, = struct.unpack_from('<I',image,opt+108)
    if directories > 16:
        raise ValueError('Unexpected directory count')
    for i in range(directories):
        patch(opt+112+i*8,bytes(8),f'Clear loader directory {i}; captured bytes retained as section data')
    section_changes = []
    for i in range(count):
        off = opt+optional_size+i*40
        name = image[off:off+8].rstrip(b'\0').decode('ascii','replace')
        virtual_size,rva = struct.unpack_from('<II',image,off+8)
        raw_size = (virtual_size+alignment-1)//alignment*alignment
        if rva+raw_size > len(image):
            raise ValueError('Section outside captured image')
        patch(off+16,struct.pack('<II',raw_size,rva),f'Map {name} file bytes to recorded virtual offset')
        section_changes.append(dict(name=name,rva=hex(rva),raw_offset=rva,raw_size=raw_size,
                                    captured_content_sha256=hashlib.sha256(original[rva:rva+virtual_size]).hexdigest()))
    if any(a != b for a,b in zip(original[header_size:],image[header_size:])):
        raise ValueError('Unexpected change outside headers')
    manifest = dict(purpose='Ghidra analysis container, not runnable PE',source_path=str(source.resolve()),
                    source_sha256=source_hash,derived_sha256=hashlib.sha256(image).hexdigest(),
                    runtime_base=report['runtime_base'],dump_sha256=report['dump_sha256'],
                    patches=patches,sections=section_changes,
                    limitations=['Loader metadata is deliberately disabled, not reconstructed.',
                                 'No original entry point, relocation repair, import repair, or protection removal is established.',
                                 'Initialize analysis from verified code anchors; avoid assuming packed entry/stale unwind data supplies valid roots.'])
    if destination.exists() or destination.with_suffix('.json').exists():
        raise FileExistsError('Derived output exists; use a fresh destination')
    destination.write_bytes(image)
    destination.with_suffix('.json').write_text(json.dumps(manifest,indent=2)+'\n',encoding='utf-8')
    return manifest


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('source',type=Path)
    parser.add_argument('report',type=Path)
    parser.add_argument('output',type=Path)
    args = parser.parse_args()
    result = build(args.source,args.report,args.output)
    print(json.dumps({key:result[key] for key in ('purpose','source_sha256','derived_sha256','runtime_base')},indent=2))
