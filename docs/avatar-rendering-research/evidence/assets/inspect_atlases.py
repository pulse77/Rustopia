"""Read supplied RTTEX only; write decoded contact sheets to ignored validation output.

Format mirrors title-client/src/assets.rs; images use top-left display coordinates,
unlike stored lower-left RTTXTR rows. Requires Pillow from workspace dependencies.
"""
import argparse, hashlib, json, struct, zlib
from pathlib import Path
from PIL import Image, ImageDraw

CELLS = {
    'player_head': (32, 32), 'player_head_sleep': (32, 32),
    'player_arm': (6, 10), 'player_arm_thumbsup': (8, 10),
    'player_puncharm': (20, 48), 'player_extraleg': (8, 16),
    'player_face': (32, 32), 'player_eyes': (32, 32), 'player_eyes2': (32, 32),
    'player_shirt': (32, 32), 'player_pants': (32, 32), 'player_feet': (32, 32),
}

def decode(path):
    original = path.read_bytes()
    data = original
    if data.startswith(b'RTPACK'):
        packed, unpacked = struct.unpack_from('<II', data, 8)
        assert data[16] == 1
        data = zlib.decompress(data[32:32+packed])
        assert len(data) == unpacked
    assert data[:6] == b'RTTXTR'
    h, w, fmt, oh, ow = struct.unpack_from('<IIIII', data, 8)
    mh, mw, size = struct.unpack_from('<III', data, 100)
    assert (mh, mw) == (h, w) and fmt == 5121
    mode = 'RGBA' if data[28] else 'RGB'
    pixels = data[124:124+size]
    im = Image.frombytes(mode, (w, h), pixels).convert('RGBA').transpose(Image.Transpose.FLIP_TOP_BOTTOM)
    return im, {'sha256': hashlib.sha256(original).hexdigest(), 'stored': [w,h], 'original': [ow,oh], 'format': fmt}

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--root', type=Path, required=True)
    ap.add_argument('--output', type=Path, required=True)
    ap.add_argument('--evidence', type=Path, required=True)
    args = ap.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    results = {}
    for name, cell in CELLS.items():
        im, record = decode(args.root / (name + '.rttex'))
        im.save(args.output / (name + '.png'))
        cw, ch = cell
        ow, oh = record['original']
        cols, rows = ow//cw, oh//ch
        record['inspection_cell'] = list(cell)
        record['cell_confidence'] = 'Windows constructor' if name in ('player_head','player_arm','player_arm_thumbsup','player_puncharm','player_extraleg','player_face','player_eyes','player_eyes2') else 'inspection segmentation; verify renderer'
        record['frames'] = []
        scale = 5 if cols*rows < 100 else 2
        tw, th = cw*scale+8, ch*scale+20
        sheet = Image.new('RGB', (tw*cols, th*rows), '#427080')
        draw = ImageDraw.Draw(sheet)
        for y in range(rows):
            for x in range(cols):
                frame = im.crop((x*cw,y*ch,(x+1)*cw,(y+1)*ch))
                colors = frame.getcolors(cw*ch)
                record['frames'].append({'col':x,'row':y,'alpha_bbox':frame.getchannel('A').getbbox(), 'rgba_sha256':hashlib.sha256(frame.tobytes()).hexdigest(), 'opaque_colors':sorted([list(c) for n,c in colors if c[3]])[:16]})
                sheet.paste(frame.resize((cw*scale,ch*scale),Image.Resampling.NEAREST),(x*tw+4,y*th+18),frame.resize((cw*scale,ch*scale),Image.Resampling.NEAREST))
                draw.text((x*tw+3,y*th+3),f'{x},{y}',fill='white')
        sheet.save(args.output / (name + '-cells.png'))
        results[name] = record
    args.evidence.write_text(json.dumps(results,indent=2)+'\n')

if __name__ == '__main__':
    main()
