; 5.63 runtime dump Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin (file offset = RVA, image base 0x140000000)
; objdump -D -b binary -m i386:x86-64 -M intel --adjust-vma=0x140000000 --start-address=0x1403b8290 --stop-address=0x1403b8315
; AvatarRenderData::CanPunchOrBuildNow counterpart. 5.43: 140a29310
1403b8290: mov    rax,QWORD PTR [rcx+0x2f00]
1403b8297: mov    rdx,rcx
1403b829a: test   rax,rax
1403b829d: je     0x1403b82e6
1403b829f: movss  xmm0,DWORD PTR [rax+0x90]
   1403b82a6:	00 
1403b82a7: xorps  xmm3,xmm3
1403b82aa: movss  xmm2,DWORD PTR [rip+0x117284a]        # 0x14152aafc
   1403b82b1:	01 
1403b82b2: movss  xmm1,DWORD PTR [rax+0x84]
   1403b82b9:	00 
1403b82ba: mulss  xmm0,xmm2
1403b82be: subss  xmm1,xmm0
1403b82c2: comiss xmm1,xmm3
1403b82c5: jbe    0x1403b82e6
1403b82c7: movss  xmm0,DWORD PTR [rax+0x372c]
   1403b82ce:	00 
1403b82cf: movss  xmm1,DWORD PTR [rax+0x3720]
   1403b82d6:	00 
1403b82d7: mulss  xmm0,xmm2
1403b82db: subss  xmm1,xmm0
1403b82df: ucomiss xmm1,xmm3
1403b82e2: jp     0x1403b82e6
1403b82e4: je     0x1403b8312
1403b82e6: movzx  ecx,BYTE PTR [rcx+0x2620]
1403b82ed: sub    ecx,0x7
1403b82f0: je     0x1403b8312
1403b82f2: sub    ecx,0x1
1403b82f5: je     0x1403b830f
1403b82f7: sub    ecx,0x1
1403b82fa: je     0x1403b830f
1403b82fc: cmp    ecx,0x1
1403b82ff: je     0x1403b8312
1403b8301: mov    eax,0x10a4
1403b8306: cmp    WORD PTR [rdx+0x32ac],ax
1403b830d: je     0x1403b8312
1403b830f: mov    al,0x1
1403b8311: ret
1403b8312: xor    al,al
1403b8314: ret

; 5.63 runtime dump Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin (file offset = RVA, image base 0x140000000)
; objdump -D -b binary -m i386:x86-64 -M intel --adjust-vma=0x140000000 --start-address=0x140510650 --stop-address=0x1405106d7
; NetAvatar::OnPunchStart head: punchReload(+0x84/+0x8c, key +0x90) = C_PUNCH_RELOAD_TIME global 0x141b147a0
140510650: mov    rax,rsp
140510653: mov    QWORD PTR [rax+0x18],rbx
140510657: mov    QWORD PTR [rax+0x20],rsi
14051065b: push   rbp
14051065c: push   rdi
14051065d: push   r12
14051065f: push   r14
140510661: push   r15
140510663: lea    rbp,[rax-0x258]
14051066a: sub    rsp,0x330
140510671: movaps XMMWORD PTR [rax-0x38],xmm6
140510675: movaps XMMWORD PTR [rax-0x48],xmm7
140510679: mov    rax,QWORD PTR [rip+0x155b600]        # 0x141a6bc80
140510680: xor    rax,rsp
140510683: mov    QWORD PTR [rbp+0x200],rax
14051068a: mov    rsi,rdx
14051068d: mov    rdi,rcx
140510690: movss  xmm0,DWORD PTR [rip+0x1604114]        # 0x141b147ac
   140510697:	01 
140510698: movss  xmm6,DWORD PTR [rip+0x101a45c]        # 0x14152aafc
   14051069f:	01 
1405106a0: mulss  xmm0,xmm6
1405106a4: movss  xmm2,DWORD PTR [rip+0x16040f4]        # 0x141b147a0
   1405106ab:	01 
1405106ac: subss  xmm2,xmm0
1405106b0: movss  xmm1,DWORD PTR [rcx+0x90]
   1405106b7:	00 
1405106b8: movaps xmm0,xmm1
1405106bb: mulss  xmm0,xmm6
1405106bf: addss  xmm0,xmm2
1405106c3: movss  DWORD PTR [rcx+0x84],xmm0
   1405106ca:	00 
1405106cb: addss  xmm1,xmm2
1405106cf: movss  DWORD PTR [rcx+0x8c],xmm1
   1405106d6:	00 
; live global 0x141b147a0 bytes 2f27b34400000000fc233345c9203345: val=1433.2245 key=2866.0491 chk=2866.2490 -> val-key*0.5 = 0.19995 s (0.2f)

; 5.63 runtime dump Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin (file offset = RVA, image base 0x140000000)
; objdump -D -b binary -m i386:x86-64 -M intel --adjust-vma=0x140000000 --start-address=0x14054d1a0 --stop-address=0x14054d21a
; GameLogicComponent::DialogIsOpened counterpart: entity ControllerDialog, then 140552330 checks GenericDialog, StoreContainer, HelpMenuContainer, UbiclubMenuContainer, SurveyContainer, CommunityHubContainer, DailyMenuContainer, PauseMenu, PuzzleParent
14054d1a0: mov    QWORD PTR [rsp+0x8],rcx
14054d1a5: sub    rsp,0x68
14054d1a9: mov    rax,QWORD PTR [rip+0x151ead0]        # 0x141a6bc80
14054d1b0: xor    rax,rsp
14054d1b3: mov    QWORD PTR [rsp+0x50],rax
14054d1b8: call   0x14081d120
14054d1bd: mov    QWORD PTR [rsp+0x20],rax
14054d1c2: lea    rdx,[rip+0x10acd57]        # 0x1415f9f20
14054d1c9: lea    rcx,[rsp+0x30]
14054d1ce: call   0x140071360
14054d1d3: nop
14054d1d4: lea    rdx,[rsp+0x30]
14054d1d9: mov    rcx,QWORD PTR [rsp+0x20]
14054d1de: call   0x140c5abe0
14054d1e3: mov    QWORD PTR [rsp+0x28],rax
14054d1e8: lea    rcx,[rsp+0x30]
14054d1ed: call   0x140048160
14054d1f2: cmp    QWORD PTR [rsp+0x28],0x0
14054d1f8: je     0x14054d1fe
14054d1fa: mov    al,0x1
14054d1fc: jmp    0x14054d208
14054d1fe: mov    rcx,QWORD PTR [rsp+0x70]
14054d203: call   0x140552330
14054d208: mov    rcx,QWORD PTR [rsp+0x50]
14054d20d: xor    rcx,rsp
14054d210: call   0x1411fe420
14054d215: add    rsp,0x68
14054d219: ret
