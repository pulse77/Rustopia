   14044ddfb:	e8 00 fc 87 00       	call   0x140ccda00
   14044de00:	8b 47 64             	mov    eax,DWORD PTR [rdi+0x64]
   14044de03:	ff c8                	dec    eax
   14044de05:	83 f8 09             	cmp    eax,0x9
   14044de08:	77 6a                	ja     0x14044de74
   14044de0a:	48 98                	cdqe
   14044de0c:	48 8d 15 ed 21 bb ff 	lea    rdx,[rip+0xffffffffffbb21ed]        # 0x140000000
   14044de13:	8b 8c 82 08 df 44 00 	mov    ecx,DWORD PTR [rdx+rax*4+0x44df08]
   14044de1a:	48 03 ca             	add    rcx,rdx
   14044de1d:	ff e1                	jmp    rcx
   14044de1f:	b8 9c 13 00 00       	mov    eax,0x139c
   14044de24:	66 44 3b f8          	cmp    r15w,ax
   14044de28:	74 33                	je     0x14044de5d
   14044de2a:	b8 72 20 00 00       	mov    eax,0x2072
   14044de2f:	66 44 3b f8          	cmp    r15w,ax
   14044de33:	74 28                	je     0x14044de5d
   14044de35:	48 8b 4e 08          	mov    rcx,QWORD PTR [rsi+0x8]
   14044de39:	4a 8b 0c 31          	mov    rcx,QWORD PTR [rcx+r14*1]
   14044de3d:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   14044de40:	f7 47 74 00 00 01 00 	test   DWORD PTR [rdi+0x74],0x10000
   14044de47:	74 0d                	je     0x14044de56
   14044de49:	ba 40 00 00 00       	mov    edx,0x40
   14044de4e:	41 b8 20 00 00 00    	mov    r8d,0x20
   14044de54:	eb 1a                	jmp    0x14044de70
   14044de56:	ba 20 00 00 00       	mov    edx,0x20
   14044de5b:	eb 10                	jmp    0x14044de6d
   14044de5d:	48 8b 46 08          	mov    rax,QWORD PTR [rsi+0x8]
   14044de61:	49 8b 0c 06          	mov    rcx,QWORD PTR [r14+rax*1]
   14044de65:	48 8b 01             	mov    rax,QWORD PTR [rcx]
   14044de68:	ba 40 00 00 00       	mov    edx,0x40
   14044de6d:	44 8b c2             	mov    r8d,edx
   14044de70:	ff 50 58             	call   QWORD PTR [rax+0x58]
   14044de73:	90                   	nop
   14044de74:	48 8b 94 24 90 00 00 	mov    rdx,QWORD PTR [rsp+0x90]
   14044de7b:	00 
