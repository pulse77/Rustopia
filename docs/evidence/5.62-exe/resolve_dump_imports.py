# SPDX-License-Identifier: MIT
"""Recover Windows import names for a Growtopia runtime dump.

Dumping and rebuilding the image for Ghidra clears the PE import directory, so
calls through import slots show up as bare pointers. The full-memory minidump
still holds every loaded DLL, so this script:

1. reads each DLL's export table from the dump's own memory (the exact bytes
   the game was running with; falls back to the DLL on disk only when the
   timestamp and image size match the module list);
2. scans the Growtopia image for 8-byte slots whose value is the start of an
   exported DLL symbol ("direct");
3. for slots the game's code calls or jumps through that do not point straight
   at an export, follows simple jump stubs (jmp rel, jmp [rip], mov reg/jmp reg,
   push/ret) up to a few hops ("stub");
4. writes a TSV for ApplyDumpImports.java plus a JSON report.

It only reads the dump. The JSON report contains module paths from the dump
machine; keep it with the dump, outside the repository.

Usage: python resolve_dump_imports.py <dump.dmp> --output <directory>
"""
import argparse
import bisect
from collections import Counter, defaultdict
import json
import mmap
from pathlib import Path
import re
import struct

EXEC = 0x20000000
MAX_STUB_HOPS = 6


class Dump:
    def __init__(self, path):
        self.file = path.open('rb')
        self.data = mmap.mmap(self.file.fileno(), 0, access=mmap.ACCESS_READ)
        sig, _version, count, directory = struct.unpack_from('<4sIII', self.data, 0)
        flags, = struct.unpack_from('<Q', self.data, 24)
        if sig != b'MDMP' or not flags & 2:
            raise ValueError('Expected a full-memory minidump')
        streams = {}
        for i in range(count):
            kind, size, rva = struct.unpack_from('<III', self.data, directory + i * 12)
            if kind:
                streams[kind] = (rva, size)
        self.streams = streams
        if 4 not in streams or 9 not in streams:
            raise ValueError('Dump lacks the module list or full-memory list')
        rva, _ = streams[4]
        module_count, = struct.unpack_from('<I', self.data, rva)
        self.modules = []
        for i in range(module_count):
            base, size, checksum, stamp, name_rva = struct.unpack_from('<QIIII', self.data, rva + 4 + i * 108)
            length, = struct.unpack_from('<I', self.data, name_rva)
            path_text = self.data[name_rva + 4:name_rva + 4 + length].decode('utf-16le')
            self.modules.append(dict(path=path_text, name=path_text.replace('\\', '/').rsplit('/', 1)[-1],
                                     base=base, size=size, checksum=checksum, timestamp=stamp))
        self.modules.sort(key=lambda m: m['base'])
        self.module_bases = [m['base'] for m in self.modules]
        rva, _ = streams[9]
        range_count, payload = struct.unpack_from('<QQ', self.data, rva)
        ranges = []
        for i in range(range_count):
            start, size = struct.unpack_from('<QQ', self.data, rva + 16 + i * 16)
            ranges.append((start, start + size, payload))
            payload += size
        if payload > len(self.data):
            raise ValueError('Full-memory payload is truncated')
        ranges.sort()
        self.ranges = ranges
        self.range_starts = [r[0] for r in ranges]

    def read(self, address, size):
        """Bytes at a virtual address, or None if any part was not captured."""
        out = bytearray()
        while size > 0:
            i = bisect.bisect_right(self.range_starts, address) - 1
            if i < 0:
                return None
            start, stop, offset = self.ranges[i]
            if address >= stop:
                return None
            take = min(size, stop - address)
            out += self.data[offset + address - start:offset + address - start + take]
            address += take
            size -= take
        return bytes(out)

    def read_filled(self, address, size):
        """Bytes at an address range with uncaptured pieces zero-filled."""
        out = bytearray(size)
        end = address + size
        i = max(0, bisect.bisect_right(self.range_starts, address) - 1)
        while i < len(self.ranges) and self.ranges[i][0] < end:
            start, stop, offset = self.ranges[i]
            a, b = max(address, start), min(end, stop)
            if a < b:
                out[a - address:b - address] = self.data[offset + a - start:offset + b - start]
            i += 1
        return bytes(out)

    def module_at(self, address):
        i = bisect.bisect_right(self.module_bases, address) - 1
        if i >= 0 and address < self.modules[i]['base'] + self.modules[i]['size']:
            return self.modules[i]
        return None


