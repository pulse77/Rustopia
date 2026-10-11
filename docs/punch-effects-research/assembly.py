from query import query
from pathlib import Path
r=query('/disassemble_function',dict(address='140169e74',program='Growtopia.exe'),'render-assembly')
Path(__file__).with_name('render-assembly.txt').write_text('\n'.join(i['address']+' '+i['instruction'] for i in r['instructions']),encoding='utf-8')
print('\n'.join(i['address']+' '+i['instruction'] for i in r['instructions'][:100]))
