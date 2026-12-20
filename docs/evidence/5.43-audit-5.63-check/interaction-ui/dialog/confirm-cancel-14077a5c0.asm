   14077a5c0:	40 53                	rex push rbx
   14077a5c2:	48 81 ec 80 00 00 00 	sub    rsp,0x80
   14077a5c9:	48 8b 05 b0 16 2f 01 	mov    rax,QWORD PTR [rip+0x12f16b0]        # 0x141a6bc80
   14077a5d0:	48 33 c4             	xor    rax,rsp
   14077a5d3:	48 89 44 24 70       	mov    QWORD PTR [rsp+0x70],rax
   14077a5d8:	e8 43 2b 0a 00       	call   0x14081d120
   14077a5dd:	0f 57 c0             	xorps  xmm0,xmm0
   14077a5e0:	0f 11 44 24 50       	movups XMMWORD PTR [rsp+0x50],xmm0
   14077a5e5:	66 0f 6f 0d d3 15 e3 	movdqa xmm1,XMMWORD PTR [rip+0xe315d3]        # 0x1415abbc0
   14077a5ec:	00 
   14077a5ed:	f3 0f 7f 4c 24 60    	movdqu XMMWORD PTR [rsp+0x60],xmm1
   14077a5f3:	f2 0f 10 05 55 07 ef 	movsd  xmm0,QWORD PTR [rip+0xef0755]        # 0x14166ad50
   14077a5fa:	00 
   14077a5fb:	f2 0f 11 44 24 50    	movsd  QWORD PTR [rsp+0x50],xmm0
   14077a601:	8b 0d 51 07 ef 00    	mov    ecx,DWORD PTR [rip+0xef0751]        # 0x14166ad58
   14077a607:	89 4c 24 58          	mov    DWORD PTR [rsp+0x58],ecx
   14077a60b:	c6 44 24 5c 00       	mov    BYTE PTR [rsp+0x5c],0x0
   14077a610:	48 8d 54 24 50       	lea    rdx,[rsp+0x50]
   14077a615:	48 8b c8             	mov    rcx,rax
   14077a618:	e8 c3 05 4e 00       	call   0x140c5abe0
   14077a61d:	48 8b d8             	mov    rbx,rax
   14077a620:	48 8b 54 24 68       	mov    rdx,QWORD PTR [rsp+0x68]
   14077a625:	48 83 fa 0f          	cmp    rdx,0xf
   14077a629:	76 35                	jbe    0x14077a660
   14077a62b:	48 ff c2             	inc    rdx
   14077a62e:	4c 8b 44 24 50       	mov    r8,QWORD PTR [rsp+0x50]
   14077a633:	49 8b c8             	mov    rcx,r8
   14077a636:	48 81 fa 00 10 00 00 	cmp    rdx,0x1000
   14077a63d:	72 19                	jb     0x14077a658
   14077a63f:	48 83 c2 27          	add    rdx,0x27
   14077a643:	4d 8b 40 f8          	mov    r8,QWORD PTR [r8-0x8]
   14077a647:	49 2b c8             	sub    rcx,r8
   14077a64a:	48 83 e9 08          	sub    rcx,0x8
   14077a64e:	48 83 f9 1f          	cmp    rcx,0x1f
   14077a652:	0f 87 04 01 00 00    	ja     0x14077a75c
   14077a658:	49 8b c8             	mov    rcx,r8
   14077a65b:	e8 fc 36 a8 00       	call   0x1411fdd5c
   14077a660:	66 0f 6f 05 e8 06 db 	movdqa xmm0,XMMWORD PTR [rip+0xdb06e8]        # 0x14152ad50
   14077a667:	00 
   14077a668:	f3 0f 7f 44 24 60    	movdqu XMMWORD PTR [rsp+0x60],xmm0
   14077a66e:	c6 44 24 50 00       	mov    BYTE PTR [rsp+0x50],0x0
   14077a673:	48 85 db             	test   rbx,rbx
   14077a676:	0f 84 b1 00 00 00    	je     0x14077a72d
   14077a67c:	48 8b cb             	mov    rcx,rbx
   14077a67f:	e8 5c 20 00 00       	call   0x14077c6e0
   14077a684:	0f 57 c0             	xorps  xmm0,xmm0
   14077a687:	0f 11 44 24 30       	movups XMMWORD PTR [rsp+0x30],xmm0
   14077a68c:	66 0f 6f 0d 3c 15 e3 	movdqa xmm1,XMMWORD PTR [rip+0xe3153c]        # 0x1415abbd0
   14077a693:	00 
   14077a694:	f3 0f 7f 4c 24 40    	movdqu XMMWORD PTR [rsp+0x40],xmm1
   14077a69a:	f2 0f 10 05 de f7 e7 	movsd  xmm0,QWORD PTR [rip+0xe7f7de]        # 0x1415f9e80
   14077a6a1:	00 
   14077a6a2:	f2 0f 11 44 24 30    	movsd  QWORD PTR [rsp+0x30],xmm0
   14077a6a8:	8b 05 da f7 e7 00    	mov    eax,DWORD PTR [rip+0xe7f7da]        # 0x1415f9e88
   14077a6ae:	89 44 24 38          	mov    DWORD PTR [rsp+0x38],eax
   14077a6b2:	0f b6 05 d3 f7 e7 00 	movzx  eax,BYTE PTR [rip+0xe7f7d3]        # 0x1415f9e8c
   14077a6b9:	88 44 24 3c          	mov    BYTE PTR [rsp+0x3c],al
   14077a6bd:	c6 44 24 3d 00       	mov    BYTE PTR [rsp+0x3d],0x0
   14077a6c2:	48 8d 54 24 30       	lea    rdx,[rsp+0x30]
   14077a6c7:	48 8b 8b a8 01 00 00 	mov    rcx,QWORD PTR [rbx+0x1a8]
   14077a6ce:	e8 0d 05 4e 00       	call   0x140c5abe0
   14077a6d3:	48 8b d8             	mov    rbx,rax
   14077a6d6:	48 8b 54 24 48       	mov    rdx,QWORD PTR [rsp+0x48]
   14077a6db:	48 83 fa 0f          	cmp    rdx,0xf
   14077a6df:	76 31                	jbe    0x14077a712
   14077a6e1:	48 ff c2             	inc    rdx
   14077a6e4:	4c 8b 44 24 30       	mov    r8,QWORD PTR [rsp+0x30]
   14077a6e9:	49 8b c8             	mov    rcx,r8
   14077a6ec:	48 81 fa 00 10 00 00 	cmp    rdx,0x1000
   14077a6f3:	72 15                	jb     0x14077a70a
   14077a6f5:	48 83 c2 27          	add    rdx,0x27
   14077a6f9:	4d 8b 40 f8          	mov    r8,QWORD PTR [r8-0x8]
   14077a6fd:	49 2b c8             	sub    rcx,r8
   14077a700:	48 83 e9 08          	sub    rcx,0x8
   14077a704:	48 83 f9 1f          	cmp    rcx,0x1f
   14077a708:	77 39                	ja     0x14077a743
   14077a70a:	49 8b c8             	mov    rcx,r8
   14077a70d:	e8 4a 36 a8 00       	call   0x1411fdd5c
   14077a712:	66 0f 6f 05 36 06 db 	movdqa xmm0,XMMWORD PTR [rip+0xdb0636]        # 0x14152ad50
   14077a719:	00 
   14077a71a:	f3 0f 7f 44 24 40    	movdqu XMMWORD PTR [rsp+0x40],xmm0
   14077a720:	c6 44 24 30 00       	mov    BYTE PTR [rsp+0x30],0x0
   14077a725:	48 8b cb             	mov    rcx,rbx
   14077a728:	e8 43 e4 fc ff       	call   0x140748b70
   14077a72d:	48 8b 4c 24 70       	mov    rcx,QWORD PTR [rsp+0x70]
   14077a732:	48 33 cc             	xor    rcx,rsp
   14077a735:	e8 e6 3c a8 00       	call   0x1411fe420
   14077a73a:	48 81 c4 80 00 00 00 	add    rsp,0x80
   14077a741:	5b                   	pop    rbx
   14077a742:	c3                   	ret
   14077a743:	48 c7 44 24 20 00 00 	mov    QWORD PTR [rsp+0x20],0x0
   14077a74a:	00 00 
   14077a74c:	45 33 c9             	xor    r9d,r9d
   14077a74f:	45 33 c0             	xor    r8d,r8d
   14077a752:	33 d2                	xor    edx,edx
   14077a754:	33 c9                	xor    ecx,ecx
   14077a756:	e8 9d 66 a9 00       	call   0x141210df8
