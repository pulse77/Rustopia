start 0x140568f20
0x140568f20 push rbx
0x140568f22 sub rsp, 0x70
0x140568f26 lea rcx, [rsp + 0x30]
0x140568f2b mov rbx, rdx
0x140568f2e call 0x140549de0
0x140568f33 xor eax, eax
0x140568f35 xorps xmm0, xmm0
0x140568f38 mov qword ptr [rsp + 0x60], rax
0x140568f3d movzx eax, byte ptr [rbx + 0x54]
0x140568f41 movups xmmword ptr [rsp + 0x50], xmm0
0x140568f46 mov dword ptr [rsp + 0x5c], eax
0x140568f4a movzx eax, byte ptr [rbx + 0x55]
0x140568f4e movups xmmword ptr [rsp + 0x30], xmm0
0x140568f53 mov dword ptr [rsp + 0x60], eax
0x140568f57 movups xmmword ptr [rsp + 0x40], xmm0
0x140568f5c mov byte ptr [rsp + 0x30], 7
0x140568f61 call 0x140394930
0x140568f66 mov dword ptr [rsp + 0x28], 1
0x140568f6e lea rdx, [rsp + 0x30]
0x140568f73 xor r9d, r9d
0x140568f76 mov r8d, 0x38
0x140568f7c mov ecx, 4
0x140568f81 mov rax, qword ptr [rax + 0xaf0]
0x140568f88 mov rax, qword ptr [rax + 0x90]
0x140568f8f mov qword ptr [rsp + 0x20], rax
0x140568f94 call 0x1406814d0
0x140568f99 add rsp, 0x70
0x140568f9d pop rbx
0x140568f9e ret 
0x140568f9f int3 
