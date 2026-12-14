
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14015f718(longlong param_1,int param_2,float param_3,float param_4,float param_5,
                  float param_6,float param_7,int param_8)

{
  int iVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  undefined8 uVar5;
  longlong lVar6;
  undefined8 uVar7;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *this;
  undefined4 uVar8;
  float fVar9;
  float fVar10;
  uint uVar11;
  undefined1 auVar12 [16];
  undefined1 auVar13 [16];
  float fVar14;
  undefined1 auStack_148 [32];
  float local_128;
  float local_124;
  undefined8 local_118;
  undefined8 local_108;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_100 [16];
  undefined8 local_f0;
  undefined8 local_e8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_e0 [16];
  undefined8 local_d0;
  undefined8 local_c8;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_c0 [32];
  ulonglong local_a0;
  undefined8 extraout_XMM0_Qb;

  local_108 = 0xfffffffffffffffe;
  local_a0 = DAT_1403fff60 ^ (ulonglong)auStack_148;
  local_128 = param_6;
  if (DAT_14040b1bc < 102.027) {
    DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
  }
  local_c8 = 0xf;
  local_d0 = 0;
  local_e0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  *(undefined1 *)(param_1 + 0x3c) = 100;
  if (DAT_14040b1bc < 104.153) {
    DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
  }
  *(int *)(param_1 + 8) = param_2;
  *(float *)(param_1 + 0xc) = param_3;
  *(float *)(param_1 + 0x10) = param_4;
  *(float *)(param_1 + 0x1c) = param_5;
  *(float *)(param_1 + 0x20) = param_6;
  DAT_14040b1b8 = DAT_14040b1b8 + 1;
  *(undefined4 *)(param_1 + 0x34) = 0;
  *(int *)(param_1 + 0x38) = param_8;
  *(undefined8 *)(param_1 + 0x14) = 0;
  if (0x132 < param_2 - 1U) goto switchD_14015f849_caseD_97;
                    /* WARNING (jumptable): Sanity check requires truncation of jumptable */
                    /* WARNING: Could not find normalized switch variable to match jumptable */
  switch((&DAT_1401639fc)[(int)(param_2 - 1U)]) {
  case 0:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x34) = 0;
    goto LAB_14015f9e0;
  case 1:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x24) = 0x3dcccccd;
    break;
  case 2:
    *(undefined4 *)(param_1 + 0x1c) = 0;
    *(undefined4 *)(param_1 + 0x28) = 0x40f00000;
    *(undefined4 *)(param_1 + 0x20) = 0x3f400000;
    if (param_6 == 1.0) {
      *(undefined4 *)(param_1 + 0x28) = 0x40000000;
      *(undefined4 *)(param_1 + 0x20) = 0x3e4ccccd;
    }
    *(undefined4 *)(param_1 + 0x14) = 0;
    *(undefined4 *)(param_1 + 0x18) = 0xc1a00000;
    goto LAB_14015fd36;
  case 3:
    *(undefined4 *)(param_1 + 0x1c) = 0;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    if (DAT_14040b1bc < 1.23685) {
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
    }
    *(undefined4 *)(param_1 + 0x14) = 0;
    *(undefined4 *)(param_1 + 0x18) = 0x40400000;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x4e;
    goto LAB_14016374a;
  case 4:
    *(undefined4 *)(param_1 + 0x28) = 0x40400000;
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x2d;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x24) = uVar8;
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    if (param_5 == 0.0) {
      uVar8 = FUN_14008c478();
      *(undefined4 *)(param_1 + 0x14) = uVar8;
      DAT_14040b1b8 = DAT_14040b1b8 + 0x1c;
      goto LAB_1401601c9;
    }
    goto LAB_140162d2c;
  case 5:
    *(undefined4 *)(param_1 + 0x28) = 0x3e99999a;
    *(undefined4 *)(param_1 + 0x1c) = 0;
    *(undefined4 *)(param_1 + 0x24) = 0x3dcccccd;
    goto LAB_14016374a;
  case 6:
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x24) = uVar8;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * 60.0;
    fVar10 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar10 * 60.0;
    *(float *)(param_1 + 0xc) = (fVar9 * 60.0) / 6.0 + *(float *)(param_1 + 0xc);
    fVar9 = (fVar10 * 60.0) / 6.0 + *(float *)(param_1 + 0x10);
    goto LAB_140160204;
  case 7:
    *(undefined4 *)(param_1 + 0x28) = 0x40200000;
    *(undefined4 *)(param_1 + 0x1c) = 0;
    if (param_6 == 1.0) {
      *(undefined4 *)(param_1 + 0x20) = 0x3e4ccccd;
    }
    else {
      *(undefined4 *)(param_1 + 0x20) = 0x3d4ccccd;
    }
    *(float *)(param_1 + 0x24) = param_3;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x14) = uVar8;
    *(undefined4 *)(param_1 + 0x18) = 0;
    break;
  case 8:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    goto LAB_140161f26;
  case 9:
    *(undefined4 *)(param_1 + 0x28) = 0x3e4ccccd;
    *(float *)(param_1 + 0x20) = param_6 * 0.03125;
    DAT_14040b1bc = DAT_14040b1bc + 112294.0;
    goto LAB_14016228f;
  case 10:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x3e99999a;
    break;
  case 0xb:
    *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * param_6 * 4.0;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar9 * param_6 * 4.0;
    goto LAB_140162253;
  case 0xc:
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    *(float *)(param_1 + 0x2c) = param_3;
    *(float *)(param_1 + 0x30) = param_4;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined8 *)(param_1 + 0x14) = 0;
    *(float *)(param_1 + 0x24) = param_6;
    goto LAB_140160010;
  case 0xd:
    *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
    *(undefined4 *)(param_1 + 0x24) = 0x3ecccccd;
    *(undefined4 *)(param_1 + 0x18) = 0xc1f00000;
    fVar9 = (float)FUN_14008c478();
    fVar9 = fVar9 + 1.5;
    goto LAB_140161065;
  case 0xe:
    goto switchD_14015f849_caseD_e;
  case 0xf:
    *(undefined4 *)(param_1 + 0x28) = 0x3dcccccd;
    goto LAB_14016374a;
  case 0x10:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(int *)(param_1 + 0x34) = (int)param_6;
    if ((int)param_6 != 0) break;
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    goto LAB_1401601b3;
  case 0x11:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(float *)(param_1 + 0x24) = param_6;
    *(undefined8 *)(param_1 + 0x14) = 0;
    goto LAB_14016374a;
  case 0x12:
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    *(int *)(param_1 + 0x34) = (int)(param_6 * 1000.0);
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x20) = 0;
    *(undefined4 *)(param_1 + 0x24) = 0x3dcccccd;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * 20.0;
    fVar9 = (float)FUN_1402d0260();
    fVar9 = fVar9 * 20.0;
    goto LAB_14016017f;
  case 0x13:
    *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * param_6 * 4.0;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar9 * param_6 * 4.0;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    goto LAB_14015fb68;
  case 0x14:
    *(undefined4 *)(param_1 + 0x28) = 0x40400000;
    iVar4 = FUN_14008c41c(2);
    if (iVar4 == 1) {
      *(undefined4 *)(param_1 + 8) = 0x17;
    }
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
    goto LAB_140162d8a;
  case 0x15:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    fVar9 = (float)FUN_14008c478();
    fVar10 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar10 * fVar9;
    fVar10 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar10 * fVar9;
    iVar4 = FUN_14008c444(0,4);
    goto LAB_14015fcdf;
  case 0x16:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x14) = 0;
    *(undefined4 *)(param_1 + 0x18) = 0x42200000;
    goto LAB_14016374a;
  case 0x17:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x14) = 0;
    *(undefined4 *)(param_1 + 0x18) = 0x41a00000;
    goto LAB_14016374a;
  case 0x18:
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
    *(undefined4 *)(param_1 + 0x24) = 0x3f000000;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = param_6 * fVar9;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = param_6 * fVar9 - 150.0;
    goto LAB_1401621d4;
  case 0x19:
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    *(undefined4 *)(param_1 + 0x18) = 0x41200000;
    *(float *)(param_1 + 0x14) = param_3;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x20) = 0x42700000;
    goto LAB_14016228f;
  case 0x1a:
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * param_6 * 4.0;
    fVar10 = (float)FUN_1402d0260();
    fVar10 = fVar10 * param_6 * 4.0;
    *(undefined4 *)(param_1 + 0x34) = 0;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    goto LAB_14015f9db;
  case 0x1b:
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    *(undefined4 *)(param_1 + 0x18) = 0xc1200000;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x14) = uVar8;
LAB_140162253:
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    goto LAB_140160010;
  case 0x1c:
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
    fVar9 = (float)FUN_14008c478();
    goto LAB_1401621ab;
  case 0x1d:
    *(float *)(param_1 + 0x24) = param_6;
    DAT_14040b1bc = DAT_14040b1bc + 7.0;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    DAT_14040b1bc = DAT_14040b1bc + 6.0;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * 60.0;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x29;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar9 * 60.0;
    if (param_6 != 1.0) break;
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    *(float *)(param_1 + 0x14) = *(float *)(param_1 + 0x14) * 4.0;
    fVar9 = *(float *)(param_1 + 0x18) * 4.0;
    goto LAB_14016017f;
  case 0x1e:
    *(undefined4 *)(param_1 + 0x28) = 0x41200000;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = param_6 * fVar9;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = param_6 * fVar9;
    *(undefined4 *)(param_1 + 0x20) = 0x3e800000;
    *(int *)(param_1 + 0x34) = param_2 + -0x25;
    *(undefined4 *)(param_1 + 8) = 0x25;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    local_118 = local_100;
    local_e8 = 0xf;
    local_f0 = 0;
    local_100[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_100,"audio/launch.wav",0x10);
    goto LAB_14015fbf5;
  case 0x1f:
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    if (0.0 <= param_6) {
      DAT_14040b1bc = DAT_14040b1bc + 4.0;
      *(int *)(param_1 + 0x34) = (int)param_6;
      fVar9 = (float)FUN_14008c478();
      DAT_14040b1bc = DAT_14040b1bc + 211228.0;
    }
    else {
      DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
      *(int *)(param_1 + 0x34) = (int)-param_6;
      fVar9 = (float)FUN_14008c478();
    }
    fVar10 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar10 * fVar9;
    DAT_14040b1bc = DAT_14040b1bc + 156300.0;
    fVar10 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar10 * fVar9;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    if (DAT_14040b1bc < 158.684) {
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
    }
    break;
  case 0x20:
    *(undefined1 *)(param_1 + 0x3c) = 0;
    local_118 = local_100;
    local_e8 = 0xf;
    local_f0 = 0;
    local_100[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_100,"audio/splat.wav",0xf);
    local_128 = param_3;
    local_124 = param_4;
    uVar5 = FUN_1400a6e70();
    FUN_1401a8bf8(uVar5,&local_128,local_100);
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x28) = uVar8;
    if (param_2 == 0xc3) {
      *(undefined4 *)(param_1 + 0x28) = 0x40c00000;
    }
    goto LAB_14016194a;
  case 0x21:
    if ((((param_2 == 0x39) || (param_2 == 0x44)) || (param_2 == 0x8e)) || (param_2 == 0x12d)) {
      uVar8 = FUN_14008c478();
      *(undefined4 *)(param_1 + 0x1c) = uVar8;
    }
    else if (param_2 != 0xf3) {
      *(undefined4 *)(param_1 + 0x1c) = 0;
    }
    if (param_2 == 0x44) {
      iVar4 = FUN_14008c444(0,4);
LAB_1401615b8:
      *(int *)(param_1 + 0x34) = iVar4;
    }
    else if (param_2 == 0x113) {
      iVar4 = (int)param_7;
      goto LAB_1401615b8;
    }
    *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x28) = 0x3ecccccd;
    fVar9 = (float)FUN_14008c478();
    param_5 = param_5 + fVar9;
    if (param_5 < 0.0) {
      param_5 = param_5 + 360.0;
    }
    if (360.0 <= param_5) {
      param_5 = param_5 + -360.0;
    }
    if (param_2 == 0x47) {
      *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
      *(float *)(param_1 + 0x1c) = param_5;
    }
    if (param_6 == -1.0) break;
    goto LAB_140160e11;
  case 0x22:
    uVar8 = FUN_14008c444(0,2);
    *(undefined4 *)(param_1 + 0x34) = uVar8;
    fVar9 = (float)FUN_14008c478();
    uVar8 = FUN_14008c478();
    fVar10 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * fVar10;
    fVar10 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar9 * fVar10;
    *(float *)(param_1 + 0x20) = fVar9;
    *(undefined4 *)(param_1 + 0x24) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x40800000;
    break;
  case 0x23:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
    if (param_6 == 1.0) {
      *(undefined4 *)(param_1 + 0x20) = 0;
    }
    *(undefined4 *)(param_1 + 0x24) = 0;
    *(undefined4 *)(param_1 + 0x28) = 0x41200000;
    iVar4 = FUN_14008c444(0,2);
    *(float *)(param_1 + 0x1c) = (float)iVar4 * 180.0;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x14) = uVar8;
    goto LAB_1401601c9;
  case 0x24:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x18) = uVar8;
    if ((param_5 <= 90.0) || (270.0 <= param_5)) {
      uVar11 = FUN_14008c478();
    }
    else {
      uVar11 = FUN_14008c478();
      uVar11 = uVar11 ^ 0x80000000;
    }
    *(uint *)(param_1 + 0x14) = uVar11;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x28) = uVar8;
    goto LAB_140161435;
  case 0x25:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x24) = uVar8;
    if (360.0 <= param_5) {
      param_5 = param_5 + -360.0;
    }
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * 120.0;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar9 * 120.0;
    *(undefined4 *)(param_1 + 0x28) = 0x40a00000;
    *(int *)(param_1 + 0x34) = (int)param_6;
    fVar9 = (float)FUN_14008c478();
    fVar9 = fVar9 + param_5 + 90.0;
    *(float *)(param_1 + 0x1c) = fVar9;
    if (fVar9 < 0.0) {
      *(float *)(param_1 + 0x1c) = fVar9 + 360.0;
    }
    if (*(float *)(param_1 + 0x1c) < 360.0) break;
    fVar9 = *(float *)(param_1 + 0x1c) - 360.0;
    goto LAB_14015fff8;
  case 0x26:
    *(undefined4 *)(param_1 + 0x28) = 0x3e4ccccd;
    *(float *)(param_1 + 0x20) = param_6 * 0.03125;
    DAT_14040b1bc = DAT_14040b1bc + 190433.0;
    goto LAB_1401627d9;
  case 0x27:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x16;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    iVar4 = FUN_1402d3d58();
    if (iVar4 % 100 == 0x20) {
      DAT_14040b1bc = DAT_14040b1bc + (float)(int)DAT_14040b1b4;
    }
    fVar9 = (float)FUN_14008c478();
    *(float *)(param_1 + 0x24) = fVar9;
    if (param_6 != 0.0) {
      *(float *)(param_1 + 0x24) = param_6 + fVar9;
    }
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * 60.0;
    goto LAB_140161f46;
  case 0x28:
    *(undefined4 *)(param_1 + 0x20) = 0x3c23d70a;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x24) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x40a00000;
    break;
  case 0x29:
    *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x24) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    uVar8 = FUN_14008c41c(4);
    *(undefined4 *)(param_1 + 0x34) = uVar8;
    fVar9 = (float)FUN_14008c478();
    fVar9 = fVar9 + 1.0;
    goto LAB_140161065;
  case 0x2a:
    *(undefined4 *)(param_1 + 0x1c) = 0;
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    *(undefined4 *)(param_1 + 0x20) = 0x40200000;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x31;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    FUN_14008c478();
    goto LAB_140160b38;
  case 0x2b:
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    *(undefined4 *)(param_1 + 0x20) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    uVar8 = FUN_14008c478();
    goto LAB_1401601c1;
  case 0x2c:
    *(undefined4 *)(param_1 + 0x28) = 0x3e4ccccd;
    *(float *)(param_1 + 0x20) = param_6 * 0.03125;
    goto LAB_14016228f;
  case 0x2d:
    *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
    fVar9 = (float)FUN_1402cfcd0();
    param_6 = param_6 * 4.0;
    *(float *)(param_1 + 0x14) = fVar9 * param_6;
    fVar9 = (float)FUN_1402d0260();
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x20) = 0;
    goto LAB_14015ffde;
  case 0x2e:
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x24) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x14) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x18) = uVar8;
    if (*(float *)(param_1 + 0x14) <= 0.0 && *(float *)(param_1 + 0x14) != 0.0) {
      *(uint *)(param_1 + 0x24) = *(uint *)(param_1 + 0x24) ^ 0x80000000;
    }
    goto LAB_14015fbaa;
  case 0x2f:
    *(undefined8 *)(param_1 + 0x14) = 0;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    DAT_14040b1bc = DAT_14040b1bc + 2.0;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x1c) = 0;
    if (param_5 != 1.0) break;
    local_118 = local_100;
    local_e8 = 0xf;
    local_f0 = 0;
    local_100[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_100,"audio/metal_destroy.wav",0x17);
    goto LAB_14015fbf5;
  case 0x30:
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    DAT_14040b1bc = DAT_14040b1bc + 6.0;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x11;
    iVar4 = FUN_14008c41c(6);
    if (iVar4 == 0) {
      *(undefined4 *)(param_1 + 0x34) = 0xff96;
    }
    else if (iVar4 == 1) {
      *(undefined4 *)(param_1 + 0x34) = 0xff0096;
    }
    else if (iVar4 == 2) {
      *(undefined4 *)(param_1 + 0x34) = 0xff000096;
    }
    else if (iVar4 == 3) {
      *(undefined4 *)(param_1 + 0x34) = 0xffff96;
    }
    else if (iVar4 == 4) {
      *(undefined4 *)(param_1 + 0x34) = 0xff00ff96;
    }
    else if (iVar4 == 5) {
      *(undefined4 *)(param_1 + 0x34) = 0xffff0096;
    }
    goto LAB_1401601b3;
  case 0x31:
    *(undefined4 *)(param_1 + 0x20) = 0;
    *(int *)(param_1 + 0x34) = (int)param_6;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x2c;
    *(undefined4 *)(param_1 + 0x24) = 0;
    goto LAB_140161060;
  case 0x32:
    *(undefined4 *)(param_1 + 0x28) = 0x41200000;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = param_6 * fVar9;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = param_6 * fVar9;
    *(undefined4 *)(param_1 + 0x20) = 0x3e800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    local_118 = local_100;
    local_f0 = 0;
    local_e8 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_100,false,0);
    FUN_140004e60(local_100,"audio/launch.wav",0x10);
    goto LAB_14015fbf5;
  case 0x33:
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    uVar5 = FUN_1401b4b9c();
    uVar8 = FUN_1402a9684(uVar5,(int)(param_4 * 0.03125),(int)-param_6,param_2 == 0x4c);
    uVar5 = FUN_140031558(local_100,uVar8);
    FID_conflict_operator_(local_e0,uVar5);
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_100);
    if (param_2 == 0x4a) {
      local_118 = local_100;
      uVar5 = FUN_14001fda8(local_c0,"audio/notes/piano_",local_e0);
      uVar5 = FUN_1400313b0(local_100,uVar5,&DAT_14034829c);
      uVar7 = FUN_1400a6e70();
      FUN_1401a8f24(uVar7,uVar5,0x3f800000);
      this = local_c0;
    }
    else {
      local_118 = local_c0;
      if (param_2 == 0x4b) {
        uVar5 = FUN_14001fda8(local_100,"audio/notes/bass_",local_e0);
        uVar5 = FUN_1400313b0(local_c0,uVar5,&DAT_1403482d4);
        uVar7 = FUN_1400a6e70();
        FUN_1401a8f24(uVar7,uVar5,0x3f800000);
      }
      else if (param_2 == 0xe0) {
        uVar5 = FUN_14001fda8(local_100,"audio/notes/sax_",local_e0);
        uVar5 = FUN_1400313b0(local_c0,uVar5,&DAT_140348324);
        uVar7 = FUN_1400a6e70();
        FUN_1401a8f24(uVar7,uVar5,0x3f800000);
      }
      else if (param_2 == 0x107) {
        uVar5 = FUN_14001fda8(local_100,"audio/notes/lyre_",local_e0);
        uVar5 = FUN_1400313b0(local_c0,uVar5,&DAT_140348344);
        uVar7 = FUN_1400a6e70();
        FUN_1401a8f24(uVar7,uVar5,0x3f800000);
      }
      else {
        uVar5 = FUN_14001fda8(local_100,"audio/notes/drum_",local_e0);
        uVar5 = FUN_1400313b0(local_c0,uVar5,&DAT_140348364);
        uVar7 = FUN_1400a6e70();
        FUN_1401a8f24(uVar7,uVar5,0x3f800000);
      }
      this = local_100;
    }
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
    ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(this);
    uVar8 = FUN_14008c41c(2);
    *(undefined4 *)(param_1 + 0x34) = uVar8;
    *(undefined4 *)(param_1 + 0x20) = 0x40000000;
