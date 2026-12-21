start 0x14050d630
0x14050d630 mov qword ptr [rsp + 8], rbx
0x14050d635 mov qword ptr [rsp + 0x10], rsi
0x14050d63a push rdi
0x14050d63b sub rsp, 0x20
0x14050d63f cmp dword ptr [rdx], 0
0x14050d642 mov rbx, rdx
0x14050d645 mov rdi, rcx
0x14050d648 jne 0x14050d654
0x14050d64a xor edx, edx
0x14050d64c mov rcx, rbx
0x14050d64f call 0x140d197c0
0x14050d654 cmp dword ptr [rbx + 0x10], 0
0x14050d658 setne sil
0x14050d65c cmp dword ptr [rbx + 0x50], 0
0x14050d660 jne 0x14050d66d
0x14050d662 xor edx, edx
0x14050d664 lea rcx, [rbx + 0x50]
0x14050d668 call 0x140d197c0
0x14050d66d cmp dword ptr [rbx + 0x60], 0
0x14050d671 mov rbx, qword ptr [rsp + 0x30]
0x14050d676 setne al
0x14050d679 mov byte ptr [rdi + 0x181], sil
0x14050d680 mov rsi, qword ptr [rsp + 0x38]
0x14050d685 mov byte ptr [rdi + 0x182], al
0x14050d68b add rsp, 0x20
0x14050d68f pop rdi
