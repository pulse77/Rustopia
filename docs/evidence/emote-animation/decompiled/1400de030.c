void FUN_1400de030(longlong param_1,float param_2,float param_3,undefined4 param_4,int param_5)
{
  byte bVar1;
  undefined1 uVar2;
  ushort uVar3;
  undefined2 uVar4;
  longlong lVar5;
  undefined1 uVar6;
  char cVar7;
  byte bVar8;
  undefined1 uVar9;
  undefined1 uVar10;
  int iVar11;
  longlong lVar12;
  longlong lVar13;
  undefined8 uVar14;
  undefined8 uVar15;
  undefined8 *puVar16;
  ulonglong uVar17;
  ulonglong uVar18;
  undefined8 uVar19;
  ulonglong uVar20;
  uint uVar21;
  bool bVar22;
  float fVar23;
  float fVar24;
  float fVar25;
  float fVar26;
  undefined8 in_stack_fffffffffffffeb8;
  float *pfVar27;
  undefined4 uVar29;
  uint7 uVar28;
  undefined8 in_stack_fffffffffffffec0;
  undefined7 uVar31;
  ulonglong uVar30;
  undefined8 in_stack_fffffffffffffec8;
  undefined7 uVar33;
  uint uVar34;
  undefined8 uVar32;
  undefined4 in_stack_fffffffffffffed0;
  undefined3 uVar37;
  uint uVar35;
  undefined4 uVar36;
  undefined1 local_107;
  float local_100;
  float local_fc;
  undefined4 local_f0;
  float local_ec;
  float local_e0;
  float local_dc;
  undefined8 local_d0;
  longlong local_c8;
  longlong local_c0;
  uVar35 = (uint)((ulonglong)in_stack_fffffffffffffeb8 >> 0x20);
  if (param_5 == 0x644) {
    FUN_1400df14c(param_1);
    DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
    return;
  }
  FUN_1400da540(param_1,param_4);
  lVar13 = *(longlong *)(param_1 + 8);
  local_d0 = lVar13 + 0x10;
  fVar23 = *(float *)(lVar13 + 0x1240);
  fVar25 = *(float *)(lVar13 + 0x1248);
  if (DAT_14040a8b0 < 172.883) {
    DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
  }
  bVar1 = *(byte *)(*(longlong *)(param_1 + 8) + 0x1265);
  DAT_14040a8b0 = DAT_14040a8b0 + 162520.0 + 147860.0;
  fVar26 = (float)(int)((fVar25 + fVar23) * 0.5 * 0.03125) * 32.0;
  fVar24 = (float)(int)((*(float *)(lVar13 + 0x124c) + *(float *)(lVar13 + 0x1244)) * 0.5 * 0.03125)
           * 32.0 + (*(float *)(lVar13 + 0x124c) - *(float *)(lVar13 + 0x1244)) * 0.5;
  if ((((fVar26 < 0.0) || (fVar24 < 0.0)) ||
      (lVar12 = FUN_1401b4bb8(), (float)*(int *)(lVar12 + 8) * 32.0 <= fVar26)) ||
     (lVar12 = FUN_1401b4bb8(), (float)*(int *)(lVar12 + 0xc) * 32.0 <= fVar24)) {
    fVar26 = *(float *)(*(longlong *)(param_1 + 8) + 0x1230);
    fVar24 = *(float *)(*(longlong *)(param_1 + 8) + 0x1234);
  }
  uVar21 = (uint)bVar1;
  fVar26 = (fVar25 - fVar23) * 0.5 + fVar26;
  fVar23 = (float)(uVar21 * 8);
  fVar25 = ((fVar24 + param_3) - 2.0) + 10.0;
  DAT_14040a8ac = DAT_14040a8ac + 0x2a;
  fVar24 = ((param_2 + 10.0) - fVar23) * *(float *)(param_1 + 0x48) + fVar26;
  fVar23 = (fVar26 + param_2 + 10.0) - fVar23;
  if (param_5 == 0x28c) {
    iVar11 = FUN_1402d3d58();
    if (iVar11 % 100 == 0x4c) {
      DAT_14040a8b0 = DAT_14040a8b0 + (float)(int)DAT_14040a8a8;
    }
    DAT_14040a8b0 = DAT_14040a8b0 + 147411.0;
    fVar26 = (float)(int)(uVar21 * 0xc + -6);
    fVar23 = fVar23 + fVar26;
    fVar24 = fVar24 + fVar26;
  }
  else if (((param_5 == 0xda) || (param_5 == 0x814)) || ((param_5 == 0x1160 || (param_5 == 0x1e3a)))
          ) {
    fVar25 = fVar25 + 1.0;
  }
  else if (param_5 == 0x18b4) {
    fVar25 = fVar25 + 6.0;
    DAT_14040a8b0 = DAT_14040a8b0 + 7.0;
    fVar26 = (float)(int)(uVar21 * 8 + -4);
    fVar24 = fVar24 + fVar26;
    fVar23 = fVar23 + fVar26;
  }
  else {
    if (param_5 != 0x1142) {
      if (param_5 == 0x640) {
        DAT_14040a8b0 = DAT_14040a8b0 + 1.0;
        fVar26 = (float)(int)(uVar21 * 10 + -5);
        fVar24 = fVar24 + fVar26;
        fVar23 = fVar23 + fVar26;
      }
      else if (((0x2c < param_5 - 0x1812U) ||
               ((0x100000000005U >> ((ulonglong)(param_5 - 0x1812U) & 0x3f) & 1) == 0)) &&
              ((param_5 != 0x1ed0 &&
               (((param_5 != 0x1f32 && (param_5 != 0x2032)) && (param_5 != 0x203a))))))
      goto LAB_1400de416;
    }
    fVar25 = fVar25 + 2.0;
  }
LAB_1400de416:
  uVar31 = (undefined7)((ulonglong)in_stack_fffffffffffffec0 >> 8);
  FUN_1400e28a4(param_1);
  uVar3 = *(ushort *)(lVar13 + 0x20);
  lVar12 = FUN_1400a20d8();
  uVar37 = (undefined3)((uint)in_stack_fffffffffffffed0 >> 8);
  uVar33 = (undefined7)((ulonglong)in_stack_fffffffffffffec8 >> 8);
  local_c8 = (ulonglong)uVar3 * 0x378 + *(longlong *)(lVar12 + 8);
  DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
  lVar12 = (ulonglong)uVar35 << 0x20;
  FUN_1400ea728(param_1);
  uVar3 = *(ushort *)(lVar13 + 0x12);
  lVar13 = FUN_1400a20d8();
  lVar13 = (ulonglong)uVar3 * 0x378 + *(longlong *)(lVar13 + 8);
  local_c0 = lVar13;
  iVar11 = FUN_1402d3d58();
  if (iVar11 % 100 == 0x33) {
    DAT_14040a8b0 = DAT_14040a8b0 + (float)(int)DAT_14040a8a8;
  }
  uVar20 = 0;
  if ((lVar13 == 0) || (local_107 = 1, *(int *)(lVar13 + 0x58) != 8)) {
    local_107 = 0;
  }
  lVar5 = *(longlong *)(param_1 + 8);
  cVar7 = *(char *)(lVar5 + 0x1294);
  iVar11 = *(int *)(lVar5 + 0x1284);
  uVar2 = *(undefined1 *)(lVar5 + 0x1226);
  bVar22 = lVar13 != 0;
  uVar6 = FUN_1400d5f4c();
  uVar35 = CONCAT31(uVar37,iVar11 == 0);
  lVar13 = CONCAT71(uVar33,cVar7 == '\x04');
  uVar14 = CONCAT71((int7)((ulonglong)lVar12 >> 8),local_107);
  cVar7 = FUN_1400efd84(param_1,*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x18',uVar6,
                        bVar22,uVar14,CONCAT71(uVar31,uVar2) & 0xffffffffffffff01,lVar13,uVar35,
                        iVar11 == 0x18,cVar7 == '\x05');
  uVar17 = local_d0;
  uVar29 = (undefined4)((ulonglong)uVar14 >> 0x20);
  if (cVar7 != '\0') {
    uVar35 = (uint)bVar1;
    lVar13 = CONCAT44((int)((ulonglong)lVar13 >> 0x20),
                      *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x12c4));
    FUN_1400e4a9c(param_1);
    DAT_14040a8ac = DAT_14040a8ac + 1;
  }
  lVar12 = *(longlong *)(param_1 + 8);
  uVar21 = 0;
  if ((*(char *)(lVar12 + 0x125e) == '\0') && ((*(byte *)(lVar12 + 0x1224) & 0x24) == 0)) {
    local_d0 = 0;
    uVar14 = FUN_1400eff7c(param_1,*(undefined8 *)(param_1 + 0xa8),&local_d0,0,1,uVar17,lVar12,
                           uVar35);
    uVar29 = (undefined4)((ulonglong)lVar12 >> 0x20);
    local_ec = *(float *)(param_1 + 0x4c);
    local_f0 = *(undefined4 *)(param_1 + 0x48);
    local_100 = 0.0;
    local_fc = 0.0;
    local_dc = fVar25 - local_ec * 8.0;
    local_e0 = fVar24;
    uVar15 = FUN_1401b4b80();
    uVar35 = *(uint *)(param_1 + 0x28);
    lVar13 = CONCAT44(uVar29,2);
    pfVar27 = &local_e0;
    FUN_1402a70d8(uVar15,uVar14,local_d0 & 0xffffffff,local_d0._4_4_,pfVar27,&local_f0,lVar13,uVar35
                  ,0,&local_100,bVar1,0);
    uVar29 = (undefined4)((ulonglong)pfVar27 >> 0x20);
  }
  uVar4 = *(undefined2 *)(uVar17 + 8);
  uVar14 = FUN_1400a20d8();
  lVar12 = FUN_1402788a8(uVar14,uVar4);
  if (*(int *)(lVar12 + 0x58) == 0xd) {
    FUN_1400eaff4(param_1);
  }
  uVar34 = (uint)((ulonglong)lVar13 >> 0x20);
  if ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) == 0) {
    lVar13 = CONCAT44(uVar34,param_4);
LAB_1400de732:
    FUN_1400e6794(param_1);
  }
  else {
    DAT_14040a8ac = DAT_14040a8ac + 0x43;
    if (*(int *)(param_1 + 0x34) == 0) {
      lVar13 = (ulonglong)uVar34 << 0x20;
      goto LAB_1400de732;
    }
  }
  if ((*(char *)(*(longlong *)(param_1 + 8) + 0x125e) == '\0') &&
     ((((*(uint *)(*(longlong *)(param_1 + 8) + 0x1224) >> 2 & 1) == 0 ||
       (*(short *)(uVar17 + 4) != 0)) && (bVar8 = FUN_1400b8f08(), (bVar8 & 2) == 0)))) {
    local_f0 = *(undefined4 *)(param_1 + 0x48);
    local_ec = *(float *)(param_1 + 0x4c);
    local_e0 = 0.0;
    local_dc = 0.0;
    local_fc = local_ec * 9.0 + fVar25;
    local_100 = fVar24;
    uVar14 = FUN_1401b4b80();
    uVar35 = *(uint *)(param_1 + 0x38);
    lVar13 = CONCAT44((int)((ulonglong)lVar13 >> 0x20),2);
    pfVar27 = &local_100;
    FUN_1402a70d8(uVar14,*(undefined8 *)(param_1 + 0xa8),1,0,pfVar27,&local_f0,lVar13,uVar35,0,
                  &local_e0,bVar1,0);
    uVar29 = (undefined4)((ulonglong)pfVar27 >> 0x20);
  }
  uVar14 = CONCAT71((int7)((ulonglong)lVar13 >> 8),bVar1);
  FUN_1400ea14c(param_1);
  FUN_1400e46a4(param_1);
  lVar13 = local_c8;
  if ((local_c8 == 0) || (((byte)((ushort)*(undefined2 *)(local_c8 + 0x72) >> 0xd) & 1) == 0)) {
    uVar35 = 0;
    uVar14 = CONCAT71((int7)((ulonglong)uVar14 >> 8),1);
    FUN_1400ea728(param_1);
  }
  uVar3 = *(ushort *)(uVar17 + 0xe);
  lVar12 = FUN_1400a20d8();
  uVar4 = *(undefined2 *)(uVar17 + 0xe);
  iVar11 = *(int *)((ulonglong)uVar3 * 0x378 + 0x58 + *(longlong *)(lVar12 + 8));
  uVar15 = FUN_1400a20d8();
  lVar12 = FUN_140278860(uVar15,uVar4);
  uVar4 = *(undefined2 *)(uVar17 + 8);
  if (((byte)((ushort)*(undefined2 *)(lVar12 + 0x72) >> 0xd) & 1) == 0) {
    uVar21 = (uint)(iVar11 - 0xfU < 3);
  }
  local_d0 = CONCAT44(local_d0._4_4_,uVar21);
  uVar15 = FUN_1400a20d8();
  lVar12 = FUN_140278860(uVar15,uVar4);
  uVar4 = *(undefined2 *)(uVar17 + 8);
  iVar11 = (int)local_d0;
  if (((byte)((ushort)*(undefined2 *)(lVar12 + 0x72) >> 0xd) & 1) != 0) {
    iVar11 = 2;
  }
  uVar15 = FUN_1400a20d8();
  lVar12 = FUN_1402788a8(uVar15,uVar4);
  if (*(int *)(lVar12 + 0x58) == 0xd) {
    iVar11 = -1;
  }
  if (iVar11 == 0) {
    FUN_1400eaff4(param_1);
  }
  FUN_1400eb55c(param_1);
  if (iVar11 == 1) {
    FUN_1400eaff4(param_1);
  }
  uVar30 = (ulonglong)bVar1;
  uVar15 = CONCAT44(uVar29,*(undefined4 *)(param_1 + 0x2c));
  FUN_1400ebc04(param_1);
  if (iVar11 == 2) {
    uVar30 = (ulonglong)bVar1;
    uVar15 = CONCAT44((int)((ulonglong)uVar15 >> 0x20),*(undefined4 *)(param_1 + 0x2c));
    FUN_1400eaff4(param_1);
  }
  if ((lVar13 != 0) && (((byte)((ushort)*(undefined2 *)(lVar13 + 0x72) >> 0xd) & 1) != 0)) {
    uVar35 = 0;
    uVar14 = CONCAT71((int7)((ulonglong)uVar14 >> 8),1);
    uVar30 = (ulonglong)bVar1;
    uVar15 = CONCAT44((int)((ulonglong)uVar15 >> 0x20),*(undefined4 *)(param_1 + 0x2c));
    FUN_1400ea728(param_1);
  }
  uVar18 = (ulonglong)*(uint *)(param_1 + 0x2c);
  uVar28 = (uint7)((ulonglong)uVar15 >> 8);
  FUN_1400ec338(param_1);
  lVar13 = local_c0;
  if ((local_c0 == 0) || (uVar15 = 1, *(int *)(local_c0 + 0x58) != 8)) {
    uVar15 = 0;
  }
  cVar7 = FUN_1400efd04(param_1,bVar22,uVar15,
                        CONCAT71((int7)(uVar18 >> 8),
                                 *(undefined1 *)(*(longlong *)(param_1 + 8) + 0x1226)) &
                        0xffffffffffffff01,(ulonglong)uVar28 << 8,uVar30,uVar14,uVar35);
  if (cVar7 != '\0') {
    uVar14 = CONCAT44((int)((ulonglong)uVar14 >> 0x20),*(undefined4 *)(param_1 + 0x2c));
    FUN_1400ec798(param_1,*(longlong *)(param_1 + 8),fVar25,
                  *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x12c8),*(undefined2 *)(uVar17 + 10),
                  *(undefined4 *)(param_1 + 0x28),uVar14,bVar1,param_4);
  }
  uVar2 = *(undefined1 *)(*(longlong *)(param_1 + 8) + 0x1226);
  uVar6 = FUN_1400d5f0c(*(longlong *)(param_1 + 8),1);
  uVar9 = FUN_1400d5f74(lVar13);
  uVar10 = FUN_1400d5f4c(*(undefined8 *)(param_1 + 8));
  uVar17 = CONCAT71((int7)((ulonglong)uVar14 >> 8),uVar2) & 0xffffffffffffff01;
  cVar7 = FUN_1400efe28(param_1,*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x18',uVar10,
                        bVar22,uVar9,uVar6,uVar17);
  uVar29 = (undefined4)(uVar17 >> 0x20);
  if (cVar7 != '\0') {
    FUN_1400e4a9c(param_1);
  }
  if (param_5 == 0x6a) {
    if (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\0') {
      *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x12c4) = 0x43870000;
      *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x12c8) = 0x43870000;
      DAT_14040a8b0 = DAT_14040a8b0 + 0.0;
    }
    local_f0 = *(undefined4 *)(param_1 + 0x48);
    local_ec = *(float *)(param_1 + 0x4c);
    local_e0 = 0.0;
    local_dc = 0.0;
    local_fc = local_ec * 9.0 + fVar25;
    local_100 = fVar24;
    uVar14 = FUN_1401b4b80();
    FUN_1402a70d8(uVar14,*(undefined8 *)(param_1 + 0xa8),2,0,&local_100,&local_f0,CONCAT44(uVar29,2)
                  ,*(undefined4 *)(param_1 + 0x30),0,&local_e0,bVar1,0);
    DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
    goto LAB_1400df074;
  }
  if (param_5 == 0x1c7e) {
    if (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\0') {
      *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x12c4) = 0x43870000;
      *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x12c8) = 0x43870000;
    }
    local_f0 = *(undefined4 *)(param_1 + 0x48);
    local_ec = *(float *)(param_1 + 0x4c);
    local_e0 = 0.0;
    local_dc = 0.0;
    local_fc = local_ec * 9.0 + fVar25;
    local_100 = fVar24;
    uVar14 = FUN_1401b4b80();
    uVar15 = 0;