LAB_140162d8a:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x24) = uVar8;
LAB_140162d2c:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x14) = uVar8;
    goto LAB_1401601c9;
  case 0x34:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    goto LAB_140161964;
  case 0x35:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x24) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
    goto LAB_1401601b3;
  case 0x36:
    *(undefined4 *)(param_1 + 0x20) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x18) = 0x41a00000;
    break;
  case 0x37:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3e800000;
    if (param_6 == 0.0) {
      uVar8 = FUN_14008c478();
      *(undefined4 *)(param_1 + 0x14) = uVar8;
      *(undefined4 *)(param_1 + 0x18) = 0x42200000;
      break;
    }
    DAT_14040b1bc = DAT_14040b1bc + 3.0;
    goto LAB_140160b38;
  case 0x38:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    DAT_14040b1bc = DAT_14040b1bc + 0.0;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * 80.0;
    fVar9 = (float)FUN_1402d0260();
    fVar9 = fVar9 * 80.0;
    goto LAB_14016017f;
  case 0x39:
    local_118 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(0x437a0000,-param_5);
    local_128 = 0.0;
    local_124 = 0.0;
    auVar12._0_8_ = FUN_14008bb6c(&local_128,&local_118);
    auVar12._8_8_ = extraout_XMM0_Qb;
    *(float *)(param_1 + 0x1c) = (float)auVar12._0_8_;
    auVar13._4_12_ = auVar12._4_12_;
    auVar13._0_4_ = ((float)auVar12._0_8_ * 3.1415927) / 180.0;
    fVar9 = (float)FUN_1402cfcd0(auVar13._0_8_);
    *(float *)(param_1 + 0x14) = fVar9 * -250.0;
    DAT_14040b1bc = DAT_14040b1bc + 263402.0;
    fVar9 = (float)FUN_1402d0260((*(float *)(param_1 + 0x1c) * 3.1415927) / 180.0);
    *(float *)(param_1 + 0x18) = fVar9 * -250.0;
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(float *)(param_1 + 0x14) = param_5 + *(float *)(param_1 + 0x14);
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    param_6 = param_6 + *(float *)(param_1 + 0x18);
    *(float *)(param_1 + 0x18) = param_6;
    if (param_6 < 0.0) {
      *(undefined4 *)(param_1 + 0x18) = 0;
    }
    goto LAB_14016374a;
  case 0x3a:
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    *(undefined4 *)(param_1 + 0x20) = 0x3c23d70a;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    lVar6 = FUN_1400a6e18();
    fVar9 = local_128;
    if (*(int *)(lVar6 + 0x1358) < 0x1c) {
      fVar9 = (float)(int)param_6;
    }
    *(float *)(param_1 + 0x38) = fVar9;
    *(undefined8 *)(param_1 + 0x14) = 0;
    *(undefined4 *)(param_1 + 0x34) = 0;
    break;
  case 0x3b:
    *(undefined4 *)(param_1 + 0x14) = 0;
    *(undefined4 *)(param_1 + 0x18) = 0xc3480000;
    *(undefined4 *)(param_1 + 0x28) = 0x3ecccccd;
    *(undefined4 *)(param_1 + 0x2c) = 0x3c23d70a;
    *(undefined4 *)(param_1 + 0x1c) = 0x43870000;
    goto LAB_140160340;
  case 0x3c:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x20) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x34) = 0;
    goto LAB_1401601b3;
  case 0x3d:
    *(undefined8 *)(param_1 + 0x20) = 0;
    *(int *)(param_1 + 0x34) = (int)param_6;
