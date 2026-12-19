; 5.63 runtime dump Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin (file offset = RVA, image base 0x140000000)
; objdump -D -b binary -m i386:x86-64 -M intel --adjust-vma=0x140000000 --start-address=0x140686200 --stop-address=0x14068632d
; FillBlankQuickToolSlotsWithStuff counterpart. 5.43: 140cb8bb0
140686200: mov    QWORD PTR [rsp+0x8],rbx
140686205: mov    QWORD PTR [rsp+0x10],rbp
14068620a: mov    QWORD PTR [rsp+0x18],rsi
14068620f: mov    QWORD PTR [rsp+0x20],rdi
140686214: push   r14
140686216: sub    rsp,0x20
14068621a: mov    rbx,QWORD PTR [rcx+0x40]
14068621e: lea    rsi,[rcx+0x50]
140686222: mov    rdi,rcx
140686225: xor    ebp,ebp
140686227: movabs r14,0x7c97d9108c2ad433
   14068622e:	d9 97 7c 
140686231: mov    rbx,QWORD PTR [rbx]
140686234: cmp    WORD PTR [rsi],0x0
140686238: jne    0x140686301
14068623e: cmp    rbx,QWORD PTR [rdi+0x40]
140686242: je     0x140686312
140686248: nop    DWORD PTR [rax+rax*1+0x0]
   14068624f:	00 
140686250: cmp    WORD PTR [rbx+0x10],0xffff
140686255: je     0x1406862e5
14068625b: call   0x140661970
140686260: movsx  r8,WORD PTR [rbx+0x10]
140686265: mov    r9,r8
140686268: lea    r10,[rax+0x8]
14068626c: test   r8w,r8w
140686270: jns    0x140686297
140686272: mov    rcx,QWORD PTR [rax+0x10]
140686276: mov    rax,r14
140686279: sub    rcx,QWORD PTR [r10]
14068627c: imul   rcx
14068627f: sar    rdx,0xa
140686283: mov    rax,rdx
140686286: shr    rax,0x3f
14068628a: add    rdx,rax
14068628d: cmp    r8,rdx
140686290: jb     0x140686297
140686292: xor    r9d,r9d
140686295: jmp    0x1406862a1
140686297: imul   r9,r9,0x838
14068629e: add    r9,QWORD PTR [r10]
1406862a1: mov    eax,DWORD PTR [r9+0x4]
1406862a5: cmp    eax,0x14
1406862a8: je     0x1406862e5
1406862aa: cmp    eax,0x6b
1406862ad: je     0x1406862e5
1406862af: xor    edx,edx
1406862b1: lea    rax,[rdi+0x50]
1406862b5: xor    ecx,ecx
1406862b7: cmp    WORD PTR [rax],r8w
1406862bb: je     0x1406862ce
1406862bd: inc    edx
1406862bf: inc    rcx
1406862c2: add    rax,0x2
1406862c6: cmp    rcx,0x4
1406862ca: jl     0x1406862b7
1406862cc: jmp    0x1406862d3
1406862ce: cmp    edx,0xffffffff
1406862d1: jne    0x1406862e5
1406862d3: mov    eax,DWORD PTR [r9+0x4]
1406862d7: test   eax,eax
1406862d9: je     0x1406862e5
1406862db: cmp    eax,0x1
1406862de: je     0x1406862e5
1406862e0: cmp    eax,0x2c
1406862e3: jne    0x1406862f4
1406862e5: mov    rbx,QWORD PTR [rbx]
1406862e8: cmp    rbx,QWORD PTR [rdi+0x40]
1406862ec: jne    0x140686250
1406862f2: jmp    0x1406862fb
1406862f4: mov    WORD PTR [rsi],r8w
1406862f8: mov    rbx,QWORD PTR [rbx]
1406862fb: cmp    rbx,QWORD PTR [rdi+0x40]
1406862ff: je     0x140686312
140686301: inc    rbp
140686304: add    rsi,0x2
140686308: cmp    rbp,0x4
14068630c: jl     0x140686234
140686312: mov    rbx,QWORD PTR [rsp+0x30]
140686317: mov    rbp,QWORD PTR [rsp+0x38]
14068631c: mov    rsi,QWORD PTR [rsp+0x40]
140686321: mov    rdi,QWORD PTR [rsp+0x48]
140686326: add    rsp,0x20
14068632a: pop    r14
14068632c: ret

