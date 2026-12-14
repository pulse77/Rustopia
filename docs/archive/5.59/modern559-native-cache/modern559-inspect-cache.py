"""MIT licensed. Read-only v27 cache boundary probe; emit selected metadata, never full cache."""
import argparse, hashlib, json, os, struct
from pathlib import Path
REPO=Path(__file__).resolve().parents[2]
BASE=REPO/'docs/research/block-breaking-research/decode_modern_items.py'

def probe(path, mode):
    source=BASE.read_text().replace('assert 11 <= version <= 26','assert 11 <= version <= 27')
    addition='        if version >= 27: take(2)\n' if mode=='fixed2' else '''        if version >= 27:
            rec["offsets"]["v27_bytes"] = pos
            rec["fields"]["v27_hex"] = string().hex()
'''
    source=source.replace('        rec["record_end"] = pos',addition+'        rec["record_end"] = pos')
    source=source.replace('        if expected in selected_ids or rec["fields"]["collision_type"] in collision_types or name in {"Dirt", "Rock", "Crystal Block", "Pickaxe", "Dirt Seed", "Rock Seed", "Crystal Seed", "Crystal Block Seed", "Pickaxe Seed"}:','        if True:')
    namespace={'__file__':str(BASE),'__name__':'v27_probe'}
    exec(compile(source,str(BASE),'exec'),namespace)
    namespace['ROOT']=Path(path.anchor)
    return namespace['decode'](path)

if __name__=='__main__':
    parser=argparse.ArgumentParser();parser.add_argument('--source',type=Path,default=Path(os.environ['LOCALAPPDATA'])/'Growtopia/cache/items.dat');args=parser.parse_args()
    raw=args.source.read_bytes();version,count=struct.unpack_from('<HI',raw)
    assert version==27
    try:probe(args.source,'fixed2');fixed={'accepted':True}
    except AssertionError as error:
        expected,record=error.args[0]
        fixed={'accepted':False,'failed_expected_id':expected,'observed_id':record['fields']['id'],'record_offset':record['record_start']}
    decoded=probe(args.source,'string')
    selected={0,1,2,3,15,20,21,370,381,9640,16258,16433}
    report={'source':str(args.source.resolve()),'size':len(raw),'version':version,'count':count,'sha256':hashlib.sha256(raw).hexdigest(),'native_hash':int(decoded['native_hash_hex'],16),'captured_session_advertised_hash':966734738,'same_as_advertised':int(decoded['native_hash_hex'],16)==966734738,'baseline_decoder_sha256':hashlib.sha256(BASE.read_bytes()).hexdigest(),'fixed_2byte_hypothesis':fixed,'u16_length_bytes_hypothesis':{'accepted':True,'sequential_records':count,'consumed_bytes':decoded['consumed_bytes'],'trailing_bytes':decoded['trailing_bytes']},'nonempty_v27_records':[],'selected_records':[]}
    for record in decoded['selected_records']:
        fields=record['fields'];entry={'id':fields['id'],'name':fields['name'],'record_start':record['record_start'],'record_end':record['record_end'],'v27_offset':record['offsets']['v27_bytes'],'v27_hex':fields['v27_hex']}
        if fields['v27_hex']:report['nonempty_v27_records'].append(entry)
        if fields['id'] in selected:report['selected_records'].append(entry)
    (Path(__file__).parent/'modern559-cache-boundaries.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
    print(json.dumps({k:v for k,v in report.items() if k not in ('selected_records','nonempty_v27_records')},indent=2))
    print('nonempty v27 byte strings:',len(report['nonempty_v27_records']))
