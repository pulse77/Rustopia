"""Native 2.994 scenarios for the hazards that run on the tile's own effect timer.

parity.py -i <name> record docs/evidence/action-gaps/hazards.py
One row is one avatar update, which runs the tile effect pass (1402508f8) near its end.
The private server rejects these deaths and the client then reconnects by itself, so restart
the instance before each lethal scenario.
The avatar stands still with its centre in tile (50, 24); tile (50, 23) is the one above its head.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from packets import character, tiles, wear
from scenarios import alive

AREA = tiles(range(44, 58), range(18, 25)) + tiles(range(44, 58), [25], fg=2)
SETUP = AREA


def at(y, x=50):
    return (y * 100 + x) * 0x80


FIELDS = [dict(name=n, root="avatar", off=o, type=t) for n, o, t in [
    ("x", 8, "f32"), ("y", 12, "f32"), ("life", 0x1E0, "u32"), ("s0", 0x230, "u32")]] + [
    dict(name="tick", root="app", off=0x2F4, type="u32"),
    dict(name="timer", root="world", path=[0x28], off=at(24) + 0x3C, type="u32"),
    dict(name="timer_up", root="world", path=[0x28], off=at(23) + 0x3C, type="u32"),
    dict(name="flags_up", root="world", path=[0x28], off=at(23) + 8, type="u16"),
    dict(name="pop", root="world", path=[0x28], off=at(24) + 0x54, type="u8"),
]


def case(centre=0, up=0, up_flags=0, bg=0, frames=230, extra=(), after=(), **kw):
    before = [alive(), *extra, f"tile 50 24 {centre} {bg} 0", f"tile 50 23 {up} 0 {up_flags}"]
    return dict(dict(pos=[1606, 770], settle=0.4, before=before, frames=frames, after=["tile 50 24 0 0 0", "tile 50 23 0 0 0", *after, alive()]), **kw)


SCENARIOS = dict(
    shadows=case(5238), shadows_cowl=case(5238, extra=[wear(hair=5234)], after=[wear()], frames=260),
    laser=case(5666), triffid=case(6402), vent=case(7116), pineapple=case(8526), plant=case(8712),
    bats=case(5240, frames=200),
    murder_hole=case(up=7286, frames=160), murder_hole_door=case(6, up=7286, frames=160),
    bucket_on=case(up=7524, up_flags=0x40, frames=160), bucket_off=case(up=7524, frames=60),
    vent_immune=case(7116, extra=[character(s0=1 << 10)], after=[character()]),
    vent_ghost=case(7116, extra=[character(s0=1)], after=[character()]),
    bubble_wrap=case(bg=328, frames=60), garden=case(bg=5198, frames=60),
    control=case(0, frames=40),
)

WORN = dict(shadows_cowl=dict(hair=5234))
# The hazards are chosen by item ID alone, so the replay needs no catalog values.
ITEMS = {}
