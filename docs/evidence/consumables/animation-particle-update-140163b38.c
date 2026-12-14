
ulonglong FUN_140163b38(longlong param_1)

{
  float fVar1;
  float fVar2;
  float fVar3;
  uint uVar4;
  char cVar5;
  uint uVar6;
  longlong lVar7;
  ulonglong uVar8;
  longlong lVar9;
  float *pfVar10;
  undefined8 uVar11;
  ulonglong uVar12;
  undefined4 *puVar13;
  float *pfVar14;
  int iVar15;
  int iVar16;
  int iVar17;
  bool bVar18;
  bool bVar19;
  float extraout_XMM0_Da;
  float extraout_XMM0_Da_00;
  float fVar20;
  float extraout_XMM0_Da_01;
  float extraout_XMM0_Da_02;
  float extraout_XMM0_Da_03;
  float extraout_XMM0_Da_04;
  float extraout_XMM0_Da_05;
  float extraout_XMM0_Da_06;
  float extraout_XMM0_Da_07;
  float extraout_XMM0_Da_08;
  float extraout_XMM0_Da_09;
  float extraout_XMM0_Da_10;
  float extraout_XMM0_Da_11;
  undefined4 extraout_XMM0_Da_12;
  float extraout_XMM0_Da_13;
  float extraout_XMM0_Da_14;
  float extraout_XMM0_Da_15;
  float extraout_XMM0_Da_16;
  float extraout_XMM0_Da_17;
  float extraout_XMM0_Da_18;
  undefined4 extraout_XMM0_Da_19;
  float extraout_XMM0_Da_20;
  undefined4 uVar21;
  undefined4 extraout_XMM0_Da_21;
  undefined4 extraout_XMM0_Da_22;
  undefined4 extraout_XMM0_Da_23;
  undefined4 uVar22;
  float extraout_XMM0_Da_24;
  float extraout_XMM0_Da_25;
  float extraout_XMM0_Da_26;
  float extraout_XMM0_Da_27;
  float extraout_XMM0_Da_28;
  undefined8 extraout_XMM0_Qb;
  undefined1 auVar23 [16];
  undefined8 extraout_XMM0_Qb_00;
  undefined1 auVar24 [16];
  undefined1 auVar25 [16];
  undefined1 auVar26 [16];
  float fVar27;
  float fVar28;
  float fVar29;
  float fVar30;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> *local_res8;
  undefined4 local_res10;
  undefined4 local_res14;
  float fVar31;
  undefined8 uVar32;
  float local_f0;
  float local_ec;
  float local_e0;
  float local_dc;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_d0 [16];
  undefined8 local_c0;
  undefined8 local_b8;
  undefined8 extraout_XMM0_Qb_01;

  uVar32 = 0xfffffffffffffffe;
  if (DAT_14040b1bc < 155.836) {
    DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
  }
  lVar7 = FUN_1400a2050();
  fVar30 = (float)*(int *)(lVar7 + 0x308) / 1000.0;
  DAT_14040b1b8 = DAT_14040b1b8 + 0x44;
  iVar15 = *(int *)(param_1 + 8);
  iVar16 = 0;
  if (((((iVar15 != 0x1c) && (iVar15 != 0x36)) && (iVar15 != 0x74)) &&
      ((iVar15 != 0x14 || (*(int *)(param_1 + 0x34) < 1)))) &&
     ((iVar15 != 0xd5 || (*(float *)(param_1 + 0x20) <= 0.0)))) {
    if (DAT_14040b1bc < 52.7496) {
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
    }
    *(float *)(param_1 + 0xc) = fVar30 * *(float *)(param_1 + 0x14) + *(float *)(param_1 + 0xc);
    *(float *)(param_1 + 0x10) = fVar30 * *(float *)(param_1 + 0x18) + *(float *)(param_1 + 0x10);
  }
  fVar28 = *(float *)(param_1 + 0x28) - fVar30;
  *(float *)(param_1 + 0x28) = fVar28;
  iVar15 = *(int *)(param_1 + 8);
  uVar6 = iVar15 - 1;
  uVar12 = (ulonglong)uVar6;
  if (0x132 < uVar6) goto switchD_140163cab_caseD_99;
  uVar12 = (ulonglong)(byte)(&DAT_140169d38)[(int)uVar6];
  uVar4 = (&switchD_140163cab::switchdataD_140169ad0)[uVar12];
  bVar19 = false;
                    /* WARNING (jumptable): Sanity check requires truncation of jumptable */
                    /* WARNING: Could not find normalized switch variable to match jumptable */
  switch((&DAT_140169d38)[(int)uVar6]) {
  case 0:
    fVar30 = fVar30 * 360.0 + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar30;
    if (360.0 <= fVar30) {
      *(float *)(param_1 + 0x1c) = fVar30 - 360.0;
    }
    uVar6 = (uint)(fVar28 * 8.0 + fVar28 * 8.0);
    uVar12 = (ulonglong)uVar6;
    *(uint *)(param_1 + 0x34) = 8 - uVar6;
    break;
  case 1:
    fVar28 = *(float *)(param_1 + 0x1c) - fVar30 * 720.0;
    *(float *)(param_1 + 0x1c) = fVar28;
    if (fVar28 < 0.0) {
      *(float *)(param_1 + 0x1c) = fVar28 + 360.0;
    }
    fVar30 = fVar30 * *(float *)(param_1 + 0x20);
    goto LAB_14016586c;
  case 2:
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30 * 0.1;
    fVar30 = fVar30 + *(float *)(param_1 + 0x24);
    *(float *)(param_1 + 0x24) = fVar30;
    if (fVar30 <= 0.5) break;
    fVar30 = fVar30 - 0.5;
    goto LAB_140165877;
  case 3:
    *(float *)(param_1 + 0x18) = fVar30 * 50.0 + *(float *)(param_1 + 0x18);
    goto LAB_140167cfa;
  case 4:
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30 / 3.0;
    fVar30 = fVar30 * *(float *)(param_1 + 0x24) + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar30;
    if (fVar30 < 0.0) {
      *(float *)(param_1 + 0x1c) = fVar30 + 360.0;
    }
    if (360.0 <= *(float *)(param_1 + 0x1c)) {
      *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) - 360.0;
    }
    goto LAB_140164cae;
  case 5:
    if (0.1 <= fVar28) {
      *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    }
    else {
      *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30 * 5.0;
    }
    fVar30 = fVar30 * 5.0;
    goto LAB_140165871;
  case 6:
    fVar28 = fVar30 * *(float *)(param_1 + 0x20) + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar28;
    if (fVar28 < 0.0) {
      *(float *)(param_1 + 0x1c) = fVar28 + 360.0;
    }
    if (360.0 <= *(float *)(param_1 + 0x1c)) {
      *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) - 360.0;
    }
    fVar28 = (float)FUN_1402cfcd0((*(float *)(param_1 + 0x1c) * 3.14159) / 180.0);
    *(float *)(param_1 + 0x14) = fVar28 * 60.0;
    uVar12 = FUN_1402d0260((*(float *)(param_1 + 0x1c) * 3.14159) / 180.0);
    *(float *)(param_1 + 0x18) = extraout_XMM0_Da_20 * 60.0;
  case 0xb:
    fVar28 = 0.1;
LAB_140163fe3:
    fVar30 = *(float *)(param_1 + 0x24) - fVar30;
    *(float *)(param_1 + 0x24) = fVar30;
    bVar19 = fVar28 == fVar30;
    bVar18 = fVar28 < fVar30;
    goto LAB_140163ff7;
  case 7:
    goto switchD_140163cab_caseD_7;
  case 8:
    fVar28 = *(float *)(param_1 + 0x1c) - fVar30 * 720.0;
    *(float *)(param_1 + 0x1c) = fVar28;
    if (fVar28 < 0.0) {
      *(float *)(param_1 + 0x1c) = fVar28 + 360.0;
    }
    fVar28 = *(float *)(param_1 + 0x24) - fVar30;
    *(float *)(param_1 + 0x24) = fVar28;
    if (fVar28 <= 0.0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    *(float *)(param_1 + 0x14) = (1.0 - fVar30) * *(float *)(param_1 + 0x14);
    fVar30 = (1.0 - fVar30) * *(float *)(param_1 + 0x18);
    goto LAB_140167fd1;
  case 9:
    fVar30 = fVar30 * 5.0;
  case 0x61:
switchD_140163cab_caseD_61:
    fVar28 = *(float *)(param_1 + 0x24) - fVar30;
LAB_140169a7f:
    *(float *)(param_1 + 0x24) = fVar28;
    break;
  case 10:
    *(float *)(param_1 + 0x1c) = fVar30 * 360.0 + *(float *)(param_1 + 0x1c);
    fVar28 = *(float *)(param_1 + 0x20) - fVar30 * 6.0;
    *(float *)(param_1 + 0x20) = fVar28;
    goto LAB_140167c83;
  case 0xc:
    fVar28 = *(float *)(param_1 + 0x24);
    uVar32 = FUN_1401b4b64();
    lVar7 = FUN_1402564a0(uVar32,(int)fVar28);
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    *(float *)(param_1 + 0x20) = fVar30 * 80.0 + *(float *)(param_1 + 0x20);
    uVar12 = 0;
    if (lVar7 != 0) {
      fVar28 = *(float *)(lVar7 + 0x10);
      fVar20 = *(float *)(lVar7 + 0x14);
      fVar31 = *(float *)(lVar7 + 8);
      fVar1 = *(float *)(lVar7 + 0xc);
      fVar27 = 1.0 - *(float *)(param_1 + 0x28) * 0.5;
      fVar2 = *(float *)(param_1 + 0x2c);
      fVar3 = *(float *)(param_1 + 0x30);
      fVar30 = (fVar27 + 1.0) * fVar30 * 360.0 + *(float *)(param_1 + 0x1c);
      *(float *)(param_1 + 0x1c) = fVar30;
      if (360.0 < fVar30) {
        *(float *)(param_1 + 0x1c) = fVar30 - 360.0;
      }
      fVar29 = (0.5 - ABS(fVar27 - 0.5)) * 90.0;
      fVar30 = (float)FUN_1402cfcd0();
      *(float *)(param_1 + 0xc) =
           fVar30 * fVar29 + (1.0 - fVar27) * fVar2 + (fVar28 * 0.5 + fVar31) * fVar27;
      uVar12 = FUN_1402d0260();
      *(float *)(param_1 + 0x10) =
           extraout_XMM0_Da_27 * fVar29 + (1.0 - fVar27) * fVar3 + (fVar20 * 0.5 + fVar1) * fVar27;
      break;
    }
    goto LAB_140163ed3;
  case 0xd:
    fVar28 = (float)FUN_140091658(0x5dc,(int)(fVar28 * 1000.0));
    *(float *)(param_1 + 0x20) = fVar28;
    if (fVar28 == 0.0) {
      *(undefined4 *)(param_1 + 0x20) = 0x3c23d70a;
    }
    *(float *)(param_1 + 0x24) = fVar30 + *(float *)(param_1 + 0x24);
    local_e0 = *(float *)(param_1 + 0xc);
    local_dc = *(float *)(param_1 + 0x10);
    uVar32 = FUN_1401b4b64();
    uVar8 = FUN_140256764(uVar32,&local_e0);
    uVar12 = uVar8;
    if ((uVar8 == 0) || (*(int *)(param_1 + 8) == 0x10f)) break;
    if (*(int *)(param_1 + 8) == 0xdc) {
      uVar12 = FUN_140246c90();
      break;
    }
    if ((*(int *)(param_1 + 8) == 0x11) &&
       (uVar12 = (ulonglong)*(uint *)(param_1 + 0x38),
       *(uint *)(uVar8 + 0x48) == *(uint *)(param_1 + 0x38))) break;
    goto LAB_140163d69;
  case 0xe:
    fVar30 = fVar30 * 10.0;
    goto LAB_140167cfa;
  case 0xf:
    *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) - fVar30 * 720.0;
    if (0.02 < fVar28) {
      uVar21 = FUN_14008c478();
      *(undefined4 *)(param_1 + 0x20) = uVar21;
    }
    if (*(float *)(param_1 + 0x1c) < 0.0) {
      *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) + 360.0;
    }
    uVar12 = FUN_14008e514(param_1 + 0x14);
    if (*(int *)(param_1 + 0x34) != 0) break;
    fVar30 = *(float *)(param_1 + 0x18) - fVar30 * 30.0;
    goto LAB_1401653f6;
  case 0x10:
    goto switchD_140163cab_caseD_10;
  case 0x11:
    if (0 < *(int *)(param_1 + 0x34)) {
      uVar12 = (ulonglong)(uint)(int)(fVar30 * 1000.0);
      *(int *)(param_1 + 0x34) = *(int *)(param_1 + 0x34) - (int)(fVar30 * 1000.0);
      goto LAB_140163df7;
    }
    FUN_14008e514(param_1 + 0x14,iVar15,fVar30 * 10.0);
    uVar12 = FUN_14008e514(param_1 + 0x18);
    if (*(float *)(param_1 + 0x28) <= 0.5) {
      *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30;
      DAT_14040b1bc = DAT_14040b1bc + 129979.0;
      if (*(float *)(param_1 + 0x20) <= 0.0 && *(float *)(param_1 + 0x20) != 0.0) {
        *(undefined4 *)(param_1 + 0x28) = 0;
      }
      fVar28 = *(float *)(param_1 + 0x24) - fVar30;
    }
    else {
      DAT_14040b1b8 = DAT_14040b1b8 + 1;
      *(float *)(param_1 + 0x20) = fVar30 + *(float *)(param_1 + 0x20);
      DAT_14040b1bc = DAT_14040b1bc + 260517.0;
      if (1.0 < *(float *)(param_1 + 0x20)) {
        *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
      }
      fVar28 = fVar30 + fVar30 + *(float *)(param_1 + 0x24);
    }
    *(float *)(param_1 + 0x1c) = fVar30 * 180.0 + *(float *)(param_1 + 0x1c);
    goto LAB_140169a7f;
  case 0x12:
    fVar28 = *(float *)(param_1 + 0x20) - fVar30 / 3.0;
    *(float *)(param_1 + 0x20) = fVar28;
    if (fVar28 <= 0.0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    goto LAB_140167e9e;
  case 0x13:
    FUN_14008e514(param_1 + 0x14,iVar15,fVar30 * 10.0);
    pfVar10 = (float *)(param_1 + 0x18);
    FUN_14008e514(pfVar10);
    *pfVar10 = fVar30 * 60.0 + *pfVar10;
    uVar12 = FUN_14008c478();
    fVar28 = extraout_XMM0_Da_17 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x20) = fVar28;
    fVar28 = fVar28 * fVar30 + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar28;
    if (360.0 <= fVar28) {
      do {
        fVar28 = fVar28 + -360.0;
      } while (360.0 <= fVar28);
      *(float *)(param_1 + 0x1c) = fVar28;
    }
    fVar28 = *(float *)(param_1 + 0x1c);
    if (fVar28 < 0.0) {
      do {
        fVar28 = fVar28 + 360.0;
      } while (fVar28 < 0.0);
      *(float *)(param_1 + 0x1c) = fVar28;
    }
    fVar30 = fVar30 * 0.5;
    goto LAB_1401662a0;
  case 0x14:
    fVar20 = *(float *)(param_1 + 0x20) - (fVar30 + fVar30);
    goto LAB_140165524;
  case 0x15:
    fVar28 = *(float *)(param_1 + 0x24) - (fVar30 + fVar30);
    *(float *)(param_1 + 0x24) = fVar28;
    goto LAB_140163f43;
  case 0x16:
    fVar28 = *(float *)(param_1 + 0x24) - fVar30 * 0.25;
    *(float *)(param_1 + 0x24) = fVar28;
    if (fVar28 <= 0.0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    fVar30 = fVar30 * 200.0;
    goto LAB_140163f56;
  case 0x17:
    fVar28 = *(float *)(param_1 + 0x24) - fVar30 * 0.5;
    *(float *)(param_1 + 0x24) = fVar28;
    if (fVar28 < 0.2) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    *(float *)(param_1 + 0x10) = fVar30 * *(float *)(param_1 + 0x18) + *(float *)(param_1 + 0x10);
    fVar28 = fVar30 * *(float *)(param_1 + 0x20) + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar28;
    *(float *)(param_1 + 0x20) = fVar30 * 360.0 + *(float *)(param_1 + 0x20);
    if (360.0 < fVar28) {
      do {
        fVar28 = fVar28 + -360.0;
      } while (360.0 < fVar28);
      *(float *)(param_1 + 0x1c) = fVar28;
    }
    uVar12 = FUN_1402cfcd0((*(float *)(param_1 + 0x1c) * 3.1415927) / 180.0);
    fVar30 = extraout_XMM0_Da_14 * (1.0 - *(float *)(param_1 + 0x24)) * 20.0;
    goto LAB_14016752b;
  case 0x18:
    if (0.25 < fVar28) break;
    *(undefined8 *)(param_1 + 0x14) = 0;
    *(undefined4 *)(param_1 + 0x34) = 1;
    DAT_14040b1bc = DAT_14040b1bc + 192438.0;
    *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar30 * 4.0;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x5b;
    uVar12 = FUN_14008c478();
    fVar30 = extraout_XMM0_Da_25;
    goto LAB_140163dd5;
  case 0x19:
    fVar28 = *(float *)(param_1 + 0x24) - fVar30 * 0.5;
    *(float *)(param_1 + 0x24) = fVar28;
    if (fVar28 < 0.2) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    *(float *)(param_1 + 0x14) = fVar30 * *(float *)(param_1 + 0x20) + *(float *)(param_1 + 0x14);
    *(float *)(param_1 + 0x18) = *(float *)(param_1 + 0x18) - fVar30 * 10.0;
    uVar12 = FUN_14008c478();
    fVar30 = extraout_XMM0_Da_16 * fVar30 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x20) = fVar30;
    if (-20.0 <= fVar30) {
      if (20.0 < fVar30) {
        *(undefined4 *)(param_1 + 0x20) = 0x41a00000;
      }
    }
    else {
      *(undefined4 *)(param_1 + 0x20) = 0xc1a00000;
    }
    break;
  case 0x1a:
    goto switchD_140163cab_caseD_1a;
  case 0x1b:
    local_e0 = *(float *)(param_1 + 0xc);
    local_dc = *(float *)(param_1 + 0x10);
    uVar32 = FUN_1401b4bb8();
    lVar7 = FUN_14029f384(uVar32,&local_e0);
    uVar12 = 0;
    if ((lVar7 == 0) ||
       (uVar12 = (ulonglong)(*(ushort *)(lVar7 + 8) >> 10),
       ((byte)(*(ushort *)(lVar7 + 8) >> 10) & 1) == 0)) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
