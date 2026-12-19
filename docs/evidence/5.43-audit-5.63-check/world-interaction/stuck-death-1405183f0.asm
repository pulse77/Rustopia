; 5.63 runtime dump Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin (file offset = RVA, image base 0x140000000)
; objdump -D -b binary -m i386:x86-64 -M intel --adjust-vma=0x140000000 --start-address=0x1405183f0 --stop-address=0x1405184d0
; ProcessTileWeAreDirectlyOver counterpart: centre-tile stuck death -> OnTouchedDeadly 1405134f0. 5.43: NetAvatar.c:14114-14125
1405183f0: xor    eax,esp
1405183f2: mov    QWORD PTR [rbp+0x240],rax
1405183f9: mov    rsi,rcx
1405183fc: xor    r12d,r12d
1405183ff: mov    r14d,r12d
140518402: mov    DWORD PTR [rbp-0x40],r12d
140518406: lea    rdx,[rsp+0x50]
14051840b: call   0x140532570
140518410: call   0x1406c2f70
140518415: movss  xmm1,DWORD PTR [rsp+0x58]
14051841b: subss  xmm1,DWORD PTR [rsp+0x50]
140518421: movss  xmm7,DWORD PTR [rip+0x10126d3]        # 0x14152aafc
   140518428:	01 
140518429: mulss  xmm1,xmm7
14051842d: addss  xmm1,DWORD PTR [rsp+0x50]
140518433: movss  DWORD PTR [rsp+0x44],xmm1
140518439: movss  xmm1,DWORD PTR [rsp+0x5c]
14051843f: subss  xmm1,DWORD PTR [rsp+0x54]
140518445: mulss  xmm1,xmm7
140518449: addss  xmm1,DWORD PTR [rsp+0x54]
14051844f: movss  DWORD PTR [rsp+0x48],xmm1
140518455: lea    rdx,[rsp+0x44]
14051845a: mov    rcx,rax
14051845d: call   0x1406c2ec0
140518462: mov    rdi,rax
140518465: test   rax,rax
140518468: je     0x14051b5ad
14051846e: test   BYTE PTR [rsi+0x190],0x1
140518475: jne    0x1405184be
140518477: call   0x14054de20
14051847c: mov    r9b,0x1
14051847f: mov    r8,QWORD PTR [rax+0x110]
140518486: mov    edx,DWORD PTR [rsi+0x144]
14051848c: mov    rcx,rdi
14051848f: call   0x140699970
140518494: test   al,al
140518496: je     0x1405184be
140518498: lea    rdx,[rbp-0x40]
14051849c: mov    rcx,rsi
14051849f: call   0x140532570
1405184a4: mov    rdx,rax
1405184a7: mov    rcx,rdi
1405184aa: call   0x140694db0
1405184af: test   al,al
1405184b1: je     0x1405184be
1405184b3: mov    rdx,rdi
1405184b6: mov    rcx,rsi
1405184b9: call   0x1405134f0
1405184be: movzx  eax,WORD PTR [rsi+0x2dc]
1405184c5: mov    r13d,0x139e
1405184cb: movss  xmm6,DWORD PTR [rip+0x1012619]        # 0x14152aaec
   1405184d2:	 
; [0x14152aafc] = float 0.5 (centre factor)
