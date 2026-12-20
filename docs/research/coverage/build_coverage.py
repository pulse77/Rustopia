# SPDX-License-Identifier: MIT
"""Build the original-function coverage table for the Rust client.

Rows are the original game functions named by the 5.43 PDB (compiler-generated
names and third-party libraries are left out). Each row gets:

  - its 5.63 entry, from ../../evidence/5.43-names/matches-5.43-to-5.63.tsv
    (high and medium matches; the confidence is shown);
  - its 2.994 entry, from matches-5.43-to-2.994.tsv;
  - the places in client/src whose comments cite it:
      * an address with a version marker on the line or earlier in the same
        comment block: "5.63 140506950", "Windows 14024b4bc" (= 2.994),
        "5.43 140ac2c40". The address may be anywhere inside the function.
      * the original name: "NetAvatar::OnJump", or a bare method name such as
        "ProcessJumpKey" when only one original function has that method name;
  - a status: "cited" when any comment cites it, otherwise empty, unless
    coverage-status.tsv overrides it (covered / partial / missing / n/a + note).

"cited" means only that the Rust code refers to the function; whether it
reproduces its behaviour needs review (record it in coverage-status.tsv).

Outputs: coverage.tsv (every row), unresolved-citations.tsv (cited addresses
with no 5.43 name), classes.md (per-class summary).

Usage: python build_coverage.py --analysis <dir with ranges-*.jsonl>
"""
import argparse
import bisect
from collections import Counter, defaultdict
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent.parent
NAMES = ROOT / 'docs' / 'evidence' / '5.43-names'

LIB_TOPS = {
    'std', 'boost', 'bgfx', 'bx', 'bimg', 'Rml', 'YAML', 'nlohmann', 'pugi', 'fmt', 'tinystl',
    'webview', 'msgpack', 'json11', 'UnDecorator', 'DName', 'Concurrency', 'ubiservices', 'FH4',
    'stdext', 'Microsoft', 'Platform', 'wil', 'cereal', 'glm', 'entt', 'absl', 'google', 'ImGui',
    'RmlUiRendererBGFXv2', 'RmlUiSystemInterface', 'RmlUiFileInterface', 'tinyxml2', 'rapidjson',
}
LIB_PREFIXES = ('TiXml', 'CL_', 'sqlite', 'Anzu', 'anzu', 'FT_', 'Curl', 'BZ2_', 'XML_', 'Json::')
ADDRESS = re.compile(r'\b(?:0x)?(14[0-9a-f]{7})\b')
MARKER = re.compile(r'\b(5\.63|5\.62|5\.59|5\.43|2\.994|Windows|Android)\b')
NAME = re.compile(r'\b((?:[A-Z][A-Za-z0-9_]*::)+[A-Za-z_~][A-Za-z0-9_]*)\b')
CAMEL = re.compile(r'\b([A-Z][a-z0-9]+(?:[A-Z][A-Za-z0-9]*)+)\b')
FN = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s+([A-Za-z0-9_]+)')


def split_name(name):
    """(class path, method) splitting at the last top-level '::'."""
    depth, last = 0, -1
    for i, c in enumerate(name):
        if c == '<':
            depth += 1
        elif c == '>':
            depth -= 1
        elif depth == 0 and name[i:i + 2] == '::':
            last = i
    return (name[:last], name[last + 2:]) if last >= 0 else ('', name)


def is_game(name):
    if '`' in name or name.startswith(('_', '?')) or name.startswith('FUN_'):
        return False
    cls, method = split_name(name)
    top = cls.split('::')[0].split('<')[0] if cls else ''
    if top in LIB_TOPS or name.startswith(LIB_PREFIXES) or top.startswith(LIB_PREFIXES):
        return False
    if not cls and not method[:1].isupper():
        return False          # C runtime and C libraries
    return True


class Ranges:
    """Function lookup by any address inside it, from ExportFunctionRanges.java output."""

    def __init__(self, path):
        lines = Path(path).read_text(encoding='utf-8').splitlines()[1:]
        spans = []
        self.names = {}
        for line in lines:
            f = json.loads(line)
            entry = int(f['entry'], 16)
            self.names[entry] = f['name']
            for lo, hi in f['ranges']:
                spans.append((lo, hi, entry))
        spans.sort()
        self.starts = [s[0] for s in spans]
        self.spans = spans

    def find(self, address):
        i = bisect.bisect_right(self.starts, address) - 1
        if i >= 0 and self.spans[i][0] <= address < self.spans[i][1]:
            return self.spans[i][2]
        return None


def read_matches(path):
    """target entry -> (source entry, source name, confidence)."""
    out = {}
    for line in Path(path).read_text(encoding='utf-8').splitlines():
        if line and not line.startswith('#'):
            f = line.split('\t')
            out[int(f[0], 16)] = (int(f[1], 16), f[2], f[3])
    return out