switchD_140163cab_caseD_7:
    *(float *)(param_1 + 0x20) = fVar30 * 0.15 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x18) = *(float *)(param_1 + 0x18) - fVar30 * 20.0;
    if (*(float *)(param_1 + 0x24) < *(float *)(param_1 + 0xc) ||
        *(float *)(param_1 + 0x24) == *(float *)(param_1 + 0xc)) {
      fVar30 = *(float *)(param_1 + 0x14) - fVar30 * 12.0;
LAB_140167c42:
      *(float *)(param_1 + 0x14) = fVar30;
    }
    else {
      *(float *)(param_1 + 0x14) = fVar30 * 12.0 + *(float *)(param_1 + 0x14);
    }
    break;
  case 0x1c:
    local_ec = fVar30 * 120.0 + *(float *)(param_1 + 0x18);
    *(float *)(param_1 + 0x18) = local_ec;
    local_e0 = 0.0;
    local_dc = 0.0;
    local_f0 = *(float *)(param_1 + 0x14);
    pfVar10 = &local_e0;
    pfVar14 = &local_f0;
    goto LAB_140163dd0;
  case 0x1d:
    local_e0 = 0.0;
    local_dc = 0.0;
    local_f0 = *(float *)(param_1 + 0x14);
    local_ec = *(float *)(param_1 + 0x18);
    uVar12 = FUN_14008bb6c(&local_f0,&local_e0);
    *(undefined4 *)(param_1 + 0x1c) = extraout_XMM0_Da_12;
    fVar30 = fVar30 * 80.0 + *(float *)(param_1 + 0x18);
    *(float *)(param_1 + 0x18) = fVar30;
    if (0.0 < fVar30) {
      *(undefined4 *)(param_1 + 0x28) = 0;
      local_res8 = local_d0;
      local_b8 = 0xf;
      local_c0 = 0;
      local_d0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(local_d0,"audio/fire_pop.wav",0x12);
      local_e0 = *(float *)(param_1 + 0xc);
      local_dc = *(float *)(param_1 + 0x10);
      uVar32 = FUN_1400a6e70();
      FUN_1401a8bf8(uVar32,&local_e0,local_d0);
      lVar7 = FUN_1401b4b9c();
      FUN_14019a410(lVar7 + 200,1,*(undefined4 *)(param_1 + 0xc),*(undefined4 *)(param_1 + 0x10),0,
                    0x3f800000,0,0);
      iVar15 = *(int *)(param_1 + 0x34);
      lVar7 = 0x20;
      do {
        if (iVar15 == 3) {
          uVar21 = FUN_14008c444(0,3);
          *(undefined4 *)(param_1 + 0x34) = uVar21;
        }
        lVar9 = FUN_1401b4b9c();
        iVar16 = *(int *)(param_1 + 0x34);
        uVar21 = FUN_14008c478();
        FUN_14019a410(lVar9 + 200,0x29,*(undefined4 *)(param_1 + 0xc),
                      *(undefined4 *)(param_1 + 0x10),uVar21,(float)iVar16,0,0);
        lVar7 = lVar7 + -1;
      } while (lVar7 != 0);
      lVar7 = 0x10;
      do {
        if (iVar15 == 3) {
          uVar21 = FUN_14008c444(0,3);
          *(undefined4 *)(param_1 + 0x34) = uVar21;
        }
        lVar9 = FUN_1401b4b9c();
        iVar16 = *(int *)(param_1 + 0x34);
        uVar21 = FUN_14008c478();
        uVar12 = FUN_14019a410(lVar9 + 200,0x29,*(undefined4 *)(param_1 + 0xc),
                               *(undefined4 *)(param_1 + 0x10),uVar21,(float)-iVar16,0,0);
        lVar7 = lVar7 + -1;
      } while (lVar7 != 0);
    }
    break;
  case 0x1e:
    local_e0 = 0.0;
    local_dc = 0.0;
    local_f0 = *(float *)(param_1 + 0x14);
    pfVar10 = (float *)(param_1 + 0x18);
    local_ec = *pfVar10;
    uVar21 = FUN_14008bb6c(&local_f0,&local_e0);
    *(undefined4 *)(param_1 + 0x1c) = uVar21;
    iVar16 = (int)DAT_14040b1b4;
    iVar15 = (int)DAT_14040b1bc;
    DAT_14040b1b8 = DAT_14040b1b8 - (iVar16 + iVar15);
    *pfVar10 = fVar30 * 80.0 + *pfVar10;
    FUN_14008e514(param_1 + 0x14,iVar16 + iVar15,fVar30 * 50.0);
    iVar15 = FUN_1402d3d58();
    if (iVar15 % 100 == 0x5d) {
      DAT_14040b1bc = DAT_14040b1bc + (float)(int)DAT_14040b1b4;
    }
    uVar12 = FUN_14008e514(pfVar10,iVar15 / 100,fVar30 * 50.0);
    DAT_14040b1bc = DAT_14040b1bc + -17757.2;
    fVar28 = *(float *)(param_1 + 0x24) - fVar30 * 0.5;
    *(float *)(param_1 + 0x24) = fVar28;
    fVar30 = *(float *)(param_1 + 0x20) - fVar30 * 0.5;
    *(float *)(param_1 + 0x20) = fVar30;
    if (fVar30 < 0.0) {
      *(undefined4 *)(param_1 + 0x20) = 0;
    }
    goto LAB_140165545;
  case 0x1f:
    if (5.0 <= fVar28) break;
    fVar28 = fVar30 / 5.0;
    fVar30 = fVar30 / 10.0;
    goto LAB_140169865;
  case 0x20:
    goto switchD_140163cab_caseD_20;
  case 0x21:
    if (*(int *)(param_1 + 0x34) == 1) {
      fVar28 = fVar30 * 100.0 + *(float *)(param_1 + 0x24);
    }
    else {
      fVar28 = *(float *)(param_1 + 0x24) - fVar30 * 100.0;
    }
    *(float *)(param_1 + 0x24) = fVar28;
    if (fVar28 < 0.0) {
      *(float *)(param_1 + 0x24) = fVar28 + 360.0;
    }
    if (360.0 <= *(float *)(param_1 + 0x24)) {
      *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - 360.0;
    }
    fVar28 = (float)FUN_1402cfcd0((*(float *)(param_1 + 0x24) * 3.1415927) / 180.0);
    fVar28 = fVar28 * *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x14) = fVar28;
    uVar12 = FUN_1402d0260((*(float *)(param_1 + 0x24) * 3.1415927) / 180.0);
    *(float *)(param_1 + 0x18) = extraout_XMM0_Da_10 * *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x1c) = fVar28 * fVar30 * 8.0 + *(float *)(param_1 + 0x1c);
    break;
  case 0x22:
    fVar28 = fVar30 * 8.0 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x20) = fVar28;
    if ((0.0 < fVar28) && (fVar28 < 5.0)) {
      DAT_14040b1bc = DAT_14040b1bc + 9191.6;
      goto switchD_140163cab_caseD_78;
    }
    if (fVar28 < 5.0) break;
  case 0x77:
    fVar30 = fVar30 + fVar30;
LAB_140166438:
    fVar30 = *(float *)(param_1 + 0x24) - fVar30;
    *(float *)(param_1 + 0x24) = fVar30;
    goto LAB_140165bfb;
  case 0x23:
    *(float *)(param_1 + 0x18) = *(float *)(param_1 + 0x18) - fVar30 * 5.0;
    fVar20 = fVar30 + fVar30 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x20) = fVar20;
    if (1.0 < fVar20) {
      *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    }
    if (1.0 <= fVar28) {
      *(undefined4 *)(param_1 + 0x24) = 0;
    }
    else {
      *(float *)(param_1 + 0x24) = fVar30 + *(float *)(param_1 + 0x24);
      DAT_14040b1bc = DAT_14040b1bc + 141744.0;
      fVar30 = *(float *)(param_1 + 0x24);
      while (0.05 < fVar30) {
        *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - 0.05;
        lVar7 = FUN_1401b4b9c();
        fVar28 = (float)FUN_14008c478();
        fVar30 = *(float *)(param_1 + 0x10);
        fVar20 = (float)FUN_14008c478();
        uVar12 = FUN_14019a410(lVar7 + 200,2,fVar20 + *(float *)(param_1 + 0xc),fVar28 + fVar30,0,
                               0x3f800000,0,0);
        fVar30 = *(float *)(param_1 + 0x24);
      }
    }
    break;
  case 0x24:
    FUN_14008e514(param_1 + 0x14,iVar15,fVar30 * 50.0);
    *(float *)(param_1 + 0x18) = *(float *)(param_1 + 0x18) - fVar30 * 100.0;
    uVar12 = FUN_14008bba4(param_1 + 0x1c);
    fVar28 = fVar30 + fVar30 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x20) = fVar28;
    if (1.0 <= fVar28) {
      do {
        fVar28 = fVar28 + -1.0;
      } while (1.0 <= fVar28);
      *(float *)(param_1 + 0x20) = fVar28;
    }
    fVar30 = fVar30 * 0.2;
    goto LAB_1401662a0;
  case 0x25:
    *(float *)(param_1 + 0x1c) = fVar30 * 720.0 + *(float *)(param_1 + 0x1c);
    fVar20 = *(float *)(param_1 + 0x20) - (fVar30 + fVar30);
    *(float *)(param_1 + 0x20) = fVar20;
    fVar28 = *(float *)(param_1 + 0x24) - fVar30;
    *(float *)(param_1 + 0x24) = fVar28;
    *(float *)(param_1 + 0x18) = fVar30 * 60.0 + *(float *)(param_1 + 0x18);
    if (0.0 <= fVar20) goto LAB_140167c83;
    goto LAB_140167c89;
  case 0x26:
    uVar32 = FUN_1400a6e70();
    lVar7 = FUN_1401a89d8(uVar32);
    iVar15 = *(int *)(lVar7 + 8);
    iVar16 = *(int *)(lVar7 + 0xc);
    fVar28 = (5.0 - *(float *)(param_1 + 0x28)) * 30.0 * fVar30 + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar28;
    if (360.0 <= fVar28) {
      do {
        fVar28 = fVar28 + -360.0;
      } while (360.0 <= fVar28);
      *(float *)(param_1 + 0x1c) = fVar28;
    }
    fVar28 = *(float *)(param_1 + 0x24);
    if (fVar28 < 0.0) {
      if (2.0 < *(float *)(param_1 + 0x28)) {
        *(undefined4 *)(param_1 + 0x28) = 0x40000000;
      }
      fVar28 = 0.0;
    }
    fVar31 = ((float)iVar15 * 32.0 + 0.0) * 0.5;
    fVar20 = (float)FUN_1402cfcd0();
    *(float *)(param_1 + 0xc) = fVar20 * fVar31 * fVar28 + fVar31;
    uVar12 = FUN_1402d0260();
    *(float *)(param_1 + 0x10) = extraout_XMM0_Da_09 * fVar31 * fVar28 + (float)iVar16 * 32.0 * 0.25
    ;
    fVar28 = *(float *)(param_1 + 0x24) - fVar30 / 5.0;
    fVar30 = fVar30 / 3.0;
    goto LAB_1401658d8;
  case 0x27:
    *(float *)(param_1 + 0x1c) = fVar30 * *(float *)(param_1 + 0x24) + *(float *)(param_1 + 0x1c);
    uVar12 = FUN_14008c478();
    *(float *)(param_1 + 0x24) = extraout_XMM0_Da_08 * fVar30 + *(float *)(param_1 + 0x24);
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    if (*(float *)(param_1 + 0x24) <= -360.0 && *(float *)(param_1 + 0x24) != -360.0) {
      *(undefined4 *)(param_1 + 0x24) = 0xc3b40000;
    }
    if (360.0 < *(float *)(param_1 + 0x24)) {
      *(undefined4 *)(param_1 + 0x24) = 0x43b40000;
    }
    if (*(float *)(param_1 + 0x28) <= 1.0) {
      *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30 * 3.0;
    }
    else {
      *(float *)(param_1 + 0x20) = fVar30 * 3.0 + *(float *)(param_1 + 0x20);
    }
    bVar19 = *(float *)(param_1 + 0x20) == 0.0;
    bVar18 = 0.0 < *(float *)(param_1 + 0x20);
    goto LAB_140163ff7;
  case 0x28:
    *(float *)(param_1 + 0x1c) = fVar30 * 720.0 + *(float *)(param_1 + 0x1c);
