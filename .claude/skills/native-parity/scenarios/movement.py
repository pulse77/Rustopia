"""Worked example: water, antigravity and double jumps. Copy this for a new feature.

Inputs are [milliseconds, "left"|"right"|"jump", 1 down / 0 up]. The avatar stands at y=770.
Optional module settings: HOOK (RVA), SELF (root the hook's first argument must equal), FIELDS, CALLS.
"""
from packets import character, tiles

SETUP = tiles(range(56, 66), range(10, 25), flags=0x400) + ["tile 96 24 4992 0 0"]
ON, OFF = "tile 96 24 4992 0 64", "tile 96 24 4992 0 0"


def tap(*times, hold=60):
    return [e for t in times for e in ([t, "jump", 1], [t + hold, "jump", 0])]


SCENARIOS = {
    "walk_jump": dict(pos=[1400, 770], inputs=[[100, "right", 1], *tap(500), [1300, "right", 0]], frames=130),
    "pool_strokes": dict(pos=[1920, 300], settle=0.03, inputs=tap(300, 630, 960, 1290), frames=120),
    "antigravity": dict(pos=[1400, 770], before=[ON], inputs=tap(100, 800, 1000, hold=500), frames=160, after=[OFF]),
    "double_jump": dict(pos=[1400, 770], before=[character(s0=2)], inputs=tap(100, 400, 600), frames=110, after=[character()]),
}
