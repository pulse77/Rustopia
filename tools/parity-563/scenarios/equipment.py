"""Clothing and jump powers that change how the avatar moves. Geometry as in blocks.py."""
from basic import dirt, hold
from blocks import ICE, POOL, SNOW, fall, ground, taps, tiles, walk
from knockback import CACTUS, LAVA

CLIMBING_WALL = 3586
LEFT, RIGHT, JUMP = "left", "right", "jump"
RUN = hold(RIGHT, 5, 85)


def wear(scenario, *items, jumps=0):
    lines = ["wear " + " ".join(map(str, items))] if items else []
    return dict(scenario, scene=scenario["scene"] + lines + ([f"jumps {jumps}"] if jumps else []))


def air():
    """A jump, a second press in the air, and a held fall."""
    return walk([], hold(RIGHT, 5, 60), *taps(20, 36), hold(JUMP, 80, 120), updates=170)


def glide():
    return fall([], 12, hold(JUMP, 50, 170), updates=230)


def pool():
    return fall(POOL, 15, hold(JUMP, 95, 101), updates=320)


# A wall of climbing tiles in front of a solid one: the avatar walks into it and jumps up.
WALL = tiles([58], range(17, 25), CLIMBING_WALL) + dirt([59], range(17, 25))
CLIMB = walk(WALL, hold(RIGHT, 5, 185), *taps(40, 85, 130), updates=230)

SCENARIOS = {
    # Powers from the server
    "double_jump": wear(air(), 156),
    "double_jump_ledge": wear(fall([], 17, *taps(55, 75)), 156),
    "jetpack": wear(air(), 160),
    "double_and_high": wear(air(), 5322, 160),
    "speedy": wear(walk([], RUN, hold(JUMP, 40, 80)), 592),
    "cursed": wear(walk([], RUN, hold(JUMP, 40, 80), updates=170), 590),
    "swim_fins": wear(walk(POOL, RUN, *taps(50, 72)), 844),
    # Gliding
    **{f"glide_{name}": wear(glide(), item) for name, item in
       dict(parasol=1020, soda_jetpack=1762, scarf=5200, propeller=13610, legendary=1784, carpet=7144,
            halo=5278, pants=4946, silk=10632).items()},
    "glide_no": glide(),
    "glide_water": wear(fall(POOL, 13, hold(JUMP, 50, 170), updates=230), 1020),
    # Footing
    "slick_blob": wear(walk([], updates=170), 8374),
    "slick_penguin": wear(walk([], RUN, hold(JUMP, 40, 80), updates=190), 10404),
    "grip_catalog": wear(walk(ground(ICE), updates=170), 15852),
    "skates_on_ice": wear(walk(ground(ICE), updates=170), 5418),
    "snowshoes": wear(walk(ground(SNOW), RUN, hold(JUMP, 45, 85)), 5420),
    # Climbing
    "climb_no": CLIMB,
    "climb_picks": wear(CLIMB, 3588),
    "climb_boots": wear(CLIMB, 3590),
    "climb_catalog": wear(CLIMB, 16404),
    # On and in water
    **{f"water_{name}": wear(pool(), item) for name, item in
       dict(surfboard=4822, dinghy=6996, jet_ski=7518, floatie=1666, water_wings=1668).items()},
    "water_no": pool(),
    # They run without a key, so the avatar starts pressed against a wall. It must face right, as
    # after the scenario before this one.
    "autorun_feet": dict(scene=dirt([50, 56], range(20, 24)) + dirt([56], [24]) + ["wear 9420"], pos=[1772, 770],
                         inputs=hold(LEFT, 30, 36) + hold(JUMP, 60, 90), updates=130),
    # Contact damage
    "boots_lava": wear(walk(tiles([58], [24], LAVA), hold(RIGHT, 5, 40), updates=150), 250),
    "boots_cactus": wear(walk(tiles([58], [24], CACTUS), hold(RIGHT, 5, 40), updates=150), 3718),
    # Jump powers
    "charge_short": wear(walk([], hold(JUMP, 5, 25)), jumps=1),
    "charge_full": wear(walk([], hold(JUMP, 5, 80), updates=170), jumps=1),
    "charge_walk": wear(walk([], RUN, hold(JUMP, 20, 50), updates=170), jumps=1),
    "dash": wear(walk([], hold(RIGHT, 5, 10), hold(RIGHT, 16, 22)), jumps=2),
    "dash_left": wear(walk([], hold(LEFT, 5, 10), hold(LEFT, 16, 60)), jumps=2),
    "dash_slow": wear(walk([], hold(RIGHT, 5, 10), hold(RIGHT, 50, 56)), jumps=2),
    "drop_jump": wear(walk([], RUN, *taps(20, 45), updates=170), jumps=4),
    "drop_jump_fall": wear(fall([], 13, *taps(60)), jumps=4),
}
