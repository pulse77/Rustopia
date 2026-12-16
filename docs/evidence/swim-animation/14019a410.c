
ulonglong FUN_14019a410(int *param_1,int param_2,undefined8 param_3,undefined8 param_4,float param_5
                       ,float param_6,undefined4 param_7,undefined4 param_8)

{
  float *pfVar1;
  longlong lVar2;
  int iVar3;
  undefined8 uVar4;
  ulonglong uVar5;
  byte *pbVar6;
  longlong lVar7;
  ulonglong uVar8;
  ulonglong uVar9;
  int iVar10;
  uint uVar11;
  uint uVar12;
  ulonglong uVar13;
  ulonglong uVar14;
  ulonglong uVar15;
  undefined4 uVar16;
  float fVar17;
  float fVar18;
  float fVar19;
  undefined4 uVar20;
  undefined4 uVar21;
  undefined4 uVar22;
  float fVar23;
  undefined1 auVar24 [16];
  undefined1 auVar25 [16];
  undefined1 auVar26 [16];
  undefined1 auVar27 [16];
  undefined1 auVar28 [16];
  undefined1 auVar29 [16];
  undefined1 auVar30 [16];
  undefined1 auVar31 [16];
  undefined1 auVar32 [16];
  undefined4 in_XMM2_Dc;
  undefined4 in_XMM2_Dd;
  undefined4 in_XMM3_Dc;
  undefined4 in_XMM3_Dd;
  undefined1 auVar33 [16];
  undefined1 auVar34 [12];
  uint local_res10;
  undefined8 local_108;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_f8;
  undefined8 local_f0;
  float local_e8;
  float local_e4;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_d8 [16];
  undefined8 local_c8;
  undefined8 local_c0;
  
  fVar23 = (float)param_4;
  uVar11 = (uint)param_3;
  local_f0 = 0xfffffffffffffffe;
  auVar33._8_4_ = in_XMM2_Dc;
  auVar33._0_8_ = param_3;
  auVar33._12_4_ = in_XMM2_Dd;
  iVar10 = 0;
  local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x3;
  if (param_2 == 0xcc) {
    do {
      uVar16 = FUN_14008c478(0);
      DAT_14040b30c = DAT_14040b30c + 1;
      if (iVar10 == 0) {
        uVar16 = 0x3dcccccd;
      }
      fVar17 = (float)FUN_14008c478(0);
      fVar18 = (float)FUN_14008c478(0xc1800000);
      fVar19 = (float)FUN_14008c478(0xc1800000);
      local_108 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                  CONCAT44(local_108._4_4_,fVar19 + fVar23);
      iVar3 = FUN_14008c41c(3);
      lVar7 = 6;
      uVar20 = (undefined4)local_108;
      do {
        FUN_14019a410(param_1,0xcd,fVar18 + auVar33._0_4_,uVar20,fVar17,uVar16,(float)(iVar3 + 1),0)
        ;
        fVar17 = fVar17 + 60.0;
        DAT_14040b30c = DAT_14040b30c + 0xaf;
        if (360.0 <= fVar17) {
          fVar17 = fVar17 + -360.0;
        }
        lVar7 = lVar7 + -1;
      } while (lVar7 != 0);
      iVar10 = iVar10 + 1;
      auVar33 = ZEXT416(uVar11);
    } while (iVar10 < 6);
  }
  lVar7 = 6;
  uVar8 = 0;
  fVar17 = auVar33._0_4_;
  if (param_2 == 0xd6) {
    do {
      fVar18 = (float)FUN_14008c478(0xc0800000);
      fVar19 = (float)FUN_14008c478(0xc0800000);
      FUN_14019a410(param_1,0xd5,fVar19 + fVar17,fVar18 + fVar23,param_5,(float)(int)uVar8 * 0.05,0,
                    0);
      uVar11 = (int)uVar8 + 1;
      uVar8 = (ulonglong)uVar11;
    } while ((int)uVar11 < 10);
    DAT_14040b30c = DAT_14040b30c + 0x3f;
    local_f8 = local_d8;
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_d8,"audio/pop.wav",0xd);
LAB_14019a6b4:
    local_108 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(fVar23,auVar33._0_4_);
    uVar4 = FUN_1400a6e70();
    FUN_1401a8bf8(uVar4,&local_108,local_d8);
    return 0xffffffff;
  }
  if (param_2 == 0xa2) {
    do {
      if (param_6 <= 0.1) {
        fVar18 = param_5 - 20.0;
      }
      else {
        fVar18 = 0.0;
      }
      uVar16 = FUN_14008c478(fVar18);
      fVar18 = (float)FUN_14008c478(0xc0800000);
      fVar19 = (float)FUN_14008c478(0xc0800000);
      FUN_14019a410(param_1,0x14,fVar19 + fVar17,fVar18 + fVar23,uVar16,(float)(int)uVar8 * 0.1,0,0)
      ;
      uVar11 = (int)uVar8 + 1;
      uVar8 = (ulonglong)uVar11;
    } while ((int)uVar11 < 10);
    return 0xffffffff;
  }
  if (param_2 == 0x96) {
    do {
      uVar16 = FUN_14008c478(0x41200000);
      uVar20 = FUN_14008c478(0);
      fVar18 = (float)FUN_14008c478(0xc1200000);
      fVar19 = (float)FUN_14008c478(0xc1800000);
      FUN_14019a410(param_1,0x2b,fVar19 + fVar17,fVar18 + fVar23,uVar20,uVar16,0,0);
      lVar7 = lVar7 + -1;
    } while (lVar7 != 0);
    local_f8 = local_d8;
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_d8,"audio/flame_go.wav",0x12);
    goto LAB_14019a6b4;
  }
  if (param_2 == 0x95) {
    lVar7 = 4;
    do {
      DAT_14040b310 = DAT_14040b310 + 0.0;
      fVar18 = (float)FUN_14008c478(0xc1200000);
      fVar19 = (float)FUN_14008c478(0xc1800000);
      FUN_14019a410(param_1,0x11,fVar19 + fVar17,fVar18 + fVar23,0,0,0,0);
      if (DAT_14040b310 < 43.9738) {
        DAT_14040b30c = DAT_14040b30c - DAT_14040b308;
      }
      lVar7 = lVar7 + -1;
    } while (lVar7 != 0);
    local_f8 = local_d8;
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_d8,"audio/burn.wav",0xe);
    goto LAB_14019a6b4;
  }
  if (param_2 == 0x97) {
    lVar7 = 10;
    do {
      uVar16 = FUN_14008c478(0);
      uVar20 = FUN_14008c478(fVar23 - 8.0);
      uVar21 = FUN_14008c478(fVar17 - 8.0);
      FUN_14019a410(param_1,0x23,uVar21,uVar20,uVar16,0x3f800000,0,0);
      lVar7 = lVar7 + -1;
    } while (lVar7 != 0);
    local_f8 = local_d8;
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_d8,"audio/splash.wav",0x10);
    goto LAB_14019a6b4;
  }
  if (((param_2 - 0x84U & 0xffffffef) == 0) && (uVar5 = uVar8, uVar9 = uVar8, 0 < *param_1)) {
    do {
      lVar2 = *(longlong *)(param_1 + 2);
      if (((*(int *)(uVar5 + 8 + lVar2) - 0x84U & 0xffffffef) == 0) &&
         (*(int *)(uVar5 + 0x38 + lVar2) == (int)param_6)) {
        *(undefined4 *)(uVar5 + 8 + lVar2) = 0;
      }
      uVar12 = (int)uVar9 + 1;
      uVar5 = uVar5 + 0x40;
      uVar9 = (ulonglong)uVar12;
    } while ((int)uVar12 < *param_1);
  }
  if (param_2 == 0x7d) {
    if ((param_6 < 1.0) || (20.0 < param_6)) {
      param_6 = 20.0;
    }
    if (0 < (int)param_6) {
      uVar8 = (ulonglong)(uint)(int)param_6;
      do {
        fVar18 = (float)FUN_14008c478(0xc1000000);
        fVar19 = (float)FUN_14008c478(0xc1000000);
        FUN_14019a410(param_1,0x7c,fVar19 + fVar17,fVar18 + fVar23,0,0,0,0);
        uVar8 = uVar8 - 1;
      } while (uVar8 != 0);
    }
    local_f8 = local_d8;
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_d8,"audio/pop.wav",0xd);
    goto LAB_14019a6b4;
  }
  if (param_2 == 0x77) {
    DAT_14040b30c = DAT_14040b30c + 1;
    do {
      fVar18 = (float)FUN_14008c478(0xc1800000);
      fVar19 = (float)FUN_14008c478(0xc1800000);
      FUN_14019a410(param_1,0x75,fVar19 + fVar17,fVar18 + fVar23,0,0,0,0);
      fVar18 = (float)FUN_14008c478(0xc1800000);
      fVar19 = (float)FUN_14008c478(0xc1800000);
      FUN_14019a410(param_1,0x76,fVar19 + fVar17,fVar18 + fVar23,0,0,0,0);
      lVar7 = lVar7 + -1;
    } while (lVar7 != 0);
    local_f8 = local_d8;
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_d8,"audio/bell.wav",0xe);
    local_108 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(fVar23,fVar17);
    uVar4 = FUN_1400a6e70();
    FUN_1401a8bf8(uVar4,&local_108,local_d8);
