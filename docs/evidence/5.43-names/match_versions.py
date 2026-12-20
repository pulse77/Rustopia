# SPDX-License-Identifier: MIT
"""Propose 5.63 function names from the 5.43 PDB-named program (x64 to x64).

Inputs: two feature files (5.43 = source with PDB names, 5.63 = target dump)
from function_features.py, which already carry the code hashes. Files from
ExportFunctionFeatures.java also work if --src-image/--dst-image give the
mapped images (file offset = RVA) to hash each function's [entry, entry+size). Nothing here touches Ghidra;
ApplyFunctionMatches.java applies the result.

Unlike the Android 4.13 -> Windows matcher, both sides are MSVC x64 code, so
the code itself is comparable:

1. Code hashes. Each function is disassembled (Capstone) and normalized:
   RIP-relative operands, address-sized immediates and calls/jumps leaving
   the function are masked; jumps inside it keep their offset from the
   entry; registers, stack/field offsets and small constants stay.
   - "exact": the normalized instruction text; same hash = same code.
   - "shape": mnemonics only, which survives register-allocation changes.
   A hash that is unique on both sides (and the function is >= --min-size
   bytes) is strong evidence.
2. Shared rare features, as in match_functions.py: strings, inline text
   immediates (now compared on both sides), constants, imports.
3. Reciprocal-best acceptance with a margin, then call-graph propagation
   (match_functions.propagate).
4. --truth (TSV: 5.63 entry, name) reports reproduced/contradicted pairs;
   --crosscheck compares with an earlier matches file (the Android names).

Output: matches.tsv in the match_functions.py format, with a header naming
the source and the tag ApplyFunctionMatches.java should use.

Usage:
  python match_versions.py src.jsonl dst.jsonl --output matches.tsv
         [--truth truth.tsv] [--crosscheck android-matches.tsv]
         [--src-image src.bin --dst-image dst.bin]
"""
import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import re
import sys

import capstone

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / '5.62-exe'))
import match_functions as mf  # noqa: E402

RARE = 3
HIGH, MEDIUM, MARGIN = 1.5, 0.8, 1.5
HEX = re.compile(r'0x[0-9a-f]+')
BRANCH = re.compile(r'^(call|j[a-z]+|loop[a-z]*)$')


def normalize(image, base, entry, size, md):
    """Return (exact_hash, shape_hash, instruction_count) for one function."""
    start = entry - base
    code = image[start:start + size]
    exact, shape, count = hashlib.sha1(), hashlib.sha1(), 0
    for address, length, mnemonic, ops in md.disasm_lite(code, entry):
        count += 1
        if BRANCH.match(mnemonic) and ops.startswith('0x'):
            target = int(ops, 16)
            ops = 'L%x' % (target - entry) if entry <= target < entry + size else 'EXT'
        elif 'rip' in ops:
            ops = re.sub(r'\[rip [+-] 0x[0-9a-f]+\]', '[rip]', ops)
        else:
            ops = HEX.sub(lambda m: 'IMM' if int(m.group(0), 16) >= 0x10000 else m.group(0), ops)
        exact.update(('%s %s;' % (mnemonic, ops)).encode())
        shape.update((mnemonic + ';').encode())
    return exact.hexdigest(), shape.hexdigest(), count


def add_hashes(functions, image_path, base):
    image = Path(image_path).read_bytes()
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64)
    md.skipdata = False
    for f in functions.values():
        entry = int(f['entry'], 16)
        f['exact'], f['shape'], f['insns'] = normalize(image, base, entry, f['size'], md)


def anchor_scores(src, dst, min_size):
    scores, evidence = defaultdict(float), defaultdict(list)

    def add(s_set, d_set, weight, why, rare=RARE):
        if 0 < len(s_set) <= rare and 0 < len(d_set) <= rare:
            share = weight / (len(s_set) * len(d_set))
            for s in s_set:
                for d in d_set:
                    scores[s, d] += share
                    if len(evidence[s, d]) < 4:
                        evidence[s, d].append(why)

    for key, weight, label in (('exact', 3.0, 'code'), ('shape', 1.0, 'shape')):
        s_idx, d_idx = defaultdict(set), defaultdict(set)
        for idx, funcs in ((s_idx, src), (d_idx, dst)):
            for e, f in funcs.items():
                if f['size'] >= min_size and f['insns'] >= 6:
                    idx[f[key]].add(e)
        for h, d_set in d_idx.items():
            if h in s_idx:
                add(s_idx[h], d_set, weight, label, rare=1)

    for key, weight_of, label in (
            ('strings', lambda v: 1 + min(len(v), 40) / 20, 'str'),
            ('inline', lambda v: 0.6, 'imm'),
            ('constants', lambda v: 0.5, 'const'),
            ('external_callees', lambda v: 0.4, 'ext')):
        s_idx, d_idx = mf.index(src, key), mf.index(dst, key)
        for value, d_set in d_idx.items():
            if value in s_idx:
                shown = hex(int(value)) if key == 'constants' else value[:40]
                add(s_idx[value], d_set, weight_of(value), '%s:%s' % (label, shown))
    return scores, evidence


