
void FUN_1400ea728(longlong param_1,float param_2,float param_3,int param_4,undefined4 param_5,
                  char param_6,undefined1 param_7,char param_8)

{
  byte bVar1;
  undefined1 uVar2;
  ushort uVar3;
  longlong *plVar4;
  bool bVar5;
  bool bVar6;
  char cVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  longlong lVar10;
  undefined8 uVar11;
  longlong lVar12;
  undefined8 uVar13;
  int iVar14;
  longlong *plVar15;
  int *piVar16;
  uint uVar17;
  float fVar18;
  longlong local_res8;
  undefined8 in_stack_fffffffffffffee8;
  float *pfVar19;
  undefined8 *puVar20;
  undefined8 in_stack_fffffffffffffef8;
  undefined8 uVar21;
  undefined4 uVar22;
  undefined8 local_c8;
  undefined8 local_b8;
  longlong local_a8 [2];
  float local_98;
  float local_94;
  
  iVar14 = DAT_14040a8ac + 0x5d;
  if (*(char *)(*(longlong *)(param_1 + 8) + 0x125e) != '\0') {
    DAT_14040a8ac = DAT_14040a8ac + 0x5e;
    return;
  }
  DAT_14040a8ac = iVar14;
  local_res8 = param_1;
  if (param_4 == 0x17b0) {
    lVar10 = FUN_1400a6e70();
    uVar8 = FUN_14028a970(lVar10 + 0x1b0,4);
    cVar7 = FUN_14027d560(uVar8);
    if (cVar7 == '\0') {
      return;
    }
  }
  uVar11 = FUN_1400a6ea0();
  uVar11 = FUN_1402a5bcc(uVar11,(longlong)param_4 & 0xffff,0);
  lVar12 = FUN_1400a20d8();
  uVar8 = (undefined4)((ulonglong)in_stack_fffffffffffffef8 >> 0x20);
  lVar10 = *(longlong *)(param_1 + 8);
  bVar5 = false;
  plVar15 = *(longlong **)(lVar10 + 0x1600);
  local_a8[0] = (longlong)param_4 * 0x378 + *(longlong *)(lVar12 + 8);
  bVar6 = false;
  local_c8 = 0;
  local_b8 = (*(longlong *)(lVar10 + 0x1608) - (longlong)plVar15) + 7U >> 3;
  if (*(longlong **)(lVar10 + 0x1608) < plVar15) {
    local_b8 = 0;
  }
  if (local_b8 != 0) {
    do {
      uVar8 = (undefined4)((ulonglong)in_stack_fffffffffffffee8 >> 0x20);
      plVar4 = (longlong *)*plVar15;
      bVar5 = bVar6;
      if ((*(int *)((longlong)plVar4 + 0x1c) == param_4) && (param_4 != 0)) {
LAB_1400ea875:
        in_stack_fffffffffffffef8 =
             CONCAT71((int7)((ulonglong)in_stack_fffffffffffffef8 >> 8),param_7);
        in_stack_fffffffffffffee8 = CONCAT44(uVar8,param_5);
        (**(code **)(*plVar4 + 0xa8))
                  (plVar4,param_2,param_3,param_4,in_stack_fffffffffffffee8,param_6,
                   in_stack_fffffffffffffef8,param_8);
        DAT_14040a8b0 = DAT_14040a8b0 + 3.0;
        cVar7 = (**(code **)(*plVar4 + 0x138))(plVar4,8);
        if (cVar7 != '\0') {
          bVar5 = true;
        }
      }
      else {
        cVar7 = FUN_1402721c0();
        uVar8 = (undefined4)((ulonglong)in_stack_fffffffffffffee8 >> 0x20);
        if (cVar7 != '\0') goto LAB_1400ea875;
      }
      uVar8 = (undefined4)((ulonglong)in_stack_fffffffffffffef8 >> 0x20);
      plVar15 = plVar15 + 1;
      local_c8 = local_c8 + 1;
      param_1 = local_res8;
      bVar6 = bVar5;
    } while (local_c8 != local_b8);
  }
  lVar10 = local_a8[0];
  if (param_4 == 0) {
    return;
  }
  if (bVar5) {
    return;
  }
  if (((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) != 0) && (param_4 == 0x1450)) {
    return;
  }
  if ((param_8 != '\0') && (*(int *)(local_a8[0] + 0x58) != 0xb)) {
    DAT_14040a8ac = DAT_14040a8ac + 0x3e;
    return;
  }
  DAT_14040a8b0 = DAT_14040a8b0 + 245268.0;
  if (((*(int *)(local_a8[0] + 0x58) == 4) || (*(int *)(local_a8[0] + 0x58) == 7)) ||
     (uVar17 = (uint)(param_8 != '\0'), *(int *)(local_a8[0] + 0x58) == 0x18)) {
    lVar12 = FUN_1400a2050();
    uVar17 = *(uint *)(lVar12 + 0x2ec) / 200 & 1;
    if (DAT_14040a8b0 < 123.235) {
      DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
    }
  }
  if (param_4 == 0x11ee) {
    lVar12 = *(longlong *)(param_1 + 8);
    if (((*(int *)(lVar12 + 0x1284) != 0x12) && ((*(byte *)(lVar12 + 0x1226) & 1) == 0)) &&
       ((*(char *)(lVar12 + 0x1266) == '\0' &&
        ((lVar12 = FUN_1400ad08c(), *(short *)(lVar12 + 8) != 0x10c0 &&
         (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) == '\x04')))))) {
      uVar17 = 2;
      DAT_14040a8b0 = DAT_14040a8b0 + 240144.0;
      goto LAB_1400eaa21;
    }
  }
  else {
LAB_1400eaa21:
    if ((param_4 == 0x1614) && ((*(uint *)(*(longlong *)(param_1 + 8) + 0x1228) >> 5 & 1) != 0)) {
      DAT_14040a8ac = DAT_14040a8ac + 0x42;
      uVar17 = 1;
    }
  }
  if (*(int *)(lVar10 + 0x58) - 0x17U < 2) {
    param_3 = param_3 - *(float *)(param_1 + 0x4c) * 16.0;
  }
  if ((*(int *)(lVar10 + 0x58) == 0x15) && (0xe0 < (byte)param_5)) {
    lVar12 = FUN_1400ad08c(*(undefined8 *)(param_1 + 8));
    uVar3 = *(ushort *)(lVar12 + 2);
    lVar12 = FUN_1400a20d8();
    piVar16 = (int *)(((ulonglong)uVar3 + 1) * 0x378 + *(longlong *)(lVar12 + 8));
    if ((piVar16 != (int *)0x0) && (1 < *piVar16)) {
      param_5 = FUN_1400905d4(piVar16[0x32],param_5,0x3f800000);
    }
  }
  if (((*(byte *)(lVar10 + 0x72) & 1) != 0) && (param_6 != '\0')) {
    param_6 = '\0';
    if (param_4 == 0x974) {
      param_2 = param_2 - *(float *)(param_1 + 0x48) * 3.0;
      goto LAB_1400eab52;
    }
    param_2 = param_2 - *(float *)(param_1 + 0x48) * 8.0;
  }
  if (param_4 == 0x17b0) {
    if (*(char *)(*(longlong *)(param_1 + 8) + 0x1265) == '\0') {
      fVar18 = -4.0;
    }
    else {
      fVar18 = 4.0;
    }
    param_2 = param_2 + fVar18 * *(float *)(param_1 + 0x48);
    param_3 = param_3 + *(float *)(param_1 + 0x4c) * 9.0;
  }
  if ((param_4 == 0xb54) && (1.0 <= *(float *)(*(longlong *)(param_1 + 8) + 0x1324))) {
    uVar17 = 2;
  }
