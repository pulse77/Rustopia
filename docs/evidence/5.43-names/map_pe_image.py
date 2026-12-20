# SPDX-License-Identifier: MIT
"""Lay out a PE file as its memory image (file offset = RVA), read-only on the input.

function_features.py expects memory images; the 5.6x dumps already are. Use
this for an on-disk executable such as the 2.994 Growtopia.exe.

Usage: python map_pe_image.py input.exe output.bin
"""
import struct
import sys
from pathlib import Path


def main():
    data = Path(sys.argv[1]).read_bytes()
    pe = struct.unpack_from('<I', data, 0x3c)[0]
    count = struct.unpack_from('<H', data, pe + 6)[0]
    opt = struct.unpack_from('<H', data, pe + 20)[0]
    image_size = struct.unpack_from('<I', data, pe + 24 + 56)[0]
    headers_size = struct.unpack_from('<I', data, pe + 24 + 60)[0]
    image = bytearray(image_size)
    image[:headers_size] = data[:headers_size]
    for i in range(count):
        off = pe + 24 + opt + i * 40
        vsize, rva, rawsize, raw = struct.unpack_from('<IIII', data, off + 8)
        n = min(rawsize, vsize or rawsize)
        image[rva:rva + n] = data[raw:raw + n]
    Path(sys.argv[2]).write_bytes(bytes(image))
    print('mapped %d sections into %d bytes' % (count, image_size))


if __name__ == '__main__':
    main()
