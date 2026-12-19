; 5.63 runtime dump Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin (file offset = RVA, image base 0x140000000)
; objdump -D -b binary -m i386:x86-64 -M intel --adjust-vma=0x140000000 --start-address=0x140688b10 --stop-address=0x140688cb7
; UpdateQuickSlotsWithUsedItem counterpart. 5.43: PlayerItems::UpdateQuickSlotsWithUsedItem 140cbb4f0
140688b10: test   edx,edx
140688b12: je     0x140688cb6
140688b18: mov    QWORD PTR [rsp+0x8],rbx
140688b1d: push   rdi
140688b1e: sub    rsp,0x20
140688b22: mov    rdi,rcx
140688b25: mov    ebx,edx
140688b27: mov    ecx,edx
140688b29: call   0x140668800
140688b2e: test   al,al
140688b30: jne    0x140688cac
140688b36: cmp    ebx,0x3d4
140688b3c: je     0x140688cac
140688b42: cmp    ebx,0x23e2
140688b48: je     0x140688cac
140688b4e: cmp    ebx,0x12
140688b51: je     0x140688c90
140688b57: cmp    ebx,0x20
140688b5a: je     0x140688c90
140688b60: cmp    ebx,0x25a6
140688b66: je     0x140688c90
140688b6c: call   0x140661970
140688b71: mov    edx,ebx
140688b73: mov    rcx,rax
140688b76: call   0x140095940
140688b7b: cmp    DWORD PTR [rax+0x4],0x14
140688b7f: je     0x140688cac
140688b85: call   0x140661970
140688b8a: mov    edx,ebx
140688b8c: mov    rcx,rax
140688b8f: call   0x140095940
140688b94: cmp    DWORD PTR [rax+0x4],0x6b
140688b98: je     0x140688cac
140688b9e: cmp    ebx,0x18c0
140688ba4: je     0x140688cac
140688baa: call   0x140661970
140688baf: mov    edx,ebx
140688bb1: mov    rcx,rax
140688bb4: call   0x140095940
140688bb9: cmp    DWORD PTR [rax+0x4],0x25
140688bbd: je     0x140688cac
140688bc3: call   0x140661970
140688bc8: mov    edx,ebx
140688bca: mov    rcx,rax
140688bcd: call   0x140095940
140688bd2: cmp    DWORD PTR [rax+0x4],0x72
140688bd6: je     0x140688cac
140688bdc: call   0x140661970
140688be1: mov    edx,ebx
140688be3: mov    rcx,rax
140688be6: call   0x140095940
140688beb: cmp    DWORD PTR [rax+0x4],0x81
140688bf2: je     0x140688cac
140688bf8: call   0x140661970
140688bfd: mov    edx,ebx
140688bff: mov    rcx,rax
140688c02: call   0x140095940
140688c07: cmp    DWORD PTR [rax+0x4],0x40
140688c0b: je     0x140688cac
140688c11: xor    r8d,r8d
140688c14: lea    rdx,[rdi+0x50]
140688c18: mov    ecx,r8d
140688c1b: nop    DWORD PTR [rax+rax*1+0x0]
140688c20: movsx  eax,WORD PTR [rdx]
140688c23: cmp    eax,ebx
140688c25: je     0x140688c39
140688c27: inc    r8d
140688c2a: inc    rcx
140688c2d: add    rdx,0x2
140688c31: cmp    rcx,0x4
140688c35: jl     0x140688c20
140688c37: jmp    0x140688c3f
140688c39: cmp    r8d,0xffffffff
140688c3d: jne    0x140688cac
140688c3f: mov    ecx,0x1
140688c44: lea    rdx,[rdi+0x52]
140688c48: movsx  eax,WORD PTR [rdx]
140688c4b: test   ax,ax
140688c4e: je     0x140688c7e
140688c50: cmp    eax,ebx
140688c52: je     0x140688c7e
140688c54: inc    ecx
140688c56: add    rdx,0x2
140688c5a: cmp    ecx,0x4
140688c5d: jl     0x140688c48
140688c5f: movzx  eax,WORD PTR [rdi+0x54]
140688c63: mov    WORD PTR [rdi+0x52],ax
140688c67: movzx  eax,WORD PTR [rdi+0x56]
140688c6b: mov    WORD PTR [rdi+0x54],ax
140688c6f: mov    WORD PTR [rdi+0x56],bx
140688c73: mov    rbx,QWORD PTR [rsp+0x30]
140688c78: add    rsp,0x20
140688c7c: pop    rdi
140688c7d: ret
140688c7e: mov    eax,ecx
140688c80: mov    WORD PTR [rdi+rax*2+0x50],bx
140688c85: mov    rbx,QWORD PTR [rsp+0x30]
140688c8a: add    rsp,0x20
140688c8e: pop    rdi
140688c8f: ret
140688c90: call   0x14054de20
140688c95: mov    rcx,rax
140688c98: call   0x1405522f0
140688c9d: test   al,al
140688c9f: mov    ecx,0x12
140688ca4: cmove  cx,bx
140688ca8: mov    WORD PTR [rdi+0x50],cx
140688cac: mov    rbx,QWORD PTR [rsp+0x30]
140688cb1: add    rsp,0x20
140688cb5: pop    rdi
140688cb6: ret
