# 5.63 RenderGUIItem 1404383a0 (Android-matched, high). Icon frame: storage switch on ItemInfo+0x64, frameX +0x60, frameY +0x61;
# clothes (type +0x4 == 0x14) with body part +0xc0 == 3 (shoes) doubles frameY; then GetTileSheetByID(id, icon=true).
   140438579:	48 85 f6             	test   rsi,rsi
   14043857c:	75 05                	jne    0x140438583
   14043857e:	45 8b fd             	mov    r15d,r13d
   140438581:	eb 73                	jmp    0x1404385f6
   140438583:	8b 46 64             	mov    eax,DWORD PTR [rsi+0x64]
   140438586:	ff c8                	dec    eax
   140438588:	83 f8 09             	cmp    eax,0x9
   14043858b:	77 54                	ja     0x1404385e1
   14043858d:	48 98                	cdqe
   14043858f:	48 8d 15 6a 7a bc ff 	lea    rdx,[rip+0xffffffffffbc7a6a]        # 0x140000000
   140438596:	8b 8c 82 34 a7 43 00 	mov    ecx,DWORD PTR [rdx+rax*4+0x43a734]
   14043859d:	48 03 ca             	add    rcx,rdx
   1404385a0:	ff e1                	jmp    rcx
   1404385a2:	44 0f b6 7e 60       	movzx  r15d,BYTE PTR [rsi+0x60]
   1404385a7:	44 0f b6 6e 61       	movzx  r13d,BYTE PTR [rsi+0x61]
   1404385ac:	eb 36                	jmp    0x1404385e4
   1404385ae:	44 0f b6 7e 60       	movzx  r15d,BYTE PTR [rsi+0x60]
   1404385b3:	41 83 c7 03          	add    r15d,0x3
   1404385b7:	44 0f b6 6e 61       	movzx  r13d,BYTE PTR [rsi+0x61]
   1404385bc:	eb 26                	jmp    0x1404385e4
   1404385be:	44 0f b6 7e 60       	movzx  r15d,BYTE PTR [rsi+0x60]
   1404385c3:	41 83 c7 04          	add    r15d,0x4
   1404385c7:	44 0f b6 6e 61       	movzx  r13d,BYTE PTR [rsi+0x61]
   1404385cc:	eb 16                	jmp    0x1404385e4
   1404385ce:	44 0f b6 7e 60       	movzx  r15d,BYTE PTR [rsi+0x60]
   1404385d3:	41 83 c7 04          	add    r15d,0x4
   1404385d7:	44 0f b6 6e 61       	movzx  r13d,BYTE PTR [rsi+0x61]
   1404385dc:	41 ff c5             	inc    r13d
   1404385df:	eb 03                	jmp    0x1404385e4
   1404385e1:	45 8b fd             	mov    r15d,r13d
   1404385e4:	83 7e 04 14          	cmp    DWORD PTR [rsi+0x4],0x14
   1404385e8:	75 0c                	jne    0x1404385f6
   1404385ea:	83 be c0 00 00 00 03 	cmp    DWORD PTR [rsi+0xc0],0x3
   1404385f1:	75 03                	jne    0x1404385f6
   1404385f3:	45 03 ed             	add    r13d,r13d
...
   140438ea5:	e8 f6 3a 24 00       	call   0x14067c9a0
   140438eaa:	44 8b f8             	mov    r15d,eax
   140438ead:	41 bd 01 00 00 00    	mov    r13d,0x1
   140438eb3:	8b 46 58             	mov    eax,DWORD PTR [rsi+0x58]
   140438eb6:	83 f8 1e             	cmp    eax,0x1e
   140438eb9:	74 08                	je     0x140438ec3
   140438ebb:	81 3e 80 0c 00 00    	cmp    DWORD PTR [rsi],0xc80
   140438ec1:	75 03                	jne    0x140438ec6
   140438ec3:	41 ff c7             	inc    r15d
   140438ec6:	f3 0f 10 35 3a 1c 0f 	movss  xmm6,DWORD PTR [rip+0x10f1c3a]        # 0x14152ab08
   140438ecd:	01 
...
   140438d55:	8b 5d 98             	mov    ebx,DWORD PTR [rbp-0x68]
   140438d58:	e9 ff 12 00 00       	jmp    0x14043a05c
   140438d5d:	e8 6e 4e 01 00       	call   0x14044dbd0
   140438d62:	41 b0 01             	mov    r8b,0x1
   140438d65:	0f b7 16             	movzx  edx,WORD PTR [rsi]
   140438d68:	48 8b c8             	mov    rcx,rax
   140438d6b:	e8 00 4d 01 00       	call   0x14044da70
   140438d70:	4c 8b e0             	mov    r12,rax