LAB_1400eab52:
  if ((*(int *)(lVar10 + 0x58) == 0x19) && (0xe0 < (byte)param_5)) {
    uVar9 = FUN_1400d9bdc((int)(float)*(int *)(lVar10 + 0x10c));
    param_5 = FUN_1400905d4(uVar9,param_5,0x3f800000);
  }
  if ((*(int *)(*(longlong *)(param_1 + 8) + 0x15e4) != 0) && (0xe0 < (byte)param_5)) {
    param_5 = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x15ec);
    DAT_14040a8ac = DAT_14040a8ac + 0x2a;
  }
  fVar18 = 0.0;
  DAT_14040a8b0 = DAT_14040a8b0 + 7.0;
  if (param_4 == 0xc22) {
    DAT_14040a8b0 = DAT_14040a8b0 + 97971.9;
    param_3 = param_3 - *(float *)(param_1 + 0x4c) * 33.0;
    fVar18 = (float)FUN_14009045c(2000);
    fVar18 = *(float *)(*(longlong *)(param_1 + 8) + 0x1238) / 25.0 + fVar18 * 3.0;
    if (10.0 < fVar18) {
      DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
      fVar18 = 10.0;
    }
    if (fVar18 < -10.0) {
      DAT_14040a8b0 = DAT_14040a8b0 + 21912.0;
      fVar18 = -10.0;
    }
    local_a8[0] = 0;
    DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
    param_2 = param_2 + (fVar18 / 5.0) * *(float *)(param_1 + 0x48);
    local_b8 = *(undefined8 *)(param_1 + 0x48);
    bVar1 = *(byte *)(lVar10 + 0x60);
    uVar2 = *(undefined1 *)(lVar10 + 0x61);
    local_c8 = CONCAT44(param_3,param_2);
    uVar13 = FUN_1401b4b80();
    plVar15 = local_a8;
    puVar20 = &local_c8;
    FUN_1402a70d8(uVar13,uVar11,bVar1 + uVar17,uVar2,puVar20,&local_b8,CONCAT44(uVar8,5),param_5,
                  fVar18,plVar15,param_6,0);
    uVar8 = (undefined4)((ulonglong)puVar20 >> 0x20);
    uVar22 = (undefined4)((ulonglong)plVar15 >> 0x20);
  }
  else {
    local_res8 = CONCAT44(local_res8._4_4_,param_5);
    if (((*(uint *)(lVar10 + 0x58) < 0x28) &&
        ((0xc008500000U >> ((longlong)*(int *)(lVar10 + 0x58) & 0x3fU) & 1) != 0)) &&
       (0xe0 < (byte)param_5)) {
      uVar13 = FUN_1400a20d8();
      local_c8 = FUN_140278860(uVar13,param_4 + 1);
      uVar9 = FUN_1400905d4(*(undefined4 *)(local_c8 + 0xc4),param_5,0x3f800000);
      local_res8 = CONCAT44(local_res8._4_4_,uVar9);
    }
    else {
      local_c8 = local_res8;
    }
    local_b8 = *(undefined8 *)(param_1 + 0x48);
    bVar1 = *(byte *)(lVar10 + 0x60);
    local_a8[0] = 0;
    uVar2 = *(undefined1 *)(lVar10 + 0x61);
    local_98 = param_2;
    local_94 = param_3;
    uVar13 = FUN_1401b4b80();
    plVar15 = local_a8;
    uVar21 = CONCAT44(uVar8,2);
    pfVar19 = &local_98;
    FUN_1402a70d8(uVar13,uVar11,bVar1 + uVar17,uVar2,pfVar19,&local_b8,uVar21,(undefined4)local_res8
                  ,0,plVar15,param_6,0);
    uVar9 = (undefined4)((ulonglong)uVar21 >> 0x20);
    uVar8 = (undefined4)((ulonglong)pfVar19 >> 0x20);
    uVar22 = (undefined4)((ulonglong)plVar15 >> 0x20);
    DAT_14040a8b0 = DAT_14040a8b0 + 9.0;
    if (((*(uint *)(lVar10 + 0x58) < 0x28) &&
        ((0xc008500000U >> ((longlong)*(int *)(lVar10 + 0x58) & 0x3fU) & 1) != 0)) &&
       (0xe0 < (byte)param_5)) {
      uVar8 = FUN_1400905d4(*(undefined4 *)(local_c8 + 200),param_5,0x3f800000);
      local_res8 = CONCAT44(local_res8._4_4_,uVar8);
      uVar17 = uVar17 + 1;
      iVar14 = FUN_1402d3d58();
      if (iVar14 % 100 == 99) {
        DAT_14040a8b0 = DAT_14040a8b0 + (float)(int)DAT_14040a8a8;
      }
      bVar1 = *(byte *)(lVar10 + 0x60);
      local_a8[0] = *(longlong *)(param_1 + 0x48);
      local_98 = 0.0;
      local_94 = 0.0;
      uVar2 = *(undefined1 *)(lVar10 + 0x61);
      local_b8 = CONCAT44(param_3,param_2);
      uVar13 = FUN_1401b4b80();
      pfVar19 = &local_98;
      puVar20 = &local_b8;
      FUN_1402a70d8(uVar13,uVar11,bVar1 + uVar17,uVar2,puVar20,local_a8,CONCAT44(uVar9,2),
                    (undefined4)local_res8,0,pfVar19,param_6,0);
      uVar8 = (undefined4)((ulonglong)puVar20 >> 0x20);
      uVar22 = (undefined4)((ulonglong)pfVar19 >> 0x20);
    }
  }
  local_res8 = 0;
  local_c8 = CONCAT44(param_3,param_2);
  FUN_1400f0508(param_1,lVar10,uVar11,uVar17 + 1 + (uint)*(byte *)(lVar10 + 0x60),
                CONCAT44(uVar8,(uint)*(byte *)(lVar10 + 0x61)),&local_c8,param_1 + 0x48,2,param_5,
                CONCAT44(uVar22,fVar18),&local_res8,param_6);
  return;
}


