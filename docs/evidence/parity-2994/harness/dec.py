from pathlib import Path
import urllib.request,urllib.parse,json,sys
P="/WindowsGame/Growtopia v2-994/Growtopia.exe"
for a in sys.argv[1:]:
    s=urllib.request.urlopen('http://127.0.0.1:8089/decompile_function?'+urllib.parse.urlencode({'address':a,'program':P}),timeout=120).read().decode()
    try: j=json.loads(s); s=j if isinstance(j,str) else (j.get('decompiled') or j.get('code') or j.get('result') or s)
    except ValueError: pass
    open(Path(__file__).resolve().parents[1] / f'{a}.c','w',encoding='utf-8').write(s); print('==',a); print(s[:2500])