def rust_citations(src_dir):
    """Yield (file, line number, rust fn, kind, token, version) for each citation in comments."""
    for path in sorted(Path(src_dir).glob('*.rs')):
        lines = path.read_text(encoding='utf-8').splitlines()
        fn_lines = [(i, m.group(1)) for i, l in enumerate(lines) if (m := FN.match(l))]
        fn_starts = [i for i, _ in fn_lines]
        block_marker = None
        for i, line in enumerate(lines):
            pos = line.find('//')
            if pos < 0:
                block_marker = None
                continue
            text = line[pos:]
            if line[:pos].strip():
                block_marker = None        # trailing comment starts its own context
            # Rust fn the comment belongs to: a doc comment documents the next fn,
            # any other comment sits inside the previous one.
            if text.startswith('///'):
                j = bisect.bisect_left(fn_starts, i)
                owner = fn_lines[j][1] if j < len(fn_lines) and fn_starts[j] - i <= 12 else '-'
            else:
                j = bisect.bisect_right(fn_starts, i) - 1
                owner = fn_lines[j][1] if j >= 0 else '-'
            markers = [(m.start(), m.group(1)) for m in MARKER.finditer(text)]
            for m in ADDRESS.finditer(text):
                before = [v for p, v in markers if p < m.start() and v != 'Android']
                version = before[-1] if before else block_marker
                yield path.name, i + 1, owner, 'addr', int(m.group(1), 16), version
            for m in NAME.finditer(text):
                yield path.name, i + 1, owner, 'qualified', m.group(1), None
            for m in CAMEL.finditer(text):
                yield path.name, i + 1, owner, 'bare', m.group(1), None
            versions = [v for _, v in markers if v != 'Android']   # Android offsets never start 14
            if versions:
                block_marker = versions[-1]