switchD_140163cab_caseD_20:
    *(float *)(param_1 + 0x20) = fVar30 * 5.0 + *(float *)(param_1 + 0x20);
    fVar30 = *(float *)(param_1 + 0x24) - fVar30 * 2.5;
    *(float *)(param_1 + 0x24) = fVar30;
    if (fVar30 < 0.0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    if (*(float *)(param_1 + 0x28) <= 0.2 && *(float *)(param_1 + 0x28) != 0.2) {
      *(undefined4 *)(param_1 + 0x14) = 0;
      *(undefined4 *)(param_1 + 0x18) = 0xc2700000;
    }
    break;
  case 0x29:
    fVar28 = *(float *)(param_1 + 0x20) - fVar30 * 3.0;
    goto LAB_14016685d;
  case 0x2a:
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30 * 0.25;
    fVar28 = fVar30 + *(float *)(param_1 + 0x24);
    *(float *)(param_1 + 0x24) = fVar28;
    if (1.0 < fVar28) {
      *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    }
    if (*(float *)(param_1 + 0x20) <= 0.0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    *(float *)(param_1 + 0x1c) = fVar30 * 180.0 + *(float *)(param_1 + 0x1c);
    fVar30 = (float)FUN_14008c478(fVar30 * -20.0,fVar30 * 20.0);
    *(float *)(param_1 + 0x14) = fVar30 + *(float *)(param_1 + 0x14);
    uVar12 = FUN_14008c478();
    fVar30 = extraout_XMM0_Da_28;
    goto LAB_1401653f0;
  case 0x2b:
    if (0.0 < *(float *)(param_1 + 0x14)) {
      *(float *)(param_1 + 0x1c) = fVar30 * 720.0 + *(float *)(param_1 + 0x1c);
      DAT_14040b1bc = DAT_14040b1bc + 250850.0;
      if (360.0 <= *(float *)(param_1 + 0x1c)) {
        *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) - 360.0;
      }
      break;
    }
    goto LAB_140164a15;
  case 0x2c:
    *(float *)(param_1 + 0x1c) = fVar30 * *(float *)(param_1 + 0x24) + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30;
    fVar30 = fVar30 * 60.0;
    goto LAB_140163f56;
  case 0x2d:
    *(float *)(param_1 + 0x1c) = fVar30 * 720.0 + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x20) = fVar30 * 5.0 + *(float *)(param_1 + 0x20);
    DAT_14040b1b8 = DAT_14040b1b8 + 0x38;
    if (0.2 < *(float *)(param_1 + 0x28) || *(float *)(param_1 + 0x28) == 0.2) break;
    *(undefined4 *)(param_1 + 0x14) = 0;
    *(undefined4 *)(param_1 + 0x18) = 0xc2700000;
    if (DAT_14040b1bc < 92.2557) {
      uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
    }
    *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar30 * 5.0;
    if (DAT_14040b1bc < 192.609) {
      uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
    }
    goto LAB_140164d33;
  case 0x2e:
    fVar30 = fVar30 * 4.0;
    goto LAB_140165871;
  case 0x2f:
    *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar30;
    goto LAB_140165fd5;
  case 0x30:
    if (fVar28 < 0.2) {
      uVar21 = FUN_14008c478();
      uVar12 = FUN_14015f718(param_1,0x23,*(undefined4 *)(param_1 + 0xc),
                             *(undefined4 *)(param_1 + 0x10),uVar21,0,0,0);
    }
    break;
  case 0x31:
    *(float *)(param_1 + 0x20) = fVar30 * 2.5 + *(float *)(param_1 + 0x20);
    if (((0.7 <= fVar28) || (1.0 < *(float *)(param_1 + 0x24) || *(float *)(param_1 + 0x24) == 1.0))
       || (*(int *)(param_1 + 0x34) < 1)) break;
    *(undefined4 *)(param_1 + 0x24) = 0x40000000;
    fVar30 = (float)FUN_14008c478();
    fVar28 = (float)FUN_1402cfcd0();
    fVar20 = fVar28 * fVar30 + *(float *)(param_1 + 0xc);
    fVar28 = (float)FUN_1402d0260();
    fVar28 = fVar28 * fVar30 + *(float *)(param_1 + 0x10);
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    fVar30 = (float)FUN_14008c478();
    *(float *)(param_1 + 0x1c) = fVar30 + *(float *)(param_1 + 0x1c);
    iVar15 = FUN_14008c41c(5);
    if (iVar15 == 0) {
      local_res8 = local_d0;
      local_b8 = 0xf;
      local_c0 = 0;
      local_d0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(local_d0,"audio/firework1.wav",0x13);
LAB_140165d59:
      local_e0 = fVar20;
      local_dc = fVar28;
      uVar32 = FUN_1400a6e70();
      FUN_1401a8bf8(uVar32,&local_e0,local_d0);
    }
    else if (iVar15 == 1) {
      local_res8 = local_d0;
      local_b8 = 0xf;
      local_c0 = 0;
      local_d0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(local_d0,"audio/firework2.wav",0x13);
      goto LAB_140165d59;
    }
    lVar7 = FUN_1401b4b9c();
    uVar12 = FUN_14019a410(lVar7 + 200,0x48,fVar20,fVar28,*(undefined4 *)(param_1 + 0x1c),
                           (float)*(int *)(param_1 + 0x34) - 1.0,0,0);
    if (DAT_14040b1bc < 161.368) {
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
      uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
    }
    break;
  case 0x32:
    goto switchD_140163cab_caseD_32;
  case 0x33:
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30;
    fVar30 = fVar30 * 0.5;
LAB_140167e9e:
    fVar30 = fVar30 * *(float *)(param_1 + 0x24) + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar30;
    if (fVar30 < 0.0) {
      *(float *)(param_1 + 0x1c) = fVar30 + 360.0;
    }
LAB_140167ec9:
    if (*(float *)(param_1 + 0x1c) < 360.0) break;
    fVar30 = *(float *)(param_1 + 0x1c) - 360.0;
    goto LAB_140163dd5;
  case 0x34:
    if (0.5 <= fVar28) break;
    fVar30 = fVar30 + fVar30;
    fVar28 = *(float *)(param_1 + 0x20);
    goto LAB_1401677b9;
  case 0x35:
    fVar28 = fVar30 * *(float *)(param_1 + 0x24) + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar28;
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30;
    if (fVar28 < 0.0) {
      *(float *)(param_1 + 0x1c) = fVar28 + 360.0;
    }
    if (360.0 <= *(float *)(param_1 + 0x1c)) {
      *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) - 360.0;
    }
    if (*(float *)(param_1 + 0x20) <= 0.0 && *(float *)(param_1 + 0x20) != 0.0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    fVar30 = fVar30 * 20.0;
LAB_140165fd5:
    FUN_14008e514(param_1 + 0x14,iVar15,fVar30);
    uVar12 = FUN_14008e514(param_1 + 0x18);
    break;
  case 0x36:
    fVar30 = fVar30 * 0.5;
    goto LAB_140165bea;
  case 0x37:
    *(float *)(param_1 + 0x1c) = fVar30 * 360.0 + *(float *)(param_1 + 0x1c);
    fVar28 = *(float *)(param_1 + 0x20) - (fVar30 + fVar30);
    *(float *)(param_1 + 0x20) = fVar28;
    fVar30 = fVar30 * 0.5;
LAB_1401677b9:
    fVar30 = *(float *)(param_1 + 0x24) - fVar30;
    *(float *)(param_1 + 0x24) = fVar30;
    if (fVar28 <= 0.0) goto LAB_140163ed3;
    goto LAB_140163ec9;
  case 0x38:
    *(float *)(param_1 + 0x1c) = fVar30 * 720.0 + *(float *)(param_1 + 0x1c);
    fVar30 = fVar30 * 160.0;
    goto LAB_140163f56;
  case 0x39:
    local_ec = fVar30 * 100.0;
    goto LAB_1401673ae;
  case 0x3a:
    uVar32 = FUN_1401b4b64();
    lVar7 = FUN_1402564a0(uVar32,*(undefined4 *)(param_1 + 0x38));
    if (lVar7 == 0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
      uVar12 = 0;
LAB_14016948d:
      iVar15 = *(int *)(param_1 + 0x34);
    }
    else {
      fVar28 = *(float *)(lVar7 + 0x14);
      fVar20 = *(float *)(lVar7 + 0xc);
      *(float *)(param_1 + 0xc) =
           (*(float *)(lVar7 + 0x10) * 0.5 + *(float *)(lVar7 + 8) + 8.0) -
           (float)((uint)*(byte *)(lVar7 + 0x131) << 4);
      DAT_14040b1b8 = DAT_14040b1b8 + 1;
      fVar28 = (fVar28 * 0.5 + fVar20) - 5.0;
      *(float *)(param_1 + 0x10) = fVar28;
      uVar6 = (uint)*(byte *)(lVar7 + 0x131) * -2 + 1;
      uVar12 = (ulonglong)uVar6;
      *(float *)(param_1 + 0xc) =
           (float)(int)uVar6 * *(float *)(lVar7 + 0x1704) + *(float *)(param_1 + 0xc);
      *(float *)(param_1 + 0x10) = fVar28 + *(float *)(lVar7 + 0x1708);
      iVar15 = *(int *)(param_1 + 0x34);
      if (0 < iVar15) {
        uVar12 = (ulonglong)CONCAT31((int3)(uVar6 >> 8),-*(char *)(lVar7 + 0x131));
        *(uint *)(param_1 + 0x34) = (*(char *)(lVar7 + 0x131) != '\0') + 1;
        goto LAB_14016948d;
      }
    }
    if (iVar15 == 0) {
      *(float *)(param_1 + 0x20) = fVar30 * 0.5 + *(float *)(param_1 + 0x20);
      if (0.0 < *(float *)(param_1 + 0x28)) {
        return uVar12;
      }
      local_res8 = local_d0;
      uVar32 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
               basic_string<char,std::char_traits<char>,std::allocator<char>_>
                         (local_d0,"audio/pop.wav");
      local_e0 = *(float *)(param_1 + 0xc);
      local_dc = *(float *)(param_1 + 0x10);
      uVar11 = FUN_1400a6e70();
      FUN_1401a8bf8(uVar11,&local_e0,uVar32);
      *(undefined4 *)(param_1 + 0x34) = 1;
      *(undefined4 *)(param_1 + 0x28) = 0x41000000;
      *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
      *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
      iVar15 = FUN_1402d3d58();
      uVar12 = (longlong)iVar15 * 0x51eb851f & 0xffffffff;
      if (iVar15 % 100 == 0x35) {
        DAT_14040b1bc = DAT_14040b1bc + (float)(int)DAT_14040b1b4;
        uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
      }
      break;
    }
    fVar30 = fVar30 * 0.125;
    goto switchD_140163cab_caseD_61;
  case 0x3b:
    fVar30 = *(float *)(param_1 + 0x2c) - fVar30;
    *(float *)(param_1 + 0x2c) = fVar30;
    if (fVar30 <= 0.0) {
      *(float *)(param_1 + 0x2c) = fVar30 + 0.05;
      lVar7 = FUN_1401b4b9c();
      FUN_14019a410(lVar7 + 200,0x55,*(undefined4 *)(param_1 + 0xc),*(undefined4 *)(param_1 + 0x10),
                    0,0,0,0,uVar32);
    }
    local_e0 = *(float *)(param_1 + 0xc);
    local_dc = *(float *)(param_1 + 0x10);
    local_f0 = *(float *)(param_1 + 0x20);
    local_ec = *(float *)(param_1 + 0x24);
    auVar24._0_8_ = FUN_14008bb6c(&local_f0,&local_e0);
    auVar24._8_8_ = extraout_XMM0_Qb_00;
    if (DAT_14040b1bc < 193.988) {
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
    }
    while (auVar24._0_4_ < 0.0) {
      auVar24._0_4_ = auVar24._0_4_ + 360.0;
    }
    while (360.0 <= auVar24._0_4_) {
      auVar24._0_4_ = auVar24._0_4_ + -360.0;
    }
    DAT_14040b1bc = DAT_14040b1bc + 151008.0 + 132695.0;
    pfVar10 = (float *)(param_1 + 0x1c);
    FUN_14008bba4(pfVar10);
    uVar12 = (ulonglong)(uint)(int)DAT_14040b1bc;
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    fVar30 = *(float *)(param_1 + 0x28);
    if (0.0 < fVar30) {
      local_res8 = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)
                    (param_1 + 0x20);
      local_res10 = *(undefined4 *)(param_1 + 0xc);
      local_res14 = *(undefined4 *)(param_1 + 0x10);
      fVar28 = (float)FUN_14000ec0c(&local_res10,&local_res8);
      fVar28 = (1.0 / fVar30) * fVar28;
      fVar30 = (float)FUN_1402cfcd0((*pfVar10 * 3.14159) / 180.0);
      *(float *)(param_1 + 0x14) = fVar30 * fVar28;
      uVar12 = FUN_1402d0260((*pfVar10 * 3.14159) / 180.0);
      *(float *)(param_1 + 0x18) = extraout_XMM0_Da_07 * fVar28;
    }
    if (*(float *)(param_1 + 0x28) <= 0.1 && *(float *)(param_1 + 0x28) != 0.1) {
      *(undefined4 *)(param_1 + 0x28) = 0;
      *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(param_1 + 0x20);
      *(undefined4 *)(param_1 + 0x10) = *(undefined4 *)(param_1 + 0x24);
      local_res8 = local_d0;
      local_b8 = 0xf;
      local_c0 = 0;
      local_d0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(local_d0,"audio/boom.wav",0xe);
      local_e0 = *(float *)(param_1 + 0xc);
      local_dc = *(float *)(param_1 + 0x10);
      uVar32 = FUN_1400a6e70();
      FUN_1401a8bf8(uVar32,&local_e0,local_d0);
      lVar7 = 2;
      do {
        lVar9 = FUN_1401b4b9c();
        uVar21 = FUN_14008c478();
        fVar28 = (float)FUN_14008c478();
        fVar30 = *(float *)(param_1 + 0x10);
        fVar20 = (float)FUN_14008c478();
        uVar12 = FUN_14019a410(lVar9 + 200,0x56,fVar20 + *(float *)(param_1 + 0xc),fVar28 + fVar30,
                               uVar21,0x40000000,0,0);
        lVar7 = lVar7 + -1;
      } while (lVar7 != 0);
    }
    break;
  case 0x3c:
    fVar20 = fVar30 * 360.0 + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar20;
    if (360.0 <= fVar20) {
      *(float *)(param_1 + 0x1c) = fVar20 - 360.0;
    }
    uVar12 = (ulonglong)(uint)(int)(fVar28 * 8.0);
    *(int *)(param_1 + 0x34) = 8 - (int)(fVar28 * 8.0);
    fVar30 = fVar30 * 0.5;
    fVar28 = *(float *)(param_1 + 0x24) - fVar30;
LAB_1401658d8:
    *(float *)(param_1 + 0x20) = fVar30 + *(float *)(param_1 + 0x20);
    goto LAB_140169a7f;
  case 0x3d:
    *(float *)(param_1 + 0x20) = fVar30 * 5.0 + *(float *)(param_1 + 0x20);
    DAT_14040b1bc = DAT_14040b1bc + 2.0;
    if (((0.2 < *(float *)(param_1 + 0x28) || *(float *)(param_1 + 0x28) == 0.2) ||
        (1.0 < *(float *)(param_1 + 0x24) || *(float *)(param_1 + 0x24) == 1.0)) ||
       (*(int *)(param_1 + 0x34) < 1)) break;
    DAT_14040b1bc = DAT_14040b1bc + 5.0;
    *(undefined4 *)(param_1 + 0x24) = 0x40000000;
    fVar30 = (float)FUN_14008c478();
    fVar28 = (float)FUN_1402cfcd0();
    fVar20 = fVar28 * fVar30 + *(float *)(param_1 + 0xc);
    fVar28 = (float)FUN_1402d0260();
    fVar28 = fVar28 * fVar30 + *(float *)(param_1 + 0x10);
    fVar30 = (float)FUN_14008c478();
    *(float *)(param_1 + 0x1c) = fVar30 + *(float *)(param_1 + 0x1c);
    iVar15 = FUN_14008c41c(4);
    if (iVar15 == 0) {
      local_res8 = local_d0;
      local_b8 = 0xf;
      local_c0 = 0;
      local_d0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(local_d0,"audio/firework1.wav",0x13);
LAB_140165f54:
      local_e0 = fVar20;
      local_dc = fVar28;
      uVar11 = FUN_1400a6e70();
      FUN_1401a8bf8(uVar11,&local_e0,local_d0);
    }
    else if (iVar15 == 1) {
      local_res8 = local_d0;
      local_b8 = 0xf;
      local_c0 = 0;
      local_d0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
      FUN_140004e60(local_d0,"audio/firework2.wav",0x13);
      goto LAB_140165f54;
    }
    lVar7 = FUN_1401b4b9c();
    fVar31 = (float)*(int *)(param_1 + 0x34) - 1.0;
    fVar30 = *(float *)(param_1 + 0x1c);
    uVar11 = 0x56;
    goto LAB_140165fba;
  case 0x3e:
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - (fVar30 + fVar30);
    fVar30 = fVar30 * 2.5;
    goto LAB_140166438;
  case 0x3f:
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30;
LAB_14016586c:
    fVar30 = fVar30 + fVar30;
    goto LAB_140165871;
  case 0x40:
    *(float *)(param_1 + 0x20) = fVar30 * 5.0 + *(float *)(param_1 + 0x20);
    DAT_14040b1bc = DAT_14040b1bc + 163101.0;
    if (*(float *)(param_1 + 0x24) <= 0.0 && *(float *)(param_1 + 0x24) != 0.0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    if (0.2 < *(float *)(param_1 + 0x28) || *(float *)(param_1 + 0x28) == 0.2) break;
    *(undefined4 *)(param_1 + 0x28) = 0;
    lVar7 = FUN_1401b4b9c();
    fVar30 = (float)FUN_14008c478();
    fVar31 = 30.0;
    fVar28 = *(float *)(param_1 + 0x10);
    fVar20 = *(float *)(param_1 + 0xc);
    uVar11 = 0x57;
    goto LAB_140165fba;
  case 0x41:
    fVar28 = fVar30 / 3.0 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x20) = fVar28;
    if (1.0 < fVar28) {
      *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    }
    fVar28 = fVar30 * *(float *)(param_1 + 0x24) + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar28;
    if (fVar28 < -90.0) {
      DAT_14040b1b8 = DAT_14040b1b8 + 1;
      *(undefined4 *)(param_1 + 0x1c) = 0xc2b40000;
      if (*(float *)(param_1 + 0x24) <= 0.0 && *(float *)(param_1 + 0x24) != 0.0) {
        *(undefined4 *)(param_1 + 0x24) = 0;
      }
    }
    if (90.0 < *(float *)(param_1 + 0x1c)) {
      DAT_14040b1b8 = DAT_14040b1b8 + 0x1c;
      *(undefined4 *)(param_1 + 0x1c) = 0x42b40000;
      if (0.0 < *(float *)(param_1 + 0x24)) {
        *(undefined4 *)(param_1 + 0x24) = 0;
      }
    }
    if (0.0 < *(float *)(param_1 + 0x1c) || *(float *)(param_1 + 0x1c) == 0.0) {
      fVar28 = *(float *)(param_1 + 0x24) - fVar30 * 160.0;
    }
    else {
      fVar28 = fVar30 * 160.0 + *(float *)(param_1 + 0x24);
    }
    *(float *)(param_1 + 0x24) = fVar28;
    fVar28 = (float)FUN_14008c478(fVar30 * -20.0,fVar30 * 20.0);
    *(float *)(param_1 + 0x24) = fVar28 + *(float *)(param_1 + 0x24);
    pfVar10 = (float *)(param_1 + 0x14);
    if ((*pfVar10 < -40.0) || (40.0 < *pfVar10)) {
      FUN_1401b4b80();
      FUN_14008e514(pfVar10);
    }
    pfVar14 = (float *)(param_1 + 0x18);
    if (*pfVar14 <= 0.0 && *pfVar14 != 0.0) {
      FUN_1401b4b80();
      FUN_14008e514(pfVar14);
    }
    uVar12 = FUN_14008c478(fVar30 * -30.0,fVar30 * 30.0);
    *pfVar10 = extraout_XMM0_Da_06 + *pfVar10;
    *pfVar14 = fVar30 * 5.0 + *pfVar14;
    break;
  case 0x42:
    *(float *)(param_1 + 0x1c) = fVar30 * 360.0 + *(float *)(param_1 + 0x1c);
    fVar28 = fVar30 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x20) = fVar28;
    if (1.0 < fVar28) {
      *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    }
