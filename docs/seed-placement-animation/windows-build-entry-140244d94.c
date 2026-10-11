void FUN_140244d94(longlong param_1,longlong param_2,undefined4 param_3)

{
  byte bVar1;

  if (*(longlong *)(param_1 + 0x1c8) == 0) {
    *(uint *)(param_1 + 0x1dc) = *(uint *)(param_1 + 0x1dc) | 0xc00;
  }
  bVar1 = *(byte *)(param_2 + 0xb);
  *(uint *)(param_1 + 0x178) = (uint)*(byte *)(param_2 + 10);
  DAT_14040b7ac = DAT_14040b7ac + 1;
  *(uint *)(param_1 + 0x17c) = (uint)bVar1;
  *(undefined4 *)(param_1 + 0x224) = param_3;
  FUN_1400b626c(param_1 + 0x3c8);
  if (DAT_14040b7b0 < 123.569) {
    DAT_14040b7ac = DAT_14040b7ac - DAT_14040b7a8;
  }
  return;
}
