start 0x1407c34e0
0x1407c34e0 mov rax, rsp
0x1407c34e3 mov qword ptr [rax + 0x10], rbx
0x1407c34e7 mov qword ptr [rax + 0x18], rsi
0x1407c34eb mov qword ptr [rax + 0x20], rdi
0x1407c34ef push rbp
0x1407c34f0 push r14
0x1407c34f2 push r15
0x1407c34f4 lea rbp, [rax - 0x5f]
0x1407c34f8 sub rsp, 0x90
0x1407c34ff movaps xmmword ptr [rax - 0x28], xmm6
0x1407c3503 mov rax, qword ptr [rip + 0x12a8776] ; 0x141a6bc80
0x1407c350a xor rax, rsp
0x1407c350d mov qword ptr [rbp + 0x27], rax
0x1407c3511 movzx r14d, r8b
0x1407c3515 movzx edi, dl
0x1407c3518 mov rsi, rcx
0x1407c351b mov rbx, qword ptr [rcx + 0x28]
0x1407c351f test rbx, rbx
0x1407c3522 je 0x1407c3d8a
0x1407c3528 movzx r15d, byte ptr [rcx + 0x12c]
0x1407c3530 mov byte ptr [rcx + 0x12c], dl
0x1407c3536 xorps xmm0, xmm0
0x1407c3539 movups xmmword ptr [rbp - 0x19], xmm0
0x1407c353d xorps xmm1, xmm1
0x1407c3540 movdqu xmmword ptr [rbp - 9], xmm1
0x1407c3545 mov ecx, 0x20
0x1407c354a call 0x140041e90
0x1407c354f mov qword ptr [rbp - 0x19], rax
0x1407c3553 movdqa xmm6, xmmword ptr [rip + 0xde86f5] ; 0x1415abc50
0x1407c355b movdqu xmmword ptr [rbp - 9], xmm6
0x1407c3560 movups xmm0, xmmword ptr [rip + 0xea8f19] ; 0x14166c480 'LABEL_AcceptTrade'
0x1407c3567 movups xmmword ptr [rax], xmm0
0x1407c356a movzx edx, byte ptr [rip + 0xea8f1f] ; 0x14166c490
0x1407c3571 mov byte ptr [rax + 0x10], dl
0x1407c3574 mov byte ptr [rax + 0x11], 0
0x1407c3578 lea rdx, [rbp - 0x19]
0x1407c357c mov rcx, rbx
0x1407c357f call 0x140c5abe0
0x1407c3584 mov rbx, rax
0x1407c3587 mov rdx, qword ptr [rbp - 1]
0x1407c358b cmp rdx, 0xf
0x1407c358f jbe 0x1407c35c5
0x1407c3591 inc rdx
0x1407c3594 mov r8, qword ptr [rbp - 0x19]
0x1407c3598 mov rcx, r8
0x1407c359b cmp rdx, 0x1000
0x1407c35a2 jb 0x1407c35bd
0x1407c35a4 add rdx, 0x27
0x1407c35a8 mov r8, qword ptr [r8 - 8]
0x1407c35ac sub rcx, r8
0x1407c35af sub rcx, 8
0x1407c35b3 cmp rcx, 0x1f
0x1407c35b7 ja 0x1407c3dea
0x1407c35bd mov rcx, r8
0x1407c35c0 call 0x1411fdd5c
0x1407c35c5 test rbx, rbx
0x1407c35c8 je 0x1407c3d8a
0x1407c35ce mov rbx, qword ptr [rsi + 0x28]
0x1407c35d2 xorps xmm0, xmm0
