
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

uint FUN_1402bd8e4(longlong param_1,longlong param_2,char param_3)

{
  char cVar1;
  undefined2 uVar2;
  ushort uVar3;
  short sVar4;
  uint uVar5;
  int iVar6;
  undefined4 uVar7;
  int iVar8;
  int iVar9;
  uint uVar10;
  longlong lVar11;
  undefined8 uVar12;
  ulonglong uVar13;
  undefined8 uVar14;
  ulonglong uVar15;
  longlong lVar16;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *pbVar17;
  byte bVar18;
  char *_Str;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> **ppbVar19;
  uint uVar20;
  char *_Str_00;
  int *piVar21;
  bool bVar22;
  float fVar23;
  ulonglong extraout_XMM0_Qa;
  ulonglong uVar24;
  undefined1 auStack_118 [32];
  uint local_f8;
  undefined8 local_f0;
  longlong local_e8;
  longlong local_e0;
  longlong local_d8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_d0;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_c8;
  longlong local_c0;
  longlong local_b8;
  char *local_a8;
  longlong local_a0;
  undefined8 local_90;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_88;
  undefined7 uStack_87;
  undefined8 local_78;
  ulonglong local_70;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_68;
  undefined7 uStack_67;
  longlong local_58;
  ulonglong local_50;
  ulonglong local_48;
  
  local_90 = 0xfffffffffffffffe;
  local_48 = DAT_1403fff60 ^ (ulonglong)auStack_118;
  if (param_2 == 0) {
    return 0;
  }
  if (param_3 == '\0') {
    uVar3 = FUN_140292ca0(param_2);
    lVar11 = FUN_1400a20d8();
    piVar21 = (int *)((ulonglong)uVar3 * 0x378 + *(longlong *)(lVar11 + 8));
    uVar2 = FUN_140292ca0(param_2);
    uVar12 = FUN_1400a6ea0();
    local_d8 = FUN_1402a5bcc(uVar12,uVar2,0);
    uVar3 = *(ushort *)(param_2 + 0xe);
  }
  else {
    DAT_14050be8c = DAT_14050be8c + 0x36;
    uVar3 = *(ushort *)(param_2 + 6);
    lVar11 = FUN_1400a20d8();
    piVar21 = (int *)((ulonglong)uVar3 * 0x378 + *(longlong *)(lVar11 + 8));
    uVar12 = FUN_1400a6ea0();
    local_d8 = FUN_1402a5bcc(uVar12,*(undefined2 *)(param_2 + 6),0);
    uVar3 = *(ushort *)(param_2 + 0x10);
    DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
  }
  iVar6 = piVar21[0x19];
  uVar5 = (uint)uVar3;
  if ((iVar6 == 2) || (iVar6 == 5)) {
    uVar5 = ((uint)(uVar3 >> 3) + (uint)*(byte *)((longlong)piVar21 + 0x61)) *
            *(int *)(local_d8 + 0x80) + (uint)*(byte *)(piVar21 + 0x18) + (uVar5 & 7);
  }
  else {
    if (((iVar6 == 3) || (iVar6 == 8)) || (iVar6 == 7)) {
      uVar20 = (uint)*(byte *)(piVar21 + 0x18);
      uVar5 = (uint)*(byte *)((longlong)piVar21 + 0x61) * *(int *)(local_d8 + 0x80) + uVar5;
    }
    else {
      if (((iVar6 != 4) && (iVar6 != 9)) && (iVar6 != 1)) {
        if (iVar6 == 6) {
          DAT_14050be90 = DAT_14050be90 + 4.0;
          iVar6 = *(int *)(local_d8 + 0x80);
          iVar8 = FUN_1402c1318(*(undefined2 *)(param_2 + 0xc));
          uVar5 = (uint)*(byte *)(piVar21 + 0x18) +
                  iVar8 + (uint)*(byte *)((longlong)piVar21 + 0x61) * iVar6;
          DAT_14050be8c = DAT_14050be8c + 0x25;
        }
        goto LAB_1402bda98;
      }
      uVar20 = (uint)*(byte *)((longlong)piVar21 + 0x61) * *(int *)(local_d8 + 0x80);
      uVar5 = (uint)*(byte *)(piVar21 + 0x18);
    }
    uVar5 = uVar20 + uVar5;
  }
LAB_1402bda98:
  if (((piVar21[0x19] == 1) && ((*(byte *)(piVar21 + 0xb9) & 1) != 0)) &&
     ((*(byte *)(param_2 + 8) >> 6 & 1) != 0)) {
    local_50 = 0xf;
    local_58 = 0;
    local_68 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(&local_68,&DAT_14036c79c,1);
    FUN_14008d238(&local_c0,piVar21 + 0xba);
    if (0xf < local_50) {
      FUN_140004184(CONCAT71(uStack_67,local_68));
    }
    local_50 = 0xf;
    local_58 = 0;
    local_68 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    lVar11 = local_b8 - local_c0 >> 5;
    if (lVar11 != 0) {
      iVar6 = (int)lVar11;
      uVar20 = iVar6 * 2 - 3;
      if ((*(byte *)(piVar21 + 0xb9) & 2) == 0) {
        uVar20 = iVar6 - 1;
      }
      iVar6 = FUN_1402d3d58();
      if (iVar6 % 100 == 0x13) {
        DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
      }
      uVar12 = FUN_1400a2050();
      uVar7 = FUN_1400077e8(uVar12);
      uVar13 = FUN_140008a88(uVar7);
      uVar13 = ((uVar13 & 0xffffffff) / (ulonglong)(uint)piVar21[0x43]) % (ulonglong)uVar20;
      lVar11 = local_b8 - local_c0 >> 5;
      if (lVar11 - 1U <= uVar13) {
        DAT_14050be8c = DAT_14050be8c + 0x49;
        uVar13 = (ulonglong)(((int)lVar11 - (int)(uVar13 % (lVar11 - 1U))) - 3);
        DAT_14050be90 = DAT_14050be90 + 205777.0;
      }
      local_70 = 0xf;
      local_78 = 0;
      local_88 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(&local_88,&DAT_14036c7d4,1);
      FUN_14008d238(&local_a8,uVar13 * 0x20 + local_c0);
      if (0xf < local_70) {
        FUN_140004184(CONCAT71(uStack_87,local_88));
      }
      DAT_14050be90 = DAT_14050be90 + 9.0;
      if (1 < (ulonglong)(local_a0 - (longlong)local_a8 >> 5)) {
        if (DAT_14050be90 < 182.108) {
          DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
        }
        _Str_00 = local_a8;
        if (0xf < *(ulonglong *)(local_a8 + 0x18)) {
          _Str_00 = *(char **)local_a8;
        }
        _Str = local_a8 + 0x20;
        if (0xf < *(ulonglong *)(local_a8 + 0x38)) {
          _Str = *(char **)_Str;
        }
        iVar6 = *(int *)(local_d8 + 0x80);
        iVar8 = FID_conflict_atoi(_Str);
        iVar9 = FID_conflict_atoi(_Str_00);
        uVar5 = iVar8 * iVar6 + iVar9;
      }
      FUN_14000bc94(&local_a8);
    }
    FUN_14000bc94(&local_c0);
  }
  if ((piVar21[0x19] != 4) && (piVar21[0x19] != 9)) goto LAB_1402bdf15;
  lVar11 = FUN_14029f354(*(longlong *)(param_1 + 8) + 0x10,*(undefined1 *)(param_2 + 10),
                         *(byte *)(param_2 + 0xb) + 1);
  DAT_14050be8c = DAT_14050be8c + 1;
  if ((lVar11 != 0) &&
     ((cVar1 = FUN_14028e780(lVar11,0,*(undefined8 *)(param_1 + 8),0), cVar1 != '\0' &&
      (cVar1 = FUN_14028ef34(lVar11), cVar1 == '\0')))) {
    DAT_14050be90 = DAT_14050be90 + 9.0;
    goto LAB_1402bdd68;
  }
  lVar11 = FUN_14029f354(*(longlong *)(param_1 + 8) + 0x10,*(undefined1 *)(param_2 + 10),
                         *(byte *)(param_2 + 0xb) - 1);
  if (((lVar11 != 0) &&
      (cVar1 = FUN_14028e780(lVar11,0,*(undefined8 *)(param_1 + 8),1), cVar1 != '\0')) &&
     (cVar1 = FUN_14028ef34(lVar11), cVar1 == '\0')) {
LAB_1402bddb4:
    uVar5 = uVar5 + 1;
LAB_1402bdf15:
    if (param_3 == '\0') goto LAB_1402bdf1e;
    piVar21 = (int *)0x0;
    if (*(short *)(param_2 + 6) != 0) {
      DAT_14050be8c = DAT_14050be8c + 1;
      uVar3 = *(ushort *)(param_2 + 6);
      lVar11 = FUN_1400a20d8();
      piVar21 = (int *)((ulonglong)uVar3 * 0x378 + *(longlong *)(lVar11 + 8));
    }
    if ((*(short *)(param_2 + 6) == 0xde4) && ((*(byte *)(param_2 + 9) & 1) != 0)) {
      uVar5 = uVar5 + 0x20;
    }
    if ((*(short *)(param_2 + 6) == 0x1d22) && ((*(byte *)(param_2 + 9) & 1) != 0)) {
      uVar5 = uVar5 + 0x40;
    }
    if (*(short *)(param_2 + 6) == 0x1a0c) {
      uVar5 = uVar5 + (*(byte *)(param_2 + 10) >> 1 & 1);
    }
    lVar11 = local_d8;
    uVar10 = uVar5;
    if (piVar21 == (int *)0x0) goto LAB_1402bf764;
    iVar6 = piVar21[1];
    if (iVar6 == 0x16) {
      if (*(char *)(param_2 + 0x54) != '\0') {
        DAT_14050be90 = DAT_14050be90 + 40814.5;
        *(undefined1 *)(param_2 + 0x54) = 0;
        if (piVar21[0x19] == 5) {
          if ((*(byte *)(param_2 + 9) & 1) == 0) {
            DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
            FUN_140292bec(param_2);
          }
          local_d0 = &local_88;
          local_78 = 0;
          local_70 = 0;
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                    (&local_88,false,0);
          FUN_140004d38(&local_88,piVar21 + 0x3a,0,0xffffffffffffffff);
          uVar12 = FUN_14028f8e4(param_2,&local_c8);
          uVar14 = FUN_1400a6e70();
          FUN_1401a8bf8(uVar14,uVar12,&local_88);
        }
        else {
          uVar12 = FUN_1400a2050();
          uVar7 = FUN_1400077e8(uVar12);
          uVar20 = FUN_140008a88(uVar7);
          if (*(uint *)(param_2 + 0x50) <= uVar20) {
            local_d0 = &local_88;
            local_78 = 0;
            local_70 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (&local_88,false,0);
            FUN_140004d38(&local_88,piVar21 + 0x3a,0,0xffffffffffffffff);
            uVar12 = FUN_14028f8e4(param_2,&local_c8);
            uVar14 = FUN_1400a6e70();
            FUN_1401a8bf8(uVar14,uVar12,&local_88);
          }
          FUN_140292b3c(param_2,piVar21[0x43]);
        }
      }
      uVar12 = FUN_1400a2050();
      uVar7 = FUN_1400077e8(uVar12);
      uVar20 = FUN_140008a88(uVar7);
      lVar11 = local_d8;
      if ((uVar20 < *(uint *)(param_2 + 0x50)) || ((*(ushort *)(param_2 + 8) & 0x100) != 0)) {
        if (piVar21[0x19] == 5) {
          uVar10 = piVar21[0x43];
        }
        else {
          iVar6 = FUN_1402d3d58();
          lVar11 = local_d8;
          uVar10 = uVar5 + 1;
          if (iVar6 % 100 == 1) {
            DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
          }
        }
      }
      goto LAB_1402bf764;
    }
    if (iVar6 != 0x17) {
      if ((iVar6 == 0x1c) &&
         (cVar1 = FUN_1402bd524(param_1,*(undefined1 *)(param_2 + 10),*(undefined1 *)(param_2 + 0xb)
                               ), lVar11 = local_d8, cVar1 != '\0')) {
        uVar10 = uVar5 + 1;
      }
      goto LAB_1402bf764;
    }
    if ((*(byte *)(param_2 + 9) & 1) == 0) goto LAB_1402bf764;
    uVar20 = piVar21[0x43];
    uVar13 = FUN_140008a88(0);
    if (((uVar13 & 0xffffffff) / (ulonglong)uVar20 & 1) == 0) {
      DAT_14050be90 = DAT_14050be90 + 89766.4;
LAB_1402bf590:
      lVar11 = local_d8;
      uVar10 = uVar5 + 2;
      goto LAB_1402bf764;
    }
LAB_1402bf571:
    lVar11 = local_d8;
    uVar10 = uVar5 + 1;
    goto LAB_1402bf764;
  }
  lVar11 = FUN_14029f354(*(longlong *)(param_1 + 8) + 0x10,*(byte *)(param_2 + 10) - 1,
                         *(undefined1 *)(param_2 + 0xb));
  if (((lVar11 != 0) &&
      (cVar1 = FUN_14028e780(lVar11,0,*(undefined8 *)(param_1 + 8),1), cVar1 != '\0')) &&
     (cVar1 = FUN_14028ef34(lVar11), cVar1 == '\0')) goto LAB_1402bdf15;
  lVar11 = FUN_14029f354(*(longlong *)(param_1 + 8) + 0x10);
  DAT_14050be8c = DAT_14050be8c + 1;
  if (((lVar11 != 0) &&
      (cVar1 = FUN_14028e780(lVar11,0,*(undefined8 *)(param_1 + 8),1), cVar1 != '\0')) &&
     (cVar1 = FUN_14028ef34(lVar11), cVar1 == '\0')) {
LAB_1402bde4d:
    uVar5 = uVar5 + 2;
    goto LAB_1402bdf15;
  }
  if (param_3 != '\0') {
    lVar11 = FUN_14029f354(*(longlong *)(param_1 + 8) + 0x10);
    if ((lVar11 != 0) && (*(short *)(lVar11 + 6) != 0)) goto LAB_1402bdd68;
    lVar11 = FUN_14029f354(*(longlong *)(param_1 + 8) + 0x10);
    if ((lVar11 != 0) && (*(short *)(lVar11 + 6) != 0)) goto LAB_1402bddb4;
    lVar11 = FUN_14029f354(*(longlong *)(param_1 + 8) + 0x10);
    if ((lVar11 == 0) || (*(short *)(lVar11 + 6) == 0)) {
      lVar11 = FUN_14029f354(*(longlong *)(param_1 + 8) + 0x10);
      if ((lVar11 != 0) && (*(short *)(lVar11 + 6) != 0)) goto LAB_1402bde4d;
      uVar5 = uVar5 + 4;
    }
    goto LAB_1402bdf15;
  }
  if (piVar21[0x19] != 4) {
LAB_1402bdd68:
    uVar5 = uVar5 + 3;
    goto LAB_1402bdf15;
  }
  uVar5 = uVar5 + 4;
LAB_1402bdf1e:
  DAT_14050be8c = DAT_14050be8c + 1;
  uVar20 = uVar5;
  if (*piVar21 == 0xe02) {
    lVar11 = FUN_14029f354(*(longlong *)(param_1 + 8) + 0x10,*(byte *)(param_2 + 10) - 1);
    if ((lVar11 == 0) || (cVar1 = FUN_14028e754(lVar11), cVar1 == '\0')) {
      FUN_140292c44(param_2);
    }
    else {
      DAT_14050be8c = DAT_14050be8c + 1;
      FUN_140292bec(param_2,0x20);
      DAT_14050be90 = DAT_14050be90 + 20469.4;
      lVar11 = FUN_14029f354(*(longlong *)(param_1 + 8) + 0x10);
      if (DAT_14050be90 < 166.063) {
        DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
      }
      if ((lVar11 != 0) && (cVar1 = FUN_14028e754(lVar11), cVar1 != '\0')) {
        uVar20 = uVar5 + 1;
      }
    }
  }
  if (*piVar21 == 0x125c) {
    if (DAT_14050be90 < 153.759) {
      DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
    }
    lVar11 = FUN_14029f354(*(longlong *)(param_1 + 8) + 0x10,*(byte *)(param_2 + 10) - 1);
    if ((lVar11 == 0) || (cVar1 = FUN_14028e754(lVar11), cVar1 == '\0')) {
      FUN_140292c44(param_2);
    }
    else {
      FUN_140292bec(param_2);
    }
    uVar12 = FUN_1400a6e70();
    lVar11 = FUN_1401a9618(uVar12);
    if (lVar11 != 0) {
      uVar12 = FUN_1400a6e70();
      lVar11 = FUN_1401a9618(uVar12);
      cVar1 = FUN_14025c254(lVar11 + 0x358);
      if (cVar1 != '\0') {
        uVar20 = uVar20 + *(int *)(local_d8 + 0x80);
      }
    }
  }
  if (((((piVar21[0x1b] == 3) || (piVar21[0x1b] == 6)) || (*piVar21 == 0x125a)) ||
      ((uVar5 = *piVar21 - 0x12e2, uVar5 < 5 && ((0x15U >> (uVar5 & 0x1f) & 1) != 0)))) ||
     (piVar21[0x1b] == 0xb)) {
    uVar12 = FUN_1400a6e70();
    lVar11 = FUN_1401a9618(uVar12);
    if (lVar11 != 0) {
      uVar12 = FUN_1400a6e70();
      lVar11 = FUN_1401a9618(uVar12);
      if (((*(char *)(lVar11 + 0x31c) == '\0') && ((*piVar21 - 0x12e2U & 0xfffffff9) == 0)) &&
         (*piVar21 != 0x12e8)) {
        uVar20 = uVar20 + 0x10;
      }
    }
    if (*(char *)(param_2 + 0x4c) != '\0') {
      *(undefined1 *)(param_2 + 0x4c) = 0;
      uVar12 = FUN_1400a2050();
      uVar7 = FUN_1400077e8(uVar12);
      uVar5 = FUN_140008a88(uVar7);
      if (*(uint *)(param_2 + 0x3c) <= uVar5) {
        uVar3 = FUN_140292ca0(param_2);
        lVar11 = FUN_1400a20d8();
        local_50 = 0xf;
        local_58 = 0;
        local_68 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004d38(&local_68,(ulonglong)uVar3 * 0x378 + 0xe8 + *(longlong *)(lVar11 + 8),0,
                      0xffffffffffffffff);
        local_70 = 0xf;
        local_78 = 0;
        local_88 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        if (local_58 == 0) {
          local_d0 = &local_88;
          FUN_140004e60(&local_88,"audio/gate_open.wav",0x13);
          ppbVar19 = &local_c8;
        }
        else {
          local_c8 = &local_88;
          FUN_140004d38(&local_88,&local_68,0,0xffffffffffffffff);
          ppbVar19 = &local_d0;
        }
        uVar12 = FUN_14028f8e4(param_2,ppbVar19);
        uVar14 = FUN_1400a6e70();
        FUN_1401a8bf8(uVar14,uVar12);
        if (0xf < local_50) {
          FUN_140004184(CONCAT71(uStack_67,local_68),local_50 + 1);
        }
      }
      FUN_140292ab0(param_2);
    }
    uVar12 = FUN_1400a2050();
    uVar7 = FUN_1400077e8(uVar12);
    uVar5 = FUN_140008a88(uVar7);
    if (uVar5 < *(uint *)(param_2 + 0x3c)) {
      uVar20 = uVar20 + 1;
    }
    else {
      DAT_14050be90 = DAT_14050be90 + 7.0;
      cVar1 = FUN_140292a68(param_2);
      if (cVar1 != '\0') {
        uVar3 = FUN_140292ca0(param_2);
        lVar11 = FUN_1400a20d8();
        local_50 = 0xf;
        local_58 = 0;
        local_68 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004d38(&local_68,(ulonglong)uVar3 * 0x378 + 0xe8 + *(longlong *)(lVar11 + 8),0,
                      0xffffffffffffffff);
        if (local_58 == 0) {
          local_d0 = &local_88;
          local_70 = 0xf;
          local_78 = 0;
          local_88 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
          FUN_140004e60(&local_88,"audio/gate_close.wav",0x14);
          FUN_14028f8e4(param_2,&local_c8);
          uVar12 = FUN_1400a6e70();
          FUN_1401a8bf8(uVar12);
        }
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
        ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_68);
      }
    }
  }
  sVar4 = FUN_140292ca0(param_2);
  if ((sVar4 == 0xcd0) && (cVar1 = FUN_140292a68(param_2), cVar1 != '\0')) {
    FUN_140292c80(param_2);
  }
  sVar4 = FUN_140292ca0(param_2);
  uVar5 = uVar20;
  if ((sVar4 == 0x122e) && ((*(byte *)(param_2 + 8) >> 6 & 1) != 0)) {
    DAT_14050be8c = DAT_14050be8c + 1;
    uVar5 = uVar20 + 1;
    if (DAT_14050be90 < 58.9685) {
      DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
    }
    if ((*(longlong *)(param_2 + 0x28) == 0) || (uVar10 = FUN_1402970b0(), uVar10 < 0xe10)) {
      if (*(longlong *)(param_2 + 0x28) != 0) {
        iVar6 = FUN_1402970b0();
        iVar8 = FUN_14008c444(0);
        if (iVar8 < (iVar6 * 100) / 0xe10) goto LAB_1402be3cf;
      }
    }
    else {
LAB_1402be3cf:
      uVar5 = uVar20 + 2;
    }
  }
  uVar20 = 1;
  sVar4 = FUN_140292ca0(param_2);
  if (sVar4 == 0xeba) {
    uVar10 = uVar5 + 1;
    if ((*(byte *)(param_2 + 8) >> 6 & 1) == 0) {
      uVar10 = uVar5;
    }
    uVar5 = uVar10;
    cVar1 = FUN_140292a68(param_2);
    if (cVar1 != '\0') {
      FUN_140292c44(param_2);
    }
  }
  sVar4 = FUN_140292ca0(param_2);
  if (sVar4 == 0x1eba) {
    bVar18 = (byte)(*(ushort *)(param_2 + 8) >> 9);
    if ((*(ushort *)(param_2 + 8) & 0x100) == 0) {
      if ((bVar18 & 1) != 0) {
        uVar5 = uVar5 + 2;
      }
    }
    else {
      if ((bVar18 & 1) == 0) {
        DAT_14050be8c = DAT_14050be8c + 0x46;
        iVar6 = 1;
      }
      else {
        iVar6 = 3;
      }
      uVar5 = uVar5 + iVar6;
    }
  }
  if (piVar21[1] == 0x67) {
    DAT_14050be8c = DAT_14050be8c + 1;
    if (*(longlong *)(param_2 + 0x28) != 0) {
      uVar5 = uVar5 + *(byte *)(*(longlong *)(param_2 + 0x28) + 0x80);
    }
  }
  sVar4 = FUN_140292ca0(param_2);
  if ((sVar4 == 0x1ce2) && ((*(byte *)(param_2 + 8) >> 6 & 1) != 0)) {
    uVar5 = uVar5 + 1;
  }
  sVar4 = FUN_140292ca0(param_2);
  if ((sVar4 == 0xeb8) && ((*(byte *)(param_2 + 8) >> 6 & 1) != 0)) {
    uVar5 = uVar5 + 1;
  }
  sVar4 = FUN_140292ca0(param_2);
  if (sVar4 == 0xcd2) {
    uVar12 = FUN_1400a2050();
    uVar7 = FUN_1400077e8(uVar12);
    uVar10 = FUN_140008a88(uVar7);
    if (uVar10 < *(uint *)(param_2 + 0x3c)) {
      uVar5 = uVar5 + 1;
    }
  }
  sVar4 = FUN_140292ca0(param_2);
  if ((sVar4 == 0xdec) && ((*(byte *)(param_2 + 8) >> 6 & 1) != 0)) {
    uVar5 = uVar5 + 0x20;
  }
  sVar4 = FUN_140292ca0(param_2);
  if (sVar4 == 0x1260) {
    uVar12 = FUN_1400a6e70();
    lVar11 = FUN_1401a9618(uVar12);
    if (lVar11 != 0) {
      FUN_1400a6e70();
      lVar11 = FUN_1401a9618();
      if (*(char *)(lVar11 + 0x388) != '\0') {
        uVar10 = FUN_140008a88();
        uVar5 = uVar5 + (uVar10 / 100 & 1) + 1;
      }
    }
  }
  sVar4 = FUN_140292ca0(param_2);
  if (sVar4 == 0x1264) {
    uVar12 = FUN_1400a6e70();
    lVar11 = FUN_1401a9618(uVar12);
    if (lVar11 != 0) {
      FUN_1400a6e70();
      lVar11 = FUN_1401a9618();
      if (*(char *)(lVar11 + 0x389) != '\0') {
        uVar5 = uVar5 + 1;
      }
    }
  }
  iVar6 = piVar21[1];
  lVar11 = local_d8;
  uVar10 = uVar5;
  if (0x41 < iVar6) {
    if (iVar6 < 0x5e) {
      if (iVar6 == 0x5d) {
        if (*piVar21 == 0x1f54) {
          if ((*(byte *)(param_2 + 8) >> 6 & 1) == 0) goto LAB_1402bf764;
          uVar20 = FUN_140008a88(0);
          uVar20 = uVar20 / 500;
          goto LAB_1402bf1b9;
        }
        iVar6 = FUN_140253ba8(param_2);
        if (0x3b6 < iVar6) goto LAB_1402bebb0;
        iVar6 = FUN_140253ba8(param_2);
        if (iVar6 < 0x191) {
          iVar6 = FUN_140253ba8(param_2);
          lVar11 = local_d8;
          if (iVar6 < 1) goto LAB_1402bf764;
          goto LAB_1402bf203;
        }
        goto LAB_1402bf1e4;
      }
      if (iVar6 == 0x46) {
        if ((*(byte *)(param_2 + 8) >> 6 & 1) != 0) {
          cVar1 = FUN_140292a68(param_2);
          lVar11 = local_d8;
          uVar10 = uVar5 + 1;
          if (cVar1 != '\0') {
            FUN_140292c44(param_2,0x40);
            lVar11 = local_d8;
          }
        }
        goto LAB_1402bf764;
      }
      if (iVar6 == 0x4b) {
LAB_1402beb31:
        bVar18 = *(byte *)(param_2 + 8);
        uVar10 = uVar5 + 1;
LAB_1402beb3d:
        if ((bVar18 >> 6 & 1) == 0) {
          uVar10 = uVar5;
        }
        goto LAB_1402bf764;
      }
      if (iVar6 != 0x51) {
        if (iVar6 == 0x52) {
          uVar12 = FUN_1400a2050();
          uVar7 = FUN_1400077e8(uVar12);
          uVar20 = FUN_140008a88(uVar7);
          lVar11 = local_d8;
          if (*(uint *)(param_2 + 0x3c) <= uVar20) goto LAB_1402bf764;
          goto LAB_1402bf09c;
        }
        if (iVar6 != 0x59) {
          if (iVar6 == 0x5a) {
            bVar18 = *(byte *)(param_2 + 8);
            uVar10 = uVar5 + 0x10;
            goto LAB_1402beb3d;
          }
          if (iVar6 == 0x5b) {
            if ((*(longlong *)(param_2 + 0x28) != 0) && ((*(byte *)(param_2 + 8) >> 6 & 1) != 0)) {
              iVar6 = FUN_1402970b0();
              if (iVar6 == 0) {
                lVar11 = local_d8;
                uVar10 = uVar5 + 3;
              }
              else {
                uVar20 = FUN_140008a88(0);
                lVar11 = local_d8;
                uVar10 = uVar5 + (2 - (uint)(((ulonglong)uVar20 / 500 & 1) != 0));
              }
            }
            goto LAB_1402bf764;
          }
          if (iVar6 != 0x5c) goto LAB_1402bf764;
          uVar20 = FUN_140008a88(0);
          uVar20 = uVar20 / 200 & 3;
          goto LAB_1402bf013;
        }
      }
LAB_1402bf0a6:
      sVar4 = FUN_140292ca0(param_2);
      if (sVar4 != 0x1746) {
        iVar6 = piVar21[0x43];
        iVar8 = FUN_14029b208(*(undefined8 *)(param_1 + 8));
        if ((iVar8 != iVar6) &&
           ((iVar6 = FUN_14029b208(*(undefined8 *)(param_1 + 8)), lVar11 = local_d8, iVar6 != 0 ||
            (piVar21[0x43] != 4)))) goto LAB_1402bf764;
        uVar5 = uVar5 + 1;
        uVar20 = FUN_140008a88(0);
        lVar11 = local_d8;
        uVar10 = uVar5;
        if (((ulonglong)uVar20 / 300 & 1) == 0) goto LAB_1402bf764;
        goto LAB_1402bf571;
      }
      lVar11 = local_d8;
      if ((*(byte *)(param_2 + 8) >> 6 & 1) == 0) goto LAB_1402bf764;
      uVar5 = uVar5 + 1;
      DAT_14050be90 = DAT_14050be90 + 192307.0;
      uVar20 = FUN_140008a88(0);
      bVar22 = ((ulonglong)uVar20 / 300 & 1) == 0;
LAB_1402bebd2:
      lVar11 = local_d8;
      uVar10 = uVar5;
      if (bVar22) goto LAB_1402bf764;
    }
    else {
      if (iVar6 == 0x5e) {
        if ((*(byte *)(param_2 + 8) >> 6 & 1) == 0) {
          uVar20 = piVar21[0x43];
          uVar13 = FUN_140008a88(0);
          lVar11 = local_d8;
          uVar10 = uVar5 + ((uint)((uVar13 & 0xffffffff) / (ulonglong)uVar20) & 1);
          goto LAB_1402bf764;
        }
LAB_1402bf1e4:
        lVar11 = local_d8;
        uVar10 = uVar5 + 2;
        goto LAB_1402bf764;
      }
      if (iVar6 == 0x5f) {
        if ((*(byte *)(param_2 + 8) >> 6 & 1) == 0) goto LAB_1402bf764;
        uVar20 = FUN_140008a88(0);
        uVar20 = uVar20 / 200;
LAB_1402bf1b9:
        uVar20 = (uVar20 & 1) + 1;
LAB_1402bf013:
        lVar11 = local_d8;
        uVar10 = uVar5 + uVar20;
        goto LAB_1402bf764;
      }
      if (iVar6 == 0x60) {
        if ((*(byte *)(param_2 + 8) >> 6 & 1) == 0) {
          lVar16 = *(longlong *)(param_2 + 0x28);
          if (((lVar16 == 0) || (*(int *)(lVar16 + 0xc) == 0)) ||
             (*(int *)(lVar16 + 0x7c) != *(int *)(lVar16 + 0xc))) goto LAB_1402bf764;
          goto LAB_1402bf590;
        }
LAB_1402bebb0:
        lVar11 = local_d8;
        uVar10 = uVar5 + uVar20;
        goto LAB_1402bf764;
      }
      if (iVar6 == 0x62) {
        if ((*(longlong *)(param_2 + 0x28) != 0) &&
           (0 < *(int *)(*(longlong *)(param_2 + 0x28) + 0x7c))) {
          uVar10 = uVar5 + 1;
          uVar12 = FUN_1400a6e70();
          lVar16 = FUN_1401a9618(uVar12);
          lVar11 = local_d8;
          if (lVar16 != 0) {
            uVar12 = FUN_14028f8e4(param_2,&local_d0);
            uVar14 = FUN_1400a6e70();
            uVar14 = FUN_1401a9618(uVar14);
            fVar23 = (float)FUN_140240e78(uVar14,uVar12);
            lVar11 = local_d8;
            if (fVar23 < *(float *)(param_1 + 0x120)) {
              *(float *)(param_1 + 0x120) = fVar23;
              if ((int *)(param_1 + 0x100) != piVar21 + 0x3a) {
                FUN_140004d38((int *)(param_1 + 0x100),piVar21 + 0x3a,0,0xffffffffffffffff);
              }
              lVar11 = local_d8;
              if (DAT_14050be90 < 7.86877) {
                DAT_14050be8c = DAT_14050be8c - DAT_14050be88;
              }
            }
          }
        }
        goto LAB_1402bf764;
      }
      if (iVar6 == 0x6c) goto LAB_1402bf30a;
      if (iVar6 == 0x6e) {
        if ((*(byte *)(param_2 + 8) >> 6 & 1) != 0) {
          DAT_14050be8c = DAT_14050be8c + ((int)DAT_14050be88 + (int)DAT_14050be90) * -2;
          uVar10 = uVar5 + 1;
        }
        goto LAB_1402bf764;
      }
      if (iVar6 != 0x77) {
        if (iVar6 == 0x7a) {
          uVar12 = FUN_1400a6e70();
          local_f0 = FUN_1401a9618(uVar12);
          lVar11 = local_d8;
          local_f8 = uVar5;
          local_e8 = param_1 + 0x120;
          local_e0 = param_1 + 0x100;
          uVar10 = FUN_1402bf8a0(param_1,param_2,piVar21,local_d8);
        }
        goto LAB_1402bf764;
      }
      DAT_14050be8c = DAT_14050be8c + 0x1b;
      if ((*(byte *)(param_2 + 8) >> 6 & 1) == 0) goto LAB_1402bf764;
      DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
    }
LAB_1402bf09c:
    lVar11 = local_d8;
    uVar10 = uVar5 + 1;
    goto LAB_1402bf764;
  }
  if (iVar6 == 0x41) {
    if ((*(longlong *)(param_2 + 0x28) == 0) ||
       (uVar20 = FUN_1402970b0(), lVar11 = local_d8, uVar20 < 0x15180)) goto LAB_1402bf764;
LAB_1402bf203:
    lVar11 = local_d8;
    uVar10 = uVar5 + 1;
    goto LAB_1402bf764;
  }
  if (iVar6 < 0x25) {
    if (iVar6 != 0x24) {
      if (0x15 < iVar6) {
        if (iVar6 == 0x18) {
LAB_1402bf30a:
          uVar12 = FUN_1400a2050();
          uVar7 = FUN_1400077e8(uVar12);
          uVar20 = FUN_140008a88(uVar7);
          lVar11 = local_d8;
          if (*(uint *)(param_2 + 0x3c) <= uVar20) goto LAB_1402bf764;
          uVar3 = *(ushort *)(param_2 + 4);
          lVar11 = FUN_1400a20d8();
          bVar22 = *(int *)((ulonglong)uVar3 * 0x378 + 0x58 + *(longlong *)(lVar11 + 8)) == 0x14;
        }
        else {
          if (iVar6 != 0x1b) {
            if (iVar6 < 0x1f) goto LAB_1402bf764;
            if (0x20 < iVar6) {
              if (iVar6 != 0x21) goto LAB_1402bf764;
              goto LAB_1402beb31;
            }
            goto LAB_1402bec71;
          }
          if ((*(byte *)(param_2 + 8) >> 6 & 1) == 0) goto LAB_1402bf764;
          DAT_14050be8c = DAT_14050be8c + 0x33;
          uVar20 = piVar21[0x43];
          uVar13 = FUN_140008a88(0);
          bVar22 = ((uVar13 & 0xffffffff) / (ulonglong)uVar20 & 1) == 0;
        }
        lVar11 = local_d8;
        if (bVar22) {
          uVar10 = uVar5 + 2;
        }
        else {
          uVar10 = uVar5 + 1;
        }
        goto LAB_1402bf764;
      }
      if (iVar6 == 0x15) {
        uVar20 = piVar21[0x43];
        uVar13 = FUN_140008a88(0);
        lVar11 = local_d8;
        if (((uVar13 & 0xffffffff) / (ulonglong)uVar20 & 1) != 0) {
          DAT_14050be8c = DAT_14050be8c + 1;
          uVar10 = uVar5 + 1;
        }
        goto LAB_1402bf764;
      }
      if (iVar6 == 3) {
        uVar12 = FUN_1400a6e70();
        lVar11 = FUN_1401a9618(uVar12);
        if ((lVar11 == 0) || (*(longlong *)(param_2 + 0x28) == 0)) {
LAB_1402be7fb:
          iVar6 = 2;
        }
        else {
          iVar6 = *(int *)(*(longlong *)(param_2 + 0x28) + 0xc);
          uVar12 = FUN_1400a6e70();
          lVar11 = FUN_1401a9618(uVar12);
          if (iVar6 == *(int *)(lVar11 + 0x1e4)) {
            iVar6 = 3;
          }
          else {
            uVar12 = FUN_1400a6e70();
            lVar11 = FUN_1401a9618(uVar12);
            cVar1 = FUN_1402972f0(*(undefined8 *)(param_2 + 0x28),*(undefined4 *)(lVar11 + 0x1e4),0)
            ;
            if (cVar1 == '\0') {
              iVar6 = FUN_1402d3d58();
              if (iVar6 % 100 == 0x19) {
                DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
              }
              goto LAB_1402be7fb;
            }
            DAT_14050be8c = DAT_14050be8c + 1;
            iVar6 = 1;
          }
        }
        uVar10 = uVar5 + iVar6;
        sVar4 = FUN_140292ca0(param_2);
        lVar11 = local_d8;
        if (((sVar4 == 0x1382) && (*(longlong *)(param_2 + 0x28) != 0)) &&
           ((*(byte *)(*(longlong *)(param_2 + 0x28) + 9) & 0x40) != 0)) {
          uVar10 = uVar10 + 0x10;
        }
        goto LAB_1402bf764;
      }
      if (iVar6 == 7) goto LAB_1402bf30a;
      if (iVar6 == 0xb) goto LAB_1402bedd7;
      if ((iVar6 != 0xc) || ((*(byte *)(param_2 + 8) >> 6 & 1) == 0)) goto LAB_1402bf764;
      sVar4 = FUN_140292ca0(param_2);
      if (sVar4 == 0x111c) {
        uVar5 = uVar5 + 1;
        uVar20 = FUN_140008a88(0);
        uVar13 = (ulonglong)uVar20 / 800;
        uVar20 = uVar20 + (int)uVar13 * -800;
        DAT_14050be90 = DAT_14050be90 + 1.0 + 4.0;
        uVar24 = (ulonglong)(uint)DAT_14050be90;
        if (0x4a < uVar20) {
          if (uVar20 < 0xaf) goto LAB_1402be685;
          if (0xf9 < uVar20) goto LAB_1402be688;
        }
LAB_1402be681:
        uVar5 = uVar5 + 1;
      }
      else {
        DAT_14050be8c = DAT_14050be8c + 0x50;
        uVar20 = piVar21[0x43];
        uVar15 = FUN_140008a88(0);
        uVar13 = (uVar15 & 0xffffffff) % (ulonglong)uVar20;
        uVar24 = extraout_XMM0_Qa;
        if (((uVar15 & 0xffffffff) / (ulonglong)uVar20 & 1) != 0) goto LAB_1402be681;
LAB_1402be685:
        uVar5 = uVar5 + 2;
      }
LAB_1402be688:
      lVar11 = local_d8;
      uVar10 = uVar5;
      if ((*(longlong *)(piVar21 + 0x3e) != 0) &&
         (((byte)((ushort)*(undefined2 *)(param_2 + 8) >> 9) & 1) == 0)) {
        uVar12 = FUN_1400a6e70(uVar24,uVar13);
        lVar16 = FUN_1401a9618(uVar12);
        lVar11 = local_d8;
        if (lVar16 != 0) {
          uVar12 = FUN_14028f8e4(param_2,&local_d0);
          uVar14 = FUN_1400a6e70();
          uVar14 = FUN_1401a9618(uVar14);
          fVar23 = (float)FUN_140240e78(uVar14,uVar12);
          DAT_14050be90 = DAT_14050be90 + 9.0;
          lVar11 = local_d8;
          if (fVar23 < *(float *)(param_1 + 0x120)) {
            *(float *)(param_1 + 0x120) = fVar23;
            if ((int *)(param_1 + 0x100) != piVar21 + 0x3a) {
              FUN_140004d38((int *)(param_1 + 0x100),piVar21 + 0x3a,0,0xffffffffffffffff);
              lVar11 = local_d8;
            }
          }
        }
      }
      goto LAB_1402bf764;
    }
    uVar12 = FUN_1400a2050();
    uVar7 = FUN_1400077e8(uVar12);
    uVar20 = FUN_140008a88(uVar7);
    if (uVar20 < *(uint *)(param_2 + 0x3c)) {
      iVar6 = FUN_140253ba8(param_2);
      iVar6 = iVar6 / 400;
      uVar10 = uVar5 + iVar6 + (iVar6 / 6 + (iVar6 >> 0x1f) +
                               (int)(((longlong)iVar6 / 6 + ((longlong)iVar6 >> 0x3f) & 0xffffffffU)
                                    >> 0x1f)) * -6;
      iVar6 = FUN_1402d3d58();
      if (iVar6 % 100 == 10) {
        DAT_14050be90 = DAT_14050be90 + (float)(int)DAT_14050be88;
      }
      uVar12 = FUN_1400a2050();
      uVar7 = FUN_1400077e8(uVar12);
      uVar5 = FUN_140008a88(uVar7);
      lVar11 = local_d8;
      if (DAT_14050be94 < uVar5) {
        if (((byte)((ushort)*(undefined2 *)(param_2 + 8) >> 9) & 1) == 0) {
          local_d0 = &local_88;
          local_78 = 0;
          local_70 = 0;
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                    (&local_88,false,0);
          FUN_140004e60(&local_88,"audio/dry_tick.wav",0x12);
          uVar12 = FUN_14028f8e4(param_2,&local_c8);
          uVar14 = FUN_1400a6e70();
          FUN_1401a8bf8(uVar14,uVar12,&local_88);
          DAT_14050be90 = DAT_14050be90 + 0.0;
        }
        uVar12 = FUN_1400a2050();
        uVar7 = FUN_1400077e8(uVar12);
        iVar6 = FUN_140008a88(uVar7);
        DAT_14050be94 = iVar6 + 400;
        lVar11 = local_d8;
      }
      goto LAB_1402bf764;
    }
    lVar11 = local_d8;
    if ((*(longlong *)(param_2 + 0x28) == 0) ||
       (uVar10 = uVar5 + *(byte *)(*(longlong *)(param_2 + 0x28) + 0x78),
       (*(byte *)(param_2 + 8) >> 6 & 1) == 0)) goto LAB_1402bf764;
    DAT_14050be8c = DAT_14050be8c + 0x14;
    FUN_140292c44(param_2);
    DAT_14050be8c = DAT_14050be8c + 1;
    lVar11 = local_d8;
    if (((byte)((ushort)*(undefined2 *)(param_2 + 8) >> 9) & 1) != 0) goto LAB_1402bf764;
    local_d0 = &local_88;
    local_78 = 0;
    local_70 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(&local_88,false,0);
    FUN_140004d38(&local_88,piVar21 + 0x3a,0,0xffffffffffffffff);
LAB_1402bea9d:
    uVar12 = FUN_14028f8e4(param_2,&local_c8);
    uVar14 = FUN_1400a6e70();
    pbVar17 = &local_88;
  }
  else {
    if (iVar6 != 0x26) {
      if (iVar6 != 0x27) {
        if (iVar6 == 0x29) goto LAB_1402bf0a6;
        if (iVar6 == 0x2b) {
          if (*(int *)(param_1 + 0x140) < 7) {
            FUN_140292c44(param_2,0x40);
            lVar11 = local_d8;
            uVar10 = uVar5 + *(int *)(param_1 + 0x140);
            goto LAB_1402bf764;
          }
          uVar20 = piVar21[0x43];
          uVar13 = FUN_140008a88(0);
          uVar10 = uVar5 + 8;
          if (((uVar13 & 0xffffffff) / (ulonglong)uVar20 & 1) == 0) {
            uVar10 = uVar5 + 7;
          }
          lVar11 = local_d8;
          if ((*(byte *)(param_2 + 8) >> 6 & 1) != 0) goto LAB_1402bf764;
          FUN_140292bec(param_2,0x40);
          local_d0 = &local_88;
          local_70 = 0xf;
          local_78 = 0;
          local_88 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
          FUN_140004d38(&local_88,piVar21 + 0x3a,0,0xffffffffffffffff);
          goto LAB_1402bea9d;
        }
        if (iVar6 != 0x2d) {
          if (iVar6 == 0x2e) {
            uVar20 = uVar5 + 2;
            if ((*(byte *)(param_2 + 8) >> 6 & 1) == 0) {
              uVar20 = uVar5;
            }
            uVar5 = FUN_140008a88(0);
            lVar11 = local_d8;
            uVar10 = uVar20 + 1;
            if (((ulonglong)uVar5 / 500 & 1) == 0) {
              uVar10 = uVar20;
            }
            goto LAB_1402bf764;
          }
          if (iVar6 < 0x2f) goto LAB_1402bf764;
          if (0x30 < iVar6) {
            if ((iVar6 == 0x3e) &&
               (lVar16 = FUN_1400a6e18(), lVar11 = local_d8, 0x1d < *(int *)(lVar16 + 0x1358))) {
              if ((*(byte *)(param_2 + 8) >> 6 & 1) == 0) {
                return uVar5 + 1;
              }
              return uVar5;
            }
            goto LAB_1402bf764;
          }
          goto LAB_1402beb31;
        }
        sVar4 = FUN_140292ca0(param_2);
        if (sVar4 == 0x1268) {
          uVar20 = uVar5 + 2;
          if ((*(byte *)(param_2 + 8) >> 6 & 1) != 0) {
            uVar20 = uVar5;
          }
          uVar5 = FUN_140008a88(0);
          uVar5 = uVar5 / 400 & 1;
          goto LAB_1402bebb0;
        }
        lVar11 = local_d8;
        if ((*(byte *)(param_2 + 8) >> 6 & 1) == 0) goto LAB_1402bf764;
        sVar4 = FUN_140292ca0(param_2);
        bVar22 = sVar4 == 0xebc;
        goto LAB_1402bebd2;
      }
LAB_1402bec71:
      sVar4 = FUN_140292ca0(param_2);
      if (sVar4 == 0x1262) {
        uVar12 = FUN_1400a6e70();
        lVar11 = FUN_1401a9618(uVar12);
        if (lVar11 != 0) {
          uVar12 = FUN_1400a6e70();
          lVar11 = FUN_1401a9618(uVar12);
          if (*(char *)(lVar11 + 0x388) != '\0') {
            DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
LAB_1402beccd:
            lVar11 = local_d8;
            uVar10 = uVar5 + 1;
            if ((*(byte *)(param_2 + 8) >> 6 & 1) != 0) {
              uVar10 = uVar5;
            }
            goto LAB_1402bf764;
          }
        }
      }
      else {
        sVar4 = FUN_140292ca0(param_2);
        if (sVar4 == 0x1266) {
          uVar12 = FUN_1400a6e70();
          lVar11 = FUN_1401a9618(uVar12);
          if (lVar11 != 0) {
            uVar12 = FUN_1400a6e70();
            lVar11 = FUN_1401a9618(uVar12);
            cVar1 = *(char *)(lVar11 + 0x389);
LAB_1402bed61:
            if (cVar1 != '\0') goto LAB_1402beccd;
          }
        }
        else {
          sVar4 = FUN_140292ca0(param_2);
          if (sVar4 != 0x1288) {
            lVar11 = local_d8;
            if ((*(byte *)(param_2 + 8) >> 6 & 1) != 0) {
              if ((piVar21[0x19] - 3U & 0xfffffffb) == 0) {
                iVar6 = *(int *)(local_d8 + 0x80);
              }
              else {
                iVar6 = 1;
              }
              uVar10 = uVar5 + iVar6;
              if (piVar21[0x16] == 4) {
                uVar20 = piVar21[0x43];
                uVar13 = FUN_140008a88(0);
                lVar11 = local_d8;
                uVar10 = ((uint)((uVar13 & 0xffffffff) / (ulonglong)uVar20) & 1) + uVar5 + iVar6;
              }
            }
            goto LAB_1402bf764;
          }
          DAT_14050be8c = DAT_14050be8c + 1;
          uVar12 = FUN_1400a6e70();
          lVar11 = FUN_1401a9618(uVar12);
          if (lVar11 != 0) {
            uVar12 = FUN_1400a6e70();
            lVar11 = FUN_1401a9618(uVar12);
            cVar1 = *(char *)(lVar11 + 0x38a);
            goto LAB_1402bed61;
          }
        }
      }
      lVar11 = local_d8;
      if ((*(byte *)(param_2 + 8) >> 6 & 1) == 0) goto LAB_1402bf764;
      goto LAB_1402bf203;
    }
LAB_1402bedd7:
    if ((*(byte *)(param_2 + 8) >> 6 & 1) != 0) {
      DAT_14050be8c = DAT_14050be8c + 0xb;
      FUN_140292c44(param_2);
      DAT_14050be8c = DAT_14050be8c - ((int)DAT_14050be88 + (int)DAT_14050be90);
      sVar4 = FUN_140292ca0(param_2);
      if ((sVar4 != 0x147e) &&
         ((sVar4 = FUN_140292ca0(param_2), sVar4 != 0x3ce || (*(int *)(param_1 + 0x140) < 7)))) {
        local_d0 = &local_88;
        local_78 = 0;
        local_70 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (&local_88,false,0);
        FUN_140004d38(&local_88,piVar21 + 0x3a,0,0xffffffffffffffff);
        uVar12 = FUN_14028f8e4(param_2,&local_c8);
        uVar14 = FUN_1400a6e70();
        FUN_1401a8bf8(uVar14,uVar12,&local_88);
      }
    }
    uVar12 = FUN_1400a2050();
    uVar7 = FUN_1400077e8(uVar12);
    uVar20 = FUN_140008a88(uVar7);
    if (uVar20 < *(uint *)(param_2 + 0x3c)) {
      DAT_14050be90 = DAT_14050be90 + 2.0;
      uVar10 = uVar5 + 1;
      if (((piVar21[1] != 0x26) && (piVar21[0x16] == 4)) &&
         (uVar20 = FUN_140008a88(0), ((ulonglong)uVar20 / 200 & 1) != 0)) {
        uVar10 = uVar5 + 2;
      }
    }
    lVar11 = local_d8;
    if (*piVar21 != 0x147e) goto LAB_1402bf764;
    DAT_14050be90 = DAT_14050be90 + 31260.2;
    uVar5 = *(uint *)(param_2 + 0x3c);
    uVar12 = FUN_1400a2050();
    uVar7 = FUN_1400077e8(uVar12);
    uVar20 = FUN_140008a88(uVar7);
    lVar11 = local_d8;
    if ((uVar20 < uVar5) || (uVar5 == 0)) goto LAB_1402bf764;
    *(undefined4 *)(param_2 + 0x3c) = 0;
    local_d0 = &local_88;
    pbVar17 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
              std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
              basic_string<char,std::char_traits<char>,std::allocator<char>_>
                        (&local_88,"audio/scream.wav");
    uVar12 = FUN_14028f8e4(param_2,&local_c8);
    uVar14 = FUN_1400a6e70();
  }
  FUN_1401a8bf8(uVar14,uVar12,pbVar17);
  lVar11 = local_d8;
