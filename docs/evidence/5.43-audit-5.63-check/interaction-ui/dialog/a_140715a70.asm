   140715a70:mov    rax,rsp
   140715a73:push   rbp
   140715a74:push   rbx
   140715a75:push   rsi
   140715a76:push   rdi
   140715a77:push   r12
   140715a79:push   r13
   140715a7b:push   r14
   140715a7d:push   r15
   140715a7f:lea    rbp,[rax-0x238]
   140715a86:sub    rsp,0x2f8
   140715a8d:movaps XMMWORD PTR [rax-0x58],xmm6
   140715a91:movaps XMMWORD PTR [rax-0x68],xmm7
   140715a95:mov    rax,QWORD PTR [rip+0x13561e4]        # 0x141a6bc80
   140715a9c:xor    rax,rsp
   140715a9f:mov    QWORD PTR [rbp+0x1c0],rax
   140715aa6:mov    r14,r9
   140715aa9:mov    rbx,r8
   140715aac:mov    r12,rdx
   140715aaf:mov    r13,rcx
   140715ab2:mov    QWORD PTR [rsp+0x78],rcx
   140715ab7:mov    QWORD PTR [rbp+0xf0],r9
   140715abe:mov    r15,QWORD PTR [rbp+0x260]
   140715ac5:mov    QWORD PTR [rbp+0xf8],r15
   140715acc:mov    eax,DWORD PTR [rbp+0x270]
   140715ad2:mov    DWORD PTR [rbp-0x60],eax
   140715ad5:mov    rdi,QWORD PTR [rbp+0x278]
   140715adc:mov    rax,QWORD PTR [rbp+0x280]
   140715ae3:mov    QWORD PTR [rbp-0x78],rax
   140715ae7:mov    rax,QWORD PTR [rbp+0x290]
   140715aee:mov    QWORD PTR [rbp-0x40],rax
   140715af2:mov    rdx,QWORD PTR [rbp+0x298]
   140715af9:xor    esi,esi
   140715afb:mov    r9b,0x3a
   140715afe:mov    r8b,0x3b
   140715b01:lea    rcx,[rbp+0x70]
   140715b05:call   0x140d13910
   140715b0a:nop
   140715b0b:lea    rcx,[rbp+0x70]
   140715b0f:call   0x140746d10
   140715b14:test   al,al
   140715b16:je     0x14071664e
   140715b1c:test   r12,r12
   140715b1f:je     0x14071664e
   140715b25:movss  xmm0,DWORD PTR [r12+0x4]
   140715b2c:addss  xmm0,DWORD PTR [rip+0xe15000]        # 0x14152ab34
   140715b34:movss  DWORD PTR [r12+0x4],xmm0
   140715b3b:xorps  xmm0,xmm0
   140715b3e:movups XMMWORD PTR [rbp+0x128],xmm0
   140715b45:movdqa xmm6,XMMWORD PTR [rip+0xe96003]        # 0x1415abb50
   140715b4d:movdqu XMMWORD PTR [rbp+0x138],xmm6
   140715b55:mov    WORD PTR [rbp+0x128],0xa
   140715b5e:movups XMMWORD PTR [rbp+0x100],xmm0
   140715b65:movdqa xmm7,XMMWORD PTR [rip+0xe9ae13]        # 0x1415b0980
   140715b6d:movdqu XMMWORD PTR [rbp+0x110],xmm7
   140715b75:mov    DWORD PTR [rbp+0x100],0x3e52433c
   140715b7f:mov    BYTE PTR [rbp+0x104],sil
   140715b86:mov    r8,r14
   140715b89:lea    rdx,[rbp+0x128]
   140715b90:lea    rcx,[rbp+0x100]
   140715b97:call   0x140d13050
   140715b9c:nop
   140715b9d:mov    rdx,QWORD PTR [rbp+0x118]
   140715ba4:cmp    rdx,0xf
   140715ba8:jbe    0x140715bee
   140715baa:inc    rdx
   140715bad:mov    rcx,QWORD PTR [rbp+0x100]
   140715bb4:mov    rax,rcx
   140715bb7:cmp    rdx,0x1000
   140715bbe:jb     0x140715bd9
   140715bc0:add    rdx,0x27
   140715bc4:mov    rcx,QWORD PTR [rcx-0x8]
   140715bc8:sub    rax,rcx
   140715bcb:sub    rax,0x8
   140715bcf:cmp    rax,0x1f
   140715bd3:ja     0x1407166c1
   140715bd9:call   0x1411fdd5c
   140715bde:movdqa xmm7,XMMWORD PTR [rip+0xe9ad9a]        # 0x1415b0980
   140715be6:movdqa xmm6,XMMWORD PTR [rip+0xe95f62]        # 0x1415abb50
   140715bee:movdqa xmm0,XMMWORD PTR [rip+0xe1515a]        # 0x14152ad50
   140715bf6:movdqu XMMWORD PTR [rbp+0x110],xmm0
   140715bfe:mov    BYTE PTR [rbp+0x100],0x0
   140715c05:mov    rdx,QWORD PTR [rbp+0x140]
   140715c0c:cmp    rdx,0xf
   140715c10:jbe    0x140715c56
   140715c12:inc    rdx
   140715c15:mov    rcx,QWORD PTR [rbp+0x128]
   140715c1c:mov    rax,rcx
   140715c1f:cmp    rdx,0x1000
   140715c26:jb     0x140715c41
   140715c28:add    rdx,0x27
   140715c2c:mov    rcx,QWORD PTR [rcx-0x8]
   140715c30:sub    rax,rcx
   140715c33:sub    rax,0x8
   140715c37:cmp    rax,0x1f
   140715c3b:ja     0x1407166d6
   140715c41:call   0x1411fdd5c
   140715c46:movdqa xmm7,XMMWORD PTR [rip+0xe9ad32]        # 0x1415b0980
   140715c4e:movdqa xmm6,XMMWORD PTR [rip+0xe95efa]        # 0x1415abb50
   140715c56:xorps  xmm0,xmm0
   140715c59:movups XMMWORD PTR [rbp+0x128],xmm0
   140715c60:movdqu XMMWORD PTR [rbp+0x138],xmm6
   140715c68:mov    WORD PTR [rbp+0x128],0xa
   140715c71:movups XMMWORD PTR [rbp+0x100],xmm0
   140715c78:movdqu XMMWORD PTR [rbp+0x110],xmm7
   140715c80:mov    DWORD PTR [rbp+0x100],0x3e52433c
   140715c8a:mov    BYTE PTR [rbp+0x104],0x0
   140715c91:mov    r8,r15
   140715c94:lea    rdx,[rbp+0x128]
   140715c9b:lea    rcx,[rbp+0x100]
   140715ca2:call   0x140d13050
   140715ca7:nop
   140715ca8:mov    rdx,QWORD PTR [rbp+0x118]
   140715caf:cmp    rdx,0xf
   140715cb3:jbe    0x140715ce9
   140715cb5:inc    rdx
   140715cb8:mov    rcx,QWORD PTR [rbp+0x100]
   140715cbf:mov    rax,rcx
   140715cc2:cmp    rdx,0x1000
   140715cc9:jb     0x140715ce4
   140715ccb:add    rdx,0x27
   140715ccf:mov    rcx,QWORD PTR [rcx-0x8]
   140715cd3:sub    rax,rcx
   140715cd6:sub    rax,0x8
   140715cda:cmp    rax,0x1f
   140715cde:ja     0x1407166eb
   140715ce4:call   0x1411fdd5c
   140715ce9:movdqa xmm0,XMMWORD PTR [rip+0xe1505f]        # 0x14152ad50
   140715cf1:movdqu XMMWORD PTR [rbp+0x110],xmm0
   140715cf9:mov    BYTE PTR [rbp+0x100],0x0
   140715d00:mov    rdx,QWORD PTR [rbp+0x140]
   140715d07:cmp    rdx,0xf
   140715d0b:jbe    0x140715d41
   140715d0d:inc    rdx
   140715d10:mov    rcx,QWORD PTR [rbp+0x128]
   140715d17:mov    rax,rcx
   140715d1a:cmp    rdx,0x1000
   140715d21:jb     0x140715d3c
   140715d23:add    rdx,0x27
   140715d27:mov    rcx,QWORD PTR [rcx-0x8]
   140715d2b:sub    rax,rcx
   140715d2e:sub    rax,0x8
   140715d32:cmp    rax,0x1f
   140715d36:ja     0x140716700
   140715d3c:call   0x1411fdd5c
   140715d41:movss  xmm2,DWORD PTR [rip+0xe14e1f]        # 0x14152ab68
   140715d49:lea    rdx,[rsp+0x64]
   140715d4e:lea    rcx,[rsp+0x60]
   140715d53:call   0x140c70770
   140715d58:movss  xmm2,DWORD PTR [rip+0xe75e64]        # 0x14158bbc4
   140715d60:lea    rdx,[rbp-0x7c]
   140715d64:lea    rcx,[rbp-0x80]
   140715d68:call   0x140c70770
   140715d6d:call   0x1403949d0
   140715d72:movsxd rcx,DWORD PTR [rsp+0x60]
   140715d77:imul   rdx,rcx,0x178
   140715d7e:add    rdx,0x358
   140715d85:add    rax,rdx
   140715d88:je     0x14071664e
   140715d8e:call   0x1403949d0
   140715d93:movsxd rcx,DWORD PTR [rbp-0x80]
   140715d97:imul   rdx,rcx,0x178
   140715d9e:add    rdx,0x358
   140715da5:add    rax,rdx
   140715da8:je     0x14071664e
   140715dae:mov    QWORD PTR [rsp+0x68],0x0
   140715db7:mov    QWORD PTR [rbp-0x70],0x0
   140715dbf:call   0x1403949d0
   140715dc4:movsxd rcx,DWORD PTR [rsp+0x60]
   140715dc9:imul   rcx,rcx,0x178
   140715dd0:add    rcx,0x358
   140715dd7:add    rcx,rax
   140715dda:lea    rax,[rsp+0x68]
   140715ddf:mov    QWORD PTR [rsp+0x28],rax
   140715de4:movss  xmm0,DWORD PTR [rsp+0x64]
   140715dea:movss  DWORD PTR [rsp+0x20],xmm0
   140715df0:xor    r9d,r9d
   140715df3:mov    r8,r14
   140715df6:mov    rdx,rbx
   140715df9:call   0x1407a2500
   140715dfe:call   0x1403949d0
   140715e03:movsxd rcx,DWORD PTR [rbp-0x80]
   140715e07:imul   rcx,rcx,0x178
   140715e0e:add    rcx,0x358
   140715e15:add    rcx,rax
   140715e18:lea    rax,[rbp-0x70]
   140715e1c:mov    QWORD PTR [rsp+0x28],rax
   140715e21:movss  xmm0,DWORD PTR [rbp-0x7c]
   140715e26:movss  DWORD PTR [rsp+0x20],xmm0
   140715e2c:xor    r9d,r9d
   140715e2f:mov    r8,r15
   140715e32:mov    rdx,rbx
   140715e35:call   0x1407a2500
   140715e3a:movss  xmm1,DWORD PTR [rbp-0x70]
   140715e3f:movss  xmm0,DWORD PTR [rsp+0x68]
   140715e45:comiss xmm0,xmm1
   140715e48:ja     0x140715e50
   140715e4a:movss  DWORD PTR [rsp+0x68],xmm1
   140715e50:movss  xmm0,DWORD PTR [rsp+0x6c]
   140715e56:addss  xmm0,DWORD PTR [rbp-0x6c]
   140715e5b:movss  DWORD PTR [rsp+0x6c],xmm0
   140715e61:movss  xmm1,DWORD PTR [r12]
   140715e67:movss  xmm2,DWORD PTR [r12+0x4]
   140715e6e:movss  DWORD PTR [rsp+0x74],xmm2
   140715e74:movss  xmm6,DWORD PTR [rip+0xe14ccc]        # 0x14152ab48
   140715e7c:movzx  esi,BYTE PTR [rbp+0x268]
   140715e83:cmp    sil,0x5
   140715e87:jne    0x140715e97
   140715e89:movss  xmm1,DWORD PTR [rbx]
   140715e8d:mulss  xmm1,DWORD PTR [rip+0xe14c67]        # 0x14152aafc
   140715e95:jmp    0x140715e9b
   140715e97:addss  xmm1,xmm6
   140715e9b:movss  DWORD PTR [rsp+0x70],xmm1
   140715ea1:movss  DWORD PTR [rbp-0x58],xmm1
   140715ea6:movss  DWORD PTR [rbp-0x54],xmm2
   140715eab:mov    DWORD PTR [rsp+0x20],0x0
   140715eb3:lea    r9,[rbp-0x58]
   140715eb7:mov    r8,r13
   140715eba:mov    rdx,QWORD PTR [rbp-0x78]
   140715ebe:mov    rcx,rdi
   140715ec1:call   0x14074b770
   140715ec6:mov    rdi,rax
   140715ec9:test   rax,rax
   140715ecc:je     0x14071664e
   140715ed2:call   0x140394930
   140715ed7:movss  xmm7,DWORD PTR [rsp+0x68]
   140715edd:addss  xmm7,xmm6
   140715ee1:movss  xmm6,DWORD PTR [rbx]
   140715ee5:movsxd rcx,DWORD PTR [rsp+0x60]
   140715eea:imul   rcx,rcx,0x178
   140715ef1:add    rcx,0x358
   140715ef8:add    rcx,rax
   140715efb:movss  xmm1,DWORD PTR [rsp+0x64]
   140715f01:call   0x1407a0a50
   140715f06:subss  xmm6,xmm0
   140715f0a:comiss xmm6,xmm7
   140715f0d:ja     0x140715f3d
   140715f0f:call   0x140394930
   140715f14:movss  xmm7,DWORD PTR [rbx]
   140715f18:movsxd rcx,DWORD PTR [rsp+0x60]
   140715f1d:imul   rcx,rcx,0x178
   140715f24:add    rcx,0x358
   140715f2b:add    rcx,rax
   140715f2e:movss  xmm1,DWORD PTR [rsp+0x64]
   140715f34:call   0x1407a0a50
   140715f39:subss  xmm7,xmm0
   140715f3d:movss  DWORD PTR [rsp+0x68],xmm7
   140715f43:movss  DWORD PTR [rbx],xmm7
   140715f47:movss  xmm0,DWORD PTR [rsp+0x6c]
   140715f4d:movss  DWORD PTR [rbx+0x4],xmm0
   140715f52:lea    rax,[rbp-0x10]
   140715f56:mov    QWORD PTR [rbp-0x68],rax
   140715f5a:xorps  xmm0,xmm0
   140715f5d:movups XMMWORD PTR [rbp-0x10],xmm0
   140715f61:xor    ebx,ebx
   140715f63:mov    QWORD PTR [rbp+0x0],rbx
   140715f67:mov    QWORD PTR [rbp+0x8],0xf
   140715f6f:mov    BYTE PTR [rbp-0x10],bl
   140715f72:lea    rax,[rbp+0x10]
   140715f76:mov    QWORD PTR [rbp-0x48],rax
   140715f7a:movups XMMWORD PTR [rbp+0x10],xmm0
   140715f7e:mov    QWORD PTR [rbp+0x20],rbx
   140715f82:mov    QWORD PTR [rbp+0x28],0xf
   140715f8a:mov    BYTE PTR [rbp+0x10],bl
   140715f8d:lea    rax,[rbp+0xb0]
   140715f94:mov    QWORD PTR [rbp-0x50],rax
   140715f98:mov    rdx,r14
   140715f9b:lea    rcx,[rbp+0xb0]
   140715fa2:call   0x140045e70
   140715fa7:mov    rdx,rax
   140715faa:mov    rcx,QWORD PTR [rsp+0x68]
   140715faf:mov    QWORD PTR [rbp-0x38],rcx
   140715fb3:mov    rcx,QWORD PTR [rsp+0x70]
   140715fb8:mov    QWORD PTR [rbp-0x50],rcx
   140715fbc:xorps  xmm0,xmm0
   140715fbf:movups XMMWORD PTR [rbp-0x30],xmm0
   140715fc3:mov    QWORD PTR [rbp-0x20],0x5
   140715fcb:mov    QWORD PTR [rbp-0x18],0xf
   140715fd3:mov    ecx,DWORD PTR [rip+0xe977ff]        # 0x1415ad7d8
   140715fd9:mov    DWORD PTR [rbp-0x30],ecx
   140715fdc:movzx  eax,BYTE PTR [rip+0xe977f9]        # 0x1415ad7dc
   140715fe3:mov    BYTE PTR [rbp-0x2c],al
   140715fe6:mov    BYTE PTR [rbp-0x2b],bl
   140715fe9:mov    BYTE PTR [rsp+0x50],bl
   140715fed:lea    rax,[rbp-0x10]
   140715ff1:mov    QWORD PTR [rsp+0x48],rax
   140715ff6:mov    BYTE PTR [rsp+0x40],bl
   140715ffa:lea    rax,[rbp+0x10]
   140715ffe:mov    QWORD PTR [rsp+0x38],rax
   140716003:mov    BYTE PTR [rsp+0x30],bl
   140716007:movss  xmm6,DWORD PTR [rip+0xe14af9]        # 0x14152ab08
   14071600f:movss  DWORD PTR [rsp+0x28],xmm6
   140716015:mov    QWORD PTR [rsp+0x20],rdx
   14071601a:lea    r9,[rbp-0x38]
   14071601e:lea    r8,[rbp-0x50]
   140716022:lea    rdx,[rbp-0x30]
   140716026:mov    rcx,r13
   140716029:call   0x140c6a8e0
   14071602e:mov    r13,rax
   140716031:test   rax,rax
   140716034:je     0x140716158
   14071603a:movss  xmm2,DWORD PTR [rsp+0x64]
   140716040:mov    edx,DWORD PTR [rsp+0x60]
   140716044:mov    rcx,rax
   140716047:call   0x140c7bf00
   14071604c:movzx  edx,sil
   140716050:mov    rcx,r13
   140716053:call   0x140c770d0
   140716058:lea    rax,[rbp+0x30]
   14071605c:mov    QWORD PTR [rbp-0x78],rax
   140716060:xorps  xmm0,xmm0
   140716063:movups XMMWORD PTR [rbp+0x30],xmm0
   140716067:mov    QWORD PTR [rbp+0x40],rbx
   14071606b:mov    QWORD PTR [rbp+0x48],0xf
   140716073:mov    BYTE PTR [rbp+0x30],bl
   140716076:lea    rax,[rbp+0x50]
   14071607a:mov    QWORD PTR [rbp+0x100],rax
   140716081:movups XMMWORD PTR [rbp+0x50],xmm0
   140716085:mov    QWORD PTR [rbp+0x60],rbx
   140716089:mov    QWORD PTR [rbp+0x68],0xf
   140716091:mov    BYTE PTR [rbp+0x50],bl
   140716094:lea    rax,[rbp+0xd0]
   14071609b:mov    QWORD PTR [rbp-0x68],rax
   14071609f:mov    rdx,r15
   1407160a2:lea    rcx,[rbp+0xd0]
   1407160a9:call   0x140045e70
   1407160ae:mov    rdx,rax
   1407160b1:mov    rcx,QWORD PTR [rsp+0x68]
   1407160b6:mov    QWORD PTR [rbp-0x48],rcx
   1407160ba:mov    rcx,QWORD PTR [rsp+0x70]
   1407160bf:mov    QWORD PTR [rbp-0x68],rcx
   1407160c3:xorps  xmm0,xmm0
   1407160c6:movups XMMWORD PTR [rbp+0x128],xmm0
   1407160cd:mov    QWORD PTR [rbp+0x138],0x5
   1407160d8:mov    QWORD PTR [rbp+0x140],0xf
   1407160e3:mov    ecx,DWORD PTR [rip+0xe976ef]        # 0x1415ad7d8
   1407160e9:mov    DWORD PTR [rbp+0x128],ecx
   1407160ef:movzx  eax,BYTE PTR [rip+0xe976e6]        # 0x1415ad7dc
   1407160f6:mov    BYTE PTR [rbp+0x12c],al
   1407160fc:mov    BYTE PTR [rbp+0x12d],bl
   140716102:mov    BYTE PTR [rsp+0x50],bl
   140716106:lea    rax,[rbp+0x30]
   14071610a:mov    QWORD PTR [rsp+0x48],rax
   14071610f:mov    BYTE PTR [rsp+0x40],bl
   140716113:lea    rax,[rbp+0x50]
   140716117:mov    QWORD PTR [rsp+0x38],rax
   14071611c:mov    BYTE PTR [rsp+0x30],bl
   140716120:movss  DWORD PTR [rsp+0x28],xmm6
   140716126:mov    QWORD PTR [rsp+0x20],rdx
   14071612b:lea    r9,[rbp-0x48]
   14071612f:lea    r8,[rbp-0x68]
   140716133:lea    rdx,[rbp+0x128]
   14071613a:mov    rcx,QWORD PTR [rsp+0x78]
   14071613f:call   0x140c6a8e0
   140716144:mov    rbx,rax
   140716147:mov    QWORD PTR [rbp-0x78],rax
   14071614b:test   rax,rax
   14071614e:jne    0x140716165
   140716150:mov    rcx,r13
   140716153:call   0x140c5ca40
   140716158:mov    rcx,rdi
   14071615b:call   0x140c5ca40
   140716160:jmp    0x14071664e
   140716165:movss  xmm2,DWORD PTR [rbp-0x7c]
   14071616a:mov    edx,DWORD PTR [rbp-0x80]
   14071616d:mov    rcx,rbx
   140716170:call   0x140c7bf00
   140716175:movzx  edx,sil
   140716179:mov    rcx,rbx
   14071617c:call   0x140c770d0
   140716181:call   0x140394930
   140716186:movsxd rcx,DWORD PTR [rsp+0x60]
   14071618b:imul   rbx,rcx,0x178
   140716192:add    rbx,rax
   140716195:movss  xmm7,DWORD PTR [rsp+0x64]
   14071619b:call   0x140394930
   1407161a0:movsxd rdx,DWORD PTR [rbp-0x80]
   1407161a4:imul   rcx,rdx,0x178
   1407161ab:add    rcx,0x358
   1407161b2:add    rcx,rax
   1407161b5:movss  xmm1,DWORD PTR [rbp-0x7c]
   1407161ba:call   0x1407a0a50
   1407161bf:movaps xmm6,xmm0
   1407161c2:movaps xmm1,xmm7
   1407161c5:lea    rcx,[rbx+0x358]
   1407161cc:call   0x1407a0a50
   1407161d1:addss  xmm6,xmm0
   1407161d5:mov    DWORD PTR [rsp+0x78],0x44800000
   1407161dd:movss  DWORD PTR [rsp+0x7c],xmm6
   1407161e3:xor    r9d,r9d
   1407161e6:mov    r8b,0x1
   1407161e9:lea    rdx,[rsp+0x78]
   1407161ee:mov    rcx,rdi
   1407161f1:call   0x140c6dc70
   1407161f6:mov    rdx,rdi
   1407161f9:lea    rcx,[rbp+0x100]
   140716200:call   0x140c71580
   140716205:movss  xmm0,DWORD PTR [rsp+0x70]
   14071620b:addss  xmm0,DWORD PTR [rax]
   14071620f:movss  DWORD PTR [rsp+0x70],xmm0
   140716215:movss  xmm0,DWORD PTR [rip+0xe1493b]        # 0x14152ab58
   14071621d:call   0x140d0fb50
   140716222:movss  xmm1,DWORD PTR [rsp+0x70]
   140716228:addss  xmm1,xmm0
   14071622c:movss  DWORD PTR [rsp+0x70],xmm1
   140716232:lea    rdx,[rsp+0x70]
   140716237:mov    rcx,r13
   14071623a:call   0x140c78ea0
   14071623f:call   0x140394930
   140716244:movsxd rcx,DWORD PTR [rsp+0x60]
   140716249:imul   rcx,rcx,0x178
   140716250:add    rcx,0x358
   140716257:add    rcx,rax
   14071625a:movss  xmm1,DWORD PTR [rsp+0x64]
   140716260:call   0x1407a0a50
   140716265:movss  xmm1,DWORD PTR [rsp+0x74]
   14071626b:addss  xmm1,xmm0
   14071626f:movss  DWORD PTR [rsp+0x74],xmm1
   140716275:lea    rdx,[rsp+0x70]
   14071627a:mov    rsi,QWORD PTR [rbp-0x78]
   14071627e:mov    rcx,rsi
   140716281:call   0x140c78ea0
   140716286:cmp    BYTE PTR [rbp+0x288],0x0
   14071628d:je     0x140716618
   140716293:mov    edx,DWORD PTR [rbp-0x60]
   140716296:lea    rcx,[rbp+0x148]
   14071629d:call   0x14014f720
   1407162a2:nop
   1407162a3:mov    r9d,0x8
   1407162a9:lea    r8,[rip+0xf51960]        # 0x141667c10
   1407162b0:xor    edx,edx
   1407162b2:mov    rcx,rax
   1407162b5:call   0x1403a0de0
   1407162ba:xorps  xmm0,xmm0
   1407162bd:movups XMMWORD PTR [rbp+0x100],xmm0
   1407162c4:xor    ebx,ebx
   1407162c6:mov    QWORD PTR [rbp+0x110],rbx
   1407162cd:mov    QWORD PTR [rbp+0x118],rbx
   1407162d4:movups xmm0,XMMWORD PTR [rax]
   1407162d7:movups XMMWORD PTR [rbp+0x100],xmm0
   1407162de:movups xmm1,XMMWORD PTR [rax+0x10]
   1407162e2:movups XMMWORD PTR [rbp+0x110],xmm1
   1407162e9:mov    QWORD PTR [rax+0x10],rbx
   1407162ed:mov    QWORD PTR [rax+0x18],0xf
   1407162f5:mov    BYTE PTR [rax],bl
   1407162f7:lea    rdx,[rbp+0x100]
   1407162fe:mov    rcx,rdi
   140716301:call   0x140c5c9e0
   140716306:nop
   140716307:mov    rdx,QWORD PTR [rbp+0x160]
   14071630e:cmp    rdx,0xf
   140716312:jbe    0x140716348
   140716314:inc    rdx
   140716317:mov    rcx,QWORD PTR [rbp+0x148]
   14071631e:mov    rax,rcx
   140716321:cmp    rdx,0x1000
   140716328:jb     0x140716343
   14071632a:add    rdx,0x27
   14071632e:mov    rcx,QWORD PTR [rcx-0x8]
   140716332:sub    rax,rcx
   140716335:sub    rax,0x8
   140716339:cmp    rax,0x1f
   14071633d:ja     0x140716715
   140716343:call   0x1411fdd5c
   140716348:mov    ecx,0x100
   14071634d:call   0x1411fdd20
   140716352:mov    QWORD PTR [rbp+0x100],rax
   140716359:test   rax,rax
   14071635c:je     0x140716368
   14071635e:mov    rcx,rax
   140716361:call   0x140cbfd00
   140716366:jmp    0x14071636b
   140716368:mov    rax,rbx
   14071636b:mov    QWORD PTR [rbp+0x100],rbx
   140716372:mov    QWORD PTR [rsp+0x78],rax
   140716377:lea    rdx,[rsp+0x78]
   14071637c:mov    rcx,rdi
   14071637f:call   0x140c59130
   140716384:nop
   140716385:mov    ecx,0x160
   14071638a:call   0x1411fdd20
   14071638f:mov    QWORD PTR [rbp+0x100],rax
   140716396:test   rax,rax
   140716399:je     0x1407163a5
   14071639b:mov    rcx,rax
   14071639e:call   0x140c48050
   1407163a3:jmp    0x1407163a8
   1407163a5:mov    rax,rbx
   1407163a8:mov    QWORD PTR [rbp+0x100],rbx
   1407163af:mov    QWORD PTR [rsp+0x78],rax
   1407163b4:lea    rdx,[rsp+0x78]
   1407163b9:mov    rcx,rdi
   1407163bc:call   0x140c59130
   1407163c1:nop
   1407163c2:xorps  xmm0,xmm0
   1407163c5:movups XMMWORD PTR [rbp+0x148],xmm0
   1407163cc:xorps  xmm1,xmm1
   1407163cf:movdqu XMMWORD PTR [rbp+0x158],xmm1
   1407163d7:mov    ecx,0x20
   1407163dc:call   0x140041e90
   1407163e1:mov    QWORD PTR [rbp+0x148],rax
   1407163e8:movdqa xmm0,XMMWORD PTR [rip+0xe95850]        # 0x1415abc40
   1407163f0:movdqu XMMWORD PTR [rbp+0x158],xmm0
   1407163f8:movups xmm0,XMMWORD PTR [rip+0xee5971]        # 0x1415fbd70
   1407163ff:movups XMMWORD PTR [rax],xmm0
   140716402:mov    BYTE PTR [rax+0x10],0x0
   140716406:lea    rcx,[rdi+0x118]
   14071640d:lea    rdx,[rbp+0x148]
   140716414:call   0x140ce9e30
   140716419:mov    rbx,rax
   14071641c:xorps  xmm0,xmm0
   14071641f:movdqa XMMWORD PTR [rbp+0x170],xmm0
   140716427:xor    eax,eax
   140716429:mov    QWORD PTR [rbp+0x180],rax
   140716430:mov    QWORD PTR [rbp+0x190],rax
   140716437:lea    rax,[rip+0x2caf2]        # 0x140742f30
   14071643e:mov    QWORD PTR [rbp+0x108],rax
   140716445:lea    rcx,[rip+0xed7984]        # 0x1415eddd0
   14071644c:or     rcx,0x1
   140716450:mov    QWORD PTR [rbp+0x100],rcx
   140716457:lea    rdx,[rbp+0x190]
   14071645e:lea    rcx,[rbp+0x100]
   140716465:call   0x14048cad0
   14071646a:nop
   14071646b:mov    rax,QWORD PTR [rbp+0x100]
   140716472:test   rax,rax
   140716475:je     0x14071649f
   140716477:test   al,0x1
   140716479:jne    0x14071649f
   14071647b:and    rax,0xfffffffffffffffe
   14071647f:mov    r9,QWORD PTR [rax]
   140716482:test   r9,r9
   140716485:je     0x14071649f
   140716487:mov    r8d,0x2
   14071648d:lea    rdx,[rbp+0x108]
   140716494:lea    rcx,[rbp+0x108]
   14071649b:call   r9
   14071649e:nop
   14071649f:xor    r9d,r9d
   1407164a2:lea    r8,[rbp+0x170]
   1407164a9:lea    rdx,[rbp+0x100]
   1407164b0:mov    rcx,QWORD PTR [rbx+0x10]
   1407164b4:call   0x14039fda0
   1407164b9:mov    rcx,QWORD PTR [rbp+0x108]
   1407164c0:test   rcx,rcx
   1407164c3:je     0x1407164db
   1407164c5:mov    eax,0xffffffff
   1407164ca:lock xadd DWORD PTR [rcx+0xc],eax
   1407164cf:cmp    eax,0x1
   1407164d2:jne    0x1407164db
   1407164d4:mov    rax,QWORD PTR [rcx]
   1407164d7:call   QWORD PTR [rax+0x10]
   1407164da:nop
   1407164db:mov    rax,QWORD PTR [rbp+0x190]
   1407164e2:test   rax,rax
   1407164e5:je     0x140716519
   1407164e7:test   al,0x1
   1407164e9:jne    0x14071650e
   1407164eb:and    rax,0xfffffffffffffffe
   1407164ef:mov    r9,QWORD PTR [rax]
   1407164f2:test   r9,r9
   1407164f5:je     0x14071650e
   1407164f7:mov    r8d,0x2
   1407164fd:lea    rdx,[rbp+0x198]
   140716504:lea    rcx,[rbp+0x198]
   14071650b:call   r9
   14071650e:mov    QWORD PTR [rbp+0x190],0x0
   140716519:mov    rbx,QWORD PTR [rbp+0x170]
   140716520:test   rbx,rbx
   140716523:je     0x1407165c1
   140716529:mov    rsi,QWORD PTR [rbp+0x178]
   140716530:cmp    rbx,rsi
   140716533:je     0x14071654d
   140716535:mov    rcx,rbx
   140716538:call   0x140249c70
   14071653d:add    rbx,0x18
   140716541:cmp    rbx,rsi
   140716544:jne    0x140716535
   140716546:mov    rbx,QWORD PTR [rbp+0x170]
   14071654d:mov    rcx,QWORD PTR [rbp+0x180]
   140716554:sub    rcx,rbx
   140716557:movabs rax,0x2aaaaaaaaaaaaaab
   140716561:imul   rcx
   140716564:sar    rdx,0x2
   140716568:mov    rax,rdx
   14071656b:shr    rax,0x3f
   14071656f:add    rdx,rax
   140716572:lea    rdx,[rdx+rdx*2]
   140716576:shl    rdx,0x3
   14071657a:mov    rax,rbx
   14071657d:cmp    rdx,0x1000
   140716584:jb     0x14071659f
   140716586:add    rdx,0x27
   14071658a:mov    rbx,QWORD PTR [rbx-0x8]
   14071658e:sub    rax,rbx
   140716591:sub    rax,0x8
   140716595:cmp    rax,0x1f
   140716599:ja     0x14071672a
   14071659f:mov    rcx,rbx
   1407165a2:call   0x1411fdd5c
   1407165a7:xorps  xmm0,xmm0
   1407165aa:movdqa XMMWORD PTR [rbp+0x170],xmm0
   1407165b2:mov    QWORD PTR [rbp+0x180],0x0
   1407165bd:mov    rsi,QWORD PTR [rbp-0x78]
   1407165c1:mov    rdx,QWORD PTR [rbp+0x160]
   1407165c8:cmp    rdx,0xf
   1407165cc:jbe    0x140716602
   1407165ce:inc    rdx
   1407165d1:mov    rcx,QWORD PTR [rbp+0x148]
   1407165d8:mov    rax,rcx
   1407165db:cmp    rdx,0x1000
   1407165e2:jb     0x1407165fd
   1407165e4:add    rdx,0x27
   1407165e8:mov    rcx,QWORD PTR [rcx-0x8]
   1407165ec:sub    rax,rcx
   1407165ef:sub    rax,0x8
   1407165f3:cmp    rax,0x1f
   1407165f7:ja     0x1407166a8
   1407165fd:call   0x1411fdd5c
   140716602:mov    DWORD PTR [rdi+0x1e0],0x1
   14071660c:mov    rdx,rdi
   14071660f:mov    rcx,QWORD PTR [rbp-0x40]
   140716613:call   0x140c754f0
   140716618:mov    rdx,rsi
   14071661b:lea    rcx,[rbp+0x100]
   140716622:call   0x140c71580
   140716627:mov    rbx,rax
   14071662a:mov    rdx,r13
   14071662d:lea    rcx,[rbp-0x40]
   140716631:call   0x140c71580
   140716636:movss  xmm0,DWORD PTR [rbx+0x4]
   14071663b:addss  xmm0,DWORD PTR [rax+0x4]
   140716640:addss  xmm0,DWORD PTR [r12+0x4]
   140716647:movss  DWORD PTR [r12+0x4],xmm0
   14071664e:lea    rcx,[rbp+0x88]
   140716655:call   0x140449c40
   14071665a:lea    rcx,[rbp+0x78]
   14071665e:call   0x140449d20
   140716663:nop
   140716664:mov    rcx,r14
   140716667:call   0x140066150
   14071666c:nop
   14071666d:mov    rcx,r15
   140716670:call   0x140066150
   140716675:mov    rcx,QWORD PTR [rbp+0x1c0]
   14071667c:xor    rcx,rsp
   14071667f:call   0x1411fe420
   140716684:movaps xmm6,XMMWORD PTR [rsp+0x2e0]
   14071668c:movaps xmm7,XMMWORD PTR [rsp+0x2d0]
   140716694:add    rsp,0x2f8
   14071669b:pop    r15
   14071669d:pop    r14
   14071669f:pop    r13
   1407166a1:pop    r12
   1407166a3:pop    rdi
   1407166a4:pop    rsi
   1407166a5:pop    rbx
   1407166a6:pop    rbp
   1407166a7:ret
   1407166a8:mov    QWORD PTR [rsp+0x20],0x0
   1407166b1:xor    r9d,r9d
   1407166b4:xor    r8d,r8d
   1407166b7:xor    edx,edx
   1407166b9:xor    ecx,ecx
   1407166bb:call   0x141210df8
   1407166c0:nop
   1407166c1:mov    QWORD PTR [rsp+0x20],rsi
   1407166c6:xor    r9d,r9d
   1407166c9:xor    r8d,r8d
   1407166cc:xor    edx,edx
   1407166ce:xor    ecx,ecx
   1407166d0:call   0x141210df8
   1407166d5:nop
   1407166d6:mov    QWORD PTR [rsp+0x20],rsi
   1407166db:xor    r9d,r9d
   1407166de:xor    r8d,r8d
   1407166e1:xor    edx,edx
   1407166e3:xor    ecx,ecx
   1407166e5:call   0x141210df8
   1407166ea:nop
   1407166eb:mov    QWORD PTR [rsp+0x20],rsi
   1407166f0:xor    r9d,r9d
   1407166f3:xor    r8d,r8d
   1407166f6:xor    edx,edx
   1407166f8:xor    ecx,ecx
   1407166fa:call   0x141210df8
   1407166ff:nop
   140716700:mov    QWORD PTR [rsp+0x20],rsi
   140716705:xor    r9d,r9d
   140716708:xor    r8d,r8d
   14071670b:xor    edx,edx
   14071670d:xor    ecx,ecx
   14071670f:call   0x141210df8
   140716714:int3
   140716715:mov    QWORD PTR [rsp+0x20],rbx
   14071671a:xor    r9d,r9d
   14071671d:xor    r8d,r8d
   140716720:xor    edx,edx
   140716722:xor    ecx,ecx
   140716724:call   0x141210df8
   140716729:nop
   14071672a:mov    QWORD PTR [rsp+0x20],0x0
   140716733:xor    r9d,r9d
   140716736:xor    r8d,r8d
   140716739:xor    edx,edx
   14071673b:xor    ecx,ecx
   14071673d:call   0x141210df8
   140716742:int3
   140716743:int3
   140716744:int3
   140716745:int3
   140716746:int3
   140716747:int3
   140716748:int3
   140716749:int3
   14071674a:int3
   14071674b:int3
   14071674c:int3
   14071674d:int3
   14071674e:int3
   14071674f:int3
   140716750:mov    rax,rsp
   140716753:push   rbp
   140716754:push   rbx
   140716755:push   rsi
   140716756:push   rdi
   140716757:push   r12
   140716759:push   r13
   14071675b:push   r14
   14071675d:push   r15
   14071675f:lea    rbp,[rax-0x258]
   140716766:sub    rsp,0x318
   14071676d:movaps XMMWORD PTR [rax-0x58],xmm6