LAB_140161060:
    fVar9 = (float)FUN_14008c478();
LAB_140161065:
    *(float *)(param_1 + 0x28) = fVar9;
    break;
  case 0x3e:
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x28) = 0x3ecccccd;
    fVar9 = (float)FUN_14008c478();
    *(float *)(param_1 + 0x1c) = fVar9 + param_5 + 90.0;
    goto LAB_140160e11;
  case 0x3f:
    *(undefined8 *)(param_1 + 0x20) = 0x3fc00000;
    goto LAB_14015f9e0;
  case 0x40:
    *(float *)(param_1 + 0x1c) = param_5 - 90.0;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x28) = 0x3ecccccd;
    FUN_14008c478();
    if (param_6 == -1.0) break;
    if (DAT_14040b1bc < 115.947) {
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
    }
    goto LAB_140160e11;
  case 0x41:
    *(float *)(param_1 + 0x28) = param_6;
    uVar8 = FUN_14008c41c(8);
    *(undefined4 *)(param_1 + 0x34) = uVar8;
    *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x24) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x18) = 0;
    if (3.0 < param_6) {
      lVar6 = FUN_1401b4b80();
      uVar8 = FUN_14008c478(*(float *)(lVar6 + 0x34) * -0.5);
      *(undefined4 *)(param_1 + 0x18) = uVar8;
    }
    fVar9 = (float)FUN_14008c478();
    *(float *)(param_1 + 0x14) = fVar9 + param_5;
    break;
  case 0x42:
    *(undefined4 *)(param_1 + 0x28) = 0x41200000;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = param_6 * fVar9;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = param_6 * fVar9;
    *(undefined4 *)(param_1 + 0x20) = 0x3e800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    local_118 = local_100;
    local_f0 = 0;
    local_e8 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_100,false,0);
    FUN_140004e60(local_100,"audio/launch.wav",0x10);
    local_128 = param_3;
    local_124 = param_4;
    uVar5 = FUN_1400a6e70();
    FUN_1401a8bf8(uVar5,&local_128,local_100);
    goto LAB_14015ffeb;
  case 0x43:
    *(undefined4 *)(param_1 + 0x1c) = 0;
    fVar9 = param_6;
    if (param_6 == 0.0) {
      fVar9 = (float)FUN_14008c478();
    }
    *(float *)(param_1 + 0x20) = fVar9;
    if (param_7 == 0.0) {
      param_7 = 1.0;
    }
    *(float *)(param_1 + 0x24) = param_7;
    goto LAB_140161809;
  case 0x44:
    *(float *)(param_1 + 0x28) = (float)(param_2 == 0x98) + 1.0;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f000000;
    if (param_2 == 0x98) {
      *(undefined4 *)(param_1 + 0x24) = 0;
    }
    iVar4 = FUN_14008c41c(10);
    if (iVar4 == 0) {
      *(undefined4 *)(param_1 + 0x38) = 0;
    }
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * 10.0;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar9 * 10.0;
    uVar8 = FUN_14008c41c(8);
    *(undefined4 *)(param_1 + 0x34) = uVar8;
    uVar5 = FUN_1401b4b64();
    lVar6 = FUN_1402564a0(uVar5,*(undefined4 *)(param_1 + 0x38));
    if (lVar6 != 0) {
      *(float *)(param_1 + 0x14) =
           (*(float *)(lVar6 + 0x18c) - *(float *)(lVar6 + 0x198) * 0.5) +
           *(float *)(param_1 + 0x14);
      DAT_14040b1b8 = DAT_14040b1b8 + 1;
      *(float *)(param_1 + 0x18) =
           (*(float *)(lVar6 + 0x19c) - *(float *)(lVar6 + 0x1a8) * 0.5) +
           *(float *)(param_1 + 0x18);
    }
    break;
  case 0x45:
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    uVar8 = FUN_14008c41c(3);
    *(undefined4 *)(param_1 + 0x34) = uVar8;
    *(undefined4 *)(param_1 + 0x20) = 0x40000000;
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x24) = 0;
    uVar5 = FUN_1400a20d8();
    lVar6 = FUN_140278860(uVar5,((int)param_6 / 2) * 2 + 1);
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    if (lVar6 != 0) {
      DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
      iVar4 = FUN_14008c41c(4);
      if (iVar4 == 0) {
        uVar8 = *(undefined4 *)(lVar6 + 200);
      }
      else {
        uVar8 = *(undefined4 *)(lVar6 + 0xc4);
      }
      *(undefined4 *)(param_1 + 0x38) = uVar8;
    }
    goto LAB_140160bcf;
  case 0x46:
    *(undefined4 *)(param_1 + 0x34) = 0;
    *(undefined4 *)(param_1 + 0x1c) = 0;
    *(undefined4 *)(param_1 + 0x24) = 0x40000000;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    goto LAB_140160bcf;
  case 0x47:
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    uVar8 = FUN_14008c41c(2);
    *(undefined4 *)(param_1 + 0x34) = uVar8;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    goto LAB_140160b38;
  case 0x48:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x20) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x18) = 0x43160000;
    break;
  case 0x49:
    *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * param_6 * 4.0;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar9 * param_6 * 4.0;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    goto LAB_14016374a;
  case 0x4a:
    *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
    fVar9 = (float)FUN_1402cfcd0();
    param_6 = param_6 * 4.0;
    *(float *)(param_1 + 0x14) = fVar9 * param_6;
    fVar9 = (float)FUN_1402d0260();
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x20) = 0x3e4ccccd;
    goto LAB_14015ffde;
  case 0x4b:
    *(undefined4 *)(param_1 + 0x28) = 0x40400000;
    iVar4 = FUN_1402d3d58();
    if (iVar4 % 100 == 0x4a) {
      DAT_14040b1bc = DAT_14040b1bc + (float)(int)DAT_14040b1b4;
    }
    *(undefined4 *)(param_1 + 0x20) = 0x3f333333;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x14) = uVar8;
    *(undefined4 *)(param_1 + 0x18) = 0xc1a00000;
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    if (param_6 != 0.0) break;
    local_118 = local_100;
    local_e8 = 0xf;
    local_f0 = 0;
    local_100[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_100,"audio/skel.wav",0xe);
    goto LAB_14015fbf5;
  case 0x4c:
    *(undefined4 *)(param_1 + 0x34) = 0;
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    *(undefined4 *)(param_1 + 0x28) = 0x40400000;
    goto LAB_140160010;
  case 0x4d:
    uVar5 = FUN_1401b4b64();
    lVar6 = FUN_1402564a0(uVar5,param_8);
    if (lVar6 != 0) {
      *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(lVar6 + 8);
      *(undefined4 *)(param_1 + 0x10) = *(undefined4 *)(lVar6 + 0xc);
    }
    *(undefined4 *)(param_1 + 0x28) = 0x40400000;
    *(undefined4 *)(param_1 + 0x20) = 0;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x14) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x18) = uVar8;
    DAT_14040b1bc = DAT_14040b1bc + 121221.0;
    break;
  case 0x4e:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x20) = 0x40000000;
