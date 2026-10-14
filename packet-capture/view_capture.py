# SPDX-License-Identifier: MIT
"""Display recorded text packets, redacting login/session values by default."""
import argparse
import hashlib
import json
import re
from pathlib import Path

SAFE_TX_FIELDS = {'action', 'protocol', 'game_version', 'platformID', 'type'}
SENSITIVE = re.compile(r'pass|token|secret|auth|hash|(?:^|_)rid|(?:^|_)wk|mac|meta|name|email|(?:^|_)id$', re.I)


def redact(text, direction):
    lines = []
    for line in text.splitlines():
        key, separator, value = line.partition('|')
        if separator and ((direction == 'tx' and key not in SAFE_TX_FIELDS) or SENSITIVE.search(key)):
            line = key + '|<redacted>'
        # Remove token-shaped values embedded in otherwise ordinary messages.
        line = re.sub(r'\b[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]+\b', '<redacted-token>', line)
        line = re.sub(r'\b[0-9a-fA-F]{24,}\b', '<redacted-identifier>', line)
        lines.append(line)
    return '\n'.join(lines)


def render(folder):
    records = [json.loads(line) for line in (folder / 'events.jsonl').read_text().splitlines()]
    raw = (folder / 'packets.bin').read_bytes()
    first = next((r['qpc'] for r in records if r['kind'] in ('packet', 'event')), 0)
    frequency = records[0]['qpc_frequency']
    output = ['Capture: ' + folder.name, 'Final record: ' + records[-1]['kind']]
    for record in records:
        if record['kind'] not in ('packet', 'event'):
            continue
        elapsed = (record['qpc'] - first) / frequency
        prefix = f"#{record['sequence']} +{elapsed:.6f}s {record['direction'].upper()} connection={record['connection_id']}"
        if record.get('suppressed'):
            prefix += ' SUPPRESSED_APP_INTEGRITY_FAIL'
        if record['kind'] == 'event':
            output.append(prefix + f" EVENT type={record['event_type']} data={record['event_data']} endpoint={record['ipv4']}:{record['port']}")
            continue
        offset, size = record['blob_offset'], record['captured_length']
        payload = raw[offset:offset + size]
        if len(payload) != size:
            raise ValueError('Truncated packet blob')
        output.append(prefix + f" type={record['application_type']} bytes={size} channel={record['channel']} flags={record['packet_flags']} result={record['result']}")
        output.append('  header=' + payload[:4].hex(' ') + f' blob_offset={offset}')
        body = payload[4:]
        if record['application_type'] in (2, 3):
            zeroes = len(body) - len(body.rstrip(b'\0'))
            try:
                text = body.rstrip(b'\0').decode('utf-8')
                output.append('  trailing_nul_bytes=' + str(zeroes))
                output.extend('  ' + line for line in redact(text, record['direction']).splitlines())
            except UnicodeDecodeError:
                output.append('  non-UTF8 body sha256=' + hashlib.sha256(body).hexdigest())
        elif not body:
            output.append('  body=<empty>')
        else:
            output.append(f'  binary body bytes={len(body)} sha256=' + hashlib.sha256(body).hexdigest())
    return '\n'.join(output) + '\n'


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('folder', type=Path)
    parser.add_argument('--output', type=Path)
    args = parser.parse_args()
    result = render(args.folder)
    if args.output:
        args.output.write_text(result, encoding='utf-8')
    print(result, end='')
