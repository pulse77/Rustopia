"""Read-only, explicit-program Ghidra evidence capture."""
import json, urllib.request, urllib.parse, sys
from pathlib import Path
ROOT=Path(__file__).resolve().parent
def query(path, params, name):
    schema=json.load(urllib.request.urlopen('http://127.0.0.1:8089/mcp/schema'))
    entry=next(t for t in schema['tools'] if t['path']==path)
    assert entry['method']=='GET' and params.get('program')
    response=json.load(urllib.request.urlopen('http://127.0.0.1:8089'+path+'?'+urllib.parse.urlencode(params),timeout=75))
    (ROOT/(name+'.json')).write_text(json.dumps({'request':{'path':path,'params':params},'response':response},indent=2),encoding='utf-8')
    return response
if __name__=='__main__':
    print(json.dumps(query(sys.argv[1],json.loads(sys.argv[2]),sys.argv[3]))[:18000])
