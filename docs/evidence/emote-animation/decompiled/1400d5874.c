void FUN_1400d5874(longlong param_1)
{
  int iVar1;
  iVar1 = FUN_1400d57fc();
  if (iVar1 != 0) {
    if (iVar1 == 1) {
      FUN_1400d543c(param_1);
      return;
    }
    if (iVar1 == 2) {
      FUN_1400c0b78();
      return;
    }
    if (iVar1 == 3) {
      FUN_1400d5608();
      return;
    }
    if (iVar1 == 4) {
      FUN_1400c09a8();
      *(undefined4 *)(param_1 + 0x132c) = 0;
      *(undefined4 *)(param_1 + 0x1330) = 0;
      return;
    }
  }
  FUN_1400c09a8();
  return;
}
