
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14028c4fc(longlong param_1,longlong param_2)

{
  int *piVar1;
  char *pcVar2;
  ushort uVar3;
  undefined2 uVar4;
  longlong lVar5;
  byte bVar6;
  char cVar7;
  short sVar8;
  undefined4 uVar9;
  uint uVar10;
  uint uVar11;
  int iVar12;
  int iVar13;
  undefined8 uVar14;
  longlong lVar15;
  longlong lVar16;
  longlong lVar17;
  byte bVar18;
  ulonglong uVar19;
  ulonglong uVar20;
  byte bVar21;
  bool bVar22;
  undefined1 auStack_1b8 [32];
  undefined4 local_198;
  undefined4 local_190;
  undefined4 local_188;
  undefined4 local_180;
  undefined4 local_178;
  byte local_174;
  longlong local_170;
  undefined4 local_168;
  undefined4 local_164;
  int local_160;
  int local_15c;
  longlong local_158;
  undefined8 local_150;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_148;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_140;
  undefined7 uStack_13f;
  undefined8 local_130;
  ulonglong local_128;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_120;
  undefined7 uStack_11f;
  undefined8 local_110;
  ulonglong local_108;
  undefined8 local_100 [3];
  ulonglong local_e8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_e0 [16];
  longlong local_d0;
  undefined8 local_c8;
  ulonglong local_c0;
  
  local_150 = 0xfffffffffffffffe;
  local_c0 = DAT_1403fff60 ^ (ulonglong)auStack_1b8;
  local_170 = param_2;
  uVar14 = FUN_1400a2050();
  uVar9 = FUN_1400077e8(uVar14);
  local_15c = FUN_140008a88(uVar9);
  if (1000 < (uint)(local_15c - *(int *)(param_1 + 8))) {
    *(int *)(param_1 + 8) = local_15c + -1000;
  }
  local_168 = 0xff0001;
  local_164 = 0xff000100;
  DAT_14050bdd0 = DAT_14050bdd0 + 8.0;
  local_178 = 0;
  uVar10 = local_15c - *(int *)(param_1 + 8);
  do {
    if (uVar10 < 0x65) {
      return;
    }
    *(int *)(param_1 + 8) = *(int *)(param_1 + 8) + 100;
    _DAT_14050bdcc = _DAT_14050bdcc - ((int)DAT_14050bdc8 + (int)DAT_14050bdd0);
    local_160 = 0;
    local_158 = 0;
    do {
      lVar5 = local_158;
      lVar17 = *(longlong *)(param_1 + 0x10);
      if (*(char *)(lVar17 + 9 + local_158 * 0xc) != '\0') {
        lVar15 = FUN_14029f354(param_2 + 0x10,*(undefined4 *)(lVar17 + local_158 * 0xc),
                               *(undefined4 *)(lVar17 + 4 + local_158 * 0xc));
        lVar17 = *(longlong *)(param_1 + 0x10);
        lVar16 = FUN_1401b4b9c();
        local_198 = FUN_14008c478();
        uVar20 = 0;
        local_180 = 0;
        local_188 = 0;
        local_190 = 0;
        FUN_14019a410(lVar16 + 200,0x14,(float)*(int *)(lVar17 + lVar5 * 0xc) * 32.0 + 16.0,
                      (float)*(int *)(lVar17 + 4 + lVar5 * 0xc) * 32.0 + 16.0);
        if (*(char *)(*(longlong *)(param_1 + 0x10) + 10 + lVar5 * 0xc) == '\0') {
LAB_14028c7d8:
          local_174 = 0;
          uVar19 = uVar20;
          do {
            lVar17 = FUN_14029f354(param_2 + 0x10,
                                   (int)*(char *)((longlong)&local_168 + uVar20) +
                                   *(int *)(*(longlong *)(param_1 + 0x10) + lVar5 * 0xc),
                                   (int)*(char *)((longlong)&local_164 + uVar20) +
                                   *(int *)(*(longlong *)(param_1 + 0x10) + 4 + lVar5 * 0xc));
            if ((lVar17 == 0) || (cVar7 = FUN_14028f244(lVar17), cVar7 == '\0')) {
              if (3 < uVar20) {
                    /* WARNING: Subroutine does not return */
                __report_rangecheckfailure();
              }
LAB_14028c93a:
              *(undefined1 *)((longlong)&local_178 + uVar20) = 0;
              goto LAB_14028c93f;
            }
            sVar8 = FUN_140292ca0(lVar17);
            if ((sVar8 == 0xeba) || (sVar8 = FUN_140292ca0(lVar17), sVar8 == 0xebc)) {
              if (DAT_14050bdd0 < 184.86) {
                _DAT_14050bdcc = _DAT_14050bdcc - DAT_14050bdc8;
              }
              bVar22 = (int)uVar19 == 3;
LAB_14028c876:
              *(bool *)((longlong)&local_178 + uVar20) = bVar22;
            }
            else {
              sVar8 = FUN_140292ca0(lVar17);
              if (sVar8 == 0xeb8) {
                if ((*(byte *)(lVar17 + 8) >> 6 & 1) == 0) {
                  bVar22 = (uVar20 - 1 & 0xfffffffffffffffd) == 0;
                }
                else {
                  bVar22 = (uVar20 & 0xfffffffffffffffd) == 0;
                }
                goto LAB_14028c876;
              }
              sVar8 = FUN_140292ca0(lVar17);
              if (sVar8 == 0xcd0) {
                if (uVar20 == 0) {
                  if ((*(byte *)(lVar17 + 8) >> 5 & 1) == 0) {
                    local_178 = local_178 & 0xffffff00;
                  }
                  else {
LAB_14028c8c3:
                    *(undefined1 *)((longlong)&local_178 + uVar20) = 1;
                  }
                }
                else {
                  if ((uVar20 != 2) || ((*(byte *)(lVar17 + 8) >> 5 & 1) == 0)) goto LAB_14028c8c3;
                  local_178._0_3_ = (uint3)(ushort)local_178;
                }
              }
              else {
                if (((uVar20 & 0xfffffffffffffffd) == 0) &&
                   (sVar8 = FUN_140292ca0(lVar17), sVar8 == 0xcd4)) {
                  if (3 < uVar20) {
                    /* WARNING: Subroutine does not return */
                    __report_rangecheckfailure();
                  }
                  goto LAB_14028c93a;
                }
                if ((uVar20 != 1) || (sVar8 = FUN_140292ca0(lVar17), sVar8 != 0xe8c))
                goto LAB_14028c8c3;
                local_178._0_2_ = (ushort)(byte)local_178;
              }
            }
LAB_14028c93f:
            bVar18 = local_174 + 1;
            if (*(char *)((longlong)&local_178 + uVar20) == '\0') {
              bVar18 = local_174;
            }
            local_174 = bVar18;
            uVar19 = (ulonglong)((int)uVar19 + 1);
            uVar20 = uVar20 + 1;
          } while ((longlong)uVar20 < 4);
          bVar21 = *(byte *)(*(longlong *)(param_1 + 0x10) + 8 + lVar5 * 0xc);
          bVar18 = bVar21 + 2;
          uVar10 = bVar18 - 4 & 0xff;
          if (bVar18 < 4) {
            uVar10 = (uint)bVar18;
          }
          uVar20 = 0;
          bVar18 = 0;
          if (lVar15 == 0) {
LAB_14028d44a:
            uVar20 = (ulonglong)bVar21;
            if (*(char *)((longlong)&local_178 + uVar20) == '\0') {
              bVar21 = bVar21 + 1 & 3;
              uVar20 = (ulonglong)bVar21;
              if (*(char *)((longlong)&local_178 + uVar20) == '\0') {
                bVar21 = bVar21 - 2 & 3;
                uVar20 = (ulonglong)bVar21;
                if (*(char *)((longlong)&local_178 + uVar20) == '\0') goto LAB_14028cf79;
              }
            }
            piVar1 = (int *)(*(longlong *)(param_1 + 0x10) + lVar5 * 0xc);
            *piVar1 = *piVar1 + (int)*(char *)((longlong)&local_168 + uVar20);
            piVar1 = (int *)(*(longlong *)(param_1 + 0x10) + 4 + lVar5 * 0xc);
            *piVar1 = *piVar1 + (int)*(char *)((longlong)&local_164 + uVar20);
            *(byte *)(*(longlong *)(param_1 + 0x10) + 8 + lVar5 * 0xc) = bVar21;
            DAT_14050bdd0 = DAT_14050bdd0 + 9.0;
            cVar7 = *(char *)(*(longlong *)(param_1 + 0x10) + 9 + lVar5 * 0xc);
            param_2 = local_170;
            if (cVar7 != '\0') {
              *(char *)(*(longlong *)(param_1 + 0x10) + 9 + lVar5 * 0xc) = cVar7 + -1;
            }
          }
          else {
            DAT_14050bdd0 = DAT_14050bdd0 + 214160.0;
            sVar8 = FUN_140292ca0(lVar15);
            if ((sVar8 == 0xcd2) && (*(longlong *)(lVar15 + 0x28) != 0)) {
              uVar14 = FUN_1400a2050();
              uVar9 = FUN_1400077e8(uVar14);
              uVar11 = FUN_140008a88(uVar9);
              if (*(uint *)(lVar15 + 0x3c) <= uVar11) {
                DAT_14050bdd0 = DAT_14050bdd0 + 222824.0;
                local_c8 = 0xf;
                local_d0 = 0;
                local_e0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
                FUN_140004e60(local_e0,&DAT_14036a628,0);
                uVar11 = *(int *)(*(longlong *)(lVar15 + 0x28) + 0xc) % 0x1a;
                if (DAT_14050bdd0 < 159.055) {
                  _DAT_14050bdcc = _DAT_14050bdcc - DAT_14050bdc8;
                }
                uVar19 = uVar20;
                if (-1 < (int)uVar11) {
                  uVar19 = (ulonglong)uVar11;
                }
                lVar17 = *(longlong *)(lVar15 + 0x28);
                if (*(char *)(lVar17 + 0x78) == '\x03') {
                  uVar14 = FUN_140031558(local_100,(int)uVar19 % 7);
                  uVar14 = FUN_1400118c4(&local_140,"audio/notes/drum_",uVar14);
                  uVar14 = FUN_1400313b0(&local_120,uVar14,&DAT_14036a62c);
                  FID_conflict_operator_(local_e0,uVar14);
                  if (0xf < local_108) {
                    FUN_140004184(CONCAT71(uStack_11f,local_120),local_108 + 1,1);
                  }
                  local_108 = 0xf;
                  local_110 = 0;
                  local_120 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
                  if (0xf < local_128) {
                    FUN_140004184(CONCAT71(uStack_13f,local_140),local_128 + 1,1);
                  }
                  local_128 = 0xf;
                  local_130 = 0;
                  local_140 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
LAB_14028cc6f:
                  if (0xf < local_e8) {
                    FUN_140004184(local_100[0],local_e8 + 1,1);
                  }
                }
                else {
                  if (*(char *)(lVar17 + 0x78) == '\x02') {
                    uVar14 = FUN_140031558(local_100,uVar19);
                    uVar14 = FUN_1400118c4(&local_120,"audio/notes/bass_",uVar14);
                    uVar14 = FUN_1400313b0(&local_140,uVar14,&DAT_14036a64c);
                    FID_conflict_operator_(local_e0,uVar14);
                    if (0xf < local_128) {
                      FUN_140004184(CONCAT71(uStack_13f,local_140),local_128 + 1,1);
                    }
                    local_128 = 0xf;
                    local_130 = 0;
                    local_140 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0
                    ;
                    if (0xf < local_108) {
                      FUN_140004184(CONCAT71(uStack_11f,local_120),local_108 + 1,1);
                    }
                    local_108 = 0xf;
                    local_110 = 0;
                    local_120 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0
                    ;
                    goto LAB_14028cc6f;
                  }
                  if (*(char *)(lVar17 + 0x78) == '\x01') {
                    uVar14 = FUN_140031558(local_100,uVar19);
                    uVar14 = FUN_1400118c4(&local_120,"audio/notes/piano_",uVar14);
                    uVar14 = FUN_1400313b0(&local_140,uVar14,&DAT_14036a66c);
                    FID_conflict_operator_(local_e0,uVar14);
                    if (0xf < local_128) {
                      FUN_140004184(CONCAT71(uStack_13f,local_140),local_128 + 1,1);
                    }
                    local_128 = 0xf;
                    local_130 = 0;
                    local_140 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0
                    ;
                    if (0xf < local_108) {
                      FUN_140004184(CONCAT71(uStack_11f,local_120),local_108 + 1,1);
                    }
                    local_108 = 0xf;
                    local_110 = 0;
                    local_120 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0
                    ;
                    goto LAB_14028cc6f;
                  }
                  if (*(char *)(lVar17 + 0x78) == '\x04') {
                    uVar14 = FUN_140031558(&local_120,uVar19);
                    uVar14 = FUN_1400118c4(local_100,"audio/notes/sax_",uVar14);
                    uVar14 = FUN_1400313b0(&local_140,uVar14,&DAT_14036a68c);
                    FID_conflict_operator_(local_e0,uVar14);
                    if (0xf < local_128) {
                      FUN_140004184(CONCAT71(uStack_13f,local_140),local_128 + 1,1);
                    }
                    local_128 = 0xf;
                    local_130 = 0;
                    local_140 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0
                    ;
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                               local_100);
LAB_14028ce89:
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_120);
                  }
                  else {
                    if (*(char *)(lVar17 + 0x78) == '\x05') {
                      uVar14 = FUN_140031558(&local_120,uVar19);
                      uVar14 = FUN_1400118c4(&local_140,"audio/notes/flute_",uVar14);
                      uVar14 = FUN_1400313b0(local_100,uVar14,&DAT_14036a6ac);
                      FID_conflict_operator_(local_e0,uVar14);
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_100);
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_140);
                      goto LAB_14028ce89;
                    }
                    if (*(char *)(lVar17 + 0x78) == '\x06') {
                      uVar14 = FUN_140031558(&local_120,uVar19);
                      uVar14 = FUN_1400118c4(&local_140,"audio/notes/spanish_guitar_",uVar14);
                      uVar14 = FUN_1400313b0(local_100,uVar14,&DAT_14036a6cc);
                      FID_conflict_operator_(local_e0,uVar14);
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_100);
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_140);
                      goto LAB_14028ce89;
                    }
                    if (*(char *)(lVar17 + 0x78) == '\a') {
                      uVar14 = FUN_140031558(&local_120,uVar19);
                      uVar14 = FUN_1400118c4(&local_140,"audio/notes/violin_",uVar14);
                      uVar14 = FUN_1400313b0(local_100,uVar14,&DAT_14036a6f4);
                      FID_conflict_operator_(local_e0,uVar14);
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_100);
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_140);
                      goto LAB_14028ce89;
                    }
                    if (*(char *)(lVar17 + 0x78) == '\b') {
                      uVar14 = FUN_140031558(&local_120,uVar19);
                      uVar14 = FUN_1400118c4(&local_140,"audio/notes/lyre_",uVar14);
                      uVar14 = FUN_1400313b0(local_100,uVar14,&DAT_14036a714);
                      FID_conflict_operator_(local_e0,uVar14);
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 local_100);
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_140);
                      goto LAB_14028ce89;
                    }
                  }
                }
                if ((local_d0 != 0) && (lVar17 = FUN_1400a6e70(), lVar17 != 0)) {
                  local_148 = &local_140;
                  local_128 = 0xf;
                  local_130 = 0;
                  local_140 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
                  FUN_140004d38(&local_140,local_e0,0,0xffffffffffffffff);
                  uVar14 = FUN_1400a6e70();
                  FUN_1401a8f24(uVar14,&local_140);
                }
                uVar3 = *(ushort *)(lVar15 + 4);
                lVar17 = FUN_1400a20d8();
                FUN_140292ab0(lVar15,*(undefined4 *)
                                      ((ulonglong)uVar3 * 0x378 + 0x10c + *(longlong *)(lVar17 + 8))
                             );
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_e0);
              }
            }
            sVar8 = FUN_140292ca0(lVar15);
            if (sVar8 == 0xeba) {
              *(undefined1 *)(*(longlong *)(param_1 + 0x10) + 9 + lVar5 * 0xc) = 0;
            }
            sVar8 = FUN_140292ca0(lVar15);
            if (sVar8 == 0xebc) {
              *(undefined1 *)(*(longlong *)(param_1 + 0x10) + 9 + lVar5 * 0xc) = 0;
            }
            sVar8 = FUN_140292ca0(lVar15);
            if (sVar8 == 0xcd6) {
              _DAT_14050bdcc = _DAT_14050bdcc - ((int)DAT_14050bdc8 + (int)DAT_14050bdd0);
            }
            else {
              sVar8 = FUN_140292ca0(lVar15);
              if ((sVar8 != 0xdaa) && (sVar8 = FUN_140292ca0(lVar15), sVar8 != 0xe8c)) {
                sVar8 = FUN_140292ca0(lVar15);
                if (sVar8 == 0xeb6) {
                  if (DAT_14050bdd0 < 149.259) {
                    _DAT_14050bdcc = _DAT_14050bdcc - DAT_14050bdc8;
                  }
                  cVar7 = *(char *)(*(longlong *)(param_1 + 0x10) + 8 + lVar5 * 0xc);
                  if ((*(byte *)(lVar15 + 8) >> 5 & 1) == 0) {
                    if (cVar7 == '\0') {
                      bVar21 = 1;
                    }
                    else {
                      bVar21 = bVar18;
                      if (cVar7 != '\x01') {
                        bVar21 = (cVar7 == '\x02') + 2;
                      }
                    }
                  }
                  else if (cVar7 == '\0') {
                    bVar21 = 3;
                  }
                  else if (cVar7 == '\x01') {
                    bVar21 = 2;
                  }
                  else {
                    bVar21 = cVar7 == '\x02';
                  }
                  local_178 = 0;
                  *(undefined1 *)((longlong)&local_178 + (ulonglong)bVar21) =
                       *(undefined1 *)((longlong)&local_178 + (ulonglong)bVar21);
                }
                sVar8 = FUN_140292ca0(lVar15);
                if (sVar8 == 0xeb8) {
                  if ((*(byte *)(lVar15 + 8) >> 6 & 1) == 0) {
                    local_178._0_3_ = (uint3)(ushort)local_178;
                    local_178 = local_178 & 0xffffff00;
                  }
                  else {
                    local_178 = local_178 & 0xffffff;
                    local_178._0_2_ = (ushort)(byte)local_178;
                  }
                }
                sVar8 = FUN_140292ca0(lVar15);
                if (sVar8 == 0xea8) {
                  if ((*(byte *)(lVar15 + 8) >> 5 & 1) == 0) {
                    local_178 = local_178 & 0xff;
                    bVar21 = bVar18;
                  }
                  else {
                    DAT_14050bdd0 = DAT_14050bdd0 + 241109.0;
                    local_178 = local_178 & 0xff0000;
                    bVar21 = 2;
                  }
                }
                sVar8 = FUN_140292ca0(lVar15);
                if (sVar8 == 0xeaa) {
                  local_178 = local_178 & 0xff000000;
                  bVar21 = 3;
                }
                sVar8 = FUN_140292ca0(lVar15);
                if (sVar8 == 0xeac) {
                  local_178._1_3_ = (uint3)(local_178 >> 8) & 0xff;
                  local_178 = (uint)local_178._1_3_ << 8;
                  bVar21 = 1;
                }
                sVar8 = FUN_140292ca0(lVar15);
                if (sVar8 == 0xcd0) {
                  if ((*(byte *)(lVar15 + 8) >> 6 & 1) == 0) {
                    *(undefined1 *)(*(longlong *)(param_1 + 0x10) + 10 + lVar5 * 0xc) = 0x1e;
                    param_2 = local_170;
                    goto LAB_14028d4d9;
                  }
                  iVar12 = FUN_1402d3d58();
                  if (iVar12 % 100 == 0x26) {
                    DAT_14050bdd0 = DAT_14050bdd0 + (float)(int)DAT_14050bdc8;
                  }
                  FUN_140292c44(lVar15,0x40);
                  _DAT_14050bdcc = _DAT_14050bdcc - ((int)DAT_14050bdc8 + (int)DAT_14050bdd0);
                  if ((*(byte *)(lVar15 + 8) >> 5 & 1) == 0) {
                    local_178._0_3_ = (uint3)(ushort)local_178;
                  }
                  else {
                    local_178 = local_178 & 0xffffff00;
                  }
                  bVar6 = bVar21;
                  if ((((*(char *)(*(longlong *)(param_1 + 0x10) + 8 + lVar5 * 0xc) - 1U & 0xfd) ==
                        0) && (bVar6 = bVar18, (byte)local_178 == '\0')) &&
                     (bVar6 = bVar21, local_178._2_1_ != '\0')) {
                    bVar6 = 2;
                  }
                  bVar21 = bVar6;
                  FUN_140292c80(lVar15,0x20);
                  FUN_140292ab0(lVar15,0);
                  FUN_140292a68(lVar15);
                }
                sVar8 = FUN_140292ca0(lVar15);
                if (sVar8 == 0xd56) {
                  if ((*(byte *)(lVar15 + 8) >> 6 & 1) == 0) {
                    *(undefined1 *)(*(longlong *)(param_1 + 0x10) + 10 + lVar5 * 0xc) = 0x1e;
                    param_2 = local_170;
                    goto LAB_14028d4d9;
                  }
                  if (DAT_14050bdd0 < 50.0653) {
                    _DAT_14050bdcc = _DAT_14050bdcc - DAT_14050bdc8;
                  }
                  bVar21 = ((byte)*(undefined2 *)(lVar15 + 8) >> 5 & 1) * '\x02' +
                           ((byte)((ushort)*(undefined2 *)(lVar15 + 8) >> 9) & 1);
                  FUN_140292c44(lVar15,0x40);
                  if (DAT_14050bdd0 < 106.959) {
                    _DAT_14050bdcc = _DAT_14050bdcc - DAT_14050bdc8;
                  }
                }
                sVar8 = FUN_140292ca0(lVar15);
                if (sVar8 == 0xd54) {
                  *(undefined1 *)(*(longlong *)(param_1 + 0x10) + 10 + lVar5 * 0xc) = 200;
                  _DAT_14050bdcc = _DAT_14050bdcc - ((int)DAT_14050bdc8 + (int)DAT_14050bdd0);
                  iVar12 = FUN_14028d664(param_1,lVar15);
                  uVar11 = local_174 + 1;
                  if (*(char *)((longlong)&local_178 + (ulonglong)uVar10) != '\0') {
                    uVar11 = (uint)local_174;
                  }
                  param_2 = local_170;
                  if ((int)uVar11 <= iVar12 + 1) {
                    uVar4 = *(undefined2 *)(lVar15 + 8);
                    bVar18 = (byte)uVar4;
                    if ((bVar18 >> 6 & 1) != 0) {
                      FUN_140292c44(lVar15,0x40);
                      uVar19 = uVar20;
                      do {
                        lVar17 = *(longlong *)(param_1 + 0x10);
                        if (((*(char *)(lVar17 + 9 + uVar20) != '\0') &&
                            (*(uint *)(lVar17 + uVar20) == (uint)*(byte *)(lVar15 + 10))) &&
                           ((*(uint *)(lVar17 + 4 + uVar20) == (uint)*(byte *)(lVar15 + 0xb) &&
                            (*(char *)(lVar17 + 10 + uVar20) != '\0')))) {
                          if ((int)uVar19 < 4) {
                            do {
                              uVar10 = (uint)uVar19;
                              if ((uVar10 != (byte)((bVar18 >> 5 & 1) * '\x02' +
                                                   ((byte)((ushort)uVar4 >> 9) & 1))) &&
                                 (*(char *)((longlong)&local_178 + (longlong)(int)uVar10) != '\0'))
                              break;
                              DAT_14050bdd0 = DAT_14050bdd0 + 2.0;
                              uVar19 = (ulonglong)(uVar10 + 1);
                              _DAT_14050bdcc = _DAT_14050bdcc + 0x2f;
                            } while ((int)(uVar10 + 1) < 4);
                            iVar12 = (int)uVar19;
                            if (iVar12 < 4) {
                              *(undefined1 *)(*(longlong *)(param_1 + 0x10) + 10 + uVar20) = 0;
                              *(char *)(*(longlong *)(param_1 + 0x10) + 8 + uVar20) = (char)uVar19;
                              piVar1 = (int *)(*(longlong *)(param_1 + 0x10) + uVar20);
                              *piVar1 = *piVar1 + (int)*(char *)((longlong)&local_168 +
                                                                (longlong)iVar12);
                              if (DAT_14050bdd0 < 72.7061) {
                                _DAT_14050bdcc = _DAT_14050bdcc - DAT_14050bdc8;
                              }
                              piVar1 = (int *)(*(longlong *)(param_1 + 0x10) + 4 + uVar20);
                              *piVar1 = *piVar1 + (int)*(char *)((longlong)&local_164 +
                                                                (longlong)iVar12);
                              pcVar2 = (char *)(*(longlong *)(param_1 + 0x10) + 9 + uVar20);
                              *pcVar2 = *pcVar2 + -1;
                              iVar13 = FUN_1402d3d58();
                              if (iVar13 % 100 == 0xc) {
                                DAT_14050bdd0 = DAT_14050bdd0 + (float)(int)DAT_14050bdc8;
                              }
                              uVar19 = (ulonglong)(iVar12 + 1);
                              goto LAB_14028d434;
                            }
                          }
                          if (0x1e < *(byte *)(*(longlong *)(param_1 + 0x10) + 10 + uVar20)) {
                            *(undefined1 *)(*(longlong *)(param_1 + 0x10) + 10 + uVar20) = 0x1e;
                          }
                        }
LAB_14028d434:
                        uVar20 = uVar20 + 0xc;
                        param_2 = local_170;
                      } while ((longlong)uVar20 < 600);
                    }
                  }
                  goto LAB_14028d4d9;
                }
                goto LAB_14028d44a;
              }
            }