LAB_140160b38:
    fVar9 = (float)FUN_1402cfcd0();
LAB_140160b4a:
    *(float *)(param_1 + 0x14) = param_6 * fVar9;
LAB_140160b57:
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = param_6 * fVar9;
    break;
  case 0x4f:
    if (1.0 <= param_6) {
      if (2.0 <= param_6) {
        if (3.0 <= param_6) {
          if (DAT_14040b1bc < 5.47594) {
            DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
          }
          *(undefined4 *)(param_1 + 0x34) = 0;
          local_118 = local_100;
          local_e8 = 0xf;
          local_f0 = 0;
          local_100[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
          FUN_140004e60(local_100,"audio/magic.wav",0xf);
          local_128 = param_3;
          local_124 = param_4;
          uVar5 = FUN_1400a6e70();
          FUN_1401a8bf8(uVar5,&local_128,local_100);
        }
        else {
          *(undefined4 *)(param_1 + 0x34) = 0xff0000;
        }
      }
      else {
        *(undefined4 *)(param_1 + 0x34) = 0xffff00;
      }
    }
    else {
      *(undefined4 *)(param_1 + 0x34) = 0xff00;
    }
    if (0.1 < ABS(param_5)) {
      fVar9 = (float)FUN_1402cfcd0();
      *(float *)(param_1 + 0x14) = fVar9 * 10.0;
      fVar9 = (float)FUN_1402d0260();
      *(float *)(param_1 + 0x18) = fVar9 * 10.0;
    }
    *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    if (DAT_14040b1bc < 190.35) {
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
    }
    goto LAB_1401602c0;
  case 0x50:
    *(undefined4 *)(param_1 + 0x34) = 0;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x1d;
    *(float *)(param_1 + 0x1c) = param_5;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    *(undefined4 *)(param_1 + 0x28) = 0x3f333333;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x5e;
    FUN_14008c478();
LAB_140160e11:
    fVar9 = (float)FUN_1402cfcd0();
    fVar10 = (float)FUN_14008c478();
    *(float *)(param_1 + 0x14) = fVar10 + (param_6 / 0.2) * fVar9;
    fVar10 = (float)FUN_1402d0260();
    fVar9 = (float)FUN_14008c478();
    fVar9 = fVar9 + (param_6 / 0.2) * fVar10;
    goto LAB_14016017f;
  case 0x51:
    *(undefined1 *)(param_1 + 0x3c) = 0;
    fVar9 = (float)FUN_14008c478();
    if (1.0 <= fVar9) {
      if (2.0 <= fVar9) {
        if (3.0 <= fVar9) {
          if (4.0 <= fVar9) {
            uVar8 = 0xff0000ff;
            if (fVar9 < 5.0) {
              uVar8 = 0xff00ffff;
            }
            *(undefined4 *)(param_1 + 0x34) = uVar8;
          }
          else {
            *(undefined4 *)(param_1 + 0x34) = 0xffff00ff;
          }
        }
        else {
          *(undefined4 *)(param_1 + 0x34) = 0xff00ff;
        }
      }
      else {
        *(undefined4 *)(param_1 + 0x34) = 0xffffff;
      }
    }
    else {
      *(undefined4 *)(param_1 + 0x34) = 0xffff;
    }
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x20) = 0;
    if (param_7 == 1.0) {
      *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    }
    else {
      DAT_14040b1b8 = DAT_14040b1b8 + 1;
      uVar8 = FUN_14008c478();
      *(undefined4 *)(param_1 + 0x28) = uVar8;
    }
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x24) = uVar8;
    FUN_14008c478();
    fVar10 = (float)FUN_14008c478();
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * fVar10;
    DAT_14040b1bc = DAT_14040b1bc + 198470.0;
