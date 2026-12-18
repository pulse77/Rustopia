# SPDX-License-Identifier: MIT
"""Classify protector (.xps) entry points in a Growtopia runtime dump.

Two parts:

* Static (no extra packages): byte-level census of calls/jumps from .text into
  .xps, against a chance baseline (the dump's .pdata is scrambled and unusable).

* Emulation (needs `pip install unicorn`): runs every .text -> .xps call/jump
  target found by ExportXpsCallSites.java in an x86-64 emulator backed by the
  dump's memory, one target at a time in a fresh emulator, and records where
  control ends up:
    import      reached the start of a DLL export      -> hidden import call
    dll_inner   reached a DLL, not at an export start
    no_module   left the image into memory no loaded module owns (allocated code)
    redirect    jumped to other game code in .text     -> thunk to that function
    returned    came back to the caller                -> helper or finished VM code
    limit       still running after --limit instructions (typical of a VM)
    fault       touched memory the dump does not have, or invalid code

Only the dump file is read. Outputs go to --output:
  xps-stubs.json  full report (contains module paths: keep it outside the repo)
  xps-stubs.tsv   rows for ApplyDumpImports.java (import and redirect stubs)

Usage:
  python emulate_xps_stubs.py <dump.dmp> --output <dir> --static-only
  python emulate_xps_stubs.py <dump.dmp> --output <dir> --callsites xps-callsites.tsv
"""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import struct
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
from resolve_dump_imports import Dump, PeView, load_exports, EXEC  # noqa: E402

PAGE = 0x1000
STACK_BASE, STACK_SIZE = 0x7ff0_0000_0000, 0x100000  # outside any user-mode mapping in the dump


def first_teb(dump):
    """TEB of the first recorded thread (for gs:[...] accesses), or 0."""
    if 3 not in dump.streams:
        return 0
    rva, _ = dump.streams[3]
    count, = struct.unpack_from('<I', dump.data, rva)
    if not count:
        return 0
    return struct.unpack_from('<Q', dump.data, rva + 4 + 16)[0]


def static_scan(image, view, base):
    """Byte-level census of .text -> .xps rel32 calls/jumps, with a chance baseline.

    The dump's .pdata is scrambled by the protector, so function starts cannot be
    taken from it. Instead: (a) 16-aligned offsets after padding are treated as
    likely function starts and checked for an entry jump into .xps; (b) every
    E8/E9 byte in .text is decoded as rel32 and its target counted if it lands in
    .xps, and also if it lands in a same-size region past the image, which only
    chance can hit. Real traffic = into_xps - control.
    """
    import re
    sections = {s['name']: s for s in view.sections}
    text = sections.get('.text')
    xps = [(s['rva'], s['rva'] + s['vsize']) for s in view.sections
           if s['name'].startswith('.xps') and s['characteristics'] & EXEC]
    if not text or not xps:
        return dict(note='missing .text or executable .xps section')
    lo, hi = text['rva'], text['rva'] + text['vsize']
    in_xps = lambda r: any(a <= r < b for a, b in xps)
    span = sum(b - a for a, b in xps)
    control = (len(image) + 0x1000000, len(image) + 0x1000000 + span)
    starts = entry_jumps = 0
    for off in range(lo + 16, hi, 16):
        if image[off - 1] in (0xCC, 0x90, 0xC3) and image[off] not in (0xCC, 0x00):
            starts += 1
            if image[off] == 0xE9 and in_xps(off + 5 + struct.unpack_from('<i', image, off + 1)[0]):
                entry_jumps += 1
    into, chance, first = Counter(), Counter(), Counter()
    for match in re.finditer(rb'[\xE8\xE9]', image[lo:hi]):
        off = lo + match.start()
        if off + 5 > hi:
            continue
        kind = 'call' if image[off] == 0xE8 else 'jmp'
        target = off + 5 + struct.unpack_from('<i', image, off + 1)[0]
        if in_xps(target):
            into[kind] += 1
            if kind == 'call':
                first['0x%02x' % image[target]] += 1
        elif control[0] <= target < control[1]:
            chance[kind] += 1
    return dict(likely_function_starts=starts, function_entry_jumps_into_xps=entry_jumps,
                rel32_into_xps=dict(into), rel32_chance_baseline=dict(chance),
                estimated_real={k: into[k] - chance[k] for k in into},
                call_target_first_bytes=dict(first.most_common(12)),
                text_zero_byte_percent=round(100 * image[lo:hi].count(0) / (hi - lo), 1))


