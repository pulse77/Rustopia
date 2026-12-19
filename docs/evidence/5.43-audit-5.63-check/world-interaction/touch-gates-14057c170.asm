; 5.63 runtime dump Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin (file offset = RVA, image base 0x140000000)
; objdump -D -b binary -m i386:x86-64 -M intel --adjust-vma=0x140000000 --start-address=0x14057c170 --stop-address=0x14057c8a0
; LevelTouchComponent::HandleTouchAtWorldCoordinates gates (first part). 5.43: LevelTouchComponent.c:163-430
14057c170: mov    QWORD PTR [rsp+0x18],rbx
14057c175: push   rbp
14057c176: push   rsi
14057c177: push   rdi
14057c178: push   r12
14057c17a: push   r13
14057c17c: push   r14
14057c17e: push   r15
14057c180: lea    rbp,[rsp-0x27]
14057c185: sub    rsp,0xd0
14057c18c: movaps XMMWORD PTR [rsp+0xc0],xmm6
   14057c193:	00 
14057c194: mov    rax,QWORD PTR [rip+0x14efae5]        # 0x141a6bc80
14057c19b: xor    rax,rsp
14057c19e: mov    QWORD PTR [rbp+0xf],rax
14057c1a2: movzx  ebx,r8b
14057c1a6: mov    BYTE PTR [rbp-0x69],bl
14057c1a9: mov    r12,rdx
14057c1ac: mov    QWORD PTR [rbp-0x39],rdx
14057c1b0: mov    r13,rcx
14057c1b3: call   0x14054de20
14057c1b8: mov    rcx,rax
14057c1bb: call   0x14054e180
14057c1c0: test   rax,rax
14057c1c3: je     0x14057d55a
14057c1c9: call   0x14054de20
14057c1ce: mov    rcx,rax
14057c1d1: call   0x14054e180
14057c1d6: mov    ecx,DWORD PTR [rax+0x36e4]
14057c1dc: shr    ecx,0x1f
14057c1df: test   cl,cl
14057c1e1: je     0x14057d55a
14057c1e7: call   0x14054de20
14057c1ec: mov    rcx,rax
14057c1ef: call   0x14054d1a0
14057c1f4: test   al,al
14057c1f6: jne    0x14057d55a
14057c1fc: call   0x14054de20
14057c201: mov    rcx,rax
14057c204: call   0x14054e180
14057c209: mov    dl,0x1
14057c20b: mov    rcx,rax
14057c20e: call   0x14050a300
14057c213: mov    ecx,0x10a4
14057c218: cmp    WORD PTR [rax+0x8],cx
14057c21c: je     0x14057d55a
14057c222: mov    BYTE PTR [rip+0x159895f],0x0        # 0x141b14b88
14057c229: cmp    BYTE PTR [r13+0xd4],0x0
   14057c230:	00 
14057c231: jne    0x14057d55a
14057c237: call   0x14054de20
14057c23c: mov    rcx,rax
14057c23f: call   0x14054e180
14057c244: lea    rcx,[rax+0x368]
14057c24b: call   0x1403b8290
14057c250: test   al,al
14057c252: je     0x14057d55a
14057c258: call   0x14054de20
14057c25d: mov    rcx,rax
14057c260: call   0x14054e180
14057c265: cmp    DWORD PTR [rax+0x140],0x0
14057c26c: jne    0x14057d5f9
14057c272: call   0x14054de20
14057c277: mov    rcx,rax
14057c27a: call   0x14054e180
14057c27f: test   DWORD PTR [rax+0x190],0x800
   14057c286:	08 00 00 
