from query import query
from pathlib import Path
r=query('/decompile_function',dict(address='140169e74',program='Growtopia.exe',timeout=60),'decompile-render')
if 'decompiled' in r: Path(__file__).with_name('140169e74.c').write_text(r['decompiled'],encoding='utf-8')
print(r.get('name'),r.get('error'))
