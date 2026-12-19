# 5.63 TileSheetManager::LoadTileSheetByIDIcon 14044df30 (Android-matched name, medium). Excerpts.
   14044df73:	4c 8b e8             	mov    r13,rax
   14044df76:	48 85 c0             	test   rax,rax
   14044df79:	75 14                	jne    0x14044df8f
   14044df7b:	41 8b d7             	mov    edx,r15d
   14044df7e:	48 8d 0d 4b 3b 1a 01 	lea    rcx,[rip+0x11a3b4b]        # 0x1415f1ad0
   14044df85:	e8 c6 1b 33 00       	call   0x14077fb50
   14044df8a:	e9 b6 04 00 00       	jmp    0x14044e445
...
   14044e111:	4c 8b c3             	mov    r8,rbx
   14044e114:	48 8b 54 24 30       	mov    rdx,QWORD PTR [rsp+0x30]
   14044e119:	e8 02 fa fb 00       	call   0x14140db20
   14044e11e:	41 c6 44 1c 05 00    	mov    BYTE PTR [r12+rbx*1+0x5],0x0
   14044e124:	41 b8 05 00 00 00    	mov    r8d,0x5
   14044e12a:	48 8d 15 2b 3a 1a 01 	lea    rdx,[rip+0x11a3a2b]        # 0x1415f1b5c
   14044e131:	48 8d 4d 88          	lea    rcx,[rbp-0x78]
   14044e135:	e8 e6 5d d6 ff       	call   0x1401b3f20
   14044e13a:	0f 57 c0             	xorps  xmm0,xmm0
   14044e13d:	0f 11 45 c8          	movups XMMWORD PTR [rbp-0x38],xmm0
   14044e141:	0f 57 c9             	xorps  xmm1,xmm1
   14044e144:	f3 0f 7f 4d d8       	movdqu XMMWORD PTR [rbp-0x28],xmm1
   14044e149:	0f 10 00             	movups xmm0,XMMWORD PTR [rax]
   14044e14c:	0f 11 45 c8          	movups XMMWORD PTR [rbp-0x38],xmm0
   14044e150:	0f 10 48 10          	movups xmm1,XMMWORD PTR [rax+0x10]
   14044e154:	0f 11 4d d8          	movups XMMWORD PTR [rbp-0x28],xmm1
   14044e158:	45 33 e4             	xor    r12d,r12d
   14044e15b:	4c 89 60 10          	mov    QWORD PTR [rax+0x10],r12
   14044e15f:	48 c7 40 18 0f 00 00 	mov    QWORD PTR [rax+0x18],0xf
   14044e166:	00 
   14044e167:	44 88 20             	mov    BYTE PTR [rax],r12b
   14044e16a:	41 b8 01 00 00 00    	mov    r8d,0x1
   14044e170:	48 8d 15 11 da 13 01 	lea    rdx,[rip+0x113da11]        # 0x14158bb88
   14044e177:	48 8d 4d c8          	lea    rcx,[rbp-0x38]
   14044e17b:	e8 a0 5d d6 ff       	call   0x1401b3f20
   14044e180:	0f 57 c0             	xorps  xmm0,xmm0
...
   14044e34e:	e8 ad f6 87 00       	call   0x140ccda00
   14044e353:	41 8b 45 64          	mov    eax,DWORD PTR [r13+0x64]
   14044e357:	ff c8                	dec    eax
   14044e359:	83 f8 09             	cmp    eax,0x9
   14044e35c:	77 2c                	ja     0x14044e38a
   14044e35e:	48 98                	cdqe
   14044e360:	48 8d 15 99 1c bb ff 	lea    rdx,[rip+0xffffffffffbb1c99]        # 0x140000000
   14044e367:	8b 8c 82 f8 e4 44 00 	mov    ecx,DWORD PTR [rdx+rax*4+0x44e4f8]
   14044e36e:	48 03 ca             	add    rcx,rdx
   14044e371:	ff e1                	jmp    rcx
   14044e373:	48 8b 46 08          	mov    rax,QWORD PTR [rsi+0x8]
   14044e377:	48 8b 0c 03          	mov    rcx,QWORD PTR [rbx+rax*1]
   14044e37b:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   14044e37e:	ba 20 00 00 00       	mov    edx,0x20
   14044e383:	44 8b c2             	mov    r8d,edx
   14044e386:	ff 50 58             	call   QWORD PTR [rax+0x58]
   14044e389:	90                   	nop
   14044e38a:	48 8b 55 20          	mov    rdx,QWORD PTR [rbp+0x20]
   14044e38e:	48 83 fa 0f          	cmp    rdx,0xf
