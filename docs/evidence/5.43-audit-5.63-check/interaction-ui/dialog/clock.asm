   14073e099:lea    rdx,[rip+0xf2b3e0]        # 0x141669480
   14073e0a0:mov    rcx,QWORD PTR [rbp-0x70]
   14073e0a4:call   0x140546ef0
   14073e0a9:test   al,al
   14073e0ab:je     0x14073e210
   14073e0b1:mov    rax,QWORD PTR [rbp-0x70]
   14073e0b5:sub    r13,rax
   14073e0b8:sar    r13,0x5
   14073e0bc:cmp    r13,0x4
   14073e0c0:jae    0x14073e0d3
   14073e0c2:lea    rcx,[rip+0xf2b3c7]        # 0x141669490
   14073e0c9:call   0x140c39b70
   14073e0ce:jmp    0x140741893
   14073e0d3:cmp    r13,0x5
   14073e0d7:jb     0x14073e0f8
   14073e0d9:lea    rdx,[rax+0x80]
   14073e0e0:lea    rcx,[rbp+0x2bb0]
   14073e0e7:call   0x140045e70
   14073e0ec:nop
   14073e0ed:mov    r13d,DWORD PTR [rbp-0x74]
   14073e0f1:bts    r13d,0x18
   14073e0f6:jmp    0x14073e114
   14073e0f8:lea    rdx,[rip+0xde315a]        # 0x141521259
   14073e0ff:lea    rcx,[rbp+0x2b50]
   14073e106:call   0x140071360
   14073e10b:mov    r13d,DWORD PTR [rbp-0x74]
   14073e10f:bts    r13d,0x19
   14073e114:mov    DWORD PTR [rbp-0x74],r13d
   14073e118:mov    rdx,rax
   14073e11b:lea    rcx,[rbp+0x1890]
   14073e122:call   0x140655640
   14073e127:nop
   14073e128:bt     r13d,0x19
   14073e12d:jae    0x14073e145
   14073e12f:btr    r13d,0x19
   14073e134:mov    DWORD PTR [rbp-0x74],r13d
   14073e138:lea    rcx,[rbp+0x2b50]
   14073e13f:call   0x140066150
   14073e144:nop
   14073e145:bt     r13d,0x18
   14073e14a:jae    0x14073e161
   14073e14c:btr    r13d,0x18
   14073e151:mov    DWORD PTR [rbp-0x74],r13d
   14073e155:lea    rcx,[rbp+0x2bb0]
   14073e15c:call   0x140066150
   14073e161:mov    r13,QWORD PTR [rbp-0x70]
   14073e165:lea    rcx,[r13+0x60]
   14073e169:call   0x14074cd20
   14073e16e:mov    BYTE PTR [rbp-0x80],al
   14073e171:lea    rcx,[r13+0x40]
   14073e175:call   0x14074cd60
   14073e17a:mov    DWORD PTR [rbp-0x58],eax
   14073e17d:lea    r8,[r13+0x20]
   14073e181:lea    rdx,[rbp+0x12b8]
   14073e188:lea    rcx,[rbp+0x2bf0]
   14073e18f:call   0x14058a870
   14073e194:nop
   14073e195:lea    r8,[rip+0xeb8e08]        # 0x1415f6fa4
   14073e19c:mov    rdx,rax
   14073e19f:lea    rcx,[rbp+0xe78]
   14073e1a6:call   0x1403a3b90
   14073e1ab:mov    rcx,QWORD PTR [rbp-0x48]
   14073e1af:mov    QWORD PTR [rbp+0x1e8],rcx
   14073e1b6:lea    rcx,[rbp+0x1890]
   14073e1bd:mov    QWORD PTR [rsp+0x38],rcx
   14073e1c2:lea    rcx,[rbp+0x28]
   14073e1c6:mov    QWORD PTR [rsp+0x30],rcx
   14073e1cb:movzx  ecx,BYTE PTR [rbp-0x80]
   14073e1cf:mov    BYTE PTR [rsp+0x28],cl
   14073e1d3:mov    ecx,DWORD PTR [rbp-0x58]
   14073e1d6:mov    DWORD PTR [rsp+0x20],ecx
   14073e1da:mov    r9,rax
   14073e1dd:lea    r8,[rbp+0x1e8]
   14073e1e4:lea    rdx,[rbp-0x38]
   14073e1e8:mov    rcx,QWORD PTR [rbp-0x40]
   14073e1ec:call   0x140734d90
   14073e1f1:nop
   14073e1f2:lea    rcx,[rbp+0x2bf0]
   14073e1f9:call   0x140066150
   14073e1fe:nop
   14073e1ff:lea    rcx,[rbp+0x1890]
   14073e206:call   0x140066150
   14073e20b:jmp    0x140741893
