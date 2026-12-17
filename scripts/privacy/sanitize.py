"""Write a separate, reviewable UTF-8 copy of a local text capture."""
import argparse
import gzip
from pathlib import Path
import re

from check import HOME, DEVICE, inspect, payload, rules


def sanitize(data, mapping):
    data = HOME.sub(b'<HOME>', data)
    data = DEVICE.sub(b'<DEVICE>', data)
    for key in sorted(mapping, key=len, reverse=True):
        replacement = mapping[key].encode()
        data = re.sub(re.escape(key.encode()), lambda _: replacement, data, flags=re.I)
    inspect(data, [k.lower().encode() for k in mapping], 'sanitized output')
    return data


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', type=Path)
    parser.add_argument('destination', type=Path)
    args = parser.parse_args()
    data = payload(args.source.read_bytes())
    data.decode('utf-8')
    if b'\0' in data:
        parser.error('Expected a text capture.')
    result = sanitize(data, rules())
    if args.destination.suffix == '.gz':
        result = gzip.compress(result, mtime=0)
    with args.destination.open('xb') as output:
        output.write(result)