def accept(scores, evidence):
    by_d, by_s = defaultdict(list), defaultdict(list)
    for (s, d), v in scores.items():
        by_d[d].append((v, s))
        by_s[s].append((v, d))
    matches = {}
    for d, cands in by_d.items():
        cands.sort(reverse=True)
        best, s = cands[0]
        runner = cands[1][0] if len(cands) > 1 else 0
        s_side = sorted(by_s[s], reverse=True)
        if s_side[0][1] != d:
            continue
        s_runner = s_side[1][0] if len(s_side) > 1 else 0
        if best < MEDIUM or best < MARGIN * runner or best < MARGIN * s_runner:
            continue
        matches[d] = dict(android=s, confidence='high' if best >= HIGH else 'medium',
                          score=round(best, 2), method='anchor', evidence=evidence[s, d])
    return matches


def strict_similarity(a, b):
    """Size similarity for propagation, 0 when the pair is implausible.

    Replaces match_functions.size_similarity (tuned for ARM vs x64): both sides
    are MSVC x64 here, so sizes must be within --min-size-ratio, and two
    functions that both reference strings must share one. Spot checks of the
    loose version paired e.g. a 2.6 KB console handler with a 1.2 KB one.
    """
    small, large = sorted((max(a['size'], 1), max(b['size'], 1)))
    ratio = small / large
    if ratio < MIN_SIZE_RATIO:
        return 0
    if a['strings'] and b['strings'] and not set(a['strings']) & set(b['strings']):
        return 0
    return ratio


MIN_SIZE_RATIO = 0.6


def last(name):
    return name.split('::')[-1]


def read_tsv(path):
    rows = {}
    for line in Path(path).read_text(encoding='utf-8').splitlines():
        if line and not line.startswith('#'):
            f = line.split('\t')
            rows[hex(int(f[0], 16))] = f
    return rows


def main():
    global MIN_SIZE_RATIO
    p = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    p.add_argument('src_jsonl', type=Path)
    p.add_argument('dst_jsonl', type=Path)
    p.add_argument('--src-image', type=Path)
    p.add_argument('--dst-image', type=Path)
    p.add_argument('--output', type=Path, required=True)
    p.add_argument('--truth', type=Path)
    p.add_argument('--crosscheck', type=Path, help='earlier matches.tsv for the same 5.63 program')
    p.add_argument('--min-size', type=int, default=24)
    p.add_argument('--min-size-ratio', type=float, default=MIN_SIZE_RATIO)
    p.add_argument('--source-label', default='5.43 PDB')
    p.add_argument('--tag', default='pdb543-match-')
    args = p.parse_args()

    s_header, src = mf.load(args.src_jsonl)
    d_header, dst = mf.load(args.dst_jsonl)
    for funcs, image, header in ((src, args.src_image, s_header), (dst, args.dst_image, d_header)):
        if 'exact' not in next(iter(funcs.values())):
            if not image:
                raise SystemExit('features lack code hashes: pass --src-image/--dst-image')
            add_hashes(funcs, image, int(header['image_base'], 16))
    scores, evidence = anchor_scores(src, dst, args.min_size)
    matches = accept(scores, evidence)
    anchors = len(matches)
    MIN_SIZE_RATIO = args.min_size_ratio
    mf.size_similarity = strict_similarity
    rounds = mf.propagate(src, dst, matches, scores)

    with args.output.open('w', encoding='utf-8', newline='\n') as out:
        out.write('# image_base=%s windows=%s android=%s source=%s tag=%s\n' % (
            d_header['image_base'], d_header['program'], s_header['program'],
            args.source_label.replace(' ', '_'), args.tag))
        out.write('#target_entry\tsource_entry\tsource_name\tconfidence\tscore\tmethod\tevidence\n')
        for d in sorted(matches, key=lambda e: int(e, 16)):
            m = matches[d]
            ev = ' | '.join(m['evidence']).replace('\t', ' ').replace('\r', ' ').replace('\n', ' ')
            out.write('\t'.join([d, m['android'], src[m['android']]['name'], m['confidence'],
                                 str(m['score']), m['method'], ev]) + '\n')

    summary = dict(source_functions=len(src), target_functions=len(dst), anchor_matches=anchors,
                   propagated=len(matches) - anchors, propagation_rounds=rounds,
                   by_confidence=dict(Counter(m['confidence'] for m in matches.values())),
                   by_method=dict(Counter(m['method'] for m in matches.values())),
                   named=sum(1 for m in matches.values() if not src[m['android']]['default_name']),
                   output=str(args.output))
    if args.truth:
        summary['truth_check'], summary['truth_pairs'] = mf.evaluate(matches, src, dst, args.truth)
    if args.crosscheck:
        other = read_tsv(args.crosscheck)
        result = defaultdict(Counter)
        for d, m in matches.items():
            if d in other:
                agree = last(src[m['android']]['name']) == last(other[d][2])
                result['agree' if agree else 'differ'][m['confidence']] += 1
        summary['crosscheck'] = {k: dict(v) for k, v in result.items()}
    print(json.dumps(summary, indent=2))


if __name__ == '__main__':
    main()
