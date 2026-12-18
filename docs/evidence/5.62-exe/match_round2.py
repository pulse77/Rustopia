# SPDX-License-Identifier: MIT
"""Second naming round: extend confirmed matches by call-graph voting.

Round 1 (match_functions.py) propagated a match to a neighbour when the
neighbour pair was merely the best local fit; spot checks showed that this
mislabels small shared helpers. This round is stricter. Starting from seed
pairs (an applied matches file), an unmatched Windows function W and an
Android function A are paired only if:

  - at least --min-votes distinct seed pairs vote for it: a matched neighbour
    of W (caller or callee) whose Android partner is the same kind of
    neighbour of A;
  - the pair is reciprocal best, and the votes beat the runner-up on both
    sides by --margin;
  - both functions are at least --min-size bytes, and their sizes are within
    a factor of 1/--size-ratio of each other (ARM and x64 differ);
  - no strings contradict it: if both have strings, they share at least one.

New pairs become seeds and the process repeats until nothing changes.

Output rows use the matches.tsv format (confidence "round2"), so
ApplyFunctionMatches.java can apply them with confidence "round2".

Usage: python match_round2.py android.jsonl windows.jsonl seeds.tsv --output round2.tsv
"""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path


def load(path):
    lines = Path(path).read_text(encoding='utf-8').splitlines()
    header = json.loads(lines[0])
    funcs = {}
    for line in lines[1:]:
        if line.strip():
            f = json.loads(line)
            funcs[f['entry']] = f
    callees = {e: {c for c in f['callees'] if c in funcs and c != e} for e, f in funcs.items()}
    callers = defaultdict(set)
    for e, cs in callees.items():
        for c in cs:
            callers[c].add(e)
    return header, funcs, callees, callers


def main():
    p = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    p.add_argument('android', type=Path)
    p.add_argument('windows', type=Path)
    p.add_argument('seeds', type=Path)
    p.add_argument('--output', type=Path, required=True)
    p.add_argument('--min-votes', type=int, default=2)
    p.add_argument('--margin', type=float, default=2.0)
    p.add_argument('--min-size', type=int, default=48)
    p.add_argument('--size-ratio', type=float, default=0.33)
    args = p.parse_args()

    _, A, a_callees, a_callers = load(args.android)
    w_header, W, w_callees, w_callers = load(args.windows)
    seeds = {}
    for line in args.seeds.read_text(encoding='utf-8').splitlines():
        if line and not line.startswith('#'):
            f = line.split('\t')
            if f[1] in A and f[0] in W:
                seeds[f[0]] = f[1]
    match = dict(seeds)
    used = set(match.values())
    added = {}
    rounds = 0
    while True:
        rounds += 1
        votes = defaultdict(Counter)   # w -> Counter(a)
        for w_n, a_n in list(match.items()):
            for rel_w, rel_a in ((w_callees, a_callees), (w_callers, a_callers)):
                # W unmatched in relation to w_n votes for A in the same relation to a_n.
                # (callee of matched -> callee of partner; caller -> caller)
                w_open = [x for x in rel_w.get(w_n, ()) if x not in match]
                a_open = [x for x in rel_a.get(a_n, ()) if x not in used]
                if not w_open or not a_open or len(w_open) * len(a_open) > 2500:
                    continue
                for w in w_open:
                    for a in a_open:
                        votes[w][a] += 1
        by_a = defaultdict(list)
        best = {}
        for w, counter in votes.items():
            ranked = counter.most_common(2)
            top_a, top = ranked[0]
            runner = ranked[1][1] if len(ranked) > 1 else 0
            if top < args.min_votes or top < args.margin * runner:
                continue
            best[w] = (top_a, top, runner)
            by_a[top_a].append((top, w))
        new = 0
        for w, (a, top, runner) in best.items():
            rivals = sorted(by_a[a], reverse=True)
            if rivals[0][1] != w or (len(rivals) > 1 and rivals[0][0] < args.margin * rivals[1][0]):
                continue
            fw, fa = W[w], A[a]
            if fa['default_name'] or fw['size'] < args.min_size or fa['size'] < args.min_size:
                continue
            small, large = sorted((fw['size'], fa['size']))
            if small < args.size_ratio * large:
                continue
            if fw['strings'] and fa['strings'] and not set(fw['strings']) & set(fa['strings']):
                continue
            match[w] = a
            used.add(a)
            added[w] = dict(android=a, votes=top, runner=runner, round=rounds)
            new += 1
        print('round %d: %d new' % (rounds, new))
        if not new:
            break

    with args.output.open('w', encoding='utf-8', newline='\n') as out:
        out.write('# image_base=%s windows=%s round2 seeds=%d\n' % (w_header['image_base'], w_header['program'], len(seeds)))
        out.write('#windows_entry\tandroid_entry\tandroid_name\tconfidence\tscore\tmethod\tevidence\n')
        for w in sorted(added, key=lambda e: int(e, 16)):
            m = added[w]
            out.write('\t'.join([w, m['android'], A[m['android']]['name'], 'round2', str(m['votes']), 'voted',
                                 '%d neighbour votes (runner-up %d), round %d' % (m['votes'], m['runner'], m['round'])]) + '\n')
    print(json.dumps(dict(seeds=len(seeds), added=len(added), rounds=rounds,
                          votes=dict(sorted(Counter(min(m['votes'], 6) for m in added.values()).items()))), indent=2))


if __name__ == '__main__':
    main()
