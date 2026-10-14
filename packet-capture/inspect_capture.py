# SPDX-License-Identifier: MIT
"""Check capture integrity; print aggregate counts without exposing payloads."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path


def inspect(folder, fixture=False):
    records=[json.loads(line) for line in (folder/'events.jsonl').read_text().splitlines()]
    assert records and records[0]['kind']=='session', 'Missing session header'
    assert records[-1]['kind']=='stop', 'Capture has not been cleanly stopped'
    raw=(folder/'packets.bin').read_bytes()
    offset=0
    sequence=0
    packets=[]
    events=[]
    for record in records[1:]:
        if record['kind'] not in ('packet','event'):
            continue
        assert record['sequence']==sequence+1, 'Out-of-order record sequence'
        sequence=record['sequence']
        assert record['blob_offset']==offset, 'Missing or overlapping payload range'
        length=record['captured_length']
        assert 0 <= length <= len(raw)-offset, 'Truncated payload'
        payload=raw[offset:offset+length]
        if record['packet_valid']:
            assert length==record['declared_length'], 'Incomplete valid packet'
        if length>=4:
            assert int.from_bytes(payload[:4],'little')==record['application_type'], 'Envelope mismatch'
        offset+=length
        if record['kind']=='packet':
            packets.append((record,payload))
        else:
            events.append(record)
    assert offset==len(raw), 'Unreferenced trailing payload bytes'
    final=records[-1]
    assert final['written']==len(packets)+len(events), 'Writer count mismatch'
    assert final['write_errors']==0, 'Disk write errors reported'
    if fixture:
        assert records[0]['fixture'], 'Not a fixture capture'
        assert final['dropped']==final['invalid']==0, 'Fixture records lost'
        assert records[0]['suppress_app_integrity_fail'], 'Filter policy missing'
        assert final['suppressed_integrity']==4, 'Suppression count mismatch'
        assert len(packets)==11 and len(events)==2, 'Missing packets or duplicated nested receive'
        tx=[(r,p) for r,p in packets if r['direction']=='tx']
        rx=[(r,p) for r,p in packets if r['direction']=='rx']
        expected=bytes([3,0,0,0])+b'action|test\n\0'
        assert [r['result'] for r,p in tx]==[0,-7,0]+[0]*7, 'Send result mismatch'
        assert [p for r,p in tx[:3]]==[expected,expected,b''], 'Copy-before-free failed'
        blocked=tx[3:7]
        assert all(r['suppressed'] and p[:5]==bytes([4,0,0,0,0x19]) for r,p in blocked), 'Integrity attempts not recorded'
        assert [p[24] for r,p in blocked[:3]]==[10,8,8], 'Report reasons corrupted'
        assert [p for r,p in tx[7:]]==[bytes([4,0,0,0]),bytes([4,0,0,0,0x18]),bytes([3,0,0,0,0x19])], 'Ordinary traffic changed'
        assert all(not r['suppressed'] for r,p in tx[:3]+tx[7:]+rx), 'Unrelated/received packet suppressed'
        assert len(rx)==1 and rx[0][1]==bytes([4,0,0,0,0x19])+b'Z'*299995, 'Large receive corrupted'
        assert [r['event_type'] for r in events]==[1,2], 'Connection events missing'
        assert all(r['ipv4']=='127.0.0.1' and r['port']==17091 for r,p in packets), 'Endpoint layout mismatch'
    return dict(folder=str(folder.resolve()),records=len(packets)+len(events),
                packets=len(packets),events=len(events),payload_bytes=len(raw),
                directions=dict(Counter(r['direction'] for r,p in packets)),
                application_types=dict(Counter(str(r['application_type']) for r,p in packets)),
                dropped=final['dropped'],invalid=final['invalid'],write_errors=final['write_errors'],
                suppressed_integrity=final.get('suppressed_integrity',0),
                payload_sha256=hashlib.sha256(raw).hexdigest(),fixture=records[0]['fixture'])


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('folder',type=Path)
    parser.add_argument('--fixture',action='store_true')
    args=parser.parse_args()
    print(json.dumps(inspect(args.folder,args.fixture),indent=2))
