"""Pairs a screenshot of the native window with the pose fields read just before and after it.
Usage: frames.py <instance> <out dir> x y seconds [press]   (press: one native jump stroke first)"""
import json, sys, time
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / ".claude/skills/native-parity/scripts"))
sys.path.insert(0, str(ROOT / "docs/evidence/swim-animation"))
import parity, scenarios
name, out, x, y, wait = sys.argv[1], Path(sys.argv[2]), *sys.argv[3:6]
me = parity.Instance(name); s = me.session(); out.mkdir(parents=True, exist_ok=True)
device, script = me.agent(s)
R = 0x3C8
fields = [dict(f, root="avatar", off=f["off"] + R) for f in scenarios.FIELDS]
fields += [dict(name="x", root="avatar", off=8, type="f32"), dict(name="y", root="avatar", off=12, type="f32")]
# Hold the game's update thread while the picture is taken. Pictures only: never use
# a trace recorded this way as timing evidence.
HOLD = """
const at = r => Process.mainModule.base.add(r);
let want = false;
rpc.exports = { hold() { want = true; } };
Interceptor.attach(at(0x23e024), { onEnter(a) {
    if (!want || !a[0].equals(at(0x40a730).readPointer().add(0xb10).readPointer().add(0x180).readPointer())) return;
    want = false;
    let more = true;
    const f = (o, t) => t === 'f32' ? a[0].add(o).readFloat() : t === 'u8' ? a[0].add(o).readU8() : 0;
    const pose = {}; for (const x of FIELDS) pose[x.name] = f(x.off, x.type);
    send(pose); recv('go', () => {}).wait();
} });
""".replace("FIELDS", json.dumps(fields))
hold = device.create_script(HOLD); got = []
hold.on("message", lambda m, _: got.append(m.get("payload", m))); hold.load()
me.control(f"pos {x} {y}", wait=float(wait))
if len(sys.argv) > 6:
    parity.native.invoke(s, *[json.loads(v) if n else v for n, v in enumerate(sys.argv[6:8])])
for i in range(6):
    got.clear(); hold.exports_sync.hold()
    while not got: time.sleep(0.002)
    try:
        time.sleep(0.03); png = s.screenshot()
    finally:
        hold.post({"type": "go"})
    (out / f"{i}.png").write_bytes(png); (out / f"{i}.json").write_text(json.dumps(got[0]))
    print(i, *(f"{k}:{got[0][k]:.1f}" for k in ("x", "y", "a", "b", "ra", "rb")), "face", got[0]["face"])
    time.sleep(0.1)
hold.unload(); script.unload(); device.detach()
