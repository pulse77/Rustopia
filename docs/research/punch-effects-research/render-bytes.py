from query import query
for address,length in [('14017785c',48),('14016a484',160),('14016a2f1',64)]:
    query('/read_memory',dict(address=address,length=length,program='Growtopia.exe'),'bytes-'+address)
