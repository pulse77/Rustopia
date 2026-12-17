"""Contact tiles: hurt, bumpers, springs, jelly, toggled traps and wall rebounds.

Run with the native-parity skill: parity.py -i knockback-tiles record <this file>
Ground is row 25; row 24 is beside the avatar's feet. Inputs are [ms, key, down].
"""
import struct

from packets import character, tiles


def alive():
    """OnSetFreezeState(0). The fixture kills a player that reports too many hurts."""
    name = b"OnSetFreezeState"
    v = bytes([2, 0, 2]) + struct.pack("<I", len(name)) + name + bytes([1, 5]) + struct.pack("<I", 0)
    b = bytearray(60)
    struct.pack_into("<IB", b, 0, 4, 1)
    struct.pack_into("<i", b, 8, -1)
    struct.pack_into("<I", b, 16, 8)
    struct.pack_into("<I", b, 56, len(v))
    return "raw " + (bytes(b) + v).hex()


AREA = tiles(range(40, 62), range(12, 25)) + tiles(range(40, 62), [25], fg=2)
SETUP = AREA

BASE = [("x", 8, "f32"), ("y", 12, "f32"), ("vx", 0x18C, "enc"), ("vy", 0x19C, "enc"),
        ("rx", 0x134, "f32"), ("ry", 0x138, "f32"), ("ground", 0x184, "u8"), ("ledge", 0x1E8, "u8"),
        ("extra", 0x284, "u8"), ("slick", 0x185, "u8"), ("sticky", 0x186, "u8"), ("hurt", 0x1D9, "u8"),
        ("held", 0x1D8, "u8"), ("jelly", 0x1C00, "u8"), ("jelly_pull", 0x1C04, "f32"),
        ("shown_vy", 0x1604, "f32"), ("life", 0x1E0, "u32"), ("left", 0x131, "u8"),
        ("flags", 0x1DC, "u32"), ("s0", 0x230, "u32"), ("s1", 0x234, "u32"), ("wet", 0x249, "u8"),
        ("gravity", 0x250, "enc"), ("accel", 0x260, "enc"), ("cap", 0x270, "enc"), ("swim", 0x280, "f32")]
FIELDS = [dict(name=n, root="avatar", off=o, type=t) for n, o, t in BASE]
RIGHT, LEFT = [[60, "right", 1]], [[60, "left", 1]]


def jump(at, hold=400):
    return [[at, "jump", 1], [at + hold, "jump", 0]]


def put(*cells):
    return [f"tile {x} {y} {fg} 0 {flags}" for x, y, fg, flags in cells]


def case(cells, pos=(1600, 770), inputs=(), frames=120, extra=(), after=(), settle=None):
    settle = settle or (0.6 if pos[1] == 770 else 0.03)  # Record falls from the start.
    return dict(pos=list(pos), settle=settle, before=[*AREA, *put(*cells), *extra, alive()], inputs=list(inputs), frames=frames,
                after=[*AREA, *after])


def floor(fg, flags=0):
    return [(x, 25, fg, flags) for x in range(48, 54)]


def wall(fg, x=54, flags=0):
    return [(x, y, fg, flags) for y in range(18, 25)]


NORMAL = [character()]
SCENARIOS = {
    "control_wall": case(wall(2), inputs=RIGHT),
    "ice_wall": case(wall(2) + [(x, 25, 440, 0) for x in range(46, 56)], inputs=RIGHT + [[500, "right", 0]], frames=160),
}
for name, fg in dict(lava=4, cactus=330, acid=726, toxic=778, saguaro=8326).items():
    SCENARIOS[f"{name}_side"] = case([(53, 24, fg, 0)], inputs=RIGHT)
    SCENARIOS[f"{name}_fall"] = case([(50, 24, fg, 0)], pos=(1601, 600))
