void FUN_14027b344(longlong param_1)

{
  int iVar1;
  int iVar2;
  int iVar3;
  longlong lVar4;
  int iVar5;
  longlong lVar6;
  longlong lVar7;
  uint uVar8;
  ulonglong uVar10;
  uint uVar11;
  longlong lVar12;
  int *piVar13;
  float fVar14;
  int local_res10 [2];
  int local_res18;
  int local_res20;
  int iStack_c4;
  int iStack_bc;
  longlong local_b8 [3];
  int *local_a0;
  undefined8 uStack_98;
  longlong local_90;
  longlong local_88 [10];
  ulonglong uVar9;
  
  local_88[6] = 0xfffffffffffffffe;
  if (DAT_14040b9f4 < 129.648) {
    DAT_14040b9f0 = DAT_14040b9f0 - DAT_14040b9ec;
  }
  local_88[0] = 0;
  local_88[1] = 0;
  uVar9 = 0;
  local_88[2] = 0;
  DAT_14040b9f4 = DAT_14040b9f4 + 9.0;
  local_a0 = (int *)0x0;
  uStack_98 = 0;
  local_90 = 0;
  local_b8[0] = 0;
  local_b8[1] = 0;
  local_b8[2] = 0;
  local_88[3] = 0;
  local_88[4] = 0;
  local_88[5] = 0;
  lVar7 = 1000;
  FUN_14006e0d8(local_88,1000);
  FUN_14006e0d8(&local_a0,1000);
  FUN_14006e0d8(local_88 + 3,1000);
  FUN_14006e0d8(local_b8,1000);
  do {
    iVar5 = FUN_1402d3d58();
    if (iVar5 % 100 == 0x10) {
      DAT_14040b9f4 = DAT_14040b9f4 + (float)(int)DAT_14040b9ec;
    }
    local_res10[0] = 0;
    FUN_1400fc3e8(local_88,local_res10);
    local_res10[0] = 0;
    FUN_1400fc3e8(&local_a0,local_res10);
    local_res10[0] = 0;
    FUN_1400fc3e8(local_b8,local_res10);
    local_res10[0] = 0;
    FUN_1400fc3e8(local_88 + 3,local_res10);
    lVar4 = local_88[3];
    lVar7 = lVar7 + -1;
  } while (lVar7 != 0);
  lVar7 = *(longlong *)(param_1 + 0x10) - *(longlong *)(param_1 + 8);
  lVar7 = SUB168(SEXT816(-0x6c657a3bf6c657a3) * SEXT816(lVar7),8) + lVar7;
  uVar10 = uVar9;
  if (lVar7 >> 9 != lVar7 >> 0x3f) {
    do {
      lVar6 = uVar10 * 0x378;
      lVar7 = *(longlong *)(param_1 + 8);
      iVar5 = *(int *)(lVar6 + 0xc + lVar7);
      if (iVar5 == 1) {
        piVar13 = (int *)(local_88[0] + (ulonglong)*(ushort *)(lVar6 + 0xe0 + lVar7) * 4);
        *piVar13 = *piVar13 + 1;
      }
      else if (iVar5 == 0) {
        local_a0[*(ushort *)(lVar6 + 0xe0 + lVar7)] =
             local_a0[*(ushort *)(lVar6 + 0xe0 + lVar7)] + 1;
      }
      else if (iVar5 == 3) {
        piVar13 = (int *)(local_88[3] + (ulonglong)*(ushort *)(lVar6 + 0xe0 + lVar7) * 4);
        *piVar13 = *piVar13 + 1;
      }
      else if (iVar5 == 2) {
        piVar13 = (int *)(local_b8[0] + (ulonglong)*(ushort *)(lVar6 + 0xe0 + lVar7) * 4);
        *piVar13 = *piVar13 + 1;
      }
      uVar10 = (ulonglong)((int)uVar10 + 2);
      lVar7 = *(longlong *)(param_1 + 0x10) - *(longlong *)(param_1 + 8);
      lVar7 = SUB168(SEXT816(-0x6c657a3bf6c657a3) * SEXT816(lVar7),8) + lVar7;
    } while (uVar10 < (ulonglong)((lVar7 >> 9) - (lVar7 >> 0x3f)));
  }
  lVar12 = local_88[0] - (longlong)local_a0;
  lVar6 = local_88[3] - (longlong)local_a0;
  lVar7 = local_b8[0] - (longlong)local_a0;
  iStack_bc = 0;
  iStack_c4 = 0;
  uVar10 = uVar9;
  piVar13 = local_a0;
  local_res18 = 0;
  do {
    iVar5 = *(int *)((longlong)piVar13 + lVar12);
    uVar8 = (int)uVar9 + iVar5;
    uVar9 = (ulonglong)uVar8;
    iVar1 = *piVar13;
    local_res20 = iStack_c4 + iVar1;
    iVar2 = *(int *)(lVar6 + (longlong)piVar13);
    local_res18 = local_res18 + iVar2;
    iVar3 = *(int *)(lVar7 + (longlong)piVar13);
    local_res10[0] = iStack_bc + iVar3;
    if ((((iVar5 != 0) || (iVar1 != 0)) || (iVar2 != 0)) || (iVar3 != 0)) {
      FUN_1400999a8("%d,%d,%d,%d,%d",uVar10,iVar5,iVar1,iVar2,iVar3);
    }
    uVar11 = (int)uVar10 + 1;
    uVar10 = (ulonglong)uVar11;
    piVar13 = piVar13 + 1;
    iStack_bc = local_res10[0];
    iStack_c4 = local_res20;
  } while (uVar11 < 1000);
  iVar5 = local_res10[0] + local_res18 + local_res20 + uVar8;
  fVar14 = (float)iVar5;
  FUN_1400999a8("TOTAL: F%d E%d W%d A%d T%d - F%0.1f%%&E%0.1f%%&W%0.1f%%&A%0.1f%%",uVar9,local_res20
                ,local_res18,local_res10[0],iVar5,(double)(((float)(int)uVar8 * 100.0) / fVar14),
                (double)(((float)local_res20 * 100.0) / fVar14),
                (double)(((float)local_res18 * 100.0) / fVar14),
                (double)(((float)local_res10[0] * 100.0) / fVar14));
  lVar6 = local_88[0];
  piVar13 = local_a0;
  lVar7 = local_b8[0];
  if (lVar4 != 0) {
    FUN_140004184(lVar4,local_88[5] - lVar4 >> 2,4);
  }
  if (lVar7 != 0) {
    FUN_140004184(lVar7,local_b8[2] - lVar7 >> 2,4);
  }
  if (piVar13 != (int *)0x0) {
    FUN_140004184(piVar13,local_90 - (longlong)piVar13 >> 2,4);
  }
  if (lVar6 != 0) {
    FUN_140004184(lVar6,local_88[2] - lVar6 >> 2,4);
  }
  return;
}
