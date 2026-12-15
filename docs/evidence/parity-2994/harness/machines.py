"""Weather machines in the native 2.994 client: callbacks, base/current, settings extras, rejoin.

Run with tools/automation/.venv/Scripts/python.exe machines.py <instance> out.json. Read-only
memory probe: World +8c base, +90 current; WorldRenderer +c0 built scene, +b8 its object.
"""
import json, struct, sys, time
from pathlib import Path
ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / ".claude/skills/native-parity/scripts"))
import parity
import frida, native

JS = """
const g = Process.enumerateModules()[0], p = a => a.readPointer();
const app = () => p(g.base.add(%s));
rpc.exports = {read() {
  const logic = p(app().add(0xb10)), world = p(logic.add(0x128)), r = p(logic.add(0x130));
  if (world.isNull() || r.isNull()) return null;
  const bg = p(r.add(0xb8)), id = r.add(0xc0).readS32(), out = {base: world.add(0x8c).readU16(), current: world.add(0x90).readU16(), scene: id, vtable: p(bg).sub(g.base).toString()};
  if (id === 28) out.color = [0x108, 0x10c, 0x110].map(o => Math.round(bg.add(o).readFloat() * 255));
  if (id === 29 || id === 41) Object.assign(out, {item: bg.add(0x108).readS32(), spin: bg.add(0x10c).readU8(), invert: bg.add(0x10e).readU8(), gravity: bg.add(0x124).readFloat()});
  return out;
}};
"""

def main(name, out):
    inst = parity.Instance(name)
    s = inst.session()
    src = native.AGENT.read_text(encoding="utf8")
    import re
    app = re.search(r"const app = \(\) => (.*)", src)[1]
    off = re.search(r"0x[0-9a-f]+", app)[0]
    dev = frida.attach(s.child.pid)
    sc = dev.create_script(JS % off); sc.load()
    rows = []
    def step(label, *cmds, wait=.5):
        if cmds: inst.control(*cmds, wait=wait)
        rows.append({"step": label, "commands": cmds, **(sc.exports_sync.read() or {"world": None})}); print(rows[-1], flush=True)
    u32 = lambda v: struct.pack("<I", v & 0xffffffff).hex()
    T = "tile 47 23 {} 0 {} {}"
    step("start", "base 0", "cur 0")
    step("night machine on", T.format(934, 64, ""), "cur 2")
    step("night machine off", T.format(934, 0, ""), "cur 0")
    step("base arctic", "base 3")
    step("machine over base", "cur 11")
    step("machine off returns to base", "cur 0")
    step("sunny over base", "cur 4")
    step("base changes under a machine", "cur 2", "base 5")
    step("off again", "cur 0")
    step("base cleared", "base 0")
    step("sunny with no base", "cur 4")
    step("clear", "cur 0")
    step("28 without machine", "cur 28")
    for bgra in (0x2040C0FF, 0xFF1080FF):
        step(f"28 color {bgra:08x}", T.format(3694, 65, "28" + u32(bgra)), "cur 28")
    step("clear", "cur 0"); step("29 without machine", "cur 29")
    for item, g, f in ((14, 300, 1), (2, -120, 2), (0, 50, 3), (65000, 0, 0)):
        step(f"29 item {item} gravity {g} flags {f}", T.format(3832, 65, "31" + u32(item) + u32(g) + f"{f:02x}"), "cur 29")
    step("34", T.format(5000, 65, "28" + u32(14)), "cur 34")
    step("41 without a guild lock", T.format(6280, 65, "31" + u32(0) + u32(50) + "01"), "cur 41")
    step("42 music", T.format(6854, 65, "28" + u32(1)), "cur 42")
    step("before rejoin", T.format(0, 0, ""), "base 3", "cur 11")
    native.invoke(s, "exit")
    for _ in range(40):
        time.sleep(.5)
        if any(r["name"] == "WorldSelectMenu" for r in native.invoke(s, "tree")["result"]): break
    native.invoke(s, "join", "TEST")
    for _ in range(40):
        time.sleep(.5)
        if s.status().get("state") == "world_loaded": break
    step("after rejoin")
    step("machine off after rejoin", "cur 0")
    step("reset", "base 0")
    Path(out).write_text(json.dumps(rows, indent=1), encoding="utf8")
    dev.detach()

main(*sys.argv[1:])
