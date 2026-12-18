# SPDX-License-Identifier: MIT
"""Propose names for Windows dump functions from a named Android build.

Inputs are two ExportFunctionFeatures.java outputs (JSON Lines): one from the
named Android library (e.g. 4.13 arm64) and one from the Windows runtime dump.
Nothing here touches Ghidra; ApplyFunctionMatches.java applies the result.

1. Anchors. A pair scores points for evidence only the two functions share:
   - the same rare string (used by <= 3 functions on each side);
   - a Windows inline 8-byte text immediate found inside a rare Android string
     (MSVC builds short strings like "audio/ju" + "mp.wav" from immediates);
   - the same rare constant (item IDs, magic numbers);
   - the same rare external callee name (libc, OpenGL and so on).
   A pair is accepted only if each is the other's best candidate, with a
   clear margin over the runner-up.
2. Propagation. For each accepted pair, unmatched callees and callers are
   paired when they are each other's only plausible partner in that
   neighbourhood (similar size, consistent already-matched neighbours).
   Repeats until nothing new is found.
3. Evaluation. With --truth (TSV: windows_entry, android_name) it reports how
   many known pairs were reproduced or contradicted, per confidence level.
   Run this before applying anything.

Output: matches.tsv (windows_entry, android_entry, android_name, confidence,
score, method, evidence) plus a summary on stdout.

Usage: python match_functions.py android.jsonl windows.jsonl --output matches.tsv [--truth truth.tsv]
"""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path

RARE = 3            # a feature is an anchor only if this rare on each side
HIGH, MEDIUM = 1.5, 0.8
MARGIN = 1.5        # best must beat the runner-up by this factor


def load(path):
    lines = Path(path).read_text(encoding='utf-8').splitlines()
    header = json.loads(lines[0])
    functions = {}
    for line in lines[1:]:
        if line.strip():
            f = json.loads(line)
            functions[f['entry']] = f
    for f in functions.values():
        f['internal_callees'] = [c for c in f['callees'] if not c.startswith('ext:') and c in functions]
        f['external_callees'] = [c[4:] for c in f['callees'] if c.startswith('ext:')]
    callers = defaultdict(set)
    for f in functions.values():
        for c in f['internal_callees']:
            callers[c].add(f['entry'])
    for entry, f in functions.items():
        f['caller_list'] = sorted(callers.get(entry, ()))
    return header, functions


def index(functions, key):
    by_value = defaultdict(set)
    for entry, f in functions.items():
        for value in f[key]:
            by_value[value].add(entry)
    return by_value


def anchor_scores(android, windows):
    scores = defaultdict(float)
    evidence = defaultdict(list)

    def add(a_set, w_set, weight, why):
        if 0 < len(a_set) <= RARE and 0 < len(w_set) <= RARE:
            share = weight / (len(a_set) * len(w_set))
            for a in a_set:
                for w in w_set:
                    scores[a, w] += share
                    if len(evidence[a, w]) < 4:
                        evidence[a, w].append(why)

    a_strings, w_strings = index(android, 'strings'), index(windows, 'strings')
    for text, w_set in w_strings.items():
        if text in a_strings:
            add(a_strings[text], w_set, 1 + min(len(text), 40) / 20, 'str:' + text[:40])

    # Inline immediates (Windows) against 8-character pieces of rare Android strings.
    pieces = defaultdict(set)
    for text, a_set in a_strings.items():
        if len(a_set) <= RARE and 8 <= len(text) <= 160:
            for i in range(len(text) - 7):
                pieces[text[i:i + 8]].update(a_set)
            for n in (6, 7):
                pieces['$' + text[-n:]].update(a_set)   # tail pieces shorter than 8
    w_inline = index(windows, 'inline')
    for chunk, w_set in w_inline.items():
        key = chunk if len(chunk) == 8 else '$' + chunk
        if key in pieces:
            add(pieces[key], w_set, 0.6, 'imm:' + chunk)

    a_consts, w_consts = index(android, 'constants'), index(windows, 'constants')
    for value, w_set in w_consts.items():
        if value in a_consts:
            add(a_consts[value], w_set, 0.5, 'const:' + hex(int(value)))

    a_ext, w_ext = index(android, 'external_callees'), index(windows, 'external_callees')
    for name, w_set in w_ext.items():
        if name in a_ext:
            add(a_ext[name], w_set, 0.4, 'ext:' + name)
    return scores, evidence


def accept_anchors(scores, evidence):
    by_w, by_a = defaultdict(list), defaultdict(list)
    for (a, w), s in scores.items():
        by_w[w].append((s, a))
        by_a[a].append((s, w))
    matches = {}
    for w, candidates in by_w.items():
        candidates.sort(reverse=True)
        best, a = candidates[0]
        runner = candidates[1][0] if len(candidates) > 1 else 0
        a_side = sorted(by_a[a], reverse=True)
        if a_side[0][1] != w:
            continue
        a_runner = a_side[1][0] if len(a_side) > 1 else 0
        if best < MEDIUM or best < MARGIN * runner or best < MARGIN * a_runner:
            continue
        confidence = 'high' if best >= HIGH else 'medium'
        matches[w] = dict(android=a, confidence=confidence, score=round(best, 2), method='anchor',
                          evidence=evidence[a, w])
    return matches


