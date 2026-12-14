"""Read-only original RTTEX atlas inspection for the corrected puff research."""
from pathlib import Path
import struct
import zlib
import binascii

ROOT = Path(__file__).resolve().parents[2]
source = ROOT / 'gameFiles/Growtopia v2-994/game/particles.rttex'
data = source.read_bytes()
if data.startswith(b'RTPACK'):
    data = zlib.decompress(data[32:])
height, width, fmt, original_height, original_width = struct.unpack_from('<5I', data, 8)
assert fmt == 5121 and data[28] == 1
rgba = data[124:124 + width * height * 4]
scale = 5
out_width, out_height = 9 * 32 * scale, 32 * scale
pixels = bytearray()
for y in range(out_height):
    sy = height - 1 - y // scale
    for x in range(out_width):
        sx = x // scale
        i = (sy * width + sx) * 4
        pixels += rgba[i:i + 4]
def chunk(kind, payload):
    return struct.pack('>I', len(payload)) + kind + payload + struct.pack('>I', binascii.crc32(kind + payload) & 0xffffffff)
scan = b''.join(b'\0' + pixels[y * out_width * 4:(y + 1) * out_width * 4] for y in range(out_height))
target = ROOT / 'client/validation/punch-particle-correction/native-puff-atlas.png'
target.parent.mkdir(parents=True, exist_ok=True)
target.write_bytes(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', out_width, out_height, 8, 6, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(scan)) + chunk(b'IEND', b''))
print(f'{source}: {width}x{height}, original {original_width}x{original_height}; row0 columns0..8 -> {target}')
