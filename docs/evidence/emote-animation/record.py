"""Records native emotes: pose fields before and after every avatar update (1400aada0), every C
rand() value the update consumed, the particles it added and the sounds it started.
Usage: record.py <instance> [scenario...]   (run with the automation venv; output: traces/<name>.json)

Emotes arrive as the same OnAction / OnTalkBubble packets a server sends, at scripted times inside
the recording, so the start of each emote is part of the trace."""
import importlib, json, sys, threading, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
import os
ROOT = Path(os.environ.get("PARITY_ROOT", HERE.parents[2]))
sys.path[:0] = [str(ROOT / ".claude/skills/native-parity/scripts"), str(HERE)]
import parity, scenarios

# R = avatar + 0x3c8, the first argument of the update.
FIELDS = dict(state=(0x1294, "U8"), face=(0x12D0, "U8"), phase=(0x12D1, "U8"), sub=(0x12D2, "U8"), step=(0x12A8, "U8"),
              timer=(0x129C, "Float"), aux=(0x12D8, "Float"), a=(0x12B4, "Float"), ta=(0x12B8, "Float"), b=(0x12BC, "Float"),
              tb=(0x12C0, "Float"), ra=(0x12C4, "Float"), rb=(0x12C8, "Float"), fx=(0x12AC, "Float"), fy=(0x12B0, "Float"),
              ox=(0x1250, "Float"), oy=(0x1254, "Float"), blink=(0x1324, "Float"), mood=(0x1358, "S32"), left=(0x1265, "U8"),
              grounded=(0x125F, "U8"), wet=(0x1261, "U8"), cadence=(0x135C, "Float"), vx=(0x1238, "Float"), vy=(0x123C, "Float"),
              pdt=(0x1314, "Float"), cx=(0x133C, "Float"), cy=(0x1340, "Float"), emit=(0x12D4, "Float"), side=(0x12EC, "U8"), x=(0x1230, "Float"), y=(0x1234, "Float"))
JS = """
const FIELDS = %s;
const at = r => Process.mainModule.base.add(r);
const app = () => at(0x40a730).readPointer();
const me = () => app().add(0xb10).readPointer().add(0x180).readPointer().add(0x3c8);
const exact = v => +v.toPrecision(9);
function sample(R) { const o = []; for (const [off, t] of FIELDS) { const v = R.add(off)['read' + t](); o.push(t === 'Float' ? exact(v) : v); } return o; }
let on = false, rows = [], cur = null, between = [], thread = 0, moodTimer = 0;
const log = e => { if (cur) cur.push(e); else if (Process.getCurrentThreadId() === thread) between.push(e); };
Interceptor.attach(at(0x2d3d58), { onEnter() { this.c = this.returnAddress.sub(at(0)).toInt32(); }, onLeave(r) {
  if (!on || Process.getCurrentThreadId() !== thread) return;
  if (cur) cur.push(['rand', r.toInt32(), this.c.toString(16)]); else if (acting) between.push(['rand', r.toInt32(), this.c.toString(16)]); } });
let acting = false, text = null;
const parse = new NativeFunction(at(0x2459fc), 'void', ['pointer', 'pointer']), str = Memory.alloc(32);
Interceptor.attach(at(0x24fde8), { onEnter() { acting = true; if (on) between.push(['action']); }, onLeave() { acting = false; } });
Interceptor.attach(at(0x15f718), { onEnter(a) { this.p = a[0]; }, onLeave() {
  if (!on || !(cur || acting)) return; const p = this.p, v = ['particle', p.add(8).readS32()];
  for (const o of [12, 16, 20, 24, 28, 32, 36, 40]) v.push(exact(p.add(o).readFloat())); v.push(p.add(52).readS32()); (cur || between).push(v); } });
Interceptor.attach(at(0xaada0), { onEnter(a) {
    this.mine = on && a[0].equals(me()); if (!this.mine) return;
    thread = Process.getCurrentThreadId(); if (text !== null) { str.writeByteArray(new Array(32).fill(0)); str.writeUtf8String(text); str.add(16).writeU64(text.length); str.add(24).writeU64(15);
      text = null; acting = true; between.push(['action']); parse(a[0].sub(0x3c8), str); acting = false; }
    cur = []; this.before = sample(a[0]); this.R = a[0]; },
  onLeave() { if (!this.mine) return;
    rows.push({ tick: app().add(0x2f4).readU32(), app: app().add(0x2ec).readU32(), mood: exact(this.R.sub(0x3c8).add(0x1b8).readFloat()), between, before: this.before, after: sample(this.R), events: cur });
    cur = null; between = []; } });
rpc.exports = { speak(t) { text = t; }, begin() { rows = []; between = []; on = true; }, count() { return rows.length; }, end() { on = false; return rows; } };
"""


def run(name, me, driver, js, out):
    c = scenarios.SCENARIOS[name]
    me.control(*c.get("before", []), f"pos {c['pos'][0]} {c['pos'][1]}", wait=c.get("settle", 0.6))
    failure = []

    def drive():
        try:
            driver.exports_sync.record(dict(hook=0x23E024, self="avatar", fields=[dict(name="y", root="avatar", off=12, type="f32")],
                                            inputs=c.get("inputs", []), frames=c["frames"]))
        except Exception as e:
            failure.append(e)
    thread = threading.Thread(target=drive)
    js.exports_sync.begin(); thread.start(); start = time.monotonic()
    for at, line in c["events"]:
        time.sleep(max(0, at / 1000 - (time.monotonic() - start)))
        if line.startswith("say "):
            js.exports_sync.speak(line[4:])  # OnTalkBubble's parser; see moods.py
        else:
            me.control(line)
    thread.join()
    rows = js.exports_sync.end()
    me.control(*c.get("after", ["pos 1600 770"]), wait=0.2)
    if failure:
        raise failure[0]
    keys = list(FIELDS); state = keys.index("state")
    print(name, len(rows), "updates; states", sorted({r["after"][state] for r in rows}), "particles",
          sum(e[0] == "particle" for r in rows for e in r["events"] + r["between"]))
    (out / f"{name}.json").write_text(json.dumps(dict(name=name, columns=keys, rows=rows)))


def main():
    me = parity.Instance(sys.argv[1]); out = me.dir / "traces/emotes"; out.mkdir(parents=True, exist_ok=True)
    device, driver = me.agent(me.session())
    js = device.create_script(JS % json.dumps(list(FIELDS.values())))
    js.on("message", lambda m, _: m["type"] == "error" and print("AGENT", m)); js.load()
    try:
        me.control(*scenarios.SETUP, wait=0.5)
        for name in sys.argv[2:] or scenarios.SCENARIOS:
            run(name, me, driver, js, out)
    finally:
        js.unload(); driver.unload(); device.detach()


if __name__ == "__main__":
    main()
