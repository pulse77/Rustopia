
void FUN_1400e4a9c(ulonglong param_1,float param_2,undefined8 param_3,undefined4 param_4,
                  undefined4 param_5,int param_6,float param_7,byte param_8)

{
  byte bVar1;
  undefined1 uVar2;
  ushort uVar3;
  longlong *plVar4;
  bool bVar5;
  char cVar6;
  int iVar7;
  undefined4 uVar8;
  longlong lVar9;
  undefined8 uVar10;
  longlong lVar11;
  undefined8 uVar12;
  longlong *plVar13;
  int iVar14;
  ulonglong uVar15;
  ulonglong uVar16;
  int *piVar17;
  uint uVar18;
  float fVar19;
  undefined4 in_XMM2_Dc;
  undefined4 in_XMM2_Dd;
  float fVar20;
  float fVar21;
  float fVar22;
  undefined1 auVar23 [16];
  float fVar24;
  ulonglong local_res8;
  int local_118 [2];
  undefined8 local_110;
  undefined4 local_108;
  float local_100;
  float local_fc;
  undefined4 local_f8;
  float local_f0;
  float local_ec;
  float local_e0;
  float local_dc;
  
  DAT_14040a8b0 = DAT_14040a8b0 + 65327.9;
  uVar16 = 0;
  auVar23._8_4_ = in_XMM2_Dc;
  auVar23._0_8_ = param_3;
  auVar23._12_4_ = in_XMM2_Dd;
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x125e) != '\0') {
    return;
  }
  if ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1224) >> 3 & 1) != 0) {
    return;
  }
  local_res8 = param_1;
  cVar6 = FUN_1400b9544();
  if (cVar6 != '\0') {
    return;
  }
  lVar9 = *(longlong *)(param_1 + 8);
  if (*(char *)(lVar9 + 0x1294) == '\x12') {
    auVar23._0_4_ = (float)param_3 - *(float *)(lVar9 + 0x12b0) * 4.0;
  }
  if (*(char *)(lVar9 + 0x1294) == '\x18') {
    fVar22 = *(float *)(lVar9 + 0x12b0);
    auVar23._0_4_ = auVar23._0_4_ + fVar22;
    param_2 = param_2 - (float)(int)((uint)param_8 * -2 + 1) * (fVar22 + fVar22);
  }
  bVar5 = false;
  DAT_14040a8b0 = DAT_14040a8b0 + 269566.0;
  lVar9 = *(longlong *)(param_1 + 8);
  fVar22 = auVar23._0_4_;
  if ((*(byte *)(lVar9 + 0x1226) & 1) == 0) {
    plVar13 = *(longlong **)(lVar9 + 0x1600);
    uVar15 = (ulonglong)((longlong)*(longlong **)(lVar9 + 0x1608) + (7 - (longlong)plVar13)) >> 3;
    if (*(longlong **)(lVar9 + 0x1608) < plVar13) {
      uVar15 = uVar16;
    }
    if (uVar15 != 0) {
      do {
        plVar4 = (longlong *)*plVar13;
        if (((*(int *)((longlong)plVar4 + 0x1c) == param_6) && (param_6 != 0)) &&
           (param_6 != 0x1a64)) {
          (**(code **)(*plVar4 + 0x70))(plVar4,1,fVar22,param_4,param_5,param_6,param_7,param_8);
          cVar6 = (**(code **)(*plVar4 + 0x138))(plVar4,5);
          if (cVar6 != '\0') {
            bVar5 = true;
          }
        }
        plVar13 = plVar13 + 1;
        uVar16 = uVar16 + 1;
      } while (uVar16 != uVar15);
      param_1 = local_res8;
      if (bVar5) {
        return;
      }
    }
  }
  lVar9 = FUN_1400a20d8();
  fVar24 = 0.0;
  piVar17 = (int *)((longlong)param_6 * 0x378 + *(longlong *)(lVar9 + 8));
  iVar14 = 1;
  iVar7 = DAT_14040a8ac + 1;
  if (piVar17[0x16] == 0x1e) {
    lVar9 = *(longlong *)(param_1 + 8);
    if (((*(char *)(lVar9 + 0x1294) != '\x04') ||
        ((*(int *)(lVar9 + 0x1284) != 0 &&
         (((*(byte *)(lVar9 + 0x1226) & 1) == 0 || (*(int *)(lVar9 + 0x1284) == 0x48)))))) &&
       (*(char *)(lVar9 + 0x1294) != '\x05')) {
      DAT_14040a8ac = DAT_14040a8ac + 2;
      uVar10 = FUN_1400a6ea0();
      local_res8 = FUN_1402a5bcc(uVar10,(longlong)param_6 & 0xffff,0);
      if ((piVar17[0x16] == 0x19) && (0xe0 < (byte)param_5)) {
        if (DAT_14040a8b0 < 40.1538) {
          DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
        }
        uVar8 = FUN_1400d9bdc((int)(float)piVar17[0x43]);
        param_5 = FUN_1400905d4(uVar8,param_5,0x3f800000);
      }
      if (*piVar17 == 0x18ee) {
LAB_1400e4e00:
        iVar14 = 2;
      }
      else {
        cVar6 = FUN_140272198(*piVar17);
        if (cVar6 != '\0') {
          DAT_14040a8ac = DAT_14040a8ac + ((1 - DAT_14040a8a8) - (int)DAT_14040a8b0);
          goto LAB_1400e4e00;
        }
      }
      cVar6 = FUN_140272198(*piVar17);
      if ((cVar6 == '\0') ||
         ((cVar6 = FUN_1400d5f4c(*(undefined8 *)(param_1 + 8)), iVar7 = DAT_14040a8ac, cVar6 == '\0'
          && (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) != '\x18')))) {
        fVar20 = *(float *)(param_1 + 0x48);
        local_110 = *(longlong *)(param_1 + 0x48);
        bVar1 = *(byte *)(piVar17 + 0x18);
        local_100 = 0.0;
        uVar2 = *(undefined1 *)((longlong)piVar17 + 0x61);
        local_fc = 7.0;
        local_f0 = (fVar20 * 7.0 + param_2) - fVar20 * 14.0 * (float)param_8;
        local_ec = fVar22 - *(float *)(param_1 + 0x4c) * 20.0;
        uVar10 = FUN_1401b4b80();
        FUN_1402a70d8(uVar10,local_res8,(uint)bVar1 + iVar14,uVar2,&local_f0,&local_110,5,param_5,
                      (float)(int)((uint)param_8 * -2 + 1) * param_7,&local_100,param_8,0);
        iVar7 = DAT_14040a8ac;
      }
    }
  }
  DAT_14040a8ac = iVar7;
  uVar18 = (uint)param_8;
  lVar9 = *(longlong *)(param_1 + 8);
  cVar6 = *(char *)(lVar9 + 0x1294);
  if (((cVar6 == '\x04') &&
      ((*(int *)(lVar9 + 0x1284) == 0 ||
       (((*(byte *)(lVar9 + 0x1226) & 1) != 0 && (*(int *)(lVar9 + 0x1284) != 0x48)))))) ||
     (cVar6 == '\x05')) {
    if (((*(int *)(lVar9 + 0x1284) != 0) || (*(int *)(lVar9 + 0x1288) != 0x35)) &&
       ((*(uint *)(lVar9 + 0x1224) >> 2 & 1) == 0)) {
      local_f0 = 0.0;
      local_ec = 1.0;
      local_100 = *(float *)(param_1 + 0x48) * *(float *)(lVar9 + 0x12a0);
      local_fc = *(float *)(lVar9 + 0x12a4) * *(float *)(param_1 + 0x4c);
      fVar20 = (float)uVar18;
      local_110 = CONCAT44(fVar22 - *(float *)(param_1 + 0x4c) * 14.0,
                           (*(float *)(param_1 + 0x48) * 8.0 + param_2) -
                           *(float *)(param_1 + 0x48) * 16.0 * fVar20);
      uVar10 = FUN_1401b4b80();
      FUN_1402a70d8(uVar10,*(undefined8 *)(param_1 + 0x88),9,0,&local_110,&local_100,5,param_4,
                    param_7,&local_f0,param_8,0);
      DAT_14040a8ac = DAT_14040a8ac + 1;
      lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
      local_118[0] = FUN_14027d6ac(*(undefined2 *)(lVar9 + 2));
      if (DAT_14040a8b0 < 169.094) {
        DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
      }
      if ((local_118[0] != 1) && (0x9b < (byte)param_4)) {
        DAT_14040a8b0 = DAT_14040a8b0 + 2.0;
        lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
        uVar3 = *(ushort *)(lVar9 + 2);
        lVar9 = FUN_1400a20d8();
        uVar8 = FUN_1400905d4(*(undefined4 *)
                               (((ulonglong)uVar3 + 1) * 0x378 + *(longlong *)(lVar9 + 8) + 0xc4),
                              param_5,0x3f800000);
        DAT_14040a8b0 = DAT_14040a8b0 + 8.0;
        local_res8 = CONCAT44(local_res8._4_4_,uVar8);
        lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
        uVar3 = *(ushort *)(lVar9 + 2);
        lVar9 = FUN_1400a20d8();
        uVar8 = (undefined4)local_res8;
        if ((*(int *)((ulonglong)uVar3 * 0x378 + 0x58 + *(longlong *)(lVar9 + 8)) == 0x19) &&
           (0xe0 < (byte)local_res8)) {
          lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
          uVar3 = *(ushort *)(lVar9 + 2);
          lVar9 = FUN_1400a20d8();
          lVar9 = (ulonglong)uVar3 * 0x378 + *(longlong *)(lVar9 + 8);
          if (lVar9 == 0) {
            fVar19 = 0.0;
          }
          else {
            fVar19 = (float)*(int *)(lVar9 + 0x10c);
          }
          uVar8 = FUN_1400d9bdc((int)fVar19);
          uVar8 = FUN_1400905d4(uVar8,local_res8 & 0xffffffff,0x3f800000);
          local_res8 = CONCAT44(local_res8._4_4_,uVar8);
        }
        lVar9 = *(longlong *)(param_1 + 8);
        if ((*(int *)(lVar9 + 0x15e4) != 0) && (0xe0 < (byte)uVar8)) {
          local_res8 = CONCAT44(local_res8._4_4_,*(undefined4 *)(lVar9 + 0x15ec));
        }
        lVar9 = FUN_1400ad08c(lVar9);
        if ((*(short *)(lVar9 + 2) == 0x1aec) &&
           ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0)) {
          local_110 = 0;
          local_108 = 0;
          FUN_14011dd10(*(longlong *)(param_1 + 8),&local_res8,&local_110);
        }
        local_f0 = 0.0;
        local_ec = 1.0;
        local_100 = *(float *)(param_1 + 0x48) * *(float *)(*(longlong *)(param_1 + 8) + 0x12a0);
        local_fc = *(float *)(param_1 + 0x4c) * *(float *)(*(longlong *)(param_1 + 8) + 0x12a4);
        local_110 = CONCAT44(fVar22 - *(float *)(param_1 + 0x4c) * 14.0,
                             (*(float *)(param_1 + 0x48) * 8.0 + param_2) -
                             *(float *)(param_1 + 0x48) * 16.0 * fVar20);
        uVar10 = FUN_1401b4b80();
        iVar7 = local_118[0];
        FUN_1402a70d8(uVar10,*(undefined8 *)(param_1 + 0x88),local_118[0],0,&local_110,&local_100,5,
                      (undefined4)local_res8,param_7,&local_f0,param_8,0);
        cVar6 = FUN_14027d68c(iVar7);
        if (cVar6 != '\0') {
          lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
          uVar3 = *(ushort *)(lVar9 + 2);
          lVar9 = FUN_1400a20d8();
          uVar8 = FUN_1400905d4(*(undefined4 *)
                                 (((ulonglong)uVar3 + 1) * 0x378 + *(longlong *)(lVar9 + 8) + 200),
                                param_5,0x3f800000);
          local_res8 = CONCAT44(local_res8._4_4_,uVar8);
          lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
          uVar3 = *(ushort *)(lVar9 + 2);
          lVar9 = FUN_1400a20d8();
          uVar8 = (undefined4)local_res8;
          if ((*(int *)((ulonglong)uVar3 * 0x378 + 0x58 + *(longlong *)(lVar9 + 8)) == 0x19) &&
             (0xe0 < (byte)local_res8)) {
            DAT_14040a8b0 = DAT_14040a8b0 + 7.0;
            lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
            uVar3 = *(ushort *)(lVar9 + 2);
            lVar9 = FUN_1400a20d8();
            lVar9 = (ulonglong)uVar3 * 0x378 + *(longlong *)(lVar9 + 8);
            if (lVar9 == 0) {
              fVar19 = 0.0;
            }
            else {
              fVar19 = (float)*(int *)(lVar9 + 0x10c);
            }
            uVar8 = FUN_1400d9bdc((int)fVar19);
            uVar8 = FUN_1400905d4(uVar8,local_res8 & 0xffffffff,0x3f800000);
            local_res8 = CONCAT44(local_res8._4_4_,uVar8);
          }
          if ((*(int *)(*(longlong *)(param_1 + 8) + 0x15e4) != 0) && (0xe0 < (byte)uVar8)) {
            DAT_14040a8b0 = DAT_14040a8b0 + 8.0;
            local_res8 = CONCAT44(local_res8._4_4_,
                                  *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x15ec));
          }
          lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
          if ((*(short *)(lVar9 + 2) == 0x1aec) &&
             ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0)) {
            DAT_14040a8ac = DAT_14040a8ac + 0x67;
            local_110 = 0;
            local_108 = 0;
            FUN_14011dd10(*(undefined8 *)(param_1 + 8),&local_res8,&local_110);
          }
          local_f0 = 0.0;
          local_ec = 1.0;
          local_100 = *(float *)(*(longlong *)(param_1 + 8) + 0x12a0) * *(float *)(param_1 + 0x48);
          local_fc = *(float *)(param_1 + 0x4c) * *(float *)(*(longlong *)(param_1 + 8) + 0x12a4);
          local_110 = CONCAT44(fVar22 - *(float *)(param_1 + 0x4c) * 14.0,
                               (*(float *)(param_1 + 0x48) * 8.0 + param_2) -
                               *(float *)(param_1 + 0x48) * 16.0 * fVar20);
          uVar10 = FUN_1401b4b80();
          FUN_1402a70d8(uVar10,*(undefined8 *)(param_1 + 0x88),iVar7 + 1,0,&local_110,&local_100,5,
                        (undefined4)local_res8,param_7,&local_f0,param_8,0);
        }
      }
    }
    goto LAB_1400e5d21;
  }
  if ((*(uint *)(lVar9 + 0x1224) >> 2 & 1) == 0) {
    if (cVar6 == '\n') {
      lVar9 = FUN_1400ad08c();
      uVar3 = *(ushort *)(lVar9 + 2);
      lVar9 = FUN_1400a20d8();
      lVar9 = (ulonglong)uVar3 * 0x378 + *(longlong *)(lVar9 + 8);
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
      if (*(int *)(lVar9 + 8) == 2) {
        lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
        uVar3 = *(ushort *)(lVar11 + 2);
        lVar11 = FUN_1400a20d8();
        DAT_14040a8ac = DAT_14040a8ac + 1;
        param_4 = FUN_1400905d4(*(undefined4 *)
                                 (((ulonglong)uVar3 + 1) * 0x378 + *(longlong *)(lVar11 + 8) + 200),
                                param_5,0x3f800000);
      }
      if (*(int *)(lVar9 + 0x58) == 0x19) {
        DAT_14040a8ac = DAT_14040a8ac + 1;
        uVar8 = FUN_1400d9bdc((int)(float)*(int *)(lVar9 + 0x10c));
        param_4 = FUN_1400905d4(uVar8,param_4,0x3f800000);
      }
      local_fc = *(float *)(param_1 + 0x4c);
      local_ec = 1.0;
      fVar19 = (float)(int)(uVar18 * -0x10 + 8);
      local_f0 = ((float)uVar18 + (float)uVar18) - 1.0;
      local_100 = *(float *)(param_1 + 0x48);
      fVar20 = (float)(int)(uVar18 * -2 + 1) * param_7;
      local_110 = CONCAT44(fVar22 - local_fc * 14.0,fVar19 * *(float *)(param_1 + 0x48) + param_2);
      uVar12 = FUN_1401b4b80();
      uVar10 = *(undefined8 *)(param_1 + 0x98);
LAB_1400e58a6:
      FUN_1402a70d8(uVar12,uVar10,0,0,&local_110,&local_100,5,param_4,fVar20,&local_f0,param_8,0);
    }
    else {
      if (cVar6 != '\v') {
        if (((*(int *)(lVar9 + 0x1284) == 0x18) && (cVar6 == '\x04')) && (param_8 != 0)) {
          param_7 = -param_7;
        }
        local_100 = *(float *)(param_1 + 0x48);
        local_fc = *(float *)(param_1 + 0x4c);
        local_f0 = 0.0;
        local_ec = 1.0;
        fVar19 = (float)(int)(uVar18 * -0x10 + 8);
        fVar20 = (float)(int)(uVar18 * -2 + 1) * param_7;
        local_110 = CONCAT44(fVar22 - local_fc * 14.0,fVar19 * *(float *)(param_1 + 0x48) + param_2)
        ;
        uVar12 = FUN_1401b4b80();
        uVar10 = *(undefined8 *)(param_1 + 0x60);
        goto LAB_1400e58a6;
      }
      lVar9 = FUN_1400ad08c();
      uVar3 = *(ushort *)(lVar9 + 2);
      lVar9 = FUN_1400a20d8();
      lVar9 = (ulonglong)uVar3 * 0x378 + *(longlong *)(lVar9 + 8);
      DAT_14040a8ac = DAT_14040a8ac + 0x2d;
      if (*(int *)(lVar9 + 8) == 2) {
        lVar11 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
        uVar3 = *(ushort *)(lVar11 + 2);
        lVar11 = FUN_1400a20d8();
        param_4 = FUN_1400905d4(*(undefined4 *)
                                 (((ulonglong)uVar3 + 1) * 0x378 + *(longlong *)(lVar11 + 8) + 200),
                                param_5,0x3f800000);
      }
      if (*(int *)(lVar9 + 0x58) == 0x19) {
        uVar8 = FUN_1400d9bdc((int)(float)*(int *)(lVar9 + 0x10c));
        param_4 = FUN_1400905d4(uVar8,param_4,0x3f800000);
      }
      local_100 = *(float *)(param_1 + 0x48);
      local_fc = *(float *)(param_1 + 0x4c);
      local_f0 = 0.0;
      local_ec = 2.0;
      fVar19 = (float)(int)(uVar18 * -0x10 + 8);
      fVar20 = (float)(int)(uVar18 * -2 + 1) * param_7;
      local_110 = CONCAT44(fVar22 - local_fc * 14.0,fVar19 * *(float *)(param_1 + 0x48) + param_2);
      uVar10 = FUN_1401b4b80();
      FUN_1402a70d8(uVar10,*(undefined8 *)(param_1 + 0x98),1,0,&local_110,&local_100,5,param_4,
                    fVar20,&local_f0,param_8,0);
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
    }
    if ((0xe0 < (byte)param_5) &&
       (lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8)), *(short *)(lVar9 + 2) != 0)) {
      lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
      uVar3 = *(ushort *)(lVar9 + 2);
      lVar9 = FUN_1400a20d8();
      lVar11 = (ulonglong)uVar3 * 0x378 + *(longlong *)(lVar9 + 8);
      iVar7 = *(int *)(lVar11 + 8);
      lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
      if ((*(short *)(lVar9 + 2) == 0x13e0) &&
         ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) != 0)) {
        iVar7 = 1;
        DAT_14040a8b0 = DAT_14040a8b0 + 119844.0;
      }
      if (iVar7 != 1) {
        local_res8 = CONCAT44(local_res8._4_4_,param_5);
        lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
        uVar3 = *(ushort *)(lVar9 + 2);
        lVar9 = FUN_1400a20d8();
        lVar9 = ((ulonglong)uVar3 + 1) * 0x378 + *(longlong *)(lVar9 + 8);
        uVar8 = param_5;
        local_110 = lVar9;
        if (*(int *)(lVar11 + 0x58) == 0x19) {
          uVar8 = FUN_1400d9bdc((int)(float)*(int *)(lVar11 + 0x10c));
          uVar8 = FUN_1400905d4(uVar8,param_5,0x3f800000);
          local_res8 = CONCAT44(local_res8._4_4_,uVar8);
        }
        local_118[0] = FUN_1400905d4(*(undefined4 *)(lVar9 + 0xc4),uVar8,0x3f800000);
        lVar9 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
        if ((*(short *)(lVar9 + 2) == 0x1aec) &&
           ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0)) {
          local_100 = 0.0;
          local_fc = 0.0;
          local_f8 = 0;
          FUN_14011dd10(*(longlong *)(param_1 + 8),local_118,&local_100);
        }
        local_100 = *(float *)(param_1 + 0x48);
        local_fc = *(float *)(param_1 + 0x4c);
        lVar9 = *(longlong *)(param_1 + 0xe0);
        local_f0 = 0.0;
        local_ec = 1.0;
        local_e0 = fVar19 * *(float *)(param_1 + 0x48) + param_2;
        local_dc = fVar22 - local_fc * 14.0;
        iVar14 = *(int *)(lVar9 + 0x80);
        uVar10 = FUN_1401b4b80();
        FUN_1402a70d8(uVar10,lVar9,(longlong)iVar7 % (longlong)iVar14 & 0xffffffff,
                      (longlong)iVar7 / (longlong)iVar14 & 0xffffffff,&local_e0,&local_100,1,
                      local_118[0],fVar20,&local_f0,param_8,0);
        cVar6 = FUN_14027d68c(iVar7);
        if (cVar6 != '\0') {
          local_f0 = *(float *)(param_1 + 0x48);
          local_ec = *(float *)(param_1 + 0x4c);
          local_e0 = 0.0;
          local_dc = 1.0;
          local_100 = fVar19 * local_f0 + param_2;
          local_fc = fVar22 - local_ec * 14.0;
          iVar14 = *(int *)(*(longlong *)(param_1 + 0xe0) + 0x80);
          uVar8 = FUN_1400905d4(*(undefined4 *)(local_110 + 200),local_res8 & 0xffffffff,0x3f800000)
          ;
          uVar10 = FUN_1401b4b80();
          FUN_1402a70d8(uVar10,*(undefined8 *)(param_1 + 0xe0),
                        (longlong)(iVar7 + 1) % (longlong)iVar14 & 0xffffffff,
                        (longlong)(iVar7 + 1) / (longlong)iVar14 & 0xffffffff,&local_100,&local_f0,1
                        ,uVar8,fVar20,&local_e0,param_8,0);
        }
      }
    }
  }
  if (piVar17[0x16] == 0xb) {
    uVar10 = FUN_1400a6ea0();
    uVar10 = FUN_1402a5bcc(uVar10,(undefined2)param_6,0);
    if (piVar17[0x16] == 0x19) {
      DAT_14040a8ac = DAT_14040a8ac + 6;
      uVar8 = FUN_1400d9bdc((int)(float)piVar17[0x43]);
      param_5 = FUN_1400905d4(uVar8,param_5,0x3f800000);
    }
    local_f0 = *(float *)(param_1 + 0x48);
    local_ec = *(float *)(param_1 + 0x4c);
    local_e0 = 0.0;
    uVar2 = *(undefined1 *)((longlong)piVar17 + 0x61);
    iVar7 = piVar17[0x18];
    local_dc = 1.0;
    local_100 = (local_f0 * 8.0 + param_2) - local_f0 * 16.0 * (float)uVar18;
    local_fc = fVar22 - *(float *)(param_1 + 0x4c) * 14.0;
    uVar12 = FUN_1401b4b80();
    FUN_1402a70d8(uVar12,uVar10,(char)iVar7,uVar2,&local_100,&local_f0,5,param_5,
                  (float)(int)(uVar18 * -2 + 1) * param_7,&local_e0,param_8,0);
  }