14057c289: jne    0x14057d5f9
14057c28f: call   0x14054de20
14057c294: mov    r14d,DWORD PTR [rax+0x2c8]
14057c29b: call   0x140661970
14057c2a0: mov    edx,r14d
14057c2a3: mov    rcx,rax
14057c2a6: call   0x140095940
14057c2ab: mov    rsi,rax
14057c2ae: mov    QWORD PTR [rbp-0x61],rax
14057c2b2: mov    r15d,DWORD PTR [rax+0x4]
14057c2b6: mov    DWORD PTR [rbp-0x45],r15d
14057c2ba: test   r15d,r15d
14057c2bd: jne    0x14057c2c4
14057c2bf: call   0x14054de20
14057c2c4: call   0x14054de20
14057c2c9: mov    rcx,rax
14057c2cc: call   0x14054e390
14057c2d1: mov    rdx,r12
14057c2d4: mov    rcx,rax
14057c2d7: call   0x1406c2ec0
14057c2dc: mov    rdi,rax
14057c2df: mov    eax,DWORD PTR [rsi+0x4]
14057c2e2: cmp    eax,0x25
14057c2e5: je     0x14057c2f7
14057c2e7: cmp    eax,0x40
14057c2ea: je     0x14057c2f7
14057c2ec: cmp    eax,0x81
14057c2f1: jne    0x14057c37e
14057c2f7: test   rdi,rdi
14057c2fa: je     0x14057d55a
14057c300: mov    rcx,rdi
14057c303: call   0x140696020
14057c308: mov    ecx,0x76e
14057c30d: cmp    ax,cx
14057c310: je     0x14057c37e
14057c312: mov    rcx,rdi
14057c315: call   0x140696020
14057c31a: mov    ecx,0xb82
14057c31f: cmp    ax,cx
14057c322: je     0x14057c37e
14057c324: mov    rcx,rdi
14057c327: call   0x140696020
14057c32c: mov    ecx,0x101c
14057c331: cmp    ax,cx
14057c334: je     0x14057c37e
14057c336: mov    rcx,rdi
14057c339: call   0x140696020
14057c33e: mov    ecx,0x1652
14057c343: cmp    ax,cx
14057c346: je     0x14057c37e
14057c348: mov    rcx,rdi
14057c34b: call   0x140696020
14057c350: mov    ecx,0x10a8
14057c355: cmp    ax,cx
14057c358: je     0x14057c37e
14057c35a: mov    rcx,rdi
14057c35d: call   0x140694ed0
14057c362: cmp    DWORD PTR [rax+0x4],0x62
14057c366: je     0x14057c37e
14057c368: mov    rcx,rdi
14057c36b: call   0x140696020
14057c370: mov    ecx,0x11e6
14057c375: cmp    ax,cx
14057c378: jne    0x14057d55a
14057c37e: test   rdi,rdi
14057c381: je     0x14057d55a
14057c387: test   r15d,r15d
14057c38a: je     0x14057c39d
14057c38c: movzx  eax,WORD PTR [rdi+0x56]
14057c390: cmp    DWORD PTR [r13+0xb8],eax
14057c397: je     0x14057d55a
14057c39d: movzx  eax,WORD PTR [rdi+0x56]
14057c3a1: mov    DWORD PTR [r13+0xb8],eax
14057c3a8: call   0x14054de20
14057c3ad: mov    rcx,rax
14057c3b0: call   0x14054e180
14057c3b5: mov    rdx,r12
14057c3b8: mov    rcx,rax
14057c3bb: call   0x140527eb0
14057c3c0: test   al,al
14057c3c2: jne    0x14057d55a
14057c3c8: test   bl,bl
14057c3ca: je     0x14057c4c1
14057c3d0: test   r15d,r15d
14057c3d3: jne    0x14057c4c1
14057c3d9: call   0x14054de20
14057c3de: mov    rcx,rax
14057c3e1: call   0x14054e180
14057c3e6: mov    rcx,rax
14057c3e9: call   0x14050a680
14057c3ee: cmp    rax,rdi
14057c3f1: jne    0x14057c42d
14057c3f3: mov    rcx,rdi
14057c3f6: call   0x14069a0e0
14057c3fb: test   al,al
14057c3fd: je     0x14057c42d
14057c3ff: mov    rcx,rdi
14057c402: call   0x140694ed0
14057c407: cmp    DWORD PTR [rax+0x4],0x2b
14057c40b: je     0x14057c42d
14057c40d: call   0x14054de20
14057c412: mov    rcx,rax
14057c415: call   0x14054e180
14057c41a: xor    r8d,r8d
14057c41d: mov    rdx,rdi
14057c420: mov    rcx,rax
14057c423: call   0x1405165d0
14057c428: jmp    0x14057d55a
14057c42d: mov    rcx,rdi
14057c430: call   0x140696020
14057c435: mov    ecx,0x1268
14057c43a: cmp    ax,cx
14057c43d: jne    0x14057c477
14057c43f: test   BYTE PTR [rdi+0x52],0x40
14057c443: je     0x14057c477
14057c445: call   0x14054de20
14057c44a: mov    rcx,rax
14057c44d: call   0x14054e180
14057c452: lea    rcx,[rax+0x2f0]
14057c459: mov    edx,0x6a4
14057c45e: call   0x14062b8d0
14057c463: test   al,al
14057c465: je     0x14057c477
14057c467: call   0x14054de20
14057c46c: mov    rdx,rdi
14057c46f: mov    rcx,rax
14057c472: call   0x140568f20
14057c477: mov    rcx,rdi
14057c47a: call   0x140696020
14057c47f: mov    ecx,0x1f1a
14057c484: cmp    ax,cx
14057c487: jne    0x14057c4c1
14057c489: test   BYTE PTR [rdi+0x52],0x40
14057c48d: je     0x14057c4c1
14057c48f: call   0x14054de20
14057c494: mov    rcx,rax
14057c497: call   0x14054e180
14057c49c: lea    rcx,[rax+0x2f0]
14057c4a3: mov    edx,0x1f18
14057c4a8: call   0x14062b8d0
14057c4ad: test   al,al
14057c4af: je     0x14057c4c1
14057c4b1: call   0x14054de20
14057c4b6: mov    rdx,rdi
14057c4b9: mov    rcx,rax
14057c4bc: call   0x140568f20
14057c4c1: test   r14d,r14d
14057c4c4: jne    0x14057c4f9
14057c4c6: mov    rcx,rdi
14057c4c9: call   0x14069a130
14057c4ce: test   al,al
14057c4d0: je     0x14057c4da
14057c4d2: mov    r14d,0x20
14057c4d8: jmp    0x14057c4f9
14057c4da: call   0x14054de20
14057c4df: lea    rcx,[rax+0x210]
14057c4e6: mov    ebx,0x12
14057c4eb: mov    edx,ebx
14057c4ed: call   0x140686620
14057c4f2: test   rax,rax
14057c4f5: cmovne r14d,ebx
14057c4f9: test   r15d,r15d
14057c4fc: jne    0x14057c543
14057c4fe: call   0x14054de20
14057c503: mov    rcx,rax
14057c506: call   0x14054e180
14057c50b: cmp    DWORD PTR [rax+0x1ac],0x12
14057c512: jne    0x14057c543
14057c514: call   0x14054de20
14057c519: mov    rcx,rax
14057c51c: call   0x14054e180
14057c521: mov    rdx,rdi
14057c524: mov    rcx,rax
14057c527: call   0x140510650
14057c52c: movzx  eax,WORD PTR [rdi+0x56]
14057c530: mov    DWORD PTR [r13+0xb8],eax
14057c537: mov    BYTE PTR [r13+0xc8],r15b
14057c53e: jmp    0x14057d55a
14057c543: xorps  xmm0,xmm0
14057c546: movdqu XMMWORD PTR [rbp-0x31],xmm0
14057c54b: xor    r15d,r15d
14057c54e: mov    QWORD PTR [rbp-0x21],r15
14057c552: call   0x14054de20
14057c557: mov    rcx,rax
14057c55a: call   0x14054e180
14057c55f: lea    rdx,[rbp-0x59]
14057c563: mov    rcx,rax
14057c566: call   0x140532570
14057c56b: cmp    r14d,0x12
14057c56f: jne    0x14057c580
14057c571: call   0x14054de20
14057c576: mov    rcx,rax
14057c579: call   0x14054e2e0
14057c57e: jmp    0x14057c5ef
14057c580: lea    eax,[r14-0x12ec]
14057c587: cmp    eax,0x4
14057c58a: ja     0x14057c5e2
14057c58c: call   0x14054de20
14057c591: mov    rcx,rax
14057c594: call   0x14054e180
14057c599: mov    dl,0x1
14057c59b: mov    rcx,rax
14057c59e: call   0x14050a300
14057c5a3: mov    ecx,0x12e8
14057c5a8: cmp    WORD PTR [rax+0xa],cx
14057c5ac: jne    0x14057c5c8
14057c5ae: call   0x14054de20
14057c5b3: mov    rcx,rax
14057c5b6: call   0x14054dca0
14057c5bb: movaps xmm3,xmm0
14057c5be: addss  xmm3,DWORD PTR [rip+0x1034312]        # 0x1415b08d8
   14057c5c5:	01 
