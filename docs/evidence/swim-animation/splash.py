"""Records every native splash (1400b7ca4) and the droplets it spawns while entering and leaving water."""
import json, sys, time
from pathlib import Path
ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / ".claude/skills/native-parity/scripts"))
import parity
me = parity.Instance(sys.argv[1]); s = me.session(); out = []
JS = """
const at = r => Process.mainModule.base.add(r);
let cur = null;
Interceptor.attach(at(0xb7ca4), {
  onEnter(a) { const R = a[0];
    cur = { v: [R.add(0x1238).readFloat(), R.add(0x123c).readFloat()], tile: [a[1].toInt32(), a[2].toInt32()],
            leaving: a[3].toInt32() & 255, force: this.context.rsp.add(0x28).readU8(), busy: R.add(0x12f0).readFloat(), drops: [] }; },
  onLeave() { send(cur); cur = null; } });
Interceptor.attach(at(0x15f718), { onEnter(a) { this.p = a[0]; }, onLeave() {
  if (!cur) return; const p = this.p, r = [];
  for (let i = 0; i < 16; i++) r.push(i * 4 === 8 ? p.add(8).readS32() : +p.add(i * 4).readFloat().toPrecision(6));
  cur.drops.push(r); } });
"""
device, rec = me.agent(s)
js = device.create_script(JS); js.on("message", lambda m, _: out.append(m.get("payload", m))); js.load()
MOVES = {"fall_in": ((1900, 250), [], 60), "jump_out": ((1900, 400), [[50, "jump", 1], [120, "jump", 0], [400, "jump", 1], [460, "jump", 0], [750, "jump", 1], [800, "jump", 0], [1100, "jump", 1], [1150, "jump", 0]], 110),
         "walk_right_through": ((1500, 770), [[50, "right", 1], [1200, "right", 0]], 90), "walk_left_in": ((2400, 770), [[50, "left", 1], [1200, "left", 0]], 90),
         "walk_left_out": ((1640, 770), [[50, "left", 1], [1200, "left", 0]], 90), "walk_right_out": ((2250, 770), [[50, "right", 1], [1200, "right", 0]], 90),
         "slow_in": ((1900, 345), [], 40)}
sys.path.insert(0, str(ROOT / "docs/evidence/swim-animation")); import scenarios
res = {}
for name, (pos, inputs, frames) in MOVES.items():
    me.control(f"pos {pos[0]} {pos[1]}", wait=0.05 if not inputs else 0.5); 
    if inputs: out.clear()
    rec.exports_sync.record(dict(hook=0x23E024, self="avatar", fields=[dict(name="y", root="avatar", off=12, type="f32")], inputs=inputs, frames=frames))
    res[name] = list(out); out.clear()
    for e in res[name]: print(name, {k: v for k, v in e.items() if k != "drops"}, len(e.get("drops", [])), *[d for d in e.get("drops", [])[:2]])
(ROOT / "docs/evidence/swim-animation/native-splash.json").write_text(json.dumps(res, indent=0))
js.unload(); rec.unload(); device.detach()
