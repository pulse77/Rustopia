"""Server packets for scenario files. Each helper returns one control-channel line."""
import struct

SLOTS = "hat shirt pants feet face hand back hair neck".split()


def character(s0=0, s1=0, swim=125.0, accel=1200.0, speed=250.0, gravity=1000.0):
    """Subtype 20 movement parameters (Windows 1402468c8). Defaults restore a normal player."""
    b = bytearray(60)
    struct.pack_into("<IB3B", b, 0, 4, 20, 0, 128, 128)
    struct.pack_into("<i", b, 8, -1)  # The fixture fills in the player's net ID.
    struct.pack_into("<IfIffff", b, 16, s1, swim, s0, accel, 200.0, speed, gravity)
    return "raw " + b.hex()


def wear(**slots):
    """OnSetClothing by slot name. No arguments removes everything."""
    worn = [float(slots.pop(n, 0)) for n in SLOTS]
    if slots:
        raise ValueError(f"Unknown slots {list(slots)}")
    name = b"OnSetClothing"
    v = bytes([6, 0, 2]) + struct.pack("<I", len(name)) + name
    for i in range(3):
        v += bytes([i + 1, 4]) + struct.pack("<3f", *worn[i * 3:i * 3 + 3])
    v += bytes([4, 5]) + struct.pack("<I", 2190853119) + bytes([5, 4]) + bytes(12)
    b = bytearray(60)
    struct.pack_into("<IB", b, 0, 4, 1)
    struct.pack_into("<i", b, 8, -1)
    struct.pack_into("<I", b, 16, 8)
    struct.pack_into("<I", b, 56, len(v))
    return "raw " + (bytes(b) + v).hex()


def tiles(xs, ys, fg=0, bg=0, flags=0):
    return [f"tile {x} {y} {fg} {bg} {flags}" for y in ys for x in xs]