SCENARIOS |= {
    "cactus_side_left": case([(47, 24, 330, 0)], inputs=LEFT),
    "cactus_floor_run": case(floor(330), pos=(1400, 770), inputs=RIGHT, frames=200),
    "cactus_ceiling": case([(x, 21, 330, 0) for x in range(49, 53)], inputs=jump(100), frames=100),
    "cactus_held_jump": case([(50, 24, 330, 0)], pos=(1601, 600), inputs=[[60, "jump", 1]]),
    "cactus_then_wall": case([(50, 24, 330, 0)] + wall(2, 52), pos=(1601, 600), inputs=RIGHT),
    "cactus_wall": case(wall(330), pos=(1600, 770), inputs=RIGHT + jump(300)),
    "cactus_immune": case([(53, 24, 330, 0)], inputs=RIGHT, extra=[character(s0=1 << 9)], after=NORMAL),
    "cactus_ghost": case([(53, 24, 330, 0)], inputs=RIGHT, extra=[character(s0=1)], after=NORMAL),
    "fire_flag": case([(53, 24, 0, 4096)], inputs=RIGHT),
    "fire_flag_floor": case(floor(2, 4096), pos=(1400, 770), inputs=RIGHT),
    "bumper_side": case([(53, 24, 526, 0)], inputs=RIGHT, frames=160),
    "bumper_side_left": case([(47, 24, 526, 0)], inputs=LEFT, frames=160),
    "bumper_fall": case([(50, 24, 526, 0)], pos=(1607, 600), frames=160),
    "bumper_below": case([(50, 21, 526, 0)], pos=(1597, 770), inputs=jump(100)),
    "bumper_held_jump": case([(50, 24, 526, 0)], pos=(1590, 600), inputs=[[60, "jump", 1]], frames=160),
    "bumper_walls": case([(50, 24, 526, 0)] + wall(2, 47) + wall(2, 53), pos=(1612, 600), frames=200),
    "bumper_pair": case([(52, 24, 526, 0), (48, 24, 526, 0)] + wall(2, 55) + wall(2, 45), inputs=RIGHT, frames=200),
    "bumper_new_turret": case([(53, 24, 13624, 0)], inputs=RIGHT),
    "mushroom_fall": case([(50, 24, 194, 0)], pos=(1601, 600), frames=160),
    "mushroom_held": case([(50, 24, 194, 0)], pos=(1601, 600), inputs=[[60, "jump", 1]], frames=200),
    "mushroom_side": case([(53, 24, 194, 0)], inputs=RIGHT),
    "mushroom_below": case([(50, 21, 194, 0)], pos=(1601, 770), inputs=jump(100)),
    "mushroom_floor_run": case(floor(194), pos=(1400, 770), inputs=RIGHT + [[60, "jump", 1]], frames=200),
    "awning_fall": case([(50, 22, 4392, 0)], pos=(1601, 560), inputs=[[60, "jump", 1]], frames=160),
    "awning_below": case([(50, 22, 4392, 0)], pos=(1601, 770), inputs=jump(100), frames=160),
    "jelly_drop": case([(50, 24, 5392, 0)], pos=(1601, 480), frames=200),
    "jelly_held": case([(50, 24, 5392, 0)], pos=(1601, 480), inputs=[[60, "jump", 1]], frames=240),
    "jelly_step": case([(50, 24, 5392, 0)], pos=(1601, 700), inputs=[[60, "jump", 1]], frames=160),
    "vent_on": case([(53, 24, 3284, 64)], inputs=RIGHT),
    "vent_off": case([(53, 24, 3284, 0)], inputs=RIGHT),
    "cloud_on": case([(53, 24, 7202, 64)], inputs=RIGHT),
    "cloud_off": case([(53, 24, 7202, 0)], inputs=RIGHT),
    "launcher_on": case([(50, 24, 3498, 64)], pos=(1601, 700), inputs=[[60, "jump", 1]]),
    "launcher_off": case([(50, 24, 3498, 0)], pos=(1601, 700)),
    "eye_off": case([(53, 24, 1226, 0)], inputs=RIGHT),
    "spikes_immune": case([(53, 24, 162, 0)], inputs=RIGHT, extra=[character(s0=1 << 10)], after=NORMAL),
    "mars_bumper": case([(50, 24, 526, 0)], pos=(1607, 600), extra=["cur 7"], after=["cur 0"], frames=160),
    "pool_cactus": case([(x, y, 0, 1024) for x in range(47, 54) for y in range(20, 25)] + [(50, 24, 330, 1024)], pos=(1601, 660), frames=160),
    "eye_on": case([(53, 24, 1226, 64)], inputs=RIGHT, frames=90),
    "spikes": case([(53, 24, 162, 0)], inputs=RIGHT, frames=90),
}
