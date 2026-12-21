   14073c58e:lea    rdx,[rip+0xf2ccb3]        # 0x141669248
   14073c595:mov    rcx,QWORD PTR [rbp-0x70]
   14073c599:call   0x140546ef0
   14073c59e:test   al,al
   14073c5a0:je     0x14073c78d
   14073c5a6:mov    rax,QWORD PTR [rbp-0x70]
   14073c5aa:sub    r13,rax
   14073c5ad:sar    r13,0x5
   14073c5b1:cmp    r13,0x5
   14073c5b5:jae    0x14073c5c8
   14073c5b7:lea    rcx,[rip+0xf2cc9a]        # 0x141669258
   14073c5be:call   0x140c39b70
   14073c5c3:jmp    0x140741893
   14073c5c8:cmp    r13,0x6
   14073c5cc:jb     0x14073c5ed
   14073c5ce:lea    rdx,[rax+0xa0]
   14073c5d5:lea    rcx,[rbp+0x2d30]
   14073c5dc:call   0x140045e70
   14073c5e1:nop
   14073c5e2:mov    r13d,DWORD PTR [rbp-0x78]
   14073c5e6:bts    r13d,0x1c
   14073c5eb:jmp    0x14073c609
   14073c5ed:lea    rdx,[rip+0xde4c65]        # 0x141521259
   14073c5f4:lea    rcx,[rbp+0x2c70]
   14073c5fb:call   0x140071360
   14073c600:mov    r13d,DWORD PTR [rbp-0x78]
   14073c604:bts    r13d,0x1d
   14073c609:mov    DWORD PTR [rbp-0x78],r13d
   14073c60d:mov    rdx,rax
   14073c610:lea    rcx,[rbp+0x16d0]
   14073c617:call   0x140655640
   14073c61c:nop
   14073c61d:bt     r13d,0x1d
   14073c622:jae    0x14073c63a
   14073c624:btr    r13d,0x1d
   14073c629:mov    DWORD PTR [rbp-0x78],r13d
   14073c62d:lea    rcx,[rbp+0x2c70]
   14073c634:call   0x140066150
   14073c639:nop
   14073c63a:bt     r13d,0x1c
   14073c63f:jae    0x14073c656
   14073c641:btr    r13d,0x1c
   14073c646:mov    DWORD PTR [rbp-0x78],r13d
   14073c64a:lea    rcx,[rbp+0x2d30]
   14073c651:call   0x140066150
   14073c656:lea    rdx,[rip+0xde4bfc]        # 0x141521259
   14073c65d:lea    rcx,[rbp+0x16b0]
   14073c664:call   0x140071360
   14073c669:nop
   14073c66a:mov    rcx,QWORD PTR [rbp-0x70]
   14073c66e:sub    rcx,0xffffffffffffff80
   14073c672:call   0x140d0bd20
   14073c677:mov    DWORD PTR [rbp-0x20],eax
   14073c67a:mov    r13,QWORD PTR [rbp-0x70]
   14073c67e:lea    rcx,[r13+0x60]
   14073c682:call   0x14074cd20
   14073c687:mov    BYTE PTR [rbp-0x80],al
   14073c68a:lea    rax,[rbp+0xb58]
   14073c691:mov    QWORD PTR [rbp-0x10],rax
   14073c695:lea    r8,[r13+0x40]
   14073c699:lea    rdx,[rbp+0x12b8]
   14073c6a0:lea    rcx,[rbp+0x2df0]
   14073c6a7:call   0x14058a870
   14073c6ac:nop
   14073c6ad:lea    r8,[rip+0xeba8f0]        # 0x1415f6fa4
   14073c6b4:mov    rdx,rax
   14073c6b7:lea    rcx,[rbp+0xb58]
   14073c6be:call   0x1403a3b90
   14073c6c3:mov    r13,rax
   14073c6c6:mov    r8,QWORD PTR [rbp-0x70]
   14073c6ca:add    r8,0x20
   14073c6ce:lea    rdx,[rbp+0x12b8]
   14073c6d5:lea    rcx,[rbp+0x2dd0]
   14073c6dc:call   0x14058a870
   14073c6e1:nop
   14073c6e2:lea    r8,[rip+0xeba8bb]        # 0x1415f6fa4
   14073c6e9:mov    rdx,rax
   14073c6ec:lea    rcx,[rbp+0xb38]
   14073c6f3:call   0x1403a3b90
   14073c6f8:mov    rcx,QWORD PTR [rbp-0x48]
   14073c6fc:mov    QWORD PTR [rbp+0x170],rcx
   14073c703:lea    rcx,[rbp+0x16d0]
   14073c70a:mov    QWORD PTR [rsp+0x50],rcx
   14073c70f:lea    rcx,[rbp+0x28]
   14073c713:mov    QWORD PTR [rsp+0x48],rcx
   14073c718:lea    rcx,[rbp+0x16b0]
   14073c71f:mov    QWORD PTR [rsp+0x40],rcx
   14073c724:mov    BYTE PTR [rsp+0x38],0x0
   14073c729:mov    ecx,DWORD PTR [rbp-0x20]
   14073c72c:mov    DWORD PTR [rsp+0x30],ecx
   14073c730:movzx  ecx,BYTE PTR [rbp-0x80]
   14073c734:mov    BYTE PTR [rsp+0x28],cl
   14073c738:mov    QWORD PTR [rsp+0x20],r13
   14073c73d:mov    r9,rax
   14073c740:lea    r8,[rbp+0x170]
   14073c747:lea    rdx,[rbp-0x38]
   14073c74b:mov    rcx,QWORD PTR [rbp-0x40]
   14073c74f:call   0x140716750
   14073c754:nop
   14073c755:lea    rcx,[rbp+0x2dd0]
   14073c75c:call   0x140066150
   14073c761:nop
   14073c762:lea    rcx,[rbp+0x2df0]
   14073c769:call   0x140066150
   14073c76e:nop
   14073c76f:lea    rcx,[rbp+0x16b0]
   14073c776:call   0x140066150
   14073c77b:nop
   14073c77c:lea    rcx,[rbp+0x16d0]
   14073c783:call   0x140066150
   14073c788:jmp    0x140741893
   14073c78d:lea    rdx,[rip+0xf2cae4]        # 0x141669278
   14073c794:mov    rcx,QWORD PTR [rbp-0x70]
   14073c798:call   0x140546ef0
   14073c79d:test   al,al
   14073c79f:je     0x14073c9ef
   14073c7a5:mov    rax,QWORD PTR [rbp-0x70]
   14073c7a9:sub    r13,rax
   14073c7ac:sar    r13,0x5
   14073c7b0:cmp    r13,0x5
   14073c7b4:jae    0x14073c7c7
   14073c7b6:lea    rcx,[rip+0xf2cad3]        # 0x141669290
   14073c7bd:call   0x140c39b70
   14073c7c2:jmp    0x140741893
   14073c7c7:cmp    r13,0x7
   14073c7cb:jb     0x14073c7ec
   14073c7cd:lea    rdx,[rax+0xc0]
   14073c7d4:lea    rcx,[rbp+0x1e10]
   14073c7db:call   0x140045e70
   14073c7e0:nop
   14073c7e1:mov    r13d,DWORD PTR [rbp-0x78]
   14073c7e5:bts    r13d,0x1e
   14073c7ea:jmp    0x14073c80a
   14073c7ec:lea    rdx,[rip+0xde4a66]        # 0x141521259
   14073c7f3:lea    rcx,[rbp+0x1df0]
   14073c7fa:call   0x140071360
   14073c7ff:mov    r13d,DWORD PTR [rbp-0x78]
   14073c803:or     r13d,0x80000000
   14073c80a:mov    DWORD PTR [rbp-0x78],r13d
   14073c80e:mov    rdx,rax
   14073c811:lea    rcx,[rbp+0x16f0]
   14073c818:call   0x140655640
   14073c81d:nop
   14073c81e:test   r13d,r13d
   14073c821:jns    0x14073c839
   14073c823:btr    r13d,0x1f
   14073c828:mov    DWORD PTR [rbp-0x78],r13d
   14073c82c:lea    rcx,[rbp+0x1df0]
   14073c833:call   0x140066150
   14073c838:nop
   14073c839:bt     r13d,0x1e
   14073c83e:jae    0x14073c855
   14073c840:btr    r13d,0x1e
   14073c845:mov    DWORD PTR [rbp-0x78],r13d
   14073c849:lea    rcx,[rbp+0x1e10]
   14073c850:call   0x140066150
   14073c855:mov    rax,QWORD PTR [rbp-0x68]
   14073c859:mov    rdx,QWORD PTR [rbp-0x70]
   14073c85d:sub    rax,rdx
   14073c860:sar    rax,0x5
   14073c864:cmp    rax,0x5
   14073c868:jbe    0x14073c887
   14073c86a:add    rdx,0xa0
   14073c871:lea    rcx,[rbp+0x1f30]
   14073c878:call   0x140045e70
   14073c87d:mov    QWORD PTR [rbp-0x58],rax
   14073c881:or     DWORD PTR [rbp-0x74],0x1
   14073c885:jmp    0x14073c8a2
   14073c887:lea    rdx,[rip+0xde49cb]        # 0x141521259
   14073c88e:lea    rcx,[rbp+0x1f10]
   14073c895:call   0x140071360
   14073c89a:mov    QWORD PTR [rbp-0x58],rax
   14073c89e:or     DWORD PTR [rbp-0x74],0x2
   14073c8a2:mov    rcx,QWORD PTR [rbp-0x70]
   14073c8a6:sub    rcx,0xffffffffffffff80
   14073c8aa:call   0x140d0bd20
   14073c8af:mov    DWORD PTR [rbp-0x20],eax
   14073c8b2:mov    r13,QWORD PTR [rbp-0x70]
   14073c8b6:lea    rcx,[r13+0x60]
   14073c8ba:call   0x14074cd20
   14073c8bf:mov    BYTE PTR [rbp-0x80],al
   14073c8c2:lea    rax,[rbp+0xbd8]
   14073c8c9:mov    QWORD PTR [rbp-0x10],rax
   14073c8cd:lea    r8,[r13+0x40]
   14073c8d1:lea    rdx,[rbp+0x12b8]
   14073c8d8:lea    rcx,[rbp+0x1ef0]
   14073c8df:call   0x14058a870
   14073c8e4:nop
   14073c8e5:lea    r8,[rip+0xeba6b8]        # 0x1415f6fa4
   14073c8ec:mov    rdx,rax
   14073c8ef:lea    rcx,[rbp+0xbd8]
   14073c8f6:call   0x1403a3b90
   14073c8fb:mov    r13,rax
   14073c8fe:mov    r8,QWORD PTR [rbp-0x70]
   14073c902:add    r8,0x20
   14073c906:lea    rdx,[rbp+0x12b8]
   14073c90d:lea    rcx,[rbp+0x1e70]
   14073c914:call   0x14058a870
   14073c919:nop
   14073c91a:lea    r8,[rip+0xeba683]        # 0x1415f6fa4
   14073c921:mov    rdx,rax
   14073c924:lea    rcx,[rbp+0xbf8]
   14073c92b:call   0x1403a3b90
   14073c930:mov    rcx,QWORD PTR [rbp-0x48]
   14073c934:mov    QWORD PTR [rbp+0x178],rcx
   14073c93b:lea    rcx,[rbp+0x16f0]
   14073c942:mov    QWORD PTR [rsp+0x50],rcx
   14073c947:lea    rcx,[rbp+0x28]
   14073c94b:mov    QWORD PTR [rsp+0x48],rcx
   14073c950:mov    rcx,QWORD PTR [rbp-0x58]
   14073c954:mov    QWORD PTR [rsp+0x40],rcx
   14073c959:mov    BYTE PTR [rsp+0x38],0x1
   14073c95e:mov    ecx,DWORD PTR [rbp-0x20]
   14073c961:mov    DWORD PTR [rsp+0x30],ecx
   14073c965:movzx  ecx,BYTE PTR [rbp-0x80]
   14073c969:mov    BYTE PTR [rsp+0x28],cl
   14073c96d:mov    QWORD PTR [rsp+0x20],r13
   14073c972:mov    r9,rax
   14073c975:lea    r8,[rbp+0x178]
   14073c97c:lea    rdx,[rbp-0x38]
   14073c980:mov    rcx,QWORD PTR [rbp-0x40]
   14073c984:call   0x140716750
   14073c989:nop
   14073c98a:lea    rcx,[rbp+0x1e70]
   14073c991:call   0x140066150
   14073c996:nop
   14073c997:lea    rcx,[rbp+0x1ef0]
   14073c99e:call   0x140066150
   14073c9a3:nop
   14073c9a4:mov    r13d,DWORD PTR [rbp-0x74]
   14073c9a8:test   r13b,0x2
   14073c9ac:je     0x14073c9c3
   14073c9ae:and    r13d,0xfffffffd
   14073c9b2:mov    DWORD PTR [rbp-0x74],r13d
   14073c9b6:lea    rcx,[rbp+0x1f10]
   14073c9bd:call   0x140066150
   14073c9c2:nop
   14073c9c3:test   r13b,0x1
   14073c9c7:je     0x14073c9de
   14073c9c9:and    r13d,0xfffffffe
   14073c9cd:mov    DWORD PTR [rbp-0x74],r13d
   14073c9d1:lea    rcx,[rbp+0x1f30]
   14073c9d8:call   0x140066150
   14073c9dd:nop
   14073c9de:lea    rcx,[rbp+0x16f0]
   14073c9e5:call   0x140066150
   14073c9ea:jmp    0x140741893
   14073c9ef:lea    rdx,[rip+0xf2c8c2]        # 0x1416692b8
   14073c9f6:mov    rcx,QWORD PTR [rbp-0x70]
   14073c9fa:call   0x140546ef0
   14073c9ff:test   al,al
   14073ca01:je     0x14073cc0b
   14073ca07:mov    rax,QWORD PTR [rbp-0x70]
   14073ca0b:sub    r13,rax
   14073ca0e:sar    r13,0x5
   14073ca12:cmp    r13,0x8
   14073ca16:jae    0x14073ca29
   14073ca18:lea    rcx,[rip+0xf2c839]        # 0x141669258
   14073ca1f:call   0x140c39b70
   14073ca24:jmp    0x140741893
   14073ca29:cmp    r13,0x9
   14073ca2d:jb     0x14073ca4d
   14073ca2f:lea    rdx,[rax+0x100]
   14073ca36:lea    rcx,[rbp+0x1f70]
   14073ca3d:call   0x140045e70
   14073ca42:nop
   14073ca43:mov    r13d,DWORD PTR [rbp-0x74]
   14073ca47:or     r13d,0x4
   14073ca4b:jmp    0x14073ca68
   14073ca4d:lea    rdx,[rip+0xde4805]        # 0x141521259
   14073ca54:lea    rcx,[rbp+0x1f50]
   14073ca5b:call   0x140071360
   14073ca60:mov    r13d,DWORD PTR [rbp-0x74]
   14073ca64:or     r13d,0x8
   14073ca68:mov    DWORD PTR [rbp-0x74],r13d
   14073ca6c:mov    rdx,rax
   14073ca6f:lea    rcx,[rbp+0x1710]
   14073ca76:call   0x140655640
   14073ca7b:nop
   14073ca7c:test   r13b,0x8
   14073ca80:je     0x14073ca97
   14073ca82:and    r13d,0xfffffff7
   14073ca86:mov    DWORD PTR [rbp-0x74],r13d
   14073ca8a:lea    rcx,[rbp+0x1f50]
   14073ca91:call   0x140066150
   14073ca96:nop
   14073ca97:test   r13b,0x4
   14073ca9b:je     0x14073cab1
   14073ca9d:and    r13d,0xfffffffb
   14073caa1:mov    DWORD PTR [rbp-0x74],r13d
   14073caa5:lea    rcx,[rbp+0x1f70]
   14073caac:call   0x140066150
   14073cab1:mov    rcx,QWORD PTR [rbp-0x70]
   14073cab5:add    rcx,0xe0
   14073cabc:call   0x140d0bd20
   14073cac1:mov    r13d,eax
   14073cac4:mov    rcx,QWORD PTR [rbp-0x70]
   14073cac8:add    rcx,0xc0
   14073cacf:call   0x140d0bd20
   14073cad4:mov    DWORD PTR [rbp+0xc8],eax
   14073cada:mov    DWORD PTR [rbp+0xcc],r13d
   14073cae1:mov    rcx,QWORD PTR [rbp-0x70]
   14073cae5:lea    rax,[rcx+0xa0]
   14073caec:mov    QWORD PTR [rbp-0x58],rax
   14073caf0:sub    rcx,0xffffffffffffff80
   14073caf4:call   0x140d0bd20
   14073caf9:mov    DWORD PTR [rbp-0x20],eax
   14073cafc:mov    r13,QWORD PTR [rbp-0x70]
   14073cb00:lea    rcx,[r13+0x60]
   14073cb04:call   0x14074cd20
   14073cb09:mov    BYTE PTR [rbp-0x80],al
   14073cb0c:lea    rax,[rbp+0xc18]
   14073cb13:mov    QWORD PTR [rbp-0x10],rax
   14073cb17:lea    r8,[r13+0x40]
   14073cb1b:lea    rdx,[rbp+0x12b8]
   14073cb22:lea    rcx,[rbp+0x2130]
   14073cb29:call   0x14058a870
   14073cb2e:nop
   14073cb2f:lea    r8,[rip+0xeba46e]        # 0x1415f6fa4
   14073cb36:mov    rdx,rax
   14073cb39:lea    rcx,[rbp+0xc18]
   14073cb40:call   0x1403a3b90
   14073cb45:mov    r13,rax
   14073cb48:mov    r8,QWORD PTR [rbp-0x70]
   14073cb4c:add    r8,0x20
   14073cb50:lea    rdx,[rbp+0x12b8]
   14073cb57:lea    rcx,[rbp+0x20d0]
   14073cb5e:call   0x14058a870
   14073cb63:nop
   14073cb64:lea    r8,[rip+0xeba439]        # 0x1415f6fa4
   14073cb6b:mov    rdx,rax
   14073cb6e:lea    rcx,[rbp+0xc38]
   14073cb75:call   0x1403a3b90
   14073cb7a:mov    rcx,QWORD PTR [rbp-0x48]
   14073cb7e:mov    QWORD PTR [rbp+0x180],rcx
   14073cb85:lea    rcx,[rbp+0x1710]
   14073cb8c:mov    QWORD PTR [rsp+0x58],rcx
   14073cb91:lea    rcx,[rbp+0x28]
   14073cb95:mov    QWORD PTR [rsp+0x50],rcx
   14073cb9a:mov    BYTE PTR [rsp+0x48],0x0
   14073cb9f:lea    rcx,[rbp+0xc8]
   14073cba6:mov    QWORD PTR [rsp+0x40],rcx
   14073cbab:mov    rcx,QWORD PTR [rbp-0x58]
   14073cbaf:mov    QWORD PTR [rsp+0x38],rcx
   14073cbb4:mov    ecx,DWORD PTR [rbp-0x20]
   14073cbb7:mov    DWORD PTR [rsp+0x30],ecx
   14073cbbb:movzx  ecx,BYTE PTR [rbp-0x80]
   14073cbbf:mov    BYTE PTR [rsp+0x28],cl
   14073cbc3:mov    QWORD PTR [rsp+0x20],r13
   14073cbc8:mov    r9,rax
   14073cbcb:lea    r8,[rbp+0x180]
   14073cbd2:lea    rdx,[rbp-0x38]
   14073cbd6:mov    rcx,QWORD PTR [rbp-0x40]
   14073cbda:call   0x140715a70
   14073cbdf:nop
   14073cbe0:lea    rcx,[rbp+0x20d0]
   14073cbe7:call   0x140066150
   14073cbec:nop
   14073cbed:lea    rcx,[rbp+0x2130]
   14073cbf4:call   0x140066150
   14073cbf9:nop
   14073cbfa:lea    rcx,[rbp+0x1710]
   14073cc01:call   0x140066150
   14073cc06:jmp    0x140741893
   14073cc0b:lea    rdx,[rip+0xf2c6be]        # 0x1416692d0
   14073cc12:mov    rcx,QWORD PTR [rbp-0x70]
   14073cc16:call   0x140546ef0
   14073cc1b:test   al,al
   14073cc1d:je     0x14073ce27
   14073cc23:mov    rax,QWORD PTR [rbp-0x70]
   14073cc27:sub    r13,rax
   14073cc2a:sar    r13,0x5
   14073cc2e:cmp    r13,0x8
   14073cc32:jae    0x14073cc45
   14073cc34:lea    rcx,[rip+0xf2c61d]        # 0x141669258
   14073cc3b:call   0x140c39b70
   14073cc40:jmp    0x140741893
   14073cc45:cmp    r13,0x9
   14073cc49:jb     0x14073cc69
   14073cc4b:lea    rdx,[rax+0x100]
   14073cc52:lea    rcx,[rbp+0x2170]
   14073cc59:call   0x140045e70
   14073cc5e:nop
   14073cc5f:mov    r13d,DWORD PTR [rbp-0x74]
   14073cc63:or     r13d,0x10
   14073cc67:jmp    0x14073cc84
   14073cc69:lea    rdx,[rip+0xde45e9]        # 0x141521259
   14073cc70:lea    rcx,[rbp+0x2150]
   14073cc77:call   0x140071360
   14073cc7c:mov    r13d,DWORD PTR [rbp-0x74]
   14073cc80:or     r13d,0x20
   14073cc84:mov    DWORD PTR [rbp-0x74],r13d
   14073cc88:mov    rdx,rax
   14073cc8b:lea    rcx,[rbp+0x1730]
   14073cc92:call   0x140655640
   14073cc97:nop
   14073cc98:test   r13b,0x20
   14073cc9c:je     0x14073ccb3
   14073cc9e:and    r13d,0xffffffdf
   14073cca2:mov    DWORD PTR [rbp-0x74],r13d
   14073cca6:lea    rcx,[rbp+0x2150]
   14073ccad:call   0x140066150
   14073ccb2:nop
   14073ccb3:test   r13b,0x10
   14073ccb7:je     0x14073cccd
   14073ccb9:and    r13d,0xffffffef
   14073ccbd:mov    DWORD PTR [rbp-0x74],r13d
   14073ccc1:lea    rcx,[rbp+0x2170]
   14073ccc8:call   0x140066150
   14073cccd:mov    rcx,QWORD PTR [rbp-0x70]
   14073ccd1:add    rcx,0xe0
   14073ccd8:call   0x140d0bd20
   14073ccdd:mov    r13d,eax
   14073cce0:mov    rcx,QWORD PTR [rbp-0x70]
   14073cce4:add    rcx,0xc0
   14073cceb:call   0x140d0bd20
   14073ccf0:mov    DWORD PTR [rbp+0xd0],eax
   14073ccf6:mov    DWORD PTR [rbp+0xd4],r13d
   14073ccfd:mov    rcx,QWORD PTR [rbp-0x70]
   14073cd01:lea    rax,[rcx+0xa0]
   14073cd08:mov    QWORD PTR [rbp-0x58],rax
   14073cd0c:sub    rcx,0xffffffffffffff80
   14073cd10:call   0x140d0bd20
   14073cd15:mov    DWORD PTR [rbp-0x20],eax
   14073cd18:mov    r13,QWORD PTR [rbp-0x70]
   14073cd1c:lea    rcx,[r13+0x60]
   14073cd20:call   0x14074cd20
   14073cd25:mov    BYTE PTR [rbp-0x80],al
   14073cd28:lea    rax,[rbp+0xc58]
   14073cd2f:mov    QWORD PTR [rbp-0x10],rax
   14073cd33:lea    r8,[r13+0x40]
   14073cd37:lea    rdx,[rbp+0x12b8]
   14073cd3e:lea    rcx,[rbp+0x2250]
   14073cd45:call   0x14058a870
   14073cd4a:nop
   14073cd4b:lea    r8,[rip+0xeba252]        # 0x1415f6fa4
   14073cd52:mov    rdx,rax
   14073cd55:lea    rcx,[rbp+0xc58]
   14073cd5c:call   0x1403a3b90
   14073cd61:mov    r13,rax
   14073cd64:mov    r8,QWORD PTR [rbp-0x70]
   14073cd68:add    r8,0x20
   14073cd6c:lea    rdx,[rbp+0x12b8]
   14073cd73:lea    rcx,[rbp+0x2230]
   14073cd7a:call   0x14058a870
   14073cd7f:nop
   14073cd80:lea    r8,[rip+0xeba21d]        # 0x1415f6fa4
   14073cd87:mov    rdx,rax
   14073cd8a:lea    rcx,[rbp+0xc78]
   14073cd91:call   0x1403a3b90
   14073cd96:mov    rcx,QWORD PTR [rbp-0x48]
   14073cd9a:mov    QWORD PTR [rbp+0x188],rcx
   14073cda1:lea    rcx,[rbp+0x1730]
   14073cda8:mov    QWORD PTR [rsp+0x58],rcx
   14073cdad:lea    rcx,[rbp+0x28]
   14073cdb1:mov    QWORD PTR [rsp+0x50],rcx
   14073cdb6:mov    BYTE PTR [rsp+0x48],0x1
   14073cdbb:lea    rcx,[rbp+0xd0]
   14073cdc2:mov    QWORD PTR [rsp+0x40],rcx
   14073cdc7:mov    rcx,QWORD PTR [rbp-0x58]
   14073cdcb:mov    QWORD PTR [rsp+0x38],rcx
   14073cdd0:mov    ecx,DWORD PTR [rbp-0x20]
   14073cdd3:mov    DWORD PTR [rsp+0x30],ecx
   14073cdd7:movzx  ecx,BYTE PTR [rbp-0x80]
   14073cddb:mov    BYTE PTR [rsp+0x28],cl
   14073cddf:mov    QWORD PTR [rsp+0x20],r13
   14073cde4:mov    r9,rax
   14073cde7:lea    r8,[rbp+0x188]
   14073cdee:lea    rdx,[rbp-0x38]
   14073cdf2:mov    rcx,QWORD PTR [rbp-0x40]
   14073cdf6:call   0x140715a70
   14073cdfb:nop
   14073cdfc:lea    rcx,[rbp+0x2230]
   14073ce03:call   0x140066150
   14073ce08:nop
   14073ce09:lea    rcx,[rbp+0x2250]
   14073ce10:call   0x140066150
   14073ce15:nop
   14073ce16:lea    rcx,[rbp+0x1730]
   14073ce1d:call   0x140066150
   14073ce22:jmp    0x140741893
   14073ce27:lea    rdx,[rip+0xf2c4ba]        # 0x1416692e8
   14073ce2e:mov    rcx,QWORD PTR [rbp-0x70]
   14073ce32:call   0x140546ef0
   14073ce37:test   al,al
   14073ce39:je     0x14073cfb5
   14073ce3f:mov    rax,QWORD PTR [rbp-0x70]
   14073ce43:sub    r13,rax
   14073ce46:sar    r13,0x5
   14073ce4a:cmp    r13,0x5
   14073ce4e:jae    0x14073ce61
   14073ce50:lea    rcx,[rip+0xf2c401]        # 0x141669258
   14073ce57:call   0x140c39b70
   14073ce5c:jmp    0x140741893
   14073ce61:cmp    r13,0x6
   14073ce65:jb     0x14073ce85
   14073ce67:lea    rdx,[rax+0xa0]
   14073ce6e:lea    rcx,[rbp+0x2290]
   14073ce75:call   0x140045e70
   14073ce7a:nop
   14073ce7b:mov    r13d,DWORD PTR [rbp-0x74]
   14073ce7f:or     r13d,0x40
   14073ce83:jmp    0x14073cea1
   14073ce85:lea    rdx,[rip+0xde43cd]        # 0x141521259
   14073ce8c:lea    rcx,[rbp+0x2270]
   14073ce93:call   0x140071360
   14073ce98:mov    r13d,DWORD PTR [rbp-0x74]
   14073ce9c:bts    r13d,0x7
   14073cea1:mov    DWORD PTR [rbp-0x74],r13d
   14073cea5:mov    rdx,rax
   14073cea8:lea    rcx,[rbp+0x1750]
   14073ceaf:call   0x140655640
   14073ceb4:nop
   14073ceb5:test   r13b,r13b
   14073ceb8:jns    0x14073ced0
   14073ceba:btr    r13d,0x7
   14073cebf:mov    DWORD PTR [rbp-0x74],r13d
   14073cec3:lea    rcx,[rbp+0x2270]
   14073ceca:call   0x140066150
   14073cecf:nop
   14073ced0:test   r13b,0x40
   14073ced4:je     0x14073ceea
   14073ced6:and    r13d,0xffffffbf
   14073ceda:mov    DWORD PTR [rbp-0x74],r13d
   14073cede:lea    rcx,[rbp+0x2290]
   14073cee5:call   0x140066150
   14073ceea:mov    rcx,QWORD PTR [rbp-0x70]
   14073ceee:sub    rcx,0xffffffffffffff80
   14073cef2:call   0x140d0bd20
   14073cef7:mov    DWORD PTR [rbp-0x20],eax
   14073cefa:mov    rcx,QWORD PTR [rbp-0x70]
   14073cefe:add    rcx,0x60
   14073cf02:call   0x140d0bd20
   14073cf07:mov    DWORD PTR [rbp+0x18],eax
   14073cf0a:mov    rcx,QWORD PTR [rbp-0x70]
   14073cf0e:add    rcx,0x40
   14073cf12:call   0x140d0bd20
   14073cf17:mov    r13d,eax
   14073cf1a:mov    r8,QWORD PTR [rbp-0x70]
   14073cf1e:add    r8,0x20
   14073cf22:lea    rdx,[rbp+0x12b8]
   14073cf29:lea    rcx,[rbp+0x2330]
   14073cf30:call   0x14058a870
   14073cf35:nop
   14073cf36:lea    r8,[rip+0xeba067]        # 0x1415f6fa4
   14073cf3d:mov    rdx,rax
   14073cf40:lea    rcx,[rbp+0xc98]
   14073cf47:call   0x1403a3b90
   14073cf4c:mov    rcx,QWORD PTR [rbp-0x48]
   14073cf50:mov    QWORD PTR [rbp+0x190],rcx
   14073cf57:lea    rcx,[rbp+0x1750]
   14073cf5e:mov    QWORD PTR [rsp+0x40],rcx
   14073cf63:lea    rcx,[rbp+0x28]
   14073cf67:mov    QWORD PTR [rsp+0x38],rcx
   14073cf6c:mov    ecx,DWORD PTR [rbp-0x20]
   14073cf6f:mov    DWORD PTR [rsp+0x30],ecx
   14073cf73:mov    ecx,DWORD PTR [rbp+0x18]
   14073cf76:mov    DWORD PTR [rsp+0x28],ecx
   14073cf7a:mov    DWORD PTR [rsp+0x20],r13d
   14073cf7f:mov    r9,rax
   14073cf82:lea    r8,[rbp+0x190]
   14073cf89:lea    rdx,[rbp-0x38]
   14073cf8d:mov    rcx,QWORD PTR [rbp-0x40]
   14073cf91:call   0x14072e840
   14073cf96:nop
   14073cf97:lea    rcx,[rbp+0x2330]
   14073cf9e:call   0x140066150
   14073cfa3:nop
   14073cfa4:lea    rcx,[rbp+0x1750]
   14073cfab:call   0x140066150
   14073cfb0:jmp    0x140741893
