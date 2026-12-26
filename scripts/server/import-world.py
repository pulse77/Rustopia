#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Turn a world saved with the mod menu's "Dump world" into a world of the private server.

Usage: python3 scripts/server/import-world.py DUMP.json DATA_FOLDER [--name NAME] [--items items.dat]
       [--keep-fire]

DATA_FOLDER is the server's --data folder. The dump holds only items, flags and dropped
objects, so signs and doors come out blank, containers empty, trees grown, and the lock
belongs to user 1, whom the server never gives to a player. Fire is left out, because the
server would spread it, unless --keep-fire is given. The written tile extras follow
server/src/gameplay.hpp and modern_special.hpp; the file follows server/src/world_store.hpp.
"""
import argparse
import json
import os
from pathlib import Path
import re
import struct
import sys
import time

ROOT = Path(__file__).resolve().parents[2]
WIDTH, HEIGHT = 100, 60
TILES = WIDTH * HEIGHT
FIRST_ID = 200000  # WorldRegistry::next_id
NOBODY = 1         # Players get FIRST_ID and up, the mock accounts 100001 to 100004.
HAS_EXTRA, HAS_PARENT, PUBLIC, FIRE = 0x1, 0x2, 0x80, 0x1000
NAME_KEY = b"PBG892FXX982ABC*"


def u16(*values):
    return struct.pack(f"<{len(values)}H", *values)


def u32(*values):
    return struct.pack(f"<{len(values)}I", *values)


def text(value=""):
    data = value.encode("latin-1", "replace")
    return u16(len(data)) + data


def default_items():
    base = os.environ.get("LOCALAPPDATA") or os.environ.get("XDG_DATA_HOME") or Path.home() / ".local/share"
    return Path(base) / "Growtopia/cache/items.dat"


def load_items(path):
    """The fields needed here, with the record layout of server/src/items/modern.hpp."""
    data, at = Path(path).read_bytes(), 0

    def number(size):
        nonlocal at
        at += size
        return int.from_bytes(data[at - size:at], "little")

    def string():
        nonlocal at
        size = number(2)
        at += size
        return data[at - size:at]

    def skip(size, strings=0):
        nonlocal at
        at += size
        for _ in range(strings):
            string()

    if number(2) != 27:
        raise ValueError(f"{path} is not a version 27 items.dat")
    items = []
    for index in range(number(4)):
        if number(4) != index:
            raise ValueError(f"{path}: item {index} is out of order")
        skip(2)
        action = number(1)
        skip(1)
        name = bytes(c ^ NAME_KEY[(index + i) % 16] for i, c in enumerate(string())).decode("latin-1")
        skip(0, strings=1)
        skip(5 + 4 + 4)
        collision = number(1)
        skip(1 + 4 + 1 + 2 + 1, strings=1)
        skip(4 + 4, strings=4)
        skip(4 + 4 + 4 + 4)
        grow_seconds = number(4)
        skip(4, strings=3)
        skip(8)
        flags2 = number(4)
        skip(68, strings=1)
        skip(13 + 4 + 4 + 25, strings=2)
        skip(4 + 4 + 9 + 2, strings=1)
        skip(4 + 1, strings=1)
        skip(4 + 1, strings=1)
        items.append({"name": name, "action": action, "collision": collision,
                      "grow_seconds": grow_seconds, "guild": bool(flags2 & 0x200)})
    if at != len(data):
        raise ValueError(f"{path}: {len(data) - at} bytes left over")
    return items


def server_providers():
    """Items whose extra the server writes itself (World::configure_providers, which skips 5318)."""
    source = (ROOT / "server/data/providers.hpp").read_text(encoding="utf-8")
    return {(int(i), name) for i, name in re.findall(r'^\s*\{(\d+),"([^"]*)"', source, re.M) if i != "5318"}


def owns_extra(item, action, guild):
    """Items whose extra the client reads even without flag 1: creates_extra in client/src/world.rs."""
    return guild or item in DATA_BEDROCK or action in (
        2, 3, 10, 13, 19, 26, 33, 34, 36, 38, 40, 43, *range(46, 58), 59, 61, 62, 63, *range(65, 69),
        *range(71, 90), 91, 92, 93, *range(96, 107), 109, 111, 113, *range(115, 119), *range(123, 128),
        130, 131, 133, 134, 137, 140, 141, 142)


def has_component(item):
    return item in (3548, 14662, 14666, 15376, 15546, 16094) or 8624 <= item <= 8714 and (item - 8624) % 6 == 0


DATA_BEDROCK = (3760, 6546, 14910, 16208)
DOORS, SIGN, LOCK, SEED, HEART_MONITOR = (2, 26), 10, 3, 19, 46
# Empty extras by item action: a kind byte and its body.
EMPTY = {
    2: b"\1" + text() + b"\0", 26: b"\1" + text() + b"\0", 13: b"\1" + text("EXIT") + b"\0",
    33: b"\6" + text() * 3 + b"\0", 34: b"\7" + text() * 3 + b"\0", 47: b"\x0c" + text() * 3 + b"\0",
    36: b"\x08\0", 40: b"\x0a" + u32(0) + b"\x7f", 49: b"\x0e" + text() + bytes(23), 50: b"\7" + text() * 3 + b"\0",
    54: b"\x12" + bytes(5), 55: b"\x13" + bytes(18), 59: b"\x16", 61: b"\x17" + u32(0), 62: b"\x18" + u32(0, 0),
    63: b"\x19\0" + u32(0), 65: b"\x1a\x18" + u32(0), 66: b"\x1b" + u32(0), 67: b"\x1c\0" + u32(0) + b"\0",
    68: b"\x1d", 71: b"\x1e\0" + u32(0), 76: b"\x23" + u32(0) + text(), 77: b"\x24" + text() + u32(0, 0, 0),
    79: b"\x26" + u32(0), 81: b"\x28" + u32(0x4080FF00), 82: b"\x29" + u32(0), 83: b"\x2b" + u32(0, 0, 0, 0),
    84: b"\x2c\0" + u32(NOBODY, 0), 85: b"\x2d", 87: b"\x2f" + text() + u32(0) + b"\0",
    88: b"\x30" + text() + u32(0, 0, 0, 0) + u16(0, 0, 0) + u32(0), 89: b"\x31" + u32(2, 50) + b"\0",
    91: b"\x32" + u32(0), 92: b"\x33", 93: b"\x34", 97: b"\x36" + text(), 98: b"\x37" + u32(0, 0, 0, 0, 0),
    99: b"\x38" + text() + u32(100), 100: b"\x39" + u32(0), 116: b"\x42\0",
    **{action: b"\x3c" + u32(0) + bytes([action - 103]) for action in range(103, 107)},
}


def empty_extra(item, action, owner):
    """The extra of `item` without contents, or None when it has no known form."""
    if action == LOCK:
        return b"\3\0" + u32(owner, 0, 1, 0)
    if action == SIGN:
        return b"\2" + text() + u32(owner)
    if action == HEART_MONITOR:
        return b"\x0b" + u32(owner) + text()
    if action == 86:
        return b"\x21" + (text() if item == 3394 else b"")
    if item in DATA_BEDROCK:
        return b"\x2a" + bytes(21)
    return EMPTY.get(action)


def convert(dump, items, name=None, owner=NOBODY, keep_fire=False):
    """Returns the world's name, its file and a list of remarks."""
    name = (name or dump["name"]).upper()
    if not re.fullmatch(r"[A-Z0-9]{1,24}", name) or name == "TEST":
        raise ValueError(f"{name!r} cannot be a saved world: use 1 to 24 letters and digits, not TEST")
    if (dump["width"], dump["height"], len(dump["tiles"])) != (WIDTH, HEIGHT, TILES):
        raise ValueError(f"the server only holds {WIDTH}x{HEIGHT} worlds")
    providers = server_providers()
    layers, fixtures, specials, trees, remarks = ([], []), [], [], [], []
    for index, (*ids, flags) in enumerate(dump["tiles"]):
        where = f"{index % WIDTH},{index // WIDTH}"
        for layer, item in zip(layers, ids):
            if item >= len(items):
                remarks.append(f"{where}: unknown item {item} left out")
                item = 0
            layer.append(item)
        item = layers[0][-1]
        info = items[item]
        action, extra, special = info["action"], b"", False
        wanted = owns_extra(item, action, info["guild"])
        if flags & HAS_EXTRA and not wanted:
            remarks.append(f"{where}: {info['name']} has an extra of an unknown kind, left out")
        # The dump does not say which area lock a tile belongs to.
        flags &= ~(HAS_EXTRA | HAS_PARENT | (0 if keep_fire else FIRE))
        if action == SEED:
            trees.append(u16(index) + u32(info["grow_seconds"], info["grow_seconds"]) + b"\3\1")
        elif item == 6 or (item, info["name"]) in providers:
            pass  # The server writes these itself.
        elif wanted:
            extra = empty_extra(item, action, owner)
            if extra is None:
                extra = b"\0"  # Kind 0: the client reads it and drops it.
                remarks.append(f"{where}: {info['name']} (action {action}) has no known extra, sent without")
            if info["guild"]:
                extra += bytes(16 if item == 5814 else 17)
            if item == 6546:
                extra += bytes(28)
            flags |= HAS_EXTRA
            special = action in DOORS or action in (SIGN, HEART_MONITOR)
        if has_component(item):
            extra += u32(0)
        if special:
            specials.append(u16(index) + text() * 3 + u32(owner, 0) + b"\0")
        if flags or extra:
            fixtures.append(u16(index, flags, 0, len(extra)) + extra)
        if info["collision"] == 3 and not flags & PUBLIC:
            remarks.append(f"{where}: {info['name']} is solid for guests and open for the lock owner")
    drops, last_uid = [], 0
    for thing in dump.get("objects", []):
        uid, item, amount, x, y = (thing[key] for key in ("uid", "item", "amount", "x", "y"))
        last_uid = max(last_uid, uid)
        if not (0 < item < len(items) and 0 < amount <= 200 and 0 <= x < WIDTH * 32 and 0 <= y < HEIGHT * 32):
            remarks.append(f"object {uid}: item {item} x{amount} at {x},{y} left out")
            continue
        drops.append(u32(uid) + struct.pack("<2f", x, y) + u16(item) + bytes([amount]))

    def table(rows):
        return u32(len(rows)) + b"".join(rows)

    body = text("GTWORLD") + u32(3) + struct.pack("<Q", int(time.time() * 1000)) + u16(0)
    body += u16(*layers[0]) + u16(*layers[1])
    body += table(fixtures) + table(specials) + table(trees) + table([])  # no damaged tiles
    body += u32(last_uid) + table(drops) + u32(0)  # no extension
    checksum = 2166136261
    for byte in body:
        checksum = (checksum ^ byte) * 16777619 & 0xFFFFFFFF
    return name, body + u32(checksum), remarks