LAB_1402bf764:
  if (piVar21[1] == 0x26) {
    DAT_14050be8c = DAT_14050be8c + 0x28;
    fVar23 = (float)FUN_140292610(param_2);
    if (1.0 <= fVar23) {
      uVar12 = FUN_1400a2050();
      uVar7 = FUN_1400077e8(uVar12);
      uVar5 = FUN_140008a88(uVar7);
      if (uVar5 < *(uint *)(param_2 + 0x3c)) {
        return uVar10;
      }
      return uVar10 + 2;
    }
  }
  if ((piVar21[0x16] == 0x2a) && ((*(byte *)(param_2 + 8) >> 6 & 1) != 0)) {
    uVar10 = uVar10 + 1;
  }
  if ((((piVar21[0x16] == 4) || (piVar21[0x16] == 10)) && (piVar21[1] != 0xb)) &&
     (piVar21[1] != 0x27)) {
    iVar6 = piVar21[0x19];
    if ((iVar6 - 3U < 2) || (iVar6 - 7U < 3)) {
      uVar5 = piVar21[0x43];
      iVar6 = *(int *)(lVar11 + 0x80);
      uVar13 = FUN_140008a88(0);
      uVar5 = ((uint)((uVar13 & 0xffffffff) / (ulonglong)uVar5) & 1) * iVar6;
    }
    else {
      if (iVar6 == 5) {
        uVar5 = piVar21[0x43];
        iVar6 = *(int *)(lVar11 + 0x80);
        uVar13 = FUN_140008a88(0);
        return uVar10 + ((uint)((uVar13 & 0xffffffff) / (ulonglong)uVar5) & 1) * iVar6 * 2;
      }
      if (((piVar21[1] == 0x71) && (*(longlong *)(param_2 + 0x28) != 0)) &&
         (0 < *(int *)(*(longlong *)(param_2 + 0x28) + 0x7c))) {
        uVar10 = uVar10 + 2;
      }
      uVar5 = piVar21[0x43];
      uVar13 = FUN_140008a88(0);
      uVar5 = (uint)((uVar13 & 0xffffffff) / (ulonglong)uVar5) & 1;
    }
    uVar10 = uVar10 + uVar5;
  }
  return uVar10;
}