LAB_140160173:
    fVar9 = (float)FUN_1402d0260();
    fVar9 = fVar9 * fVar10;
    goto LAB_14016017f;
  case 0x52:
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * 40.0;
    fVar9 = (float)FUN_1402d0260();
    fVar9 = fVar9 * 40.0;
    goto LAB_14015ffe3;
  case 0x53:
    FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x24) = uVar8;
LAB_140161f26:
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * 60.0;
LAB_140161f46:
    fVar9 = (float)FUN_1402d0260();
    fVar9 = fVar9 * 60.0;
    goto LAB_14016017f;
  case 0x54:
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    uVar8 = FUN_14008c41c(4);
    *(undefined4 *)(param_1 + 0x34) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    fVar9 = (float)FUN_14008c478();
    goto LAB_140160f95;
  case 0x55:
    uVar5 = FUN_1401b4b64();
    lVar6 = FUN_1402564a0(uVar5,param_8);
    if (lVar6 != 0) {
      DAT_14040b1b8 = DAT_14040b1b8 + 1;
      *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(lVar6 + 0x1738);
      if (DAT_14040b1bc < 170.363) {
        DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
      }
      *(undefined4 *)(param_1 + 0x10) = *(undefined4 *)(lVar6 + 0x173c);
    }
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x14) = uVar8;
    iVar4 = FUN_1402d3d58();
    if (iVar4 % 100 == 0x56) {
      DAT_14040b1bc = DAT_14040b1bc + (float)(int)DAT_14040b1b4;
    }
    goto LAB_1401601c9;
  case 0x56:
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3e99999a;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = param_6 * fVar9;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = param_6 * fVar9 - 50.0;
    goto LAB_14015ffeb;
  case 0x57:
    *(undefined4 *)(param_1 + 0x28) = 0x40a00000;
    *(undefined8 *)(param_1 + 0x20) = 0x40c00000;
    lVar6 = FUN_1400a6e18();
    fVar9 = local_128;
    if (*(int *)(lVar6 + 0x1358) < 0x1c) {
      fVar9 = (float)(int)param_6;
    }
    *(float *)(param_1 + 0x38) = fVar9;
    *(undefined8 *)(param_1 + 0x14) = 0;
    break;
  case 0x58:
    *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
    *(undefined4 *)(param_1 + 0x20) = 0x3e800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * param_6 * 4.0 * 0.25;
    fVar9 = (float)FUN_1402d0260();
    fVar9 = fVar9 * param_6 * 4.0 * 0.25;
    goto LAB_14016017f;
  case 0x59:
    goto switchD_14015f849_caseD_59;
  case 0x5a:
    *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
    fVar9 = (float)FUN_1402cfcd0();
    param_6 = param_6 * 4.0;
    *(float *)(param_1 + 0x14) = fVar9 * param_6;
    fVar9 = (float)FUN_1402d0260();
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    goto LAB_14015ffde;
  case 0x5b:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    goto switchD_14015f849_caseD_e;
  case 0x5c:
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    fVar9 = param_5 * 32.0 + 16.0;
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    fVar10 = param_6 * 32.0 + 16.0;
    local_118 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(param_4,param_3);
    local_128 = fVar9;
    local_124 = fVar10;
    uVar8 = FUN_14008bb6c(&local_128,&local_118);
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    local_118 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(param_4,param_3);
    local_128 = fVar9;
    local_124 = fVar10;
    fVar9 = (float)FUN_14000ec0c(&local_118,&local_128);
    *(float *)(param_1 + 0x20) = fVar9 * 0.03125;
LAB_1401627d9:
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
LAB_140160773:
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    break;
  case 0x5d:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    fVar9 = (float)FUN_1402cfcd0();
    fVar10 = -(fVar9 * param_6 * 2.0);
    *(float *)(param_1 + 0x14) = fVar10;
    fVar9 = (float)FUN_1402d0260();
    fVar9 = -(fVar9 * param_6 * 2.0);
    *(float *)(param_1 + 0x18) = fVar9;
    *(float *)(param_1 + 0xc) = *(float *)(param_1 + 0xc) - fVar10 * 0.5;
    *(float *)(param_1 + 0x10) = *(float *)(param_1 + 0x10) - fVar9 * 0.5;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
LAB_140161435:
    *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
    break;
  case 0x5e:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x34) = 0;
    goto LAB_1401634fa;
  case 0x5f:
    goto switchD_14015f849_caseD_5f;
  case 0x60:
    *(undefined4 *)(param_1 + 0x34) = 0;
    *(undefined4 *)(param_1 + 0x24) = 0x3dcccccd;
    goto switchD_14015f849_caseD_5f;
  case 0x61:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * 200.0;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar9 * 200.0;
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
LAB_140160340:
    *(float *)(param_1 + 0x20) = param_5;
    *(float *)(param_1 + 0x24) = param_6;
    break;
  case 0x62:
    *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
    *(undefined4 *)(param_1 + 0x24) = 0x3dcccccd;
    *(undefined4 *)(param_1 + 0x28) = 0x3ecccccd;
    break;
  case 99:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * 200.0;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar9 * 200.0;
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(float *)(param_1 + 0x20) = param_5;
    *(float *)(param_1 + 0x24) = param_6;
    iVar4 = FUN_14008c41c(3);
    if (iVar4 == 0) {
      *(undefined4 *)(param_1 + 0x34) = 0x4caeeff;
    }
    else if (iVar4 == 1) {
      *(undefined4 *)(param_1 + 0x34) = 0xed79edff;
    }
    else if (iVar4 == 2) {
      *(undefined4 *)(param_1 + 0x34) = 0x4061f2ff;
    }
    break;
  case 100:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    goto LAB_14016374a;
  case 0x65:
    *(float *)(param_1 + 0x20) = param_6;
    *(int *)(param_1 + 0x34) = (int)param_5;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x14) = uVar8;
    *(undefined4 *)(param_1 + 0x18) = 0xc2480000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