def main():
    p = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    p.add_argument('--analysis', type=Path, required=True,
                   help='folder with ranges-5.43.jsonl, ranges-5.63.jsonl, ranges-2.994.jsonl')
    p.add_argument('--src', type=Path, default=ROOT / 'client' / 'src')
    p.add_argument('--out', type=Path, default=HERE)
    args = p.parse_args()

    r543 = Ranges(args.analysis / 'ranges-5.43.jsonl')
    r563 = Ranges(args.analysis / 'ranges-5.63.jsonl')
    r2994 = Ranges(args.analysis / 'ranges-2.994.jsonl')
    m563 = read_matches(NAMES / 'matches-5.43-to-5.63.tsv')
    m2994 = read_matches(NAMES / 'matches-5.43-to-2.994.tsv')

    # One row per original full name (overloads and folded copies share a row).
    rows = {}
    for entry, name in r543.names.items():
        if not is_game(name):
            continue
        row = rows.setdefault(name, dict(entries=[], e563={}, e2994={}, cites=[]))
        row['entries'].append(entry)
    entry_to_name = {e: n for n, r in rows.items() for e in r['entries']}
    for target, (src, _, conf) in m563.items():
        if src in entry_to_name:
            rows[entry_to_name[src]]['e563'][target] = conf
    for target, (src, _, conf) in m2994.items():
        if src in entry_to_name:
            rows[entry_to_name[src]]['e2994'][target] = conf

    by_method = defaultdict(set)
    by_qualified = defaultdict(set)
    for name in rows:
        cls, method = split_name(name)
        if method != cls.split('::')[-1].split('<')[0]:      # constructors only by qualified name
            by_method[method].add(name)
        parts = name.split('::')
        for k in range(2, len(parts) + 1):
            by_qualified['::'.join(parts[-k:])].add(name)

    end_2994 = max(hi for _, hi, _ in r2994.spans)
    unresolved = []
    for file, line, owner, kind, token, version in rust_citations(args.src):
        assumed = ''
        if kind == 'addr' and version is None and token >= end_2994 and r563.find(token):
            version, assumed = '5.63', ', version assumed'
        where = '%s:%d %s' % (file, line, owner)
        names, how = set(), kind
        if kind == 'addr':
            if version == '5.63':
                f = r563.find(token)
                m = m563.get(f) if f else None
                fallback = by_qualified.get(r563.names.get(f, ''), set()) if f else set()
                if m and m[1] in rows:
                    names, how = {m[1]}, '5.63 %s (%s%s)' % (hex(token), m[2], assumed)
                elif len(fallback) == 1:
                    names, how = fallback, '5.63 %s (earlier Android name%s)' % (hex(token), assumed)
                else:
                    unresolved.append((file, line, owner, version, hex(token),
                                       r563.names.get(f, 'no function') if f else 'no function'))
            elif version in ('Windows', '2.994'):
                f = r2994.find(token)
                m = m2994.get(f) if f else None
                fallback = by_qualified.get(r2994.names.get(f, ''), set()) if f else set()
                if m and m[1] in rows:
                    names, how = {m[1]}, '2.994 %s (%s)' % (hex(token), m[2])
                elif len(fallback) == 1:
                    names, how = fallback, '2.994 %s (Ghidra name)' % hex(token)
                else:
                    unresolved.append((file, line, owner, '2.994', hex(token),
                                       r2994.names.get(f, 'no function') if f else 'no function'))
            elif version == '5.43':
                f = r543.find(token)
                if f in entry_to_name:
                    names, how = {entry_to_name[f]}, '5.43 %s' % hex(token)
                else:
                    unresolved.append((file, line, owner, version, hex(token), 'not a game function'))
            else:
                reason = 'no 5.62 name map' if version == '5.62' else 'version not stated'
                unresolved.append((file, line, owner, version or 'unknown', hex(token), reason))
        elif kind == 'qualified':
            found = by_qualified.get(token, set())
            if len(found) == 1:
                names, how = found, 'name'
        elif kind == 'bare':
            found = by_method.get(token, set())
            if len(found) == 1 and len(token) >= 8:
                names, how = found, 'name'
        for name in names:
            rows[name]['cites'].append((where, how))

    status = {}
    status_path = args.out / 'coverage-status.tsv'
    if status_path.exists():
        for line in status_path.read_text(encoding='utf-8').splitlines():
            if line and not line.startswith('#'):
                f = line.split('\t')
                status[f[0]] = (f[1], f[2] if len(f) > 2 else '')

    def fmt(entries):
        return ' '.join('0x%x%s' % (e, '' if c == 'high' else '?') for e, c in sorted(entries.items()))

    with (args.out / 'coverage.tsv').open('w', encoding='utf-8', newline='\n') as out:
        out.write('# Generated by build_coverage.py; edit coverage-status.tsv, not this file.\n')
        out.write('# 5.63 / 2.994 entries ending in "?" are medium-confidence matches.\n')
        out.write('#class\tfunction\tentry_5.43\tentry_5.63\tentry_2.994\tstatus\trust_refs\trust_places\tnote\n')
        for name in sorted(rows, key=lambda n: (split_name(n)[0], split_name(n)[1])):
            row = rows[name]
            cls, method = split_name(name)
            places = list(dict.fromkeys(w for w, _ in row['cites']))
            st, note = status.get(name, ('cited' if places else '', ''))
            out.write('\t'.join([cls or '(free)', method, '0x%x' % min(row['entries']), fmt(row['e563']),
                                 fmt(row['e2994']), st, str(len(row['cites'])), '; '.join(places[:6]),
                                 note]) + '\n')

    with (args.out / 'unresolved-citations.tsv').open('w', encoding='utf-8', newline='\n') as out:
        out.write('# Addresses cited in client/src comments that resolve to no named 5.43 game function.\n')
        out.write('#file\tline\trust_fn\tversion\taddress\tfunction there\n')
        for u in unresolved:
            out.write('\t'.join(str(x) for x in u) + '\n')

    classes = defaultdict(Counter)
    for name, row in rows.items():
        cls = split_name(name)[0] or '(free)'
        c = classes[cls]
        c['functions'] += 1
        c['in 5.63'] += bool(row['e563'])
        c['cited'] += bool(row['cites'])
        st = status.get(name, ('',))[0]
        if st:
            c[st] += 1
    cited_classes = sorted((c for c in classes if classes[c]['cited']),
                           key=lambda c: (-classes[c]['cited'], c))
    total = Counter()
    for c in classes.values():
        total.update(c)
    with (args.out / 'classes.md').open('w', encoding='utf-8', newline='\n') as out:
        out.write('# Coverage by original class\n\nGenerated by `build_coverage.py`. '
                  '"In 5.63" counts functions with a 5.43 → 5.63 match (high or medium). '
                  '"Cited" counts functions that a `client/src` comment refers to by address or name; '
                  'it is not a behaviour check.\n\n')
        out.write('Totals: %d original game functions, %d matched in 5.63, %d cited by the Rust client '
                  '(%d classes cited), %d citations unresolved.\n\n' % (
                      total['functions'], total['in 5.63'], total['cited'], len(cited_classes),
                      len(unresolved)))
        out.write('| Class | Functions | In 5.63 | Cited | Covered | Partial | Missing |\n')
        out.write('| --- | ---: | ---: | ---: | ---: | ---: | ---: |\n')
        for cls in cited_classes:
            c = classes[cls]
            out.write('| `%s` | %d | %d | %d | %d | %d | %d |\n' % (
                cls, c['functions'], c['in 5.63'], c['cited'], c['covered'], c['partial'], c['missing']))
    print(json.dumps(dict(functions=total['functions'], in_563=total['in 5.63'], cited=total['cited'],
                          classes_cited=len(cited_classes), unresolved=len(unresolved),
                          unresolved_by_reason=Counter(u[5] if u[5] in ('no function', 'version not stated', 'no 5.62 name map',
                                                                         'not a game function') else 'unnamed'
                                                       for u in unresolved)), indent=2))


if __name__ == '__main__':
    main()
