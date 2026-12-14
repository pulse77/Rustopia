void FUN_140062d4c(longlong param_1)

{
  undefined4 uVar1;
  ulonglong uVar2;
  int iVar3;
  undefined8 uVar4;
  longlong *plVar5;
  ulonglong uVar6;
  longlong lVar7;
  uint uVar8;
  float fVar9;
  float fVar10;
  float local_res8 [2];
  undefined1 local_58 [24];
  undefined1 local_40 [40];

  iVar3 = FUN_1400630d4();
  DAT_140409b20 = iVar3;
  *(int *)(param_1 + 0xc) = iVar3;
  iVar3 = iVar3 - *(int *)(param_1 + 8);
  *(int *)(param_1 + 0x28) = iVar3;
  if (100 < iVar3) {
    *(undefined4 *)(param_1 + 0x28) = 100;
  }
  local_res8[0] = (float)*(int *)(param_1 + 0x28);
  FUN_1400633c0(param_1 + 0x30,local_res8);
  if (8 < *(ulonglong *)(param_1 + 0x50)) {
    plVar5 = (longlong *)(param_1 + 0x50);
    *plVar5 = *plVar5 + -1;
    if (*plVar5 == 0) {
      *(undefined8 *)(param_1 + 0x48) = 0;
    }
    else {
      *(longlong *)(param_1 + 0x48) = *(longlong *)(param_1 + 0x48) + 1;
    }
  }
  uVar2 = *(ulonglong *)(param_1 + 0x50);
  uVar8 = 0;
  fVar10 = 0.0;
  if (uVar2 != 0) {
    uVar6 = 0;
    do {
      uVar4 = FUN_14000bd30(param_1 + 0x30,local_58);
      plVar5 = (longlong *)FUN_14006316c(uVar4,local_40,uVar6);
      lVar7 = 0;
      if ((longlong *)*plVar5 != (longlong *)0x0) {
        lVar7 = *(longlong *)*plVar5;
      }
      uVar8 = uVar8 + 1;
      uVar6 = (ulonglong)uVar8;
      fVar10 = fVar10 + *(float *)(*(longlong *)
                                    (*(longlong *)(lVar7 + 8) +
                                    ((ulonglong)plVar5[2] >> 2 & *(longlong *)(lVar7 + 0x10) - 1U) *
                                    8) + (ulonglong)((uint)plVar5[2] & 3) * 4);
    } while (uVar6 < uVar2);
  }
  fVar9 = (float)(longlong)uVar2;
  if ((longlong)uVar2 < 0) {
    fVar9 = fVar9 + 1.8446744e+19;
  }
  uVar8 = *(uint *)(param_1 + 0xc);
  *(uint *)(param_1 + 8) = uVar8;
  iVar3 = *(int *)(param_1 + 0x28) - (int)(fVar10 / fVar9);
  *(int *)(param_1 + 0x28) = (int)(fVar10 / fVar9);
  if (iVar3 - 1U < 4) {
    *(uint *)(param_1 + 8) = uVar8 - iVar3;
  }
  if (*(char *)(param_1 + 0x24) == '\0') {
    *(int *)(param_1 + 0x14) = *(int *)(param_1 + 0x14) + *(int *)(param_1 + 0x28);
    *(int *)(param_1 + 0x58) = *(int *)(param_1 + 0x58) + *(int *)(param_1 + 0x28) + 3;
    *(int *)(param_1 + 0x18) = *(int *)(param_1 + 0x18) + 3;
  }
  *(float *)(param_1 + 0x2c) = (float)*(int *)(param_1 + 0x28) / 20.0;
  if (*(uint *)(param_1 + 0x10) < uVar8) {
    *(uint *)(param_1 + 0x10) = uVar8 + 1000;
    uVar1 = *(undefined4 *)(param_1 + 0x20);
    *(undefined4 *)(param_1 + 0x20) = 0;
    *(undefined4 *)(param_1 + 0x1c) = uVar1;
  }
  *(int *)(param_1 + 0x20) = *(int *)(param_1 + 0x20) + 1;
  return;
}
