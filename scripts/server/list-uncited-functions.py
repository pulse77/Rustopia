"""List old-server functions that server/ and the parity docs never mention.

Usage: python scripts/server/list-uncited-functions.py EXPORT_BY_CLASS_DIR [CLASS ...]
A function counts as mentioned when its address or its name appears. The result is
a lead for finding missing features, not proof that something is missing.
"""
import collections, glob, os, re, sys

root = sys.argv[1]
wanted = set(sys.argv[2:])
text = ""
for pattern in ("server/src/**/*.hpp", "server/src/*.cpp", "server/data/*.hpp", "docs/research/server-parity/*.md"):
    for path in glob.glob(pattern, recursive=True):
        text += open(path, encoding="utf-8", errors="ignore").read()
cited = {h.lower() for h in re.findall(r"(?:@|0x|\b)0*([0-9a-fA-F]{6})\b", text)}
words = set(re.findall(r"\b[A-Za-z_]\w*\b", text))
total, missing = collections.Counter(), collections.defaultdict(list)
for path in glob.glob(os.path.join(root, "*.c")):
    cls = os.path.basename(path)[:-2]
    for m in re.finditer(r"// ==== (\S.*?) @ ([0-9a-f]{8})", open(path, encoding="utf-8", errors="ignore").read()):
        name = m[1].split("::")[-1].split("(")[0]
        total[cls] += 1
        if m[2].lstrip("0") not in cited and name not in words:
            missing[cls].append(name)
for cls in sorted(missing, key=lambda c: -len(missing[c])):
    if not wanted or cls in wanted:
        print(f"{cls} {len(missing[cls])}/{total[cls]}: {' '.join(missing[cls])}")
