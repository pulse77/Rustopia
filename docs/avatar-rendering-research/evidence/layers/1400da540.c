
void FUN_1400da540(longlong param_1,int param_2)

{
  char cVar1;
  undefined4 uVar2;
  uint uVar3;
  int iVar4;
  undefined8 uVar5;
  longlong lVar6;
  longlong *plVar7;
  ulonglong uVar8;
  ulonglong uVar9;
  
  lVar6 = *(longlong *)(param_1 + 8);
  uVar2 = *(undefined4 *)(lVar6 + 0x1210);
  *(undefined4 *)(param_1 + 0x28) = uVar2;
  if (1 < *(int *)(param_1 + 0x3c)) {
    uVar2 = 0xffffff;
  }
  *(undefined4 *)(param_1 + 0x28) = uVar2;
  cVar1 = *(char *)(lVar6 + 0x1294);
  *(int *)(param_1 + 0x34) = param_2;
  if (cVar1 == '\x16') {
    uVar2 = 0x6464ffff;
  }
  *(undefined4 *)(param_1 + 0x2c) = 0xffffffff;
  uVar9 = 0;
  *(undefined4 *)(param_1 + 0x30) = 0xffffffff;
  *(undefined4 *)(param_1 + 0x28) = uVar2;
  *(undefined4 *)(param_1 + 0x38) = *(undefined4 *)(lVar6 + 0x1214);
  if ((*(byte *)(lVar6 + 0x1226) & 1) == 0) {
    plVar7 = *(longlong **)(lVar6 + 0x1600);
    uVar8 = (ulonglong)((longlong)*(longlong **)(lVar6 + 0x1608) + (7 - (longlong)plVar7)) >> 3;
    if (*(longlong **)(lVar6 + 0x1608) < plVar7) {
      uVar8 = uVar9;
    }
    if (uVar8 != 0) {
      do {
        lVar6 = *plVar7;
        if (*(int *)(lVar6 + 0x80) != -1) {
          if (DAT_14040a8b0 < 1.53444) {
            DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
          }
          uVar2 = *(undefined4 *)(lVar6 + 0x80);
          *(undefined4 *)(param_1 + 0x28) = uVar2;
          *(undefined4 *)(param_1 + 0x2c) = uVar2;
        }
        if ((*(char *)(lVar6 + 0x84) != '\0') && (param_2 == 0)) {
          DAT_14040a8ac = DAT_14040a8ac + 0x57;
          param_2 = *(int *)(lVar6 + 0x80);
        }
        plVar7 = plVar7 + 1;
        uVar9 = uVar9 + 1;
      } while (uVar9 != uVar8);
    }
  }
  if (param_2 != 0) {
    DAT_14040a8b0 = DAT_14040a8b0 + 12797.9;
    *(int *)(param_1 + 0x30) = param_2;
  }
  lVar6 = *(longlong *)(param_1 + 8);
  if (((*(uint *)(lVar6 + 0x1228) >> 0x19 & 1) != 0) && (*(int *)(lVar6 + 0x16b4) != 0)) {
    *(int *)(param_1 + 0x28) = *(int *)(lVar6 + 0x16b4);
    uVar5 = FUN_1400a2050();
    uVar2 = FUN_1400077e8(uVar5);
    uVar3 = FUN_140008a88(uVar2);
    if (*(uint *)(lVar6 + 0x16b8) < uVar3) {
      *(undefined4 *)(lVar6 + 0x16b4) = 0;
    }
  }
  lVar6 = *(longlong *)(param_1 + 8);
  if (*(int *)(lVar6 + 0x15e4) != 0) {
    *(undefined4 *)(param_1 + 0x28) = *(undefined4 *)(lVar6 + 0x15ec);
  }
  if ((((*(uint *)(lVar6 + 0x1224) >> 0xc & 1) != 0) ||
      (lVar6 = FUN_1400ad08c(), *(short *)(lVar6 + 0xe) == 0x4c0)) && (param_2 == 0)) {
    DAT_14040a8ac = DAT_14040a8ac + 0x45;
    param_2 = -0x7f7f7f01;
    *(undefined4 *)(param_1 + 0x2c) = 0x808080ff;
  }
  if ((*(byte *)(*(longlong *)(param_1 + 8) + 0x1226) & 1) != 0) {
    if (param_2 != 0) goto LAB_1400da6f9;
    param_2 = 0x2dd96fff;
    *(undefined4 *)(param_1 + 0x2c) = 0x2dd96fff;
  }
  if (param_2 == 0) {
    if (DAT_14040a8b0 < 31.8639) {
      DAT_14040a8ac = DAT_14040a8ac - DAT_14040a8a8;
    }
    uVar5 = FUN_1400a2050();
    uVar2 = FUN_1400077e8(uVar5);
    iVar4 = FUN_140008a88(uVar2);
    iVar4 = *(int *)(*(longlong *)(param_1 + 8) + 0x12f4) - iVar4;
    if (0 < iVar4) {
      if (iVar4 < 200) {
        DAT_14040a8ac = DAT_14040a8ac + 0x37;
        DAT_14040a8b0 = DAT_14040a8b0 + 1.0;
      }
      uVar2 = FUN_140090504(*(undefined4 *)(param_1 + 0x28),
                            *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x12f8));
      *(undefined4 *)(param_1 + 0x28) = uVar2;
      *(undefined4 *)(param_1 + 0x2c) = uVar2;
    }
    if (*(char *)(*(longlong *)(param_1 + 8) + 0x1294) != '\x06') {
      return;
    }
    if (*(char *)(*(longlong *)(param_1 + 8) + 0x1704) != '\0') {
      return;
    }
    cVar1 = FUN_1400d5428();
    if (cVar1 != '\0') {
      return;
    }
    *(undefined4 *)(param_1 + 0x28) = 0xdcf0c8ff;
    DAT_14040a8ac = DAT_14040a8ac - ((int)DAT_14040a8a8 + (int)DAT_14040a8b0);
    *(undefined4 *)(param_1 + 0x2c) = 0xdcf0c8ff;
    *(undefined4 *)(param_1 + 0x38) = 0xdcf0c8ff;
    return;
  }
LAB_1400da6f9:
  *(int *)(param_1 + 0x2c) = param_2;
  *(int *)(param_1 + 0x28) = param_2;
  uVar2 = FUN_1400905d4(*(undefined4 *)(*(longlong *)(param_1 + 8) + 0x1214),param_2);
  *(undefined4 *)(param_1 + 0x38) = uVar2;
  return;
}


