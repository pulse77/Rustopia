"""Native 2.994 scenarios for climbing, fans and the timed hazard family.

parity.py -i <name> record docs/evidence/action-gaps/scenarios.py
"""
import struct

from packets import character, tiles, wear

CLIMB, SOLID = 3586, 2


def inventory(*worn):
    """Full inventory packet. The climbing check reads the equipped slots, not the visible clothing."""
    rows = [(18, 1, 0), (32, 1, 0), *[(i, 1, 1) for i in worn]]
    v = bytes([1]) + struct.pack("<IB", 16, len(rows)) + b"".join(struct.pack("<HBB", *r) for r in rows)
    b = bytearray(60)
    struct.pack_into("<IB", b, 0, 4, 9)
    struct.pack_into("<i", b, 8, -1)
    struct.pack_into("<I", b, 16, 8)
    struct.pack_into("<I", b, 56, len(v))
    return "raw " + (bytes(b) + v).hex()


def alive():
    """OnSetFreezeState(0). The fixture sometimes freezes a player after a correction."""
    name = b"OnSetFreezeState"
    v = bytes([2, 0, 2]) + struct.pack("<I", len(name)) + name + bytes([1, 5]) + struct.pack("<I", 0)
    b = bytearray(60)
    struct.pack_into("<IB", b, 0, 4, 1)
    struct.pack_into("<i", b, 8, -1)
    struct.pack_into("<I", b, 16, 8)
    struct.pack_into("<I", b, 56, len(v))
    return "raw " + (bytes(b) + v).hex()


# The columns of docs/evidence/knockback-tiles, so both replays can share a reader.
FIELDS = [dict(name=n, root="avatar", off=o, type=t) for n, o, t in [
    ("x", 8, "f32"), ("y", 12, "f32"), ("vx", 0x18C, "enc"), ("vy", 0x19C, "enc"),
    ("rx", 0x134, "f32"), ("ry", 0x138, "f32"), ("ground", 0x184, "u8"), ("ledge", 0x1E8, "u8"),
    ("extra", 0x284, "u8"), ("slick", 0x185, "u8"), ("sticky", 0x186, "u8"), ("hurt", 0x1D9, "u8"),
    ("held", 0x1D8, "u8"), ("jelly", 0x1C00, "u8"), ("jelly_pull", 0x1C04, "f32"),
    ("shown_vy", 0x1604, "f32"), ("life", 0x1E0, "u32"), ("left", 0x131, "u8"),
    ("flags", 0x1DC, "u32"), ("s0", 0x230, "u32"), ("s1", 0x234, "u32"), ("wet", 0x249, "u8"),
    ("gravity", 0x250, "enc"), ("accel", 0x260, "enc"), ("cap", 0x270, "enc"), ("swim", 0x280, "f32")]]


# A solid wall with climbing tiles in front, and one plain wall.
SETUP = (tiles([60], range(10, 25), fg=SOLID) + tiles([58, 59], range(10, 25), fg=CLIMB)
         + tiles([66], range(10, 25), fg=SOLID) + tiles([53, 55], range(10, 25), fg=SOLID) + tiles([54], range(10, 25), fg=CLIMB)
         + tiles(range(30, 36), [24], fg=2864) + tiles(range(36, 42), [24], fg=2864, flags=0x20))


def tap(*times, hold=60):
    return [e for t in times for e in ([t, "jump", 1], [t + hold, "jump", 0])]


GEAR = dict(picks=(3588, "hand"), claws=(8042, "hand"), boots=(3590, "feet"), spider=(8018, "feet"),
            mountain=(5440, "feet"), ezio=(7094, "feet"), wild=(5712, "hair"))
UP = [[50, "right", 1], *tap(300, 700, 1200, 1700), [2300, "right", 0]]
CLEAR = [inventory(), wear(), character()]


def climb(item=None, slot=None, **kw):
    # Wearing S.P.I.D.E.R. Legs visibly crashes the patched client, so that item stays in the bag.
    before = [inventory(item), *([wear(**{slot: item})] if item != 8018 else [])] if item else []
    return dict(dict(pos=[1846, 770], before=before, inputs=UP, frames=170, after=CLEAR), **kw)


SCENARIOS = {f"climb_{n}": climb(*v) for n, v in GEAR.items()}
SCENARIOS.update(
    climb_bare=climb(),
    climb_wild_power=climb(*GEAR["wild"], before=[inventory(5712), wear(hair=5712), character(s1=0x100)]),
    climb_plain_wall=climb(*GEAR["picks"], pos=[2070, 770]),
    climb_shaft=climb(*GEAR["picks"], pos=[1734, 770], inputs=[[50, "right", 1], *tap(250, 600), [900, "right", 0], [900, "left", 1],
                      *tap(1000, 1400), [1800, "left", 0]]),
    climb_slick=climb(*GEAR["picks"], before=[inventory(3588), wear(hand=3588, neck=8374)]),
    climb_ghost=climb(*GEAR["picks"], before=[inventory(3588), wear(hand=3588), character(s0=1)], frames=60),
    climb_double=climb(*GEAR["picks"], before=[inventory(3588), wear(hand=3588), character(s0=2)]),
    fans=dict(pos=[970, 770], inputs=[[800, "left", 1], [1500, "left", 0], *tap(1700)], frames=170),
    inside_right=dict(pos=[1902, 600], settle=0.02, inputs=[[20, "right", 1], [500, "right", 0]], frames=50),
    inside_left=dict(pos=[1902, 600], settle=0.02, inputs=[[20, "left", 1], [500, "left", 0]], frames=50),
    inside_floor=dict(pos=[1902, 770], inputs=[[20, "left", 1], *tap(300), [700, "left", 0]], frames=60),
)
for _name, _case in SCENARIOS.items():
    _case["before"] = [*_case.get("before", []), alive()]
    # A correction needs a moment to arrive; only the embedded starts must be read at once.
    _case.setdefault("settle", 1.2)

# Equipped items of each scenario, for the replay.
WORN = {f"climb_{n}": {slot: item} for n, (item, slot) in GEAR.items()}
WORN |= dict(climb_wild_power=dict(hair=5712), climb_slick=dict(hand=3588, neck=8374),
             **{f"climb_{n}": dict(hand=3588) for n in ("plain_wall", "shaft", "ghost", "double")})
# [action, collision, property bit 15] from the modern items.dat.
ITEMS = {2: [17, 1, 0], CLIMB: [145, 0, 0], 2864: [60, 0, 0]}
