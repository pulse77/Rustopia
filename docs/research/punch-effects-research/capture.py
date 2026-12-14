from query import query
from pathlib import Path
for address,program in [('00951b24','libgrowtopia.so'),('00ac3684','libgrowtopia.so'),('140199ef4','Growtopia.exe')]:
    r=query('/decompile_function',dict(address=address,program=program),'decompile-'+address)
    Path(__file__).with_name(address+'.c').write_text(r['decompiled'],encoding='utf-8')
