"""Records the native face override (avatar+1b4 kind, +1b8 seconds) for face emotes and smileys.
The fixture can only address packets to the player, and OnTalkBubble is a global call, so spoken text
is passed to the native parser 1402459fc directly, on the game thread.
Usage: moods.py <instance>   Writes native-moods.json: [text, packet, kind, seconds at start, seconds shown]."""
import json, os, sys, time
from pathlib import Path
HERE = Path(__file__).resolve().parent
ROOT = Path(os.environ.get("PARITY_ROOT", HERE.parents[2]))
sys.path[:0] = [str(ROOT / ".claude/skills/native-parity/scripts"), str(HERE)]
import parity
from scenarios import call
me = parity.Instance(sys.argv[1]); device, rec = me.agent(me.session())
js = device.create_script("""
const at = r => Process.mainModule.base.add(r);
let rows = [], text = null;
const parse = new NativeFunction(at(0x2459fc), "void", ["pointer", "pointer"]), str = Memory.alloc(32);
Interceptor.attach(at(0xaada0), { onEnter(a) {
  const R = at(0x40a730).readPointer().add(0xb10).readPointer().add(0x180).readPointer().add(0x3c8);
  if (!a[0].equals(R)) return;
  if (text !== null) { str.writeByteArray(new Array(32).fill(0)); str.writeUtf8String(text); str.add(16).writeU64(text.length); str.add(24).writeU64(15); text = null; parse(R.sub(0x3c8), str); }
  rows.push([R.sub(0x3c8).add(0x1b4).readS32(), R.sub(0x3c8).add(0x1b8).readFloat(), R.add(0x1358).readS32(), at(0x40a730).readPointer().add(0x2ec).readU32()]); } });
rpc.exports = { take() { const r = rows; rows = []; return r; }, speak(t) { text = t; } };
"""); js.load()
out = []
TEXTS = ["hello", "hi :)", "=)", ":-)", ";)", "wink ;-)", ">:(", ":D", "lol", "so LOL now", ":*", ":(", ":P", ":p", ":O.O", ":O", ":o", ":~(", ":'(", ":,(", ":|", ":/", ":,", ":( :)", "lol :D", "Lol"]
for how, texts in (("OnAction", ["/love", "/lol", "/troll", ":P"]), ("OnTalkBubble", TEXTS)):
    for t in texts:
        time.sleep(0.2); js.exports_sync.take()
        if how == "OnAction":
            me.control(call("OnAction", t))
        else:
            js.exports_sync.speak(t)
        time.sleep(1.4 if t in (";)", "wink ;-)") else 3.6)
        rows = js.exports_sync.take(); on = [r for r in rows if r[1] > 0 or r[0]]
        if not on:
            print(how, t, "nothing"); out.append([t, how, 0, 0, 0]); continue
        # The timer already lost the first frame when it is first seen.
        out.append([t, how, on[0][0], round(on[0][1], 3), round((on[-1][3] - on[0][3]) / 1000, 3)])
        assert all(r[2] == r[0] for r in on[1:]), on[:3]
        print(*out[-1])
(HERE / "native-moods.json").write_text("[\n" + ",\n".join(json.dumps(r) for r in out) + "\n]\n")
js.unload(); rec.unload(); device.detach()
