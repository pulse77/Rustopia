"""Bounded graphics trace for the supplied patched 2.994 reference only."""
from pathlib import Path
import hashlib, json, sys, threading, datetime
import frida
from PIL import Image

root = Path(__file__).resolve().parents[4]
exe = root/'patched/Growtopia-v2.994-debuggable/Growtopia.debuggable.exe'
assert hashlib.sha256(exe.read_bytes()).hexdigest() == 'fa718d125327c089f17bc07970d10e6dc807d178b34aeca916359fb3720e1a73'
pid = int(sys.argv[1])
out = root/'title-client/validation'/sys.argv[2]
assert out.resolve().is_relative_to((root/'title-client/validation').resolve())
out.mkdir()
done = threading.Event()
def receive(msg, data):
    with (out/'trace.jsonl').open('a') as f:
        print(json.dumps(msg), file=f)
    if data:
        w,h = msg['payload']['size']
        Image.frombytes('RGBA',(w,h),data).transpose(Image.Transpose.FLIP_TOP_BOTTOM).convert('RGB').save(out/'native.png')
    if msg['type']=='error' or msg.get('payload',{}).get('end'):
        done.set()
session = frida.attach(pid)
try:
    code = Path(__file__).with_name('animation.js' if 'animation' in sys.argv[2] else 'trace.js').read_text().replace('EXPECTED_PATH',json.dumps(str(exe)))
    script = session.create_script(code)
    script.on('message',receive)
    script.load()
    done.wait(120 if 'animation' in sys.argv[2] else 4)
    script.unload()
finally:
    session.detach()
print(out,datetime.datetime.now(datetime.timezone.utc))