LAB_1401602c0:
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    break;
  case 0x66:
    *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    fVar9 = (float)FUN_1402cfcd0();
    param_6 = param_6 * 4.0;
    goto LAB_140160b4a;
  case 0x67:
    *(undefined4 *)(param_1 + 0x1c) = 0;
    goto LAB_14015f9e0;
  case 0x68:
    uVar8 = FUN_14008c41c(2);
    *(undefined4 *)(param_1 + 0x34) = uVar8;
    *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
  case 0x6b:
    *(undefined4 *)(param_1 + 0x24) = 0x3c23d70a;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    goto LAB_1401601b3;
  case 0x69:
    uVar8 = FUN_14008c41c(2);
    *(undefined4 *)(param_1 + 0x34) = uVar8;
    *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
    *(undefined4 *)(param_1 + 0x24) = 0x3c23d70a;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x2c) = uVar8;
    goto LAB_1401601b3;
  case 0x6a:
    *(undefined4 *)(param_1 + 0x24) = 0x3c23d70a;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    *(float *)(param_1 + 0x30) = param_4;
    if (param_6 != 0.0) break;
    fVar9 = *(float *)(param_1 + 0x10) - 32.0;
LAB_140160204:
    *(float *)(param_1 + 0x10) = fVar9;
    break;
  case 0x6c:
    *(undefined4 *)(param_1 + 0x24) = 0x3dcccccd;
    goto LAB_140163743;
  case 0x6d:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * param_6 * 2.0;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = param_6 * 2.0 * fVar9;
    goto LAB_14015fd36;
  case 0x6e:
    iVar4 = FUN_14008c444(200);
    iVar1 = FUN_14008c444(0,0x80);
    iVar2 = FUN_14008c444(0,0x80);
    iVar3 = FUN_14008c444(0xdc,0x100);
    *(int *)(param_1 + 0x38) = iVar3 + iVar4 * 0x10000 + iVar1 * 0x1000000 + iVar2 * 0x100;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    if (param_6 != 1.0) {
      fVar10 = (float)FUN_14008c478();
      FUN_14008c478();
      fVar9 = (float)FUN_1402cfcd0();
      *(float *)(param_1 + 0x14) = fVar9 * fVar10;
      goto LAB_140160173;
    }
    DAT_14040b1b8 = DAT_14040b1b8 + 0x54;
    goto LAB_140160bcf;
  case 0x6f:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x24) = 0x3c23d70a;
LAB_140160010:
    *(undefined4 *)(param_1 + 0x20) = 0;
    break;
  case 0x70:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x20) = 0x3c23d70a;
    *(undefined4 *)(param_1 + 0x24) = 0x3c23d70a;
    fVar9 = (float)FUN_1402cfcd0();
    param_6 = param_6 * 2.0;
    *(float *)(param_1 + 0x14) = fVar9 * param_6;
    fVar9 = (float)FUN_1402d0260();
LAB_14015ffde:
    fVar9 = fVar9 * param_6;
LAB_14015ffe3:
    *(float *)(param_1 + 0x18) = fVar9;
LAB_14015ffeb:
    fVar9 = (float)FUN_14008c478();
LAB_14015fff8:
    *(float *)(param_1 + 0x1c) = fVar9;
    break;
  case 0x71:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    goto LAB_14015fcd5;
  case 0x72:
    local_118 = local_100;
    local_e8 = 0xf;
    local_f0 = 0;
    local_100[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_100,"audio/mlaunch.wav",0x11);
    local_128 = param_3;
    local_124 = param_4;
    uVar5 = FUN_1400a6e70();
    FUN_1401a8bf8(uVar5,&local_128,local_100);
    *(undefined4 *)(param_1 + 0x28) = 0x41f00000;
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) / 0.2;
    DAT_14040b1bc = DAT_14040b1bc + 69056.0;
    *(undefined4 *)(param_1 + 0x24) = 0;
    fVar9 = (float)FUN_1402cfcd0();
    fVar14 = *(float *)(param_1 + 0x20) * 0.25;
    fVar9 = fVar9 * fVar14;
    *(float *)(param_1 + 0x14) = fVar9;
    fVar10 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar10 * fVar14;
    if (fVar9 < 0.0) {
      *(undefined4 *)(param_1 + 0x34) = 1;
    }
    break;
  case 0x73:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(float *)(param_1 + 0x20) = param_6 * 0.03125;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    uVar5 = 8;
    goto LAB_14015fcda;
  case 0x74:
    DAT_14040b1bc = DAT_14040b1bc + 0.0;
    FUN_140177d84(param_1,&IMAGE_DOS_HEADER_140000000,0x42c00000,&local_128);
    DAT_14040b1bc = DAT_14040b1bc + 226637.0;
    break;
  case 0x75:
    DAT_14040b1bc = DAT_14040b1bc + 3.0;
    *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
    *(undefined4 *)(param_1 + 0x24) = 0x40000000;
    *(float *)(param_1 + 0x10) = *(float *)(param_1 + 0x10) - 96.0;
    *(float *)(param_1 + 0x18) = 96.0 / *(float *)(param_1 + 0x28);
    DAT_14040b1bc = DAT_14040b1bc + 210572.0;
    break;
  case 0x76:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    iVar4 = FUN_1402d3d58();
    if (iVar4 % 100 == 0x31) {
      DAT_14040b1bc = DAT_14040b1bc + (float)(int)DAT_14040b1b4;
    }
LAB_14015fd36:
    *(undefined4 *)(param_1 + 0x24) = 0;
    break;
  case 0x77:
    fVar9 = (float)FUN_14008c478();
    *(float *)(param_1 + 0x28) = fVar9 + 2.0;
    *(undefined4 *)(param_1 + 0x20) = 0;
    if (param_5 < -9.9) {
      FUN_14008c478();
      DAT_14040b1bc = DAT_14040b1bc + 217176.0;
      *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    }
    *(undefined8 *)(param_1 + 0x14) = 0;
    *(float *)(param_1 + 0x2c) = param_3;
    *(float *)(param_1 + 0x30) = param_4;
    FUN_14008c478();
    FUN_14008c478();
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x24) = uVar8;
LAB_14015fcd5:
    uVar5 = 2;
    goto LAB_14015fcda;
  case 0x78:
    *(undefined4 *)(param_1 + 0x28) = 0x40000000;
    *(undefined4 *)(param_1 + 0x20) = 0;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    local_118 = local_100;
    local_e8 = 0xf;
    local_f0 = 0;
    local_100[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_100,"audio/choir.wav",0xf);
    goto LAB_14015fbf5;
  case 0x79:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x14) = uVar8;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x18) = uVar8;
    *(undefined4 *)(param_1 + 0x20) = 0;
LAB_14015fbaa:
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    break;
  case 0x7a:
    *(float *)(param_1 + 0x28) = param_6;
    *(int *)(param_1 + 0x34) = (int)-param_7;
    fVar9 = (float)FUN_14008c478();
    fVar10 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar10 * fVar9;
    fVar10 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar10 * fVar9;
    *(undefined4 *)(param_1 + 0x20) = 0x3e4ccccd;
    break;
  case 0x7b:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * *(float *)(param_1 + 0x20);
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar9 * *(float *)(param_1 + 0x20);
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    iVar4 = FUN_14008c41c(2);
    if (iVar4 != 0) {
      *(undefined4 *)(param_1 + 0x34) = 1;
    }
