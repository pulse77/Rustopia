start 0x140688050
0x140688050 push rsi
0x140688052 sub rsp, 0x40
0x140688056 mov qword ptr [rsp + 0x58], rbx
0x14068805b mov rsi, rcx
0x14068805e mov qword ptr [rsp + 0x60], rbp
0x140688063 mov rbp, rdx
0x140688066 mov qword ptr [rsp + 0x68], rdi
0x14068806b mov rdi, r9
0x14068806e mov qword ptr [rsp + 0x28], r14
0x140688073 mov r14, r8
0x140688076 mov qword ptr [rsp + 0x20], r15
0x14068807b movzx r15d, byte ptr [rsp + 0x78]
0x140688081 mov byte ptr [rcx + 0x70], 1
0x140688085 movsxd rax, dword ptr [r9]
0x140688088 test rdx, rdx
0x14068808b je 0x1406880bf
0x14068808d mov rcx, rax
0x140688090 test r15b, r15b
0x140688093 je 0x1406880aa
0x140688095 movzx eax, byte ptr [rsi + 0x28]
0x140688099 mov byte ptr [rcx + rdx], al
0x14068809c inc dword ptr [r9]
0x14068809f movsxd rcx, dword ptr [r9]
0x1406880a2 mov eax, dword ptr [rsi + 0x58]
0x1406880a5 mov dword ptr [rcx + rdx], eax
0x1406880a8 jmp 0x1406880c4
0x1406880aa movzx eax, byte ptr [rax + rdx]
0x1406880ae mov byte ptr [rsi + 0x28], al
0x1406880b1 inc dword ptr [r9]
0x1406880b4 movsxd rax, dword ptr [r9]
0x1406880b7 mov ecx, dword ptr [rax + rdx]
0x1406880ba mov dword ptr [rsi + 0x58], ecx
0x1406880bd jmp 0x1406880c4
0x1406880bf inc eax
0x1406880c1 mov dword ptr [r9], eax
0x1406880c4 add dword ptr [r9], 4
0x1406880c8 movzx ebx, word ptr [rsi + 0x48]
0x1406880cc call 0x14054de20
0x1406880d1 cmp byte ptr [rax + 0x4f8], 0
0x1406880d8 je 0x1406880ff
0x1406880da cmp byte ptr [rsi + 0x28], 0
0x1406880de je 0x1406880ff
0x1406880e0 test rbp, rbp
0x1406880e3 je 0x1406880fa
0x1406880e5 movsxd rax, dword ptr [rdi]
0x1406880e8 test r15b, r15b
0x1406880eb je 0x1406880f6
0x1406880ed mov word ptr [rax + rbp], bx
0x1406880f1 add dword ptr [rdi], 2
0x1406880f4 jmp 0x14068811a
0x1406880f6 movzx ebx, word ptr [rax + rbp]
0x1406880fa add dword ptr [rdi], 2
0x1406880fd jmp 0x14068811a
0x1406880ff test rbp, rbp
0x140688102 je 0x140688115
0x140688104 movsxd rax, dword ptr [rdi]
0x140688107 test r15b, r15b
0x14068810a je 0x140688111
0x14068810c mov byte ptr [rax + rbp], bl
0x14068810f jmp 0x140688115
0x140688111 movzx ebx, byte ptr [rax + rbp]
0x140688115 inc dword ptr [rdi]
0x140688117 movzx ebx, bl
0x14068811a mov qword ptr [rsp + 0x30], r13
0x14068811f call 0x14054de20
0x140688124 cmp byte ptr [rax + 0x4f8], 0
0x14068812b setne al
0x14068812e mov byte ptr [rsi + 0x28], al
0x140688131 test r15b, r15b
0x140688134 je 0x140688257
0x14068813a mov rax, qword ptr [rsi + 0x40]
0x14068813e xor r10d, r10d
0x140688141 movzx r8d, byte ptr [rsp + 0x80]
0x14068814a mov edx, r10d
0x14068814d mov rbx, qword ptr [rax]
0x140688150 cmp rbx, rax
0x140688153 je 0x1406881d3
0x140688155 nop word ptr [rax + rax]
0x140688160 movzx ecx, word ptr [rbx + 0x10]
0x140688164 mov eax, 0x25a6
0x140688169 cmp cx, 0x20
0x14068816d je 0x14068817a
0x14068816f cmp cx, 0x12
0x140688173 je 0x14068817a
0x140688175 cmp cx, ax
0x140688178 jne 0x14068817e
0x14068817a mov byte ptr [rbx + 0x12], 1
0x14068817e movsxd rax, dword ptr [rdi]
0x140688181 test rbp, rbp
0x140688184 je 0x1406881a5
0x140688186 mov word ptr [rax + rbp], cx
0x14068818a add dword ptr [rdi], 2
0x14068818d movsxd rcx, dword ptr [rdi]
0x140688190 movzx eax, byte ptr [rbx + 0x12]
0x140688194 mov byte ptr [rcx + rbp], al
0x140688197 inc dword ptr [rdi]
0x140688199 movsxd rcx, dword ptr [rdi]
0x14068819c movzx eax, byte ptr [rbx + 0x13]
0x1406881a0 mov byte ptr [rcx + rbp], al
0x1406881a3 jmp 0x1406881ac
0x1406881a5 add eax, 2
0x1406881a8 mov dword ptr [rdi], eax
0x1406881aa inc dword ptr [rdi]
0x1406881ac inc dword ptr [rdi]
0x1406881ae inc edx
0x1406881b0 mov eax, dword ptr [rip + 0x13d49a6] ; 0x141a5cb5c
0x1406881b6 mov rbx, qword ptr [rbx]
0x1406881b9 cmp eax, 0x5e
0x1406881bc jl 0x1406881cb
0x1406881be test r8b, r8b
0x1406881c1 jne 0x1406881cb
0x1406881c3 cmp edx, 0xf5
0x1406881c9 jge 0x1406881d9
0x1406881cb cmp rbx, qword ptr [rsi + 0x40]
0x1406881cf jne 0x140688160
0x1406881d1 jmp 0x1406881d9
0x1406881d3 mov eax, dword ptr [rip + 0x13d4983] ; 0x141a5cb5c
0x1406881d9 cmp eax, 0x5e
0x1406881dc jl 0x14068840e
0x1406881e2 test r8b, r8b
0x1406881e5 jne 0x14068840e
0x1406881eb test r14, r14
0x1406881ee je 0x14068840e
0x1406881f4 xor edx, edx
0x1406881f6 mov r8d, 0x400
0x1406881fc mov rcx, r14
0x1406881ff call 0x14140e1c0
0x140688204 cmp rbx, qword ptr [rsi + 0x40]
0x140688208 je 0x14068840b
0x14068820e mov rdx, qword ptr [rsp + 0x70]
0x140688213 nop dword ptr [rax]
0x140688217 nop word ptr [rax + rax]
0x140688220 movzx eax, word ptr [rbx + 0x10]
0x140688224 movsxd rcx, dword ptr [rdx]
0x140688227 mov word ptr [rcx + r14], ax
0x14068822c add dword ptr [rdx], 2
0x14068822f movzx eax, byte ptr [rbx + 0x12]
0x140688233 movsxd rcx, dword ptr [rdx]
0x140688236 mov byte ptr [rcx + r14], al
0x14068823a inc dword ptr [rdx]
0x14068823c movzx eax, byte ptr [rbx + 0x13]
0x140688240 movsxd rcx, dword ptr [rdx]
0x140688243 mov byte ptr [rcx + r14], al
0x140688247 inc dword ptr [rdx]
0x140688249 mov rbx, qword ptr [rbx]
0x14068824c cmp rbx, qword ptr [rsi + 0x40]
0x140688250 jne 0x140688220
0x140688252 jmp 0x14068840b
0x140688257 lea rcx, [rsi + 0x40]
0x14068825b call 0x1406891e0
0x140688260 xorps xmm0, xmm0
0x140688263 xor eax, eax
0x140688265 movups xmmword ptr [rsi + 0x2a], xmm0
0x140688269 mov word ptr [rsi + 0x3a], ax
0x14068826d call 0x140661970
0x140688272 xor r10d, r10d
0x140688275 mov rcx, qword ptr [rax + 0x10]
0x140688279 sub rcx, qword ptr [rax + 8]
0x14068827d movabs rax, 0x7c97d9108c2ad433
0x140688287 imul rcx
0x14068828a mov r13, rdx
0x14068828d sar r13, 0xa
0x140688291 mov rax, r13
0x140688294 shr rax, 0x3f
0x140688298 add r13, rax
0x14068829b cmp r10w, bx
0x14068829f jae 0x14068840e
0x1406882a5 movzx r14d, word ptr [rsp + 0x78]
0x1406882ab movzx r15d, byte ptr [rsp + 0x78]
0x1406882b1 mov qword ptr [rsp + 0x38], r12
0x1406882b6 movzx r12d, bx
0x1406882ba nop word ptr [rax + rax]
0x1406882c0 test rbp, rbp
0x1406882c3 je 0x1406882da
0x1406882c5 movsxd rax, dword ptr [rdi]
0x1406882c8 movzx r14d, word ptr [rax + rbp]
0x1406882cd add dword ptr [rdi], 2
0x1406882d0 movsxd rcx, dword ptr [rdi]
0x1406882d3 movzx r15d, byte ptr [rcx + rbp]
0x1406882d8 jmp 0x1406882df
0x1406882da add dword ptr [rdi], 2
0x1406882dd mov ecx, dword ptr [rdi]
0x1406882df movsx ebx, r14w
0x1406882e3 lea eax, [rcx + 1]
0x1406882e6 mov dword ptr [rdi], eax
0x1406882e8 cmp ebx, r13d
0x1406882eb jge 0x1406883e6
0x1406882f1 test r14w, r14w
0x1406882f5 je 0x1406883e6
0x1406882fb test r15b, r15b
0x1406882fe je 0x1406883e6
0x140688304 mov edx, 1
0x140688309 mov ecx, ebx
0x14068830b call 0x140668ca0
0x140688310 test al, al
0x140688312 je 0x140688320
0x140688314 lea rcx, [rip + 0xfdca35] ; 0x141664d50 '[Removing Illegal Item] [Glitch] %d for player'
0x14068831b jmp 0x1406883ed
0x140688320 mov eax, 0x16b6
0x140688325 cmp r14w, ax
0x140688329 jne 0x14068833c
0x14068832b lea rcx, [rip + 0xfdca4e] ; 0x141664d80 '[ILLEGAL_GUILD_LOCK] removing guild lock for player'
0x140688332 call 0x140c39b70
0x140688337 jmp 0x1406883f4
0x14068833c xor eax, eax
0x14068833e lea rdx, [rsp + 0x50]
0x140688343 lea rcx, [rsi + 0x40]
0x140688347 mov dword ptr [rsp + 0x50], eax
0x14068834b call 0x1406892c0
0x140688350 mov rax, qword ptr [rsi + 0x40]
0x140688354 mov rbx, qword ptr [rax + 8]
0x140688358 mov word ptr [rbx + 0x10], r14w
0x14068835d mov byte ptr [rbx + 0x12], r15b
0x140688361 test rbp, rbp
0x140688364 je 0x140688370
0x140688366 movsxd rax, dword ptr [rdi]
0x140688369 movzx ecx, byte ptr [rax + rbp]
0x14068836d mov byte ptr [rbx + 0x13], cl
0x140688370 inc dword ptr [rdi]
0x140688372 xor r8d, r8d
0x140688375 mov rcx, qword ptr [rsi + 0x18]
0x140688379 movsx edx, r14w
0x14068837d call 0x140608e30
0x140688382 movzx eax, word ptr [rbx + 0x10]
0x140688386 cmp ax, 0x20
0x14068838a je 0x14068839c
0x14068838c cmp ax, 0x12
0x140688390 je 0x14068839c
0x140688392 mov ecx, 0x25a6
0x140688397 cmp ax, cx
0x14068839a jne 0x1406883a0
0x14068839c mov byte ptr [rbx + 0x12], 1
0x1406883a0 test byte ptr [rbx + 0x13], 1
0x1406883a4 je 0x1406883f6
0x1406883a6 call 0x140661970
0x1406883ab movsx edx, word ptr [rbx + 0x10]
0x1406883af mov rcx, rax
0x1406883b2 call 0x140661440
0x1406883b7 test rax, rax
0x1406883ba je 0x1406883d4
0x1406883bc cmp dword ptr [rax + 4], 0x14
0x1406883c0 jne 0x1406883d4
0x1406883c2 movsxd rcx, dword ptr [rax + 0xc0]
0x1406883c9 movzx eax, word ptr [rbx + 0x10]
0x1406883cd mov word ptr [rsi + rcx*2 + 0x2a], ax
0x1406883d2 jmp 0x1406883f6
0x1406883d4 movsx edx, word ptr [rbx + 0x10]
0x1406883d8 lea rcx, [rip + 0xfdc9d9] ; 0x141664db8 'Tried to equipment item %d, a non clothes item?'
0x1406883df call 0x140c39b70
0x1406883e4 jmp 0x1406883f6
0x1406883e6 lea rcx, [rip + 0xfdc933] ; 0x141664d20 'Illegal item %d in player inventory, skipping'
0x1406883ed mov edx, ebx
0x1406883ef call 0x140c39b70
0x1406883f4 inc dword ptr [rdi]
0x1406883f6 sub r12, 1
0x1406883fa jne 0x1406882c0
0x140688400 mov r12, qword ptr [rsp + 0x38]
0x140688405 movzx r15d, byte ptr [rsp + 0x78]
0x14068840b xor r10d, r10d
0x14068840e movzx r8d, word ptr [rsi + 0x50]
0x140688413 mov r14, qword ptr [rsp + 0x28]
0x140688418 mov r13, qword ptr [rsp + 0x30]
0x14068841d mov rdi, qword ptr [rsp + 0x68]
0x140688422 mov rbp, qword ptr [rsp + 0x60]
0x140688427 mov rbx, qword ptr [rsp + 0x58]
0x14068842c test r8w, r8w
0x140688430 je 0x140688462
0x140688432 mov rdx, qword ptr [rsi + 0x40]
0x140688436 mov rax, qword ptr [rdx]
0x140688439 cmp rax, rdx
0x14068843c je 0x14068845d
0x14068843e nop 
0x140688440 cmp word ptr [rax + 0x10], r8w
0x140688445 lea rcx, [rax + 0x10]
0x140688449 je 0x140688458
0x14068844b mov rcx, qword ptr [rax]
0x14068844e mov rax, rcx
0x140688451 cmp rcx, rdx
0x140688454 jne 0x140688440
0x140688456 jmp 0x14068845d
0x140688458 test rcx, rcx
0x14068845b jne 0x140688462
0x14068845d mov word ptr [rsi + 0x50], r10w
0x140688462 movzx r8d, word ptr [rsi + 0x52]
0x140688467 test r8w, r8w
0x14068846b je 0x1406884a2
0x14068846d mov rdx, qword ptr [rsi + 0x40]
0x140688471 mov rax, qword ptr [rdx]
0x140688474 cmp rax, rdx
0x140688477 je 0x14068849d
0x140688479 nop dword ptr [rax]
0x140688480 cmp word ptr [rax + 0x10], r8w
0x140688485 lea rcx, [rax + 0x10]
0x140688489 je 0x140688498
0x14068848b mov rcx, qword ptr [rax]
0x14068848e mov rax, rcx
0x140688491 cmp rcx, rdx
0x140688494 jne 0x140688480
0x140688496 jmp 0x14068849d
0x140688498 test rcx, rcx
0x14068849b jne 0x1406884a2
0x14068849d mov word ptr [rsi + 0x52], r10w
0x1406884a2 movzx r8d, word ptr [rsi + 0x54]
0x1406884a7 test r8w, r8w
0x1406884ab je 0x1406884e2
0x1406884ad mov rdx, qword ptr [rsi + 0x40]
0x1406884b1 mov rax, qword ptr [rdx]
0x1406884b4 cmp rax, rdx
0x1406884b7 je 0x1406884dd
0x1406884b9 nop dword ptr [rax]
0x1406884c0 cmp word ptr [rax + 0x10], r8w
0x1406884c5 lea rcx, [rax + 0x10]
0x1406884c9 je 0x1406884d8
0x1406884cb mov rcx, qword ptr [rax]
0x1406884ce mov rax, rcx
0x1406884d1 cmp rcx, rdx
0x1406884d4 jne 0x1406884c0
0x1406884d6 jmp 0x1406884dd
0x1406884d8 test rcx, rcx
0x1406884db jne 0x1406884e2
0x1406884dd mov word ptr [rsi + 0x54], r10w
0x1406884e2 movzx r8d, word ptr [rsi + 0x56]
0x1406884e7 test r8w, r8w
0x1406884eb je 0x140688522
0x1406884ed mov rdx, qword ptr [rsi + 0x40]
0x1406884f1 mov rax, qword ptr [rdx]
0x1406884f4 cmp rax, rdx
0x1406884f7 je 0x14068851d
0x1406884f9 nop dword ptr [rax]
0x140688500 cmp word ptr [rax + 0x10], r8w
0x140688505 lea rcx, [rax + 0x10]
0x140688509 je 0x140688518
0x14068850b mov rcx, qword ptr [rax]
0x14068850e mov rax, rcx
0x140688511 cmp rcx, rdx
0x140688514 jne 0x140688500
0x140688516 jmp 0x14068851d
0x140688518 test rcx, rcx
0x14068851b jne 0x140688522
0x14068851d mov word ptr [rsi + 0x56], r10w
0x140688522 test r15b, r15b
0x140688525 mov r15, qword ptr [rsp + 0x20]
0x14068852a jne 0x140688532
0x14068852c mov word ptr [rsi + 0x50], 0x12
0x140688532 add rsp, 0x40
0x140688536 pop rsi
0x140688537 ret 
0x140688538 int3 
0x140688539 int3 
0x14068853a int3 
0x14068853b int3 
0x14068853c int3 
0x14068853d int3 
0x14068853e int3 
0x14068853f int3 
0x140688540 mov word ptr [rcx + 0x50], 0x12
0x140688546 ret 
0x140688547 int3 
0x140688548 int3 
0x140688549 int3 
0x14068854a int3 
0x14068854b int3 
0x14068854c int3 
0x14068854d int3 
0x14068854e int3 
0x14068854f int3 
0x140688550 mov qword ptr [rsp + 0x18], rbx
0x140688555 push rbp
0x140688556 push rsi
0x140688557 push rdi
0x140688558 sub rsp, 0x90
0x14068855f mov rax, qword ptr [rip + 0x13e371a] ; 0x141a6bc80
0x140688566 xor rax, rsp
0x140688569 mov qword ptr [rsp + 0x88], rax
0x140688571 mov rbp, rdx
0x140688574 mov rsi, rcx
0x140688577 mov qword ptr [rsp + 0x60], rdx
0x14068857c mov ecx, 3
0x140688581 call 0x1405ebe90
0x140688586 mov ebx, eax
0x140688588 call 0x140445340
0x14068858d cmp eax, ebx
0x14068858f jl 0x1406886f2
0x140688595 lea rcx, [rsi + 0x78]
0x140688599 call 0x140689130
0x14068859e cmp qword ptr [rbp + 0x10], 0
0x1406885a3 je 0x1406886f2
0x1406885a9 xorps xmm0, xmm0
0x1406885ac movups xmmword ptr [rsp + 0x68], xmm0
0x1406885b1 movdqa xmm1, xmmword ptr [rip + 0xf23597] ; 0x1415abb50
0x1406885b9 movdqu xmmword ptr [rsp + 0x78], xmm1
0x1406885bf mov word ptr [rsp + 0x68], 0x2c
0x1406885c6 lea r8, [rsp + 0x68]
0x1406885cb mov rdx, rbp
0x1406885ce lea rcx, [rsp + 0x38]
0x1406885d3 call 0x140d0bd30
0x1406885d8 nop 
0x1406885d9 mov rdx, qword ptr [rsp + 0x80]
0x1406885e1 cmp rdx, 0xf
0x1406885e5 jbe 0x140688619
0x1406885e7 inc rdx
0x1406885ea mov rcx, qword ptr [rsp + 0x68]
0x1406885ef mov rax, rcx
0x1406885f2 cmp rdx, 0x1000
0x1406885f9 jb 0x140688614
0x1406885fb add rdx, 0x27
0x1406885ff mov rcx, qword ptr [rcx - 8]
0x140688603 sub rax, rcx
0x140688606 sub rax, 8
0x14068860a cmp rax, 0x1f
0x14068860e ja 0x140688736
0x140688614 call 0x1411fdd5c
0x140688619 movdqa xmm0, xmmword ptr [rip + 0xea272f] ; 0x14152ad50
0x140688621 movdqu xmmword ptr [rsp + 0x78], xmm0
0x140688627 mov byte ptr [rsp + 0x68], 0
0x14068862c mov rbx, qword ptr [rsp + 0x38]
0x140688631 mov rdi, qword ptr [rsp + 0x40]
0x140688636 cmp rbx, rdi
0x140688639 je 0x14068868b
0x14068863b nop dword ptr [rax + rax]
0x140688640 cmp qword ptr [rbx + 0x10], 0
0x140688645 je 0x140688678
0x140688647 mov rcx, rbx
0x14068864a call 0x140d0bd20