LAB_1400df020:
    uVar19 = 3;
LAB_1400df026:
    uVar36 = *(undefined4 *)(param_1 + 0x30);
    uVar32 = CONCAT44(uVar29,2);
  }
  else {
    if (param_5 == 0x28c) {
      if (bVar1 == 0) {
        local_100 = fVar23 + 2.0;
      }
      else {
        local_100 = fVar23 + -2.0;
      }
      local_e0 = 0.0;
      local_fc = fVar25 + 9.0;
      local_dc = 0.0;
      local_f0 = 0x3f800000;
      local_ec = 1.0;
      uVar14 = FUN_1401b4b80();
      uVar19 = 0;
      uVar15 = 3;
      goto LAB_1400df026;
    }
    if (param_5 == 0x1160) {
      if (bVar1 == 0) {
        local_100 = fVar23 + -5.0;
      }
      else {
        local_100 = fVar23 + 5.0;
      }
      local_e0 = 0.0;
      local_fc = fVar25 + 8.0;
      local_dc = 0.0;
      local_f0 = 0x3f800000;
      local_ec = 1.0;
      uVar14 = FUN_1401b4b80();
      uVar36 = *(undefined4 *)(param_1 + 0x30);
      uVar19 = 2;
      uVar15 = 0;
      uVar32 = CONCAT44(uVar29,2);
    }
    else {
      if (param_5 == 0x640) {
        if (bVar1 == 0) {
          local_100 = fVar23 + 2.0;
        }
        else {
          local_100 = fVar23 + -2.0;
        }
        local_e0 = 0.0;
        local_fc = fVar25 + 7.0;
        local_dc = 0.0;
        local_f0 = 0x3f800000;
        local_ec = 1.0;
        uVar14 = FUN_1401b4b80();
        uVar19 = 1;
        uVar15 = 0;
        goto LAB_1400df026;
      }
      if (param_5 == 0x814) {
        DAT_14040a8ac = DAT_14040a8ac + 1;
        if (bVar1 == 0) {
          local_100 = fVar23 + -4.0;
        }
        else {
          local_100 = fVar23 + 4.0;
        }
        local_e0 = 0.0;
        local_fc = fVar25 + 8.0;
        local_dc = 0.0;
        local_f0 = 0x3f800000;
        local_ec = 1.0;
        uVar14 = FUN_1401b4b80();
        uVar36 = *(undefined4 *)(param_1 + 0x30);
        uVar32 = CONCAT44(uVar29,2);
        uVar19 = 1;
        uVar15 = 1;
      }
      else if (param_5 == 0x1812) {
        if (bVar1 == 0) {
          local_100 = fVar23 + -5.0;
        }
        else {
          local_100 = fVar23 + 5.0;
        }
        local_e0 = 0.0;
        local_fc = fVar25 + 8.0;
        local_dc = 0.0;
        local_f0 = 0x3f800000;
        local_ec = 1.0;
        uVar14 = FUN_1401b4b80();
        uVar19 = 2;
        uVar36 = *(undefined4 *)(param_1 + 0x30);
        uVar15 = 1;
        uVar32 = CONCAT44(uVar29,2);
      }
      else {
        if (param_5 != 0x183e) {
          if (param_5 != 0x1e3a) goto LAB_1400df074;
          if (bVar1 == 0) {
            local_100 = fVar23 + -5.0;
          }
          else {
            local_100 = fVar23 + 5.0;
          }
          local_e0 = 0.0;
          local_fc = fVar25 + 8.0;
          local_dc = 0.0;
          local_f0 = 0x3f800000;
          local_ec = 1.0;
          uVar14 = FUN_1401b4b80();
          uVar15 = 1;
          goto LAB_1400df020;
        }
        if (bVar1 == 0) {
          local_100 = fVar23 + -5.0;
        }
        else {
          local_100 = fVar23 + 5.0;
        }
        local_e0 = 0.0;
        local_fc = fVar25 + 8.0;
        local_dc = 0.0;
        local_f0 = 0x3f800000;
        local_ec = 1.0;
        uVar14 = FUN_1401b4b80();
        uVar19 = 2;
        uVar15 = 2;
        uVar36 = *(undefined4 *)(param_1 + 0x30);
        uVar32 = CONCAT44(uVar29,2);
      }
    }
  }
  FUN_1402a70d8(uVar14,*(undefined8 *)(param_1 + 0xa8),uVar15,uVar19,&local_100,&local_f0,uVar32,
                uVar36,0,&local_e0,bVar1,0);
LAB_1400df074:
  lVar13 = *(longlong *)(param_1 + 8);
  if ((*(byte *)(lVar13 + 0x1226) & 1) == 0) {
    puVar16 = *(undefined8 **)(lVar13 + 0x1600);
    uVar17 = (ulonglong)((longlong)*(undefined8 **)(lVar13 + 0x1608) + (7 - (longlong)puVar16)) >> 3
    ;
    if (*(undefined8 **)(lVar13 + 0x1608) < puVar16) {
      uVar17 = uVar20;
    }
    if (uVar17 != 0) {
      do {
        DAT_14040a8b0 = DAT_14040a8b0 + 6.0;
        (**(code **)(*(longlong *)*puVar16 + 0xe0))();
        puVar16 = puVar16 + 1;
        uVar20 = uVar20 + 1;
      } while (uVar20 != uVar17);
    }
  }
  FUN_1400f0a8c();
  return;
}