LAB_14028cf79:
            *(undefined1 *)(*(longlong *)(param_1 + 0x10) + 9 + lVar5 * 0xc) = 0;
            param_2 = local_170;
          }
        }
        else {
          if (lVar15 != 0) {
            if ((*(byte *)(lVar15 + 8) >> 2 & 1) != 0) {
              _DAT_14050bdcc = _DAT_14050bdcc - ((int)DAT_14050bdc8 + (int)DAT_14050bdd0);
              *(undefined1 *)(*(longlong *)(param_1 + 0x10) + 10 + lVar5 * 0xc) = 0;
              if (DAT_14050bdd0 < 104.955) {
                _DAT_14050bdcc = _DAT_14050bdcc - DAT_14050bdc8;
              }
              *(undefined1 *)(*(longlong *)(param_1 + 0x10) + 9 + lVar5 * 0xc) = 0;
              FUN_140292c44(lVar15,4);
              param_2 = local_170;
              goto LAB_14028d4d9;
            }
            sVar8 = FUN_140292ca0(lVar15);
            if ((((sVar8 == 0xcd0) || (sVar8 = FUN_140292ca0(lVar15), sVar8 == 0xd56)) ||
                (sVar8 = FUN_140292ca0(lVar15), sVar8 == 0xd54)) &&
               ((*(byte *)(lVar15 + 8) >> 6 & 1) != 0)) {
              *(undefined1 *)(*(longlong *)(param_1 + 0x10) + 10 + lVar5 * 0xc) = 0;
              goto LAB_14028c7d8;
            }
          }
          pcVar2 = (char *)(*(longlong *)(param_1 + 0x10) + 10 + lVar5 * 0xc);
          *pcVar2 = *pcVar2 + -1;
          param_2 = local_170;
          if (*(char *)(*(longlong *)(param_1 + 0x10) + 10 + lVar5 * 0xc) == '\0') {
            *(undefined1 *)(*(longlong *)(param_1 + 0x10) + 9 + lVar5 * 0xc) = 0;
          }
        }
      }
LAB_14028d4d9:
      local_160 = local_160 + 1;
      local_158 = local_158 + 1;
    } while (local_158 < 0x32);
    uVar10 = local_15c - *(int *)(param_1 + 8);
  } while( true );
}


