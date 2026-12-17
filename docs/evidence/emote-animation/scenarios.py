"""Emote scenarios. `events` are [ms, control line] sent while the native client is being recorded."""
import struct

from packets import character, wear


def call(name, *args):
    """A variant-list call on the player: strings (type 2) and signed integers (type 9)."""
    v = bytes([len(args) + 1, 0, 2]) + struct.pack("<I", len(name)) + name.encode()
    for i, a in enumerate(args, 1):
        v += bytes([i, 2]) + struct.pack("<I", len(a)) + a.encode() if isinstance(a, str) else bytes([i, 9]) + struct.pack("<i", a)
    b = bytearray(60)
    struct.pack_into("<IB", b, 0, 4, 1)
    struct.pack_into("<i", b, 8, -1)  # The fixture fills in the player's net ID.
    struct.pack_into("<I", b, 16, 8)
    struct.pack_into("<I", b, 56, len(v))
    return "raw " + (bytes(b) + v).hex()


action = lambda text: call("OnAction", text)
SETUP = [character(), wear()]
HERE = [1600, 770]
at = lambda ms, text: [ms, action(text)]
one = lambda text, frames=220, **k: dict(pos=HERE, events=[at(150, text)], frames=frames, **k)
LONG = "dance dab sleep".split()
TIMED = "wave yes no cheer shower fp omg idk rolleyes furious".split()
walk = lambda text, down=900, **k: dict(pos=HERE, events=[at(150, text)], inputs=[[down, "right", 1], [down + 500, "right", 0]], frames=130, **k)
SCENARIOS = {
    "idle": dict(pos=HERE, events=[], frames=200),
    **{n: one("/" + n, 420) for n in LONG},
    **{n: one("/" + n, 260) for n in TIMED},
    "fold": one("/fold", 660),
    **{f"{n}_walk": walk("/" + n, 450 if n in ("rolleyes",) else 900) for n in [*LONG, *TIMED, "fold"]},
    **{f"{n}_jump": dict(pos=HERE, events=[at(150, "/" + n)], inputs=[[700, "jump", 1], [760, "jump", 0]], frames=130) for n in ("dance", "wave", "fold", "shower")},
    "left_dance": dict(pos=HERE, inputs=[[50, "left", 1], [150, "left", 0]], events=[at(700, "/dance")], frames=200),
    "left_sleep": dict(pos=HERE, inputs=[[50, "left", 1], [150, "left", 0]], events=[at(700, "/sleep")], frames=200),
    "left_fp": dict(pos=HERE, inputs=[[50, "left", 1], [150, "left", 0]], events=[at(700, "/fp")], frames=160),
    "left_furious": dict(pos=HERE, inputs=[[50, "left", 1], [150, "left", 0]], events=[at(700, "/furious")], frames=160),
    "chain": dict(pos=HERE, events=[at(100, "/dance"), at(900, "/wave"), at(1700, "/fold"), at(2500, "/omg"), at(3300, "/dance"), at(4100, "/sleep")], frames=320),
    "repeat_dance": dict(pos=HERE, events=[at(100, "/dance"), at(900, "/dance"), at(1300, "/dance")], frames=150),
    "fall_wave": dict(pos=[1600, 300], settle=0.03, events=[at(120, "/wave")], frames=100),
    "unknown": one("/wibble", 60),
    "love": one("/love", 230),
    "love_left": dict(pos=HERE, inputs=[[50, "left", 1], [150, "left", 0]], events=[at(500, "/love")], frames=90),
    "love_walk": walk("/love"),
    "love_dance": dict(pos=HERE, events=[at(100, "/dance"), at(600, "/love")], frames=260),
    "love_nod": dict(pos=HERE, events=[at(100, "/love"), at(600, "/yes")], frames=150),
    "love_sleep": dict(pos=HERE, events=[at(100, "/sleep"), at(600, "/love")], frames=260),
    "cry": dict(pos=HERE, events=[[150, "say :'("]], frames=230),
    "cry_left": dict(pos=HERE, inputs=[[50, "left", 1], [150, "left", 0]], events=[[500, "say :'("]], frames=90),
    "cry_walk": dict(pos=HERE, events=[[150, "say :'("]], inputs=[[900, "right", 1], [1400, "right", 0]], frames=130),
}