switchD_140163cab_caseD_32:
    fVar30 = fVar30 * 80.0 + *(float *)(param_1 + 0x18);
    *(float *)(param_1 + 0x18) = fVar30;
    if (0.0 < fVar30) {
      *(undefined4 *)(param_1 + 0x28) = 0;
      if (iVar15 == 0x49) {
        lVar7 = FUN_1401b4b9c();
        *(undefined4 *)(*(longlong *)(lVar7 + 0xb8) + 0x24) = 0x3f800000;
        if (DAT_14040b1bc < 77.8197) {
          DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
        }
        local_res8 = local_d0;
        local_c0 = 0;
        local_b8 = 0;
        std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                  (local_d0,false,0);
        FUN_140004e60(local_d0,"audio/bigboom.wav",0x11);
        local_e0 = *(float *)(param_1 + 0xc);
        local_dc = *(float *)(param_1 + 0x10);
        uVar32 = FUN_1400a6e70();
        FUN_1401a8bf8(uVar32,&local_e0,local_d0);
        DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
        lVar7 = FUN_1401b4b9c();
        FUN_14019a410(lVar7 + 200,1,*(undefined4 *)(param_1 + 0xc),*(undefined4 *)(param_1 + 0x10),0
                      ,0x3f800000,0,0);
        DAT_14040b1b8 = DAT_14040b1b8 + 0x59;
        lVar7 = 0x20;
        do {
          DAT_14040b1bc = DAT_14040b1bc + 2.0;
          lVar9 = FUN_1401b4b9c();
          uVar21 = FUN_14008c478();
          FUN_14019a410(lVar9 + 200,0x48,*(undefined4 *)(param_1 + 0xc),
                        *(undefined4 *)(param_1 + 0x10),uVar21,0x41400000,0,0);
          iVar15 = FUN_14008c444(0,3);
          lVar9 = FUN_1401b4b9c();
          uVar21 = FUN_14008c478();
          FUN_14019a410(lVar9 + 200,0x29,*(undefined4 *)(param_1 + 0xc),
                        *(undefined4 *)(param_1 + 0x10),uVar21,(float)iVar15,0,0);
          lVar7 = lVar7 + -1;
        } while (lVar7 != 0);
        lVar7 = 0x10;
        do {
          lVar9 = FUN_1401b4b9c();
          uVar21 = FUN_14008c478();
          uVar12 = FUN_14019a410(lVar9 + 200,0x48,*(undefined4 *)(param_1 + 0xc),
                                 *(undefined4 *)(param_1 + 0x10),uVar21,0x40c00000,0,0);
          lVar7 = lVar7 + -1;
        } while (lVar7 != 0);
      }
      else {
        local_res8 = local_d0;
        local_c0 = 0;
        local_b8 = 0;
        if (iVar15 == 0x5c) {
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                    (local_d0,false,0);
          FUN_140004e60(local_d0,"audio/fire_pop.wav",0x12);
          local_e0 = *(float *)(param_1 + 0xc);
          local_dc = *(float *)(param_1 + 0x10);
          uVar32 = FUN_1400a6e70();
          FUN_1401a8bf8(uVar32,&local_e0,local_d0);
          lVar7 = FUN_1401b4b9c();
          FUN_14019a410(lVar7 + 200,1,*(undefined4 *)(param_1 + 0xc),*(undefined4 *)(param_1 + 0x10)
                        ,0,0x3f800000,0,0);
          lVar7 = FUN_1400a6e18();
          iVar15 = 10 - (int)(*(float *)(lVar7 + 0x1320) * -54.0);
          if (0 < iVar15) {
            do {
              lVar7 = FUN_1401b4b80();
              fVar30 = *(float *)(lVar7 + 0x30);
              lVar7 = FUN_1401b4b9c();
              fVar28 = (float)FUN_14008c478();
              FUN_14019a410(lVar7 + 200,0x5b,*(undefined4 *)(param_1 + 0xc),
                            *(undefined4 *)(param_1 + 0x10),
                            (float)(iVar16 - iVar15 / 2) * (fVar30 / ((float)iVar15 * 0.75)),
                            fVar28 + 6.0,0,0);
              iVar16 = iVar16 + 1;
            } while (iVar16 < iVar15);
          }
          lVar7 = 4;
          do {
            lVar9 = FUN_1401b4b9c();
            fVar30 = (float)FUN_14008c478();
            uVar12 = FUN_14019a410(lVar9 + 200,0x5b,*(undefined4 *)(param_1 + 0xc),
                                   *(undefined4 *)(param_1 + 0x10),0,fVar30 + 6.0,0,0);
            lVar7 = lVar7 + -1;
          } while (lVar7 != 0);
          DAT_14040b1bc = DAT_14040b1bc + 3.0;
        }
        else {
          std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::_Tidy
                    (local_d0,false,0);
          FUN_140004e60(local_d0,"audio/fire_pop.wav",0x12);
          local_e0 = *(float *)(param_1 + 0xc);
          local_dc = *(float *)(param_1 + 0x10);
          uVar32 = FUN_1400a6e70();
          FUN_1401a8bf8(uVar32,&local_e0,local_d0);
          lVar7 = FUN_1401b4b9c();
          FUN_14019a410(lVar7 + 200,1,*(undefined4 *)(param_1 + 0xc),*(undefined4 *)(param_1 + 0x10)
                        ,0,0x3f800000,0,0);
          lVar7 = FUN_1400a6e18();
          iVar15 = 10 - (int)(*(float *)(lVar7 + 0x1320) * -22.0);
          if (0 < iVar15) {
            do {
              lVar7 = FUN_1401b4b80();
              fVar30 = *(float *)(lVar7 + 0x30);
              lVar7 = FUN_1401b4b9c();
              fVar28 = (float)FUN_14008c478();
              FUN_14019a410(lVar7 + 200,0x87,*(undefined4 *)(param_1 + 0xc),
                            *(undefined4 *)(param_1 + 0x10),
                            (float)(iVar16 - iVar15 / 2) * (fVar30 / ((float)iVar15 * 0.75)),
                            fVar28 + 6.0,0,0);
              iVar16 = iVar16 + 1;
            } while (iVar16 < iVar15);
          }
          lVar7 = 4;
          do {
            lVar9 = FUN_1401b4b9c();
            fVar30 = (float)FUN_14008c478();
            uVar12 = FUN_14019a410(lVar9 + 200,0x87,*(undefined4 *)(param_1 + 0xc),
                                   *(undefined4 *)(param_1 + 0x10),0,fVar30 + 6.0,0,0);
            lVar7 = lVar7 + -1;
          } while (lVar7 != 0);
        }
      }
    }
    break;
  case 0x43:
    fVar28 = *(float *)(param_1 + 0x20) - fVar30;
LAB_14016685d:
    *(float *)(param_1 + 0x20) = fVar28;
    fVar30 = *(float *)(param_1 + 0x24) - fVar30 * 1.5;
    *(float *)(param_1 + 0x24) = fVar30;
    if (fVar30 < 0.0) goto LAB_140163ed3;
    bVar19 = fVar28 == 0.0;
    bVar18 = 0.0 < fVar28;
    goto LAB_140163ff7;
  case 0x44:
    if (fVar28 <= 0.5) {
      fVar28 = *(float *)(param_1 + 0x20) - (fVar30 + fVar30);
      *(float *)(param_1 + 0x20) = fVar28;
      if (fVar28 < 0.0) {
        *(undefined4 *)(param_1 + 0x28) = 0;
      }
      *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar30;
LAB_140167957:
      if (iVar15 != 0x98) goto LAB_14016795f;
    }
    else {
      DAT_14040b1bc = DAT_14040b1bc + 3.0;
      fVar28 = fVar30 + *(float *)(param_1 + 0x20);
      *(float *)(param_1 + 0x20) = fVar28;
      if (1.0 < fVar28) {
        *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
      }
      fVar28 = fVar30 * 1.5 + *(float *)(param_1 + 0x24);
      *(float *)(param_1 + 0x24) = fVar28;
      if (*(int *)(param_1 + 8) == 0x98) {
        iVar15 = 0x98;
        if (0.5 < fVar28) {
          *(undefined4 *)(param_1 + 0x24) = 0x3f000000;
        }
        goto LAB_140167957;
      }
LAB_14016795f:
      DAT_14040b1bc = DAT_14040b1bc + 7.0;
      uVar32 = FUN_1401b4b64();
      lVar7 = FUN_1402564a0(uVar32,*(undefined4 *)(param_1 + 0x38));
      DAT_14040b1b8 = DAT_14040b1b8 + 0x2d;
      uVar12 = 0;
      if (lVar7 != 0) {
        DAT_14040b1bc = DAT_14040b1bc + 57188.0;
        *(float *)(param_1 + 0x14) =
             (*(float *)(lVar7 + 0x18c) - *(float *)(lVar7 + 0x198) * 0.5) * 0.4;
        uVar12 = (ulonglong)(uint)(int)DAT_14040b1bc;
        DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
        *(float *)(param_1 + 0x18) =
             (*(float *)(lVar7 + 0x19c) - *(float *)(lVar7 + 0x1a8) * 0.5) * 0.4;
      }
    }
    if (*(int *)(param_1 + 8) == 0x98) {
      fVar30 = fVar30 * 480.0;
      if (*(float *)(param_1 + 0x14) <= 0.0) {
        fVar30 = *(float *)(param_1 + 0x1c) - fVar30;
        goto LAB_140163dd5;
      }
    }
    else {
      fVar30 = fVar30 * 180.0;
    }
    goto LAB_1401654c9;
  case 0x45:
    *(float *)(param_1 + 0x18) = fVar30 * 120.0 + *(float *)(param_1 + 0x18);
    fVar20 = fVar30 + *(float *)(param_1 + 0x24);
    *(float *)(param_1 + 0x24) = fVar20;
    if ((0.15 < fVar20) && (0.5 < fVar28)) {
      lVar7 = FUN_1401b4b9c();
      uVar12 = FUN_14019a410(lVar7 + 200,0x14,*(undefined4 *)(param_1 + 0xc),
                             *(undefined4 *)(param_1 + 0x10),0,0,0,0,uVar32);
      *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - 0.15;
    }
    *(float *)(param_1 + 0x1c) = fVar30 * 360.0 + *(float *)(param_1 + 0x1c);
    fVar28 = *(float *)(param_1 + 0x20) - fVar30;
    *(float *)(param_1 + 0x20) = fVar28;
LAB_140165545:
    bVar19 = 0.0 < fVar28;
    goto LAB_140163ecd;
  case 0x46:
    if (*(int *)(param_1 + 0x34) != 0) {
      DAT_14040b1bc = DAT_14040b1bc + 223564.0;
      *(float *)(param_1 + 0x18) = *(float *)(param_1 + 0x18) - fVar30 * 150.0;
      *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30;
      goto LAB_14016531c;
    }
    FUN_14008e514(param_1 + 0x14,iVar15,fVar30 * 150.0);
    uVar12 = FUN_14008e514(param_1 + 0x18);
    DAT_14040b1b8 = DAT_14040b1b8 + 0x27;
    if (*(float *)(param_1 + 0x28) <= 1.0 && *(float *)(param_1 + 0x28) != 1.0) {
      *(undefined4 *)(param_1 + 0x34) = 1;
    }
    goto switchD_140163cab_caseD_61;
  case 0x47:
    uVar12 = FUN_14008c41c(2);
    *(int *)(param_1 + 0x34) = (int)uVar12;
    goto switchD_140163cab_caseD_6a;
  case 0x48:
    fVar20 = *(float *)(param_1 + 0x20) - fVar30;
LAB_140165524:
    fVar28 = *(float *)(param_1 + 0x24) - (fVar30 + fVar30);
LAB_14016552f:
    *(float *)(param_1 + 0x24) = fVar28;
    *(float *)(param_1 + 0x20) = fVar20;
    if (0.0 < fVar20) goto LAB_140165545;
    goto LAB_140163ed3;
  case 0x49:
    goto switchD_140163cab_caseD_49;
  case 0x4a:
    *(float *)(param_1 + 0x1c) = fVar30 * 720.0 + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x20) = fVar30 + fVar30 + *(float *)(param_1 + 0x20);
    if (0.0 < fVar28) break;
    lVar7 = FUN_1401b4b9c();
    fVar31 = 1.0;
    fVar30 = 0.0;
    fVar28 = *(float *)(param_1 + 0x10);
    fVar20 = *(float *)(param_1 + 0xc);
    uVar11 = 3;
LAB_140165fba:
    uVar12 = FUN_14019a410(lVar7 + 200,uVar11,fVar20,fVar28,fVar30,fVar31,0,0,uVar32);
    break;
  case 0x4b:
    *(float *)(param_1 + 0x18) = *(float *)(param_1 + 0x18) - fVar30 * 40.0;
    *(float *)(param_1 + 0x20) = fVar28;
    if (0.7 < fVar28) {
      *(undefined4 *)(param_1 + 0x20) = 0x3f333333;
    }
    break;
  case 0x4c:
    if (*(int *)(param_1 + 0x34) == 0) {
      if (DAT_14040b1bc < 106.206) {
        uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
        DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
      }
      fVar28 = fVar30 * 10.0 + *(float *)(param_1 + 0x20);
      *(float *)(param_1 + 0x20) = fVar28;
      if (2.0 <= fVar28) {
        *(undefined4 *)(param_1 + 0x20) = 0x40000000;
        iVar15 = FUN_1402d3d58();
        uVar12 = (longlong)iVar15 * 0x51eb851f & 0xffffffff;
        if (iVar15 % 100 == 0x17) {
          uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
          DAT_14040b1bc = DAT_14040b1bc + (float)(int)DAT_14040b1b4;
        }
        *(undefined4 *)(param_1 + 0x34) = 1;
      }
    }
    else {
      fVar28 = *(float *)(param_1 + 0x20) - fVar30;
      *(float *)(param_1 + 0x20) = fVar28;
      if (fVar28 <= 0.0) {
        *(undefined4 *)(param_1 + 0x28) = 0;
      }
    }
  case 0x72:
    fVar30 = fVar30 * 720.0;
LAB_1401654c9:
    fVar30 = fVar30 + *(float *)(param_1 + 0x1c);
LAB_1401654cf:
    *(float *)(param_1 + 0x1c) = fVar30;
    break;
  case 0x4d:
    if (0.5 < fVar28) {
      if ((*(float *)(param_1 + 0x20) <= 1.0 && *(float *)(param_1 + 0x20) != 1.0) &&
         (fVar28 = fVar30 + fVar30 + *(float *)(param_1 + 0x20), *(float *)(param_1 + 0x20) = fVar28
         , 1.0 <= fVar28)) {
        *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
      }
    }
    else {
      *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - (fVar30 + fVar30);
    }
    if (*(float *)(param_1 + 0x20) <= 0.0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    fVar28 = (float)FUN_14008c478();
    *(float *)(param_1 + 0x14) = fVar28 * fVar30 + *(float *)(param_1 + 0x14);
    uVar12 = FUN_14008c478();
    fVar30 = extraout_XMM0_Da_05 * fVar30;
LAB_1401653f0:
    fVar30 = fVar30 + *(float *)(param_1 + 0x18);
    goto LAB_1401653f6;
  case 0x4e:
    *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) - fVar30 * 720.0;
    if (fVar28 <= 0.01) {
      *(float *)(param_1 + 0x20) = fVar28;
    }
    else {
      uVar12 = FUN_14008c478();
      *(undefined4 *)(param_1 + 0x20) = extraout_XMM0_Da_19;
    }
    goto LAB_1401680db;
  case 0x4f:
    *(float *)(param_1 + 0x20) = fVar30 + fVar30 + *(float *)(param_1 + 0x20);
