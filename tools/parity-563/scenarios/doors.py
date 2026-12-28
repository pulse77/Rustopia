"""Doors, portals and gates. Geometry as in basic.py.

The avatar starts inside tile 55,24. A door is used by tapping its own tile. The test account
owns no lock here, so everybody has access.
"""
from basic import hold
from blocks import ON, tiles, walk

DOOR, PORTAL, CHECKPOINT = 12, 544, 410
OPEN_GATE, ENTRANCE, VIP, EVIL_EYE = 598, 224, 3798, 1226
PUBLIC = 0x80
VIP_DATA = "2c000000000000000000"    # kind 44: flags, owner, no players on its list


def pair(item, near, far=64):
    """Two doors that lead to each other."""
    empty = "1 01000000"    # flag 1 and door data: no label, no flags
    return [f"tile {near} 24 {item} 0 {empty}", f"tile {far} 24 {item} 0 {empty}", f"door {near} 24 A B", f"door {far} 24 B A"]


def tap(at, x):
    return [[at, "punch", [x, 24]]]


SCENARIOS = {
    "door": walk(pair(DOOR, 55), tap(10, 55), updates=150),
    "door_and_walk": walk(pair(DOOR, 55), tap(10, 55), hold("right", 90, 120), updates=170),
    "door_held_key": walk(pair(DOOR, 57), hold("right", 5, 90), tap(27, 57), updates=170),
    "door_there_and_back": walk(pair(DOOR, 55), tap(10, 55), tap(110, 64), updates=230),
    "portal": walk(pair(PORTAL, 58), hold("right", 5, 40), updates=180),
    "portal_held": walk(pair(PORTAL, 58), hold("right", 5, 110), updates=200),
    "portal_jump": walk(pair(PORTAL, 58), hold("right", 5, 60), hold("jump", 12, 40), updates=200),
    "checkpoint": walk(tiles([58], [24], CHECKPOINT)),
    "gate_closed": walk(tiles([58], [23, 24], OPEN_GATE)),
    "gate_open": walk(tiles([58], [23, 24], OPEN_GATE, ON)),
    "entrance": walk(tiles([58], [23, 24], ENTRANCE)),
    "entrance_public": walk(tiles([58], [23, 24], ENTRANCE, PUBLIC)),
    "vip_entrance": walk(tiles([58], [23, 24], VIP, f"1 {VIP_DATA}")),
    "vip_entrance_public": walk(tiles([58], [23, 24], VIP, f"{PUBLIC | 1} {VIP_DATA}")),
    "evil_eye_closed": walk(tiles([58], [24], EVIL_EYE)),
}