; 5.63 runtime dump Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin (file offset = RVA, image base 0x140000000)
; objdump -D -b binary -m i386:x86-64 -M intel --adjust-vma=0x140000000 --start-address=0x140687d60 --stop-address=0x140687e64
; RemoveAnyIllegalQuickTools counterpart. 5.43: 140cba800
140687d60: movzx  r9d,WORD PTR [rcx+0x50]
140687d65: xor    r10d,r10d
140687d68: test   r9w,r9w
140687d6c: je     0x140687d9f
140687d6e: mov    r8,QWORD PTR [rcx+0x40]
140687d72: mov    rax,QWORD PTR [r8]
140687d75: cmp    rax,r8
140687d78: je     0x140687d9a
140687d7a: nop    WORD PTR [rax+rax*1+0x0]
140687d80: cmp    WORD PTR [rax+0x10],r9w
140687d85: lea    rdx,[rax+0x10]
140687d89: je     0x140687d95
140687d8b: mov    rax,QWORD PTR [rax]
140687d8e: cmp    rax,r8
140687d91: jne    0x140687d80
140687d93: jmp    0x140687d9a
140687d95: test   rdx,rdx
140687d98: jne    0x140687d9f
140687d9a: mov    WORD PTR [rcx+0x50],r10w
140687d9f: movzx  r9d,WORD PTR [rcx+0x52]
140687da4: test   r9w,r9w
140687da8: je     0x140687ddf
140687daa: mov    r8,QWORD PTR [rcx+0x40]
140687dae: mov    rax,QWORD PTR [r8]
140687db1: cmp    rax,r8
140687db4: je     0x140687dda
140687db6: data16 nop WORD PTR [rax+rax*1+0x0]
   140687dbd:	00 00 00 
140687dc0: cmp    WORD PTR [rax+0x10],r9w
140687dc5: lea    rdx,[rax+0x10]
140687dc9: je     0x140687dd5
140687dcb: mov    rax,QWORD PTR [rax]
140687dce: cmp    rax,r8
140687dd1: jne    0x140687dc0
140687dd3: jmp    0x140687dda
140687dd5: test   rdx,rdx
140687dd8: jne    0x140687ddf
140687dda: mov    WORD PTR [rcx+0x52],r10w
140687ddf: movzx  r9d,WORD PTR [rcx+0x54]
140687de4: test   r9w,r9w
140687de8: je     0x140687e1f
140687dea: mov    r8,QWORD PTR [rcx+0x40]
140687dee: mov    rax,QWORD PTR [r8]
140687df1: cmp    rax,r8
140687df4: je     0x140687e1a
140687df6: data16 nop WORD PTR [rax+rax*1+0x0]
   140687dfd:	00 00 00 
140687e00: cmp    WORD PTR [rax+0x10],r9w
140687e05: lea    rdx,[rax+0x10]
140687e09: je     0x140687e15
140687e0b: mov    rax,QWORD PTR [rax]
140687e0e: cmp    rax,r8
140687e11: jne    0x140687e00
140687e13: jmp    0x140687e1a
140687e15: test   rdx,rdx
140687e18: jne    0x140687e1f
140687e1a: mov    WORD PTR [rcx+0x54],r10w
140687e1f: movzx  r9d,WORD PTR [rcx+0x56]
140687e24: test   r9w,r9w
140687e28: je     0x140687e63
140687e2a: mov    r8,QWORD PTR [rcx+0x40]
140687e2e: mov    rax,QWORD PTR [r8]
140687e31: cmp    rax,r8
140687e34: je     0x140687e5e
140687e36: data16 nop WORD PTR [rax+rax*1+0x0]
   140687e3d:	00 00 00 
140687e40: cmp    WORD PTR [rax+0x10],r9w
140687e45: lea    rdx,[rax+0x10]
140687e49: je     0x140687e59
140687e4b: mov    rax,QWORD PTR [rax]
140687e4e: cmp    rax,r8
140687e51: jne    0x140687e40
140687e53: mov    WORD PTR [rcx+0x56],r10w
140687e58: ret
140687e59: test   rdx,rdx
140687e5c: jne    0x140687e63
140687e5e: mov    WORD PTR [rcx+0x56],r10w
140687e63: ret