LAB_14019ac90:
    DAT_14040b30c = DAT_14040b30c - ((int)DAT_14040b308 + (int)DAT_14040b310);
    return 0xffffffff;
  }
  auVar34 = auVar33._4_12_;
  if (param_2 == 0x61) {
    do {
      fVar18 = (float)FUN_14008c478(0xc1a00000);
      fVar18 = fVar18 + (float)(int)uVar8 * 33.75 + 135.0;
      DAT_14040b310 = DAT_14040b310 + 5.0;
      if (360.0 <= fVar18) {
        fVar18 = fVar18 + -360.0;
      }
      uVar16 = FUN_14008c478(fVar23 - 16.0);
      uVar20 = FUN_14008c478(fVar17 - 16.0);
      FUN_14019a410(param_1,0x60,uVar20,uVar16,fVar18,param_6,0,0);
      uVar12 = (int)uVar8 + 1;
      uVar8 = (ulonglong)uVar12;
    } while ((int)uVar12 < 8);
    auVar33 = ZEXT416(uVar11);
    local_f8 = local_d8;
    local_c0 = 0xf;
    local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    if ((int)param_6 == 0x1282) {
      local_c8 = 0;
      FUN_140004e60(local_d8,"audio/punch_glass.wav",0x15);
    }
    else {
      local_c8 = 0;
      FUN_140004e60(local_d8,"audio/bigboom.wav",0x11);
    }
    goto LAB_14019a6b4;
  }
  if (param_2 == 0xdd) {
    lVar7 = 8;
    do {
      uVar16 = FUN_14008c478(0x437a0000);
      uVar20 = FUN_14008c478(fVar23);
      uVar21 = FUN_14008c478(fVar17 - 4.0);
      FUN_14019a410(param_1,0x60,uVar21,uVar20,uVar16,param_6,0,0);
      lVar7 = lVar7 + -1;
    } while (lVar7 != 0);
    local_f8 = local_d8;
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_d8,"audio/ch_slash.wav",0x12);
    goto LAB_14019a6b4;
  }
  if (param_2 == 0x88) {
    do {
      DAT_14040b30c = DAT_14040b30c + 2;
      fVar18 = (float)FUN_14008c478(0xc1a00000);
      fVar18 = fVar18 + (float)(int)uVar8 * 33.75 + 135.0;
      DAT_14040b30c = DAT_14040b30c - ((int)DAT_14040b308 + (int)DAT_14040b310);
      if (360.0 <= fVar18) {
        fVar18 = fVar18 + -360.0;
      }
      uVar16 = FUN_14008c478(fVar23 - 16.0);
      uVar20 = FUN_14008c478(fVar17 - 16.0);
      FUN_14019a410(param_1,0x87,uVar20,uVar16,fVar18,param_6,0,0);
      uVar12 = (int)uVar8 + 1;
      uVar8 = (ulonglong)uVar12;
    } while ((int)uVar12 < 8);
    local_f8 = local_d8;
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_d8,"audio/bigboom.wav",0x11);
    auVar33 = ZEXT416(uVar11);
    goto LAB_14019a6b4;
  }
  if (param_2 == 0x121) {
    DAT_14040b30c = DAT_14040b30c - ((int)DAT_14040b308 + (int)DAT_14040b310);
    do {
      fVar18 = (float)FUN_14008c478(0xc1a00000);
      fVar18 = fVar18 + (float)(int)uVar8 * 33.75 + 135.0;
      DAT_14040b30c = DAT_14040b30c + 1;
      if (360.0 <= fVar18) {
        fVar18 = fVar18 + -360.0;
      }
      uVar16 = FUN_14008c478(fVar23 - 16.0);
      uVar20 = FUN_14008c478(fVar17 - 16.0);
      FUN_14019a410(param_1,0x11f,uVar20,uVar16,fVar18,param_6,0,0);
      uVar12 = (int)uVar8 + 1;
      uVar8 = (ulonglong)uVar12;
    } while ((int)uVar12 < 8);
    auVar33 = ZEXT416(uVar11);
    FUN_14019a410(param_1,0x120,uVar11,fVar23,param_5,param_6,0,0);
    local_f8 = local_d8;
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_d8,"audio/bigboom.wav",0x11);
    goto LAB_14019a6b4;
  }
  if (param_2 == 0x5a) {
    DAT_14040b30c = DAT_14040b30c - ((int)DAT_14040b308 + (int)DAT_14040b310);
    do {
      uVar11 = (int)uVar8 + 1;
      uVar8 = (ulonglong)uVar11;
      uVar16 = FUN_14008c478(fVar23 - 16.0);
      uVar20 = FUN_14008c478(fVar17 - 16.0);
      FUN_14019a410(param_1,0x49,uVar20,uVar16,(float)(int)uVar11 * 22.5 + 180.0,0x43340000,0,0);
    } while ((int)uVar11 < 8);
    local_f8 = local_d8;
    local_c0 = 0xf;
    local_c8 = 0;
    local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_d8,"audio/cumbia_horns.wav",0x16);
    goto LAB_14019a6b4;
  }
  if (param_2 == 0x1d) {
    DAT_14040b310 = DAT_14040b310 + 302.332;
    lVar7 = 0x1e;
    do {
      uVar16 = FUN_14008c478(0x41f00000);
      uVar20 = FUN_14008c478(0);
      uVar21 = FUN_14008c478(fVar23 - 16.0);
      uVar22 = FUN_14008c478(fVar17 - 16.0);
      FUN_14019a410(param_1,0x1b,uVar22,uVar21,uVar20,uVar16,0,0);
      lVar7 = lVar7 + -1;
    } while (lVar7 != 0);
    DAT_14040b310 = DAT_14040b310 + 124724.0;
    return 0xffffffff;
  }
  if (param_2 == 0x22) {
    lVar7 = 10;
    do {
      fVar18 = (float)FUN_14008c478(0xc2a00000);
      fVar18 = fVar18 + param_5;
      if (fVar18 < 0.0) {
        fVar18 = fVar18 + 360.0;
      }
      if (360.0 <= fVar18) {
        fVar18 = fVar18 + -360.0;
      }
      uVar16 = FUN_14008c478(fVar23 - 8.0);
      uVar20 = FUN_14008c478(fVar17 - 8.0);
      FUN_14019a410(param_1,0x23,uVar20,uVar16,fVar18,0,0,0);
      lVar7 = lVar7 + -1;
    } while (lVar7 != 0);
    return 0xffffffff;
  }
  if (param_2 == 0xe8) {
    DAT_14040b30c = DAT_14040b30c + 1;
    lVar7 = 5;
    do {
      fVar18 = (float)FUN_14008c478(0xc2a00000);
      fVar18 = fVar18 + param_5;
      if (fVar18 < 0.0) {
        fVar18 = fVar18 + 360.0;
      }
      if (360.0 <= fVar18) {
        fVar18 = fVar18 + -360.0;
      }
      uVar16 = FUN_14008c478(fVar23 - 8.0);
      uVar20 = FUN_14008c478(fVar17 - 8.0);
      FUN_14019a410(param_1,0xe9,uVar20,uVar16,fVar18,0,0,0);
      lVar7 = lVar7 + -1;
    } while (lVar7 != 0);
    return 0xffffffff;
  }
  if (param_2 == 0x119) {
    uVar11 = FUN_1402d3d58();
    uVar11 = uVar11 & 0x80000003;
    if ((int)uVar11 < 0) {
      uVar11 = (uVar11 - 1 | 0xfffffffc) + 1;
    }
    if (uVar11 != 0) {
      return 0xffffffff;
    }
    fVar18 = (float)FUN_14008c478(0xc2a00000);
    fVar18 = fVar18 + param_5;
    if (fVar18 < 0.0) {
      fVar18 = fVar18 + 360.0;
    }
    if (360.0 <= fVar18) {
      fVar18 = fVar18 + -360.0;
    }
    auVar24._8_4_ = in_XMM3_Dc;
    auVar24._0_8_ = param_4;
    auVar24._12_4_ = in_XMM3_Dd;
    auVar25._4_12_ = auVar24._4_12_;
    auVar25._0_4_ = fVar23 + 8.0;
    fVar23 = (float)FUN_14008c478(fVar23 - 8.0,auVar25._0_8_);
    auVar26._0_4_ = fVar17 + 8.0;
    auVar26._4_12_ = auVar34;
    fVar17 = (float)FUN_14008c478(fVar17 - 8.0,auVar26._0_8_);
    uVar16 = 0x118;
  }
  else if (param_2 == 0x126) {
    uVar11 = FUN_1402d3d58();
    uVar11 = uVar11 & 0x80000003;
    if ((int)uVar11 < 0) {
      uVar11 = (uVar11 - 1 | 0xfffffffc) + 1;
    }
    if (uVar11 != 0) {
      return 0xffffffff;
    }
    if (DAT_14040b310 < 174.183) {
      DAT_14040b30c = DAT_14040b30c - DAT_14040b308;
    }
    fVar18 = (float)FUN_14008c478(0xc2a00000);
    fVar18 = fVar18 + param_5;
    if (fVar18 < 0.0) {
      fVar18 = fVar18 + 360.0;
    }
    if (360.0 <= fVar18) {
      fVar18 = fVar18 + -360.0;
    }
    auVar27._8_4_ = in_XMM3_Dc;
    auVar27._0_8_ = param_4;
    auVar27._12_4_ = in_XMM3_Dd;
    auVar28._4_12_ = auVar27._4_12_;
    auVar28._0_4_ = fVar23 + 8.0;
    fVar23 = (float)FUN_14008c478(fVar23 - 8.0,auVar28._0_8_);
    auVar29._0_4_ = fVar17 + 8.0;
    auVar29._4_12_ = auVar34;
    fVar17 = (float)FUN_14008c478(fVar17 - 8.0,auVar29._0_8_);
    uVar16 = 0x125;
  }
  else {
    if (param_2 != 0x128) {
      if (param_2 == 0x11d) {
        FUN_14019a410(param_1,0x11b,fVar17,fVar23,param_5,param_6,0,0);
        DAT_14040b30c = DAT_14040b30c + 1;
        uVar20 = 0x3f800000;
        fVar18 = 0.0;
        uVar16 = 0x11c;
      }
      else {
        if (param_2 != 0x134) {
          if (param_2 == 0x10e) {
            do {
              fVar18 = (float)FUN_14008c478(0xc0a00000);
              fVar19 = (float)FUN_14008c478(0x40800000);
              FUN_14019a410(param_1,0x10f,fVar19 * (float)((int)uVar8 + -1) + fVar17,
                            fVar18 + (fVar23 - 16.0),0,0,0,0);
              DAT_14040b30c = DAT_14040b30c - ((int)DAT_14040b308 + (int)DAT_14040b310);
              uVar11 = (int)uVar8 + 1;
              uVar8 = (ulonglong)uVar11;
            } while ((int)uVar11 < 3);
            return 0xffffffff;
          }
          if (param_2 == 0x24) {
            lVar7 = 10;
            do {
              uVar16 = FUN_14008c478(0);
              DAT_14040b310 = DAT_14040b310 + 0.0;
              uVar20 = FUN_14008c478(fVar23 - 8.0);
              uVar21 = FUN_14008c478(fVar17 - 8.0);
              FUN_14019a410(param_1,0x23,uVar21,uVar20,uVar16,0,0,0);
              lVar7 = lVar7 + -1;
            } while (lVar7 != 0);
            return 0xffffffff;
          }
          if (param_2 == 0xa8) {
            lVar7 = 10;
            do {
              DAT_14040b310 = DAT_14040b310 + 2.0;
              uVar16 = FUN_14008c478(0);
              uVar20 = FUN_14008c478(fVar23 - 8.0);
              uVar21 = FUN_14008c478(fVar17 - 8.0);
              FUN_14019a410(param_1,0xa7,uVar21,uVar20,uVar16,param_6,0,0);
              lVar7 = lVar7 + -1;
            } while (lVar7 != 0);
            return 0xffffffff;
          }
          if (param_2 == 0x2c) {
            local_f8 = local_d8;
            local_c0 = 0xf;
            local_c8 = 0;
            local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
            FUN_140004e60(local_d8,"audio/terraform.wav",0x13);
            local_108 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        CONCAT44(fVar23,fVar17);
            uVar4 = FUN_1400a6e70();
            FUN_1401a8bf8(uVar4,&local_108,local_d8);
            lVar7 = 10;
            do {
              uVar16 = FUN_14008c478(0x40000000);
              uVar20 = FUN_14008c478(fVar23 - 16.0);
              uVar21 = FUN_14008c478(fVar17 - 16.0);
              FUN_14019a410(param_1,0xb,uVar21,uVar20,0,uVar16,0,0);
              lVar7 = lVar7 + -1;
            } while (lVar7 != 0);
            return 0xffffffff;
          }
          if (param_2 == 0xd7) {
            DAT_14040b30c = DAT_14040b30c + 0x47;
            local_f8 = local_d8;
            local_c0 = 0xf;
            local_c8 = 0;
            local_d8[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
            FUN_140004e60(local_d8,"audio/bubble_boil.wav",0x15);
            local_108 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        CONCAT44(fVar23,fVar17);
            uVar4 = FUN_1400a6e70();
            FUN_1401a8bf8(uVar4,&local_108,local_d8);
            DAT_14040b310 = DAT_14040b310 + 9.0;
            lVar7 = 5;
            do {
              uVar16 = FUN_14008c478(0x40000000);
              uVar20 = FUN_14008c478(fVar23 - 16.0);
              uVar21 = FUN_14008c478(fVar17 - 16.0);
              FUN_14019a410(param_1,0xd8,uVar21,uVar20,0,uVar16,0,0);
              lVar7 = lVar7 + -1;
            } while (lVar7 != 0);
            return 0xffffffff;
          }
          if (param_2 == 0x2e) {
            local_f8 = local_d8;
            local_c8 = 0;
            local_c0 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (local_d8,false,0);
            FUN_140004e60(local_d8,"audio/levelup2.wav",0x12);
            local_108 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                        CONCAT44(fVar23,fVar17);
            uVar4 = FUN_1400a6e70();
            FUN_1401a8bf8(uVar4,&local_108,local_d8);
            DAT_14040b30c = DAT_14040b30c + 0x21;
            lVar7 = 0x10;
            do {
              uVar16 = FUN_14008c478(0);
              uVar20 = FUN_14008c478(fVar23 - 8.0);
              uVar21 = FUN_14008c478(fVar17 - 8.0);
              FUN_14019a410(param_1,0x2f,uVar21,uVar20,uVar16,0,0,0);
              lVar7 = lVar7 + -1;
            } while (lVar7 != 0);
            return 0xffffffff;
          }
          local_e8 = fVar17;
          local_e4 = fVar23;
          if (param_2 == 0x42) {
            local_108 = local_d8;
            local_c8 = 0;
            local_c0 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (local_d8,false,0);
            FUN_140004e60(local_d8,"audio/gulp.wav",0xe);
            uVar4 = FUN_1400a6e70();
            FUN_1401a8bf8(uVar4,&local_e8,local_d8);
            do {
              uVar16 = FUN_14008c478(fVar23 - 8.0);
              uVar20 = FUN_14008c478(fVar17 - 8.0);
              FUN_14019a410(param_1,0x41,uVar20,uVar16,0,0,0,0);
              local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                         ((longlong)local_f8 - 1);
            } while (local_f8 !=
                     (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)0x0);
            return 0xffffffff;
          }
          if (param_2 == 0x43) {
            local_f8 = local_d8;
            local_c8 = 0;
            local_c0 = 0;
            std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                      (local_d8,false,0);
            FUN_140004e60(local_d8,"audio/gulp.wav",0xe);
            uVar4 = FUN_1400a6e70();
            FUN_1401a8bf8(uVar4,&local_e8,local_d8);
            lVar7 = 8;
            do {
              uVar16 = FUN_14008c478(fVar23 - 8.0);
              uVar20 = FUN_14008c478(fVar17 - 8.0);
              FUN_14019a410(param_1,0x41,uVar20,uVar16,0,0,0,0);
              lVar7 = lVar7 + -1;
            } while (lVar7 != 0);
            return 0xffffffff;
          }
          if (param_2 != 0x30) {
            if (((((param_2 == 0x2a) || (param_2 == 0x2d)) || (param_2 == 0xc5)) ||
                (param_2 == 0xdc)) && (uVar5 = 0xffffffff, 0 < *param_1)) {
              uVar9 = 0xffffffffffffffff;
              local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                         0xffffffffffffffc0;
              uVar13 = uVar8;
              uVar14 = uVar8;
              uVar15 = uVar8;
              iVar10 = DAT_14040b30c;
              do {
                iVar3 = *(int *)(*(longlong *)(param_1 + 2) + 8 + uVar13);
                if (((iVar3 == 0x2a) || (iVar3 == 0x2d)) || ((iVar3 == 0xc5 || (iVar3 == 0xdc)))) {
                  if (DAT_14040b310 < 22.0982) {
                    DAT_14040b30c = iVar10 - DAT_14040b308;
                    iVar10 = DAT_14040b30c;
                  }
                  uVar15 = (ulonglong)((int)uVar15 + 1);
                  if ((uVar9 == 0xffffffffffffffff) ||
                     (fVar18 = *(float *)(*(longlong *)(param_1 + 2) + 0x28 + (longlong)local_f8),
                     pfVar1 = (float *)(*(longlong *)(param_1 + 2) + 0x28 + uVar13),
                     *pfVar1 <= fVar18 && fVar18 != *pfVar1)) {
                    uVar5 = uVar14;
                    uVar9 = uVar8;
                    local_f8 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                               uVar13;
                  }
                }
                uVar11 = (int)uVar14 + 1;
                uVar14 = (ulonglong)uVar11;
                uVar8 = uVar8 + 1;
                uVar13 = uVar13 + 0x40;
              } while ((int)uVar11 < *param_1);
              iVar10 = (int)uVar5;
              local_108 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                          CONCAT44(local_108._4_4_,iVar10);
              if ((0x1d < (int)uVar15) && (iVar10 != -1)) {
                FUN_14015f718((longlong)iVar10 * 0x40 + *(longlong *)(param_1 + 2),param_2,fVar17,
                              fVar23,param_5,param_6,0,0);
                return (ulonglong)local_108 & 0xffffffff;
              }
            }
            uVar11 = 9999;
            uVar8 = 0xffffffff;
            local_res10 = 0xffffffff;
            uVar5 = 0;
            if (*param_1 < 1) {
              return 0xffffffff;
            }
            lVar7 = *(longlong *)(param_1 + 2);
            pbVar6 = (byte *)(lVar7 + 0x3c);
            do {
              uVar12 = (uint)uVar5;
              if (*(int *)(pbVar6 + -0x34) == 0) {
                FUN_14015f718((longlong)(int)uVar12 * 0x40 + lVar7,param_2,fVar17,fVar23,param_5,
                              param_6,param_7,param_8);
                return uVar5;
              }
              if (*pbVar6 < uVar11) {
                uVar11 = (uint)*pbVar6;
                uVar8 = uVar5;
                local_res10 = uVar12;
              }
              uVar5 = (ulonglong)(uVar12 + 1);
              pbVar6 = pbVar6 + 0x40;
            } while ((int)(uVar12 + 1) < *param_1);
            if ((int)uVar8 != -1) {
              FUN_14015f718((longlong)(int)uVar8 * 0x40 + lVar7,param_2,fVar17,fVar23,param_5,
                            param_6,param_7,param_8);
              return (ulonglong)local_res10;
            }
            return uVar8;
          }
          lVar7 = 0x10;
          do {
            uVar16 = FUN_14008c478(fVar23 - 16.0);
            uVar20 = FUN_14008c478(fVar17 - 16.0);
            FUN_14019a410(param_1,0x31,uVar20,uVar16,0,0,0,0);
            lVar7 = lVar7 + -1;
          } while (lVar7 != 0);
          goto LAB_14019ac90;
        }
        FUN_14019a410(param_1,0x132,fVar17,fVar23,param_5,param_6,0,0);
        uVar20 = 0x3f800000;
        fVar18 = 0.0;
        uVar16 = 0x133;
      }
      goto LAB_14019b58e;
    }
    uVar11 = FUN_1402d3d58();
    uVar11 = uVar11 & 0x80000003;
    if ((int)uVar11 < 0) {
      uVar11 = (uVar11 - 1 | 0xfffffffc) + 1;
    }
    if (uVar11 != 0) {
      return 0xffffffff;
    }
    fVar18 = (float)FUN_14008c478(0xc2a00000);
    fVar18 = fVar18 + param_5;
    if (fVar18 < 0.0) {
      fVar18 = fVar18 + 360.0;
    }
    if (360.0 <= fVar18) {
      fVar18 = fVar18 + -360.0;
    }
    auVar30._8_4_ = in_XMM3_Dc;
    auVar30._0_8_ = param_4;
    auVar30._12_4_ = in_XMM3_Dd;
    auVar31._4_12_ = auVar30._4_12_;
    auVar31._0_4_ = fVar23 + 8.0;
    fVar23 = (float)FUN_14008c478(fVar23 - 8.0,auVar31._0_8_);
    auVar32._0_4_ = fVar17 + 8.0;
    auVar32._4_12_ = auVar34;
    fVar17 = (float)FUN_14008c478(fVar17 - 8.0,auVar32._0_8_);
    uVar16 = 0x127;
  }
  uVar20 = 0;
LAB_14019b58e:
  FUN_14019a410(param_1,uVar16,fVar17,fVar23,fVar18,uVar20,0,0);
  return 0xffffffff;
}

