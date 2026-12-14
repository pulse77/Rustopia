"""Own one bounded reference-client session; protect save and supplied files.

This helper launches processes and hashes/restores files. It does not inject input,
patch gameplay, or claim measurements. UI actions use the Computer Use tool.
Run prepare once, then cleanup with its printed session directory.
"""
import ctypes
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[4]
PATCHED = ROOT / 'gameFiles/patched/Growtopia-v2.994-debuggable'
SAVE = Path(os.environ['LOCALAPPDATA']) / 'Growtopia/save.dat'

def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def save_fixture(data):
    # Preserve all unknown records exactly, replace only guest-login settings.
    assert struct.unpack_from('<I', data)[0] == 1
    pos = 4
    records = []
    replacements = {b'tankid_checkbox': (5, struct.pack('<I', 0)),
                    b'name': (2, struct.pack('<I', 11) + b'ParityProbe')}
    while True:
        start = pos
        typ, = struct.unpack_from('<I', data, pos); pos += 4
        if typ == 0:
            break
        n, = struct.unpack_from('<I', data, pos); pos += 4
        key = data[pos:pos+n]; pos += n
        if typ == 2:
            n, = struct.unpack_from('<I', data, pos); pos += 4+n
        else:
            pos += {1:4, 3:8, 4:12, 5:4, 8:16, 9:4}[typ]
        if key not in replacements:
            records.append(data[start:pos])
    for key, (typ, value) in replacements.items():
        records.append(struct.pack('<II', typ, len(key)) + key + value)
    return struct.pack('<I', 1) + b''.join(records) + b'\0'*4

def main():
    if sys.argv[1] == 'prepare':
        # Query only process names to enforce singleton without touching other apps.
        names = subprocess.check_output(['tasklist', '/FO', 'CSV', '/NH'], text=True)
        if any('growtopia' in line.lower() for line in names.splitlines()):
            raise RuntimeError('An existing Growtopia process must be handled first')
        out = ROOT / 'client/validation' / ('avatar-parity-' + str(time.time_ns()))
        out.mkdir(parents=True)
        manifest = {'directory':str(out), 'started_utc':time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()),
                    'protected':{}, 'save_path':str(SAVE), 'processes':{}}
        for base in [ROOT/'gameFiles/Growtopia v2-994', ROOT/'GrowtopiaServer/server', ROOT/'GrowtopiaServer/GrowtopiaGame']:
            for p in base.rglob('*'):
                if p.is_file(): manifest['protected'][str(p)] = digest(p)
        for p in [SAVE, PATCHED/'items.dat', PATCHED/'Growtopia.debuggable.exe']:
            if p.exists():
                dst = out / ('backup-' + p.name)
                shutil.copy2(p, dst)
                manifest.setdefault('backups', []).append({'path':str(p), 'backup':str(dst), 'sha256':digest(p)})
        (out/'session.json').write_text(json.dumps(manifest, indent=2))
        SAVE.write_bytes(save_fixture(SAVE.read_bytes()))
        exe = out/'listener.exe'
        shutil.copy2(ROOT/'GrowtopiaServer/server/login-listener-items.exe', exe)
        items = ROOT/'gameFiles/Growtopia v2-994/items.dat' if '--full-items' in sys.argv else ROOT/'GrowtopiaServer/GrowtopiaGame/items-legacy-avatar.dat'
        manifest['fixture_items'] = str(items)
        server = subprocess.Popen([str(exe), '--http-port','80','--port','17196','--join-stage','all',
                                   '--items',str(items),
                                   '--assets',str(PATCHED)], cwd=out,
                                  stdout=(out/'server-stdout.txt').open('w'), stderr=(out/'server-stderr.txt').open('w'),
                                  creationflags=subprocess.CREATE_NO_WINDOW)
        manifest['processes']['server'] = server.pid
        (out/'session.json').write_text(json.dumps(manifest, indent=2))
        time.sleep(1)
        if server.poll() is not None: raise RuntimeError('Fixture listener failed; run cleanup')
        client = subprocess.Popen([str(PATCHED/'Growtopia.debuggable.exe')], cwd=PATCHED)
        manifest['processes']['client'] = client.pid
        (out/'session.json').write_text(json.dumps(manifest, indent=2))
        print(json.dumps({'directory':str(out),'processes':manifest['processes']}))
    elif sys.argv[1] == 'cleanup':
        out = Path(sys.argv[2]).resolve()
        assert out.is_relative_to((ROOT/'client/validation').resolve())
        manifest = json.loads((out/'session.json').read_text())
        # Caller stops owned processes before restoration; refuse while alive.
        names = subprocess.check_output(['tasklist','/FO','CSV','/NH'],text=True)
        for pid in manifest['processes'].values():
            if any(('"'+str(pid)+'"') in line for line in names.splitlines()):
                raise RuntimeError(f'Owned process {pid} still running')
        for b in manifest['backups']:
            if b['path'].endswith('Growtopia.debuggable.exe'):
                assert digest(Path(b['path'])) == b['sha256']
            else:
                shutil.copy2(b['backup'], b['path'])
            assert digest(Path(b['path'])) == b['sha256']
        changed = [p for p,h in manifest['protected'].items() if not Path(p).exists() or digest(Path(p)) != h]
        result = {'protected_file_count':len(manifest['protected']), 'changed':changed,'backups_restored':True}
        (out/'preservation.json').write_text(json.dumps(result,indent=2))
        print(json.dumps(result)); assert not changed

if __name__ == '__main__': main()
