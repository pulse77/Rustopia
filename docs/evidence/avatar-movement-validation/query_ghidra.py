"""Retain read-only calls to the schema-advertised live Ghidra bridge."""
import json
from pathlib import Path
import sys
import urllib.parse
import urllib.request

ROOT=Path(__file__).resolve().parent
def query(path,params):
    schema=json.loads((ROOT/'bridge-schema.json').read_text(encoding='utf-8-sig'))
    entry=next(t for t in schema['tools'] if t['path']==path)
    assert entry['method']=='GET'
    assert path in {'/get_current_program_info','/decompile_function','/get_xrefs_to','/list_strings','/search_functions','/disassemble_function','/read_memory'}
    assert params.get('program')
    url='http://127.0.0.1:8089'+path+'?'+urllib.parse.urlencode(params)
    with urllib.request.urlopen(url,timeout=75) as response:
        return json.loads(response.read())

if __name__=='__main__':
    name=sys.argv[1]
    params=json.loads(sys.argv[3])
    result=query(sys.argv[2],params)
    (ROOT/(name+'.json')).write_text(json.dumps({'request':{'path':sys.argv[2],'params':params},'response':result},indent=2),encoding='utf-8')
    print(json.dumps(result)[:14000])