14057c5c6: jmp    0x14057c5f2
14057c5c8: call   0x14054de20
14057c5cd: mov    rcx,rax
14057c5d0: call   0x14054dca0
14057c5d5: movaps xmm3,xmm0
14057c5d8: addss  xmm3,DWORD PTR [rip+0xfcf670]        # 0x14154bc50
   14057c5df:	00 
14057c5e0: jmp    0x14057c5f2
14057c5e2: call   0x14054de20
14057c5e7: mov    rcx,rax
14057c5ea: call   0x14054dca0
14057c5ef: movaps xmm3,xmm0
14057c5f2: movss  xmm1,DWORD PTR [rbp-0x59]
14057c5f7: subss  xmm1,xmm3
14057c5fb: movss  DWORD PTR [rbp-0x59],xmm1
14057c600: movss  xmm0,DWORD PTR [rbp-0x4d]
14057c605: movss  xmm1,DWORD PTR [rbp-0x55]
14057c60a: movss  xmm2,DWORD PTR [rbp-0x51]
14057c60f: addss  xmm0,xmm3
14057c613: subss  xmm1,xmm3
14057c617: addss  xmm2,xmm3
14057c61b: movss  DWORD PTR [rbp-0x4d],xmm0
14057c620: movss  DWORD PTR [rbp-0x55],xmm1
14057c625: movss  DWORD PTR [rbp-0x51],xmm2
14057c62a: call   0x1406c2f70
14057c62f: lea    r8,[rbp-0x31]
14057c633: lea    rdx,[rbp-0x59]
14057c637: mov    rcx,rax
14057c63a: call   0x1406bbd00
14057c63f: xor    bl,bl
14057c641: mov    rdx,QWORD PTR [rbp-0x29]
14057c645: mov    r8,QWORD PTR [rbp-0x31]
14057c649: sub    rdx,r8
14057c64c: sar    rdx,0x3
14057c650: mov    eax,r15d
14057c653: mov    r9d,0x1
14057c659: test   rdx,rdx
14057c65c: je     0x14057c675
14057c65e: mov    rcx,r15
14057c661: movzx  ebx,bl
14057c664: cmp    QWORD PTR [r8+rcx*8],rdi
14057c668: cmove  ebx,r9d
14057c66c: inc    eax
14057c66e: mov    ecx,eax
14057c670: cmp    rcx,rdx
14057c673: jb     0x14057c661
14057c675: call   0x14054de20
14057c67a: mov    rcx,rax
14057c67d: call   0x14054e180
14057c682: movzx  ecx,bl
14057c685: cmp    BYTE PTR [rax+0x182],0x0
14057c68c: mov    eax,0x1
14057c691: cmovne ecx,eax
14057c694: cmp    r14d,0xe78
14057c69b: je     0x14057c707
14057c69d: cmp    r14d,0x10bc
14057c6a4: je     0x14057c707
14057c6a6: cmp    r14d,0x18b6
14057c6ad: je     0x14057c707
14057c6af: test   cl,cl
14057c6b1: jne    0x14057c707
14057c6b3: call   0x14054de20
14057c6b8: mov    rcx,rax
14057c6bb: call   0x14054e180
14057c6c0: movss  xmm1,DWORD PTR [rax+0xc]
14057c6c5: movss  xmm0,DWORD PTR [rax+0x8]
14057c6ca: subss  xmm0,DWORD PTR [r12]
14057c6d0: movss  DWORD PTR [rbp-0x61],xmm0
14057c6d5: subss  xmm1,DWORD PTR [r12+0x4]
14057c6dc: movss  DWORD PTR [rbp-0x5d],xmm1
14057c6e1: lea    rcx,[rbp-0x61]
14057c6e5: call   0x140d5fc10
14057c6ea: movss  xmm1,DWORD PTR [rip+0xfae4b6]        # 0x14152aba8
   14057c6f1:	00 
