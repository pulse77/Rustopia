# SPDX-License-Identifier: MIT
"""Reproduce one statically recovered startup dispatch, without executing the EXE.

Constants and register roles come from vm-entry-assembly.json and the
startup assembly. This is a focused arithmetic reconstruction, not a CPU
emulator, unpacker, or complete devirtualizer. All addresses are static VAs.
"""
import argparse
import json
from pathlib import Path
import struct
from inspect_pe import inspect


MASK = 0xffffffff
EXPECTED_HASH = 'ff625e60b9ef38d9c56b3d7bdc0d83a3560341627ea67b7cc0b482855d1544ea'


def rol32(value, count):
    return ((value << count) | (value >> (32-count))) & MASK


def recover(path):
    report = inspect(path)
    if report['sha256'] != EXPECTED_HASH:
        raise ValueError('This decoder is specific to the recorded executable hash')
    data = path.read_bytes()
    base = int(report['image_base'],16)
    def read(va, size):
        rva = va-base
        for section in report['sections']:
            delta = rva-int(section['rva'],16)
            if 0 <= delta and delta+size <= section['raw_size']:
                offset = section['raw_offset']+delta
                return data[offset:offset+size], offset
        raise ValueError(f'No raw bytes at {va:x}')
    seed_bytes, seed_offset = read(0x1432e626e,4)
    seed = int.from_bytes(seed_bytes,'little')
    assert seed == 0x686244e
    stream_low = (rol32(seed,3)-1) & MASK
    stream_low = (rol32(stream_low,3)-1) & MASK
    stream_low = rol32(stream_low,1)
    stream = 0x100000000 + stream_low
    raw, offset = read(stream,4)
    encoded = struct.unpack('<I',raw)[0]
    # 142d1d022..142d1d027: EDI=aaa0d487; RBX=RDI+36933205.
    xor_constant = (0xaaa0d487+0x36933205) & MASK
    delta = encoded ^ stream_low ^ 0x39aa2218 ^ xor_constant
    delta = (-delta) & MASK
    delta = rol32(delta,30)  # ROR ECX,2
    delta = int.from_bytes(delta.to_bytes(4,'little'),'big')  # BSWAP ECX
    delta = (-delta-1) & MASK
    signed_delta = delta if delta < 0x80000000 else delta-0x100000000
    target = 0x142d1d022+signed_delta
    handler, handler_offset = read(target,32)
    assert handler[:5] == bytes.fromhex('bf12dd3ded')
    # R8 ^= zero-extended ECX precedes MOVSXD RCX,ECX.
    rolling_key = stream ^ delta
    return dict(authority='static Windows file bytes plus focused assembly',
                target_sha256=report['sha256'],image_base=hex(base),
                seed=hex(seed),seed_file_offset=seed_offset,
                stream_va=hex(stream),stream_rva=hex(stream-base),stream_file_offset=offset,
                encoded_dword=hex(encoded),xor_constant=hex(xor_constant),
                decoded_relative_offset=hex(delta),handler_anchor_va='0x142d1d022',
                first_handler_va=hex(target),first_handler_rva=hex(target-base),
                first_handler_file_offset=handler_offset,first_handler_bytes=handler.hex(),
                next_stream_va=hex(stream+4),rolling_key_after_first_dispatch=hex(rolling_key),
                limitations=['No live execution, unpacked code, complete VM instruction semantics, or networking recovery.',
                            'Assumes the verified normal entry branch and pre-dispatch register/flag folding described in README.md.',
                            'Addresses are static analysis VAs, not live process addresses.'])


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('target',type=Path)
    parser.add_argument('--output',type=Path)
    args = parser.parse_args()
    result = json.dumps(recover(args.target),indent=2)+'\n'
    if args.output:
        args.output.write_text(result,encoding='utf-8')
    else:
        print(result,end='')
