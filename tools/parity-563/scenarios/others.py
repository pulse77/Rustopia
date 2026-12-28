"""How a client shows another player. The other player is the server's puppet: it plays movement
packets that the original client sent in earlier recordings (others.json, 60-byte packets with their
milliseconds). `gap`, `warp` and `burst` are the packets of `speedy` with a 1.5 s hole, 150 px moved
aside for three packets, and three at a time. We stand still and watch."""
import json
from pathlib import Path


def scenario(s):
    x, y = s["at"]
    scene = [line for line in s["scene"] if not line.startswith("lock")]
    return dict(scene=[*scene, f"puppet {x:.0f} {y:.0f}"], pos=[1980, 770], inputs=[], packets=s["packets"],
                updates=(s["packets"][-1][0] + 1500) // 17)


SCENARIOS = {name: scenario(s) for name, s in json.loads(
    Path(__file__).with_name("others.json").read_text(encoding="utf-8")).items()}
