"""Checked snapshots of selected Windows 2.994 fields. See README for provenance."""

import math
import struct


class Snapshot:
    def __init__(self, base, read):
        self.base = base
        self.read = read

    def unpack(self, address, fmt):
        fmt = "<" + fmt
        values = struct.unpack(fmt, self.read(address, struct.calcsize(fmt)))
        if not all(math.isfinite(x) for x in values):
            raise ValueError("Invalid native scalar")
        return values

    def pointer(self, address):
        (p,) = self.unpack(address, "Q")
        if p and not 0x10000 <= p < 1 << 47:
            raise ValueError("Invalid native pointer")
        return p

    def world(self):
        app = self.pointer(self.base + 0x40A730)
        game = app and self.pointer(app + 0xB10)
        world = game and self.pointer(game + 0x128)
        avatar = game and self.pointer(game + 0x180)
        if not world or not avatar:
            return None
        width, height = self.unpack(world + 0x18, "II")
        tiles, end = self.unpack(world + 0x28, "QQ")
        if not (
            tiles
            and 0 < width * height <= 1_000_000
            and end - tiles == width * height * 0x80
        ):
            return None
        return world, avatar, width, height

    def player(self):
        scene = self.world()
        if not scene:
            return {"state": "no_valid_world"}
        _, avatar, width, height = scene
        x, y = self.unpack(avatar + 8, "ff")
        (grounded,) = self.unpack(avatar + 0x184, "B")
        if grounded > 1:
            raise ValueError("Unexpected grounded flag")
        if scene != self.world():
            raise RuntimeError("World changed while sampling")
        return {
            "state": "world_loaded",
            "width": width,
            "height": height,
            "x": x,
            "y": y,
            "grounded": bool(grounded),
        }

    def stacks(self):
        scene = self.world()
        if not scene:
            raise RuntimeError("World unavailable")
        app = self.pointer(self.base + 0x40A730)
        db = self.pointer(app + 0xB10) + 0x1B0
        head, count = self.unpack(db + 0x20, "QQ")
        (selected,) = self.unpack(db + 0x30, "H")
        (capacity,) = self.unpack(db + 0x38, "I")
        if not head or count > 250:
            raise ValueError("Invalid stack list")
        node = self.pointer(head)
        seen = set()
        stacks = []
        for _ in range(count):
            if not node or node == head or node in seen:
                raise ValueError("Broken stack list")
            seen.add(node)
            item, amount, flags = self.unpack(node + 0x10, "HBB")
            stacks.append(
                {
                    "item": item,
                    "amount": amount,
                    "flags": flags,
                    "equipped": bool(flags & 1),
                }
            )
            node = self.pointer(node)
        if (
            node != head
            or scene != self.world()
            or (head, count) != self.unpack(db + 0x20, "QQ")
        ):
            raise RuntimeError("Inventory changed during sample")
        return {"selected": selected, "capacity": capacity, "stacks": stacks}

    def tile(self, x, y):
        scene = self.world()
        if not scene:
            raise RuntimeError("World unavailable")
        world, _, width, height = scene
        if not (0 <= x < width and 0 <= y < height):
            raise ValueError("Outside world")
        tiles = self.pointer(world + 0x28)
        fg, bg, flags = self.unpack(tiles + (y * width + x) * 0x80 + 4, "HHH")
        if self.world() != scene or self.pointer(world + 0x28) != tiles:
            raise RuntimeError("World changed during sample")
        return {"x": x, "y": y, "foreground": fg, "background": bg, "flags": flags}

    def inventory(self):
        gui = self.pointer(self.base + 0x40B3B0)
        if not gui:
            return {"available": False}
        position = self.pointer(gui + 0xD8)
        start, end = self.unpack(gui + 0xE0, "QQ")
        count, remainder = divmod(end - start, 12)
        if remainder or not 0 <= count <= 4096 or (count and not start):
            raise ValueError("Invalid inventory GUI vector")
        records = []
        for i in range(count):
            item, x, y = self.unpack(start + 12 * i, "iff")
            if item or x or y:
                records.append(
                    {"index": i, "item": item, "center_x": x, "icon_top_y": y}
                )
        if gui != self.pointer(self.base + 0x40B3B0) or (start, end) != self.unpack(
            gui + 0xE0, "QQ"
        ):
            raise RuntimeError("Inventory changed while sampling")
        return {
            "available": True,
            "position": self.unpack(position, "ff") if position else None,
            "record_count": count,
            "records": records,
        }

    def objects(self):
        scene = self.world()
        if not scene:
            raise RuntimeError("World unavailable")
        head = scene[0] + 0x58
        sentinel, count = self.unpack(head, "QQ")
        if not sentinel or count > 4096:
            raise ValueError("Invalid or oversized object list")
        seen = set()
        node = self.pointer(sentinel)
        objects = []
        for _ in range(count):
            if not node or node == sentinel or node in seen:
                raise ValueError("Broken object list")
            seen.add(node)
            x, y, item, amount, flags, uid, spawn, pickup = self.unpack(
                node + 0x18, "ffHBBIII"
            )
            objects.append(
                {
                    "x": x,
                    "y": y,
                    "item": item,
                    "amount": amount,
                    "flags": flags,
                    "uid": uid,
                    "spawn_tick": spawn,
                    "pickup_tick": pickup,
                }
            )
            node = self.pointer(node)
        if (
            node != sentinel
            or (sentinel, count) != self.unpack(head, "QQ")
            or scene != self.world()
        ):
            raise RuntimeError("Object list changed while sampling")
        return {"objects": objects}