14057c6f2: comiss xmm1,xmm0
14057c6f5: jbe    0x14057d51c
14057c6fb: mov    BYTE PTR [rip+0x1598486],0x1        # 0x141b14b88
14057c702: jmp    0x14057d51c
14057c707: call   0x14054de20
14057c70c: mov    rdx,rsi
14057c70f: mov    rcx,rax
14057c712: call   0x140552250
14057c717: movzx  ebx,al
14057c71a: mov    BYTE PTR [rbp-0x49],al
14057c71d: mov    r12d,DWORD PTR [rsi+0x4]
14057c721: mov    eax,DWORD PTR [rbp-0x45]
14057c724: test   eax,eax
14057c726: jne    0x14057c743
14057c728: call   0x14054de20
14057c72d: mov    rcx,rax
14057c730: call   0x14054e180
14057c735: mov    rdx,rdi
14057c738: mov    rcx,rax
14057c73b: call   0x140510650
14057c740: mov    eax,DWORD PTR [rbp-0x45]
14057c743: cmp    DWORD PTR [rsi],0xc54
14057c749: jne    0x14057c756
14057c74b: cmp    WORD PTR [rdi+0x50],0x0
14057c750: je     0x14057d51c
14057c756: test   eax,eax
14057c758: jne    0x14057c78a
14057c75a: call   0x140820e60
14057c75f: mov    rcx,QWORD PTR [rbp-0x39]
14057c763: movss  xmm0,DWORD PTR [rcx]
14057c767: movss  DWORD PTR [rbp-0x41],xmm0
14057c76c: movss  xmm1,DWORD PTR [rcx+0x4]
14057c771: movss  DWORD PTR [rbp-0x3d],xmm1
14057c776: lea    rdx,[rbp-0x41]
14057c77a: mov    rcx,rax
14057c77d: call   0x140821870
14057c782: test   al,al
14057c784: jne    0x14057d51c
14057c78a: mov    sil,0x1
14057c78d: mov    ecx,r14d
14057c790: call   0x140668a60
14057c795: movdqa xmm6,XMMWORD PTR [rip+0x1034223]        # 0x1415b09c0
   14057c79c:	01 
