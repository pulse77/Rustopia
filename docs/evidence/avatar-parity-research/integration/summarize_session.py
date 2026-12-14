"""Retain measured, noncredential research evidence from the isolated session."""
import hashlib
import json
from pathlib import Path
import re
import sys

ROOT=Path(__file__).resolve().parents[4]

def main():
    source=Path(sys.argv[1]).resolve()
    assert source.is_relative_to((ROOT/'client/validation').resolve())
    dest=Path(__file__).resolve().parent
    session=json.loads((source/'session.json').read_text())
    retained={}
    for label in ['pre-world','full-settled','right-input','jump-input','wheel-after','detailed-stationary']:
        p=source/(label+'.json')
        if not p.exists(): continue
        data=json.loads(p.read_text())
        # Player/camera/timing fields only. No account or machine identity fields.
        (dest/p.name).write_text(json.dumps(data,indent=2))
        s=data['samples']
        entry={'samples':len(s),'duration_seconds':s[-1]['t'] if s else 0,
               'sha256':hashlib.sha256(p.read_bytes()).hexdigest()}
        if s and 'position' in s[0]:
            entry.update(position_start=s[0]['position'],position_end=s[-1]['position'],
                         vx_range=[min(t['vx']['effective'] for t in s),max(t['vx']['effective'] for t in s)],
                         vy_range=[min(t['vy']['effective'] for t in s),max(t['vy']['effective'] for t in s)],
                         delta_ms_values=sorted({t['timing']['delta_ms'] for t in s}))
        retained[label]=entry
    # Record reproducible inputs without exporting the save or its backup.
    report={'date':'2026-10-09','session_directory':str(source),
            'reference_original_sha256':session['protected'][str(ROOT/'gameFiles/Growtopia v2-994/Growtopia.exe')],
            'reference_patched_sha256':next(b['sha256'] for b in session['backups'] if b['path'].endswith('Growtopia.debuggable.exe')),
            'source_items_sha256':session['protected'][str(ROOT/'gameFiles/Growtopia v2-994/items.dat')],
            'listener_sha256':session['protected'][str(ROOT/'GrowtopiaServer/server/login-listener-items.exe')],
            'initial_fixture':'legacy network v3, 834 records, 81127 bytes, rotate/add hash1740554172',
            'second_fixture':'supplied version26 converted in memory to network v3, 16434 records, 1597506 bytes, hash2788548286; 5560 missing nonessential texture omissions',
            'endpoint':'loopback HTTP80 and UDP17196; existing hosts mappings unchanged',
            'protected_files':json.loads((source/'preservation.json').read_text()),
            'observations':retained,
            'limitations':['No captured crash exception/exit code for first attempt',
                           'Brief injected key taps produced no sampled movement; mapping/event duration/focus not established',
                           'No held-key API used; no manual input timing established',
                           'No breakpoint or per-frame synchronized trace; polling may miss intermediate state',
                           'At continuation owned reference/listener processes were absent; cause of exit not retained',
                           'Converted modern item values are not established authentic2.994 values']}
    # Validate the stationary camera equation against one observed state.
    detail=json.loads((source/'detailed-stationary.json').read_text())['samples'][0]
    c=detail['camera']; p=c['target']; v=c['span']; scale=c['scale']; h=c['viewport'][1]; u=sum(detail['ui_boundaries'])
    expected=[p[0]-v[0]*0.5,p[1]-(v[1]*0.5-(1/scale[1])*(h*0.5-(u*0.5-32)))]
    report['stationary_camera_comparison']={'expected_unclamped_double_precision':expected,
                                          'observed_float32_origin':c['position'],
                                          'absolute_error':[abs(a-b) for a,b in zip(expected,c['position'])],
                                          'note':'Interior stationary case only; not a measurement of update ordering'}
    (dest/'runtime-summary.json').write_text(json.dumps(report,indent=2))
    # Export only lines describing transmissions/state transitions/items schema.
    # Login fields/device metadata and original local logs remain ignored/private.
    selected=[]
    for filename in ['server-stdout.txt','server-full-stdout.txt']:
        selected.append('--- '+filename+' ---')
        for line in (source/filename).read_text(errors='replace').splitlines():
            if any(token in line for token in ['ITEMS validated','ITEMS modern offline','ITEMS missing',
                                               'TX type=4 subtype=4 world=','TX type=4 subtype=9 inventory=',
                                               'callback=OnSpawn','callback=OnRequestWorldSelectMenu',
                                               'callback=OnSuperMainStart',' -> WORLD_',
                                               'action|enter_game','action|join_request']):
                selected.append(re.sub(r'127\.0\.0\.1:\d+','loopback-peer',line))
    (dest/'fixture-sequence.txt').write_text('\n'.join(selected)+'\n')
    print(json.dumps({'retained_labels':list(retained),'preservation':report['protected_files'],
                      'camera_error':report['stationary_camera_comparison']['absolute_error']}))

if __name__=='__main__': main()
