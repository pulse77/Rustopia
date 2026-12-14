import json, urllib.request, urllib.parse
from pathlib import Path
from query import query
ROOT=Path(__file__).resolve().parent
schema=json.load(urllib.request.urlopen('http://127.0.0.1:8089/mcp/schema'))
assert next(t for t in schema['tools'] if t['path']=='/set_comment')['method']=='POST'
findings={
 '1400bfb88':'2026-10-11 verified ordinary build particle path: UpdateBuild(state 5). Emits old-style type 1 at target +/-16 px independently X/Y, scale 1, every 0.05 s; accumulator capped 0.2 s; build state clears after >0.5 s. Suppression byte this+0x1266. Corroborated Android AvatarRenderData::UpdateBuild 00ac3684. See docs/research/punch-effects-research/README.md.',
 '1400b7360':'2026-10-11 verified tile-damage feedback: called by actor wrapper1402457e8 from GameLogic type8 dispatch after map update. Ordinary branch emits type1 tile center(tx*32+16,ty*32+16), scale2; equipment and action0x23 branches differ. Suppression this+0x1266. See docs/research/punch-effects-research/README.md.',
 '1400b66f4':'2026-10-11 verified tile-destruction feedback: wrapper1402457d4 called by type3 action0 dispatch BEFORE world mutation. Ordinary old nonempty tile emits type1 at tile center, scale2. Action0x23 additionally emits32 type0x18 fragments. Equipment overrides differ. See docs/research/punch-effects-research/README.md.',
 '140169e74':'2026-10-11 verified ordinary particle render case1 via jump table14017785c->14016a484: 32px atlas cell(0,0), white, scales=this+0x20, rotation=this+0x1c, center alignment1. Stored function body omits switch ranges; full decompilation times out. Focused160-byte disassembly at14016a484 retained. See docs/research/punch-effects-research/README.md.'
}
for address,comment in findings.items():
    old=query('/get_comment',dict(address=address,program='Growtopia.exe'),'comment-before-'+address)
    prior=old.get('repeatable','')
    if not isinstance(prior,str): prior=''
    body=dict(address=address,comment=(prior+'\n'+comment).strip(),type='repeatable')
    request=urllib.request.Request('http://127.0.0.1:8089/set_comment?program=Growtopia.exe',data=json.dumps(body).encode(),headers={'Content-Type':'application/json'},method='POST')
    result=json.load(urllib.request.urlopen(request))
    (ROOT/('comment-write-'+address+'.json')).write_text(json.dumps(dict(request=body,response=result),indent=2))
    print(address,result)
