   14077bf18:	76 31                	jbe    0x14077bf4b
   14077bf1a:	48 ff c2             	inc    rdx
   14077bf1d:	48 8b 4d 18          	mov    rcx,QWORD PTR [rbp+0x18]
   14077bf21:	48 8b c1             	mov    rax,rcx
   14077bf24:	48 81 fa 00 10 00 00 	cmp    rdx,0x1000
   14077bf2b:	72 19                	jb     0x14077bf46
   14077bf2d:	48 83 c2 27          	add    rdx,0x27
   14077bf31:	48 8b 49 f8          	mov    rcx,QWORD PTR [rcx-0x8]
   14077bf35:	48 2b c1             	sub    rax,rcx
   14077bf38:	48 83 e8 08          	sub    rax,0x8
   14077bf3c:	48 83 f8 1f          	cmp    rax,0x1f
   14077bf40:	0f 87 27 07 00 00    	ja     0x14077c66d
   14077bf46:	e8 11 1e a8 00       	call   0x1411fdd5c
   14077bf4b:	e8 50 9a fc ff       	call   0x1407459a0
   14077bf50:	0f 28 f8             	movaps xmm7,xmm0
   14077bf53:	0f 57 c9             	xorps  xmm1,xmm1
   14077bf56:	0f 11 8d f0 00 00 00 	movups XMMWORD PTR [rbp+0xf0],xmm1
   14077bf5d:	48 c7 85 00 01 00 00 	mov    QWORD PTR [rbp+0x100],0x4
   14077bf64:	04 00 00 00 
   14077bf68:	48 c7 85 08 01 00 00 	mov    QWORD PTR [rbp+0x108],0xf
   14077bf6f:	0f 00 00 00 
   14077bf73:	c7 85 f0 00 00 00 59 	mov    DWORD PTR [rbp+0xf0],0x21736559
   14077bf7a:	65 73 21 
   14077bf7d:	c6 85 f4 00 00 00 00 	mov    BYTE PTR [rbp+0xf4],0x0
   14077bf84:	e8 17 32 59 00       	call   0x140d0f1a0
   14077bf89:	f3 0f 59 05 6b eb da 	mulss  xmm0,DWORD PTR [rip+0xdaeb6b]        # 0x14152aafc
   14077bf90:	00 
   14077bf91:	f3 0f 58 05 bb eb da 	addss  xmm0,DWORD PTR [rip+0xdaebbb]        # 0x14152ab54
   14077bf98:	00 
   14077bf99:	f3 0f 11 44 24 60    	movss  DWORD PTR [rsp+0x60],xmm0
   14077bf9f:	48 8d 45 88          	lea    rax,[rbp-0x78]
   14077bfa3:	48 89 44 24 70       	mov    QWORD PTR [rsp+0x70],rax
   14077bfa8:	0f 57 c0             	xorps  xmm0,xmm0
   14077bfab:	0f 11 45 88          	movups XMMWORD PTR [rbp-0x78],xmm0
   14077bfaf:	33 f6                	xor    esi,esi
   14077bfb1:	48 89 75 98          	mov    QWORD PTR [rbp-0x68],rsi
   14077bfb5:	48 c7 45 a0 0f 00 00 	mov    QWORD PTR [rbp-0x60],0xf
   14077bfbc:	00 
   14077bfbd:	40 88 75 88          	mov    BYTE PTR [rbp-0x78],sil
   14077bfc1:	48 8d 45 a8          	lea    rax,[rbp-0x58]
   14077bfc5:	48 89 44 24 68       	mov    QWORD PTR [rsp+0x68],rax