; 5.63 runtime dump Growtopia-5.63-runtime-20261217T153153340Z.analysis.bin (file offset = RVA, image base 0x140000000)
; objdump -D -b binary -m i386:x86-64 -M intel --adjust-vma=0x140000000 --start-address=0x140687f00 --stop-address=0x140688010
; PlayerItems::RemoveItem head: emptied stack clears matching quick slots +0x50..+0x56
140687f00: mov    QWORD PTR [rsp+0x10],rbx
140687f05: mov    QWORD PTR [rsp+0x18],rsi
140687f0a: mov    QWORD PTR [rsp+0x20],rdi
140687f0f: push   r14
140687f11: sub    rsp,0x20
140687f15: mov    rdi,rcx
140687f18: mov    r14d,r8d
140687f1b: mov    ecx,edx
140687f1d: mov    ebx,edx
140687f1f: call   0x140668800
140687f24: test   al,al
140687f26: jne    0x140687f54
140687f28: mov    BYTE PTR [rdi+0x70],0x1
140687f2c: mov    rdx,QWORD PTR [rdi+0x40]
140687f30: mov    rax,QWORD PTR [rdx]
140687f33: cmp    rax,rdx
140687f36: je     0x140687f54
140687f38: nop    DWORD PTR [rax+rax*1+0x0]
   140687f3f:	00 
140687f40: movsx  ecx,WORD PTR [rax+0x10]
140687f44: lea    rsi,[rax+0x10]
140687f48: cmp    ecx,ebx
140687f4a: je     0x140687f6c
140687f4c: mov    rax,QWORD PTR [rax]
140687f4f: cmp    rax,rdx
140687f52: jne    0x140687f40
140687f54: xor    eax,eax
140687f56: mov    rbx,QWORD PTR [rsp+0x38]
140687f5b: mov    rsi,QWORD PTR [rsp+0x40]
140687f60: mov    rdi,QWORD PTR [rsp+0x48]
140687f65: add    rsp,0x20
140687f69: pop    r14
140687f6b: ret
140687f6c: test   rsi,rsi
140687f6f: je     0x140687f54
140687f71: movzx  ecx,BYTE PTR [rsi+0x2]
140687f75: cmp    ecx,r14d
140687f78: mov    QWORD PTR [rsp+0x30],rbp
140687f7d: jns    0x140687f9a
140687f7f: mov    r8d,ebx
140687f82: lea    rcx,[rip+0xfdcf17]        # 0x141664ea0
140687f89: mov    edx,r14d
140687f8c: call   0x140c39b70
140687f91: movzx  r14d,BYTE PTR [rsi+0x2]
140687f96: movzx  ecx,r14b
140687f9a: movzx  ebp,cl
140687f9d: sub    ebp,r14d
140687fa0: jne    0x140688034
140687fa6: mov    rdx,QWORD PTR [rdi+0x40]
140687faa: mov    rcx,QWORD PTR [rdx]
140687fad: cmp    rcx,rdx
140687fb0: je     0x140688038
140687fb6: movsx  eax,WORD PTR [rcx+0x10]
140687fba: cmp    eax,ebx
140687fbc: je     0x140687fcf
140687fbe: mov    rcx,QWORD PTR [rcx]
140687fc1: cmp    rcx,rdx
140687fc4: jne    0x140687fb6
140687fc6: mov    eax,ebp
140687fc8: mov    rbp,QWORD PTR [rsp+0x30]
140687fcd: jmp    0x140687f56
140687fcf: movsx  eax,WORD PTR [rdi+0x50]
140687fd3: xor    edx,edx
140687fd5: cmp    eax,ebx
140687fd7: jne    0x140687fdd
140687fd9: mov    WORD PTR [rdi+0x50],dx
140687fdd: movsx  eax,WORD PTR [rdi+0x52]
140687fe1: cmp    eax,ebx
140687fe3: jne    0x140687fe9
140687fe5: mov    WORD PTR [rdi+0x52],dx
140687fe9: movsx  eax,WORD PTR [rdi+0x54]
140687fed: cmp    eax,ebx
140687fef: jne    0x140687ff5
140687ff1: mov    WORD PTR [rdi+0x54],dx
140687ff5: movsx  eax,WORD PTR [rdi+0x56]
140687ff9: cmp    eax,ebx
140687ffb: jne    0x140688001
140687ffd: mov    WORD PTR [rdi+0x56],dx
140688001: mov    rdx,QWORD PTR [rcx+0x8]
140688005: mov    rax,QWORD PTR [rcx]
140688008: mov    QWORD PTR [rdx],rax
14068800b: mov    rdx,QWORD PTR [rcx]
14068800e: mov    rax,QWORD PTR [rcx+0x8]
