"""MIT licensed. Retain structural evidence, excluding credentials and RX prose."""
import csv
import json
from pathlib import Path
import struct
from analyze import load, DEFAULT

OUT = Path(__file__).resolve().parent / 'evidence'

def map_structure(p, raw):
    start = p['blob_offset'] + 60
    b = raw[start:start+p['update']['extension_length']]
    version, flags, n = struct.unpack_from('<HIH', b)
    name = b[8:8+n].decode('ascii')
    width, height, count = struct.unpack_from('<3I', b, 8+n)
    assert width * height == count == 6000
    # This five-byte pre-tile segment is observed; its meaning is not established.
    prefix_end = 8+n+12
    pos = prefix_end + 5
    extras = []
    for index in range(count):
        tile_start = pos
        fg, bg, parent, tile_flags = struct.unpack_from('<4H', b, pos)
        pos += 8
        if parent:
            pos += 2
        if tile_flags & 1:
            kind = b[pos]
            if kind in (1,2):
                length = struct.unpack_from('<H', b, pos+1)[0]
                size = 3 + length + (1 if kind == 1 else 4)
            elif kind == 3:
                access_count = struct.unpack_from('<I', b, pos+6)[0]
                size = 18 + access_count*4
            elif kind == 4:
                size = 6
            elif kind == 42:
                size = 22
            else:
                raise ValueError(f'unhandled extra {kind} at tile {index}')
            assert pos + size <= len(b)
            entry = dict(index=index, x=index%width, y=index//width,
                foreground=fg, background=bg, parent=parent, flags=tile_flags,
                extra_type=kind, extension_offset=tile_start,
                blob_offset=start+tile_start, serialized_bytes=pos+size-tile_start)
            if kind == 4:
                entry.update(elapsed=struct.unpack_from('<I',b,pos+1)[0], fruit_count=b[pos+5])
            extras.append(entry)
            pos += size
    assert len(b)-pos == 36, 'modern suffix shape changed'
    return dict(sequence=p['sequence'],blob_offset=p['blob_offset'],
        version=version, flags=flags, name=name, width=width,height=height,count=count,
        unknown_pre_tile_hex=b[prefix_end:prefix_end+5].hex(),tile_stream_start=prefix_end+5,
        tile_stream_end=pos,extras=extras,unknown_suffix_hex=b[pos:].hex(),
        extension_length=len(b),extension_sha256=p['extension_sha256'])

def main():
    summary, packets = load()
    raw = (DEFAULT/'packets.bin').read_bytes()
    OUT.mkdir(exist_ok=True)
    (OUT/'capture-summary.json').write_text(json.dumps(summary,indent=2)+'\n',encoding='utf-8')
    with (OUT/'packet-index.csv').open('w',newline='',encoding='utf-8') as f:
        keys = ['sequence','event_line','elapsed','qpc','kind','direction','connection_id',
                'blob_offset','captured_length','application_type','channel','packet_flags',
                'result','suppressed','subtype','callback','action','last_byte_hex','sha256']
        writer = csv.DictWriter(f,fieldnames=keys)
        writer.writeheader()
        for p in packets:
            row = {k:p.get(k,'') for k in keys}
            row['subtype'] = p.get('update',{}).get('subtype','')
            row['callback'] = p.get('variants',[{}])[0].get('value','')
            row['action'] = next((line[7:] for line in p.get('text_without_last_byte','').splitlines() if line.startswith('action|')),'')
            writer.writerow(row)
    maps = [map_structure(p,raw) for p in packets if p.get('update',{}).get('subtype')==4]
    (OUT/'world-structure.json').write_text(json.dumps(maps,indent=2)+'\n',encoding='utf-8')
    headers = [{k:p[k] for k in ['sequence','event_line','elapsed','qpc','direction','connection_id','blob_offset','captured_length','header_hex','update','extension_sha256','trailing_bytes']}
               for p in packets if 'update' in p]
    (OUT/'update-headers.json').write_text(json.dumps(headers,indent=2)+'\n',encoding='utf-8')
    actions = []
    safe_callbacks = {'OnFailedToEnterWorld','OnZoomCamera','OnChangeSkin','OnSetClothing','OnSetBux','OnStoreRequest','OnRequestWorldSelectMenu'}
    for p in packets:
        kept = {k:p[k] for k in ['sequence','event_line','elapsed','qpc','direction','connection_id','blob_offset','captured_length']}
        text = p.get('text_without_last_byte','')
        if p['kind']=='packet' and p['direction']=='tx' and p['application_type'] in (2,3):
            # Explicit gameplay/menu action lines only; never export login bodies.
            if text.startswith('action|'):
                kept.update(application_type=p['application_type'],text=text,last_byte_hex=p['last_byte_hex'])
                actions.append(kept)
        elif text.startswith(('action|world_validated','action|play_sfx')):
            kept.update(application_type=p['application_type'],text=text,last_byte_hex=p['last_byte_hex'])
            actions.append(kept)
        if p.get('variants'):
            name = p['variants'][0]['value']
            if name in safe_callbacks or (name=='OnDialogRequest' and p['sequence']==96):
                kept.update(update=p['update'],variants=p['variants'])
                actions.append(kept)
            elif name=='OnSpawn':
                fields = {}
                all_keys = []
                for line in p['variants'][1]['value'].splitlines():
                    key,sep,value = line.partition('|')
                    all_keys.append(key)
                    if sep and key in {'spawn','netID','colrect','posXY','country','invis','mstate','smstate','type'}:
                        fields[key] = value
                kept.update(callback=name,spawn_fields=fields,spawn_field_names=all_keys)
                actions.append(kept)
            elif name=='OnSendToServer':
                kept.update(callback=name,port=p['variants'][1]['value'],
                    argument_shapes=[dict(index=v['index'],tag=v['tag']) for v in p['variants']],
                    slot5=p['variants'][5]['value'])
                actions.append(kept)
    (OUT/'worlds-and-other-actions.json').write_text(json.dumps(actions,indent=2)+'\n',encoding='utf-8')
    assert sum(summary['groups'].values()) == summary['packet_count'] == 883
    assert not any(p.get('variant_error') for p in packets)
    print(f'Checked {len(packets)} records, {len(headers)} update headers and {len(maps)} maps; retained structural evidence.')

if __name__ == '__main__':
    main()
