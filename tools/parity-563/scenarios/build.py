"""Placing and punching dirt beside the avatar. Compare the packets; the replay test does not follow
tile changes, so do not pack this one."""
SCENARIOS = {
    "place_punch": dict(scene=["give 2 20"], pos=[1760, 770],
        inputs=[[5, "place", [2, 57, 24]], [40, "place", [2, 53, 24]], [75, "punch", [57, 24]], [110, "punch", [57, 24]],
                [145, "punch", [57, 24]], [180, "select", 18]], updates=200),
    # A request says where the avatar faced before it turned to the tile: the first of each side differs.
    "turn": dict(scene=["give 2 20", "tile 53 24 2 0 0", "tile 57 24 2 0 0"], pos=[1760, 770],
        inputs=[[5, "punch", [53, 24]], [45, "punch", [53, 24]], [85, "punch", [57, 24]], [125, "punch", [57, 24]],
                [165, "place", [2, 53, 23]], [205, "place", [2, 57, 23]]], updates=240),
}
