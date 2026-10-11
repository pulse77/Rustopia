from query import query
from pathlib import Path
r=query('/decompile_function',dict(address='14015f718',program='Growtopia.exe'),'init-windows')
Path(__file__).with_name('14015f718.c').write_text(r['decompiled'],encoding='utf-8')
print(r.get('name'))
