from query import query
from pathlib import Path
for address in ['1400b66f4']:
    r=query('/decompile_function',dict(address=address,program='Growtopia.exe'),'decompile-'+address)
    if 'decompiled' in r: Path(__file__).with_name(address+'.c').write_text(r['decompiled'],encoding='utf-8')
