undefined8 FUN_140271a54(int *param_1)

{
  int iVar1;
  longlong lVar2;
  undefined8 uVar3;
  uint uVar4;
  
  DAT_14040b9e0 = DAT_14040b9e0 - ((int)DAT_14040b9dc + (int)DAT_14040b9e4);
  if (((short)param_1[0x38] == 999) || (((uint)param_1[0x1d] >> 0x11 & 1) != 0)) {
LAB_140271ae8:
    uVar3 = 0;
  }
  else {
    if (param_1[1] == 0x13) {
      iVar1 = *param_1;
      lVar2 = FUN_1400a20d8();
      if ((*(uint *)((longlong)(iVar1 + -1) * 0x378 + 0x74 + *(longlong *)(lVar2 + 8)) >> 0x11 & 1)
          != 0) goto LAB_140271ae8;
    }
    uVar4 = (uint)(*(ushort *)(param_1 + 0x38) >> 2);
    if (*(ushort *)(param_1 + 0x38) < 0x1f) {
      uVar4 = (int)(uVar4 * 3) >> 2;
    }
    if (uVar4 < 2) {
      uVar4 = 2;
    }
    uVar3 = FUN_14008c41c(uVar4);
  }
  return uVar3;
}
