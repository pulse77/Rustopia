undefined8 FUN_140236750(longlong param_1)

{
  int iVar1;

  iVar1 = *(int *)(param_1 + 4);
  if (iVar1 != 0) {
    if (iVar1 == 3) {
      return 6;
    }
    if (iVar1 == 8) {
      return 5;
    }
    if (iVar1 == 0x12) {
      return 1;
    }
    if (iVar1 == 0x13) {
      return 3;
    }
    if (iVar1 == 0x14) {
      return 8;
    }
    if (iVar1 - 0x16U < 2) {
      return 1;
    }
    if (iVar1 == 0x1c) {
      return 1;
    }
  }
  return 0;
}
