# SPDX-License-Identifier: MIT
"""Make a mapped memory image of a PE module loadable as a PE file.

A memory dump stores each section at its memory address (RVA). The PE header in the
dump still describes the packed file on disk, where some sections have no file data.
This script writes a copy whose section table points every section at its own RVA:

    PointerToRawData = VirtualAddress
    SizeOfRawData    = VirtualSize (limited to the end of the image)
    FileAlignment    = SectionAlignment

It also clears the Security (certificate) directory, because that directory uses a file
offset that is not valid in a memory image. All other bytes are copied unchanged.
The input file is not modified.
"""
import argparse
import hashlib
from pathlib import Path
import struct


def make_loadable(source, target):
    image = bytearray(source.read_bytes())
    if image[:2] != b'MZ':
        raise ValueError('Input does not start with an MZ header')
    pe, = struct.unpack_from('<I', image, 0x3c)
    if image[pe:pe + 4] != b'PE\0\0':
        raise ValueError('Invalid PE signature')
    machine, nsections = struct.unpack_from('<HH', image, pe + 4)
    optional_size, = struct.unpack_from('<H', image, pe + 20)
    optional = pe + 24
    magic, = struct.unpack_from('<H', image, optional)
    if machine != 0x8664 or magic != 0x20b:
        raise ValueError('Expected an AMD64 PE32+ image')
    image_base, = struct.unpack_from('<Q', image, optional + 24)
    section_alignment, file_alignment = struct.unpack_from('<II', image, optional + 32)
    image_size, = struct.unpack_from('<I', image, optional + 56)
    if image_size != len(image):
        raise ValueError('SizeOfImage %#x does not match the file size %#x' % (image_size, len(image)))

    struct.pack_into('<I', image, optional + 36, section_alignment)
    security_entry = optional + 112 + 4 * 8
    old_security = struct.unpack_from('<II', image, security_entry)
    struct.pack_into('<II', image, security_entry, 0, 0)

    rows = []
    table = optional + optional_size
    for i in range(nsections):
        entry = table + i * 40
        name = image[entry:entry + 8].rstrip(b'\0').decode('ascii', 'replace')
        virtual_size, rva, raw_size, raw_offset = struct.unpack_from('<IIII', image, entry + 8)
        if rva >= len(image):
            raise ValueError('Section %s starts outside the image' % name)
        new_size = min(virtual_size, len(image) - rva)
        struct.pack_into('<II', image, entry + 16, new_size, rva)
        rows.append((name, rva, virtual_size, raw_size, raw_offset, new_size))

    if target.exists():
        raise FileExistsError('Output already exists; choose a new file name')
    target.write_bytes(image)

    print('Image base:        %#x' % image_base)
    print('Section alignment: %#x (file alignment was %#x)' % (section_alignment, file_alignment))
    print('Security directory cleared (was offset %#x, size %#x)' % old_security)
    print('%-8s %-10s %-10s %-22s %s' % ('Section', 'RVA', 'VSize', 'Old raw (offset/size)', 'New raw (offset/size)'))
    for name, rva, vsize, raw_size, raw_offset, new_size in rows:
        print('%-8s %#-10x %#-10x %#-10x/%#-10x  %#-10x/%#x' % (name, rva, vsize, raw_offset, raw_size, rva, new_size))
    print('Output:            %s' % target)
    print('Output SHA-256:    %s' % hashlib.sha256(image).hexdigest())


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('image', type=Path, help='growtopia-mapped-image.bin from inspect_runtime_dump.py')
    parser.add_argument('output', type=Path, help='new file to write, for example Growtopia-5.43-dumped.exe')
    args = parser.parse_args()
    make_loadable(args.image, args.output)