def in_use(lock):
    """Whether a running server holds the folder; on Windows it keeps the file from being opened."""
    try:
        with open(lock, "rb") as file:
            if os.name != "nt":
                import fcntl
                fcntl.flock(file, fcntl.LOCK_EX | fcntl.LOCK_NB)
        return False
    except FileNotFoundError:
        return False
    except OSError:
        return True


def write(folder, name, data):
    """Adds the world to a data folder without touching what is already there."""
    folder.mkdir(parents=True, exist_ok=True)
    if in_use(folder / "server.lock"):
        raise OSError("a server is using this folder and could overwrite the world: stop it first")
    path, sequence = folder / f"world-{name}.gtw", folder / "next-id"
    if path.exists():
        raise FileExistsError(f"{path} exists already; nothing written")
    if not sequence.exists():
        if any(folder.glob("world-*.gtw")):
            raise ValueError(f"{sequence} is missing although the folder has worlds: a new one would give "
                             "their owners' numbers to other players")
        sequence.write_text(str(FIRST_ID))
    with open(path, "xb") as file:
        file.write(data)
    return path


def main():
    cli = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    cli.add_argument("dump", type=Path, help="world-NAME-TIME.json")
    cli.add_argument("data", type=Path, help="the server's data folder")
    cli.add_argument("--name", help="world name, by default the one in the dump")
    cli.add_argument("--items", type=Path, default=default_items(), help="items.dat, by default the installed game's")
    cli.add_argument("--keep-fire", action="store_true", help="burning tiles go on burning")
    args = cli.parse_args()
    try:
        dump = json.loads(args.dump.read_text(encoding="utf-8"))
        name, data, remarks = convert(dump, load_items(args.items), args.name, keep_fire=args.keep_fire)
        path = write(args.data, name, data)
    except (OSError, ValueError, KeyError) as error:
        sys.exit(f"import-world: {error}")
    print("\n".join(remarks + [f"Wrote {path} ({len(data)} bytes). Join {name} on a server started with --data {args.data}"]))


if __name__ == "__main__":
    main()
