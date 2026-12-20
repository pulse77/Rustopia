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
   140716771:movaps XMMWORD PTR [rax-0x68],xmm7
   140716775:mov    rax,QWORD PTR [rip+0x1355504]        # 0x141a6bc80
   14071677c:xor    rax,rsp
   14071677f:mov    QWORD PTR [rbp+0x1e0],rax
   140716786:mov    r15,r9
   140716789:mov    rbx,r8
   14071678c:mov    r14,rdx
   14071678f:mov    QWORD PTR [rsp+0x68],rcx
   140716794:mov    QWORD PTR [rbp+0x110],r9
   14071679b:mov    r13,QWORD PTR [rbp+0x280]
   1407167a2:mov    QWORD PTR [rbp+0x118],r13
   1407167a9:mov    r12d,DWORD PTR [rbp+0x290]
   1407167b0:mov    DWORD PTR [rbp-0x48],r12d
   1407167b4:mov    rax,QWORD PTR [rbp+0x2a0]
   1407167bb:mov    QWORD PTR [rbp-0x70],rax
   1407167bf:mov    rax,QWORD PTR [rbp+0x2a8]
   1407167c6:mov    QWORD PTR [rbp-0x28],rax
   1407167ca:mov    rdx,QWORD PTR [rbp+0x2b0]
   1407167d1:xor    edi,edi
   1407167d3:mov    r9b,0x3a
   1407167d6:mov    r8b,0x3b
   1407167d9:lea    rcx,[rbp+0x90]
   1407167e0:call   0x140d13910
   1407167e5:nop
   1407167e6:lea    rcx,[rbp+0x90]
   1407167ed:call   0x140746d10
   1407167f2:test   al,al
   1407167f4:je     0x140717386
   1407167fa:test   r14,r14
   1407167fd:je     0x140717386
   140716803:movss  xmm0,DWORD PTR [r14+0x4]
   140716809:addss  xmm0,DWORD PTR [rip+0xe14323]        # 0x14152ab34
   140716811:movss  DWORD PTR [r14+0x4],xmm0
   140716817:xorps  xmm0,xmm0
   14071681a:movups XMMWORD PTR [rbp+0x120],xmm0
   140716821:movdqa xmm6,XMMWORD PTR [rip+0xe95327]        # 0x1415abb50
   140716829:movdqu XMMWORD PTR [rbp+0x130],xmm6
   140716831:mov    WORD PTR [rbp+0x120],0xa
   14071683a:movups XMMWORD PTR [rbp+0x140],xmm0
   140716841:movdqa xmm7,XMMWORD PTR [rip+0xe9a137]        # 0x1415b0980
   140716849:movdqu XMMWORD PTR [rbp+0x150],xmm7
   140716851:mov    DWORD PTR [rbp+0x140],0x3e52433c
   14071685b:mov    BYTE PTR [rbp+0x144],dil
   140716862:mov    r8,r15
   140716865:lea    rdx,[rbp+0x120]
   14071686c:lea    rcx,[rbp+0x140]
   140716873:call   0x140d13050
   140716878:nop
   140716879:mov    rdx,QWORD PTR [rbp+0x158]
   140716880:cmp    rdx,0xf
   140716884:jbe    0x1407168ca
   140716886:inc    rdx
   140716889:mov    rcx,QWORD PTR [rbp+0x140]
   140716890:mov    rax,rcx
   140716893:cmp    rdx,0x1000
   14071689a:jb     0x1407168b5
   14071689c:add    rdx,0x27
   1407168a0:mov    rcx,QWORD PTR [rcx-0x8]
   1407168a4:sub    rax,rcx
   1407168a7:sub    rax,0x8
   1407168ab:cmp    rax,0x1f
   1407168af:ja     0x1407173fc
   1407168b5:call   0x1411fdd5c
   1407168ba:movdqa xmm7,XMMWORD PTR [rip+0xe9a0be]        # 0x1415b0980
   1407168c2:movdqa xmm6,XMMWORD PTR [rip+0xe95286]        # 0x1415abb50
   1407168ca:movdqa xmm0,XMMWORD PTR [rip+0xe1447e]        # 0x14152ad50
   1407168d2:movdqu XMMWORD PTR [rbp+0x150],xmm0
   1407168da:mov    BYTE PTR [rbp+0x140],0x0
   1407168e1:mov    rdx,QWORD PTR [rbp+0x138]
   1407168e8:cmp    rdx,0xf
   1407168ec:jbe    0x140716932
   1407168ee:inc    rdx
   1407168f1:mov    rcx,QWORD PTR [rbp+0x120]
   1407168f8:mov    rax,rcx
   1407168fb:cmp    rdx,0x1000
   140716902:jb     0x14071691d
   140716904:add    rdx,0x27
   140716908:mov    rcx,QWORD PTR [rcx-0x8]
   14071690c:sub    rax,rcx
   14071690f:sub    rax,0x8
   140716913:cmp    rax,0x1f
   140716917:ja     0x140717411
   14071691d:call   0x1411fdd5c
   140716922:movdqa xmm7,XMMWORD PTR [rip+0xe9a056]        # 0x1415b0980
   14071692a:movdqa xmm6,XMMWORD PTR [rip+0xe9521e]        # 0x1415abb50
   140716932:xorps  xmm0,xmm0
   140716935:movups XMMWORD PTR [rbp+0x120],xmm0
   14071693c:movdqu XMMWORD PTR [rbp+0x130],xmm6
   140716944:mov    WORD PTR [rbp+0x120],0xa
   14071694d:movups XMMWORD PTR [rbp+0x140],xmm0
   140716954:movdqu XMMWORD PTR [rbp+0x150],xmm7
   14071695c:mov    DWORD PTR [rbp+0x140],0x3e52433c
   140716966:mov    BYTE PTR [rbp+0x144],0x0
   14071696d:mov    r8,r13
   140716970:lea    rdx,[rbp+0x120]
   140716977:lea    rcx,[rbp+0x140]
   14071697e:call   0x140d13050
   140716983:nop
   140716984:mov    rdx,QWORD PTR [rbp+0x158]
   14071698b:cmp    rdx,0xf
   14071698f:jbe    0x1407169c5
   140716991:inc    rdx
   140716994:mov    rcx,QWORD PTR [rbp+0x140]
   14071699b:mov    rax,rcx
   14071699e:cmp    rdx,0x1000
   1407169a5:jb     0x1407169c0
   1407169a7:add    rdx,0x27
   1407169ab:mov    rcx,QWORD PTR [rcx-0x8]
   1407169af:sub    rax,rcx
   1407169b2:sub    rax,0x8
   1407169b6:cmp    rax,0x1f
   1407169ba:ja     0x140717426
   1407169c0:call   0x1411fdd5c
   1407169c5:movdqa xmm0,XMMWORD PTR [rip+0xe14383]        # 0x14152ad50
   1407169cd:movdqu XMMWORD PTR [rbp+0x150],xmm0
   1407169d5:mov    BYTE PTR [rbp+0x140],0x0
   1407169dc:mov    rdx,QWORD PTR [rbp+0x138]
   1407169e3:cmp    rdx,0xf
   1407169e7:jbe    0x140716a1d
   1407169e9:inc    rdx
   1407169ec:mov    rcx,QWORD PTR [rbp+0x120]
   1407169f3:mov    rax,rcx
   1407169f6:cmp    rdx,0x1000
   1407169fd:jb     0x140716a18
   1407169ff:add    rdx,0x27
   140716a03:mov    rcx,QWORD PTR [rcx-0x8]
   140716a07:sub    rax,rcx
   140716a0a:sub    rax,0x8
   140716a0e:cmp    rax,0x1f
   140716a12:ja     0x14071743b
   140716a18:call   0x1411fdd5c
   140716a1d:movss  xmm2,DWORD PTR [rip+0xe14143]        # 0x14152ab68
   140716a25:lea    rdx,[rsp+0x70]
   140716a2a:lea    rcx,[rsp+0x60]
   140716a2f:call   0x140c70770
   140716a34:movss  xmm2,DWORD PTR [rip+0xe75188]        # 0x14158bbc4
   140716a3c:lea    rdx,[rbp-0x74]
   140716a40:lea    rcx,[rbp-0x78]
   140716a44:call   0x140c70770
   140716a49:call   0x1403949d0
   140716a4e:movsxd rcx,DWORD PTR [rsp+0x60]
   140716a53:imul   rdx,rcx,0x178
   140716a5a:add    rdx,0x358
   140716a61:add    rax,rdx
   140716a64:je     0x140717386
   140716a6a:call   0x1403949d0
   140716a6f:movsxd rcx,DWORD PTR [rbp-0x78]
   140716a73:imul   rdx,rcx,0x178
   140716a7a:add    rdx,0x358
   140716a81:add    rax,rdx
   140716a84:je     0x140717386
   140716a8a:mov    QWORD PTR [rsp+0x78],0x0
   140716a93:mov    QWORD PTR [rbp-0x60],0x0
   140716a9b:call   0x1403949d0
   140716aa0:movsxd rcx,DWORD PTR [rsp+0x60]
   140716aa5:imul   rcx,rcx,0x178
   140716aac:add    rcx,0x358
   140716ab3:add    rcx,rax
   140716ab6:lea    rax,[rsp+0x78]
   140716abb:mov    QWORD PTR [rsp+0x28],rax
   140716ac0:movss  xmm0,DWORD PTR [rsp+0x70]
   140716ac6:movss  DWORD PTR [rsp+0x20],xmm0
   140716acc:xor    r9d,r9d
   140716acf:mov    r8,r15
   140716ad2:mov    rdx,rbx
   140716ad5:call   0x1407a2500
   140716ada:call   0x1403949d0
   140716adf:movsxd rcx,DWORD PTR [rbp-0x78]
   140716ae3:imul   rcx,rcx,0x178
   140716aea:add    rcx,0x358
   140716af1:add    rcx,rax
   140716af4:lea    rax,[rbp-0x60]
   140716af8:mov    QWORD PTR [rsp+0x28],rax
   140716afd:movss  xmm0,DWORD PTR [rbp-0x74]
   140716b02:movss  DWORD PTR [rsp+0x20],xmm0
   140716b08:xor    r9d,r9d
   140716b0b:mov    r8,r13
   140716b0e:mov    rdx,rbx
   140716b11:call   0x1407a2500
   140716b16:movss  xmm1,DWORD PTR [rbp-0x60]
   140716b1b:movss  xmm0,DWORD PTR [rsp+0x78]
   140716b21:comiss xmm0,xmm1
   140716b24:ja     0x140716b2c
   140716b26:movss  DWORD PTR [rsp+0x78],xmm1
   140716b2c:movss  xmm0,DWORD PTR [rsp+0x7c]
   140716b32:addss  xmm0,DWORD PTR [rbp-0x5c]
   140716b37:movss  DWORD PTR [rsp+0x7c],xmm0
   140716b3d:movss  xmm1,DWORD PTR [r14]
   140716b42:movss  xmm2,DWORD PTR [r14+0x4]
   140716b48:movss  DWORD PTR [rbp-0x7c],xmm2
   140716b4d:movss  xmm6,DWORD PTR [rip+0xe13ff3]        # 0x14152ab48
   140716b55:movzx  esi,BYTE PTR [rbp+0x288]
   140716b5c:cmp    sil,0x5
   140716b60:jne    0x140716b70
   140716b62:movss  xmm1,DWORD PTR [rbx]
   140716b66:mulss  xmm1,DWORD PTR [rip+0xe13f8e]        # 0x14152aafc
   140716b6e:jmp    0x140716b74
   140716b70:addss  xmm1,xmm6
   140716b74:movss  DWORD PTR [rbp-0x80],xmm1
   140716b79:cmp    r12d,0xffffffff
   140716b7d:je     0x140716ba9
   140716b7f:movss  DWORD PTR [rbp-0x40],xmm1
   140716b84:movss  DWORD PTR [rbp-0x3c],xmm2
   140716b89:xor    r9d,r9d
   140716b8c:lea    r8,[rbp-0x40]
   140716b90:mov    rdx,QWORD PTR [rsp+0x68]
   140716b95:mov    ecx,r12d
   140716b98:call   0x14074bf00
   140716b9d:mov    rdi,rax
   140716ba0:test   rax,rax
   140716ba3:je     0x140717386
   140716ba9:call   0x140394930
   140716bae:movss  xmm7,DWORD PTR [rsp+0x78]
   140716bb4:addss  xmm7,xmm6
   140716bb8:movss  xmm6,DWORD PTR [rbx]
   140716bbc:movsxd rcx,DWORD PTR [rsp+0x60]
   140716bc1:imul   rcx,rcx,0x178
   140716bc8:add    rcx,0x358
   140716bcf:add    rcx,rax
   140716bd2:movss  xmm1,DWORD PTR [rsp+0x70]
   140716bd8:call   0x1407a0a50
   140716bdd:subss  xmm6,xmm0
   140716be1:comiss xmm6,xmm7
   140716be4:ja     0x140716c14
   140716be6:call   0x140394930
   140716beb:movss  xmm7,DWORD PTR [rbx]
   140716bef:movsxd rcx,DWORD PTR [rsp+0x60]
   140716bf4:imul   rcx,rcx,0x178
   140716bfb:add    rcx,0x358
   140716c02:add    rcx,rax
   140716c05:movss  xmm1,DWORD PTR [rsp+0x70]
   140716c0b:call   0x1407a0a50
   140716c10:subss  xmm7,xmm0
   140716c14:movss  DWORD PTR [rsp+0x78],xmm7
   140716c1a:movss  DWORD PTR [rbx],xmm7
   140716c1e:movss  xmm0,DWORD PTR [rsp+0x7c]
   140716c24:movss  DWORD PTR [rbx+0x4],xmm0
   140716c29:lea    rax,[rbp+0x8]
   140716c2d:mov    QWORD PTR [rbp-0x50],rax
   140716c31:xorps  xmm0,xmm0
   140716c34:movups XMMWORD PTR [rbp+0x8],xmm0
   140716c38:xor    ecx,ecx
   140716c3a:mov    QWORD PTR [rbp+0x18],rcx
   140716c3e:mov    QWORD PTR [rbp+0x20],0xf
   140716c46:mov    BYTE PTR [rbp+0x8],cl
   140716c49:lea    rax,[rbp+0x28]
   140716c4d:mov    QWORD PTR [rbp-0x30],rax
   140716c51:movups XMMWORD PTR [rbp+0x28],xmm0
   140716c55:mov    QWORD PTR [rbp+0x38],rcx
   140716c59:mov    QWORD PTR [rbp+0x40],0xf
   140716c61:mov    BYTE PTR [rbp+0x28],cl
   140716c64:lea    rax,[rbp+0xd0]
   140716c6b:mov    QWORD PTR [rbp-0x38],rax
   140716c6f:mov    rdx,r15
   140716c72:lea    rcx,[rbp+0xd0]
   140716c79:call   0x140045e70
   140716c7e:mov    rdx,rax
   140716c81:mov    rcx,QWORD PTR [rsp+0x78]
   140716c86:mov    QWORD PTR [rbp-0x20],rcx
   140716c8a:mov    rcx,QWORD PTR [rbp-0x80]
   140716c8e:mov    QWORD PTR [rbp-0x38],rcx
   140716c92:xorps  xmm0,xmm0
   140716c95:movups XMMWORD PTR [rbp+0x140],xmm0
   140716c9c:mov    QWORD PTR [rbp+0x150],0x5
   140716ca7:mov    QWORD PTR [rbp+0x158],0xf
   140716cb2:mov    ecx,DWORD PTR [rip+0xe96b20]        # 0x1415ad7d8
   140716cb8:mov    DWORD PTR [rbp+0x140],ecx
   140716cbe:movzx  eax,BYTE PTR [rip+0xe96b17]        # 0x1415ad7dc
   140716cc5:mov    BYTE PTR [rbp+0x144],al
   140716ccb:mov    BYTE PTR [rbp+0x145],0x0
   140716cd2:mov    BYTE PTR [rsp+0x50],0x0
   140716cd7:lea    rax,[rbp+0x8]
   140716cdb:mov    QWORD PTR [rsp+0x48],rax
   140716ce0:mov    BYTE PTR [rsp+0x40],0x0
   140716ce5:lea    rax,[rbp+0x28]
   140716ce9:mov    QWORD PTR [rsp+0x38],rax
   140716cee:mov    BYTE PTR [rsp+0x30],0x0
   140716cf3:movss  xmm6,DWORD PTR [rip+0xe13e0d]        # 0x14152ab08
   140716cfb:movss  DWORD PTR [rsp+0x28],xmm6
   140716d01:mov    QWORD PTR [rsp+0x20],rdx
   140716d06:lea    r9,[rbp-0x20]
   140716d0a:lea    r8,[rbp-0x38]
   140716d0e:lea    rdx,[rbp+0x140]
   140716d15:mov    rbx,QWORD PTR [rsp+0x68]
   140716d1a:mov    rcx,rbx
   140716d1d:call   0x140c6a8e0
   140716d22:mov    r12,rax
   140716d25:test   rax,rax
   140716d28:je     0x140716e38
   140716d2e:movss  xmm2,DWORD PTR [rsp+0x70]
   140716d34:mov    edx,DWORD PTR [rsp+0x60]
   140716d38:mov    rcx,rax
   140716d3b:call   0x140c7bf00
   140716d40:movzx  edx,sil
   140716d44:mov    rcx,r12
   140716d47:call   0x140c770d0
   140716d4c:lea    rax,[rbp+0x48]
   140716d50:mov    QWORD PTR [rbp-0x58],rax
   140716d54:xorps  xmm0,xmm0
   140716d57:movups XMMWORD PTR [rbp+0x48],xmm0
   140716d5b:xor    ecx,ecx
   140716d5d:mov    QWORD PTR [rbp+0x58],rcx
   140716d61:mov    QWORD PTR [rbp+0x60],0xf
   140716d69:mov    BYTE PTR [rbp+0x48],cl
   140716d6c:lea    rax,[rbp+0x68]
   140716d70:mov    QWORD PTR [rsp+0x68],rax
   140716d75:movups XMMWORD PTR [rbp+0x68],xmm0
   140716d79:mov    QWORD PTR [rbp+0x78],rcx
   140716d7d:mov    QWORD PTR [rbp+0x80],0xf
   140716d88:mov    BYTE PTR [rbp+0x68],cl
   140716d8b:lea    rax,[rbp+0xf0]
   140716d92:mov    QWORD PTR [rbp-0x50],rax
   140716d96:mov    rdx,r13
   140716d99:lea    rcx,[rbp+0xf0]
   140716da0:call   0x140045e70
   140716da5:mov    rdx,rax
   140716da8:mov    rcx,QWORD PTR [rsp+0x78]
   140716dad:mov    QWORD PTR [rbp-0x30],rcx
   140716db1:mov    rcx,QWORD PTR [rbp-0x80]
   140716db5:mov    QWORD PTR [rbp-0x50],rcx
   140716db9:xorps  xmm0,xmm0
   140716dbc:movups XMMWORD PTR [rbp-0x18],xmm0
   140716dc0:mov    QWORD PTR [rbp-0x8],0x5
   140716dc8:mov    QWORD PTR [rbp+0x0],0xf
   140716dd0:mov    ecx,DWORD PTR [rip+0xe96a02]        # 0x1415ad7d8
   140716dd6:mov    DWORD PTR [rbp-0x18],ecx
   140716dd9:movzx  eax,BYTE PTR [rip+0xe969fc]        # 0x1415ad7dc
   140716de0:mov    BYTE PTR [rbp-0x14],al
   140716de3:mov    BYTE PTR [rbp-0x13],0x0
   140716de7:mov    BYTE PTR [rsp+0x50],0x0
   140716dec:lea    rax,[rbp+0x48]
   140716df0:mov    QWORD PTR [rsp+0x48],rax
   140716df5:mov    BYTE PTR [rsp+0x40],0x0
   140716dfa:lea    rax,[rbp+0x68]
   140716dfe:mov    QWORD PTR [rsp+0x38],rax
   140716e03:mov    BYTE PTR [rsp+0x30],0x0
   140716e08:movss  DWORD PTR [rsp+0x28],xmm6
   140716e0e:mov    QWORD PTR [rsp+0x20],rdx
   140716e13:lea    r9,[rbp-0x30]
   140716e17:lea    r8,[rbp-0x50]
   140716e1b:lea    rdx,[rbp-0x18]
   140716e1f:mov    rcx,rbx
   140716e22:call   0x140c6a8e0
   140716e27:mov    QWORD PTR [rbp-0x58],rax
   140716e2b:test   rax,rax
   140716e2e:jne    0x140716e4e
   140716e30:mov    rcx,r12
   140716e33:call   0x140c5ca40
   140716e38:test   rdi,rdi
   140716e3b:je     0x140717386
   140716e41:mov    rcx,rdi
   140716e44:call   0x140c5ca40
   140716e49:jmp    0x140717386
   140716e4e:movss  xmm2,DWORD PTR [rbp-0x74]
   140716e53:mov    edx,DWORD PTR [rbp-0x78]
   140716e56:mov    rcx,rax
   140716e59:call   0x140c7bf00
   140716e5e:movzx  edx,sil
   140716e62:mov    rsi,QWORD PTR [rbp-0x58]
   140716e66:mov    rcx,rsi
   140716e69:call   0x140c770d0
   140716e6e:test   rdi,rdi
   140716e71:je     0x140717355
   140716e77:call   0x140394930
   140716e7c:movsxd rcx,DWORD PTR [rsp+0x60]
   140716e81:imul   rbx,rcx,0x178
   140716e88:add    rbx,rax
   140716e8b:movss  xmm7,DWORD PTR [rsp+0x70]
   140716e91:call   0x140394930
   140716e96:movsxd rdx,DWORD PTR [rbp-0x78]
   140716e9a:imul   rcx,rdx,0x178
   140716ea1:add    rcx,0x358
   140716ea8:add    rcx,rax
   140716eab:movss  xmm1,DWORD PTR [rbp-0x74]
   140716eb0:call   0x1407a0a50
   140716eb5:movaps xmm6,xmm0
   140716eb8:movaps xmm1,xmm7
   140716ebb:lea    rcx,[rbx+0x358]
   140716ec2:call   0x1407a0a50
   140716ec7:addss  xmm6,xmm0
   140716ecb:mov    DWORD PTR [rsp+0x68],0x44800000
   140716ed3:movss  DWORD PTR [rsp+0x6c],xmm6
   140716ed9:xor    r9d,r9d
   140716edc:mov    r8b,0x1
   140716edf:lea    rdx,[rsp+0x68]
   140716ee4:mov    rcx,rdi
   140716ee7:call   0x140c6dc70
   140716eec:mov    rdx,rdi
   140716eef:lea    rcx,[rsp+0x68]
   140716ef4:call   0x140c71580
   140716ef9:movss  xmm0,DWORD PTR [rbp-0x80]
   140716efe:addss  xmm0,DWORD PTR [rax]
   140716f02:movss  DWORD PTR [rbp-0x80],xmm0
   140716f07:movss  xmm0,DWORD PTR [rip+0xe13c49]        # 0x14152ab58
   140716f0f:call   0x140d0fb50
   140716f14:movss  xmm1,DWORD PTR [rbp-0x80]
   140716f19:addss  xmm1,xmm0
   140716f1d:movss  DWORD PTR [rbp-0x80],xmm1
   140716f22:lea    rdx,[rbp-0x80]
   140716f26:mov    rcx,r12
   140716f29:call   0x140c78ea0
   140716f2e:call   0x140394930
   140716f33:movsxd rcx,DWORD PTR [rsp+0x60]
   140716f38:imul   rcx,rcx,0x178
   140716f3f:add    rcx,0x358
   140716f46:add    rcx,rax
   140716f49:movss  xmm1,DWORD PTR [rsp+0x70]
   140716f4f:call   0x1407a0a50
   140716f54:movss  xmm1,DWORD PTR [rbp-0x7c]
   140716f59:addss  xmm1,xmm0
   140716f5d:movss  DWORD PTR [rbp-0x7c],xmm1
   140716f62:lea    rdx,[rbp-0x80]
   140716f66:mov    rcx,rsi
   140716f69:call   0x140c78ea0
   140716f6e:cmp    BYTE PTR [rbp+0x298],0x0
   140716f75:je     0x140717355
   140716f7b:mov    edx,DWORD PTR [rbp-0x48]
   140716f7e:lea    rcx,[rbp+0x160]
   140716f85:call   0x14014f720
   140716f8a:nop
   140716f8b:mov    r9d,0x8
   140716f91:lea    r8,[rip+0xf50c78]        # 0x141667c10
   140716f98:xor    edx,edx
   140716f9a:mov    rcx,rax
   140716f9d:call   0x1403a0de0
   140716fa2:xorps  xmm0,xmm0
   140716fa5:movups XMMWORD PTR [rbp+0x120],xmm0
   140716fac:xor    ebx,ebx
   140716fae:mov    QWORD PTR [rbp+0x130],rbx
   140716fb5:mov    QWORD PTR [rbp+0x138],rbx
   140716fbc:movups xmm0,XMMWORD PTR [rax]
   140716fbf:movups XMMWORD PTR [rbp+0x120],xmm0
   140716fc6:movups xmm1,XMMWORD PTR [rax+0x10]
   140716fca:movups XMMWORD PTR [rbp+0x130],xmm1
   140716fd1:mov    QWORD PTR [rax+0x10],rbx
   140716fd5:mov    QWORD PTR [rax+0x18],0xf
   140716fdd:mov    BYTE PTR [rax],bl
   140716fdf:lea    rdx,[rbp+0x120]
   140716fe6:mov    rcx,rdi
   140716fe9:call   0x140c5c9e0
   140716fee:nop
   140716fef:mov    rdx,QWORD PTR [rbp+0x178]
   140716ff6:cmp    rdx,0xf
   140716ffa:jbe    0x140717030
   140716ffc:inc    rdx
   140716fff:mov    rcx,QWORD PTR [rbp+0x160]
   140717006:mov    rax,rcx
   140717009:cmp    rdx,0x1000
   140717010:jb     0x14071702b
   140717012:add    rdx,0x27
   140717016:mov    rcx,QWORD PTR [rcx-0x8]
   14071701a:sub    rax,rcx
   14071701d:sub    rax,0x8
   140717021:cmp    rax,0x1f
   140717025:ja     0x140717450
   14071702b:call   0x1411fdd5c
   140717030:xorps  xmm0,xmm0
   140717033:movups XMMWORD PTR [rbp+0x120],xmm0
   14071703a:movdqa xmm1,XMMWORD PTR [rip+0xe94b1e]        # 0x1415abb60
   140717042:movdqu XMMWORD PTR [rbp+0x130],xmm1
   14071704a:mov    eax,DWORD PTR [rip+0xf519d0]        # 0x141668a20
   140717050:mov    DWORD PTR [rbp+0x120],eax
   140717056:movzx  eax,WORD PTR [rip+0xf519c7]        # 0x141668a24
   14071705d:mov    WORD PTR [rbp+0x124],ax
   140717064:mov    BYTE PTR [rbp+0x126],0x0
   14071706b:lea    rdx,[rbp+0x120]
   140717072:lea    rcx,[rdi+0x118]
   140717079:call   0x140cea300
   14071707e:mov    rdx,QWORD PTR [rbp-0x70]
   140717082:mov    rcx,rax
   140717085:call   0x140d19710
   14071708a:nop
   14071708b:mov    rdx,QWORD PTR [rbp+0x138]
   140717092:cmp    rdx,0xf
   140717096:jbe    0x1407170cc
   140717098:inc    rdx
   14071709b:mov    rcx,QWORD PTR [rbp+0x120]
   1407170a2:mov    rax,rcx
   1407170a5:cmp    rdx,0x1000
   1407170ac:jb     0x1407170c7
   1407170ae:add    rdx,0x27
   1407170b2:mov    rcx,QWORD PTR [rcx-0x8]
   1407170b6:sub    rax,rcx
   1407170b9:sub    rax,0x8
   1407170bd:cmp    rax,0x1f
   1407170c1:ja     0x140717465
   1407170c7:call   0x1411fdd5c
   1407170cc:mov    ecx,0x100
   1407170d1:call   0x1411fdd20
   1407170d6:mov    QWORD PTR [rbp-0x70],rax
   1407170da:test   rax,rax
   1407170dd:je     0x1407170e8
   1407170df:mov    rcx,rax
   1407170e2:call   0x140cbfd00
   1407170e7:nop
   1407170e8:mov    QWORD PTR [rbp-0x70],0x0
   1407170f0:mov    QWORD PTR [rsp+0x68],rax
   1407170f5:lea    rdx,[rsp+0x68]
   1407170fa:mov    rcx,rdi
   1407170fd:call   0x140c59130
   140717102:nop
   140717103:mov    ecx,0x160
   140717108:call   0x1411fdd20
   14071710d:mov    QWORD PTR [rbp-0x70],rax
   140717111:test   rax,rax
   140717114:je     0x14071711f
   140717116:mov    rcx,rax
   140717119:call   0x140c48050
   14071711e:nop
   14071711f:mov    QWORD PTR [rbp-0x70],0x0
   140717127:mov    QWORD PTR [rsp+0x68],rax
   14071712c:lea    rdx,[rsp+0x68]
   140717131:mov    rcx,rdi
   140717134:call   0x140c59130
   140717139:nop
   14071713a:xorps  xmm0,xmm0
   14071713d:movups XMMWORD PTR [rbp+0x120],xmm0
   140717144:xorps  xmm1,xmm1
   140717147:movdqu XMMWORD PTR [rbp+0x130],xmm1
   14071714f:mov    ecx,0x20
   140717154:call   0x140041e90
   140717159:mov    QWORD PTR [rbp+0x120],rax
   140717160:movdqa xmm0,XMMWORD PTR [rip+0xe94ad8]        # 0x1415abc40
   140717168:movdqu XMMWORD PTR [rbp+0x130],xmm0
   140717170:movups xmm0,XMMWORD PTR [rip+0xee4bf9]        # 0x1415fbd70
   140717177:movups XMMWORD PTR [rax],xmm0
   14071717a:mov    BYTE PTR [rax+0x10],0x0
   14071717e:lea    rdx,[rbp+0x120]
   140717185:lea    rcx,[rdi+0x118]
   14071718c:call   0x140ce9e30
   140717191:mov    rbx,rax
   140717194:xorps  xmm0,xmm0
   140717197:movdqa XMMWORD PTR [rbp+0x190],xmm0
   14071719f:xor    eax,eax
   1407171a1:mov    QWORD PTR [rbp+0x1a0],rax
   1407171a8:mov    QWORD PTR [rbp+0x1b0],rax
   1407171af:lea    rax,[rip+0x2bd7a]        # 0x140742f30
   1407171b6:mov    QWORD PTR [rbp+0x168],rax
   1407171bd:lea    rcx,[rip+0xed6c0c]        # 0x1415eddd0
   1407171c4:or     rcx,0x1
   1407171c8:mov    QWORD PTR [rbp+0x160],rcx
   1407171cf:lea    rdx,[rbp+0x1b0]
   1407171d6:lea    rcx,[rbp+0x160]
   1407171dd:call   0x14048cad0
   1407171e2:nop
   1407171e3:mov    rax,QWORD PTR [rbp+0x160]
   1407171ea:test   rax,rax
   1407171ed:je     0x140717217
   1407171ef:test   al,0x1
   1407171f1:jne    0x140717217
   1407171f3:and    rax,0xfffffffffffffffe
   1407171f7:mov    r9,QWORD PTR [rax]
   1407171fa:test   r9,r9
   1407171fd:je     0x140717217
   1407171ff:mov    r8d,0x2
   140717205:lea    rdx,[rbp+0x168]
   14071720c:lea    rcx,[rbp+0x168]
   140717213:call   r9
   140717216:nop
   140717217:xor    r9d,r9d
   14071721a:lea    r8,[rbp+0x190]
   140717221:lea    rdx,[rbp-0x70]
   140717225:mov    rcx,QWORD PTR [rbx+0x10]
   140717229:call   0x14039fda0
   14071722e:mov    rcx,QWORD PTR [rbp-0x68]
   140717232:test   rcx,rcx
   140717235:je     0x14071724d
   140717237:mov    eax,0xffffffff
   14071723c:lock xadd DWORD PTR [rcx+0xc],eax
   140717241:cmp    eax,0x1
   140717244:jne    0x14071724d
   140717246:mov    rax,QWORD PTR [rcx]
   140717249:call   QWORD PTR [rax+0x10]
   14071724c:nop
   14071724d:mov    rax,QWORD PTR [rbp+0x1b0]
   140717254:test   rax,rax
   140717257:je     0x14071728b
   140717259:test   al,0x1
   14071725b:jne    0x140717280
   14071725d:and    rax,0xfffffffffffffffe
   140717261:mov    r9,QWORD PTR [rax]
   140717264:test   r9,r9
   140717267:je     0x140717280
   140717269:mov    r8d,0x2
   14071726f:lea    rdx,[rbp+0x1b8]
   140717276:lea    rcx,[rbp+0x1b8]
   14071727d:call   r9
   140717280:mov    QWORD PTR [rbp+0x1b0],0x0
   14071728b:mov    rbx,QWORD PTR [rbp+0x190]
   140717292:test   rbx,rbx
   140717295:je     0x140717333
   14071729b:mov    rsi,QWORD PTR [rbp+0x198]
   1407172a2:cmp    rbx,rsi
   1407172a5:je     0x1407172bf
   1407172a7:mov    rcx,rbx
   1407172aa:call   0x140249c70
   1407172af:add    rbx,0x18
   1407172b3:cmp    rbx,rsi
   1407172b6:jne    0x1407172a7
   1407172b8:mov    rbx,QWORD PTR [rbp+0x190]
   1407172bf:mov    rcx,QWORD PTR [rbp+0x1a0]
   1407172c6:sub    rcx,rbx
   1407172c9:movabs rax,0x2aaaaaaaaaaaaaab
   1407172d3:imul   rcx
   1407172d6:sar    rdx,0x2
   1407172da:mov    rax,rdx
   1407172dd:shr    rax,0x3f
   1407172e1:add    rdx,rax
   1407172e4:lea    rdx,[rdx+rdx*2]
   1407172e8:shl    rdx,0x3
   1407172ec:mov    rax,rbx
   1407172ef:cmp    rdx,0x1000
   1407172f6:jb     0x140717311
   1407172f8:add    rdx,0x27
   1407172fc:mov    rbx,QWORD PTR [rbx-0x8]
   140717300:sub    rax,rbx
   140717303:sub    rax,0x8
   140717307:cmp    rax,0x1f
   14071730b:ja     0x1407173e3
   140717311:mov    rcx,rbx
   140717314:call   0x1411fdd5c
   140717319:xorps  xmm0,xmm0
   14071731c:movdqa XMMWORD PTR [rbp+0x190],xmm0
   140717324:mov    QWORD PTR [rbp+0x1a0],0x0
   14071732f:mov    rsi,QWORD PTR [rbp-0x58]
   140717333:lea    rcx,[rbp+0x120]
   14071733a:call   0x140066150
   14071733f:mov    DWORD PTR [rdi+0x1e0],0x1
   140717349:mov    rdx,rdi
   14071734c:mov    rcx,QWORD PTR [rbp-0x28]
   140717350:call   0x140c754f0
   140717355:mov    rdx,rsi
   140717358:lea    rcx,[rbp-0x28]
   14071735c:call   0x140c71580
   140717361:mov    rbx,rax
   140717364:mov    rdx,r12
   140717367:lea    rcx,[rbp-0x70]
   14071736b:call   0x140c71580
   140717370:movss  xmm0,DWORD PTR [rax+0x4]
   140717375:addss  xmm0,DWORD PTR [rbx+0x4]
   14071737a:addss  xmm0,DWORD PTR [r14+0x4]
   140717380:movss  DWORD PTR [r14+0x4],xmm0
   140717386:lea    rcx,[rbp+0xa8]
   14071738d:call   0x140449c40
   140717392:lea    rcx,[rbp+0x98]
   140717399:call   0x140449d20
   14071739e:nop
   14071739f:mov    rcx,r15
   1407173a2:call   0x140066150
   1407173a7:nop
   1407173a8:mov    rcx,r13
   1407173ab:call   0x140066150
   1407173b0:mov    rcx,QWORD PTR [rbp+0x1e0]
   1407173b7:xor    rcx,rsp
   1407173ba:call   0x1411fe420
   1407173bf:movaps xmm6,XMMWORD PTR [rsp+0x300]
   1407173c7:movaps xmm7,XMMWORD PTR [rsp+0x2f0]
   1407173cf:add    rsp,0x318
   1407173d6:pop    r15
   1407173d8:pop    r14
   1407173da:pop    r13
   1407173dc:pop    r12
   1407173de:pop    rdi
   1407173df:pop    rsi
   1407173e0:pop    rbx
   1407173e1:pop    rbp
   1407173e2:ret
   1407173e3:mov    QWORD PTR [rsp+0x20],0x0
   1407173ec:xor    r9d,r9d
   1407173ef:xor    r8d,r8d
   1407173f2:xor    edx,edx
   1407173f4:xor    ecx,ecx
   1407173f6:call   0x141210df8
   1407173fb:nop
   1407173fc:mov    QWORD PTR [rsp+0x20],rdi
   140717401:xor    r9d,r9d
   140717404:xor    r8d,r8d
   140717407:xor    edx,edx
   140717409:xor    ecx,ecx
   14071740b:call   0x141210df8
   140717410:nop
   140717411:mov    QWORD PTR [rsp+0x20],rdi
   140717416:xor    r9d,r9d
   140717419:xor    r8d,r8d
   14071741c:xor    edx,edx
   14071741e:xor    ecx,ecx
   140717420:call   0x141210df8
   140717425:nop
   140717426:mov    QWORD PTR [rsp+0x20],rdi
   14071742b:xor    r9d,r9d
   14071742e:xor    r8d,r8d
   140717431:xor    edx,edx
   140717433:xor    ecx,ecx
   140717435:call   0x141210df8
   14071743a:nop
   14071743b:mov    QWORD PTR [rsp+0x20],rdi
   140717440:xor    r9d,r9d
   140717443:xor    r8d,r8d
   140717446:xor    edx,edx
   140717448:xor    ecx,ecx
   14071744a:call   0x141210df8
   14071744f:int3