class PeView:
    """Reads a PE either from dump memory (by RVA) or from a file on disk."""

    def __init__(self, reader, size):
        self.reader = reader
        self.size = size
        head = reader(0, 0x1000)
        if not head or head[:2] != b'MZ':
            raise ValueError('no PE header')
        pe, = struct.unpack_from('<I', head, 0x3c)
        if head[pe:pe + 4] != b'PE\0\0':
            raise ValueError('bad PE signature')
        self.timestamp, = struct.unpack_from('<I', head, pe + 8)
        nsections, = struct.unpack_from('<H', head, pe + 6)
        optional_size, = struct.unpack_from('<H', head, pe + 20)
        optional = pe + 24
        magic, = struct.unpack_from('<H', head, optional)
        directories = optional + (112 if magic == 0x20b else 96)
        self.image_size, = struct.unpack_from('<I', head, optional + 56)
        self.export_rva, self.export_size = struct.unpack_from('<II', head, directories)
        self.sections = []
        for i in range(nsections):
            off = optional + optional_size + i * 40
            vsize, rva, raw_size, raw_offset = struct.unpack_from('<IIII', head, off + 8)
            characteristics, = struct.unpack_from('<I', head, off + 36)
            self.sections.append(dict(name=head[off:off + 8].rstrip(b'\0').decode('ascii', 'replace'),
                                      rva=rva, vsize=max(vsize, raw_size), raw_offset=raw_offset,
                                      raw_size=raw_size, characteristics=characteristics))

    def is_exec_rva(self, rva):
        return any(s['rva'] <= rva < s['rva'] + s['vsize'] and s['characteristics'] & EXEC for s in self.sections)

    def exports(self):
        """{rva: [names]} for non-forwarded exports; ordinal-only exports get 'Ordinal_<n>'."""
        if not self.export_rva:
            return '', {}, {}
        d = self.reader(self.export_rva, 40)
        if not d:
            raise ValueError('export directory not readable')
        name_rva, ordinal_base, nfunctions, nnames, functions, names, ordinals = struct.unpack_from('<IIIIIII', d, 12)
        dll_name = self._cstring(name_rva) or ''
        rvas = struct.unpack_from('<%dI' % nfunctions, self.reader(functions, nfunctions * 4) or b'') if nfunctions else ()
        if len(rvas) != nfunctions:
            raise ValueError('export address table not readable')
        name_rvas = struct.unpack('<%dI' % nnames, self.reader(names, nnames * 4)) if nnames else ()
        name_ordinals = struct.unpack('<%dH' % nnames, self.reader(ordinals, nnames * 2)) if nnames else ()
        named = defaultdict(list)
        for nrva, index in zip(name_rvas, name_ordinals):
            named[index].append(self._cstring(nrva))
        result = defaultdict(list)
        forwarders = {}
        for index, rva in enumerate(rvas):
            if not rva:
                continue
            labels = named.get(index) or ['Ordinal_%d' % (ordinal_base + index)]
            if self.export_rva <= rva < self.export_rva + self.export_size:
                forwarders[tuple(labels)] = self._cstring(rva)
                continue
            result[rva].extend(labels)
        return dll_name, result, forwarders

    def _cstring(self, rva, limit=512):
        raw = self.reader(rva, limit) or b''
        return raw.split(b'\0', 1)[0].decode('ascii', 'replace')


def disk_reader(path):
    data = Path(path).read_bytes()
    probe = PeView(lambda rva, n: data[rva:rva + n] if rva < 0x1000 else None, len(data))

    def reader(rva, n):
        if rva + n <= 0x1000:
            return data[rva:rva + n]
        for s in probe.sections:
            if s['rva'] <= rva < s['rva'] + s['raw_size']:
                off = s['raw_offset'] + rva - s['rva']
                return data[off:off + n]
        return None
    return reader


def load_exports(dump, module, notes):
    base = module['base']
    try:
        view = PeView(lambda rva, n: dump.read(base + rva, n), module['size'])
        result = view.exports()
        source = 'dump'
    except (ValueError, struct.error) as error:
        # Fall back to disk only if the file is the same build that was loaded.
        try:
            reader = disk_reader(module['path'])
            view = PeView(reader, None)
            if view.timestamp != module['timestamp'] or view.image_size != module['size']:
                notes.append('%s: dump export table unreadable (%s); disk copy differs, skipped' % (module['name'], error))
                return None
            result = view.exports()
            source = 'disk'
        except (OSError, ValueError, struct.error) as disk_error:
            notes.append('%s: exports unavailable (%s; disk: %s)' % (module['name'], error, disk_error))
            return None
    dll_name, by_rva, forwarders = result
    return dict(view=view, dll=dll_name or module['name'], exports=by_rva, forwarders=forwarders, source=source)