LAB_14016531c:
    fVar30 = fVar30 * 0.5;
    goto switchD_140163cab_caseD_61;
  case 0x50:
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30 * 5.0;
    if (0.5 <= fVar28) break;
    DAT_14040b1bc = DAT_14040b1bc + 6.0;
    *(uint *)(param_1 + 0x20) = *(uint *)(param_1 + 0x28);
    DAT_14040b1bc = DAT_14040b1bc + 45713.5;
    uVar12 = (ulonglong)*(uint *)(param_1 + 0x28);
    if (*(int *)(param_1 + 0x34) != 0) break;
    *(undefined4 *)(param_1 + 0x34) = 1;
    auVar25._0_8_ = FUN_14008c478();
    auVar25._8_8_ = extraout_XMM0_Qb_01;
    *(float *)(param_1 + 0x1c) = (float)auVar25._0_8_;
    auVar26._4_12_ = auVar25._4_12_;
    auVar26._0_4_ = ((float)auVar25._0_8_ * 3.1415927) / 180.0;
    fVar30 = (float)FUN_1402cfcd0(auVar26._0_8_);
    *(float *)(param_1 + 0x14) = fVar30 * 60.0;
    uVar12 = FUN_1402d0260();
    fVar30 = extraout_XMM0_Da_11 * 60.0;
    goto LAB_1401653f6;
  case 0x51:
    fVar28 = *(float *)(param_1 + 0x24) - fVar30 * 0.5;
    *(float *)(param_1 + 0x24) = fVar28;
    if (fVar28 < 0.2) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    *(float *)(param_1 + 0x10) = fVar30 * *(float *)(param_1 + 0x18) + *(float *)(param_1 + 0x10);
    fVar28 = fVar30 * *(float *)(param_1 + 0x20) + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar28;
    *(float *)(param_1 + 0x20) = fVar30 * 360.0 + *(float *)(param_1 + 0x20);
    if (360.0 < fVar28) {
      do {
        fVar28 = fVar28 + -360.0;
      } while (360.0 < fVar28);
      *(float *)(param_1 + 0x1c) = fVar28;
    }
    uVar12 = FUN_1402cfcd0((*(float *)(param_1 + 0x1c) * 3.1415927) / 180.0);
    fVar30 = extraout_XMM0_Da_15 * *(float *)(param_1 + 0x24) * 16.0;
LAB_14016752b:
    fVar30 = fVar30 + *(float *)(param_1 + 0x14);
LAB_140167531:
    *(float *)(param_1 + 0xc) = fVar30;
    break;
  case 0x52:
    pfVar10 = (float *)(param_1 + 0x20);
    if (*(int *)(param_1 + 0x38) == 1) {
      uVar12 = FUN_14008e514(pfVar10,iVar15,fVar30 + fVar30);
      if (*(float *)(param_1 + 0x28) <= 0.5) {
        if (DAT_14040b1bc < 75.5483) {
          uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
          DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
        }
        fVar30 = fVar30 * 720.0;
LAB_1401652ba:
        *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) - fVar30;
        *(undefined4 *)(param_1 + 0x24) = 0;
        if (*pfVar10 <= 0.0) {
          *(undefined4 *)(param_1 + 0x28) = 0;
        }
      }
      else {
        if (*(float *)(param_1 + 0x24) < *pfVar10 || *(float *)(param_1 + 0x24) == *pfVar10)
        goto LAB_140165288;
        fVar30 = fVar30 * 720.0;
LAB_140165220:
        *(float *)(param_1 + 0x1c) = fVar30 + *(float *)(param_1 + 0x1c);
      }
    }
    else {
      uVar12 = FUN_14008e514(pfVar10,iVar15,fVar30 * 0.5);
      if (*(float *)(param_1 + 0x28) <= 2.0) {
        fVar30 = fVar30 * 360.0;
        goto LAB_1401652ba;
      }
      if (*pfVar10 <= *(float *)(param_1 + 0x24) && *(float *)(param_1 + 0x24) != *pfVar10) {
        fVar30 = fVar30 * 360.0;
        goto LAB_140165220;
      }
LAB_140165288:
      FUN_14008e514(param_1 + 0x14);
      uVar12 = FUN_14008e514(param_1 + 0x18);
    }
    if (360.0 <= *(float *)(param_1 + 0x1c)) {
      *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) - 360.0;
    }
    if (0.0 <= *(float *)(param_1 + 0x1c)) break;
    fVar30 = *(float *)(param_1 + 0x1c) + 360.0;
    goto LAB_140163dd5;
  case 0x53:
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - (fVar30 + fVar30);
    *(float *)(param_1 + 0x1c) = fVar30 * 360.0 + *(float *)(param_1 + 0x1c);
    goto LAB_1401651c5;
  case 0x54:
    if (*(float *)(param_1 + 0x14) <= 0.0) {
      fVar30 = *(float *)(param_1 + 0x1c) - fVar30 * 1440.0;
      *(float *)(param_1 + 0x1c) = fVar30;
      if (0.0 <= fVar30) break;
      do {
        fVar30 = fVar30 + 360.0;
      } while (fVar30 < 0.0);
      goto LAB_140163dd5;
    }
    fVar30 = fVar30 * 1440.0 + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar30;
    if (fVar30 < 360.0) break;
    do {
      fVar30 = fVar30 + -360.0;
    } while (360.0 <= fVar30);
    goto LAB_1401654cf;
  case 0x55:
    fVar28 = fVar30 + fVar30 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x20) = fVar28;
    if (1.0 < fVar28) {
      *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    }
    if (0.0 < *(float *)(param_1 + 0x14)) {
      fVar30 = fVar30 * 1440.0 + *(float *)(param_1 + 0x1c);
      *(float *)(param_1 + 0x1c) = fVar30;
      if (360.0 <= fVar30) {
        do {
          fVar30 = fVar30 + -360.0;
        } while (360.0 <= fVar30);
        *(float *)(param_1 + 0x1c) = fVar30;
      }
      DAT_14040b1bc = DAT_14040b1bc + 74704.3;
      break;
    }
    *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) - fVar30 * 1440.0;
    DAT_14040b1bc = DAT_14040b1bc + 125436.0;
    fVar30 = *(float *)(param_1 + 0x1c);
    if (0.0 <= fVar30) break;
    do {
      fVar30 = fVar30 + 360.0;
    } while (fVar30 < 0.0);
    goto LAB_140163dd5;
  case 0x56:
    *(float *)(param_1 + 0x18) = fVar30 * 120.0 + *(float *)(param_1 + 0x18);
    *(float *)(param_1 + 0x1c) = fVar30 * *(float *)(param_1 + 0x24) + *(float *)(param_1 + 0x1c);
    goto LAB_140165bea;
  case 0x57:
    uVar32 = FUN_1401b4b64();
    lVar7 = FUN_1402564a0(uVar32,*(undefined4 *)(param_1 + 0x38));
    if (lVar7 == 0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
      uVar12 = 0;
    }
    else {
      fVar28 = *(float *)(lVar7 + 0x10) * 0.5 + *(float *)(lVar7 + 8);
      fVar20 = *(float *)(lVar7 + 0x14) * 0.5 + *(float *)(lVar7 + 0xc);
      *(float *)(param_1 + 0xc) = fVar28;
      *(float *)(param_1 + 0x10) = fVar20;
      uVar12 = (ulonglong)((uint)*(byte *)(lVar7 + 0x131) * 2);
      *(float *)(param_1 + 0xc) =
           (float)(int)((uint)*(byte *)(lVar7 + 0x131) * -2 + 1) * *(float *)(lVar7 + 0x1704) +
           fVar28;
      *(float *)(param_1 + 0x10) = fVar20 + *(float *)(lVar7 + 0x1708);
    }
    goto LAB_140167cfa;
  case 0x58:
    goto switchD_140163cab_caseD_58;
  case 0x59:
    fVar28 = *(float *)(param_1 + 0x24) - fVar30 * 0.25;
    *(float *)(param_1 + 0x24) = fVar28;
    if (fVar28 <= 0.0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    *(float *)(param_1 + 0x18) = fVar30 * 200.0 + *(float *)(param_1 + 0x18);
    fVar30 = fVar30 * *(float *)(param_1 + 0x20) + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar30;
    if (360.0 < fVar30) {
      *(float *)(param_1 + 0x1c) = fVar30 - 360.0;
    }
    if (0.0 <= *(float *)(param_1 + 0x1c)) break;
    fVar30 = *(float *)(param_1 + 0x1c) + 360.0;
    goto LAB_140163dd5;
  case 0x5a:
    uVar32 = FUN_1401b4b64();
    lVar7 = FUN_1402564a0(uVar32,*(undefined4 *)(param_1 + 0x38));
    if (lVar7 == 0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
      uVar12 = 0;
    }
    else {
      DAT_14040b1bc = DAT_14040b1bc + 8.0;
      fVar28 = *(float *)(lVar7 + 0x14);
      fVar20 = *(float *)(lVar7 + 0xc);
      fVar31 = (*(float *)(lVar7 + 0x10) * 0.5 + *(float *)(lVar7 + 8) + 1.0) -
               (float)((uint)*(byte *)(lVar7 + 0x131) * 2);
      *(float *)(param_1 + 0xc) = fVar31;
      *(float *)(param_1 + 0x10) = fVar28 * 0.5 + fVar20 + 2.0;
      *(float *)(param_1 + 0xc) =
           (float)(int)((uint)*(byte *)(lVar7 + 0x131) * -2 + 1) * *(float *)(lVar7 + 0x1704) +
           fVar31;
      DAT_14040b1bc = DAT_14040b1bc + 38538.4;
      *(float *)(param_1 + 0x10) = *(float *)(lVar7 + 0x1708) + *(float *)(param_1 + 0x10);
      bVar19 = *(char *)(lVar7 + 0x131) != '\0';
      uVar12 = (ulonglong)bVar19;
      *(uint *)(param_1 + 0x34) = (uint)bVar19;
    }
    if (1.0 < *(float *)(param_1 + 0x20)) {
      *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30 * 20.0;
      uVar12 = (ulonglong)(uint)(int)DAT_14040b1bc;
      DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
      *(float *)(param_1 + 0x24) = fVar30 * 5.0 + *(float *)(param_1 + 0x24);
      DAT_14040b1bc = DAT_14040b1bc + 1417.0;
    }
    if (*(float *)(param_1 + 0x20) <= 1.0 && *(float *)(param_1 + 0x20) != 1.0) {
      DAT_14040b1b8 = DAT_14040b1b8 + 1;
      *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
      *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
      if (DAT_14040b1bc < 170.776) {
        uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
        DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
      }
    }
    if (1.0 < *(float *)(param_1 + 0x24)) {
      *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    }
    if (*(float *)(param_1 + 0x28) <= 1.0 && *(float *)(param_1 + 0x28) != 1.0) {
      *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar30;
    }
LAB_140164d33:
    bVar19 = *(float *)(param_1 + 0x24) == 0.0;
    bVar18 = 0.0 < *(float *)(param_1 + 0x24);
    goto LAB_140163ff7;
  case 0x5b:
    *(float *)(param_1 + 0x20) = fVar30 * 16.0 + *(float *)(param_1 + 0x20);
    fVar30 = fVar30 * 4.0;
LAB_1401662a0:
    fVar30 = *(float *)(param_1 + 0x24) - fVar30;
    *(float *)(param_1 + 0x24) = fVar30;
    goto LAB_140163ec9;
  case 0x5c:
    if (fVar28 <= 0.0) {
      if (DAT_14040b1bc < 112.904) {
        DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
      }
      *(undefined4 *)(param_1 + 8) = 0x8d;
      *(undefined1 *)(param_1 + 0x3c) = 0;
      DAT_14040b1b8 = DAT_14040b1b8 + 1;
      local_res8 = local_d0;
      uVar32 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
               basic_string<char,std::char_traits<char>,std::allocator<char>_>
                         (local_d0,"audio/splat.wav");
      local_e0 = *(float *)(param_1 + 0xc);
      local_dc = *(float *)(param_1 + 0x10);
      uVar11 = FUN_1400a6e70();
      FUN_1401a8bf8(uVar11,&local_e0,uVar32);
      *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
      *(undefined4 *)(param_1 + 0x20) = 0x3f000000;
      *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
      uVar12 = FUN_14008c478();
      *(undefined4 *)(param_1 + 0x1c) = extraout_XMM0_Da_23;
      DAT_14040b1bc = DAT_14040b1bc + 1.0;
      *(undefined8 *)(param_1 + 0x14) = 0;
    }
    break;
  case 0x5d:
    fVar28 = *(float *)(param_1 + 0x20) - fVar30 * 3.0;
    *(float *)(param_1 + 0x20) = fVar28;
    *(float *)(param_1 + 0x1c) = fVar30 * 720.0 + *(float *)(param_1 + 0x1c);
LAB_140167c83:
    if (fVar28 < 0.0) {
LAB_140167c89:
      *(undefined4 *)(param_1 + 8) = 0;
    }
    break;
  case 0x5e:
    fVar28 = fVar30 + fVar30;
LAB_140169865:
    fVar28 = *(float *)(param_1 + 0x24) - fVar28;
    fVar20 = *(float *)(param_1 + 0x20) - fVar30;
    goto LAB_14016552f;
  case 0x5f:
    *(float *)(param_1 + 0x1c) = fVar30 * 720.0 + *(float *)(param_1 + 0x1c);
    if (fVar28 <= 0.0) {
      *(undefined4 *)(param_1 + 8) = 0;
      do {
        fVar30 = (float)FUN_14008c478();
        fVar30 = fVar30 + 270.0;
        DAT_14040b1bc = DAT_14040b1bc + 283794.0;
        if (360.0 <= fVar30) {
          fVar30 = fVar30 + -360.0;
        }
        if (iVar16 == 2) {
          fVar30 = (float)FUN_14008c478();
        }
        lVar7 = FUN_1401b4b9c();
        uVar12 = FUN_14019a410(lVar7 + 200,0x51,*(undefined4 *)(param_1 + 0xc),
                               *(undefined4 *)(param_1 + 0x10),fVar30,0x3f800000,0,0);
        iVar16 = iVar16 + 1;
      } while (iVar16 < 3);
    }
    break;
  case 0x60:
    if ((*(int *)(param_1 + 0x34) == 1) ||
       (((uVar12 = (ulonglong)(iVar15 - 0x90U), 0x38 < iVar15 - 0x90U ||
         ((0x100400000000001U >> (uVar12 & 0x3f) & 1) == 0)) && (iVar15 != 0xf1)))) {
      if (0.0 < *(float *)(param_1 + 0x14) || *(float *)(param_1 + 0x14) == 0.0) {
        fVar20 = fVar30 * 720.0 + *(float *)(param_1 + 0x1c);
      }
      else {
        fVar20 = *(float *)(param_1 + 0x1c) - fVar30 * 720.0;
      }
      *(float *)(param_1 + 0x1c) = fVar20;
      if (fVar20 < 0.0) {
        *(float *)(param_1 + 0x1c) = fVar20 + 360.0;
      }
      if (360.0 <= *(float *)(param_1 + 0x1c)) {
        *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) - 360.0;
      }
    }
    if (*(int *)(param_1 + 0x34) != 0) {
      *(float *)(param_1 + 0x18) = fVar30 * 100.0 + *(float *)(param_1 + 0x18);
      DAT_14040b1b8 = DAT_14040b1b8 + 0x1b;
      goto switchD_140163cab_caseD_6a;
    }
    if (0.0 < fVar28) break;
    if (iVar15 == 0xd1) {
      lVar7 = 5;
      do {
        lVar9 = FUN_1401b4b9c();
        uVar21 = FUN_14008c478();
        uVar22 = FUN_14008c478();
        uVar12 = FUN_14019a410(lVar9 + 200,0xd2,*(undefined4 *)(param_1 + 0xc),
                               *(undefined4 *)(param_1 + 0x10),uVar22,uVar21,0,0);
        lVar7 = lVar7 + -1;
      } while (lVar7 != 0);
      break;
    }
    if (iVar15 == 0xd9) {
      DAT_14040b1bc = DAT_14040b1bc + 4.0;
      lVar7 = FUN_1401b4b9c();
      FUN_14019a410(lVar7 + 200,0x6c,*(undefined4 *)(param_1 + 0xc),*(undefined4 *)(param_1 + 0x10),
                    0,0,0,0,uVar32);
      goto LAB_14016897d;
    }
    *(undefined4 *)(param_1 + 0x34) = 1;
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    if (*(float *)(param_1 + 0x14) <= 0.0) {
      uVar6 = FUN_14008c478();
    }
    else {
      uVar6 = FUN_14008c478();
      uVar6 = uVar6 ^ 0x80000000;
    }
    *(uint *)(param_1 + 0x14) = uVar6;
    uVar12 = FUN_14008c478();
    fVar30 = extraout_XMM0_Da_24;
    goto LAB_1401653f6;
  case 0x62:
    *(float *)(param_1 + 0x20) = fVar30 + fVar30 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - (fVar30 + fVar30);
    DAT_14040b1bc = DAT_14040b1bc + 102993.0;
