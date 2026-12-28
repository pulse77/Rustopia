"""A world locked by someone who is not there; our player has no access. The server refuses every edit
with a bubble and a sound. Compare the packets."""
from basic import hold
from knockback import CACTUS

STRANGER = "lock 45 24 242 777777777"
DIRT = ["tile 57 24 2 0 0", "tile 53 24 2 0 0"]
FIST, WRENCH = 18, 32


def locked(scene, inputs, updates=150):
    return dict(scene=[STRANGER, *scene], pos=[1760, 770], inputs=inputs, updates=updates)


SCENARIOS = {
    "punch": locked(DIRT, [[5, "punch", [57, 24]], [45, "punch", [57, 24]], [85, "punch", [53, 24]]]),
    "punch_air": locked([], [[5, "punch", [57, 24]], [45, "punch", [56, 23]]], 100),
    "punch_background": locked(["tile 57 24 0 14 0"], [[5, "punch", [57, 24]]], 80),
    "punch_lock": dict(scene=[STRANGER], pos=[1504, 770], updates=80, inputs=[[5, "punch", [45, 24]]]),
    "place": locked(["give 2 20"], [[5, "place", [2, 57, 24]], [45, "place", [2, 53, 24]], [85, "select", FIST]]),
    "wrench": locked(["tile 57 24 20 0 1 020000ffffffff"], [[5, "place", [WRENCH, 57, 24]], [60, "select", FIST]], 100),
    "wrench_lock": dict(scene=[STRANGER], pos=[1504, 770], updates=100,
                        inputs=[[5, "place", [WRENCH, 45, 24]], [60, "select", FIST]]),
    "cactus": locked([f"tile 58 24 {CACTUS} 0 0"], hold("right", 5, 40)),
}
