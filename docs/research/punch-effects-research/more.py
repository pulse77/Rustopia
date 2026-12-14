from query import query
import json
for address,program in [('00781d30','libgrowtopia.so'),('14015f6ec','Growtopia.exe')]:
    print(address,json.dumps(query('/get_function_callees',dict(address=address,program=program), 'callees-'+address)))
print(json.dumps(query('/get_xrefs_to',dict(address='140199ef4',program='Growtopia.exe'),'xref-particle-ctor')))
