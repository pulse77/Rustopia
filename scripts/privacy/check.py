"""Check staged blobs or reachable history without printing matched data."""
import gzip
import io
import json
from pathlib import Path
import re
import subprocess
import sys

LIMIT = 32 * 1024 * 1024
HOME = re.compile(rb'(?i)(?:[a-z]:[\\/]+users[\\/]+|/(?:users|home)/)[^\\/"\s]+')
DEVICE = re.compile(rb'(?i)\b(?:desktop|laptop)-[a-z0-9]{6,}\b|instances[\\/]+[a-f0-9]{32}\b')
CREDENTIAL = re.compile(rb'(?i)\b(?:gh[pousr]_\w{30,}|github_pat_\w{30,}|eyJ[\w-]{12,}\.[\w-]+\.[\w-]+|AKIA[A-Z0-9]{16})')
PRIVATE = re.compile(rb'(?i)(?:^|/)(?:privacy-local\.json|packets\.bin|\.env(?:\.local)?|[^/]+\.(?:dmp|mdmp|pcapng?|bundle|zip|p12|pfx))$')


def git(*args):
    return subprocess.check_output(['git', *args])


def rules():
    path = Path(git('rev-parse', '--git-common-dir').decode().strip()) / 'privacy-local.json'
    return json.loads(path.read_text(encoding='utf-8-sig')) if path.exists() else {}


def payload(data):
    if data.startswith(b'\x1f\x8b'):
        with gzip.GzipFile(fileobj=io.BytesIO(data)) as stream:
            data = stream.read(LIMIT + 1)
    if len(data) > LIMIT:
        raise SystemExit('Privacy review required for oversized data.')
    if data.startswith((b'\xff\xfe', b'\xfe\xff')):
        data = data.decode('utf-16').encode()
    return data


def inspect(data, terms, label):
    data = data.replace(b'\0', b'').lower()
    if CREDENTIAL.search(data):
        raise SystemExit(f'Possible credential in {label}.')
    if HOME.search(data) or DEVICE.search(data) or any(term in data for term in terms):
        raise SystemExit(f'Personal path, identifier or local denylist match in {label}.')


def check(mode, *args):
    terms = [k.lower().encode() for k in rules()]
    if mode == 'staged':
        paths = git('diff', '--cached', '--name-only', '--no-renames', '--diff-filter=ACMT', '-z')
        objects = [b':' + path for path in paths.split(b'\0') if path]
    elif mode == 'history':
        rev, ref = args
        inspect(ref.encode(), terms, 'ref name')
        paths = git('log', '--format=', '--name-only', '--no-renames', '-z', rev, '--')
        objects = git('rev-list', '--objects', '--no-object-names', rev, '--').splitlines()
    else:
        raise SystemExit('Expected staged or history REVISION REF.')
    for path in set(paths.split(b'\0')):
        if PRIVATE.search(path):
            raise SystemExit('Private artifact detected. Keep it outside Git.')
        inspect(path, terms, 'filename')
    with subprocess.Popen(['git', 'cat-file', '--batch', '-Z'], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE) as proc:
        for index, obj in enumerate(objects, 1):
            proc.stdin.write(obj + b'\0')
            proc.stdin.flush()
            header = bytearray()
            while (byte := proc.stdout.read(1)) != b'\0':
                if not byte or len(header) > 128:
                    raise SystemExit('Cannot read Git object.')
                header.extend(byte)
            oid, kind, size = header.split()
            if int(size) > LIMIT:
                raise SystemExit('Oversized Git object. Keep raw captures private.')
            data = proc.stdout.read(int(size))
            if proc.stdout.read(1) != b'\0':
                raise SystemExit('Incomplete Git object.')
            if kind != b'tree':
                inspect(payload(data) if kind == b'blob' else data, terms,
                        f'object {oid[:10].decode()} (entry {index})')
        proc.stdin.close()
        if proc.wait():
            raise SystemExit('Git object scan failed.')


if __name__ == '__main__':
    check(*sys.argv[1:])