def size_similarity(a, w):
    small, large = sorted((max(a['size'], 1), max(w['size'], 1)))
    return small / large


def propagate(android, windows, matches, scores):
    used_a = {m['android'] for m in matches.values()}
    queue = list(matches)
    rounds = 0
    while queue:
        rounds += 1
        next_queue = []
        for w_entry in queue:
            a_entry = matches[w_entry]['android']
            a, w = android[a_entry], windows[w_entry]
            for relation in ('internal_callees', 'caller_list'):
                a_open = [x for x in dict.fromkeys(a[relation]) if x not in used_a]
                w_open = [x for x in dict.fromkeys(w[relation]) if x not in matches]
                if not a_open or not w_open or len(a_open) * len(w_open) > 400:
                    continue
                sims = {}
                for cw in w_open:
                    # Android counterparts of cw's already-matched callees.
                    mapped = {matches[y]['android'] for y in windows[cw]['internal_callees'] if y in matches}
                    for ca in a_open:
                        r = size_similarity(android[ca], windows[cw])
                        if r < 0.35:
                            continue
                        agree = len(mapped.intersection(android[ca]['internal_callees']))
                        sims[ca, cw] = r + 0.5 * agree + scores.get((ca, cw), 0)
                per_ca, per_cw = defaultdict(list), defaultdict(list)
                for (ca, cw), s in sims.items():
                    per_ca[ca].append(s)
                    per_cw[cw].append(s)
                for values in list(per_ca.values()) + list(per_cw.values()):
                    values.sort(reverse=True)
                for (ca, cw), s in sims.items():
                    if s < per_ca[ca][0] or s < per_cw[cw][0] or cw in matches or ca in used_a:
                        continue
                    rival = max(per_ca[ca][1] if len(per_ca[ca]) > 1 else 0,
                                per_cw[cw][1] if len(per_cw[cw]) > 1 else 0)
                    unique = len(a_open) == 1 and len(w_open) == 1
                    if not unique and s < 1.3 * rival:
                        continue
                    strong = unique or scores.get((ca, cw), 0) >= MEDIUM
                    matches[cw] = dict(android=ca, confidence='high' if strong and s >= 1.0 else 'medium',
                                       score=round(s, 2), method='propagated',
                                       evidence=['%s of %s' % ('callee' if relation == 'internal_callees'
                                                               else 'caller', android[a_entry]['name'])])
                    used_a.add(ca)
                    next_queue.append(cw)
        queue = next_queue
    return rounds


def evaluate(matches, android, windows, truth_path):
    truth = {}
    for line in Path(truth_path).read_text(encoding='utf-8').splitlines():
        if line and not line.startswith('#'):
            w, name = line.split('\t')[:2]
            truth[hex(int(w, 16))] = name.strip()
    result = defaultdict(Counter)
    for w, name in truth.items():
        m = matches.get(w)
        if not m:
            result['missing']['all'] += 1
            continue
        got = android[m['android']]['name']
        result['correct' if got == name or got.endswith('::' + name) or name.endswith('::' + got)
               else 'wrong'][m['confidence']] += 1
    return {k: dict(v) for k, v in result.items()}, len(truth)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    parser.add_argument('android', type=Path)
    parser.add_argument('windows', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--truth', type=Path)
    args = parser.parse_args()

    a_header, android = load(args.android)
    w_header, windows = load(args.windows)
    scores, evidence = anchor_scores(android, windows)
    matches = accept_anchors(scores, evidence)
    anchors = len(matches)
    rounds = propagate(android, windows, matches, scores)

    with args.output.open('w', encoding='utf-8', newline='\n') as out:
        out.write('# image_base=%s windows=%s android=%s\n' % (w_header['image_base'], w_header['program'],
                                                              a_header['program']))
        out.write('#windows_entry\tandroid_entry\tandroid_name\tconfidence\tscore\tmethod\tevidence\n')
        for w in sorted(matches, key=lambda e: int(e, 16)):
            m = matches[w]
            name = android[m['android']]['name']
            out.write('\t'.join([w, m['android'], name, m['confidence'], str(m['score']), m['method'],
                                 ' | '.join(m['evidence']).replace('\t', ' ').replace('\r', ' ').replace('\n', ' ')]) + '\n')
    named = sum(1 for m in matches.values() if not android[m['android']]['default_name'])
    summary = dict(android_functions=len(android), windows_functions=len(windows),
                   candidate_pairs=len(scores), anchor_matches=anchors,
                   propagated=len(matches) - anchors, propagation_rounds=rounds,
                   by_confidence=dict(Counter(m['confidence'] for m in matches.values())),
                   with_android_name=named, output=str(args.output))
    if args.truth:
        summary['truth_check'], summary['truth_pairs'] = evaluate(matches, android, windows, args.truth)
    print(json.dumps(summary, indent=2))


if __name__ == '__main__':
    main()
