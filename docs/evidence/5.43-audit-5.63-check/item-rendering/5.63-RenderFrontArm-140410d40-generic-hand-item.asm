# 5.63 AvatarRenderer::RenderFrontArm 140410d40 (Android-matched, high). Generic hand item: GetTileSheetByID(id, icon=false),
# GetItemByID, flags2 (+0x74) & 0x10000 -> long-hand spot (1403b7ff0 = CalculateRenderFrontArmHandSpotForLongHandItem) and alignment 1 (CENTER);
# visual effect (+0x58) 7 -> (ms/200)&1, 4 -> (ms/effectTime(+0x164))&1 frame offset.
   14041260b:	e8 a0 c4 24 00       	call   0x14065eab0
   140412610:	80 78 6a 00          	cmp    BYTE PTR [rax+0x6a],0x0
   140412614:	0f 85 df 22 00 00    	jne    0x1404148f9
   14041261a:	84 db                	test   bl,bl
   14041261c:	0f 84 d7 22 00 00    	je     0x1404148f9
   140412622:	e8 a9 b5 03 00       	call   0x14044dbd0
   140412627:	45 33 c0             	xor    r8d,r8d
   14041262a:	41 0f b7 d6          	movzx  edx,r14w
   14041262e:	48 8b c8             	mov    rcx,rax
   140412631:	e8 3a b4 03 00       	call   0x14044da70
   140412636:	48 89 45 90          	mov    QWORD PTR [rbp-0x70],rax
   14041263a:	e8 31 f3 24 00       	call   0x140661970
   14041263f:	41 8b d6             	mov    edx,r14d
   140412642:	48 8b c8             	mov    rcx,rax
   140412645:	e8 36 ee 24 00       	call   0x140661480
   14041264a:	4c 8b e8             	mov    r13,rax
   14041264d:	f7 40 74 00 00 01 00 	test   DWORD PTR [rax+0x74],0x10000
   140412654:	74 4e                	je     0x1404126a4
   140412656:	c6 45 80 01          	mov    BYTE PTR [rbp-0x80],0x1
   14041265a:	48 c7 44 24 78 00 00 	mov    QWORD PTR [rsp+0x78],0x0
   140412661:	00 00 
   140412663:	f3 44 0f 11 6d d0    	movss  DWORD PTR [rbp-0x30],xmm13
   140412669:	f3 44 0f 11 7d d4    	movss  DWORD PTR [rbp-0x2c],xmm15
   14041266f:	4d 8d 4f 58          	lea    r9,[r15+0x58]
   140412673:	f3 44 0f 11 64 24 28 	movss  DWORD PTR [rsp+0x28],xmm12
   14041267a:	40 88 74 24 20       	mov    BYTE PTR [rsp+0x20],sil
   14041267f:	4c 8d 44 24 78       	lea    r8,[rsp+0x78]
   140412684:	48 8d 55 d0          	lea    rdx,[rbp-0x30]
   140412688:	48 8d 4d c0          	lea    rcx,[rbp-0x40]
   14041268c:	e8 5f 59 fa ff       	call   0x1403b7ff0
   140412691:	f3 0f 10 00          	movss  xmm0,DWORD PTR [rax]
   140412695:	f3 0f 11 45 a8       	movss  DWORD PTR [rbp-0x58],xmm0
   14041269a:	f3 0f 10 48 04       	movss  xmm1,DWORD PTR [rax+0x4]
   14041269f:	f3 0f 11 4d ac       	movss  DWORD PTR [rbp-0x54],xmm1
   1404126a4:	41 8b 45 58          	mov    eax,DWORD PTR [r13+0x58]
   1404126a8:	83 f8 07             	cmp    eax,0x7
   1404126ab:	74 28                	je     0x1404126d5
   1404126ad:	83 f8 04             	cmp    eax,0x4
   1404126b0:	75 41                	jne    0x1404126f3
   1404126b2:	41 83 bd 64 01 00 00 	cmp    DWORD PTR [r13+0x164],0x0
   1404126b9:	00 
   1404126ba:	74 19                	je     0x1404126d5
   1404126bc:	e8 0f 23 f8 ff       	call   0x1403949d0
   1404126c1:	33 d2                	xor    edx,edx
   1404126c3:	8b 80 fc 02 00 00    	mov    eax,DWORD PTR [rax+0x2fc]
   1404126c9:	41 f7 b5 64 01 00 00 	div    DWORD PTR [r13+0x164]
   1404126d0:	44 8b e0             	mov    r12d,eax
   1404126d3:	eb 1a                	jmp    0x1404126ef
   1404126d5:	e8 f6 22 f8 ff       	call   0x1403949d0
   1404126da:	48 8b c8             	mov    rcx,rax
   1404126dd:	b8 1f 85 eb 51       	mov    eax,0x51eb851f
   1404126e2:	f7 a1 fc 02 00 00    	mul    DWORD PTR [rcx+0x2fc]
   1404126e8:	44 8b e2             	mov    r12d,edx
   1404126eb:	41 c1 ec 06          	shr    r12d,0x6
   1404126ef:	41 83 e4 01          	and    r12d,0x1
   1404126f3:	49 8b 57 18          	mov    rdx,QWORD PTR [r15+0x18]
   1404126f7:	80 ba 20 26 00 00 08 	cmp    BYTE PTR [rdx+0x2620],0x8
   1404126fe:	75 67                	jne    0x140412767
   140412700:	41 81 fe c4 0a 00 00 	cmp    r14d,0xac4
   140412707:	74 09                	je     0x140412712
   140412709:	41 81 fe f2 0a 00 00 	cmp    r14d,0xaf2