LAB_1401651c5:
    bVar19 = 0.0 < *(float *)(param_1 + 0x24);
    goto LAB_140163ecd;
  case 99:
    if ((iVar15 - 0x9cU & 0xffffffdf) == 0) {
      *(undefined4 *)(param_1 + 0x34) = 1;
    }
    uVar12 = (ulonglong)(iVar15 - 0x9cU);
    if ((0.0 < fVar28) || (uVar12 = (ulonglong)(iVar15 - 0x9bU), 1 < iVar15 - 0x9bU)) break;
    *(undefined4 *)(param_1 + 8) = 0x9d;
    *(undefined1 *)(param_1 + 0x3c) = 0;
    local_res8 = local_d0;
    uVar32 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
             basic_string<char,std::char_traits<char>,std::allocator<char>_>
                       (local_d0,"audio/splat.wav");
    local_e0 = *(float *)(param_1 + 0xc);
    local_dc = *(float *)(param_1 + 0x10);
    uVar11 = FUN_1400a6e70();
    FUN_1401a8bf8(uVar11,&local_e0,uVar32);
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    goto LAB_140168559;
  case 100:
    uVar6 = *(uint *)(param_1 + 0x34);
    uVar12 = (ulonglong)uVar6;
    if ((uVar6 == 0) || (iVar15 != 0xda)) {
      if (0.0 < *(float *)(param_1 + 0x14) || *(float *)(param_1 + 0x14) == 0.0) {
        fVar20 = fVar30 * 1280.0 + *(float *)(param_1 + 0x1c);
      }
      else {
        fVar20 = *(float *)(param_1 + 0x1c) - fVar30 * 1280.0;
      }
      *(float *)(param_1 + 0x1c) = fVar20;
      if (fVar20 < 0.0) {
        *(float *)(param_1 + 0x1c) = fVar20 + 360.0;
      }
      if (360.0 <= *(float *)(param_1 + 0x1c)) {
        *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) - 360.0;
      }
    }
    if ((uVar6 == 0) && (fVar28 <= 0.0)) {
      iVar15 = FUN_1402d3d58();
      uVar12 = (longlong)iVar15 * 0x51eb851f & 0xffffffff;
      if (iVar15 % 100 == 0x38) {
        uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
        DAT_14040b1bc = DAT_14040b1bc + (float)(int)DAT_14040b1b4;
      }
      *(undefined4 *)(param_1 + 0x34) = 1;
      DAT_14040b1bc = DAT_14040b1bc + 243291.0;
      *(float *)(param_1 + 0x14) = *(float *)(param_1 + 0x14) * 0.25;
      *(float *)(param_1 + 0x18) = *(float *)(param_1 + 0x18) * 0.25;
      if ((*(int *)(param_1 + 8) == 0xcb) || (*(int *)(param_1 + 8) == 0xda)) {
        *(undefined8 *)(param_1 + 0x14) = 0;
      }
      *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    }
    if (*(int *)(param_1 + 0x34) != 1) break;
switchD_140163cab_caseD_10:
    fVar30 = fVar30 + fVar30;
    goto switchD_140163cab_caseD_6a;
  case 0x65:
    if (0.0 < *(float *)(param_1 + 0x14) || *(float *)(param_1 + 0x14) == 0.0) {
      *(float *)(param_1 + 0x1c) = fVar30 * 720.0 + *(float *)(param_1 + 0x1c);
    }
    else {
      *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) - fVar30 * 720.0;
    }
    if (*(float *)(param_1 + 0x1c) < 0.0) {
      *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) + 360.0;
    }
    goto LAB_140167ec9;
  case 0x66:
    fVar30 = fVar30 + fVar30;
    *(float *)(param_1 + 0x24) = fVar30 + *(float *)(param_1 + 0x24);
    if ((*(int *)(param_1 + 0x34) == 0) && (fVar28 <= 0.0)) {
      DAT_14040b1b8 = DAT_14040b1b8 + 1;
      *(undefined4 *)(param_1 + 0x34) = 1;
      if (DAT_14040b1bc < 66.226) {
        uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
        DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
      }
      *(float *)(param_1 + 0x14) = *(float *)(param_1 + 0x14) * 0.25;
      *(float *)(param_1 + 0x18) = *(float *)(param_1 + 0x18) * 0.25;
      DAT_14040b1b8 = DAT_14040b1b8 + 1;
      *(undefined4 *)(param_1 + 0x28) = 0x3f800000;
    }
    if (*(int *)(param_1 + 0x34) != 1) break;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x3d;
    goto switchD_140163cab_caseD_6a;
  case 0x67:
    local_e0 = *(float *)(param_1 + 0xc);
    local_dc = *(float *)(param_1 + 0x10);
    local_f0 = *(float *)(param_1 + 0x20);
    local_ec = *(float *)(param_1 + 0x24);
    auVar23._0_8_ = FUN_14008bb6c(&local_f0,&local_e0);
    auVar23._8_8_ = extraout_XMM0_Qb;
    while (auVar23._0_4_ < 0.0) {
      auVar23._0_4_ = auVar23._0_4_ + 360.0;
    }
    while (360.0 <= auVar23._0_4_) {
      auVar23._0_4_ = auVar23._0_4_ + -360.0;
    }
    pfVar10 = (float *)(param_1 + 0x1c);
    FUN_14008bba4(pfVar10);
    if (*(float *)(param_1 + 0x28) <= 0.0) {
      if (*(int *)(param_1 + 8) != 0xa6) {
        *(undefined4 *)(param_1 + 0x28) = 0x3ecccccd;
        if (DAT_14040b1bc < 115.662) {
          DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
        }
        *(undefined4 *)(param_1 + 0xc) = *(undefined4 *)(param_1 + 0x20);
        DAT_14040b1bc = DAT_14040b1bc + 237990.0;
        *(undefined4 *)(param_1 + 0x10) = *(undefined4 *)(param_1 + 0x24);
        *(undefined8 *)(param_1 + 0x14) = 0;
        *(undefined4 *)(param_1 + 8) = 0xa5;
        *(undefined4 *)(param_1 + 0x20) = 0x3dcccccd;
        *(undefined4 *)(param_1 + 0x24) = 0x3dcccccd;
        uVar12 = 0x3dcccccd;
        break;
      }
      lVar7 = FUN_1401b4b9c();
      fVar31 = 0.0;
      fVar30 = *pfVar10;
      fVar28 = *(float *)(param_1 + 0x10);
      fVar20 = *(float *)(param_1 + 0xc);
      uVar11 = 0x14;
      goto LAB_140165fba;
    }
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    fVar28 = *(float *)(param_1 + 0x28);
    local_res8 = *(basic_string<char,std::char_traits<char>,std::allocator<char>_> **)
                  (param_1 + 0x20);
    local_res10 = *(undefined4 *)(param_1 + 0xc);
    local_res14 = *(undefined4 *)(param_1 + 0x10);
    fVar30 = (float)FUN_14000ec0c(&local_res10,&local_res8);
    fVar30 = (1.0 / fVar28) * fVar30;
    fVar28 = (float)FUN_1402cfcd0((*pfVar10 * 3.14159) / 180.0);
    *(float *)(param_1 + 0x14) = fVar28 * fVar30;
    uVar12 = FUN_1402d0260((*pfVar10 * 3.14159) / 180.0);
    fVar30 = extraout_XMM0_Da_04 * fVar30;
LAB_1401653f6:
    *(float *)(param_1 + 0x18) = fVar30;
    break;
  case 0x68:
    fVar20 = fVar30 + fVar30 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x20) = fVar20;
    if (0.5 < fVar20) {
      *(undefined4 *)(param_1 + 0x20) = 0x3f000000;
    }
    if (fVar28 <= 0.2) {
      *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar30 * 3.0;
    }
    else {
      *(float *)(param_1 + 0x24) = fVar30 * 3.0 + *(float *)(param_1 + 0x24);
    }
    if (*(float *)(param_1 + 0x24) <= 0.0 && *(float *)(param_1 + 0x24) != 0.0) {
LAB_140164ab8:
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    goto LAB_140164abc;
  case 0x69:
    if (fVar28 < 1.0) {
      *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar30;
    }
    fVar30 = fVar30 * 50.0;
    goto LAB_140163f56;
  case 0x6a:
    goto switchD_140163cab_caseD_6a;
  case 0x6b:
    fVar30 = fVar30 * 720.0 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x20) = fVar30;
    if (fVar30 < 360.0) break;
    fVar30 = fVar30 - 360.0;
LAB_140164f23:
    *(float *)(param_1 + 0x20) = fVar30;
    break;
  case 0x6c:
    if (fVar28 <= 0.75) {
      if (0.25 <= fVar28) goto LAB_140164e21;
      fVar28 = *(float *)(param_1 + 0x24) - fVar30 * 4.0;
      *(float *)(param_1 + 0x24) = fVar28;
      if (fVar28 < 0.0) {
        *(undefined4 *)(param_1 + 0x28) = 0;
      }
    }
    else {
      fVar28 = fVar30 * 4.0 + *(float *)(param_1 + 0x24);
      *(float *)(param_1 + 0x24) = fVar28;
      if (1.0 < fVar28) {
LAB_140164e21:
        *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
      }
    }
    fVar28 = *(float *)(param_1 + 0x20) - fVar30;
    *(float *)(param_1 + 0x20) = fVar28;
    while (fVar28 <= 0.0) {
      uVar6 = 1 - *(int *)(param_1 + 0x34);
      uVar12 = (ulonglong)uVar6;
      *(uint *)(param_1 + 0x34) = uVar6;
      DAT_14040b1bc = DAT_14040b1bc + 147729.0;
      if (*(int *)(param_1 + 8) == 0xb1) {
        fVar28 = *(float *)(param_1 + 0x20) + 0.1;
      }
      else {
        uVar12 = FUN_14008c478();
        fVar28 = extraout_XMM0_Da_03 + *(float *)(param_1 + 0x20);
      }
      *(float *)(param_1 + 0x20) = fVar28;
    }
    if (*(int *)(param_1 + 8) == 0xb2) {
      uVar12 = FUN_14008e514(param_1 + 0x1c);
      DAT_14040b1bc = DAT_14040b1bc + 2.0;
      *(float *)(param_1 + 0x2c) = fVar30 + *(float *)(param_1 + 0x2c);
    }
    break;
  case 0x6d:
    uVar12 = FUN_14008e514(param_1 + 0x10,iVar15,fVar30 * 100.0);
    if (*(float *)(param_1 + 0x28) <= 0.75) {
      if (0.25 <= *(float *)(param_1 + 0x28)) break;
      *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar30 * 4.0;
      DAT_14040b1bc = DAT_14040b1bc + 45423.1;
      goto LAB_140164d33;
    }
    fVar30 = fVar30 * 4.0;
    goto LAB_1401642dc;
  case 0x6e:
    if (0.75 < fVar28) {
      DAT_14040b1bc = DAT_14040b1bc + 118045.0;
      *(float *)(param_1 + 0x24) = fVar30 * 4.0 + *(float *)(param_1 + 0x24);
      DAT_14040b1b8 = DAT_14040b1b8 + 1;
      goto LAB_140164abc;
    }
    if (fVar28 < 0.25) {
      if (DAT_14040b1bc < 6.87884) {
        uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
        DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
      }
      fVar30 = fVar30 * 4.0;
      goto LAB_140166438;
    }
    goto LAB_1401642f6;
  case 0x6f:
    if (1.0 < *(float *)(param_1 + 0x24) || *(float *)(param_1 + 0x24) == 1.0) {
      *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    }
    else {
      *(float *)(param_1 + 0x24) = fVar30 + fVar30 + *(float *)(param_1 + 0x24);
    }
switchD_140163cab_caseD_58:
    if (fVar28 < 0.25) {
      fVar30 = fVar30 * 4.0;
LAB_140164c9d:
      *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30;
    }
LAB_140164cae:
    bVar19 = 0.0 < *(float *)(param_1 + 0x20);
    goto LAB_140163ecd;
  case 0x70:
    fVar30 = fVar30 + *(float *)(param_1 + 0x24);
    *(float *)(param_1 + 0x24) = fVar30;
    while (0.01 < fVar30) {
      *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - 0.01;
      lVar7 = FUN_1401b4b9c();
      fVar28 = (float)FUN_14008c478();
      fVar30 = *(float *)(param_1 + 0x10);
      fVar20 = (float)FUN_14008c478();
      uVar12 = FUN_14019a410(lVar7 + 200,0xb7,fVar20 + *(float *)(param_1 + 0xc),fVar28 + fVar30,
                             *(undefined4 *)(param_1 + 0x1c),0,0,0);
      fVar30 = *(float *)(param_1 + 0x24);
    }
    if (0.0 < *(float *)(param_1 + 0x28)) {
      return uVar12;
    }
    if (DAT_14040b1bc < 59.5455) {
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
    }
    lVar7 = 0x10;
    do {
      lVar9 = FUN_1401b4b9c();
      uVar21 = FUN_14008c478();
      fVar28 = (float)FUN_14008c478();
      fVar30 = *(float *)(param_1 + 0x10);
      fVar20 = (float)FUN_14008c478();
      uVar12 = FUN_14019a410(lVar9 + 200,0xb7,fVar20 + *(float *)(param_1 + 0xc),fVar28 + fVar30,
                             uVar21,0x3f800000,0,0);
      lVar7 = lVar7 + -1;
    } while (lVar7 != 0);
    DAT_14040b1bc = DAT_14040b1bc + 199707.0;
    break;
  case 0x71:
    fVar30 = fVar30 * 3.0;
    goto switchD_140163cab_caseD_6a;
  case 0x73:
    fVar20 = fVar30 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x20) = fVar20;
    if (0.1 < fVar20) {
      uVar6 = *(uint *)(param_1 + 0x34);
      do {
        uVar6 = 1 - uVar6;
        uVar12 = (ulonglong)uVar6;
        fVar20 = fVar20 + -0.1;
      } while (0.1 < fVar20);
      *(uint *)(param_1 + 0x34) = uVar6;
      *(float *)(param_1 + 0x20) = fVar20;
    }
    if (fVar28 <= 0.25) {
      *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar30 * 4.0;
    }
    else {
      *(float *)(param_1 + 0x24) = fVar30 * 4.0 + *(float *)(param_1 + 0x24);
    }
    if (*(float *)(param_1 + 0x24) <= 0.0) goto LAB_140164ab8;