LAB_1400e5d21:
  lVar9 = *(longlong *)(param_1 + 8);
  if (((*(int *)(lVar9 + 0x1284) == 0x18) && (*(char *)(lVar9 + 0x1294) == '\x04')) &&
     ((*(byte *)(lVar9 + 0x1226) & 1) == 0)) {
    if (param_8 != 0) {
      param_7 = -param_7;
    }
    local_e0 = 0.0;
    local_dc = 1.0;
    local_ec = *(float *)(param_1 + 0x4c) * *(float *)(lVar9 + 0x12a4);
    local_f0 = *(float *)(lVar9 + 0x12a0) * *(float *)(param_1 + 0x48);
    local_fc = fVar22 - *(float *)(param_1 + 0x4c) * 14.0;
    local_100 = (*(float *)(param_1 + 0x48) * 8.0 + param_2) -
                *(float *)(param_1 + 0x48) * 16.0 * (float)uVar18;
    uVar10 = FUN_1401b4b80();
    FUN_1402a70d8(uVar10,*(undefined8 *)(param_1 + 0x88),9,0,&local_100,&local_f0,5,0xff80,param_7,
                  &local_e0,param_8,0);
  }
  if (param_6 == 0xce4) {
    fVar20 = *(float *)(param_1 + 0x48);
    fVar19 = *(float *)(param_1 + 0x4c);
    cVar6 = FUN_1400d5f0c(*(undefined8 *)(param_1 + 8),1);
    if ((cVar6 == '\0') && (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) != '\f')) {
      DAT_14040a8b0 = DAT_14040a8b0 + 61421.9;
      fVar21 = (float)(int)(uVar18 * -0x10 + 8) * *(float *)(param_1 + 0x48);
      fVar22 = fVar22 - *(float *)(param_1 + 0x4c) * 20.0;
    }
    else {
      DAT_14040a8ac = DAT_14040a8ac + 2;
      fVar21 = *(float *)(param_1 + 0x48) * 15.0;
      fVar22 = (float)(int)(*(float *)(*(longlong *)(param_1 + 8) + 0x1234) * 0.03125) * 32.0 - 3.0;
    }
    fVar21 = fVar21 + param_2;
    cVar6 = FUN_1400d5f0c(*(undefined8 *)(param_1 + 8),1);
    if ((cVar6 != '\0') || (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x04')) {
      FUN_14009045c(400);
      fVar24 = (float)FUN_1400904ec();
      fVar20 = fVar20 * (fVar24 * 0.25 + 1.0);
      FUN_14009045c(400);
      fVar24 = (float)FUN_1400904ec();
      fVar19 = fVar19 * (fVar24 * 0.25 + 1.0);
      FUN_14009045c(400);
      fVar24 = (float)FUN_1400904ec();
      fVar21 = fVar21 - fVar24 * 2.0;
      fVar22 = fVar22 - fVar24 * 2.0;
      if (DAT_14040a8b0 < 65.4122) {
        DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
      }
      fVar24 = (float)FUN_14009045c(400);
      fVar24 = fVar24 * 6.0;
    }
    uVar10 = FUN_1400a6ea0();
    uVar10 = FUN_1402a5bcc(uVar10,0xce4,0);
    local_e0 = 0.0;
    local_dc = 0.0;
    uVar2 = *(undefined1 *)((longlong)piVar17 + 0x61);
    iVar7 = piVar17[0x18];
    local_100 = fVar21;
    local_fc = fVar22;
    local_f0 = fVar20;
    local_ec = fVar19;
    uVar12 = FUN_1401b4b80();
    FUN_1402a70d8(uVar12,uVar10,(char)iVar7,uVar2,&local_100,&local_f0,1,param_5,fVar24,&local_e0,0,
                  0);
    DAT_14040a8b0 = DAT_14040a8b0 + 2.0;
  }
  return;
}


