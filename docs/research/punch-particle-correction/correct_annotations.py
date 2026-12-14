"""Correct verified Windows annotations via the currently discovered bridge schema."""
from pathlib import Path
import json
import urllib.request
import urllib.parse

ROOT = Path(__file__).resolve().parent
BASE = 'http://127.0.0.1:8089'
PROGRAM = '/WindowsGame/gameFiles/Growtopia v2-994/Growtopia.exe'
schema = json.load(urllib.request.urlopen(BASE + '/mcp/schema'))
assert next(t for t in schema['tools'] if t['path'] == '/get_comment')['method'] == 'GET'
assert next(t for t in schema['tools'] if t['path'] == '/set_comment')['method'] == 'POST'
findings = {
    '140163b38': '2026-10-11 CORRECTION: Windows type1 maps through byte table140169d38[0]=0 to normalized case0 at140167f1a (not decompiler case1/type2). Remaining life+28-=dt, rotation+1c+=360*dt with one wrap, frame+34=8-trunc(remaining*16), clear type+8 when remaining<=0. Scale+20 unchanged; +24 untouched. Initial frame0 progresses1..8. See docs/research/punch-particle-correction/lifecycle-audit.md.',
    '140169e74': '2026-10-11 CORRECTION: type1 render14017785c[0]->14016a484 loads source column from particle+34 at14016a51a (dynamic0..8), source row0. Fixed cell(0,0) interpretation was incorrect. Constant scales+20, white tint, angle+1c, center alignment1; wrapper1402a70d8 camera projection. See docs/research/punch-particle-correction/README.md.',
}
for address, correction in findings.items():
    url = BASE + '/get_comment?' + urllib.parse.urlencode(dict(address=address, program=PROGRAM))
    old = json.load(urllib.request.urlopen(url))
    prior = old.get('repeatable', '')
    if not isinstance(prior, str):
        prior = ''
    prior = prior.replace('32px atlas cell(0,0)', '32px atlas cell(frame+0x34,0) [corrected dynamic column]')
    body = dict(address=address, comment=(prior + '\n' + correction).strip(), type='repeatable')
    request = urllib.request.Request(BASE + '/set_comment?' + urllib.parse.urlencode(dict(program=PROGRAM)), data=json.dumps(body).encode(), headers={'Content-Type': 'application/json'}, method='POST')
    result = json.load(urllib.request.urlopen(request))
    (ROOT / ('corrected-comment-' + address + '.json')).write_text(json.dumps(dict(program=PROGRAM, before=old, request=body, response=result), indent=2), encoding='utf-8')
    print(address, result.get('status'), result.get('message'))