LAB_140164abc:
    fVar30 = *(float *)(param_1 + 0x24);
    goto LAB_1401642f0;
  case 0x74:
    uVar12 = FUN_1402d0260(fVar28 * 3.14159 + fVar28 * 3.14159);
    *(float *)(param_1 + 0x20) = extraout_XMM0_Da_02 * 32.0 + extraout_XMM0_Da_02 * 32.0;
    *(float *)(param_1 + 0x24) = extraout_XMM0_Da_02;
    if (extraout_XMM0_Da_02 < 0.01) {
      *(undefined4 *)(param_1 + 0x24) = 0x3c23d70a;
    }
    if (fVar28 <= 0.0) {
      lVar7 = FUN_1401b4b9c();
      uVar12 = FUN_14019a410(lVar7 + 200,0x61,*(undefined4 *)(param_1 + 0xc),
                             *(undefined4 *)(param_1 + 0x10),0,0x43dc0000,0,0,uVar32);
    }
    if (0.0 < *(float *)(param_1 + 0x14)) {
      fVar30 = fVar30 * 720.0 + *(float *)(param_1 + 0x1c);
      *(float *)(param_1 + 0x1c) = fVar30;
      if (fVar30 < 360.0) break;
      fVar30 = fVar30 - 360.0;
      goto LAB_1401654cf;
    }
    goto LAB_140164a15;
  case 0x75:
    *(float *)(param_1 + 0x1c) = fVar30 * 180.0 + *(float *)(param_1 + 0x1c);
    uVar12 = FUN_14008c41c(2);
    *(int *)(param_1 + 0x34) = (int)uVar12;
    break;
  case 0x76:
    if (*(int *)(param_1 + 0x34) != 2) {
      local_e0 = *(float *)(param_1 + 0xc);
      local_dc = *(float *)(param_1 + 0x10);
      uVar32 = FUN_1401b4bb8();
      lVar7 = FUN_14029f384(uVar32,&local_e0);
      if (lVar7 == 0) {
LAB_140164886:
        *(undefined4 *)(param_1 + 0x34) = 2;
        *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
        *(float *)(param_1 + 0x14) = *(float *)(param_1 + 0x14) / -10.0;
        *(float *)(param_1 + 0x18) = *(float *)(param_1 + 0x18) / -10.0;
        *(undefined4 *)(param_1 + 0x28) = 0x40800000;
        local_res8 = local_d0;
        local_b8 = 0xf;
        local_c0 = 0;
        local_d0[0] = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
        FUN_140004e60(local_d0,"audio/wood_damage.wav",0x15);
        local_e0 = *(float *)(param_1 + 0xc);
        local_dc = *(float *)(param_1 + 0x10);
        uVar32 = FUN_1400a6e70();
        uVar12 = FUN_1401a8bf8(uVar32,&local_e0,local_d0);
        return uVar12;
      }
      lVar9 = FUN_1400a6e70();
      cVar5 = FUN_14028e780(lVar7,0,*(undefined8 *)(lVar9 + 0x128),1);
      if (cVar5 != '\0') goto LAB_140164886;
      pfVar10 = (float *)(param_1 + 0x1c);
      fVar28 = (float)FUN_1402cfcd0((*pfVar10 * 3.1415927) / 180.0);
      *(float *)(param_1 + 0x14) = fVar28 * *(float *)(param_1 + 0x20) * 0.25;
      fVar28 = (float)FUN_1402d0260((*pfVar10 * 3.1415927) / 180.0);
      *(float *)(param_1 + 0x18) = fVar28 * *(float *)(param_1 + 0x20) * 0.25;
      DAT_14040b1b8 = DAT_14040b1b8 + 0x4f;
      fVar28 = *pfVar10;
      fVar20 = fVar30 * *(float *)(param_1 + 0x24) + fVar28;
      *pfVar10 = fVar20;
      if (fVar20 < 0.0) {
        do {
          fVar20 = fVar20 + 360.0;
        } while (fVar20 < 0.0);
        *pfVar10 = fVar20;
      }
      fVar20 = *pfVar10;
      if (360.0 <= fVar20) {
        do {
          fVar20 = fVar20 + -360.0;
        } while (360.0 <= fVar20);
        *pfVar10 = fVar20;
      }
      FUN_14008bba4(pfVar10);
      if ((*(float *)(param_1 + 0x20) <= 400.0 && *(float *)(param_1 + 0x20) != 400.0) &&
         ((((fVar28 < 90.0 && (90.0 < *pfVar10)) && (*pfVar10 < 180.0)) ||
          (((90.0 < fVar28 && (fVar28 < 180.0)) && (*pfVar10 <= 90.0 && *pfVar10 != 90.0)))))) {
        *pfVar10 = 90.0;
        *(undefined4 *)(param_1 + 0x24) = 0;
      }
      if ((*pfVar10 < 90.0) || (270.0 < *pfVar10)) {
        fVar28 = fVar30 * 50.0 + *(float *)(param_1 + 0x24);
      }
      else {
        fVar28 = *(float *)(param_1 + 0x24) - fVar30 * 50.0;
      }
      *(float *)(param_1 + 0x24) = fVar28;
      fVar28 = *(float *)(param_1 + 0x20) - fVar30 * 15.0;
      *(float *)(param_1 + 0x20) = fVar28;
      if (180.0 <= *pfVar10) {
        iVar16 = (int)DAT_14040b1b4;
        iVar15 = (int)DAT_14040b1bc;
        iVar17 = DAT_14040b1b8 - (iVar15 + iVar16);
        DAT_14040b1b8 = iVar17;
        fVar28 = (float)FUN_1402cfcd0((*pfVar10 * 3.1415927) / 180.0);
        uVar6 = iVar15 + iVar16;
        uVar12 = (ulonglong)uVar6;
        DAT_14040b1b8 = iVar17 - uVar6;
        fVar28 = *(float *)(param_1 + 0x20) - (1.0 - ABS(fVar28)) * fVar30 * 400.0;
        *(float *)(param_1 + 0x20) = fVar28;
        fVar28 = (fVar28 - 400.0) * 0.6;
        if (fVar28 < 0.0) {
          iVar15 = FUN_1402d3d58();
          uVar12 = (longlong)iVar15 * 0x51eb851f & 0xffffffff;
          if (iVar15 % 100 == 0x20) {
            uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
            DAT_14040b1bc = DAT_14040b1bc + (float)(int)DAT_14040b1b4;
          }
          if (270.0 <= *pfVar10) {
            if (270.0 < *pfVar10) {
              *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar28 * 3.5 * fVar30;
            }
          }
          else {
            *(float *)(param_1 + 0x24) = fVar28 * 3.5 * fVar30 + *(float *)(param_1 + 0x24);
          }
        }
        fVar28 = (*(float *)(param_1 + 0x20) - 600.0) * 0.6;
        if (0.0 < fVar28) {
          if (*pfVar10 < 270.0) {
            fVar30 = fVar28 * fVar30;
            goto LAB_140164785;
          }
          if (270.0 < *pfVar10) {
            fVar30 = fVar28 * fVar30;
            goto LAB_14016479d;
          }
        }
      }
      else {
        uVar12 = FUN_1402cfcd0((*pfVar10 * 3.1415927) / 180.0);
        fVar28 = (1.0 - ABS(extraout_XMM0_Da_01)) * fVar30 * 350.0 + fVar28;
        *(float *)(param_1 + 0x20) = fVar28;
        fVar28 = (fVar28 - 400.0) * 0.6;
        if (fVar28 < 0.0) {
          fVar28 = fVar28 * fVar30;
          if (*pfVar10 <= 90.0) {
            *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar28;
          }
          else {
            *(float *)(param_1 + 0x24) = fVar28 + *(float *)(param_1 + 0x24);
          }
        }
        fVar28 = (*(float *)(param_1 + 0x20) - 600.0) * 0.6;
        if (0.0 < fVar28) {
          fVar30 = fVar28 * 3.5 * fVar30;
          if (*pfVar10 <= 90.0) {
LAB_14016479d:
            *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar30;
          }
          else {
LAB_140164785:
            *(float *)(param_1 + 0x24) = fVar30 + *(float *)(param_1 + 0x24);
          }
        }
      }
      if (((*(float *)(param_1 + 0x20) <= 0.0 && *(float *)(param_1 + 0x20) != 0.0) &&
          (*(undefined4 *)(param_1 + 0x20) = 0, *pfVar10 == 270.0)) &&
         (*(float *)(param_1 + 0x24) == 0.0)) {
        if (*(int *)(param_1 + 0x34) == 0) {
          *pfVar10 = 89.0;
          *(undefined4 *)(param_1 + 0x24) = 0xc2b40000;
        }
        else {
          if (DAT_14040b1bc < 197.382) {
            uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
            DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
          }
          *pfVar10 = 91.0;
          *(undefined4 *)(param_1 + 0x24) = 0x42b40000;
          if (DAT_14040b1bc < 174.845) {
            uVar12 = (ulonglong)(uint)(int)DAT_14040b1b4;
            DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
          }
        }
      }
      if (700.0 < *(float *)(param_1 + 0x20)) {
        *(undefined4 *)(param_1 + 0x20) = 0x442f0000;
      }
      if (720.0 < *(float *)(param_1 + 0x24)) {
        *(undefined4 *)(param_1 + 0x24) = 0x44340000;
      }
      if (*(float *)(param_1 + 0x24) <= -720.0 && *(float *)(param_1 + 0x24) != -720.0) {
        *(undefined4 *)(param_1 + 0x24) = 0xc4340000;
      }
      break;
    }
    DAT_14040b1bc = DAT_14040b1bc + 45994.5;
    FUN_14008e514(param_1 + 0x14,iVar15,fVar30 * 200.0);
    uVar12 = FUN_14008e514(param_1 + 0x18);
    fVar30 = fVar30 * 0.25;
switchD_140163cab_caseD_6a:
    fVar30 = *(float *)(param_1 + 0x20) - fVar30;
    *(float *)(param_1 + 0x20) = fVar30;
LAB_140163ec9:
    bVar19 = 0.0 < fVar30;
