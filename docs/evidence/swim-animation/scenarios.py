"""Avatar pose update (1400aada0) in and around water; R = avatar+0x3c8."""
from packets import tiles

SETUP = tiles(range(50, 72), range(12, 25), flags=0x400)
HOOK, SELF = 0xAADA0, None
F = lambda n, off, t: dict(name=n, root="this", off=off, type=t)
FIELDS = [F("grounded", 0x125F, "u8"), F("wet", 0x1261, "u8"), F("surf", 0x1267, "u8"), F("vx", 0x1238, "f32"),
          F("vy", 0x123C, "f32"), F("cadence", 0x135C, "f32"), F("pdt", 0x1314, "f32"), F("state", 0x1294, "u8"),
          F("face", 0x12D0, "u8"), F("phase", 0x12D1, "u8"), F("step", 0x12A8, "u8"), F("a", 0x12B4, "f32"),
          F("ta", 0x12B8, "f32"), F("b", 0x12BC, "f32"), F("tb", 0x12C0, "f32"), F("ra", 0x12C4, "f32"), F("rb", 0x12C8, "f32")]


def tap(*times, hold=60):
    return [e for t in times for e in ([t, "jump", 1], [t + hold, "jump", 0])]


SCENARIOS = {
    "sink_to_floor": dict(pos=[1900, 480], settle=0.03, inputs=[], frames=240),
    "strokes_up": dict(pos=[1900, 760], inputs=tap(200, 520, 840, 1160, 1480), frames=160),
    "strokes_right": dict(pos=[1650, 600], settle=0.03, inputs=[[50, "right", 1], *tap(200, 600, 1000, 1400, 1800), [2300, "right", 0]], frames=200),
    "strokes_left": dict(pos=[2200, 600], settle=0.03, inputs=[[50, "left", 1], *tap(200, 600, 1000, 1400, 1800), [2300, "left", 0]], frames=200),
    "hold_jump": dict(pos=[1900, 700], settle=0.03, inputs=[[200, "jump", 1], [2500, "jump", 0]], frames=190),
    "walk_on_floor": dict(pos=[1900, 770], inputs=[[100, "right", 1], *tap(700), [1600, "right", 0]], frames=130),
    "fall_in": dict(pos=[1900, 200], settle=0.03, inputs=[[50, "right", 1], [1500, "right", 0]], frames=180),
    "walk_in": dict(pos=[1540, 770], inputs=[[50, "right", 1], *tap(500, 900), [1700, "right", 0]], frames=140),
}
