#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""List dialog names, slash commands and action names of the old server export that our server never mentions."""
import pathlib
import re
import sys

ours = "\n".join(p.read_text("utf8", "replace") for p in pathlib.Path("server").rglob("*.hpp"))
ours += "\n".join(p.read_text("utf8", "replace") for p in pathlib.Path("server/src").glob("*.cpp"))
root = pathlib.Path(sys.argv[1])  # .../out_server: decomp.c and strings.tsv
# Ghidra failed on a few functions (ProcessSMODCommands among them), so their commands
# are only in strings.tsv: a whole cell that is a slash command counts too.
old = "\n".join((root / name).read_text("utf8", "replace") for name in ("decomp.c", "strings.tsv"))


def missing(found, wrap="{}"):
    return sorted(x for x in found if wrap.format(x) not in ours)


dialogs = set(re.findall(r"end_dialog\|([a-z0-9_]+)\|", old))
commands = set(re.findall(r'"(/[a-z0-9_]{2,})(?: |\\n|")', old))
commands |= set(re.findall(r"^(?:[^\t\n]*\t)*\"?(/[a-z][A-Za-z0-9_]+)\"?(?=\t|$)", (root / "strings.tsv").read_text("utf8", "replace"), re.M))
actions = set(re.findall(r"action\|([a-z0-9_]+)", old))
buttons = set(re.findall(r"add_(?:small_)?button\|([a-z0-9_]+)\|", old))
callbacks = set(re.findall(r'"(On[A-Z][A-Za-z]+)"', old))
for title, names in (("dialogs", dialogs), ("commands", commands), ("actions", actions), ("buttons", buttons), ("callbacks", callbacks)):
    print(f"{title} {len(missing(names))}/{len(names)}: {' '.join(missing(names))}")
