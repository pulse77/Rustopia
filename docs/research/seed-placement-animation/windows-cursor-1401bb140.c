/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1401bb140(longlong param_1,float *param_2,char param_3)

{
  ushort uVar1;
  uint uVar2;
  undefined4 uVar3;
  bool bVar4;
  bool bVar5;
  bool bVar6;
  char cVar7;
  char cVar8;
  short sVar9;
  int iVar10;
  undefined8 uVar11;
  longlong lVar12;
  longlong lVar13;
  ulonglong uVar14;
  longlong *plVar15;
  ulonglong uVar16;
  int iVar17;
  uint uVar18;
  int *piVar19;
  float fVar20;
  undefined1 auStack_f8 [32];
  undefined1 local_d8;
  uint local_d0;
  undefined1 local_c8;
  char local_b8;
  float local_b0;
  float local_ac;
  float local_a8;
  float local_a4;
  int local_a0;
  undefined8 local_98;
  int local_90;
  float local_88;
  float local_84;
  undefined8 local_78;
  float local_70;
  float fStack_6c;
  float local_68;
  float local_64;
  undefined8 local_60;
  ulonglong local_58;
  ulonglong local_50;
  longlong lStack_48;
  undefined8 local_40;
  ulonglong local_38;
  ulonglong local_30;

  local_78 = 0xfffffffffffffffe;
  local_30 = DAT_1403fff60 ^ (ulonglong)auStack_f8;
  DAT_14040b3cc = DAT_14040b3cc - ((int)DAT_14040b3c8 + (int)DAT_14040b3d0);
  local_b8 = param_3;
  local_98 = param_2;
  uVar11 = FUN_1400a6e70();
  lVar12 = FUN_1401a9618(uVar11);
  if (lVar12 == 0) {
    return;
  }
  uVar11 = FUN_1400a6e70();
  lVar12 = FUN_1401a9618(uVar11);
  if (*(uint *)(lVar12 + 0x1bdc) < 0x80000000) {
    return;
  }
  uVar11 = FUN_1400a6e70();
  cVar7 = FUN_1401aa5a8(uVar11);
  if (cVar7 != '\0') {
    return;
  }
  uVar11 = FUN_1400a6e70();
  uVar11 = FUN_1401a9618(uVar11);
  lVar12 = FUN_140246ce0(uVar11);
  if (*(short *)(lVar12 + 8) == 0x10a4) {
    return;
  }
  DAT_14040b3c9 = 0;
  if (*(char *)(param_1 + 0xf4) != '\0') {
    DAT_14040b3c9 = 0;
    return;
  }
  uVar11 = FUN_1400a6e70();
  lVar12 = FUN_1401a9618(uVar11);
  cVar7 = FUN_1400b7a10(lVar12 + 0x3c8);
  if (cVar7 == '\0') {
    DAT_14040b3d0 = DAT_14040b3d0 + 138971.0;
    return;
  }
  uVar11 = FUN_1400a6e70();
  lVar12 = FUN_1401a9618(uVar11);
  if (*(int *)(lVar12 + 0x1e0) != 0) {
LAB_1401bc3d6:
    uVar11 = FUN_1400a6e70();
    lVar12 = FUN_1401a9618(uVar11);
    if ((*(uint *)(lVar12 + 0x230) >> 0xb & 1) != 0) {
      local_38 = 0xf;
      local_40 = 0;
      local_50 = local_50 & 0xffffffffffffff00;
      FUN_140004e60(&local_50,"`!(Can\'t, you are frozen!)``",0x1c);
      uVar11 = FUN_1400a6e70();
      lVar12 = FUN_1401a9618(uVar11);
      uVar3 = *(undefined4 *)(lVar12 + 0x48);
      lVar12 = FUN_1400a6e70();
      local_d8 = 1;
      FUN_1402a4188(lVar12 + 0x188,uVar3,&local_50,0);
      if (0xf < local_38) {
        FUN_140004184(local_50,local_38 + 1,1);
      }
    }
    return;
  }
  uVar11 = FUN_1400a6e70();
  lVar12 = FUN_1401a9618(uVar11);
  if ((*(uint *)(lVar12 + 0x230) >> 0xb & 1) != 0) goto LAB_1401bc3d6;
  lVar12 = FUN_1400a6e70();
  uVar18 = *(uint *)(lVar12 + 0x1f0);
  lVar12 = FUN_1400a20d8();
  piVar19 = (int *)((longlong)(int)uVar18 * 0x378 + *(longlong *)(lVar12 + 8));
  iVar17 = piVar19[1];
  DAT_14040b3cc = DAT_14040b3cc + 0x28;
  local_88 = *param_2;
  local_84 = param_2[1];
  local_a0 = iVar17;
  uVar11 = FUN_1400a6e70();
  uVar11 = FUN_1401a89d8(uVar11);
  lVar12 = FUN_14029f384(uVar11,&local_88);
  if (((piVar19[1] == 0x25) || (piVar19[1] == 0x40)) || (piVar19[1] == 0x81)) {
    if (lVar12 == 0) {
      return;
    }
    sVar9 = FUN_140292ca0(lVar12);
    if ((((sVar9 != 0x76e) && (sVar9 = FUN_140292ca0(lVar12), sVar9 != 0xb82)) &&
        ((sVar9 = FUN_140292ca0(lVar12), sVar9 != 0x101c &&
         ((sVar9 = FUN_140292ca0(lVar12), sVar9 != 0x1652 &&
          (sVar9 = FUN_140292ca0(lVar12), sVar9 != 0x10a8)))))) &&
       ((uVar1 = *(ushort *)(lVar12 + 4), lVar13 = FUN_1400a20d8(), param_3 = local_b8,
        *(int *)((ulonglong)uVar1 * 0x378 + 4 + *(longlong *)(lVar13 + 8)) != 0x62 &&
        (sVar9 = FUN_140292ca0(lVar12), param_3 = local_b8, sVar9 != 0x11e6)))) {
      return;
    }
  }
  if (lVar12 == 0) {
    return;
  }
  if ((iVar17 != 0) && (*(uint *)(param_1 + 0xd8) == (uint)*(ushort *)(lVar12 + 0xc))) {
    return;
  }
  *(uint *)(param_1 + 0xd8) = (uint)*(ushort *)(lVar12 + 0xc);
  if ((param_3 != '\0') && (iVar17 == 0)) {
    uVar11 = FUN_1400a6e70();
    uVar11 = FUN_1401a9618(uVar11);
    lVar13 = FUN_1402461bc(uVar11);
    if ((lVar13 == lVar12) &&
       ((cVar7 = FUN_14028ec90(lVar12), cVar7 != '\0' &&
        (uVar1 = *(ushort *)(lVar12 + 4), lVar13 = FUN_1400a20d8(),
        *(int *)((ulonglong)uVar1 * 0x378 + 4 + *(longlong *)(lVar13 + 8)) != 0x2b)))) {
      uVar11 = FUN_1400a6e70();
      uVar11 = FUN_1401a9618(uVar11);
      FUN_140245e84(uVar11,lVar12,0);
      return;
    }
    sVar9 = FUN_140292ca0(lVar12);
    if ((sVar9 == 0x1268) && ((*(byte *)(lVar12 + 8) >> 6 & 1) != 0)) {
      uVar11 = FUN_1400a6e70();
      lVar13 = FUN_1401a9618(uVar11);
      cVar7 = FUN_14025c254(lVar13 + 0x358,0x6a4);
      if (cVar7 != '\0') {
        uVar11 = FUN_1400a6e70();
        FUN_1401a98c0(uVar11,lVar12);
      }
    }
  }
  bVar4 = false;
  if (uVar18 == 0) {
    cVar7 = FUN_14028ec64(lVar12);
    if (cVar7 == '\0') {
      lVar13 = FUN_1400a6e70();
      lVar13 = FUN_140289fb4(lVar13 + 0x1b0,0x12);
      if (lVar13 != 0) {
        uVar18 = 0x12;
      }
    }
    else {
      DAT_14040b3d0 = DAT_14040b3d0 + 4.0;
      uVar18 = 0x20;
    }
  }
  if (iVar17 == 0) {
    uVar11 = FUN_1400a6e70();
    lVar13 = FUN_1401a9618(uVar11);
    if (*(int *)(lVar13 + 0x24c) == 0x12) {
      uVar11 = FUN_1400a6e70();
      uVar11 = FUN_1401a9618(uVar11);
      FUN_140244a88(uVar11,lVar12);
      *(uint *)(param_1 + 0xd8) = (uint)*(ushort *)(lVar12 + 0xc);
      *(undefined1 *)(param_1 + 0xe8) = 0;
      return;
    }
  }
  local_50 = 0;
  lStack_48 = 0;
  local_40 = 0;
  uVar11 = FUN_1400a6e70();
  uVar11 = FUN_1401a9618(uVar11);
  FUN_140255c84(uVar11,&local_b0);
  if (uVar18 == 0x12) {
    uVar11 = FUN_1400a6e70();
    fVar20 = (float)FUN_1401aa994(uVar11);
  }
  else if (uVar18 - 0x12ec < 5) {
    uVar11 = FUN_1400a6e70();
    uVar11 = FUN_1401a9618(uVar11);
    lVar13 = FUN_140246ce0(uVar11);
    if (*(short *)(lVar13 + 10) == 0x12e8) {
      DAT_14040b3d0 = DAT_14040b3d0 + 148722.0;
      uVar11 = FUN_1400a6e70();
      fVar20 = (float)FUN_1401aa8f4(uVar11);
      fVar20 = fVar20 + 96.0;
    }
    else {
      uVar11 = FUN_1400a6e70();
      fVar20 = (float)FUN_1401aa8f4(uVar11);
      fVar20 = fVar20 + 32.0;
    }
  }
  else {
    uVar11 = FUN_1400a6e70();
    fVar20 = (float)FUN_1401aa8f4(uVar11);
  }
  local_a4 = local_a4 + fVar20;
  local_ac = local_ac - fVar20;
  local_a8 = local_a8 + fVar20;
  local_b0 = local_b0 - fVar20;
  local_70 = local_b0;
  fStack_6c = local_ac;
  local_68 = local_a8;
  local_64 = local_a4;
  uVar11 = FUN_1401b4bb8();
  FUN_1402a020c(uVar11,&local_70,&local_50);
  uVar16 = 0;
  uVar14 = (longlong)(lStack_48 - local_50) >> 3;
  if (uVar14 != 0) {
    do {
      if (*(longlong *)(local_50 + uVar16 * 8) == lVar12) {
        bVar4 = true;
      }
      uVar16 = (ulonglong)((int)uVar16 + 1);
      param_2 = local_98;
    } while (uVar16 < uVar14);
  }
  FUN_1400a6e70();
  lVar13 = FUN_1401a9618();
  if (*(char *)(lVar13 + 0x222) != '\0') {
    iVar10 = FUN_1402d3d58();
    if (iVar10 % 100 == 0x58) {
      DAT_14040b3d0 = DAT_14040b3d0 + (float)(int)DAT_14040b3c8;
    }
    bVar4 = true;
  }
  if (((uVar18 == 0xe78) || (uVar18 == 0x10bc)) || (uVar18 == 0x18b6)) {
    bVar4 = true;
  }
  uVar11 = FUN_1400a6e70();
  if (!bVar4) {
    lVar12 = FUN_1401a9618();
    local_98 = (float *)CONCAT44(*(float *)(lVar12 + 0xc) - param_2[1],
                                 *(float *)(lVar12 + 8) - *param_2);
    fVar20 = (float)FUN_14000ebec(&local_98);
    if (fVar20 < 150.0) {
      DAT_14040b3c9 = 1;
    }
    goto LAB_1401bc3c8;
  }
  cVar7 = FUN_1401ab66c(uVar11,piVar19);
  local_90 = piVar19[1];
  if (iVar17 == 0) {
    uVar11 = FUN_1400a6e70();
    uVar11 = FUN_1401a9618(uVar11);
    FUN_140244a88(uVar11,lVar12);
  }
  if ((*piVar19 == 0xc54) && (*(short *)(lVar12 + 6) == 0)) goto LAB_1401bc3c8;
  if (iVar17 == 0) {
    local_70 = *local_98;
    fStack_6c = local_98[1];
    uVar11 = FUN_1401530d4();
    cVar8 = FUN_140152b78(uVar11,&local_70);
    if (cVar8 != '\0') goto LAB_1401bc3c8;
  }
  bVar4 = true;
  cVar8 = FUN_14027beb4(uVar18);
  if ((cVar8 != '\0') && (*(short *)(lVar12 + 6) != 0xbbc)) {
    plVar15 = (longlong *)FUN_1400a20b8();
    local_58 = 0xf;
    local_60 = 0;
    local_70 = (float)((uint)local_70 & 0xffffff00);
    FUN_140004e60(&local_70,"audio/cant_place_tile.wav");
    local_d0 = local_d0 & 0xffffff00;
    local_d8 = 1;
    (**(code **)(*plVar15 + 0x18))(plVar15,&local_70,0,0);
    bVar4 = false;
  }
  sVar9 = FUN_140292ca0();
  if ((sVar9 == 0) || (uVar18 == 0x336)) {
    if (local_a0 != 0) {
      if (local_90 == 1) {
        plVar15 = (longlong *)FUN_1400a20b8();
        local_58 = 0xf;
        local_60 = 0;
        local_70 = (float)((uint)local_70 & 0xffffff00);
        FUN_140004e60(&local_70,"audio/cant_place_tile.wav",0x19);
        local_d0 = local_d0 & 0xffffff00;
        local_d8 = 1;
        (**(code **)(*plVar15 + 0x18))(plVar15,&local_70,0,0);
        DAT_14040b3d0 = DAT_14040b3d0 + 129838.0;
      }
      else if ((cVar7 == '\0') || (*(ushort *)(lVar12 + 6) != uVar18)) {
        DAT_14040b3cc = DAT_14040b3cc + 0x13;
        uVar11 = FUN_1400a6e70();
        cVar7 = FUN_1401ab618(uVar11,piVar19);
        if (cVar7 == '\0') {
          uVar2 = piVar19[1];
          if ((((uVar2 < 0x26) && ((0x2000100108U >> ((longlong)(int)uVar2 & 0x3fU) & 1) != 0)) ||
              (uVar2 == 0x6b)) || (uVar2 == 0x81)) {
            DAT_14040b3d0 = DAT_14040b3d0 + 3.0;
            *(undefined1 *)(param_1 + 0xe8) = 0;
          }
          cVar7 = FUN_1401bc688(param_1);
          if (cVar7 != '\0') {
            uVar2 = piVar19[1];
            if ((((0x25 < uVar2) || ((0x2000100100U >> ((longlong)(int)uVar2 & 0x3fU) & 1) == 0)) &&
                ((uVar2 != 0x6b && (uVar2 != 0x81)))) ||
               (cVar7 = FUN_1401bc6c8(param_1), cVar7 != '\0')) {
              if (DAT_14040b3d0 < 135.8) {
                DAT_14040b3cc = DAT_14040b3cc - DAT_14040b3c8;
              }
              if (piVar19[1] == 8) {
                lVar13 = FUN_1400a6e70();
                cVar7 = FUN_14029a7e4(*(undefined8 *)(lVar13 + 0x128));
                if (cVar7 != '\0') {
                  uVar11 = FUN_1400a6e70();
                  lVar13 = FUN_1401a9618(uVar11);
                  if ((((*(char *)(lVar13 + 0x221) == '\0') && (*(char *)(lVar13 + 0x222) == '\0'))
                      || ((*(byte *)(lVar13 + 0x230) & 1) == 0)) &&
                     (((iVar17 = *piVar19, 4 < iVar17 - 0x12ecU && (iVar17 != 0x12ea)) &&
                      (iVar17 != 0x4c4)))) {
                    plVar15 = (longlong *)FUN_1400a20b8();
                    local_58 = 0xf;
                    local_60 = 0;
                    local_70 = (float)((uint)local_70 & 0xffffff00);
                    FUN_140004e60(&local_70,"audio/cant_place_tile.wav",0x19);
                    local_d0 = local_d0 & 0xffffff00;
                    local_d8 = 1;
                    (**(code **)(*plVar15 + 0x18))(plVar15,&local_70,0,0);
                    local_58 = 0xf;
                    local_60 = 0;
                    local_70 = (float)((uint)local_70 & 0xffffff00);
                    FUN_140004e60(&local_70,"(Not allowed to use consumables here!)",0x26);
                    lVar13 = FUN_1400a6e70();
                    local_c8 = 0;
                    local_d0 = 2;
                    local_d8 = 1;
                    FUN_1402a3dc8(lVar13 + 0x188,lVar12,&local_70,0);
                    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                              ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                               &local_70);
                    bVar4 = false;
                  }
                }
              }
              goto LAB_1401bc1a6;
            }
            DAT_14040b3d0 = DAT_14040b3d0 + 219537.0;
          }
        }
        else {
          uVar11 = FUN_1401b4bb8();
          cVar7 = FUN_1402a08d4(uVar11,lVar12);
          if (cVar7 == '\0') {
            DAT_14040b3cc = DAT_14040b3cc + 1;
            if (local_b8 != '\0') {
              local_58 = 0xf;
              local_60 = 0;
              local_70 = (float)((uint)local_70 & 0xffffff00);
              FUN_140004e60(&local_70,"(Can\'t plant a tree in the air!)",0x20);
              lVar13 = FUN_1400a6e70();
              local_c8 = 0;
              local_d0 = 2;
              local_d8 = 1;
              FUN_1402a3dc8(lVar13 + 0x188,lVar12,&local_70,0);
              if (0xf < local_58) {
                FUN_140004184(CONCAT44(fStack_6c,local_70),local_58 + 1,1);
              }
            }
            goto LAB_1401bc3c8;
          }
          cVar7 = FUN_1401bc688(param_1);
          if (cVar7 != '\0') {
LAB_1401bc1a6:
            uVar11 = FUN_1400a6e70();
            uVar11 = FUN_1401a9618(uVar11);
            FUN_140244d94(uVar11,lVar12,uVar18);
            goto LAB_1401bc1c6;
          }
          DAT_14040b3d0 = DAT_14040b3d0 + 5604.04;
        }
      }
      goto LAB_1401bc1c3;
    }
    DAT_14040b3d0 = DAT_14040b3d0 + 8.0;
  }
  else {
    iVar17 = DAT_14040b3cc + 1;
    if (local_a0 == 0) {
      DAT_14040b3cc = iVar17 - ((int)DAT_14040b3c8 + (int)DAT_14040b3d0);
    }
    else if (local_90 == 1) {
      DAT_14040b3cc = DAT_14040b3cc + 0x27;
      cVar7 = FUN_14028ec64(lVar12);
      if (cVar7 == '\0') {
        plVar15 = (longlong *)FUN_1400a20b8();
        local_58 = 0xf;
        local_60 = 0;
        local_70 = (float)((uint)local_70 & 0xffffff00);
        FUN_140004e60(&local_70,"audio/cant_place_tile.wav",0x19);
        local_d0 = local_d0 & 0xffffff00;
        local_d8 = 1;
        (**(code **)(*plVar15 + 0x18))(plVar15,&local_70,0,0);
        DAT_14040b3d0 = DAT_14040b3d0 + 4.0;
        goto LAB_1401bc1c3;
      }
      DAT_14040b3cc = DAT_14040b3cc + 1;
    }
    else {
      DAT_14040b3d0 = DAT_14040b3d0 + 7.0;
      DAT_14040b3cc = iVar17;
      if ((cVar7 == '\0') && (cVar8 = FUN_14028ec64(lVar12), cVar8 != '\0')) {
        if (local_b8 == '\0') goto LAB_1401bc3c8;
        uVar2 = piVar19[1];
        if (((uVar2 < 0x26) && ((0x2000100100U >> ((longlong)(int)uVar2 & 0x3fU) & 1) != 0)) ||
           ((uVar2 == 0x6b || (uVar2 == 0x81)))) {
          cVar7 = FUN_1401bc6c8(param_1);
          if ((cVar7 == '\0') || (cVar7 = FUN_1401bc688(param_1), cVar7 == '\0')) {
            *(undefined1 *)(param_1 + 0xe8) = 0;
            if (DAT_14040b3d0 < 86.31) {
              DAT_14040b3cc = DAT_14040b3cc - DAT_14040b3c8;
            }
            bVar4 = false;
          }
          if (piVar19[1] == 8) {
            lVar13 = FUN_1400a6e70();
            cVar7 = FUN_14029a7e4(*(undefined8 *)(lVar13 + 0x128));
            if (cVar7 != '\0') {
              uVar11 = FUN_1400a6e70();
              lVar13 = FUN_1401a9618(uVar11);
              if (((*(char *)(lVar13 + 0x221) == '\0') && (*(char *)(lVar13 + 0x222) == '\0')) ||
                 ((*(byte *)(lVar13 + 0x230) & 1) == 0)) {
                plVar15 = (longlong *)FUN_1400a20b8();
                local_60 = 0;
                local_58 = 0;
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                          ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                           &local_70,false,0);
                FUN_140004e60(&local_70,"audio/cant_place_tile.wav");
                local_d0 = local_d0 & 0xffffff00;
                local_d8 = 1;
                (**(code **)(*plVar15 + 0x18))(plVar15,&local_70,0,0);
                local_60 = 0;
                local_58 = 0;
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                          ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                           &local_70,false,0);
                FUN_140004e60(&local_70,"(Not allowed to use consumables here!)",0x26);
                lVar13 = FUN_1400a6e70();
                local_c8 = 0;
                local_d0 = 2;
                local_d8 = 1;
                FUN_1402a3dc8(lVar13 + 0x188,lVar12,&local_70,0);
                std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                          ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                           &local_70);
                *(undefined1 *)(param_1 + 0xe8) = 0;
                goto LAB_1401bc1c3;
              }
            }
          }
        }
      }
      else {
        DAT_14040b3d0 = DAT_14040b3d0 + 18961.4;
        if (cVar7 == '\0') {
          uVar11 = FUN_1400a6e70();
          cVar7 = FUN_1401ab618(uVar11);
          if (((cVar7 == '\0') && (piVar19[1] != 0x14)) &&
             ((piVar19[1] != 0x6b && (piVar19[1] != 8)))) {
            plVar15 = (longlong *)FUN_1400a20b8();
            local_60 = 0;
            local_58 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)&local_70,
                       false,0);
            FUN_140004e60(&local_70,"audio/cant_place_tile.wav",0x19);
            local_d0 = local_d0 & 0xffffff00;
            local_d8 = 1;
            (**(code **)(*plVar15 + 0x18))(plVar15,&local_70,0,0);
            DAT_14040b3cc = DAT_14040b3cc + 1;
          }
          else {
            DAT_14040b3cc = DAT_14040b3cc - ((int)DAT_14040b3c8 + (int)DAT_14040b3d0);
            uVar11 = FUN_1400a6e70();
            cVar7 = FUN_1401ab618(uVar11);
            if ((cVar7 == '\0') ||
               ((cVar7 = FUN_14028f024(lVar12), cVar7 == '\0' &&
                (sVar9 = FUN_140292ca0(lVar12), sVar9 != 0x262)))) {
              uVar2 = piVar19[1];
              if (((uVar2 < 0x26) && ((0x2000100100U >> ((longlong)(int)uVar2 & 0x3fU) & 1) != 0))
                 || ((uVar2 == 0x6b || (uVar2 == 0x81)))) {
                cVar7 = FUN_1401bc6c8(param_1);
                if (cVar7 == '\0') {
                  DAT_14040b3d0 = DAT_14040b3d0 + 215893.0;
                  bVar4 = false;
                  if (DAT_14040b3d0 < 6.04074) {
                    DAT_14040b3cc = DAT_14040b3cc - DAT_14040b3c8;
                  }
                }
                if (piVar19[1] == 8) {
                  lVar13 = FUN_1400a6e70();
                  cVar7 = FUN_14029a7e4(*(undefined8 *)(lVar13 + 0x128));
                  if (cVar7 != '\0') {
                    uVar11 = FUN_1400a6e70();
                    lVar13 = FUN_1401a9618(uVar11);
                    if (((*(char *)(lVar13 + 0x221) == '\0') && (*(char *)(lVar13 + 0x222) == '\0'))
                       || ((*(byte *)(lVar13 + 0x230) & 1) == 0)) {
                      DAT_14040b3cc = DAT_14040b3cc + 1;
                      plVar15 = (longlong *)FUN_1400a20b8();
                      local_60 = 0;
                      local_58 = 0;
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 &local_70,false,0);
                      FUN_140004e60(&local_70,"audio/cant_place_tile.wav");
                      local_d0 = local_d0 & 0xffffff00;
                      local_d8 = 1;
                      (**(code **)(*plVar15 + 0x18))(plVar15,&local_70,0,0);
                      local_60 = 0;
                      local_58 = 0;
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 &local_70,false,0);
                      FUN_140004e60(&local_70,"(Not allowed to use consumables here!)",0x26);
                      lVar13 = FUN_1400a6e70();
                      local_c8 = 0;
                      local_d0 = 2;
                      local_d8 = 1;
                      FUN_1402a3dc8(lVar13 + 0x188,lVar12,&local_70,0);
                      std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                      ~basic_string<char,std::char_traits<char>,std::allocator<char>_>
                                ((basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                                 &local_70);
                      goto LAB_1401bc1c3;
                    }
                  }
                }
              }
              goto LAB_1401bc1c6;
            }
            cVar7 = FUN_1401bc688(param_1);
            if (cVar7 != '\0') goto LAB_1401bc1a6;
          }
        }
        else {
          if (DAT_14040b3d0 < 113.439) {
            DAT_14040b3cc = DAT_14040b3cc - DAT_14040b3c8;
          }
          if (*(ushort *)(lVar12 + 6) != uVar18) {
            DAT_14040b3d0 = DAT_14040b3d0 + 9.0;
            cVar7 = FUN_1401bc688(param_1);
            if (cVar7 != '\0') {
              uVar11 = FUN_1400a6e70();
              uVar11 = FUN_1401a9618(uVar11);
              FUN_140244d94(uVar11,lVar12,uVar18);
              DAT_14040b3d0 = DAT_14040b3d0 + 6.0;
              goto LAB_1401bc1c6;
            }
          }
        }
