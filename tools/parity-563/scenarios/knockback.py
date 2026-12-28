"""Tiles that hurt, throw back or kill the avatar. Geometry as in blocks.py."""
from basic import dirt, hold
from blocks import ON, WATER, fall, tiles, walk

LAVA, CACTUS, TOXIC, ACID, SAGUARO, VENT = 4, 330, 778, 726, 8326, 3284
BUMPER, JELLY_BUMPER, TURRET, SPIKES = 526, 5386, 13624, 162
FIRE = 0x1000


def side(item, flags=0, *holds, updates=150):
    """A tile beside the feet, 76 px to the right of the avatar."""
    return walk(tiles([58], [24], item, flags), *(holds or [hold("right", 5, 40)]), updates=updates)


def drop(item, flags=0, *holds, updates=190):
    return fall(tiles(range(62, 72), [24], item, flags), 19, *holds, updates=updates)


SCENARIOS = {
    **{f"{name}_side": side(item) for name, item in
       dict(lava=LAVA, cactus=CACTUS, toxic=TOXIC, acid=ACID, saguaro=SAGUARO, bumper=BUMPER,
            jelly_bumper=JELLY_BUMPER, turret=TURRET).items()},
    **{f"{name}_fall": drop(item) for name, item in
       dict(lava=LAVA, cactus=CACTUS, bumper=BUMPER).items()},
    "cactus_side_left": dict(scene=tiles([51], [24], CACTUS), pos=[1720, 770], inputs=hold("left", 5, 40), updates=150),
    "cactus_held": side(CACTUS, 0, hold("right", 5, 110)),
    "cactus_fall_held": drop(CACTUS, 0, hold("jump", 60, 150)),
    "cactus_ceiling": walk(tiles(range(53, 58), [21], CACTUS), hold("jump", 5, 45), updates=150),
    "cactus_then_wall": side(CACTUS) | dict(scene=tiles([58], [24], CACTUS) + dirt([53], range(20, 25))),
    "cactus_in_water": walk(tiles(range(56, 72), range(17, 25), flags=WATER) + tiles([60], [24], CACTUS, WATER),
                            hold("right", 5, 80), updates=170),
    "bumper_fall_held": drop(BUMPER, 0, hold("jump", 60, 150)),
    "bumper_ceiling": walk(tiles(range(53, 58), [21], BUMPER), hold("jump", 5, 45), updates=150),
    "bumper_pair": side(BUMPER) | dict(scene=tiles([53, 58], [24], BUMPER), updates=200),
    "vent_on": side(VENT, ON),
    "vent_off": side(VENT),
    "fire_side": side(2, FIRE),
    "fire_air": side(0, FIRE),
    "spikes": side(SPIKES),
}
