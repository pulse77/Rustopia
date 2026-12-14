from query import query
from pathlib import Path
r=query('/decompile_function',dict(address='00ad33a8',program='libgrowtopia.so'),'android-punch')
Path(__file__).with_name('00ad33a8.c').write_text(r['decompiled'],encoding='utf-8')
text=r['decompiled'].splitlines()
for i,line in enumerate(text):
    if 'ParticleSystem::Add' in line: print('\n'.join(text[max(0,i-6):i+5]))