LAB_14015fb68:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
    break;
  case 0x7c:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = param_6 * fVar9;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = param_6 * fVar9;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    param_7 = (float)FUN_14008c478();
    goto LAB_14016216b;
  case 0x7d:
    fVar9 = (float)FUN_14008c478();
    *(float *)(param_1 + 0x1c) = param_5 + fVar9;
    fVar9 = (float)FUN_14008c478();
    fVar10 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar10 * fVar9;
    fVar10 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar10 * fVar9;
    *(undefined4 *)(param_1 + 0x24) = 0x3dcccccd;
    iVar4 = FUN_14008c41c(3);
    *(int *)(param_1 + 0x34) = iVar4;
    if (iVar4 == 0) {
      iVar4 = FUN_14008c444(0,0x100);
      iVar4 = iVar4 << 0x18;
      iVar1 = FUN_14008c444(0,0x100);
      iVar1 = iVar1 * 0x10000 + 0xffff;
    }
    else if (iVar4 == 1) {
      iVar4 = FUN_14008c444(0,0x100);
      iVar4 = iVar4 << 0x18;
      iVar1 = FUN_14008c444(0,0x100);
      iVar1 = iVar1 * 0x100 + 0xff00ff;
    }
    else {
      iVar4 = FUN_14008c444(0,0x100);
      iVar4 = iVar4 << 0x10;
      iVar1 = FUN_14008c444(0,0x100);
      iVar1 = iVar1 * 0x100 + -0xffff01;
    }
    *(int *)(param_1 + 0x34) = iVar1 + iVar4;
    *(undefined4 *)(param_1 + 0x28) = 0x40400000;
    break;
  case 0x7e:
    *(undefined4 *)(param_1 + 0x28) = 0x3ecccccd;
    iVar4 = FUN_1402d3d58();
    if (iVar4 % 100 == 0x4c) {
      DAT_14040b1bc = DAT_14040b1bc + (float)(int)DAT_14040b1b4;
    }
    *(undefined4 *)(param_1 + 0x18) = 0xc1f00000;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x14) = uVar8;
    goto LAB_14016374a;
  case 0x7f:
    uVar8 = FUN_14008c41c(2);
    *(undefined4 *)(param_1 + 0x34) = uVar8;
    if (DAT_14040b1bc < 114.629) {
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
    }
    fVar9 = (float)FUN_14008c478();
    fVar10 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar10 * fVar9;
    DAT_14040b1bc = DAT_14040b1bc + 7.0;
    fVar10 = (float)FUN_1402d0260();
    fVar10 = fVar10 * fVar9;
LAB_14015f9db:
    *(float *)(param_1 + 0x18) = fVar10;
LAB_14015f9e0:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    break;
  case 0x80:
    *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
    *(float *)(param_1 + 0x20) = param_6 * 0.03125;
    iVar4 = FUN_1402d3d58();
    if (iVar4 % 100 == 0x19) {
      DAT_14040b1bc = DAT_14040b1bc + (float)(int)DAT_14040b1b4;
    }
    *(undefined4 *)(param_1 + 0x24) = 0x3e4ccccd;
    *(int *)(param_1 + 0x38) = (int)param_7;
    break;
  case 0x81:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x20) = 0x3c23d70a;
    iVar4 = (int)param_6;
    goto LAB_14015fcdf;
  case 0x82:
    uVar5 = FUN_1401b4b64();
    lVar6 = FUN_1402564a0(uVar5,param_8);
    if (lVar6 == 0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    else {
      FUN_1400ace38(lVar6 + 0x3c8,&local_118,1,0);
      FUN_1400ace38(lVar6 + 0x3c8,&local_118,1,0);
    }
    *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
    *(float *)(param_1 + 0x20) = param_6 * 0.03125;
    *(undefined4 *)(param_1 + 0x24) = 0x3e4ccccd;
    uVar5 = 0xf;
LAB_14015fcda:
    iVar4 = FUN_14008c41c(uVar5);
LAB_14015fcdf:
    *(int *)(param_1 + 0x34) = iVar4;
    break;
  case 0x83:
    *(undefined4 *)(param_1 + 0x28) = 0x41200000;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = param_6 * fVar9;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = param_6 * fVar9;
    *(undefined4 *)(param_1 + 0x20) = 0x3e800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    local_118 = local_100;
    local_f0 = 0;
    local_e8 = 0;
    std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy(local_100,false,0);
    FUN_140004e60(local_100,"audio/launch.wav",0x10);
LAB_14015fbf5:
    local_128 = param_3;
    local_124 = param_4;
    uVar5 = FUN_1400a6e70();
    FUN_1401a8bf8(uVar5,&local_128,local_100);
    break;
  case 0x84:
    *(undefined4 *)(param_1 + 0x28) = 0x41200000;
    goto LAB_14016374a;
  case 0x85:
    *(undefined4 *)(param_1 + 0x28) = 0x3e4ccccd;
LAB_14016228f:
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    break;
  case 0x86:
    goto switchD_14015f849_caseD_86;
  case 0x87:
    uVar5 = FUN_1401b4b64();
    lVar6 = FUN_1402564a0(uVar5,param_8);
    if (lVar6 != 0) {
      *(float *)(param_1 + 0xc) = *(float *)(lVar6 + 8) + 6.0;
      if (DAT_14040b1bc < 175.75) {
        DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
      }
      *(float *)(param_1 + 0x10) = *(float *)(lVar6 + 0xc) + 32.0 + 2.0;
    }
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(float *)(param_1 + 0x24) = param_7;
    DAT_14040b1bc = DAT_14040b1bc + 4.0;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x14) = uVar8;
    DAT_14040b1bc = DAT_14040b1bc + 97166.3;
    goto LAB_1401601c9;
  case 0x88:
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * 30.0;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar9 * 30.0;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    DAT_14040b1bc = DAT_14040b1bc + 191838.0;
    break;
  case 0x89:
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(float *)(param_1 + 0x24) = param_6;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0xc) = *(float *)(param_1 + 0xc) - param_6 * fVar9 * 20.0;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x10) = *(float *)(param_1 + 0x10) - param_6 * fVar9 * 20.0;
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    break;
  case 0x8a:
    local_118 = (basic_string<char,std::char_traits<char>,std::allocator<char>_> *)
                CONCAT44(0x437a0000,-param_5);
    local_128 = 0.0;
    local_124 = 0.0;
    uVar8 = FUN_14008bb6c(&local_128,&local_118);
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    fVar9 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * -250.0;
    fVar9 = (float)FUN_1402d0260();
    *(float *)(param_1 + 0x18) = fVar9 * -250.0;
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    fVar9 = (float)FUN_1400904a4(0xfa);
    *(float *)(param_1 + 0x14) = fVar9 + param_5 + *(float *)(param_1 + 0x14);
    fVar9 = (float)FUN_1400904a4(0xfa);
    fVar9 = fVar9 + param_6 + *(float *)(param_1 + 0x18);
    *(float *)(param_1 + 0x18) = fVar9;
    if (fVar9 < 0.0) {
      *(undefined4 *)(param_1 + 0x18) = 0;
    }
LAB_14016216b:
    *(float *)(param_1 + 0x24) = param_7;
    goto LAB_14016374a;
  case 0x8b:
    DAT_14040b1bc = DAT_14040b1bc + 117502.0;
    FUN_140177d84(param_1,&IMAGE_DOS_HEADER_140000000,0x43100000,&local_128);
    break;
  case 0x8c:
    DAT_14040b1b8 = DAT_14040b1b8 + 0x47;
    *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
    *(undefined4 *)(param_1 + 0x24) = 0x40d33333;
    *(float *)(param_1 + 0x10) = *(float *)(param_1 + 0x10) - 144.0;
    *(float *)(param_1 + 0x18) = 144.0 / *(float *)(param_1 + 0x28);
    DAT_14040b1b8 = DAT_14040b1b8 + 0x2d;
    break;
  case 0x8d:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x28) = uVar8;
    *(float *)(param_1 + 0x20) = param_6;
    *(float *)(param_1 + 0x24) = param_7;
    goto LAB_140160bd7;
  case 0x8e:
    *(undefined4 *)(param_1 + 0x24) = 0x437f0000;
