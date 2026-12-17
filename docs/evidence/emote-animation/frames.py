"""Screenshots of native emotes, each with the pose and live particles the native client held at that moment.
Usage: frames.py <instance> <out dir> [name...]
The game thread waits while the picture is taken, so these are layout evidence, never timing evidence."""
import json, os, sys, time
from pathlib import Path
HERE = Path(__file__).resolve().parent
ROOT = Path(os.environ.get("PARITY_ROOT", HERE.parents[2]))
sys.path[:0] = [str(ROOT / ".claude/skills/native-parity/scripts"), str(HERE)]
import parity, record
from packets import wear
from scenarios import action
JS = """
const FIELDS = %s, at = r => Process.mainModule.base.add(r);
const me = () => at(0x40a730).readPointer().add(0xb10).readPointer().add(0x180).readPointer();
const seen = new Map(); let after = null;
Interceptor.attach(at(0x15f718), { onEnter(a) { seen.set(a[0].toString(), a[0]); } });
Interceptor.attach(at(0x24fde8), { onEnter() { act = at(0x40a730).readPointer().add(0x2ec).readU32(); } });
let act = 0;
rpc.exports = { after(ms) { after = ms; act = 0; } };
Interceptor.attach(at(0x23e024), { onEnter(a) {
  const tick = at(0x40a730).readPointer().add(0x2ec).readU32();
  if (after === null || !act || !a[0].equals(me()) || tick - act < after) return;
  after = null; const R = a[0].add(0x3c8), pose = { tick };
  for (const n in FIELDS) pose[n] = R.add(FIELDS[n][0])['read' + FIELDS[n][1]]();
  pose.x = a[0].add(8).readFloat(); pose.y = a[0].add(12).readFloat();
  pose.particles = [...seen.values()].filter(p => [4, 5, 6, 7, 8, 11, 20, 57].includes(p.add(8).readS32()) && !(p.add(8).readS32() === 20 && p.add(52).readS32() > 0))
    .map(p => [p.add(8).readS32(), ...[12, 16, 28, 32, 36, 40].map(o => p.add(o).readFloat())]);
  send(pose); recv('go', () => {}).wait(); } });
""" % json.dumps(record.FIELDS)
# name: (packet text, milliseconds after it)
SHOTS = {"dance1": ("/dance", 300), "dance2": ("/dance", 1500), "dab": ("/dab", 1500), "sleep": ("/sleep", 2600), "wave": ("/wave", 700),
         "yes": ("/yes", 1100), "no": ("/no", 1100), "cheer1": ("/cheer", 250), "cheer2": ("/cheer", 480), "shower": ("/shower", 1500),
         "fp": ("/fp", 450), "fp2": ("/fp", 1900), "omg": ("/omg", 1000), "idk": ("/idk", 900), "rolleyes": ("/rolleyes", 600), "furious": ("/furious", 900),
         "fold": ("/fold", 2000), "love": ("/love", 1000), "lol": ("/lol", 300), "troll": ("/troll", 300), "tongue": (":P", 300),
         "left_yes": ("/yes", 1100), "left_no": ("/no", 1100), "left_fp": ("/fp", 450), "left_fold": ("/fold", 2000), "left_idk": ("/idk", 900), "left_rolleyes": ("/rolleyes", 600)}


def main():
    me = parity.Instance(sys.argv[1]); s = me.session(); out = Path(sys.argv[2]); out.mkdir(parents=True, exist_ok=True)
    device, agent = me.agent(s); got = []
    js = device.create_script(JS)
    js.on("message", lambda m, _: got.append(m.get("payload", m))); js.load()
    me.control(wear(**json.loads(os.environ.get("WEAR", "{}"))), "pos 1600 770", wait=0.6)
    if os.environ.get("ZOOM"):
        parity.native.invoke(s, "zoom", json.loads(os.environ["ZOOM"]))
    try:
        for name in sys.argv[3:] or SHOTS:
            text, ms = SHOTS[name]
            png = None
            while png is None:
                me.control("pos 1600 770", wait=0.3); got.clear()
                if name.startswith("left_"):
                    agent.exports_sync.record(dict(hook=0x23E024, self="avatar", fields=[dict(name="y", root="avatar", off=12, type="f32")],
                                                   inputs=[[50, "left", 1], [150, "left", 0]], frames=30))
                js.exports_sync.after(ms); me.control(action(text))
                while not got:
                    time.sleep(0.002)
                try:
                    time.sleep(0.03); png = s.screenshot()
                except TimeoutError:  # the held game presented no new frame
                    time.sleep(0.5)
                finally:
                    js.post({"type": "go"})
            (out / f"{name}.png").write_bytes(png); (out / f"{name}.json").write_text(json.dumps(got[0]))
            p = got[0]; print(name, "state", p["state"], "face", p["face"], "mood", p["mood"], "particles", len(p["particles"]), flush=True)
            time.sleep(0.2); me.control(action("/wave")); time.sleep(2.2 if text.startswith("/") else 3.2)
    finally:
        js.post({"type": "go"}); js.unload(); agent.unload(); device.detach()


if __name__ == "__main__":
    main()