14057c79d: test   al,al
14057c79f: je     0x14057c858
14057c7a5: mov    eax,0xbbc
14057c7aa: cmp    WORD PTR [rdi+0x50],ax
14057c7ae: je     0x14057c858
14057c7b4: call   0x140394950
14057c7b9: mov    rbx,rax
14057c7bc: xorps  xmm0,xmm0
14057c7bf: movups XMMWORD PTR [rbp-0x19],xmm0
14057c7c3: xorps  xmm1,xmm1
14057c7c6: movdqu XMMWORD PTR [rbp-0x9],xmm1
14057c7cb: mov    ecx,0x20
14057c7d0: call   0x140041e90
14057c7d5: mov    QWORD PTR [rbp-0x19],rax
14057c7d9: movdqu XMMWORD PTR [rbp-0x9],xmm6
14057c7de: movups xmm0,XMMWORD PTR [rip+0x107edab]        # 0x1415fb590
14057c7e5: movups XMMWORD PTR [rax],xmm0
14057c7e8: movsd  xmm0,QWORD PTR [rip+0x107edb0]        # 0x1415fb5a0
   14057c7ef:	01 
14057c7f0: movsd  QWORD PTR [rax+0x10],xmm0
14057c7f5: movzx  ecx,BYTE PTR [rip+0x107edac]        # 0x1415fb5a8
14057c7fc: mov    BYTE PTR [rax+0x18],cl
14057c7ff: mov    BYTE PTR [rax+0x19],0x0
14057c803: xor    r9d,r9d
14057c806: xor    r8d,r8d
14057c809: lea    rdx,[rbp-0x19]
14057c80d: mov    rcx,rbx
14057c810: call   0x140c0c1a0
14057c815: nop
14057c816: mov    rdx,QWORD PTR [rbp-0x1]
14057c81a: cmp    rdx,0xf
14057c81e: jbe    0x14057c851
14057c820: inc    rdx
14057c823: mov    rcx,QWORD PTR [rbp-0x19]
14057c827: mov    rax,rcx
14057c82a: cmp    rdx,0x1000
14057c831: jb     0x14057c84c
14057c833: add    rdx,0x27
14057c837: mov    rcx,QWORD PTR [rcx-0x8]
14057c83b: sub    rax,rcx
14057c83e: sub    rax,0x8
14057c842: cmp    rax,0x1f
14057c846: ja     0x14057d731
14057c84c: call   0x1411fdd5c
14057c851: xor    sil,sil
14057c854: movzx  ebx,BYTE PTR [rbp-0x49]
14057c858: mov    rcx,rdi
14057c85b: call   0x140696020
14057c860: test   ax,ax
14057c863: je     0x14057cec6
14057c869: cmp    r14d,0x336
14057c870: je     0x14057cec6
14057c876: cmp    DWORD PTR [rbp-0x45],0x0
14057c87a: je     0x14057d2dc
14057c880: cmp    r12d,0x1
14057c884: jne    0x14057c93f
14057c88a: mov    rcx,rdi
14057c88d: call   0x14069a130
14057c892: test   al,al
14057c894: jne    0x14057d2e6
14057c89a: call   0x140394950
14057c89f: mov    rbx,rax
