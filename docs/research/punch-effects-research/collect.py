from query import query
import json
for address in ['140349770','1403412b8','140360c18','140342380','140342868','1403439a0','1403457d0']:
    print(address,json.dumps(query('/get_xrefs_to',dict(address=address,program='Growtopia.exe'), 'xref-'+address)))
for address in ['00966a60','00951b08']:
    query('/decompile_function',dict(address=address,program='libgrowtopia.so'), 'android-'+address)