def read_callsites(path, base):
    lines = Path(path).read_text(encoding='utf-8').splitlines()
    if not lines or not lines[0].startswith('# image_base='):
        raise SystemExit('Not an ExportXpsCallSites.java output file')
    tsv_base = int(lines[0].split()[1].split('=')[1], 16)
    if tsv_base != base:
        raise SystemExit('Call-site file image base 0x%x does not match dump 0x%x' % (tsv_base, base))
    sites = defaultdict(list)
    for line in lines[1:]:
        if not line or line.startswith('#'):
            continue
        callsite, mnemonic, target, length, function = (line.split('\t') + [''] * 5)[:5]
        sites[int(target, 16)].append(dict(callsite=int(callsite, 16), mnemonic=mnemonic.upper(),
                                           length=int(length or 0), function=function))
    return sites


def emulate_one(uc_mod, dump, main, text_range, teb, target, return_address, limit):
    from unicorn import Uc, UcError, UC_ARCH_X86, UC_MODE_64, UC_HOOK_CODE, UC_HOOK_MEM_UNMAPPED, UC_PROT_ALL
    from unicorn import x86_const as x86

    uc = Uc(UC_ARCH_X86, UC_MODE_64)
    mapped = set()

    def map_page(address):
        page = address & ~(PAGE - 1)
        if page in mapped:
            return True
        data = dump.read(page, PAGE)
        if data is None:
            return False
        uc.mem_map(page, PAGE, UC_PROT_ALL)
        uc.mem_write(page, data)
        mapped.add(page)
        return True

    def on_unmapped(uc_, _access, address, size, _value, _user):
        return map_page(address) and map_page(address + max(size, 1) - 1)

    state = dict(steps=0, outcome=None, at=None)
    main_lo, main_hi = main['base'], main['base'] + main['size']

    def on_code(uc_, address, _size, _user):
        state['steps'] += 1
        if not (main_lo <= address < main_hi):
            state['outcome'], state['at'] = 'dll', address
            uc_.emu_stop()
        elif text_range[0] <= address < text_range[1]:
            state['outcome'] = 'returned' if address == return_address else 'redirect'
            state['at'] = address
            uc_.emu_stop()
        elif state['steps'] >= limit:
            state['outcome'], state['at'] = 'limit', address
            uc_.emu_stop()

    uc.mem_map(STACK_BASE, STACK_SIZE, UC_PROT_ALL)
    rsp = STACK_BASE + STACK_SIZE // 2
    if return_address is not None:
        rsp -= 8
        uc.mem_write(rsp, struct.pack('<Q', return_address))
    uc.reg_write(x86.UC_X86_REG_RSP, rsp)
    if teb:
        gs = getattr(x86, 'UC_X86_REG_GS_BASE', None)
        if gs is not None:
            uc.reg_write(gs, teb)
        else:
            uc.msr_write(0xC0000101, teb)
    uc.hook_add(UC_HOOK_MEM_UNMAPPED, on_unmapped)
    uc.hook_add(UC_HOOK_CODE, on_code)
    error = None
    try:
        uc.emu_start(target, 0, count=limit + 1)
    except UcError as exc:
        error = str(exc)
    if state['outcome'] is None:
        state['outcome'] = 'fault' if error else 'limit'
        state['at'] = uc.reg_read(x86.UC_X86_REG_RIP)
    state['error'] = error
    return state


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('dump', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--callsites', type=Path, help='TSV from ExportXpsCallSites.java')
    parser.add_argument('--static-only', action='store_true')
    parser.add_argument('--limit', type=int, default=200000, help='instructions per target')
    parser.add_argument('--max-targets', type=int, default=0, help='0 = all')
    parser.add_argument('--skip', default='', help='comma-separated targets not to emulate (e.g. ones that crash Unicorn)')
    parser.add_argument('--trace', action='store_true', help='print each target before emulating it')
    parser.add_argument('--module', default='growtopia.exe')
    args = parser.parse_args()
    if not args.static_only and not args.callsites:
        raise SystemExit('Pass --callsites (from ExportXpsCallSites.java) or --static-only')

    dump = Dump(args.dump)
    mains = [m for m in dump.modules if m['name'].lower() == args.module.lower()]
    if len(mains) != 1:
        raise SystemExit('Expected exactly one %s in the module list' % args.module)
    main_module = mains[0]
    base, size = main_module['base'], main_module['size']
    image = dump.read_filled(base, size)
    view = PeView(lambda rva, n: image[rva:rva + n] if rva + n <= size else None, size)
    report = dict(module=main_module['name'], image_base=hex(base), static=static_scan(image, view, base))
    args.output.mkdir(parents=True, exist_ok=True)

    if not args.static_only:
        try:
            import unicorn
        except ImportError:
            raise SystemExit('The emulation part needs the Unicorn emulator: pip install unicorn')
        text = next(s for s in view.sections if s['name'] == '.text')
        text_range = (base + text['rva'], base + text['rva'] + text['vsize'])
        teb = first_teb(dump)
        sites = read_callsites(args.callsites, base)
        targets = sorted(sites)
        skip = {int(x, 16) for x in args.skip.split(',') if x}
        targets = [t for t in targets if t not in skip]
        if args.max_targets:
            targets = targets[:args.max_targets]
        notes, export_cache = [], {}
        results, outcomes = [], Counter()
        started = time.time()
        for n, target in enumerate(targets, 1):
            first = sites[target][0]
            if args.trace:
                print('target 0x%x' % target, flush=True)
            ret = None
            if first['mnemonic'].startswith('CALL') and first['length']:
                ret = first['callsite'] + first['length']   # as if the call had pushed its return address
            state = emulate_one(unicorn, dump, main_module, text_range, teb, target, ret, args.limit)
            row = dict(target=hex(target), outcome=state['outcome'], at=hex(state['at']) if state['at'] else None,
                       steps=state['steps'], callsites=[hex(s['callsite']) for s in sites[target]],
                       error=state['error'])
            module = dump.module_at(state['at']) if state['outcome'] == 'dll' else None
            if state['outcome'] == 'dll' and module is None:
                row['outcome'] = 'no_module'   # left the image into memory no module owns (allocated code)
            elif state['outcome'] == 'dll':
                info = export_cache.get(module['base'])
                if module['base'] not in export_cache:
                    info = export_cache[module['base']] = load_exports(dump, module, notes)
                names = info['exports'].get(state['at'] - module['base']) if info else None
                row['module'] = module['name']
                if names:
                    row.update(outcome='import', library=info['dll'], name=sorted(names, key=len)[0],
                               other_names=sorted(set(names))[1:])
                else:
                    row.update(outcome='dll_inner', rva=hex(state['at'] - module['base']))
            outcomes[row['outcome']] += 1
            results.append(row)
            if n % 250 == 0:
                print('%d/%d targets, %.0fs, %s' % (n, len(targets), time.time() - started, dict(outcomes)),
                      flush=True)
        report['emulation'] = dict(targets=len(targets), callsites=sum(len(sites[t]) for t in targets),
                                   outcomes=dict(outcomes), limit=args.limit, notes=notes,
                                   per_library=dict(Counter(r['library'] for r in results
                                                            if r['outcome'] == 'import').most_common()),
                                   results=results)
        tsv = args.output / 'xps-stubs.tsv'
        with tsv.open('w', encoding='utf-8', newline='\n') as out:
            out.write('# image_base=%s module=%s source=emulate_xps_stubs.py\n' % (hex(base), main_module['name']))
            out.write('#slot_va\tvalue\tlibrary\tname\tother_names\tkind\tvia\tcode_refs\n')
            for r in results:
                first8 = struct.unpack_from('<Q', image, int(r['target'], 16) - base)[0]
                if r['outcome'] == 'import':
                    out.write('\t'.join([r['target'], hex(first8), r['library'], r['name'],
                                         ','.join(r['other_names']), 'callsite_stub', 'emulated',
                                         str(len(r['callsites']))]) + '\n')
                elif r['outcome'] == 'redirect':
                    out.write('\t'.join([r['target'], hex(first8), '', r['at'], '', 'redirect_stub', 'emulated',
                                         str(len(r['callsites']))]) + '\n')

    (args.output / 'xps-stubs.json').write_text(json.dumps(report, indent=2) + '\n', encoding='utf-8')
    summary = dict(static=report['static'])
    if 'emulation' in report:
        summary['emulation'] = {k: v for k, v in report['emulation'].items() if k != 'results'}
    print(json.dumps(summary, indent=2))


if __name__ == '__main__':
    main()
