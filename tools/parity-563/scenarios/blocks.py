"""Blocks that change how the avatar moves: footing, water, fans, springs and one-way tiles.

Geometry as in basic.py. A fall starts by walking off a perch: its right end is at x 1952, so the
avatar leaves it at about 250 px/s and comes down some 100 to 200 px further right.
"""
from basic import dirt, hold, script

ICE, SLIME_FLOOR, MUD, HAY, SNOW = 440, 6984, 8300, 5108, 5396
WATER, GLUE, MIRROR, ON = 0x400, 0x800, 0x20, 0x40
FAN, BELT = 2864, 15486
MUSHROOM, AWNING, JELLY = 194, 4392, 5392
PLATFORM, ONE_WAY, GHOST_BLOCK, SLINGSHOT = 102, 3796, 10056, 16498
POLE, FIELD, JAMMER = 7952, 6748, 4992


def tiles(columns, rows, item=0, flags=0):
    return [f"tile {x} {y} {item} 0 {flags}" for y in rows for x in columns]


def ground(item, columns=range(56, 76), flags=0):
    return tiles(columns, [25], item, flags)


def walk(scene, *holds, updates=130):
    return dict(scene=scene, pos=[1760, 770], inputs=script(*(holds or [hold("right", 5, 65)])), updates=updates)


def fall(scene, row=19, *holds, updates=170):
    """Walks off a perch whose top is at `row`."""
    return dict(scene=dirt(range(58, 61), [row]) + scene, pos=[1870, row * 32 - 30],
                inputs=script(hold("right", 5, 45), *holds), updates=updates)


def taps(*starts, length=6):
    return [hold("jump", at, at + length) for at in starts]


POOL = tiles(range(57, 72), range(17, 25), flags=WATER)
RIGHT = hold("right", 5, 65)
SCENARIOS = {
    # Footing
    "ice_slide": walk(ground(ICE), updates=170),
    "ice_turn": walk(ground(ICE), RIGHT, hold("left", 65, 100), updates=200),
    "ice_jump": walk(ground(ICE), hold("right", 5, 50), hold("jump", 40, 80), updates=170),
    "slime_floor": walk(tiles(range(57, 70), [24], SLIME_FLOOR), hold("right", 5, 65), hold("jump", 12, 50), updates=170),
    "mud_walk": walk(ground(MUD)),
    "mud_jump": walk(ground(MUD), hold("right", 5, 85), hold("jump", 45, 85)),
    "hay_jump": walk(ground(HAY), hold("right", 5, 85), hold("jump", 45, 85)),
    "snow_jump": walk(ground(SNOW), hold("right", 5, 85), hold("jump", 45, 85)),
    "glue_walk": walk(tiles(range(57, 66), [24], flags=GLUE)),
    "ghost_block": walk(ground(GHOST_BLOCK)),
    # Water
    "water_walk": walk(POOL, hold("right", 5, 85)),
    "water_strokes": walk(POOL, hold("right", 5, 40), *taps(50, 72, 94, 116), updates=200),
    "water_hold": walk(POOL, hold("right", 5, 40), hold("jump", 50, 110), updates=200),
    "water_fall": fall(POOL, 15, updates=220),
    # Fans and belts
    "fan": walk(tiles(range(58, 64), [24], FAN)),
    "fan_against": walk(tiles(range(58, 64), [24], FAN, MIRROR), hold("right", 5, 95)),
    "belt": walk(ground(BELT, range(57, 68))),
    "belt_against": walk(ground(BELT, range(57, 68), MIRROR)),
    # Springs
    "mushroom_fall": fall(tiles(range(62, 72), [24], MUSHROOM)),
    "mushroom_held": fall(tiles(range(62, 72), [24], MUSHROOM), 19, hold("jump", 60, 150)),
    "awning_fall": fall(tiles(range(62, 72), [23], AWNING)),
    "awning_below": walk(tiles(range(54, 58), [22], AWNING), hold("jump", 5, 45), updates=150),
    "jelly_fall": fall(tiles(range(62, 72), [24], JELLY), 16, updates=220),
    "jelly_held": fall(tiles(range(62, 72), [24], JELLY), 16, hold("jump", 60, 190), updates=240),
    # One-way and special tiles
    "platform_up": walk(tiles(range(53, 58), [22], PLATFORM), hold("jump", 5, 45), updates=100),
    "platform_walk": walk(tiles([58], [24], PLATFORM), hold("right", 5, 65)),
    "one_way": walk(tiles([58], [23, 24], ONE_WAY), hold("right", 5, 65)),
    "one_way_mirrored": walk(tiles([58], [23, 24], ONE_WAY, MIRROR), hold("right", 5, 65)),
    "slingshot": walk(tiles([55], [24], SLINGSHOT), hold("jump", 5, 35), hold("right", 5, 75), updates=130),
    "slingshot_mirrored": walk(tiles([55], [24], SLINGSHOT, MIRROR), hold("jump", 5, 35), updates=130),
    "pole": walk(tiles([57, 58], range(18, 25), POLE), hold("right", 5, 30), hold("jump", 20, 60)),
    "antigravity_field": walk(tiles([57, 58], range(18, 25), FIELD), hold("right", 5, 30), hold("jump", 20, 60)),
    "antigravity": walk([f"tile 70 24 {JAMMER} 0 {ON}"], hold("jump", 5, 45), hold("jump", 90, 110), updates=220),
}
