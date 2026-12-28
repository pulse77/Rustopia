"""Basic movement for 5.63. Copy this for a new feature. Format: ../FORMAT.md.

Tiles are 32 px and ground starts at row 25 (y 800). The avatar is 20x30 px and `pos` is its
top-left corner, so it stands at y 770. Distances assume 17 ms updates, 250 to 310 px/s walking
speed and 450 px/s jump speed: a full jump rises about 100 px and lasts about 54 updates.
"""
DIRT = 2


def dirt(columns, rows):
    return [f"tile {x} {y} {DIRT} 0 0" for y in rows for x in columns]


def hold(key, start, end):
    return [[start, key, 1], [end, key, 0]]


def script(*holds):
    return sorted((event for h in holds for event in h), key=lambda event: event[0])


SCENARIOS = {
    "stand": dict(scene=[], pos=[1760, 770], inputs=[], updates=60),
    "walk_right": dict(scene=[], pos=[1760, 770], inputs=hold("right", 5, 65), updates=100),
    "walk_left": dict(scene=[], pos=[1440, 770], inputs=hold("left", 5, 65), updates=100),
    # Released while still rising, then held past the top.
    "short_jump": dict(scene=[], pos=[1760, 770], inputs=hold("jump", 5, 9), updates=80),
    "full_jump": dict(scene=[], pos=[1760, 770], inputs=hold("jump", 5, 45), updates=90),
    "walk_jump": dict(scene=[], pos=[1760, 770],
                      inputs=script(hold("right", 5, 75), hold("jump", 25, 65)), updates=120),
    # Right is released and left pressed on the same update, near the top of the jump.
    "air_turn": dict(scene=[], pos=[1760, 770],
                     inputs=script(hold("right", 5, 45), hold("jump", 20, 60), hold("left", 45, 85)), updates=120),
    # Wall from x 1920: the avatar stops at x 1900, 100 px away.
    "wall": dict(scene=dirt([60], [23, 24]), pos=[1800, 770], inputs=hold("right", 5, 65), updates=90),
    # Underside at y 736: the head hits it after 34 px.
    "ceiling": dict(scene=dirt(range(60, 65), [22]), pos=[1990, 770], inputs=hold("jump", 5, 45), updates=80),
    # Platform top at y 704 (standing y 674), right end at x 2048: 88 px to walk, then 96 px down.
    "ledge": dict(scene=dirt(range(60, 64), [22]), pos=[1960, 674], inputs=hold("right", 5, 65), updates=110),
}
