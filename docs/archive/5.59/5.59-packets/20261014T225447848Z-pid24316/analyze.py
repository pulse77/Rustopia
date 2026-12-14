"""MIT licensed. Offline, bounded decoder of the supplied ENet-boundary capture.

Raw text/callback output is local-only; committed reports omit credentials.
Offsets in update dictionaries are absolute application packet offsets.
"""
import argparse
from collections import Counter
import os
import hashlib
import json
from pathlib import Path
import struct

DEFAULT = Path(os.environ['LOCALAPPDATA']) / 'GrowtopiaRewrite/analysis/5.59-packets/20261014T225447848Z-pid24316'

def variants(data):
    pos = 1
    values = []
    def take(n):
        nonlocal pos
        if n < 0 or pos + n > len(data):
            raise ValueError('truncated variant')
        out = data[pos:pos+n]
        pos += n
        return out
    if not data:
        raise ValueError('missing variant count')
    for _ in range(data[0]):
        index, tag = take(2)
        if tag == 2:
            n = struct.unpack('<I', take(4))[0]
            value = take(n).decode('utf-8', errors='backslashreplace')
        elif tag in (1, 3, 4, 5, 8, 9, 10):
            # Tag10 occupies eight bytes in all four captured OnSetBux calls.
            # Unsigned projection is a decoding choice; signedness is unproven.
            fmt = {1:'<f',3:'<2f',4:'<3f',5:'<I',8:'<4f',9:'<i',10:'<Q'}[tag]
            value = struct.unpack(fmt, take(struct.calcsize(fmt)))
            value = value[0] if len(value) == 1 else list(value)
        else:
            raise ValueError(f'unknown variant tag {tag}')
        values.append(dict(index=index, tag=tag, value=value))
    return values, pos

def load(folder=DEFAULT):
    event_bytes = (folder/'events.jsonl').read_bytes()
    raw = (folder/'packets.bin').read_bytes()
    records = [json.loads(line) for line in event_bytes.splitlines()]
    session = records[0]
    assert session['kind'] == 'session'
    packets = []
    offset = 0
    sequence = 0
    first = next(r['qpc'] for r in records if r['kind'] in ('packet','event'))
    for line, r in enumerate(records, 1):
        if r['kind'] not in ('packet','event'):
            continue
        assert r['sequence'] == sequence + 1
        sequence = r['sequence']
        assert r['blob_offset'] == offset
        n = r['captured_length']
        assert n >= 0 and offset + n <= len(raw)
        b = raw[offset:offset+n]
        offset += n
        if r['packet_valid']:
            assert n == r['declared_length']
        p = dict(r, event_line=line, elapsed=(r['qpc']-first)/session['qpc_frequency'])
        if n >= 4:
            assert struct.unpack_from('<I',b)[0] == r['application_type']
        if r['kind'] == 'packet':
            p['sha256'] = hashlib.sha256(b).hexdigest()
            if r['application_type'] in (2,3):
                p['text'] = b[4:].split(b'\0',1)[0].decode('utf-8',errors='backslashreplace')
                p['trailer_hex'] = b[4+len(b[4:].split(b'\0',1)[0]):].hex()
                p['text_without_last_byte'] = b[4:-1].decode('utf-8',errors='backslashreplace')
                p['last_byte_hex'] = b[-1:].hex()
            if r['application_type'] == 4 and n >= 60:
                p['header_hex'] = b[:60].hex()
                u = {'subtype':b[4], 'byte5':b[5], 'byte6':b[6], 'byte7':b[7]}
                for key, at, fmt in [('net_id',8,'i'),('word12',12,'i'),('flags',16,'I'),('float20',20,'f'),('data',24,'i'),('x',28,'f'),('y',32,'f'),('vx',36,'f'),('vy',40,'f'),('float44',44,'f'),('tile_x',48,'i'),('tile_y',52,'i'),('extension_length',56,'I')]:
                    u[key] = struct.unpack_from('<'+fmt,b,at)[0]
                p['update'] = u
                if u['flags'] & 8:
                    assert 60 + u['extension_length'] <= n
                ext = b[60:60+u['extension_length']] if u['flags'] & 8 else b''
                p['extension_sha256'] = hashlib.sha256(ext).hexdigest()
                p['trailing_bytes'] = n - 60 - len(ext)
                if u['subtype'] == 1:
                    try:
                        p['variants'], p['variant_consumed'] = variants(ext)
                    except ValueError as e:
                        p['variant_error'] = str(e)
        packets.append(p)
    assert offset == len(raw)
    final = records[-1]
    assert final['written'] == len(packets)
    summary = dict(source_path=str(folder), session=session, final=final,
        source_hashes={name:hashlib.sha256(data).hexdigest() for name,data in [('events.jsonl',event_bytes),('packets.bin',raw)]},
        source_sizes={'events.jsonl':len(event_bytes),'packets.bin':len(raw)},
        clean_stop=final['kind']=='stop', records=len(packets),
        packet_count=sum(p['kind']=='packet' for p in packets),
        directions=dict(Counter(p['direction'] for p in packets if p['kind']=='packet')),
        groups=dict(Counter(f"{p['direction']} type{p['application_type']}" + (f" subtype{p['update']['subtype']}" if 'update' in p else '') for p in packets if p['kind']=='packet')),
        callbacks=dict(Counter(p['variants'][0]['value'] for p in packets if p.get('variants'))),
        duration_seconds=(final['qpc']-first)/session['qpc_frequency'])
    return summary, packets

if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--folder', type=Path, default=DEFAULT)
    parser.add_argument('--local-output', type=Path, help='Private decoded JSON, may contain credentials; never publish')
    args = parser.parse_args()
    summary, packets = load(args.folder)
    if args.local_output:
        args.local_output.write_text(json.dumps(dict(summary=summary, packets=packets),indent=2),encoding='utf-8')
    print(json.dumps(summary,indent=2))
