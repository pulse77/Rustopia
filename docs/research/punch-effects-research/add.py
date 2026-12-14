from query import query
from pathlib import Path
r=query('/decompile_function',dict(address='14019a410',program='Growtopia.exe'),'add-windows')
Path(__file__).with_name('14019a410.c').write_text(r['decompiled'],encoding='utf-8')
r=query('/get_function_callees',dict(address='14019a410',program='Growtopia.exe'),'add-callees')
print(r)
