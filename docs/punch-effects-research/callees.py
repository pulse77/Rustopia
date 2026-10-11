from query import query
import json
for address,program in [('00966a60','libgrowtopia.so'),('00ac3684','libgrowtopia.so'),('140199ef4','Growtopia.exe')]:
    print(address,json.dumps(query('/get_function_callees',dict(address=address,program=program), 'callees-'+address)))
