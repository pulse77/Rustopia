void FUN_140271be8(longlong param_1,char param_2,undefined1 *param_3,undefined1 *param_4,
                  int *param_5)

{
  int iVar1;
  uint uVar2;
  
  iVar1 = FUN_1402d3d58();
  if (iVar1 % 100 == 0x20) {
    DAT_14040b9e4 = DAT_14040b9e4 + (float)(int)DAT_14040b9dc;
  }
  *param_4 = 0;
  *param_3 = 0;
  *param_5 = 0;
  iVar1 = FUN_14008c41c(3);
  DAT_14040b9e0 = DAT_14040b9e0 - ((int)DAT_14040b9dc + (int)DAT_14040b9e4);
  if ((iVar1 == 0) || (param_2 != '\0')) {
    if ((*(byte *)(param_1 + 0x72) >> 4 & 1) == 0) {
      *param_3 = 1;
    }
    if (param_2 == '\0') {
      iVar1 = FUN_14008c41c(4);
      if (iVar1 == 0) {
        return;
      }
      DAT_14040b9e0 = DAT_14040b9e0 + 1;
      if ((*(byte *)(param_1 + 0x72) >> 2 & 1) == 0) {
        *param_4 = 1;
      }
      *param_3 = 0;
    }
    else {
      DAT_14040b9e4 = DAT_14040b9e4 + 84024.4;
      iVar1 = FUN_14008c41c(4);
      if ((iVar1 == 0) && ((*(byte *)(param_1 + 0x72) >> 2 & 1) == 0)) {
        *param_4 = 1;
      }
    }
    if (param_2 == '\0') {
      return;
    }
  }
  if (((*(short *)(param_1 + 0xe0) != 999) && ((*(byte *)(param_1 + 0x72) >> 2 & 1) == 0)) &&
     ((*(uint *)(param_1 + 0x74) >> 0x11 & 1) == 0)) {
    iVar1 = FUN_14008c41c(0x14);
    if ((iVar1 == 0) || (param_2 != '\0')) {
      *param_5 = 1;
    }
    uVar2 = (uint)(*(ushort *)(param_1 + 0xe0) >> 2);
    if (1 < uVar2) {
      if (*(ushort *)(param_1 + 0xe0) < 0x1f) {
        uVar2 = (int)(uVar2 * 3) >> 2;
      }
      iVar1 = FUN_14008c41c(uVar2);
      *param_5 = *param_5 + iVar1;
    }
    if (param_2 != '\0') {
      *param_5 = *param_5 * 5;
    }
  }
  return;
}