LAB_140163743:
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
LAB_14016374a:
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    break;
  case 0x8f:
    *(undefined4 *)(param_1 + 0x1c) = 0;
    fVar9 = param_6;
    if (param_6 == 0.0) {
      fVar9 = (float)FUN_14008c478();
    }
    *(float *)(param_1 + 0x20) = fVar9;
    if (param_7 == 0.0) {
      param_7 = 1.0;
    }
    *(float *)(param_1 + 0x24) = param_7;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x40;
LAB_140161809:
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    FUN_14008c478();
    fVar9 = param_6;
    if (param_8 != 0) {
      fVar9 = (float)param_8;
    }
    fVar10 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0x14) = fVar9 * fVar10;
    if (param_8 != 0) {
      param_6 = (float)param_8;
    }
    goto LAB_140160b57;
  case 0x90:
    uVar5 = FUN_1401b4b64();
    lVar6 = FUN_1402564a0(uVar5,param_8);
    if (lVar6 != 0) {
      fVar9 = *(float *)(lVar6 + 8);
      fVar10 = (float)FUN_14008c478();
      *(float *)(param_1 + 0xc) = fVar10 + fVar9;
      fVar9 = *(float *)(lVar6 + 0xc);
      fVar10 = (float)FUN_14008c478();
      *(float *)(param_1 + 0x10) = fVar10 + fVar9;
    }
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    if (DAT_14040b1bc < 152.447) {
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
    }
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    goto LAB_140160773;
  case 0x91:
    *(int *)(param_1 + 0x34) = (int)param_7;
    goto switchD_14015f849_caseD_86;
  case 0x92:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
    if ((param_6 == 1.0) || (param_6 == 2.0)) {
      *(undefined4 *)(param_1 + 0x28) = 0x3fe00000;
    }
    else {
      *(undefined4 *)(param_1 + 0x28) = 0x40200000;
    }
    *(float *)(param_1 + 0x20) = param_6;
    *(undefined4 *)(param_1 + 0x34) = 0;
    *(float *)(param_1 + 0x24) = param_7;
    if (param_7 == 0.0) {
      fVar9 = (float)FUN_14008c478();
      fVar9 = fVar9 - 8.5;
    }
    else {
      fVar9 = (float)FUN_14008c478();
      fVar9 = fVar9 + 8.5;
    }
    *(float *)(param_1 + 0x14) = fVar9;
    fVar9 = (float)FUN_14008c478();
    fVar9 = fVar9 - 1.5;
    goto LAB_14016017f;
  case 0x93:
    uVar8 = FUN_14008c444(2);
    *(undefined4 *)(param_1 + 0x34) = uVar8;
    goto switchD_14015f849_caseD_59;
  case 0x94:
    *(undefined1 *)(param_1 + 0x3c) = 0;
    local_118 = local_100;
    local_e8 = 0xf;
    local_f0 = 0;
    local_100[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
    FUN_140004e60(local_100,"audio/splat.wav",0xf);
    local_128 = param_3;
    local_124 = param_4;
    uVar5 = FUN_1400a6e70();
    FUN_1401a8bf8(uVar5,&local_128,local_100);
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
LAB_14016194a:
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x20) = uVar8;
LAB_140161964:
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    goto LAB_14015ffeb;
  case 0x95:
    *(undefined8 *)(param_1 + 0x18) = 0;
    *(undefined4 *)(param_1 + 0x28) = 0x41700000;
    *(undefined4 *)(param_1 + 0x14) = 0;
    break;
  case 0x96:
    uVar5 = FUN_1401b4b64();
    lVar6 = FUN_1402564a0(uVar5);
    if (lVar6 != 0) {
      *(float *)(param_1 + 0xc) =
           (float)(int)((-(uint)(*(char *)(lVar6 + 0x162d) != '\0') & 0x20) - 0x10) +
           *(float *)(lVar6 + 0x15f8);
      *(undefined4 *)(param_1 + 0x10) = *(undefined4 *)(lVar6 + 0x15fc);
    }
    *(undefined4 *)(param_1 + 0x34) = 0;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x45;
    *(undefined4 *)(param_1 + 0x20) = 0;
LAB_1401601b3:
    uVar8 = FUN_14008c478();
LAB_1401601c1:
    *(undefined4 *)(param_1 + 0x14) = uVar8;
LAB_1401601c9:
    fVar9 = (float)FUN_14008c478();
LAB_14016017f:
    *(float *)(param_1 + 0x18) = fVar9;
  }
switchD_14015f849_caseD_97:
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(local_e0);
  return;
switchD_14015f849_caseD_86:
  *(undefined4 *)(param_1 + 0x28) = 0x3f400000;
  fVar9 = (float)FUN_14008c478();
  *(float *)(param_1 + 0x20) = fVar9 * 0.6;
  fVar9 = (float)FUN_14008c478();
  fVar9 = fVar9 * 0.5;
LAB_1401621ab:
  *(float *)(param_1 + 0x24) = fVar9;
  *(undefined4 *)(param_1 + 0x14) = 0;
  *(undefined4 *)(param_1 + 0x18) = 0xc1a00000;
  iVar4 = FUN_14008c41c(2);
  if (iVar4 == 0) {
    *(undefined4 *)(param_1 + 0x1c) = 0x3f800000;
  }
  else {
LAB_1401621d4:
    *(undefined4 *)(param_1 + 0x1c) = 0;
  }
  goto switchD_14015f849_caseD_97;
switchD_14015f849_caseD_5f:
  *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
LAB_1401634fa:
  *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
  fVar9 = (float)FUN_1402cfcd0();
  *(float *)(param_1 + 0x14) = fVar9 * param_6 * 4.0;
  fVar9 = (float)FUN_1402d0260();
  fVar9 = fVar9 * param_6 * 4.0;
  goto LAB_14016017f;
switchD_14015f849_caseD_59:
  *(undefined4 *)(param_1 + 0x28) = 0x40000000;
  *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
  uVar8 = FUN_14008c478();
  *(undefined4 *)(param_1 + 0x1c) = uVar8;
  *(undefined4 *)(param_1 + 0x24) = 0;
LAB_140160bcf:
  param_7 = (float)FUN_14008c478();
LAB_140160bd7:
  fVar9 = (float)FUN_1402cfcd0();
  *(float *)(param_1 + 0x14) = fVar9 * param_7;
  fVar9 = (float)FUN_1402d0260();
  fVar9 = fVar9 * param_7;
  goto LAB_14016017f;
switchD_14015f849_caseD_e:
  *(undefined4 *)(param_1 + 0x34) = 0;
  if (((param_2 - 0x9cU & 0xffffffdf) == 0) &&
     (*(undefined4 *)(param_1 + 0x34) = 1, DAT_14040b1bc < 12.7516)) {
    DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
  }
  *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
  *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
  fVar9 = (float)FUN_1402cfcd0();
  fVar9 = fVar9 * param_6 * 4.0;
  *(float *)(param_1 + 0x14) = fVar9;
  fVar10 = (float)FUN_1402d0260();
  *(float *)(param_1 + 0x18) = fVar10 * param_6 * 4.0;
  if (param_2 == 0xda) {
    *(float *)(param_1 + 0x2c) = fVar9;
    uVar8 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar8;
  }
  if (param_2 == 0xcf) {
    *(float *)(param_1 + 0x14) = *(float *)(param_1 + 0x14) + *(float *)(param_1 + 0x14);
    *(float *)(param_1 + 0x18) = *(float *)(param_1 + 0x18) + *(float *)(param_1 + 0x18);
    *(undefined4 *)(param_1 + 0x28) = 0x3e000000;
    *(undefined4 *)(param_1 + 0x1c) = 0;
  }
  if (param_2 == 299) {
    iVar4 = FUN_1402d3d58();
    fVar9 = (float)(iVar4 + (iVar4 / 3 + (iVar4 >> 0x1f) +
                            (int)(((longlong)iVar4 / 3 + ((longlong)iVar4 >> 0x3f) & 0xffffffffU) >>
                                 0x1f)) * -3);
LAB_140160f95:
    *(float *)(param_1 + 0x24) = fVar9;
  }
  goto switchD_14015f849_caseD_97;
}
