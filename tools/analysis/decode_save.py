#!/usr/bin/env python3
"""Decode Growtopia save.dat records without changing the source file.

The supplied save has a little-endian u32 header (1), followed by records:
u32 type, u32 key length, key bytes, typed value; type 0 ends the stream.
Types observed here: 1 (float32), 2 (length-prefixed bytes), 5 and 9
(four-byte integers). Type 9 is interpreted as signed, following the
Variant convention; this sample's zero value cannot establish signedness.
Password candidates use the supplied hint's algorithm, not verified client
decryption. No candidate is asserted to be the actual password.
"""

import argparse
import json
import math
from pathlib import Path
import struct
import sys


DEFAULT_SAVE = (
    Path(__file__).resolve().parents[1]
    / "GrowtopiaServer" / "GrowtopiaGame" / "save.dat"
)
TYPE_NAMES = {1: "float32", 2: "string", 5: "uint32", 9: "int32"}


class DecodeError(ValueError):
    """Invalid or unsupported save data."""


class Reader:
    def __init__(self, data):
        self.data = data
        self.offset = 0

    def take(self, size):
        if size > len(self.data) - self.offset:
            raise DecodeError(
                f"Truncated data at 0x{self.offset:x}: need {size} bytes, "
                f"have {len(self.data) - self.offset}"
            )
        start = self.offset
        self.offset += size
        return self.data[start:self.offset]

    def unpack(self, fmt):
        return struct.unpack(fmt, self.take(struct.calcsize(fmt)))[0]

    def blob(self):
        return self.take(self.unpack("<I"))


def password_candidates(encoded):
    """Return all allowed-character candidates from the hint's modulo-255 rule.

    Keep bytes intact (including literal 'rid') and preserve case-distinct
    candidates. Filtering is a heuristic and can exclude a valid password.
    """
    if not encoded:
        return []
    allowed = set(b"@ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+,-.")
    results = []
    seen = set()
    for offset in range(-128, 128):
        candidate = bytes((byte + offset - index) % 255
                          for index, byte in enumerate(encoded))
        if all(byte in allowed for byte in candidate) and candidate not in seen:
            seen.add(candidate)
            results.append({"offset": offset, "text": candidate.decode("ascii")})
    return results


def decode_save(data, include_password_candidates=False):
    reader = Reader(data)
    header = reader.unpack("<I")
    if header != 1:
        raise DecodeError(f"Unsupported save header {header}; expected 1")
    records = []
    while True:
        start = reader.offset
        type_id = reader.unpack("<I")
        if type_id == 0:
            if reader.offset != len(data):
                raise DecodeError(f"Trailing data after terminator at 0x{reader.offset:x}")
            break
        if type_id not in TYPE_NAMES:
            raise DecodeError(f"Unsupported type {type_id} at 0x{start:x}")
        key_bytes = reader.blob()
        if not key_bytes:
            raise DecodeError(f"Empty key at 0x{start:x}")
        try:
            key = key_bytes.decode("ascii")
        except UnicodeDecodeError as exc:
            raise DecodeError(f"Non-ASCII key at 0x{start:x}") from exc
        record = {"offset": start, "key": key, "type_id": type_id,
                  "type": TYPE_NAMES[type_id]}
        if type_id == 2:
            raw = reader.blob()
            # Latin-1 gives a lossless byte-to-character view; retain exact bytes
            # as hex too, including obfuscated passwords and non-text strings.
            record.update(value=raw.decode("latin-1"), raw_hex=raw.hex())
            if key == "tankid_password" and include_password_candidates:
                record["password_candidates_unverified"] = password_candidates(raw)
        else:
            fmt = {1: "<f", 5: "<I", 9: "<i"}[type_id]
            raw = reader.take(4)
            value = struct.unpack(fmt, raw)[0]
            if type_id == 1 and not math.isfinite(value):
                # JSON has no NaN or infinity literals.
                record.update(value=str(value), raw_hex=raw.hex())
            else:
                record["value"] = value
        records.append(record)
    return {"header": header, "byte_length": len(data), "records": records}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("path", nargs="?", type=Path, default=DEFAULT_SAVE,
                        help="save.dat path (default: this project's GrowtopiaGame/save.dat)")
    parser.add_argument("-o", "--output", type=Path, help="write JSON here instead of stdout")
    parser.add_argument("--password-candidates", action="store_true",
                        help="include unverified password candidates based on the supplied hint")
    args = parser.parse_args(argv)
    try:
        if args.output and (
            args.output.resolve() == args.path.resolve()
            or (args.output.exists() and args.output.samefile(args.path))
        ):
            raise DecodeError("Output must not overwrite the input save file")
        result = decode_save(args.path.read_bytes(), args.password_candidates)
        result["source"] = str(args.path.resolve())
        rendered = json.dumps(result, indent=2, ensure_ascii=True, allow_nan=False) + "\n"
        if args.output:
            args.output.write_text(rendered, encoding="utf-8")
        else:
            sys.stdout.write(rendered)
    except (OSError, DecodeError) as exc:
        print(f"decode_save: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