LAB_140163ecd:
    if (!bVar19) {
LAB_140163ed3:
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    break;
  case 0x78:
switchD_140163cab_caseD_78:
    fVar30 = fVar30 + fVar30;
LAB_1401642dc:
    fVar30 = fVar30 + *(float *)(param_1 + 0x24);
    *(float *)(param_1 + 0x24) = fVar30;
LAB_1401642f0:
    if (1.0 < fVar30) {
LAB_1401642f6:
      *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    }
    break;
  case 0x79:
    uVar12 = FUN_140177fa0(param_1,iVar15,fVar30);
    DAT_14040b1bc = DAT_14040b1bc + 136892.0;
    break;
  case 0x7a:
    fVar30 = fVar30 + *(float *)(param_1 + 0x24);
    *(float *)(param_1 + 0x24) = fVar30;
    while (0.02 <= fVar30) {
      *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - 0.02;
      lVar7 = FUN_1401b4b9c();
      uVar21 = FUN_14008c478(*(float *)(param_1 + 0x1c) - 10.0,*(float *)(param_1 + 0x1c) + 10.0);
      uVar12 = FUN_14019a410(lVar7 + 200,0x44,*(undefined4 *)(param_1 + 0xc),
                             *(undefined4 *)(param_1 + 0x10),uVar21,*(undefined4 *)(param_1 + 0x20),
                             0,0,uVar32);
      DAT_14040b1b8 = DAT_14040b1b8 + 1;
      fVar30 = *(float *)(param_1 + 0x24);
    }
    break;
  case 0x7b:
    if (fVar28 <= 0.5) {
      *(float *)(param_1 + 0x20) = fVar28 + fVar28;
    }
    else {
      *(float *)(param_1 + 0x20) = fVar30 + *(float *)(param_1 + 0x20);
    }
    if (1.0 < *(float *)(param_1 + 0x20)) {
      *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    }
    pfVar10 = (float *)(param_1 + 0x1c);
    fVar28 = (float)FUN_1402cfcd0((*pfVar10 * 3.1415927) / 180.0);
    *(float *)(param_1 + 0x14) = fVar28 * 20.0;
    fVar28 = (float)FUN_1402d0260((*pfVar10 * 3.1415927) / 180.0);
    *(float *)(param_1 + 0x18) = fVar28 * 20.0;
    fVar28 = fVar30 * *(float *)(param_1 + 0x24) + *pfVar10;
    *pfVar10 = fVar28;
    if (360.0 <= fVar28) {
      do {
        fVar28 = fVar28 + -360.0;
      } while (360.0 <= fVar28);
      *pfVar10 = fVar28;
    }
    fVar28 = *pfVar10;
    if (fVar28 < 0.0) {
      do {
        fVar28 = fVar28 + 360.0;
      } while (fVar28 < 0.0);
      *pfVar10 = fVar28;
    }
    uVar12 = FUN_14008c478(fVar30 * -180.0,fVar30 * 180.0);
    fVar30 = extraout_XMM0_Da_00 + *(float *)(param_1 + 0x24);
    *(float *)(param_1 + 0x24) = fVar30;
    if (fVar30 < -180.0) {
      *(undefined4 *)(param_1 + 0x24) = 0xc3340000;
    }
    if (180.0 < *(float *)(param_1 + 0x24)) {
      *(undefined4 *)(param_1 + 0x24) = 0x43340000;
    }
    local_dc = *(float *)(param_1 + 0x10);
    local_ec = *(float *)(param_1 + 0x30);
    local_e0 = *(float *)(param_1 + 0xc);
    local_f0 = *(float *)(param_1 + 0x2c);
    if (32.0 < ABS(local_e0 - local_f0) + ABS(local_dc - local_ec)) {
      FUN_14008bb6c(&local_f0,&local_e0);
      uVar12 = FUN_14008bba4(pfVar10);
    }
    *(int *)(param_1 + 0x34) = 1 - *(int *)(param_1 + 0x34);
    break;
  case 0x7c:
    *(float *)(param_1 + 0x20) = fVar30 * 10.0 + *(float *)(param_1 + 0x20);
    fVar30 = fVar30 * 0.5;
    fVar28 = 0.01;
    goto LAB_140163fe3;
  case 0x7d:
    if (fVar28 <= 0.5) {
      *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30;
    }
    else {
      *(float *)(param_1 + 0x20) = fVar30 + *(float *)(param_1 + 0x20);
    }
    if (*(float *)(param_1 + 0x20) <= 0.0 && *(float *)(param_1 + 0x20) != 0.0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    if (1.0 < *(float *)(param_1 + 0x20)) {
      *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    }
    break;
  case 0x7e:
    fVar30 = fVar30 + *(float *)(param_1 + 0x20);
    *(float *)(param_1 + 0x20) = fVar30;
    if (0.1 <= fVar30) {
      fVar30 = (float)FUN_14008c478();
      *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30;
      lVar7 = FUN_1401b4b9c();
      uVar12 = FUN_14019a410(lVar7 + 200,2,*(undefined4 *)(param_1 + 0xc),
                             *(undefined4 *)(param_1 + 0x10),0,0x3f800000,0,0,uVar32);
      DAT_14040b1bc = DAT_14040b1bc + 149659.0;
    }
    break;
  case 0x7f:
    uVar6 = *(uint *)(param_1 + 0x34);
    uVar12 = (ulonglong)uVar6;
    if ((int)uVar6 < 0) {
      *(float *)(param_1 + 0xc) = *(float *)(param_1 + 0xc) - fVar30 * *(float *)(param_1 + 0x14);
      *(float *)(param_1 + 0x10) = *(float *)(param_1 + 0x10) - fVar30 * *(float *)(param_1 + 0x18);
      if (fVar28 <= 0.0) {
        *(uint *)(param_1 + 0x34) = -uVar6;
        *(undefined4 *)(param_1 + 0x28) = 0x3e800000;
        local_res8 = local_d0;
        uVar32 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
                 basic_string<char,std::char_traits<char>,std::allocator<char>_>
                           (local_d0,"audio/slap.wav");
        local_e0 = *(float *)(param_1 + 0xc);
        local_dc = *(float *)(param_1 + 0x10);
        uVar11 = FUN_1400a6e70();
        uVar12 = FUN_1401a8bf8(uVar11,&local_e0,uVar32);
      }
    }
    else {
      fVar30 = *(float *)(param_1 + 0x20) - fVar30 * 0.8;
      *(float *)(param_1 + 0x20) = fVar30;
      if (fVar30 < 0.0) {
        *(undefined4 *)(param_1 + 0x20) = 0;
      }
    }
    break;
  case 0x80:
    fVar28 = fVar30 * *(float *)(param_1 + 0x14) * 10.0 + *(float *)(param_1 + 0x1c);
    *(float *)(param_1 + 0x1c) = fVar28;
    if (360.0 <= fVar28) {
      *(float *)(param_1 + 0x1c) = fVar28 - 360.0;
    }
    if (*(float *)(param_1 + 0x1c) < 0.0) {
      *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) + 360.0;
    }
    fVar28 = *(float *)(param_1 + 0x20) - fVar30 * 0.5;
    *(float *)(param_1 + 0x20) = fVar28;
LAB_140163f43:
    if (fVar28 <= 0.0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    fVar30 = fVar30 * 100.0;
LAB_140163f56:
    *(float *)(param_1 + 0x18) = fVar30 + *(float *)(param_1 + 0x18);
    break;
  case 0x81:
    if (*(int *)(param_1 + 0x34) == 0) {
      if (0.0 < fVar28) break;
      *(undefined4 *)(param_1 + 0x34) = 1;
      *(undefined4 *)(param_1 + 0x28) = 0x3e000000;
      *(undefined4 *)(param_1 + 0x2c) = *(undefined4 *)(param_1 + 0xc);
      *(undefined4 *)(param_1 + 0x30) = *(undefined4 *)(param_1 + 0x10);
LAB_14016897d:
      DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
      uVar12 = (ulonglong)(uint)(int)DAT_14040b1bc;
      break;
    }
    uVar32 = FUN_1401b4b64();
    uVar12 = FUN_1402564a0(uVar32,*(undefined4 *)(param_1 + 0x38));
    if (uVar12 != 0) {
      fVar28 = 1.0 - *(float *)(param_1 + 0x28) * 8.0;
      fVar30 = 0.0;
      if (0.0 <= fVar28) {
        fVar30 = fVar28;
      }
      fVar28 = 1.0;
      if (fVar30 <= 1.0) {
        fVar28 = fVar30;
      }
      fVar30 = *(float *)(uVar12 + 0x14);
      fVar20 = *(float *)(uVar12 + 0xc);
      *(float *)(param_1 + 0xc) =
           (1.0 - fVar28) * *(float *)(param_1 + 0x2c) +
           (*(float *)(uVar12 + 0x10) * 0.5 + *(float *)(uVar12 + 8)) * fVar28;
      *(float *)(param_1 + 0x10) =
           (1.0 - fVar28) * *(float *)(param_1 + 0x30) + (fVar30 * 0.5 + fVar20) * fVar28;
      break;
    }
    goto LAB_140163ed3;
  case 0x82:
    *(float *)(param_1 + 0x18) = fVar30 * 150.0 + *(float *)(param_1 + 0x18);
    *(float *)(param_1 + 0x1c) = fVar30 * *(float *)(param_1 + 0x24) + *(float *)(param_1 + 0x1c);
switchD_140163cab_caseD_49:
    fVar30 = fVar30 + fVar30;
LAB_140167cfa:
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30;
    break;
  case 0x83:
    if (*(float *)(param_1 + 0x20) <= 0.0) {
      DAT_14040b1b8 = DAT_14040b1b8 + 1;
      if (*(float *)(param_1 + 0x28) <= 1.0) {
        fVar28 = *(float *)(param_1 + 0x24) - fVar30;
      }
      else {
        fVar28 = fVar30 + *(float *)(param_1 + 0x24);
      }
      *(float *)(param_1 + 0x24) = fVar28;
      if (1.0 < fVar28) {
        *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
      }
      *(float *)(param_1 + 0x18) = fVar30 * 150.0 + *(float *)(param_1 + 0x18);
      uVar12 = FUN_14008e514(param_1 + 0x14,iVar15,fVar30 * 100.0);
      if (0.0 < *(float *)(param_1 + 0x18)) {
        uVar12 = FUN_14008bba4(param_1 + 0x1c);
      }
      break;
    }
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30;
LAB_140163df7:
    *(float *)(param_1 + 0x28) = fVar28 + fVar30;
    break;
  case 0x84:
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - (fVar30 + fVar30);
    uVar12 = FUN_14008c478(IMAGE_DOS_HEADER_140000000.e_magic + uVar4,fVar30 * 30.0);
    fVar30 = extraout_XMM0_Da_18 + *(float *)(param_1 + 0x14);
    goto LAB_140167c42;
  case 0x85:
    *(float *)(param_1 + 0x18) = fVar30 * 300.0 + *(float *)(param_1 + 0x18);
    FUN_14008e514(param_1 + 0x14,iVar15,fVar30 * 30.0);
    local_f0 = 0.0;
    local_ec = 0.0;
    local_e0 = *(float *)(param_1 + 0x14);
    local_dc = *(float *)(param_1 + 0x18);
    pfVar10 = &local_f0;
    pfVar14 = &local_e0;
LAB_140163dd0:
    uVar12 = FUN_14008bb6c(pfVar14,pfVar10);
    fVar30 = extraout_XMM0_Da;
    goto LAB_140163dd5;
  case 0x86:
    if (fVar28 <= 0.125) {
      *(float *)(param_1 + 0x24) = fVar28 * 8.0 * *(float *)(param_1 + 0x20);
    }
    else {
      *(float *)(param_1 + 0x24) = (0.25 - fVar28) * 8.0 * *(float *)(param_1 + 0x20);
    }
    if (*(float *)(param_1 + 0x24) <= 0.2 && *(float *)(param_1 + 0x24) != 0.2) {
      *(undefined4 *)(param_1 + 0x24) = 0x3e4ccccd;
    }
    uVar32 = FUN_1401b4b64();
    lVar7 = FUN_1402564a0(uVar32,*(undefined4 *)(param_1 + 0x38));
    uVar12 = 0;
    if (lVar7 == 0) goto LAB_140163ed3;
    DAT_14040b1bc = DAT_14040b1bc + 0.0;
    pfVar10 = (float *)FUN_140255c84(lVar7,&local_e0);
    *(float *)(param_1 + 0xc) = (pfVar10[2] + *pfVar10) * 0.5;
    uVar12 = FUN_140255c84(lVar7,&local_e0);
    *(float *)(param_1 + 0x10) = *(float *)(uVar12 + 0xc) - 42.0;
    if (*(char *)(lVar7 + 0x131) == '\0') {
      fVar30 = *(float *)(param_1 + 0xc) - 2.0;
    }
    else {
      fVar30 = *(float *)(param_1 + 0xc) + 2.0;
    }
    goto LAB_140167531;
  case 0x87:
    *(float *)(param_1 + 0x1c) = *(float *)(param_1 + 0x1c) - fVar30 * 720.0;
    if (fVar28 <= 0.25) {
      *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30 * 3.0;
    }
    else {
      *(float *)(param_1 + 0x20) = fVar30 * 3.0 + *(float *)(param_1 + 0x20);
    }
    if (*(float *)(param_1 + 0x20) <= 0.0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
LAB_1401680db:
    fVar30 = *(float *)(param_1 + 0x1c);
    goto LAB_140164a26;
  case 0x88:
    uVar32 = FUN_1401b4b64();
    lVar7 = FUN_1402564a0(uVar32,*(undefined4 *)(param_1 + 0x38));
    if (lVar7 == 0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
      DAT_14040b1b8 = DAT_14040b1b8 + 0x56;
      uVar12 = 0;
    }
    else {
      puVar13 = (undefined4 *)FUN_1400ace38(lVar7 + 0x3c8,&local_res8,1,0);
      *(undefined4 *)(param_1 + 0xc) = *puVar13;
      uVar12 = FUN_1400ace38(lVar7 + 0x3c8,&local_res8,1,0);
      *(undefined4 *)(param_1 + 0x10) = *(undefined4 *)(uVar12 + 4);
    }
    fVar30 = (0.25 - *(float *)(param_1 + 0x28)) * *(float *)(param_1 + 0x20) * 4.0;
    *(float *)(param_1 + 0x24) = fVar30;
    if (fVar30 < 0.2) {
      *(undefined4 *)(param_1 + 0x24) = 0x3e4ccccd;
    }
    break;
  case 0x89:
    fVar30 = fVar30 / 0.75;
switchD_140163cab_caseD_1a:
    fVar28 = *(float *)(param_1 + 0x20) - fVar30;
    *(float *)(param_1 + 0x20) = fVar28;
    if (fVar28 < 0.0) {
      *(undefined4 *)(param_1 + 0x20) = 0;
    }
LAB_140165871:
    fVar30 = fVar30 + *(float *)(param_1 + 0x24);
LAB_140165877:
    *(float *)(param_1 + 0x24) = fVar30;
    break;
  case 0x8a:
    *(float *)(param_1 + 0x18) = *(float *)(param_1 + 0x18) - fVar30 * 50.0;
    *(float *)(param_1 + 0x20) = fVar30 * 1.5 + *(float *)(param_1 + 0x20);
    fVar28 = *(float *)(param_1 + 0x24) - fVar30;
    *(float *)(param_1 + 0x24) = fVar28;
    if (fVar28 <= 0.0) {
      *(undefined4 *)(param_1 + 0x28) = 0;
    }
    *(float *)(param_1 + 0x1c) = fVar30 * 360.0 + *(float *)(param_1 + 0x1c);
    local_f0 = *(float *)(param_1 + 0xc);
    local_ec = *(float *)(param_1 + 0x10);
    uVar32 = FUN_1401b4b64();
    uVar8 = FUN_140256764(uVar32,&local_f0);
    uVar12 = 0;
    if (uVar8 == 0) break;
LAB_140163d69:
    uVar12 = FUN_140246c58(uVar8);
    break;
  case 0x8b:
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - (fVar30 + fVar30);
    DAT_14040b1b8 = DAT_14040b1b8 + 0x45;
    break;
  case 0x8c:
    local_ec = fVar30 * 100.0 * *(float *)(param_1 + 0x24);
LAB_1401673ae:
    local_ec = local_ec + *(float *)(param_1 + 0x18);
    local_f0 = -*(float *)(param_1 + 0x14);
    *(float *)(param_1 + 0x18) = local_ec;
    local_e0 = 0.0;
    local_dc = 0.0;
    uVar12 = FUN_14008bb6c(&local_f0,&local_e0);
    *(float *)(param_1 + 0x1c) = extraout_XMM0_Da_13;
    if (extraout_XMM0_Da_13 < 45.0) {
      *(undefined4 *)(param_1 + 0x1c) = 0x42340000;
    }
    if (135.0 < *(float *)(param_1 + 0x1c)) {
      *(undefined4 *)(param_1 + 0x1c) = 0x43070000;
    }
LAB_140165bea:
    fVar30 = *(float *)(param_1 + 0x20) - fVar30;
    *(float *)(param_1 + 0x20) = fVar30;
LAB_140165bfb:
    bVar19 = fVar30 == 0.0;
    bVar18 = 0.0 < fVar30;
LAB_140163ff7:
    if (bVar18 || bVar19) break;
    goto LAB_140163ed3;
  case 0x8d:
    if (DAT_14040b1bc < 187.647) {
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
    }
    uVar12 = FUN_140177fa0(param_1,iVar15,fVar30);
    break;
  case 0x8e:
    if (1.5 <= fVar28) {
      DAT_14040b1bc = DAT_14040b1bc + 1.0;
      fVar30 = fVar30 * 0.15 + *(float *)(param_1 + 0x20);
      goto LAB_140164f23;
    }
    if ((*(float *)(param_1 + 0x1c) < 0.0) || (180.0 < *(float *)(param_1 + 0x1c))) {
      bVar19 = true;
    }
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30 * 0.15;
    uVar12 = FUN_14009045c(300);
    fVar30 = 0.1;
    *(float *)(param_1 + 0x14) = extraout_XMM0_Da_26 * *(float *)(param_1 + 0x24) * 0.1;
    if (bVar19) {
      fVar30 = -0.1;
    }
    fVar30 = fVar30 * *(float *)(param_1 + 0x24);
LAB_140167fd1:
    *(float *)(param_1 + 0x18) = fVar30;
    break;
  case 0x8f:
    uVar12 = FUN_1401781fc(param_1);
    break;
  case 0x90:
    if (fVar28 <= 0.5) {
      fVar28 = 0.5 - fVar28;
    }
    else {
      fVar28 = fVar28 - 0.5;
    }
    *(float *)(param_1 + 0x20) = fVar28 + fVar28;
    DAT_14040b1bc = DAT_14040b1bc + 9.0;
    if (0.5 < *(float *)(param_1 + 0x28)) {
      *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) * 3.0;
    }
    fVar28 = 1.0 - (fVar28 + fVar28);
    if (*(float *)(param_1 + 0x28) <= 0.5) {
      fVar28 = fVar28 * 0.8 + 0.2;
    }
    fVar28 = fVar28 * 255.0;
    goto LAB_140169a7f;
  case 0x91:
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30;
    *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar30 * 1.5;
    uVar12 = (ulonglong)(uint)(int)DAT_14040b1bc;
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    if ((*(float *)(param_1 + 0x24) <= 0.0 && *(float *)(param_1 + 0x24) != 0.0) ||
       (*(float *)(param_1 + 0x20) <= 0.0 && *(float *)(param_1 + 0x20) != 0.0)) {
      *(undefined4 *)(param_1 + 0x28) = 0;
      DAT_14040b1bc = DAT_14040b1bc + 263177.0;
    }
    break;
  case 0x92:
    if (0.0 < fVar28) break;
    *(undefined4 *)(param_1 + 8) = 0x105;
    *(undefined1 *)(param_1 + 0x3c) = 0;
    local_res8 = local_d0;
    uVar32 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
             basic_string<char,std::char_traits<char>,std::allocator<char>_>
                       (local_d0,"audio/splat.wav");
    local_e0 = *(float *)(param_1 + 0xc);
    local_dc = *(float *)(param_1 + 0x10);
    uVar11 = FUN_1400a6e70();
    FUN_1401a8bf8(uVar11,&local_e0,uVar32);
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    DAT_14040b1bc = DAT_14040b1bc + 1.0;
    uVar12 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = extraout_XMM0_Da_21;
    DAT_14040b1b8 = DAT_14040b1b8 + 0x4d;
    goto LAB_14016838f;
  case 0x93:
    if (0.1 < fVar28) goto LAB_140164cae;
    fVar30 = fVar30 + fVar30;
    goto LAB_140164c9d;
  case 0x94:
LAB_140164a15:
    fVar30 = *(float *)(param_1 + 0x1c) - fVar30 * 720.0;
    *(float *)(param_1 + 0x1c) = fVar30;
LAB_140164a26:
    if (0.0 <= fVar30) break;
    fVar30 = fVar30 + 360.0;
LAB_140163dd5:
    *(float *)(param_1 + 0x1c) = fVar30;
    break;
  case 0x95:
    if (0.1 <= fVar28) break;
    *(float *)(param_1 + 0x24) = *(float *)(param_1 + 0x24) - fVar30 / 5.0;
    *(float *)(param_1 + 0x20) = *(float *)(param_1 + 0x20) - fVar30 / 10.0;
    DAT_14040b1bc = DAT_14040b1bc + -4521.67;
    if (0.0 < *(float *)(param_1 + 0x20)) goto LAB_1401651c5;
    goto LAB_140163ed3;
  case 0x96:
    if (0.0 < fVar28) break;
    *(undefined4 *)(param_1 + 8) = 0x123;
    *(undefined1 *)(param_1 + 0x3c) = 0;
    local_res8 = local_d0;
    uVar32 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
             basic_string<char,std::char_traits<char>,std::allocator<char>_>
                       (local_d0,"audio/splat.wav");
    local_e0 = *(float *)(param_1 + 0xc);
    local_dc = *(float *)(param_1 + 0x10);
    uVar11 = FUN_1400a6e70();
    FUN_1401a8bf8(uVar11,&local_e0,uVar32);
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    goto LAB_140168351;
  case 0x97:
    if (0.0 < fVar28) break;
    DAT_14040b1b8 = DAT_14040b1b8 + 1;
    *(undefined4 *)(param_1 + 8) = 300;
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    *(undefined1 *)(param_1 + 0x3c) = 0;
    local_res8 = local_d0;
    uVar32 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
             basic_string<char,std::char_traits<char>,std::allocator<char>_>
                       (local_d0,"audio/splat.wav");
    local_e0 = *(float *)(param_1 + 0xc);
    local_dc = *(float *)(param_1 + 0x10);
    uVar11 = FUN_1400a6e70();
    FUN_1401a8bf8(uVar11,&local_e0,uVar32);
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    DAT_14040b1bc = DAT_14040b1bc + 6.0;
LAB_140168559:
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    uVar12 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = extraout_XMM0_Da_22;
LAB_14016838f:
    *(undefined4 *)(param_1 + 0x14) = 0;
    *(undefined4 *)(param_1 + 0x18) = 0x41a00000;
    break;
  case 0x98:
    if (0.0 < fVar28) break;
    *(undefined4 *)(param_1 + 8) = 0x131;
    *(undefined1 *)(param_1 + 0x3c) = 0;
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    local_res8 = local_d0;
    uVar32 = std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
             basic_string<char,std::char_traits<char>,std::allocator<char>_>
                       (local_d0,"audio/splat.wav");
    local_e0 = *(float *)(param_1 + 0xc);
    local_dc = *(float *)(param_1 + 0x10);
    uVar11 = FUN_1400a6e70();
    FUN_1401a8bf8(uVar11,&local_e0,uVar32);
    *(undefined4 *)(param_1 + 0x28) = 0x3f000000;
    if (DAT_14040b1bc < 23.5133) {
      DAT_14040b1b8 = DAT_14040b1b8 - DAT_14040b1b4;
    }
LAB_140168351:
    *(undefined4 *)(param_1 + 0x20) = 0x3f800000;
    *(undefined4 *)(param_1 + 0x24) = 0x3f800000;
    uVar21 = FUN_14008c478();
    *(undefined4 *)(param_1 + 0x1c) = uVar21;
    uVar12 = (ulonglong)(uint)(int)DAT_14040b1bc;
    DAT_14040b1b8 = DAT_14040b1b8 - ((int)DAT_14040b1b4 + (int)DAT_14040b1bc);
    goto LAB_14016838f;
  }
switchD_140163cab_caseD_99:
  if (*(float *)(param_1 + 0x28) <= 0.0) {
    *(undefined4 *)(param_1 + 8) = 0;
  }
  return uVar12;
}
