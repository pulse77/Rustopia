start 0x140521790
0x140521790 mov qword ptr [rsp + 8], rbx
0x140521795 push rdi
0x140521796 sub rsp, 0x40
0x14052179a mov eax, dword ptr [rdx + 0x14]
0x14052179d mov rdi, rdx
0x1405217a0 mov dword ptr [rcx + 0x190], eax
0x1405217a6 mov rbx, rcx
0x1405217a9 mov eax, dword ptr [rcx + 0x194]
0x1405217af mov r8d, dword ptr [rdx + 0xc]
0x1405217b3 mov dword ptr [rcx + 0x194], r8d
0x1405217ba shr r8d, 0xa
0x1405217be and r8b, 1
0x1405217c2 movaps xmmword ptr [rsp + 0x30], xmm6
0x1405217c7 bt eax, 0xa
0x1405217cb movaps xmmword ptr [rsp + 0x20], xmm7
0x1405217d0 setb al
0x1405217d3 cmp r8b, al
0x1405217d6 je 0x1405217e7
0x1405217d8 add rcx, 0x368
0x1405217df mov rdx, rbx
0x1405217e2 call 0x1403bc940
0x1405217e7 movss xmm6, dword ptr [rip + 0x100930d] ; 0x14152aafc
0x1405217ef xorps xmm7, xmm7
0x1405217f2 mov byte ptr [rbx + 0x208], 0
0x1405217f9 movss xmm0, dword ptr [rbx + 0x1e0]
0x140521801 movss xmm1, dword ptr [rbx + 0x1d4]
0x140521809 mulss xmm0, xmm6
0x14052180d subss xmm1, xmm0
0x140521811 comiss xmm1, xmm7
0x140521814 jbe 0x140521854
0x140521816 comiss xmm7, dword ptr [rdi + 0x24]
0x14052181a jbe 0x140521854
0x14052181c movss xmm2, dword ptr [rbx + 0x108]
0x140521824 movss xmm0, dword ptr [rbx + 0xfc]
0x14052182c movaps xmm1, xmm2
0x14052182f mulss xmm1, xmm6
0x140521833 subss xmm0, xmm1
0x140521837 comiss xmm7, xmm0
0x14052183a jbe 0x140521854
0x14052183c addss xmm1, xmm7
0x140521840 addss xmm2, xmm7
0x140521844 movss dword ptr [rbx + 0xfc], xmm1
0x14052184c movss dword ptr [rbx + 0x104], xmm2
0x140521854 movss xmm2, dword ptr [rdi + 0x20]
0x140521859 movss xmm1, dword ptr [rbx + 0x200]
0x140521861 movaps xmm0, xmm1
0x140521864 addss xmm1, xmm2
0x140521868 mulss xmm0, xmm6
0x14052186c addss xmm0, xmm2
0x140521870 movss dword ptr [rbx + 0x1fc], xmm1
0x140521878 movss xmm2, dword ptr [rbx + 0x1e0]
0x140521880 movss dword ptr [rbx + 0x1f4], xmm0
0x140521888 movaps xmm0, xmm2
0x14052188b movss xmm1, dword ptr [rdi + 0x24]
0x140521890 mulss xmm0, xmm6
0x140521894 addss xmm2, xmm1
0x140521898 addss xmm0, xmm1
0x14052189c movss dword ptr [rbx + 0x1dc], xmm2
0x1405218a4 movss xmm2, dword ptr [rbx + 0x1f0]
0x1405218ac movss dword ptr [rbx + 0x1d4], xmm0
0x1405218b4 movaps xmm0, xmm2
0x1405218b7 movss xmm1, dword ptr [rdi + 0x18]
0x1405218bc mulss xmm0, xmm6
0x1405218c0 addss xmm2, xmm1
0x1405218c4 addss xmm0, xmm1
0x1405218c8 movss dword ptr [rbx + 0x1ec], xmm2
0x1405218d0 movss xmm2, dword ptr [rbx + 0x218]
0x1405218d8 movss dword ptr [rbx + 0x1e4], xmm0
0x1405218e0 movaps xmm0, xmm2
0x1405218e3 movss xmm1, dword ptr [rdi + 0x1c]
0x1405218e8 mulss xmm0, xmm6
0x1405218ec addss xmm2, xmm1
0x1405218f0 addss xmm0, xmm1
0x1405218f4 movss dword ptr [rbx + 0x214], xmm2
0x1405218fc movss dword ptr [rbx + 0x20c], xmm0
0x140521904 movzx eax, byte ptr [rdi + 1]
0x140521908 mov dword ptr [rbx + 0x1ac], eax
0x14052190e xor eax, eax
0x140521910 cmp qword ptr [rbx + 0x128], 0
0x140521918 mov dword ptr [rbx + 0xc8], eax
0x14052191e mov qword ptr [rbx + 0x1bc], rax
0x140521925 mov dword ptr [rbx + 0x1c8], eax
0x14052192b mov byte ptr [rbx + 0x1bb], al
0x140521931 mov byte ptr [rbx + 0x1b8], al
0x140521937 mov qword ptr [rbx + 0x1b0], 0
0x140521942 mov word ptr [rbx + 0x1b9], 0
0x14052194b mov eax, dword ptr [rdi + 0x10]
0x14052194e mov dword ptr [rbx + 0x204], eax
0x140521954 mov eax, dword ptr [rdi + 0x2c]