def decode_hop(dump, address):
    """One jump-stub hop: returns the next address, or None if not a recognised stub."""
    code = dump.read(address, 16)
    if not code:
        return None
    b = code
    if b[0] == 0xE9:
        return address + 5 + struct.unpack_from('<i', b, 1)[0]
    if b[0] == 0xEB:
        return address + 2 + struct.unpack_from('<b', b, 1)[0]
    start = 1 if b[0] in (0x48, 0x40) and b[1] == 0xFF else 0
    if b[start] == 0xFF and b[start + 1] == 0x25:
        slot = address + start + 6 + struct.unpack_from('<i', b, start + 2)[0]
        raw = dump.read(slot, 8)
        return struct.unpack('<Q', raw)[0] if raw else None
    if b[0] == 0x48 and b[1] == 0xB8 and b[10:12] == b'\xff\xe0':   # mov rax, imm64; jmp rax
        return struct.unpack_from('<Q', b, 2)[0]
    if b[0] == 0x49 and b[1] == 0xBB and b[10:13] == b'\x41\xff\xe3':  # mov r11, imm64; jmp r11
        return struct.unpack_from('<Q', b, 2)[0]
    if b[0] == 0x68 and b[5:9] == b'\xc7\x44\x24\x04' and b[13] == 0xC3:  # push lo; mov [rsp+4], hi; ret
        return struct.unpack_from('<I', b, 1)[0] | (struct.unpack_from('<I', b, 9)[0] << 32)
    return None


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('dump', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--module', default='growtopia.exe')
    args = parser.parse_args()

    dump = Dump(args.dump)
    mains = [m for m in dump.modules if m['name'].lower() == args.module.lower()]
    if len(mains) != 1:
        raise SystemExit('Expected exactly one %s in the module list' % args.module)
    main_module = mains[0]
    base, size = main_module['base'], main_module['size']
    image = dump.read_filled(base, size)
    main_view = PeView(lambda rva, n: image[rva:rva + n] if rva + n <= size else None, size)

    notes = []
    export_cache = {}

    def exports_for(module):
        key = module['base']
        if key not in export_cache:
            export_cache[key] = load_exports(dump, module, notes)
        return export_cache[key]

    def resolve_direct(value):
        module = dump.module_at(value)
        if module is None or module is main_module:
            return None, module
        info = exports_for(module)
        if not info:
            return None, module
        names = info['exports'].get(value - module['base'])
        if not names:
            return None, module
        return dict(module=module, info=info, rva=value - module['base'], names=names), module

    # Code references: call/jmp [rip+d] and mov reg, [rip+d] in executable sections.
    code_refs = Counter()
    ref_kind = defaultdict(set)
    ref_sample = {}
    patterns = [(re.compile(rb'\xff[\x15\x25]', re.S), 2, 6, {0x15: 'call', 0x25: 'jmp'}),
                (re.compile(rb'[\x48\x4c]\x8b[\x05\x0d\x15\x1d\x25\x2d\x35\x3d]', re.S), 3, 7, None)]
    for section in main_view.sections:
        if not section['characteristics'] & EXEC:
            continue
        lo, hi = section['rva'], min(size, section['rva'] + section['vsize'])
        body = image[lo:hi]
        for regex, disp_at, length, kinds in patterns:
            for match in regex.finditer(body):
                at = match.start()
                if at + length > len(body):
                    continue
                disp, = struct.unpack_from('<i', body, at + disp_at)
                slot_rva = lo + at + length + disp
                if 0 <= slot_rva <= size - 8 and slot_rva % 8 == 0:
                    code_refs[slot_rva] += 1
                    ref_kind[slot_rva].add(kinds[body[at + 1]] if kinds else 'load')
                    ref_sample.setdefault(slot_rva, base + lo + at)

    # Every aligned qword in the image that points at an export start.
    slots = {}
    lo_mod = min(m['base'] for m in dump.modules)
    hi_mod = max(m['base'] + m['size'] for m in dump.modules)
    for index, (value,) in enumerate(struct.iter_unpack('<Q', image[:size - size % 8])):
        if lo_mod <= value < hi_mod:
            hit, _ = resolve_direct(value)
            if hit:
                slots[index * 8] = dict(value=value, hit=hit, via='direct', chain=[])

    # Code-referenced slots that do not point straight at an export: follow stubs.
    unresolved = []
    category = Counter()
    for slot_rva in code_refs:
        if slot_rva in slots:
            continue
        value, = struct.unpack_from('<Q', image, slot_rva)
        if value == 0:
            category['null'] += 1
            continue
        chain, current, hit = [], value, None
        for _ in range(MAX_STUB_HOPS):
            nxt = decode_hop(dump, current)
            if nxt is None:
                break
            chain.append(nxt)
            hit, _ = resolve_direct(nxt)
            if hit:
                break
            current = nxt
        if hit:
            slots[slot_rva] = dict(value=value, hit=hit, via='stub', chain=chain)
            continue
        final = chain[-1] if chain else value
        if dump.module_at(final) is main_module and main_view.is_exec_rva(final - base):
            # Function pointer or jump thunk into the game's own code (e.g. CFG dispatch).
            category['internal_code'] += 1
            continue
        module = dump.module_at(value)
        if module is main_module:
            category['internal_other'] += 1
        elif module is not None:
            category['module_non_export'] += 1
        else:
            category['outside_modules'] += 1
        if 'call' in ref_kind[slot_rva] or 'jmp' in ref_kind[slot_rva]:
            raw = dump.read(value, 16)
            unresolved.append(dict(slot_va=hex(base + slot_rva), value=hex(value),
                                   target=('%s+0x%x' % (module['name'], value - module['base'])) if module else 'unmapped/heap',
                                   code_refs=code_refs[slot_rva], kinds=sorted(ref_kind[slot_rva]),
                                   first_ref=hex(ref_sample[slot_rva]), bytes=raw.hex() if raw else None))

    # Aliases: forwarders elsewhere that point at the resolved symbol (e.g. kernel32!HeapAlloc -> ntdll).
    alias_index = defaultdict(list)
    for module in dump.modules:
        info = export_cache.get(module['base'])
        if not info:
            continue
        for labels, target in info['forwarders'].items():
            if target and '.' in target:
                lib, sym = target.rsplit('.', 1)
                for label in labels:
                    alias_index[(lib.lower().removesuffix('.dll'), sym)].append('%s!%s' % (info['dll'], label))

    rows = []
    per_dll = Counter()
    for slot_rva in sorted(slots):
        entry = slots[slot_rva]
        hit = entry['hit']
        dll = hit['info']['dll']
        names = sorted(set(hit['names']), key=lambda n: (n.startswith('_') or n.startswith('Ordinal_'), len(n), n))
        stem = dll.lower().removesuffix('.dll')
        aliases = sorted({a for n in names for a in alias_index.get((stem, n), [])})
        kind = 'function' if hit['info']['view'].is_exec_rva(hit['rva']) else 'data'
        per_dll[dll] += 1
        rows.append(dict(slot_va=hex(base + slot_rva), value=hex(entry['value']), library=dll, name=names[0],
                         other_names=names[1:], forwarder_aliases=aliases, kind=kind, via=entry['via'],
                         stub_chain=[hex(c) for c in entry['chain']], code_refs=code_refs.get(slot_rva, 0),
                         ref_kinds=sorted(ref_kind.get(slot_rva, ())), export_source=hit['info']['source'],
                         section=next((s['name'] for s in main_view.sections
                                       if s['rva'] <= slot_rva < s['rva'] + s['vsize']), '?')))

    args.output.mkdir(parents=True, exist_ok=True)
    tsv = args.output / 'dump-imports.tsv'
    with tsv.open('w', encoding='utf-8', newline='\n') as out:
        out.write('# image_base=%s module=%s timestamp=0x%x size=0x%x\n' % (hex(base), main_module['name'],
                                                                          main_module['timestamp'], size))
        out.write('#slot_va\tvalue\tlibrary\tname\tother_names\tkind\tvia\tcode_refs\n')
        for r in rows:
            other = ','.join(r['other_names'] + r['forwarder_aliases'])
            out.write('\t'.join([r['slot_va'], r['value'], r['library'], r['name'], other, r['kind'],
                                 r['via'], str(r['code_refs'])]) + '\n')
        for u in unresolved:
            out.write('\t'.join([u['slot_va'], u['value'], '', '', '', 'unresolved', u['target'],
                                 str(u['code_refs'])]) + '\n')
    summary = dict(module=main_module['name'], image_base=hex(base), image_size=size,
                   resolved_slots=len(rows), resolved_direct=sum(r['via'] == 'direct' for r in rows),
                   resolved_stub=sum(r['via'] == 'stub' for r in rows),
                   resolved_with_code_refs=sum(r['code_refs'] > 0 for r in rows),
                   code_referenced_slots=len(code_refs), unresolved_called_slots=len(unresolved),
                   other_code_referenced=dict(category), per_library=dict(per_dll.most_common()),
                   export_sources=dict(Counter(i['source'] for i in export_cache.values() if i)),
                   notes=notes)
    report = dict(summary=summary, slots=rows, unresolved=unresolved,
                  modules=[dict(name=m['name'], path=m['path'], base=hex(m['base']), size=m['size'],
                                timestamp=hex(m['timestamp'])) for m in dump.modules])
    (args.output / 'dump-imports.json').write_text(json.dumps(report, indent=2) + '\n', encoding='utf-8')
    print(json.dumps(summary, indent=2))


if __name__ == '__main__':
    main()
