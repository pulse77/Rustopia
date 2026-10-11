from query import query
from pathlib import Path
for address in ['140163b38','140169e74','14015f710']:
    r=query('/decompile_function',dict(address=address,program='Growtopia.exe'),'decompile-'+address)
    if 'decompiled' in r: Path(__file__).with_name(address+'.c').write_text(r['decompiled'],encoding='utf-8')
    print(address,r.get('name'),list(r))