LAB_1401bc1c3:
        bVar4 = false;
      }
    }
  }
LAB_1401bc1c6:
  bVar5 = false;
  bVar6 = bVar4;
  if ((piVar19[1] == 0x38) && (cVar7 = FUN_14028f124(lVar12), cVar7 != '\0')) {
    DAT_14040b3cc = DAT_14040b3cc - ((int)DAT_14040b3c8 + (int)DAT_14040b3d0);
    cVar7 = FUN_1401bc688(param_1);
    bVar6 = bVar5;
    if (cVar7 != '\0') {
      uVar11 = FUN_1400a6e70();
      uVar11 = FUN_1401a9618(uVar11);
      FUN_140244d94(uVar11,lVar12,uVar18);
      bVar6 = bVar4;
    }
  }
  lVar13 = FUN_1400a6e70();
  iVar17 = FUN_14028a970(lVar13 + 0x1b0,5);
  lVar13 = FUN_1400a6e70();
  iVar10 = FUN_14028a970(lVar13 + 0x1b0,6);
  if (((iVar17 == 0xe84) || (iVar17 == 0x17c6)) && ((iVar10 != 0xe82 && (uVar18 == 0x12)))) {
    bVar5 = true;
  }
  if ((((iVar17 == 0x6d4) || (iVar17 == 0xcca)) && (cVar7 = FUN_14027c6f4(iVar10), cVar7 == '\0'))
     && (uVar18 == 0x12)) {
    bVar4 = true;
  }
  else {
    bVar4 = false;
  }
  if ((bVar5) || (bVar4)) {
    bVar6 = false;
  }
  if (!bVar6) goto LAB_1401bc3c8;
  uVar2 = piVar19[1];
  if (((uVar2 < 0x26) && ((0x2000100100U >> ((longlong)(int)uVar2 & 0x3fU) & 1) != 0)) ||
     ((uVar2 == 0x6b || (uVar2 == 0x81)))) {
    *(undefined1 *)(param_1 + 0xe8) = 0;
    DAT_14040b3cc = DAT_14040b3cc + 1;
  }
  if (local_a0 == 0) {
    if ((*(short *)(lVar12 + 6) == 0) && (*(short *)(lVar12 + 4) == 0)) {
      lVar13 = FUN_1400a6e70();
      iVar17 = FUN_14028a970(lVar13 + 0x1b0,5);
      if (iVar17 != 0xe84) {
        local_70 = *local_98;
        fStack_6c = local_98[1];
        uVar11 = FUN_1401b4b64();
        lVar13 = FUN_140256764(uVar11,&local_70);
        if (lVar13 == 0) goto LAB_1401bc3c8;
        goto LAB_1401bc3b4;
      }
    }
    uVar11 = FUN_1400a6e70();
    lVar13 = FUN_1401a9618(uVar11);
    if (*(float *)(lVar13 + 0x1c18) - *(float *)(lVar13 + 0x1c24) * 0.5 != 0.0) {
      DAT_14040b3cc = DAT_14040b3cc + 1;
      goto LAB_1401bc3c8;
    }
    DAT_14040b3cc = DAT_14040b3cc + 0x20;
    uVar11 = FUN_1400a6e70();
    FUN_1401aa7cc(uVar11);
  }
LAB_1401bc3b4:
  uVar11 = FUN_1400a6e70();
  FUN_1401a9668(uVar11,lVar12,uVar18);
LAB_1401bc3c8:
  FUN_1401bc8d0(&local_50);
  return;
}
